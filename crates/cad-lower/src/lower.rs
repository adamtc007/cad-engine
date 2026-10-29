//! Lowering: the checked board plus the program's numbers become the typed
//! model. Every constraint value is a number the tokens gave, passed through
//! untouched; the only derived numbers are starting positions for the solver
//! (the far corners of a rectangle, the radius of a circle), which the solver
//! then moves to satisfy the constraints. Nothing here asks the kernel.

use cad_board::api::core::{Ops, Order};
use std::collections::HashSet;

use cad_board::api::{
    assembly::{Bom, TABLE_SCALE},
    board::{Board, FeatureState, SketchState, SolidOp, TurnAxis},
    drawing::{
        BalloonId, BomTableId, DimensionId, DimensionKind, ExportFormat, ExportId, Exported,
        GroupId, GroupSlot, MarkId, MarkKind, SectionSide, SheetId, SheetSize, ViewId,
    },
    kinds::{DatumKind, FeatureKind},
    select::{DatumId, RefId, Resolution},
    shape::{FaceInfo, Surface},
};
use cad_vocab::api::program::{
    Axis, FeatureItem, Item, PatternItem, PatternKind, ProfileKind, Program, Seg, SketchItem,
};

use crate::model::{
    Along, Body, BodyStart, BooleanOp, Cons, Datum, DatumShape, Dim, DimKind, DimText, Drawing,
    ExportKind, Feature, Geom, GroupItem, ItemKind, Looking, MarkShape, Measured, Mm, OwnDrawing,
    Page, PageBalloon, PageExport, PageMark, PageOptions, PageSize, PageTable, PartView, Placement,
    Pos, ProjGroup, Row, SectionCut, Sketch, SolidExport, SolidFormat,
};

/// Why a checked program was not lowered.
#[derive(Clone, Debug, PartialEq)]
pub enum LowerError {
    /// A number was missing where an error was reported: nothing to lower.
    Incomplete,
    /// The board and the program do not describe the same history.
    Mismatch {
        board: Vec<String>,
        program: Vec<String>,
    },
    /// A sketch is not fully constrained on the board.
    SketchNotConstrained {
        label: String,
        state: Option<SketchState>,
    },
    /// A feature is not built or predicted on the board.
    FeatureNotBuilt { label: String },
    /// A feature kind with no lowering yet (explicit gap, Law 8).
    Unsupported { label: String, kind: FeatureKind },
    /// Two labels give one object name once made safe.
    NameClash { name: String },
    /// A feature names a profile sketch that is not in the program.
    UnknownProfile { label: String, profile: String },
    /// A fillet or chamfer works on edges that are not a Resolved reference: no
    /// edge reaches the kernel except as a Resolved set.
    UnresolvedEdges { label: String },
    /// A sketch is drawn on, or placed by, a face that is not one Resolved planar face.
    UnresolvedFace { label: String },
    /// A sketch whose frame is not on the board: the face it is drawn on has
    /// not been shaped by the kernel yet.
    NoFrame { label: String },
    /// A datum that does not lie in one place: what it was made from is not
    /// resolved, or resolved to several or none.
    UnresolvedDatum { label: String },
    /// Once the places are known, two profiles touch or overlap.
    ProfilesOverlap { label: String },
    /// Once the places are known, the profiles nest differently from how the
    /// board was told (and so predicted).
    NestingChanged { label: String },
    /// Asked for more of the history than there is.
    PrefixTooLong { wanted: usize, have: usize },
    /// A design that places parts and also makes features or drawings of its
    /// own: not lowered as an assembly yet (an explicit gap); its own labels.
    MixedDesign { labels: Vec<String> },
    /// An instance of a part whose own build saved no document.
    NoPartDocument { file: String },
}

/// The body the history ends in, by its object name: the one the last
/// blank, boolean or import starts (`<label>_body`, as the lowering names
/// it), else the first (`Part`). What an assembly links a part by (T4.3).
pub fn finished_body(program: &Program) -> String {
    program
        .items()
        .iter()
        .rev()
        .find_map(|i| match i {
            Item::Feature(f) if f.blank() || f.operands().is_some() || f.import().is_some() => {
                Some(format!("{}_body", object_name(f.label())))
            }
            Item::Feature(_) | Item::Sketch(_) => None,
        })
        .unwrap_or_else(|| crate::assembly::BODY.to_owned())
}

/// A label made safe as an object name: letters, digits and `_`.
/// The name of the kernel object a board name lowers to: its letters, digits
/// and underscores, anything else an underscore, and never starting with a digit.
pub fn object_name(label: &str) -> String {
    let mut name: String = label
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if name.chars().next().is_none_or(|c| c.is_ascii_digit()) {
        name.insert(0, '_');
    }
    name
}

/// Pin the point at `pos` of geometry `g` to (x, y): on the origin, on an axis
/// at a distance, or by two distances.
fn pin(g: usize, pos: Pos, (x, y): (f64, f64)) -> Vec<Cons> {
    // on an axis: a distance along it, and on it (a zero distance is no constraint)
    match (x == 0.0, y == 0.0) {
        (true, true) => vec![Cons::AtOrigin(g, pos)],
        (false, true) => vec![Cons::OffsetX(g, pos, Mm(x)), Cons::OnAxisX(g, pos)],
        (true, false) => vec![Cons::OnAxisY(g, pos), Cons::OffsetY(g, pos, Mm(y))],
        (false, false) => vec![Cons::OffsetX(g, pos, Mm(x)), Cons::OffsetY(g, pos, Mm(y))],
    }
}

/// The one planar face a Resolved reference names, with the object it belongs to.
fn one_face(board: &Board, label: &str, r: RefId) -> Result<(String, FaceInfo), LowerError> {
    let unresolved = || LowerError::UnresolvedFace {
        label: label.to_owned(),
    };
    let Some(Resolution::Resolved(set)) = board.resolution(r) else {
        return Err(unresolved());
    };
    match set.faces() {
        [only] if matches!(only.surface, Surface::Plane { .. }) => {
            let base = board
                .label(set.base())
                .map(object_name)
                .ok_or_else(unresolved)?;
            Ok((base, only.clone()))
        }
        _ => Err(unresolved()),
    }
}

fn lower_sketch(
    item: &SketchItem,
    name: String,
    board: &Board,
    features_before: usize,
) -> Result<Sketch, LowerError> {
    use Pos::{End, Start};
    // where it lies: the frame the board recorded for it
    let frame = board
        .find(item.label())
        .and_then(|id| board.frame(id))
        .ok_or_else(|| LowerError::NoFrame {
            label: item.label().to_owned(),
        })?;
    // places the kernel's shapes give: the centre of a face, in the frame of the sketch
    let mut profiles = Vec::with_capacity(item.profiles().len());
    for p in item.profiles() {
        let p = match p.centre_of() {
            Some(r) => {
                let (_, face) = one_face(board, item.label(), r)?;
                p.placed(frame.local(face.centre))
            }
            None => p.clone(),
        };
        profiles.push(p);
    }
    // the places were not all known when the sketch was checked: ask again
    if item.profiles().iter().any(|p| p.centre_of().is_some()) {
        let mut parents: Vec<Option<usize>> = Vec::new();
        let mut before = Vec::with_capacity(profiles.len());
        for p in &profiles {
            let parent = p
                .place(&before, &parents)
                .map_err(|_| LowerError::ProfilesOverlap {
                    label: item.label().to_owned(),
                })?;
            parents.push(parent);
            before.push(p.clone());
        }
        if parents != item.parents() {
            return Err(LowerError::NestingChanged {
                label: item.label().to_owned(),
            });
        }
    }
    let mut geom = Vec::new();
    let mut cons = Vec::new();
    for p in &profiles {
        let at = p.at();
        match p.kind() {
            ProfileKind::Rect { w, h } => {
                let (w, h) = (*w, *h);
                let (x, y) = at;
                // each line's index is where it lands in the sketch
                let [l0, l1, l2, l3] = [
                    ((x, y), (x + w, y)),
                    ((x + w, y), (x + w, y + h)),
                    ((x + w, y + h), (x, y + h)),
                    ((x, y + h), (x, y)),
                ]
                .map(|(a, b)| {
                    let line = geom.len();
                    geom.push(Geom::Line { a, b });
                    line
                });
                cons.extend([
                    Cons::Coincident(l0, End, l1, Start),
                    Cons::Coincident(l1, End, l2, Start),
                    Cons::Coincident(l2, End, l3, Start),
                    Cons::Coincident(l3, End, l0, Start),
                    Cons::Horizontal(l0),
                    Cons::Horizontal(l2),
                    Cons::Vertical(l1),
                    Cons::Vertical(l3),
                ]);
                cons.extend(pin(l0, Start, at));
                cons.push(Cons::LengthX(l0, Mm(w)));
                cons.push(Cons::LengthY(l1, Mm(h)));
            }
            ProfileKind::Circle { d } => {
                let circle = geom.len();
                geom.push(Geom::Circle {
                    c: at,
                    r: Mm(d / 2.0),
                });
                cons.push(Cons::Diameter(circle, Mm(*d)));
                cons.extend(pin(circle, Pos::Centre, at));
            }
            // a chain, each element in order where it lands; each meets the
            // next end to start; a line's start pinned where it was written,
            // an arc's centre and diameter (its ends are where it meets)
            ProfileKind::Chain(segs) => {
                let first = geom.len();
                let n = segs.len();
                // the end of the chain each element starts and ends at, as
                // the kernel numbers the points of a counter-clockwise arc
                let ends = |s: &Seg| match s {
                    Seg::Line { .. } | Seg::Arc { ccw: true, .. } => (Start, End),
                    Seg::Arc { ccw: false, .. } => (End, Start),
                };
                for s in segs.iter() {
                    let g = geom.len();
                    match *s {
                        Seg::Line { a, b } => {
                            geom.push(Geom::Line { a, b });
                            cons.extend(pin(g, Start, a));
                        }
                        Seg::Arc { c, r, a, b, ccw } => {
                            let angle = |q: (f64, f64)| (q.1 - c.1).atan2(q.0 - c.0);
                            let (from, to) = if ccw {
                                (angle(a), angle(b))
                            } else {
                                (angle(b), angle(a))
                            };
                            // the kernel runs an arc counter-clockwise from its first angle
                            let to = if to <= from {
                                to + std::f64::consts::TAU
                            } else {
                                to
                            };
                            geom.push(Geom::Arc {
                                c,
                                r: Mm(r),
                                from,
                                to,
                            });
                            cons.push(Cons::Diameter(g, Mm(2.0 * r)));
                            cons.extend(pin(g, Pos::Centre, c));
                        }
                    }
                }
                for (k, s) in segs.iter().enumerate() {
                    let next = k.saturating_add(1).checked_rem(n).unwrap_or(0);
                    // a slanted line's end, rebuilt by the kernel from its
                    // start and a unit direction, is off its coordinate in
                    // the last bit; where the next is a line, whose start is
                    // pinned there exactly, the end is pinned at the same
                    // coordinate: one vertex, no coincidence for the solver
                    // to settle one way or the other run to run (Appendix A;
                    // cad-core-027 OQ2)
                    if let (Seg::Line { a, b }, Some(Seg::Line { a: b2, .. })) = (s, segs.get(next))
                        && a.0 != b.0
                        && a.1 != b.1
                        && b == b2
                    {
                        cons.extend(pin(first.saturating_add(k), End, *b));
                        continue;
                    }
                    let (_, end) = ends(s);
                    let (start, _) = segs.get(next).map_or((Start, End), ends);
                    cons.push(Cons::Coincident(
                        first.saturating_add(k),
                        end,
                        first.saturating_add(next),
                        start,
                    ));
                }
            }
        }
    }
    Ok(Sketch {
        name,
        frame: Placement {
            origin: frame.origin(),
            x: frame.u(),
            y: frame.v(),
            z: frame.n(),
        },
        geom,
        cons,
        after: features_before,
    })
}

/// The sketch a feature takes as its profile, by index.
fn feature_sketch(f: &Feature) -> Option<usize> {
    match f {
        Feature::Pad { sketch, .. }
        | Feature::PocketThrough { sketch, .. }
        | Feature::PocketBlind { sketch, .. }
        | Feature::PocketUpTo { sketch, .. }
        | Feature::Revolution { sketch, .. }
        | Feature::Groove { sketch, .. } => Some(*sketch),
        Feature::Fillet { .. }
        | Feature::Chamfer { .. }
        | Feature::LinearPattern { .. }
        | Feature::PolarPattern { .. }
        | Feature::GridPattern { .. }
        | Feature::Boolean { .. }
        | Feature::Import { .. } => None,
    }
}

fn lower_feature(
    board: &Board,
    item: &FeatureItem,
    name: String,
    sketch: usize,
) -> Result<Feature, LowerError> {
    if let (FeatureKind::Pocket, Some(r)) = (item.kind(), item.up_to()) {
        let (base, face) = one_face(board, item.label(), r)?;
        return Ok(Feature::PocketUpTo {
            name,
            sketch,
            base,
            face: face.name.as_str().to_owned(),
        });
    }
    match (item.kind(), item.length()) {
        (FeatureKind::Pad, Some(length)) => Ok(Feature::Pad {
            name,
            sketch,
            length: Mm(length),
        }),
        (FeatureKind::Pocket, Some(depth)) => Ok(Feature::PocketBlind {
            name,
            sketch,
            depth: Mm(depth),
        }),
        (FeatureKind::Pocket, None) => Ok(Feature::PocketThrough { name, sketch }),
        (FeatureKind::Revolve | FeatureKind::Groove, _) if item.turn().is_some() => {
            let about = match item.turn() {
                Some(TurnAxis::Y) => Along::Y,
                Some(TurnAxis::X) | None => Along::X,
            };
            Ok(if item.kind() == FeatureKind::Revolve {
                Feature::Revolution {
                    name,
                    sketch,
                    about,
                }
            } else {
                Feature::Groove {
                    name,
                    sketch,
                    about,
                }
            })
        }
        (
            FeatureKind::Pad
            | FeatureKind::Hole
            | FeatureKind::Revolve
            | FeatureKind::Groove
            | FeatureKind::Loft
            | FeatureKind::Sweep
            | FeatureKind::Fillet
            | FeatureKind::Chamfer
            | FeatureKind::Pattern
            | FeatureKind::Mirror
            | FeatureKind::Boolean
            | FeatureKind::Import,
            _,
        ) => Err(LowerError::Unsupported {
            label: item.label().to_owned(),
            kind: item.kind(),
        }),
    }
}

/// A pattern: one row or one turn of copies of a pocket, or several rows of
/// them (a pattern of a pattern is one grid in the kernel, since the kernel
/// patterns only what a feature added). The numbers are the tokens: how many,
/// how far apart; a full turn is what `polar` means.
fn lower_pattern(
    program: &Program,
    item: &FeatureItem,
    name: String,
    index: &[(String, usize)],
) -> Result<Feature, LowerError> {
    let unsupported = || LowerError::Unsupported {
        label: item.label().to_owned(),
        kind: item.kind(),
    };
    let find = |label: &str| {
        program.items().iter().find_map(|i| match i {
            Item::Feature(f) if f.label() == label => Some(f),
            Item::Feature(_) | Item::Sketch(_) => None,
        })
    };
    // the patterns from the outermost in, down to the feature they repeat
    let mut steps = Vec::new();
    let mut root = item;
    while let Some(p) = root.pattern() {
        steps.push(p);
        root = find(p.source()).ok_or_else(unsupported)?;
    }
    steps.reverse();
    if root.kind() != FeatureKind::Pocket {
        return Err(unsupported());
    }
    let direction = index
        .iter()
        .find(|(l, _)| *l == root.profile())
        .map(|(_, i)| *i)
        .ok_or_else(unsupported)?;
    let original = object_name(root.label());
    let row = |p: &&PatternItem| match p.kind() {
        PatternKind::Linear { along, spacing } => match along {
            Axis::X => Some(Row {
                along: Along::X,
                spacing: Mm(*spacing),
                occurrences: p.count(),
            }),
            Axis::Y => Some(Row {
                along: Along::Y,
                spacing: Mm(*spacing),
                occurrences: p.count(),
            }),
            Axis::Z => None,
        },
        PatternKind::Polar { .. } => None,
    };
    match steps.as_slice() {
        [only] => match only.kind() {
            PatternKind::Polar { about } => Ok(Feature::PolarPattern {
                name,
                original,
                direction,
                about: about.as_deref().map(object_name),
                angle: FULL_TURN,
                occurrences: only.count(),
            }),
            PatternKind::Linear { .. } => {
                let Some(r) = row(only) else {
                    return Err(unsupported());
                };
                Ok(Feature::LinearPattern {
                    name,
                    original,
                    direction,
                    along: r.along,
                    spacing: r.spacing,
                    occurrences: r.occurrences,
                })
            }
        },
        [] => Err(unsupported()),
        many => {
            let rows: Option<Vec<Row>> = many.iter().map(row).collect();
            Ok(Feature::GridPattern {
                name,
                original,
                direction,
                rows: rows.ok_or_else(unsupported)?,
            })
        }
    }
}

/// What `polar` means by "in a circle", in degrees.
const FULL_TURN: f64 = 360.0;

/// A fillet or chamfer: the edges are the names of a Resolved set, on the
/// shape of the feature the set belongs to; the size is the number written.
fn lower_local(board: &Board, item: &FeatureItem, name: String) -> Result<Feature, LowerError> {
    let unresolved = || LowerError::UnresolvedEdges {
        label: item.label().to_owned(),
    };
    let reference = item.edges().ok_or_else(unresolved)?;
    let Some(Resolution::Resolved(set)) = board.resolution(reference) else {
        return Err(unresolved());
    };
    let base = board
        .label(set.base())
        .map(object_name)
        .ok_or_else(unresolved)?;
    let edges: Vec<String> = set.names().iter().map(|n| n.as_str().to_owned()).collect();
    let size = Mm(item.length().ok_or_else(unresolved)?);
    Ok(match item.kind() {
        FeatureKind::Chamfer => Feature::Chamfer {
            name,
            base,
            edges,
            size,
        },
        FeatureKind::Pad
        | FeatureKind::Pocket
        | FeatureKind::Hole
        | FeatureKind::Revolve
        | FeatureKind::Groove
        | FeatureKind::Loft
        | FeatureKind::Sweep
        | FeatureKind::Fillet
        | FeatureKind::Pattern
        | FeatureKind::Mirror
        | FeatureKind::Boolean
        | FeatureKind::Import => Feature::Fillet {
            name,
            base,
            edges,
            radius: size,
        },
    })
}

/// The drawing, of the finished part: the pages, their views, and each
/// dimension Resolved in its view. A dimension not yet resolved there (the
/// kernel has not drawn its view) waits, as a feature on an unresolved
/// reference does; no edge name reaches the kernel except from a Resolved one.
/// What a sheet's title block says of the scale, from its views: the one
/// scale they share, written `1:2` (drawn size to true size), `AS SHOWN` where
/// they differ, blank for a sheet with none.
fn sheet_scale(board: &Board, sheet: SheetId) -> String {
    let mut scales: Vec<f64> = board
        .iter::<ViewId>()
        .into_iter()
        .filter_map(|v| board.get(v))
        .filter(|v| v.sheet() == sheet)
        .map(|v| v.scale())
        .chain(
            board
                .iter::<GroupId>()
                .into_iter()
                .filter_map(|g| board.get(g))
                .filter(|g| g.sheet() == sheet)
                .map(|g| g.scale()),
        )
        .collect();
    scales.sort_by(f64::total_cmp);
    scales.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    match scales.as_slice() {
        [] => String::new(),
        [one] if *one >= 1.0 => format!("{}:1", number(*one)),
        [one] => format!("1:{}", number(1.0 / *one)),
        _ => "AS SHOWN".to_owned(),
    }
}

/// A ratio's number with no trailing zeros: `2`, `2.5`.
fn number(x: f64) -> String {
    let t = format!("{x:.4}");
    t.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub(crate) fn lower_drawing(
    board: &Board,
    used: &mut HashSet<String>,
) -> Result<Drawing, LowerError> {
    let mut claim = |label: &str| {
        let name = object_name(label);
        if used.insert(name.clone()) {
            Ok(name)
        } else {
            Err(LowerError::NameClash { name })
        }
    };
    let mut drawing = Drawing::default();
    for id in board.iter::<SheetId>() {
        let Some(sheet) = board.get(id) else {
            continue;
        };
        let name = claim(sheet.name())?;
        // the template the page is drawn on is an object of its own
        claim(&format!("{name}_template"))?;
        let block = sheet.title_block();
        drawing.pages.push(Page {
            name,
            size: match sheet.size() {
                SheetSize::A4 => PageSize::A4,
                SheetSize::A3 => PageSize::A3,
            },
            title: block.title.clone().unwrap_or_default(),
            number: block.number.clone().unwrap_or_default(),
            drawn_by: block.drawn_by.clone().unwrap_or_default(),
            revision: block.revision.clone().unwrap_or_default(),
            date: block.date.clone().unwrap_or_default(),
            material: block.material.clone().unwrap_or_default(),
            page: block.page.clone().unwrap_or_default(),
            scale: sheet_scale(board, id),
        });
    }
    let page_of = |sheet: SheetId| board.get(sheet).map(|s| object_name(s.name()));
    for id in board.iter::<GroupId>() {
        let Some(g) = board.get(id) else {
            continue;
        };
        drawing.groups.push(ProjGroup {
            name: claim(g.name())?,
            page: page_of(g.sheet()).unwrap_or_default(),
            scale: g.scale(),
            x: g.at()[0],
            y: g.at()[1],
        });
    }
    for id in board.iter::<ViewId>() {
        let Some(view) = board.get(id) else {
            continue;
        };
        let in_group = view.group().map(|(g, slot)| GroupItem {
            group: board
                .get(g)
                .map(|g| object_name(g.name()))
                .unwrap_or_default(),
            kind: match slot {
                GroupSlot::Anchor => ItemKind::Front,
                GroupSlot::Above => ItemKind::Top,
                GroupSlot::Below => ItemKind::Bottom,
                GroupSlot::Left => ItemKind::Left,
                GroupSlot::Right => ItemKind::Right,
                GroupSlot::Behind => ItemKind::Rear,
            },
        });
        // a section is drawn once its plane is placed
        let section = match view.section() {
            Some(cut) => {
                let Some(origin) = cut.origin() else {
                    continue;
                };
                Some(SectionCut {
                    base: board
                        .get(cut.base())
                        .map(|b| object_name(b.name()))
                        .unwrap_or_default(),
                    origin,
                    normal: cut.normal(),
                    looking: match cut.side() {
                        SectionSide::Below => Looking::Up,
                        SectionSide::Above => Looking::Down,
                        SectionSide::Left => Looking::Right,
                        SectionSide::Right => Looking::Left,
                    },
                })
            }
            None => None,
        };
        // where the dimensions in it that wait on a value are drawn
        let marks = board
            .iter::<DimensionId>()
            .into_iter()
            .filter(|d| board.get(*d).is_some_and(|d| d.annotates() == id))
            .filter_map(|d| board.dimension_stub(d))
            .flat_map(|s| s.at())
            .collect();
        drawing.views.push(PartView {
            name: claim(view.name())?,
            page: page_of(view.sheet()).unwrap_or_default(),
            direction: view.direction(),
            x_direction: view.x_direction(),
            scale: view.scale(),
            x: view.at()[0],
            y: view.at()[1],
            in_group,
            section,
            marks,
        });
    }
    for id in board.iter::<DimensionId>() {
        let Some(d) = board.get(id) else {
            continue;
        };
        let Some(view) = board.get(d.annotates()) else {
            continue;
        };
        // one that waits on a value is drawn with `?` at its stub, once the
        // kernel has drawn the stub's points and they are matched
        if let (Some(Resolution::Pending(_)), Some(stub)) =
            (board.resolution(id), board.dimension_stub(id))
        {
            if stub.view_refs().is_empty() {
                continue;
            }
            drawing.dims.push(Dim {
                name: claim(d.name())?,
                page: page_of(view.sheet()).unwrap_or_default(),
                view: object_name(view.name()),
                measured: Measured::Projected,
                text: DimText::Unknown,
                label: d.offset().map(|(x, y)| [x, y]),
                kind: match stub.drawn_as() {
                    DimensionKind::DistanceY => DimKind::DistanceY,
                    DimensionKind::DistanceX
                    | DimensionKind::Distance
                    | DimensionKind::Diameter
                    | DimensionKind::Radius
                    | DimensionKind::Angle
                    | DimensionKind::Thread => DimKind::DistanceX,
                },
                view_refs: stub
                    .view_refs()
                    .iter()
                    .map(|n| n.as_str().to_owned())
                    .collect(),
                base: String::new(),
                refs: Vec::new(),
            });
            continue;
        }
        let Some(Resolution::Resolved(in_view)) = board.resolution(id) else {
            continue;
        };
        // measured in the view alone (an assembly's), it reads no solid
        let base = match in_view.base() {
            Some(b) => {
                board
                    .label(b)
                    .map(object_name)
                    .ok_or_else(|| LowerError::UnresolvedEdges {
                        label: d.name().to_owned(),
                    })?
            }
            None => String::new(),
        };
        // a distance across or up the view between two vertices is measured
        // in the view, along its axis, as the board's number is: TechDraw's
        // true DistanceX/Y is the 3D length between the two (Appendix A,
        // cad-core-006 ruling 1)
        let along_the_axis = matches!(
            in_view.drawn_as(),
            DimensionKind::DistanceX | DimensionKind::DistanceY
        ) && in_view.view_refs().len() == 2
            && in_view
                .view_refs()
                .iter()
                .all(|n| n.as_str().starts_with("Vertex"));
        drawing.dims.push(Dim {
            name: claim(d.name())?,
            page: page_of(view.sheet()).unwrap_or_default(),
            view: object_name(view.name()),
            // an angle is measured between the view's two edges, as drawn
            measured: if in_view.projected()
                || along_the_axis
                || in_view.drawn_as() == DimensionKind::Angle
            {
                Measured::Projected
            } else {
                Measured::True
            },
            // a thread's callout is written with its designation
            text: if let Some(designation) = in_view.callout() {
                DimText::Callout(designation.to_owned())
            } else if d.kind() == DimensionKind::Diameter && in_view.drawn_as() != d.kind() {
                DimText::Diameter
            } else {
                DimText::Value
            },
            label: d.offset().map(|(x, y)| [x, y]),
            kind: match in_view.drawn_as() {
                DimensionKind::Distance => DimKind::Distance,
                DimensionKind::DistanceX => DimKind::DistanceX,
                DimensionKind::DistanceY => DimKind::DistanceY,
                DimensionKind::Diameter => DimKind::Diameter,
                DimensionKind::Radius => DimKind::Radius,
                DimensionKind::Angle => DimKind::Angle,
                // drawn as the distance across its outline lines (above)
                DimensionKind::Thread => DimKind::DistanceY,
            },
            view_refs: in_view
                .view_refs()
                .iter()
                .map(|n| n.as_str().to_owned())
                .collect(),
            base,
            refs: in_view
                .refs()
                .iter()
                .map(|n| n.as_str().to_owned())
                .collect(),
        });
    }
    // a balloon is drawn once the board has placed it on its instance
    for id in board.iter::<BalloonId>() {
        let Some(b) = board.get(id) else {
            continue;
        };
        let (Some((tip, bubble)), Some(view)) = (b.placed(), board.get(b.view())) else {
            continue;
        };
        drawing.balloons.push(PageBalloon {
            name: claim(b.name())?,
            page: page_of(view.sheet()).unwrap_or_default(),
            view: object_name(view.name()),
            tip,
            bubble,
            text: b.item().to_string(),
            tbd: board
                .part_of(b.instance())
                .and_then(|p| board.get(p))
                .is_some_and(cad_board::api::assembly::Part::is_tbd),
        });
    }
    // each instance drawn alone in each view a balloon is in, so a balloon's
    // edge is the kernel's of its instance (cad-core-007 ruling 4)
    let mut ballooned: Vec<cad_board::api::drawing::ViewId> = board
        .iter::<BalloonId>()
        .into_iter()
        .filter_map(|b| board.get(b).map(|b| b.view()))
        .collect();
    ballooned.sort();
    ballooned.dedup();
    for view in ballooned {
        let Some(v) = board.get(view) else {
            continue;
        };
        for i in board.iter::<cad_board::api::assembly::InstanceId>() {
            let Some(instance) = board.get(i) else {
                continue;
            };
            let drawn = board
                .part_of(i)
                .and_then(|p| board.get(p))
                .is_some_and(|p| {
                    !matches!(
                        p.source(),
                        cad_board::api::assembly::PartSource::Tbd { envelope: None }
                    )
                });
            if drawn {
                drawing.own.push(OwnDrawing {
                    view: object_name(v.name()),
                    instance: instance.name().to_owned(),
                    link: object_name(instance.name()),
                });
            }
        }
    }
    for id in board.iter::<BomTableId>() {
        let Some(t) = board.get(id) else {
            continue;
        };
        let Some(bom) = board.get(t.bom()) else {
            continue;
        };
        let name = claim(t.name())?;
        // the sheet of cells it draws is an object of its own
        claim(&format!("{name}_cells"))?;
        let (cells, last, widths) = bom_cells(bom);
        drawing.tables.push(PageTable {
            name,
            page: page_of(t.sheet()).unwrap_or_default(),
            cells,
            last,
            widths,
            x: t.at()[0],
            y: t.at()[1],
            scale: TABLE_SCALE,
        });
    }
    for id in board.iter::<MarkId>() {
        let Some(m) = board.get(id) else {
            continue;
        };
        let shape = match m.kind() {
            MarkKind::Finish(_) => MarkShape::Finish,
            MarkKind::Datum(_) => MarkShape::Datum,
            MarkKind::Note(_) => MarkShape::Note,
            // a table, its rows the engine's: drawn as the bill's is
            MarkKind::Options => {
                let name = claim(m.name())?;
                claim(&format!("{name}_cells"))?;
                drawing.options.push(PageOptions {
                    name,
                    page: page_of(m.sheet()).unwrap_or_default(),
                    x: m.at()[0],
                    y: m.at()[1],
                });
                continue;
            }
        };
        drawing.marks.push(PageMark {
            name: claim(m.name())?,
            page: page_of(m.sheet()).unwrap_or_default(),
            view: m
                .view()
                .and_then(|v| board.get(v))
                .map(|v| object_name(v.name())),
            shape,
            text: m.kind().text().to_owned(),
            at: m.at(),
        });
    }
    for e in board
        .iter::<ExportId>()
        .into_iter()
        .filter_map(|e| board.get(e))
    {
        let path = e.path().to_owned();
        let page = |kind| match e.of() {
            Exported::Sheet(sheet) => Some(PageExport {
                page: page_of(sheet).unwrap_or_default(),
                kind,
                path: path.clone(),
            }),
            Exported::Solid(_) => None,
        };
        // a solid not built (it waits on a value) is not written out
        let end = board.cursors().last().unwrap_or_else(|| board.start());
        let built = |node| {
            matches!(
                board.feature_state(node, end),
                Some(FeatureState::Built(_) | FeatureState::Unpredicted(_))
            )
        };
        let solid = |kind| match e.of() {
            Exported::Solid(node) if built(node) => Some(SolidExport {
                object: board.label(node).map(object_name).unwrap_or_default(),
                kind,
                path: path.clone(),
            }),
            Exported::Solid(_) | Exported::Sheet(_) => None,
        };
        match e.format() {
            ExportFormat::Dxf => drawing.exports.extend(page(ExportKind::Dxf)),
            ExportFormat::Svg => drawing.exports.extend(page(ExportKind::Svg)),
            ExportFormat::Pdf => drawing.exports.extend(page(ExportKind::Pdf)),
            ExportFormat::Step => drawing.solid_exports.extend(solid(SolidFormat::Step)),
            ExportFormat::Stl => drawing.solid_exports.extend(solid(SolidFormat::Stl)),
            ExportFormat::Fcstd => drawing.solid_exports.extend(solid(SolidFormat::Fcstd)),
        }
    }
    Ok(drawing)
}

/// A bill of materials as a sheet of cells: each cell its text, the board's
/// rows (`Bom::rows`); the last cell the table shows; and each column's
/// width, to hold its longest text (`Bom::column_widths`).
type Cells = (Vec<(String, String)>, String, Vec<(String, u32)>);

fn bom_cells(bom: &Bom) -> Cells {
    let columns = ["A", "B", "C", "D", "E", "F"];
    let rows = bom.rows();
    let mut cells = Vec::new();
    for (r, values) in rows.iter().enumerate() {
        for (c, text) in columns.iter().zip(values) {
            // quoted, the sheet holds it as text: a number it would show
            // in its own format (`2.1` as `2.10`), not the board's
            cells.push((format!("{c}{}", r.saturating_add(1)), format!("'{text}")));
        }
    }
    let last = format!("F{}", rows.len());
    let widths = columns
        .iter()
        .zip(bom.column_widths())
        .map(|(name, px)| ((*name).to_owned(), px))
        .collect();
    (cells, last, widths)
}

/// An options table as the bill's is drawn (T7.5, cad-core-029-R5): a
/// header and a row a configuration — its name, its TCP, its whole mass and
/// its least support margin, as the engine gives them — in a sheet of cells.
pub fn options_table(o: &PageOptions, rows: &[[String; 4]]) -> PageTable {
    let columns = ["A", "B", "C", "D"];
    let header = [
        "CONFIGURATION".to_owned(),
        "TCP X, Y, Z mm".to_owned(),
        "MASS kg".to_owned(),
        "LEAST SUPPORT MARGIN mm".to_owned(),
    ];
    let mut cells = Vec::new();
    for (r, values) in std::iter::once(&header).chain(rows).enumerate() {
        for (c, text) in columns.iter().zip(values) {
            cells.push((format!("{c}{}", r.saturating_add(1)), format!("'{text}")));
        }
    }
    PageTable {
        name: o.name.clone(),
        page: o.page.clone(),
        cells,
        last: format!("D{}", rows.len().saturating_add(1)),
        widths: vec![
            ("A".to_owned(), 150),
            ("B".to_owned(), 190),
            ("C".to_owned(), 80),
            ("D".to_owned(), 300),
        ],
        x: o.x,
        y: o.y,
        scale: TABLE_SCALE,
    }
}

/// Lower a checked board and its program to the typed model. The body is
/// named `Part`; the caller may rename it.
pub fn lower(board: &Board, program: &Program) -> Result<Body, LowerError> {
    if !program.complete() {
        return Err(LowerError::Incomplete);
    }
    lower_prefix(board, program, program.items().len())
}

/// Lower the first `count` items of the history and nothing after them: what
/// can be run before a reference further on has been resolved.
pub fn lower_prefix(board: &Board, program: &Program, count: usize) -> Result<Body, LowerError> {
    // a program with holes (Law 12) lowers as far as it is determined: the
    // prefix must be the board's first nodes, every one with its numbers
    if count > program.items().len() {
        return Err(LowerError::PrefixTooLong {
            wanted: count,
            have: program.items().len(),
        });
    }
    let board_names: Vec<String> = board
        .names()
        .iter()
        .take(count)
        .map(|s| (*s).to_owned())
        .collect();
    let program_names: Vec<String> = program
        .labels()
        .iter()
        .take(count)
        .map(|s| (*s).to_owned())
        .collect();
    if board_names != program_names {
        return Err(LowerError::Mismatch {
            board: board_names,
            program: program_names,
        });
    }
    let end = board.cursors().last().unwrap_or_else(|| board.start());
    let mut used = HashSet::new();
    let mut bodies: Vec<BodyStart> = Vec::new();
    let mut sketches: Vec<Sketch> = Vec::new();
    let mut index: Vec<(String, usize)> = Vec::new();
    let mut features = Vec::new();
    for item in program.items().iter().take(count) {
        match item {
            Item::Sketch(s) => {
                let state = board
                    .find(s.label())
                    .and_then(|id| board.sketch_state(id, end));
                match state {
                    Some(SketchState::FullyConstrained | SketchState::Consumed) => {}
                    other @ (Some(
                        SketchState::Declared
                        | SketchState::Solved { .. }
                        | SketchState::RedundantOrDegenerate { .. },
                    )
                    | None) => {
                        return Err(LowerError::SketchNotConstrained {
                            label: s.label().to_owned(),
                            state: other,
                        });
                    }
                }
                let name = object_name(s.label());
                if !used.insert(name.clone()) {
                    return Err(LowerError::NameClash { name });
                }
                index.push((s.label().to_owned(), sketches.len()));
                sketches.push(lower_sketch(s, name, board, features.len())?);
            }
            Item::Feature(f) => {
                let state = board
                    .find(f.label())
                    .and_then(|id| board.feature_state(id, end));
                match state {
                    Some(FeatureState::Built(_) | FeatureState::Unpredicted(_)) => {}
                    Some(
                        FeatureState::Declared | FeatureState::Failed(_) | FeatureState::Suppressed,
                    )
                    | None => {
                        return Err(LowerError::FeatureNotBuilt {
                            label: f.label().to_owned(),
                        });
                    }
                }
                let name = object_name(f.label());
                if !used.insert(name.clone()) {
                    return Err(LowerError::NameClash { name });
                }
                if matches!(f.kind(), FeatureKind::Fillet | FeatureKind::Chamfer) {
                    features.push(lower_local(board, f, name)?);
                    continue;
                }
                if f.kind() == FeatureKind::Pattern {
                    features.push(lower_pattern(program, f, name, &index)?);
                    continue;
                }
                // a boolean, on its two operands' objects; the history goes
                // on in a body of its own whose base is what it makes (T4.3)
                if let Some((op, base, tool)) = f.operands() {
                    let op = match op {
                        SolidOp::Fuse => BooleanOp::Fuse,
                        SolidOp::Cut => BooleanOp::Cut,
                        SolidOp::Common => BooleanOp::Common,
                    };
                    features.push(Feature::Boolean {
                        name: name.clone(),
                        op,
                        base: object_name(base),
                        tool: object_name(tool),
                    });
                    bodies.push(BodyStart {
                        at: features.len(),
                        name: format!("{name}_body"),
                        base: Some(name),
                    });
                    continue;
                }
                // a solid read from a file, outside any body; the history goes
                // on in a body of its own whose base it is (T4.3)
                if let Some((path, hash)) = f.import() {
                    features.push(Feature::Import {
                        name: name.clone(),
                        path: path.to_owned(),
                        hash: hash.to_owned(),
                        solid: f.import_body(),
                    });
                    bodies.push(BodyStart {
                        at: features.len(),
                        name: format!("{name}_body"),
                        base: Some(name),
                    });
                    continue;
                }
                // a blank starts a body of its own, on nothing
                if f.blank() {
                    bodies.push(BodyStart {
                        at: features.len(),
                        name: format!("{name}_body"),
                        base: None,
                    });
                }
                let sketch = index
                    .iter()
                    .find(|(l, _)| *l == f.profile())
                    .map(|(_, i)| *i)
                    .ok_or_else(|| LowerError::UnknownProfile {
                        label: f.label().to_owned(),
                        profile: f.profile().to_owned(),
                    })?;
                features.push(lower_feature(board, f, name, sketch)?);
            }
        }
    }
    // the datums made within the prefix, each placed where the board says it
    // lies; one made after the last item of the prefix, which nothing in it can
    // use, waits until it is resolved
    let mut datums = Vec::new();
    for d in program.datums().iter().filter(|d| d.before() <= count) {
        let unresolved = || LowerError::UnresolvedDatum {
            label: d.label().to_owned(),
        };
        let id = board
            .iter::<DatumId>()
            .into_iter()
            .find(|id| board.get(*id).map(cad_board::api::select::Datum::name) == Some(d.label()))
            .ok_or_else(unresolved)?;
        let Some(f) = board.datum_frame(id) else {
            if d.before() == count && board.resolution(id).is_none() {
                continue;
            }
            return Err(unresolved());
        };
        let name = object_name(d.label());
        if !used.insert(name.clone()) {
            return Err(LowerError::NameClash { name });
        }
        datums.push(Datum {
            name,
            shape: match d.kind() {
                DatumKind::Plane => DatumShape::Plane,
                DatumKind::Axis | DatumKind::Origin | DatumKind::CoordinateSystem => {
                    DatumShape::Line
                }
            },
            placement: Placement {
                origin: f.origin(),
                x: f.u(),
                y: f.v(),
                z: f.n(),
            },
            after: program
                .items()
                .iter()
                .take(d.before())
                .filter(|i| matches!(i, Item::Feature(_)))
                .count(),
        });
    }
    // the drawing is of the finished part: only with the whole history, or
    // with as much of it as is determined, the rest waiting on queries (Law 12)
    let determined = board.first_blocked().map(|first| {
        program
            .labels()
            .iter()
            .take_while(|l| board.find(l).is_some_and(|n| n < first))
            .count()
    });
    let drawing = if count == program.items().len() || determined == Some(count) {
        lower_drawing(board, &mut used)?
    } else {
        Drawing::default()
    };
    // a sketch is made in the body of the feature that takes it: where it
    // was written before that body began, it is made as the body begins
    for (k, f) in features.iter().enumerate() {
        let start = bodies.iter().rev().find(|b| b.at <= k).map(|b| b.at);
        if let (Some(start), Some(s)) = (start, feature_sketch(f))
            && let Some(sketch) = sketches.get_mut(s)
        {
            sketch.after = sketch.after.max(start);
        }
    }
    let in_full: Vec<String> = features.iter().map(|f| f.name().to_owned()).collect();
    let valid_of = in_full.clone();
    Ok(Body {
        name: "Part".to_owned(),
        sketches,
        features,
        datums,
        bodies,
        drawing,
        in_full,
        valid_of,
    })
}
