//! The reference pack (the bridge from intent to realised topology, Law 10):
//! the selectors `top-of` to `around` and `centre-of` (`reference.dsl`), and what
//! each does: a reference made at a cursor, resolved where the facts allow.

use cad_board::api::{
    board::HistoryNode,
    core::{Ops, Order},
    kinds::FeatureKind,
};
use cad_board::api::{
    board::{BoardError, NodeId, Reference},
    kinds::TopologyKind,
    select::{Near, RefExpr, RefId, Resolution, resolve_at},
    shape::{Frame, FrameOrigin, NoFrame, Surface, face_frame},
};

use crate::lexicon::{Entry, Select};
use crate::problem::{NamedWhy, ProblemKind};
use crate::types::{Loc, Ty};

use crate::check::*;

impl Machine<'_> {
    /// A face a word works on: not refused, made at the tip if the word draws on it, and,
    /// once the kernel has resolved it, one planar face.
    pub(crate) fn check_face(&mut self, e: &Entry, face: RefId, loc: Loc, at_tip: bool) -> bool {
        if let Some(why) = self.board.ref_refusal(face) {
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(face),
                    why,
                    detail: self.board.describe_resolution(face),
                },
                loc,
            );
            return false;
        }
        let now = end(&self.board);
        if at_tip
            && self
                .board
                .get(face)
                .map(Reference::at)
                .is_some_and(|made| self.board.tip(made) != self.board.tip(now))
        {
            self.problem(
                ProblemKind::StaleReference {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(face),
                },
                loc,
            );
            return false;
        }
        if let Some(Resolution::Resolved(set)) = self.board.resolution(face) {
            let detail = match set.faces() {
                [only] => match only.surface {
                    Surface::Plane { .. } => None,
                    Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => {
                        Some("it is not planar".to_owned())
                    }
                },
                many => Some(format!("it resolved to {} faces", many.len())),
            };
            if let Some(detail) = detail {
                self.problem(
                    ProblemKind::NotOnePlanarFace {
                        word: e.name.clone(),
                        reference: self.board.describe_ref(face),
                        detail,
                    },
                    loc,
                );
                return false;
            }
        }
        true
    }

    /// The frame a face gives a sketch, once the kernel has shaped the face:
    /// `None` until then. The facts are the shapes the oracle reported.
    pub(crate) fn frame_of(
        &self,
        face: RefId,
        from: FrameOrigin,
    ) -> Result<Option<Frame>, NoFrame> {
        let (Some(Resolution::Resolved(set)), Some(oracle)) =
            (self.board.resolution(face), self.oracle)
        else {
            return Ok(None);
        };
        let shape = self
            .board
            .label(set.base())
            .and_then(|l| oracle.topology.shape(l));
        match (set.faces(), shape) {
            ([only], Some(shape)) => face_frame(only, shape, from).map(Some),
            _ => Ok(None),
        }
    }

    /// The refusal of a dress-up's edges operand, if it is Ambiguous or Lost.
    pub(crate) fn refused_edges(&self, e: &Entry) -> Option<ProblemKind> {
        let n = self.stack.len();
        let edges = self.stack.get(n.checked_sub(e.signature.inputs.len())?)?;
        let reference = edges.value.edges()?;
        let why = self.board.ref_refusal(reference)?;
        Some(ProblemKind::ReferenceRefused {
            word: e.name.clone(),
            reference: self.board.describe_ref(reference),
            why,
            detail: self.board.describe_resolution(reference),
        })
    }

    pub(crate) fn centre_of(&mut self, e: &Entry, args: &[Slot], loc: Loc) -> Option<Vec<Value>> {
        let [site] = args else {
            return None;
        };
        if self.mode == Mode::Infer {
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        let Some(face) = site.value.faces() else {
            return Some(vec![Value::Unknown]);
        };
        if !self.check_face(e, face, loc, false) {
            return None;
        }
        Some(vec![Value::Centre(face)])
    }

    /// A reference word: record what is asked of which feature, and push a
    /// handle to it. The kernel resolves it later; a reference that earlier
    /// resolved to several candidates, or to none, is not consumed.
    pub(crate) fn select(
        &mut self,
        e: &Entry,
        sel: Select,
        args: &[Slot],
        named: &[Named],
        loc: Loc,
    ) -> Option<Vec<Value>> {
        if self.mode == Mode::Infer {
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        let Some(arg) = args.first() else {
            return Some(vec![Value::Unknown]);
        };
        // of a projection group: the item that draws that side
        if arg.ty == Ty::Views {
            return Some(vec![self.group_item(sel, &arg.value, loc)]);
        }
        if let Some(expr) = self.turner(e, sel, args, named, loc) {
            return match expr {
                Some(expr) => self.add_ref(e, sel, expr, loc),
                None => Some(vec![Value::Unknown]),
            };
        }
        let inner = match sel {
            Select::EdgesOf => arg.value.faces(),
            Select::Filter(_) => arg.value.edges(),
            Select::TopOf
            | Select::BottomOf
            | Select::SidesOf
            | Select::Around
            | Select::WallsOf
            | Select::Facing(_)
            | Select::Swept(_)
            | Select::RidgesOf
            | Select::Between
            | Select::Union
            | Select::Kind(_)
            | Select::OfDiameter
            | Select::Nearest
            | Select::Extreme(_)
            | Select::Nth
            | Select::DressedBy
            | Select::FloorOf => None,
        };
        if let Some(inner) = inner
            && let Some(why) = self.board.ref_refusal(inner)
        {
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(inner),
                    why,
                    detail: self.board.describe_resolution(inner),
                },
                loc,
            );
            return None;
        }
        let expr = match (sel, arg.value.solid(), inner) {
            (Select::TopOf, Some(f), _) => RefExpr::TopOf(f),
            (Select::BottomOf, Some(f), _) => RefExpr::BottomOf(f),
            (Select::SidesOf, Some(f), _) => RefExpr::SidesOf(f),
            (Select::Around, Some(f), _) => RefExpr::Around(f),
            (Select::Facing(side), Some(f), _) => RefExpr::Facing(f, side),
            (Select::WallsOf, Some(f), _) => RefExpr::WallsOf(f),
            (Select::DressedBy, Some(f), _) => RefExpr::DressedBy(f),
            (Select::FloorOf, Some(f), _) => RefExpr::FloorOf(f),
            (Select::EdgesOf, _, Some(r)) => RefExpr::EdgesOf(r),
            (Select::Filter(o), _, Some(r)) => RefExpr::Filter(r, o),
            (Select::Swept(one), _, _) => match arg.value {
                Value::Swept(feature, first, count) => RefExpr::Swept {
                    feature,
                    first,
                    count,
                    one,
                },
                // every face of a solid read from a file: it swept nothing
                Value::Solid(feature)
                    if !one
                        && matches!(
                            self.board.get(feature),
                            Some(HistoryNode::Feature {
                                kind: FeatureKind::Import,
                                ..
                            })
                        ) =>
                {
                    RefExpr::Imported(feature)
                }
                // all the faces a feature swept from its sketch
                Value::Solid(feature) if !one => match self.swept_all(feature) {
                    Some((first, count)) => RefExpr::Swept {
                        feature,
                        first,
                        count,
                        one,
                    },
                    None => return Some(vec![Value::Unknown]),
                },
                Value::Element(_) => {
                    // drawn, not yet swept: nothing has its faces
                    self.problem(
                        ProblemKind::RefersTo {
                            word: e.name.clone(),
                            name: "an element of the open sketch".to_owned(),
                            expected: "an element a feature swept, named in its scope (`spindle.journal-1`)",
                        },
                        loc,
                    );
                    return None;
                }
                Value::Num(_)
                | Value::Point(..)
                | Value::Terminator(_)
                | Value::Plane(_)
                | Value::OpenSketch
                | Value::Sketch(_)
                | Value::Solid(_)
                | Value::Centre(_)
                | Value::Faces(_)
                | Value::Edges(_)
                | Value::Datum(_)
                | Value::Interface(_)
                | Value::Part(_)
                | Value::Instance(_)
                | Value::Site(..)
                | Value::Sheet(_)
                | Value::Views(_)
                | Value::View(_)
                | Value::Assembly
                | Value::Pending(_)
                | Value::Unknown
                | Value::Poison => return Some(vec![Value::Unknown]),
            },
            // the operand has no value to refer to (an unknown stand-in)
            (
                Select::TopOf
                | Select::BottomOf
                | Select::SidesOf
                | Select::Around
                | Select::WallsOf
                | Select::Facing(_)
                | Select::EdgesOf
                | Select::Filter(_)
                | Select::RidgesOf
                | Select::Between
                | Select::Union
                | Select::Kind(_)
                | Select::OfDiameter
                | Select::Nearest
                | Select::Extreme(_)
                | Select::Nth
                | Select::DressedBy
                | Select::FloorOf,
                _,
                _,
            ) => return Some(vec![Value::Unknown]),
        };
        self.add_ref(e, sel, expr, loc)
    }

    /// A reference made at the tip and pushed as a handle, resolved where
    /// the facts allow; or the problem that it may not be made.
    fn add_ref(&mut self, e: &Entry, sel: Select, expr: RefExpr, loc: Loc) -> Option<Vec<Value>> {
        let at = end(&self.board);
        match self.board.add(Reference::new(expr, at)) {
            Ok(id) => {
                // what it names waits on a value (Law 12): so does it, whatever
                // the kernel has drawn
                let waits = match expr {
                    RefExpr::TopOf(f)
                    | RefExpr::BottomOf(f)
                    | RefExpr::SidesOf(f)
                    | RefExpr::Around(f)
                    | RefExpr::WallsOf(f)
                    | RefExpr::Facing(f, _)
                    | RefExpr::Swept { feature: f, .. }
                    | RefExpr::DressedBy(f)
                    | RefExpr::FloorOf(f)
                    | RefExpr::Made(f)
                    | RefExpr::Imported(f) => self.board.blocked_by(f),
                    RefExpr::EdgesOf(r)
                    | RefExpr::Filter(r, _)
                    | RefExpr::RidgesOf(r)
                    | RefExpr::Between(r, _)
                    | RefExpr::Union(r, _)
                    | RefExpr::Nearest(r, _)
                    | RefExpr::Extreme(r, _)
                    | RefExpr::OfKind(r, _)
                    | RefExpr::OfDiameter(r, _)
                    | RefExpr::Nth(r, _, _) => match self.board.resolution(r) {
                        Some(Resolution::Pending(q)) => Some(q.clone()),
                        Some(
                            Resolution::Resolved(_)
                            | Resolution::Ambiguous(_)
                            | Resolution::Lost(_),
                        )
                        | None => None,
                    },
                    RefExpr::Tbd(_) | RefExpr::Exposed(_) => None,
                };
                if let Some(q) = waits {
                    if let Err(err) = self.board.set_resolution(id, Resolution::Pending(q)) {
                        self.board_problem(err, loc);
                        return None;
                    }
                } else if let Some(o) = self.oracle
                    && let Some(base) = self.board.resolves_at(id)
                    && base.index() <= o.nodes
                {
                    let resolution = resolve_at(&self.board, id, base, o.topology);
                    if let Err(err) = self.board.set_resolution(id, resolution) {
                        self.board_problem(err, loc);
                        return None;
                    }
                }
                Some(vec![match expr.kind() {
                    TopologyKind::Face => Value::Faces(id),
                    TopologyKind::Vertex
                    | TopologyKind::Edge
                    | TopologyKind::Wire
                    | TopologyKind::Shell
                    | TopologyKind::Solid
                    | TopologyKind::Compound => Value::Edges(id),
                }])
            }
            Err(BoardError::NotASweep(n) | BoardError::NotACut(n) | BoardError::NoFloor(n)) => {
                let expected = match sel {
                    Select::Around => "a pocket or a hole",
                    Select::DressedBy => "a fillet or a chamfer",
                    Select::FloorOf => "a blind pocket or a blind hole",
                    Select::Swept(_) => "a pad, a pocket, a revolve or a groove",
                    Select::RidgesOf
                    | Select::Between
                    | Select::Union
                    | Select::Kind(_)
                    | Select::OfDiameter
                    | Select::Nearest
                    | Select::Extreme(_)
                    | Select::Nth => "faces resolved at the tip",
                    Select::WallsOf => "a pocket or a hole, or a pattern of one",
                    Select::TopOf
                    | Select::BottomOf
                    | Select::SidesOf
                    | Select::Facing(_)
                    | Select::EdgesOf
                    | Select::Filter(_) => "a pad",
                };
                self.problem(
                    ProblemKind::RefersTo {
                        word: e.name.clone(),
                        name: self.board.label(n).unwrap_or("?").to_owned(),
                        expected,
                    },
                    loc,
                );
                None
            }
            Err(BoardError::StaleReference(r)) => {
                self.problem(
                    ProblemKind::StaleReference {
                        word: e.name.clone(),
                        reference: self.board.describe_ref(r),
                    },
                    loc,
                );
                None
            }
            Err(err) => {
                self.board_problem(err, loc);
                None
            }
        }
    }

    /// The turner's selectors (T4.2), over sets already made: `ridges-of`,
    /// `between`, `nearest`, `largest`, `smallest` and `from :nth`; `None`
    /// for any other selector, `Some(None)` where an operand has no value
    /// to refer to. An operand refused (Ambiguous, Lost) refuses the word.
    fn turner(
        &mut self,
        e: &Entry,
        sel: Select,
        args: &[Slot],
        named: &[Named],
        loc: Loc,
    ) -> Option<Option<RefExpr>> {
        let faces = |i: usize| args.get(i).and_then(|a| a.value.faces());
        let operands: Vec<RefId> = (0..args.len()).filter_map(faces).collect();
        for r in &operands {
            if let Some(why) = self.board.ref_refusal(*r) {
                self.problem(
                    ProblemKind::ReferenceRefused {
                        word: e.name.clone(),
                        reference: self.board.describe_ref(*r),
                        why,
                        detail: self.board.describe_resolution(*r),
                    },
                    loc,
                );
                return Some(None);
            }
        }
        let datum = args.get(1).and_then(|a| a.value.datum());
        Some(match sel {
            Select::RidgesOf => faces(0).map(RefExpr::RidgesOf),
            Select::Between => match (args.first(), args.get(1)) {
                // of two solids: the faces the boolean made of them kept of the tool
                (Some(a), Some(b)) if a.value.solid().is_some() || b.value.solid().is_some() => {
                    let (Some(a), Some(b)) = (a.value.solid(), b.value.solid()) else {
                        return Some(None);
                    };
                    match self.made_of(a, b) {
                        Some(op) => Some(RefExpr::Made(op)),
                        None => {
                            self.problem(
                                ProblemKind::Boolean {
                                    word: e.name.clone(),
                                    why: format!(
                                        "no boolean was made of `{}` and `{}`",
                                        self.board.label(a).unwrap_or("?"),
                                        self.board.label(b).unwrap_or("?")
                                    ),
                                },
                                loc,
                            );
                            return Some(None);
                        }
                    }
                }
                (Some(_) | None, Some(_) | None) => {
                    faces(0).zip(faces(1)).map(|(a, b)| RefExpr::Between(a, b))
                }
            },
            Select::Union => faces(0).zip(faces(1)).map(|(a, b)| RefExpr::Union(a, b)),
            Select::Nearest => match (faces(0), faces(1), datum) {
                (Some(a), Some(b), _) => Some(RefExpr::Nearest(a, Near::Faces(b))),
                (Some(a), None, Some(d)) => Some(RefExpr::Nearest(a, Near::Datum(d))),
                (Some(_) | None, Some(_) | None, Some(_) | None) => None,
            },
            Select::Extreme(largest) => faces(0).map(|a| RefExpr::Extreme(a, largest)),
            Select::Kind(kind) => faces(0).map(|a| RefExpr::OfKind(a, kind)),
            // the diameter to the micrometre, a whole number
            Select::OfDiameter => faces(0)
                .zip(
                    args.get(1)
                        .and_then(|d| d.value.num())
                        .filter(|d| *d > 0.0)
                        .and_then(|d| format!("{:.0}", d * 1000.0).parse::<u64>().ok()),
                )
                .map(|(a, d)| RefExpr::OfDiameter(a, d)),
            Select::Nth => {
                let n = named_num(named, "nth")
                    .filter(|n| *n >= 1.0 && n.fract() == 0.0)
                    .and_then(|n| format!("{n}").parse::<u32>().ok());
                match (faces(0), faces(1), n) {
                    (Some(a), Some(b), Some(n)) => Some(RefExpr::Nth(a, b, n)),
                    (Some(_) | None, Some(_) | None, None) => {
                        self.problem(
                            ProblemKind::NamedValue {
                                word: e.name.clone(),
                                key: "nth".to_owned(),
                                why: NamedWhy::Missing,
                            },
                            loc,
                        );
                        return Some(None);
                    }
                    (Some(_) | None, Some(_) | None, Some(_)) => None,
                }
            }
            Select::TopOf
            | Select::BottomOf
            | Select::SidesOf
            | Select::Around
            | Select::WallsOf
            | Select::Facing(_)
            | Select::EdgesOf
            | Select::Filter(_)
            | Select::Swept(_)
            | Select::DressedBy
            | Select::FloorOf => return None,
        })
    }

    /// The boolean made of `base` and `tool`, in that order, if one was.
    fn made_of(&self, base: NodeId, tool: NodeId) -> Option<NodeId> {
        let ops: Vec<NodeId> = self
            .board
            .steps()
            .into_iter()
            .filter(|n| {
                matches!(
                    self.board.get(*n),
                    Some(HistoryNode::Feature {
                        kind: FeatureKind::Boolean,
                        ..
                    })
                )
            })
            .collect();
        ops.into_iter()
            .find(|op| self.board.operands(*op) == Some((base, tool)))
    }

    /// The places of every element of the sketch a feature was made from.
    fn swept_all(&self, feature: NodeId) -> Option<(u32, u32)> {
        let label = self.board.label(feature)?;
        let sketch = self.program.items().iter().find_map(|i| match i {
            crate::program::Item::Feature(f) if f.label() == label => self.board.find(f.profile()),
            crate::program::Item::Feature(_) | crate::program::Item::Sketch(_) => None,
        })?;
        let places: Vec<u32> = self
            .board
            .elements(sketch)
            .iter()
            .map(|e| e.place())
            .collect();
        let first = *places.first()?;
        let count = u32::try_from(places.len()).ok()?;
        Some((first, count))
    }
}
