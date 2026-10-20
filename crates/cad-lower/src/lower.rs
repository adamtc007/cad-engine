//! Lowering: the checked board plus the program's numbers become the typed
//! model. Every constraint value is a number the tokens gave, passed through
//! untouched; the only derived numbers are starting positions for the solver
//! (the far corners of a rectangle, the radius of a circle), which the solver
//! then moves to satisfy the constraints. Nothing here asks the kernel.

use std::collections::HashSet;

use cad_board::api::{
    Board, FaceInfo, FeatureKind, FeatureState, RefId, Resolution, SketchState, Surface,
};
use cad_vocab::api::{
    Axis, FeatureItem, Item, PatternItem, PatternKind, Profile, ProfileKind, Program, SketchItem,
};

use crate::model::{Along, Body, Cons, Feature, Geom, Mm, Pos, Row, Sketch, Support};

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
    /// A point on exactly one axis: a zero distance constraint has no lowering yet.
    PointOnOneAxis { label: String },
    /// Two labels give one object name once made safe.
    NameClash { name: String },
    /// A feature names a profile sketch that is not in the program.
    UnknownProfile { label: String, profile: String },
    /// A fillet or chamfer works on edges that are not a Resolved reference: no
    /// edge reaches the kernel except as a Resolved set.
    UnresolvedEdges { label: String },
    /// A sketch is drawn on, or placed by, a face that is not one Resolved planar face.
    UnresolvedFace { label: String },
    /// A sketch on a face whose normal does not point up: the frame is not modelled (Law 8).
    FaceNotUp { label: String },
    /// Once the places are known, two profiles touch or overlap.
    ProfilesOverlap { label: String },
    /// Once the places are known, the profiles nest differently from how the
    /// board was told (and so predicted).
    NestingChanged { label: String },
    /// Asked for more of the history than there is.
    PrefixTooLong { wanted: usize, have: usize },
}

/// A label made safe as an object name: letters, digits and `_`.
fn object_name(label: &str) -> String {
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

/// Pin the point at `pos` of geometry `g` to (x, y): on the origin, or by two distances.
fn pin(g: usize, pos: Pos, at: (f64, f64), label: &str) -> Result<Vec<Cons>, LowerError> {
    match at {
        (x, y) if x == 0.0 && y == 0.0 => Ok(vec![Cons::AtOrigin(g, pos)]),
        (x, y) if x == 0.0 || y == 0.0 => Err(LowerError::PointOnOneAxis {
            label: label.to_owned(),
        }),
        (x, y) => Ok(vec![
            Cons::OffsetX(g, pos, Mm(x)),
            Cons::OffsetY(g, pos, Mm(y)),
        ]),
    }
}

/// The one planar face a Resolved reference names, with the object it belongs to.
fn one_face(board: &Board, label: &str, r: RefId) -> Result<(String, FaceInfo), LowerError> {
    let unresolved = || LowerError::UnresolvedFace {
        label: label.to_owned(),
    };
    let Some(Resolution::Resolved(set)) = board.ref_resolution(r) else {
        return Err(unresolved());
    };
    match set.faces.as_slice() {
        [only] if matches!(only.surface, Surface::Plane { .. }) => {
            let base = board
                .label(set.base)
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
    // where it is drawn, and where the origin of its frame then lies
    let (support, after, frame_z) = match item.support {
        None => (Support::Plane, features_before, item.offset),
        Some(r) => {
            let (base, face) = one_face(board, &item.label, r)?;
            let Surface::Plane { normal, offset } = face.surface else {
                return Err(LowerError::FaceNotUp {
                    label: item.label.clone(),
                });
            };
            if (normal[2] - 1.0).abs() > 1e-7 {
                return Err(LowerError::FaceNotUp {
                    label: item.label.clone(),
                });
            }
            (
                Support::Face {
                    base,
                    face: face.name.as_str().to_owned(),
                },
                features_before,
                offset + item.offset,
            )
        }
    };
    // places the kernel's shapes give: the centre of a face, in the frame of the sketch.
    // The frame of a sketch on an up-facing plane is the world's X and Y, so it is x and y.
    let mut profiles = Vec::with_capacity(item.profiles.len());
    for p in &item.profiles {
        let mut p = *p;
        if let Some(r) = p.centre_of {
            let (_, face) = one_face(board, &item.label, r)?;
            p.at = (face.centre[0], face.centre[1]);
        }
        profiles.push(p);
    }
    // the places were not all known when the sketch was checked: ask again
    if item.profiles.iter().any(|p| p.centre_of.is_some()) {
        let mut parents: Vec<Option<usize>> = Vec::new();
        for (i, p) in profiles.iter().enumerate() {
            let parent =
                p.place(&profiles[..i], &parents)
                    .map_err(|_| LowerError::ProfilesOverlap {
                        label: item.label.clone(),
                    })?;
            parents.push(parent);
        }
        if parents != item.parents {
            return Err(LowerError::NestingChanged {
                label: item.label.clone(),
            });
        }
    }
    let mut geom = Vec::new();
    let mut cons = Vec::new();
    for p in &profiles {
        let base = geom.len();
        let Profile { kind, at, .. } = *p;
        match kind {
            ProfileKind::Rect { w, h } => {
                let (x, y) = at;
                geom.extend([
                    Geom::Line {
                        a: (x, y),
                        b: (x + w, y),
                    },
                    Geom::Line {
                        a: (x + w, y),
                        b: (x + w, y + h),
                    },
                    Geom::Line {
                        a: (x + w, y + h),
                        b: (x, y + h),
                    },
                    Geom::Line {
                        a: (x, y + h),
                        b: (x, y),
                    },
                ]);
                cons.extend([
                    Cons::Coincident(base, End, base + 1, Start),
                    Cons::Coincident(base + 1, End, base + 2, Start),
                    Cons::Coincident(base + 2, End, base + 3, Start),
                    Cons::Coincident(base + 3, End, base, Start),
                    Cons::Horizontal(base),
                    Cons::Horizontal(base + 2),
                    Cons::Vertical(base + 1),
                    Cons::Vertical(base + 3),
                ]);
                cons.extend(pin(base, Start, at, &item.label)?);
                cons.push(Cons::LengthX(base, Mm(w)));
                cons.push(Cons::LengthY(base + 1, Mm(h)));
            }
            ProfileKind::Circle { d } => {
                geom.push(Geom::Circle {
                    c: at,
                    r: Mm(d / 2.0),
                });
                cons.push(Cons::Diameter(base, Mm(d)));
                cons.extend(pin(base, Pos::Centre, at, &item.label)?);
            }
        }
    }
    Ok(Sketch {
        name,
        z: Mm(item.offset),
        geom,
        cons,
        support,
        after,
        frame_z: Mm(frame_z),
    })
}

fn lower_feature(
    board: &Board,
    item: &FeatureItem,
    name: String,
    sketch: usize,
) -> Result<Feature, LowerError> {
    if let (FeatureKind::Pocket, Some(r)) = (item.kind, item.up_to) {
        let (base, face) = one_face(board, &item.label, r)?;
        return Ok(Feature::PocketUpTo {
            name,
            sketch,
            base,
            face: face.name.as_str().to_owned(),
        });
    }
    match (item.kind, item.length) {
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
        (
            FeatureKind::Pad
            | FeatureKind::Hole
            | FeatureKind::Revolve
            | FeatureKind::Loft
            | FeatureKind::Sweep
            | FeatureKind::Fillet
            | FeatureKind::Chamfer
            | FeatureKind::Pattern
            | FeatureKind::Mirror,
            _,
        ) => Err(LowerError::Unsupported {
            label: item.label.clone(),
            kind: item.kind,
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
        label: item.label.clone(),
        kind: item.kind,
    };
    let find = |label: &str| {
        program.items.iter().find_map(|i| match i {
            Item::Feature(f) if f.label == label => Some(f),
            Item::Feature(_) | Item::Sketch(_) => None,
        })
    };
    // the patterns from the outermost in, down to the feature they repeat
    let mut steps = Vec::new();
    let mut root = item;
    while let Some(p) = &root.pattern {
        steps.push(p);
        root = find(&p.source).ok_or_else(unsupported)?;
    }
    steps.reverse();
    if root.kind != FeatureKind::Pocket {
        return Err(unsupported());
    }
    let direction = index
        .iter()
        .find(|(l, _)| *l == root.profile)
        .map(|(_, i)| *i)
        .ok_or_else(unsupported)?;
    let original = object_name(&root.label);
    let row = |p: &&PatternItem| match p.kind {
        PatternKind::Linear { along, spacing } => match along {
            Axis::X => Some(Row {
                along: Along::X,
                spacing: Mm(spacing),
                occurrences: p.count,
            }),
            Axis::Y => Some(Row {
                along: Along::Y,
                spacing: Mm(spacing),
                occurrences: p.count,
            }),
            Axis::Z => None,
        },
        PatternKind::Polar => None,
    };
    match steps.as_slice() {
        [only] => match only.kind {
            PatternKind::Polar => Ok(Feature::PolarPattern {
                name,
                original,
                direction,
                angle: FULL_TURN,
                occurrences: only.count,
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
        label: item.label.clone(),
    };
    let reference = item.edges.ok_or_else(unresolved)?;
    let Some(Resolution::Resolved(set)) = board.ref_resolution(reference) else {
        return Err(unresolved());
    };
    let base = board
        .label(set.base)
        .map(object_name)
        .ok_or_else(unresolved)?;
    let edges: Vec<String> = set.names.iter().map(|n| n.as_str().to_owned()).collect();
    let size = Mm(item.length.ok_or_else(unresolved)?);
    Ok(match item.kind {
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
        | FeatureKind::Loft
        | FeatureKind::Sweep
        | FeatureKind::Fillet
        | FeatureKind::Pattern
        | FeatureKind::Mirror => Feature::Fillet {
            name,
            base,
            edges,
            radius: size,
        },
    })
}

/// Lower a checked board and its program to the typed model. The body is
/// named `Part`; the caller may rename it.
pub fn lower(board: &Board, program: &Program) -> Result<Body, LowerError> {
    lower_prefix(board, program, program.items.len())
}

/// Lower the first `count` items of the history and nothing after them: what
/// can be run before a reference further on has been resolved.
pub fn lower_prefix(board: &Board, program: &Program, count: usize) -> Result<Body, LowerError> {
    if !program.complete {
        return Err(LowerError::Incomplete);
    }
    if count > program.items.len() {
        return Err(LowerError::PrefixTooLong {
            wanted: count,
            have: program.items.len(),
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
    let mut sketches: Vec<Sketch> = Vec::new();
    let mut index: Vec<(String, usize)> = Vec::new();
    let mut features = Vec::new();
    for item in program.items.iter().take(count) {
        match item {
            Item::Sketch(s) => {
                let state = board
                    .find(&s.label)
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
                            label: s.label.clone(),
                            state: other,
                        });
                    }
                }
                let name = object_name(&s.label);
                if !used.insert(name.clone()) {
                    return Err(LowerError::NameClash { name });
                }
                index.push((s.label.clone(), sketches.len()));
                sketches.push(lower_sketch(s, name, board, features.len())?);
            }
            Item::Feature(f) => {
                let state = board
                    .find(&f.label)
                    .and_then(|id| board.feature_state(id, end));
                match state {
                    Some(FeatureState::Built(_) | FeatureState::Unpredicted(_)) => {}
                    Some(
                        FeatureState::Declared | FeatureState::Failed(_) | FeatureState::Suppressed,
                    )
                    | None => {
                        return Err(LowerError::FeatureNotBuilt {
                            label: f.label.clone(),
                        });
                    }
                }
                let name = object_name(&f.label);
                if !used.insert(name.clone()) {
                    return Err(LowerError::NameClash { name });
                }
                if matches!(f.kind, FeatureKind::Fillet | FeatureKind::Chamfer) {
                    features.push(lower_local(board, f, name)?);
                    continue;
                }
                if f.kind == FeatureKind::Pattern {
                    features.push(lower_pattern(program, f, name, &index)?);
                    continue;
                }
                let sketch = index
                    .iter()
                    .find(|(l, _)| *l == f.profile)
                    .map(|(_, i)| *i)
                    .ok_or_else(|| LowerError::UnknownProfile {
                        label: f.label.clone(),
                        profile: f.profile.clone(),
                    })?;
                features.push(lower_feature(board, f, name, sketch)?);
            }
        }
    }
    Ok(Body {
        name: "Part".to_owned(),
        sketches,
        features,
    })
}
