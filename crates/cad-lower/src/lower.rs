//! Lowering: the checked board plus the program's numbers become the typed
//! model. Every constraint value is a number the tokens gave, passed through
//! untouched; the only derived numbers are starting positions for the solver
//! (the far corners of a rectangle, the radius of a circle), which the solver
//! then moves to satisfy the constraints. Nothing here asks the kernel.

use std::collections::HashSet;

use cad_board::api::{Board, FeatureKind, FeatureState, SketchState};
use cad_vocab::api::{FeatureItem, Item, Profile, ProfileKind, Program, SketchItem};

use crate::model::{Body, Cons, Feature, Geom, Mm, Pos, Sketch};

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

fn lower_sketch(item: &SketchItem, name: String) -> Result<Sketch, LowerError> {
    use Pos::{End, Start};
    let mut geom = Vec::new();
    let mut cons = Vec::new();
    for p in &item.profiles {
        let base = geom.len();
        let Profile { kind, at } = *p;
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
    })
}

fn lower_feature(item: &FeatureItem, name: String, sketch: usize) -> Result<Feature, LowerError> {
    match (item.kind, item.length) {
        (FeatureKind::Pad, Some(length)) => Ok(Feature::Pad {
            name,
            sketch,
            length: Mm(length),
        }),
        (FeatureKind::Pocket, _) => Ok(Feature::PocketThrough { name, sketch }),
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

/// Lower a checked board and its program to the typed model. The body is
/// named `Part`; the caller may rename it.
pub fn lower(board: &Board, program: &Program) -> Result<Body, LowerError> {
    if !program.complete {
        return Err(LowerError::Incomplete);
    }
    let board_names: Vec<String> = board.names().iter().map(|s| (*s).to_owned()).collect();
    let program_names: Vec<String> = program.labels().iter().map(|s| (*s).to_owned()).collect();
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
    for item in &program.items {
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
                sketches.push(lower_sketch(s, name)?);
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
                let sketch = index
                    .iter()
                    .find(|(l, _)| *l == f.profile)
                    .map(|(_, i)| *i)
                    .ok_or_else(|| LowerError::UnknownProfile {
                        label: f.label.clone(),
                        profile: f.profile.clone(),
                    })?;
                features.push(lower_feature(f, name, sketch)?);
            }
        }
    }
    Ok(Body {
        name: "Part".to_owned(),
        sketches,
        features,
    })
}
