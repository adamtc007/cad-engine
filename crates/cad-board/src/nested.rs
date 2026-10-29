//! The assembly's report, nested through its sub-assemblies (T6.5; standing
//! ruling 4: the mobility report is the proof of the machine). A
//! sub-assembly comes onto its parent's board as one unit, its mates never
//! solved again there; but its bodies still move inside it, and what the
//! parent mates to one of its interfaces is mated to the body that
//! interface rides on. So the report is each body that moves, named through
//! the instances it is in (`headstock-1's spindle-1 about x`), its own
//! freedoms and its sub-assemblies' lines beneath it; and where a belt joins
//! two bodies' turns (the belt row, cad-core-015 ruling 1), the driven
//! body's line names its driver and the ratio, and counts 0: the freedom is
//! the driver's, counted once there.

use std::collections::BTreeMap;

use board_core::api::Ops;

use crate::assembly::{DrivenFacts, FreedomFacts, InstanceId, PartSource, SubAssemblyFacts};
use crate::board::Board;
use crate::interface::InterfaceId;
use crate::mate::MateId;
use crate::select::RefExpr;
use crate::solve::Mobility;

/// A body named through the instance it is in: `headstock-1's spindle-1`.
fn within(instance: &str, body: &str) -> String {
    format!("{instance}'s {body}")
}

impl Board {
    fn sub_facts(&self, i: InstanceId) -> Option<&SubAssemblyFacts> {
        match self.get(self.part_of(i)?)?.source() {
            PartSource::Made { facts, .. } => facts.as_ref()?.assembly.as_deref(),
            PartSource::Tbd { .. } => None,
        }
    }

    fn name_of(&self, i: InstanceId) -> String {
        self.get(i)
            .map_or_else(|| "?".to_owned(), |i| i.name().to_owned())
    }

    /// The body an instance moves with: itself where it has a freedom left;
    /// where it is fixed to the instance it is mated to, the body the
    /// interfaces it is fixed at ride on; `None` where that is the ground.
    fn body_of(&self, i: InstanceId, tree: &BTreeMap<InstanceId, Mobility>) -> Option<String> {
        let m = tree.get(&i)?;
        if self.get(i).is_some_and(crate::assembly::Instance::grounded) {
            return None;
        }
        if m.dof() > 0 {
            return Some(self.name_of(i));
        }
        let parent = m.parent()?;
        m.mates()
            .iter()
            .filter_map(|id| self.get(*id))
            .flat_map(|mate| mate.ends().iter())
            .filter(|e| e.instance() == parent)
            .find_map(|e| self.rides_inside(parent, &e.interface().name))
            .or_else(|| self.body_of(parent, tree))
    }

    /// The body inside a sub-assembly instance that one of its interfaces
    /// rides on, named through it; `None` where the instance is a part, or
    /// the interface rides on the sub-assembly's ground.
    fn rides_inside(&self, i: InstanceId, interface: &str) -> Option<String> {
        let rides = &self.sub_facts(i)?.rides;
        let (_, body) = rides.iter().find(|(n, _)| n == interface)?;
        body.as_ref().map(|b| within(&self.name_of(i), b))
    }

    /// The body a mate's end rides on: the one inside its instance the
    /// interface is on, else the one its instance moves with.
    fn body_at(
        &self,
        i: InstanceId,
        interface: &str,
        tree: &BTreeMap<InstanceId, Mobility>,
    ) -> Option<String> {
        self.rides_inside(i, interface)
            .or_else(|| self.body_of(i, tree))
    }

    /// Each interface this assembly exposes outward, and the body it rides
    /// on, in this assembly's names; `None` where that is the ground.
    pub fn rides(&self) -> Vec<(String, Option<String>)> {
        let tree: BTreeMap<InstanceId, Mobility> = self
            .mobility()
            .into_iter()
            .map(|m| (m.instance(), m))
            .collect();
        self.iter::<InterfaceId>()
            .into_iter()
            .filter_map(|id| self.get(id))
            .filter_map(|i| {
                let through = i.through.as_deref()?;
                let Some(RefExpr::Exposed(inner)) = self.ref_expr(i.reference) else {
                    return None;
                };
                Some((i.name.clone(), self.body_at(inner, through, &tree)))
            })
            .collect()
    }

    /// The report, nested: each body that moves, its freedoms named and
    /// counted, its sub-assemblies' lines beneath it, in the mate tree's
    /// order; each belt's driven body coupled to its driver.
    pub fn freedom_report(&self) -> Vec<FreedomFacts> {
        let order = self.mobility();
        let tree: BTreeMap<InstanceId, Mobility> =
            order.iter().map(|m| (m.instance(), m.clone())).collect();
        let mut lines: Vec<FreedomFacts> = Vec::new();
        for m in &order {
            let name = self.name_of(m.instance());
            // a locked freedom is named, at its nominal, though it counts none
            if m.dof() > 0 || m.locked() {
                lines.push(FreedomFacts {
                    body: name.clone(),
                    against: m.parent().and_then(|p| self.body_of(p, &tree)),
                    freedoms: m.freedoms(),
                    dof: m.dof(),
                    lead: m
                        .mates()
                        .iter()
                        .filter_map(|id| self.get(*id))
                        .find_map(|x| x.thread())
                        .map(|t| t.pitch()),
                    driven: None,
                });
            }
            if let Some(sub) = self.sub_facts(m.instance()) {
                lines.extend(sub.freedoms.iter().map(|f| FreedomFacts {
                    body: within(&name, &f.body),
                    against: f.against.as_ref().map(|a| within(&name, a)),
                    driven: f.driven.as_ref().map(|d| DrivenFacts {
                        driver: within(&name, &d.driver),
                        ..d.clone()
                    }),
                    ..f.clone()
                }));
            }
        }
        self.fasten_loops(&mut lines, &tree);
        // a belt: the first end's body turns by the ratio per turn of the
        // second's, counted there
        for mate in self
            .iter::<MateId>()
            .into_iter()
            .filter_map(|id| self.get(id))
        {
            let Some(ratio) = mate.coupling() else {
                continue;
            };
            let [a, b] = mate.ends();
            let at =
                |e: &crate::mate::MateEnd| self.body_at(e.instance(), &e.interface().name, &tree);
            let Some(mut driven) = at(a) else {
                continue;
            };
            // an engagement turns the shaft a sleeve slides on: the first body
            // up the tree from the sleeve that turns (the dog row, T7.5b)
            if mate.dog().is_some() {
                while let Some(up) = lines
                    .iter()
                    .find(|l| l.body == driven)
                    .filter(|l| !l.freedoms.iter().any(|f| f.starts_with("about")))
                    .and_then(|l| l.against.clone())
                {
                    driven = up;
                }
            }
            let driver = at(b);
            let about = driver
                .as_ref()
                .and_then(|d| lines.iter().find(|l| &l.body == d))
                .map(|l| l.freedoms.join(", "));
            if let Some(line) = lines.iter_mut().find(|l| l.body == driven) {
                line.driven = Some(DrivenFacts {
                    by: format!("{ratio}"),
                    driver: driver.unwrap_or_else(|| self.name_of(b.instance())),
                    about,
                    belt: true,
                });
                line.dof = 0;
            }
        }
        lines
    }

    /// A loop that fastens two bodies together (its mates on one pair fix
    /// it: the feed's half-nut bolted to the carriage) makes them one body:
    /// one line, the shallower's (fewer instances deep), counted once; where
    /// the deeper travels by a lead against its screw, the line is the
    /// screw's turn carried through the loop (cad-core-014 ruling 1:
    /// `carriage-1 along x, by 4 mm per turn of feed-1's screw-1 about x`),
    /// counted 0, the screw's line counting it.
    fn fasten_loops(&self, lines: &mut Vec<FreedomFacts>, tree: &BTreeMap<InstanceId, Mobility>) {
        let mut pairs: BTreeMap<(InstanceId, InstanceId), Vec<MateId>> = BTreeMap::new();
        for id in self.redundant_mates() {
            if let Some(m) = self.get(id).filter(|m| m.coupling().is_none()) {
                let [a, b] = m.ends();
                let key = if a.instance() <= b.instance() {
                    (a.instance(), b.instance())
                } else {
                    (b.instance(), a.instance())
                };
                pairs.entry(key).or_default().push(id);
            }
        }
        let depth = |b: &str| b.matches("'s ").count();
        for on in pairs.values() {
            let ms: Vec<&crate::mate::Mate> = on.iter().filter_map(|m| self.get(*m)).collect();
            let matings: Vec<crate::mate::Mating> = ms.iter().map(|m| m.mating()).collect();
            if crate::solve::joint(&matings, crate::solve::lie(&ms))
                != Ok(crate::dof::MateKind::Fixed)
            {
                continue;
            }
            let Some([a, b]) = ms.first().map(|m| m.ends()) else {
                continue;
            };
            let (Some(x), Some(y)) = (
                self.body_at(a.instance(), &a.interface().name, tree),
                self.body_at(b.instance(), &b.interface().name, tree),
            ) else {
                continue;
            };
            if x == y {
                continue;
            }
            let (keep, drop) = if depth(&x) <= depth(&y) {
                (x, y)
            } else {
                (y, x)
            };
            let Some(k) = lines.iter().position(|l| l.body == drop) else {
                continue;
            };
            let gone = lines.remove(k);
            let about = gone
                .against
                .as_ref()
                .and_then(|d| lines.iter().find(|l| &l.body == d))
                .map(|l| l.freedoms.join(", "));
            if let (Some(line), Some(lead), Some(driver)) = (
                lines.iter_mut().find(|l| l.body == keep),
                gone.lead,
                gone.against,
            ) {
                line.driven = Some(DrivenFacts {
                    by: format!("{lead} mm"),
                    driver,
                    about,
                    belt: false,
                });
                line.dof = 0;
            }
        }
    }
}
