//! The bill of materials (layer 8; T3.4): an assembly's instances collected
//! by part, an item each in the order of their part's first instance, with
//! the part's name, the file it is made in, how many, made or `tbd`, and its
//! volume each (a made part's, from its own build; a placeholder's envelope
//! is no part's volume, Law 12). A sub-assembly is one item, with its own
//! bill nested one level. `bom` records it on the board as a node of its
//! own, from the instances made before it; a balloon names its item there.

use std::convert::Infallible;

use crate::assembly::{InstanceId, PartSource};
use crate::board::{Board, BoardError, PartId};
use crate::table::no_facts;
use board_core::api::Ops;

/// One item of a bill of materials: its number, the part's name, the file
/// it is made in (`None` for a tbd part), how many of it the assembly holds,
/// whether it is tbd, its volume each (a made part's, in mm³), and for a
/// sub-assembly its own bill (one level: an item nested holds none).
#[derive(Clone, Debug, PartialEq)]
pub struct BomItemFacts {
    pub item: u32,
    pub part: String,
    pub file: Option<String>,
    pub count: u32,
    pub tbd: bool,
    pub volume: Option<f64>,
    pub nested: Vec<BomItemFacts>,
}

/// A bill of materials on the board: its items, as `bom` collected them.
#[derive(Clone, Debug, PartialEq)]
pub struct Bom {
    pub(crate) name: String,
    pub(crate) items: Vec<BomItemFacts>,
}

impl Bom {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its items, numbered from 1 in the order of their part's first instance.
    pub fn items(&self) -> &[BomItemFacts] {
        &self.items
    }
}

/// A bill of materials on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BomId(pub(crate) usize);

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for BomId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownBom(self)
    }
    no_facts!();
}

impl board_core::api::Handle<crate::table::Cad> for BomId {
    type Record = Bom;
    type Fact = Infallible;
    type Resolved = Infallible;
    crate::table::handle_common!(BomId, Bom, Bom);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Bom {
    type Id = BomId;
}

impl Board {
    /// The board's instances collected by part, as a bill named `name` to
    /// put on the board: an item per part, numbered in the order of its first
    /// instance, with how many instances it has; a made part's volume each
    /// where its own build has given its facts; a sub-assembly's own bill
    /// nested one level.
    pub fn bill(&self, name: impl Into<String>) -> Bom {
        let mut items: Vec<(PartId, BomItemFacts)> = Vec::new();
        for id in self.iter::<InstanceId>() {
            let Some(part) = self.part_of(id) else {
                continue;
            };
            if let Some((_, it)) = items.iter_mut().find(|(p, _)| *p == part) {
                it.count = it.count.saturating_add(1);
                continue;
            }
            let Some(p) = self.get(part) else {
                continue;
            };
            let (file, volume, nested) = match p.source() {
                PartSource::Made { file, facts } => (
                    Some(file.clone()),
                    facts.as_ref().map(|f| f.volume),
                    facts
                        .as_ref()
                        .and_then(|f| f.assembly.as_ref())
                        .map(|a| {
                            a.bom
                                .iter()
                                .map(|i| BomItemFacts {
                                    nested: Vec::new(),
                                    ..i.clone()
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                ),
                PartSource::Tbd { .. } => (None, None, Vec::new()),
            };
            let item = u32::try_from(items.len())
                .unwrap_or(u32::MAX)
                .saturating_add(1);
            items.push((
                part,
                BomItemFacts {
                    item,
                    part: p.name().to_owned(),
                    file,
                    count: 1,
                    tbd: p.is_tbd(),
                    volume,
                    nested,
                },
            ));
        }
        Bom {
            name: name.into(),
            items: items.into_iter().map(|(_, i)| i).collect(),
        }
    }

    /// The item an instance is in the bill of materials recorded on the
    /// board, if one is, and the instance is in it.
    pub fn bom_item(&self, instance: InstanceId) -> Option<u32> {
        let part = self.get(self.part_of(instance)?)?;
        let bom = self.get(*self.iter::<BomId>().first()?)?;
        bom.items
            .iter()
            .find(|i| i.part == part.name())
            .map(|i| i.item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::{BoundingBox, Part, PartFacts, SubAssemblyFacts};

    fn made(volume: f64, assembly: Option<SubAssemblyFacts>) -> Option<PartFacts> {
        Some(PartFacts {
            hash: String::new(),
            complete: true,
            envelope: BoundingBox {
                min: [0.0; 3],
                max: [1.0; 3],
            },
            volume,
            interfaces: Vec::new(),
            assembly: assembly.map(Box::new),
        })
    }

    /// Items by part in the order of their first instance, counted; a tbd
    /// part has no file and no volume; a sub-assembly's own bill is nested
    /// one level, its own nested items dropped.
    #[test]
    fn a_bill_collects_the_instances_by_part_in_the_order_first_made() {
        let mut b = Board::new();
        let deep = BomItemFacts {
            item: 1,
            part: "bolt".to_owned(),
            file: Some("bolt.cad".to_owned()),
            count: 4,
            tbd: false,
            volume: Some(2.0),
            nested: Vec::new(),
        };
        let inner = BomItemFacts {
            item: 1,
            part: "housing".to_owned(),
            file: Some("housing.cad".to_owned()),
            count: 1,
            tbd: false,
            volume: Some(10.0),
            nested: vec![deep],
        };
        let head = b.add_part(Part::made(
            "headstock",
            "headstock.cad",
            made(
                10.0,
                Some(SubAssemblyFacts {
                    instances: 1,
                    mobility: 0,
                    placeholders: 0.0,
                    bom: vec![inner],
                    freedoms: Vec::new(),
                    rides: Vec::new(),
                    pairs: Vec::new(),
                }),
            ),
        ));
        let cap = b.add_part(Part::made("cap", "cap.cad", made(3.5, None)));
        let bed = b.add_part(Part::tbd("bed", None));
        for (name, part) in [
            ("cap-1", cap),
            ("head", head),
            ("cap-2", cap),
            ("bed-1", bed),
        ] {
            b.add_instance(name, part).unwrap();
        }
        let bill = b.bill("bom");
        type Row<'a> = (u32, &'a str, Option<&'a str>, u32, bool, Option<f64>);
        let rows: Vec<Row<'_>> = bill
            .items()
            .iter()
            .map(|i| {
                (
                    i.item,
                    i.part.as_str(),
                    i.file.as_deref(),
                    i.count,
                    i.tbd,
                    i.volume,
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                (1, "cap", Some("cap.cad"), 2, false, Some(3.5)),
                (2, "headstock", Some("headstock.cad"), 1, false, Some(10.0)),
                (3, "bed", None, 1, true, None),
            ]
        );
        let nested = &bill.items()[1].nested;
        assert_eq!(nested.len(), 1);
        assert_eq!(nested[0].part, "housing");
        assert!(nested[0].nested.is_empty());
        // a balloon's item, once the bill is on the board
        let cap_2 = b.iter::<InstanceId>()[2];
        assert_eq!(b.bom_item(cap_2), None);
        b.add(bill).unwrap();
        assert_eq!(b.bom_item(cap_2), Some(1));
    }
}
