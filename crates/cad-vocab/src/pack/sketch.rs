//! The sketch pack (layer 4): `xy`, `sketch`, `end-sketch`, `rect`, `circle`,
//! `origin` and `at` (`sketch.dsl`), and what each does: the open sketch, its
//! profiles and their DoF, and the sketch put on the board when it closes.

use cad_board::api::Ops;
use cad_board::api::{
    Datum, EdgeKind, Frame, FrameOrigin, NoFrame, NodeFact, NodeId, ProfileShape, Query,
    Resolution, SketchDof, SketchState, Unsupported,
};

use crate::geom::{Misplaced, Profile};
use crate::lexicon::Entry;
use crate::problem::{NamedWhy, ProblemKind};
use crate::program::{Item, SketchItem};
use crate::types::{Loc, Plane, Ty};

use crate::check::*;

impl Machine<'_> {
    pub(crate) fn push_plane(&mut self, plane: Plane) -> Option<Vec<Value>> {
        Some(vec![Value::Plane(plane)])
    }

    pub(crate) fn open_sketch(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
        name: Option<(String, Loc)>,
        named: &[Named],
    ) -> Option<Vec<Value>> {
        let [on] = args else {
            return None;
        };
        if let Some(open) = &self.open {
            let n = open.name.clone();
            self.problem(ProblemKind::SketchOpen(n), loc);
            return None;
        }
        let Some((name, name_loc)) = name else {
            self.problem(
                ProblemKind::NameMissing {
                    word: e.name.clone(),
                },
                loc,
            );
            self.open_broken(String::new(), loc);
            return None;
        };
        let path = self.path(&name);
        if self.lex.get(&name).is_some() || self.defs.contains_key(&name) {
            self.open_broken(path, name_loc);
            self.problem(ProblemKind::ReservedName(name), name_loc);
            return None;
        }
        if let Some(clash) = self.clash(&path) {
            self.open_broken(path.clone(), name_loc);
            self.problem(clash, name_loc);
            return None;
        }
        // on a face: it must be one planar face, made at the tip; its frame
        // is the face's, from its centre or the corner `:from` states
        let datum = on.value.datum();
        if let Some(d) = datum
            && let Some(why) = self.board.datum_refusal(d)
        {
            let face = self.board.get(d).and_then(Datum::from)?;
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(face),
                    why,
                    detail: self.board.describe_resolution(face),
                },
                loc,
            );
            self.open_broken(path, name_loc);
            return None;
        }
        // on a datum plane, the face it was made from is what the sketch waits on
        let support = on
            .value
            .faces()
            .or_else(|| datum.and_then(|d| self.board.get(d).and_then(Datum::from)));
        let from = named_name(named, "from").and_then(FrameOrigin::parse);
        let frame = match (support, datum) {
            (_, Some(d)) => self.board.datum_frame(d),
            (support, None) => match support {
                Some(face) => {
                    if !self.check_face(e, face, loc, true) {
                        self.open_broken(path, name_loc);
                        return None;
                    }
                    match self.frame_of(face, from.unwrap_or(FrameOrigin::Centre)) {
                        Ok(frame) => frame,
                        Err(why) => {
                            let detail = match why {
                                NoFrame::NotPlanar => "it is not planar".to_owned(),
                                NoFrame::NoSuchCorner(c) => {
                                    format!("it has no {} corner", c.name())
                                }
                            };
                            self.problem(
                                ProblemKind::NotOnePlanarFace {
                                    word: e.name.clone(),
                                    reference: self.board.describe_ref(face),
                                    detail,
                                },
                                loc,
                            );
                            self.open_broken(path, name_loc);
                            return None;
                        }
                    }
                }
                None => {
                    if from.is_some() {
                        // a plane has no corners: its frame is its own
                        self.problem(
                            ProblemKind::NamedValue {
                                word: e.name.clone(),
                                key: "from".to_owned(),
                                why: NamedWhy::Unknown,
                            },
                            loc,
                        );
                    }
                    Some(Frame::xy(0.0))
                }
            },
        };
        self.labelled = true;
        self.open = Some(Open {
            name: path,
            loc: name_loc,
            dof: SketchDof::default(),
            profiles: Vec::new(),
            parents: Vec::new(),
            offset: named_num(named, "at"),
            broken: false,
            problems_from: self.problems.len(),
            support,
            frame,
            hole_centre: None,
            hole: named_hole(named)
                .map(|(key, ty, at)| {
                    let sketch = self.path(&name);
                    (
                        Query {
                            missing: format!("the `:{key}` of sketch `{sketch}`"),
                            node: sketch,
                            kind: ty.name(),
                        },
                        at,
                    )
                })
                .or_else(|| match datum.and_then(|d| self.board.resolution(d)) {
                    Some(Resolution::Pending(q)) => Some((q.clone(), loc)),
                    Some(
                        Resolution::Resolved(_) | Resolution::Ambiguous(_) | Resolution::Lost(_),
                    )
                    | None => None,
                }),
        });
        Some(vec![Value::OpenSketch])
    }

    pub(crate) fn close_sketch(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let [given] = args else {
            return None;
        };
        if self.open.is_none() {
            self.problem(
                ProblemKind::NoOpenSketch {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        }
        if matches!(given.value, Value::Sketch(_)) {
            self.problem(ProblemKind::SketchClosed, loc);
            return None;
        }
        let open = self.open.take()?;
        if open.broken {
            self.record_errored(&open);
            if !open.name.is_empty() {
                self.names
                    .entry(open.name)
                    .or_insert_with(|| Slot::poison(Ty::Sketch));
            }
            return Some(Vec::new());
        }
        if open.profiles.is_empty() {
            self.problem(ProblemKind::EmptySketch(open.name), loc);
            return None;
        }
        let value = match self.mode {
            Mode::Infer => Value::Unknown,
            Mode::Check => Value::Sketch(self.put_sketch(&open, loc)?),
        };
        self.names.insert(
            open.name,
            Slot {
                ty: Ty::Sketch,
                value,
            },
        );
        Some(Vec::new())
    }

    pub(crate) fn rect(&mut self, e: &Entry, args: &[Slot], loc: Loc) -> Option<Vec<Value>> {
        let [corner, width, height] = args else {
            return None;
        };
        self.note_hole(e, args, &["corner", "width", "height"]);
        let width_ok = self.positive(&e.name, "width", width, loc);
        let height_ok = self.positive(&e.name, "height", height, loc);
        if !(width_ok && height_ok) {
            return None;
        }
        let at = corner.value.point();
        let centre = corner.value.centre();
        let geom = match (at, centre, width.value.num(), height.value.num()) {
            (Some(at), _, Some(w), Some(h)) => Some(Profile::rect(at, w, h)),
            (None, Some(face), Some(w), Some(h)) => Some(Profile::rect_at(face, w, h)),
            _ => None,
        };
        let at_origin = centre.is_none() && at.is_none_or(|(x, y)| x == 0.0 && y == 0.0);
        self.profile(e, loc, ProfileShape::Polygon { sides: 4 }, geom, |d| {
            rect_dof(d, at_origin)
        })
    }

    pub(crate) fn circle(&mut self, e: &Entry, args: &[Slot], loc: Loc) -> Option<Vec<Value>> {
        let [point, diameter] = args else {
            return None;
        };
        self.note_hole(e, args, &["centre", "diameter"]);
        if diameter.value.hole().is_some()
            && let Some(open) = self.open.as_mut()
            && open.hole_centre.is_none()
        {
            open.hole_centre = match (point.value.point(), point.value.centre()) {
                (Some((x, y)), _) => Some(HoleCentre::At(x, y)),
                (None, Some(face)) => Some(HoleCentre::Of(face)),
                (None, None) => None,
            };
        }
        if !self.positive(&e.name, "diameter", diameter, loc) {
            return None;
        }
        let at = point.value.point();
        let centre = point.value.centre();
        let geom = match (at, centre, diameter.value.num()) {
            (Some(at), _, Some(d)) => Some(Profile::circle(at, d)),
            (None, Some(face), Some(d)) => Some(Profile::circle_about(face, d)),
            _ => None,
        };
        let at_origin = centre.is_none() && at.is_none_or(|(x, y)| x == 0.0 && y == 0.0);
        self.profile(e, loc, ProfileShape::Circle, geom, |d| {
            circle_dof(d, at_origin)
        })
    }

    pub(crate) fn push_origin(&mut self) -> Option<Vec<Value>> {
        Some(vec![Value::Point(0.0, 0.0)])
    }

    pub(crate) fn make_point(&mut self, args: &[Slot]) -> Option<Vec<Value>> {
        let [along_x, along_y] = args else {
            return None;
        };
        Some(vec![match (along_x.value.num(), along_y.value.num()) {
            (Some(x), Some(y)) => Value::Point(x, y),
            _ if args.iter().any(|a| a.value.is_poison()) => Value::Poison,
            // a point with a coordinate not given is a point not given
            _ => match args.iter().find_map(|a| a.value.hole()) {
                Some(at) => Value::Pending(at),
                None => Value::Unknown,
            },
        }])
    }

    /// Open a sketch that swallows what follows it, after its `sketch` was refused.
    pub(crate) fn open_broken(&mut self, name: String, loc: Loc) {
        if self.open.is_none() {
            self.open = Some(Open {
                name,
                loc,
                dof: SketchDof::default(),
                profiles: Vec::new(),
                parents: Vec::new(),
                offset: None,
                hole: None,
                hole_centre: None,
                broken: true,
                problems_from: self.problems.len(),
                support: None,
                frame: None,
            });
        }
    }

    /// A profile word given a `?`: the open sketch holds the first such hole,
    /// named by what it is (`the diameter of circle 1 in sketch `centre``).
    pub(crate) fn note_hole(&mut self, e: &Entry, args: &[Slot], what: &[&str]) {
        let Some((i, held, at)) = args
            .iter()
            .enumerate()
            .find_map(|(i, a)| a.value.hole().map(|at| (i, a, at)))
        else {
            return;
        };
        let Some(open) = self.open.as_mut() else {
            return;
        };
        if open.hole.is_none() {
            open.hole = Some((
                Query {
                    node: open.name.clone(),
                    missing: format!(
                        "the {} of {} {} in sketch `{}`",
                        what.get(i).copied().unwrap_or("value"),
                        e.name,
                        // numbered from one; bounded by the source's tokens, never saturates
                        open.profiles.len().saturating_add(1),
                        open.name
                    ),
                    kind: held.ty.name(),
                },
                at,
            ));
        }
    }

    pub(crate) fn profile(
        &mut self,
        e: &Entry,
        loc: Loc,
        shape: ProfileShape,
        geom: Option<Profile>,
        dof: impl FnOnce(SketchDof) -> Result<SketchDof, Unsupported>,
    ) -> Option<Vec<Value>> {
        let Some(open) = self.open.as_ref() else {
            self.problem(
                ProblemKind::NoOpenSketch {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        // where it goes among the profiles so far: a new outline, or a hole in one.
        // A profile placed by the centre of a face has no place to compare until
        // the kernel has shaped it: it is taken as a hole in the first outline,
        // and lowering looks again.
        let known: Option<Vec<Profile>> = open.profiles.iter().map(|(_, g)| *g).collect();
        let parent = match (geom, known) {
            (Some(g), Some(placed))
                if g.centre_of.is_none() && placed.iter().all(|p| p.centre_of.is_none()) =>
            {
                match g.place(&placed, &open.parents) {
                    Ok(parent) => parent,
                    Err(Misplaced) => {
                        self.problem(ProblemKind::ProfilesOverlap, loc);
                        return None;
                    }
                }
            }
            _ => (!open.profiles.is_empty()).then_some(0),
        };
        match dof(open.dof) {
            Ok(d) => {
                if let Some(sketch) = self.open.as_mut() {
                    sketch.dof = d;
                    sketch.profiles.push((shape, geom));
                    sketch.parents.push(parent);
                }
                Some(Vec::new())
            }
            Err(refused) => {
                self.problem(ProblemKind::Unsupported(refused.kind()), loc);
                None
            }
        }
    }

    /// A closed sketch goes on the board, predicted solved by its DoF ledger.
    pub(crate) fn put_sketch(&mut self, open: &Open, loc: Loc) -> Option<NodeId> {
        let label = open.name.clone();
        if self.board.find(&label).is_some() {
            self.problem(ProblemKind::NameTaken(label), loc);
            return None;
        }
        let id = self.board.add_sketch(label.clone(), open.dof);
        // a `?` in it is a query on the board; what it is drawn on or about, it waits on
        let mut done = match &open.hole {
            Some((query, at)) => {
                self.hole_locs.push((id, *at));
                self.board.record_fact(id, NodeFact::Pending(query.clone()))
            }
            None => Ok(()),
        };
        let placed_by = open.support.into_iter().chain(
            open.profiles
                .iter()
                .filter_map(|(_, g)| g.and_then(|p| p.centre_of)),
        );
        for r in placed_by.collect::<Vec<_>>() {
            done = done.and_then(|()| self.board.link(EdgeKind::ReferencesFace, id, r));
        }
        for ((shape, _), parent) in open.profiles.iter().zip(&open.parents) {
            done = done.and_then(|()| {
                self.board.record_fact(
                    id,
                    NodeFact::Profile {
                        shape: *shape,
                        hole_in: *parent,
                    },
                )
            });
        }
        let done = done.and_then(|()| self.board.record_solve(id, open.dof.remaining()));
        // the axis of a circle whose diameter waits on a value: where a
        // dimension waiting on it is drawn
        if open.hole.is_some()
            && let (Some(frame), Some(lift)) = (open.frame, open.offset)
        {
            let frame = frame.lifted(lift);
            let centre = match open.hole_centre {
                Some(HoleCentre::At(x, y)) => Some(frame.point(x, y)),
                Some(HoleCentre::Of(face)) => self
                    .frame_of(face, FrameOrigin::Centre)
                    .ok()
                    .flatten()
                    .map(|f| f.origin()),
                None => None,
            };
            if let Some(point) = centre {
                self.hole_axes.push((label.clone(), point, frame.n()));
            }
        }
        // where it lies: its face's frame (or the plane's), lifted by `:at`
        let done = match (open.frame, open.offset) {
            (Some(frame), Some(at)) => done.and_then(|()| {
                self.board
                    .record_fact(id, NodeFact::Frame(frame.lifted(at)))
            }),
            _ => done,
        };
        match done {
            Ok(()) => {
                let profiles: Option<Vec<Profile>> =
                    open.profiles.iter().map(|(_, g)| *g).collect();
                // a circle whose diameter is the `?`, its place known and the
                // rest of the sketch given: what bounds the diameter is asked of it
                if let (Some((q, _)), Some(centre), Some(offset)) =
                    (&open.hole, open.hole_centre, open.offset)
                    && q.kind == Ty::Diameter.name()
                {
                    let held: Option<Vec<Profile>> = open
                        .profiles
                        .iter()
                        .map(|(_, g)| match (g, centre) {
                            (Some(g), _) => Some(*g),
                            (None, HoleCentre::At(x, y)) => Some(Profile::circle((x, y), 0.0)),
                            (None, HoleCentre::Of(face)) => Some(Profile::circle_about(face, 0.0)),
                        })
                        .collect();
                    let unknowns = open.profiles.iter().filter(|(_, g)| g.is_none()).count();
                    if let (Some(held_profiles), 1) = (held, unknowns) {
                        self.held_sketches.push((
                            id,
                            SketchItem {
                                label: label.clone(),
                                offset,
                                profiles: held_profiles,
                                parents: open.parents.clone(),
                                support: open.support,
                            },
                        ));
                    }
                }
                match (open.offset, profiles) {
                    _ if open.hole.is_some() => self.program.complete = false,
                    (Some(offset), Some(profiles)) => {
                        self.program.items.push(Item::Sketch(SketchItem {
                            label: label.clone(),
                            offset,
                            profiles,
                            parents: open.parents.clone(),
                            support: open.support,
                        }));
                    }
                    _ => self.program.complete = false,
                }
                self.sketch_labels.insert(id, label);
                Some(id)
            }
            Err(e) => {
                self.board_problem(e, loc);
                None
            }
        }
    }

    /// The sketch a pad or pocket was given, if it is free and fully constrained.
    pub(crate) fn free_sketch(&mut self, slot: &Slot, loc: Loc) -> Option<NodeId> {
        match &slot.value {
            Value::Sketch(id) => match self.board.sketch_state(*id, end(&self.board)) {
                Some(SketchState::FullyConstrained) => Some(*id),
                other @ (Some(
                    SketchState::Declared
                    | SketchState::Solved { .. }
                    | SketchState::RedundantOrDegenerate { .. }
                    | SketchState::Consumed,
                )
                | None) => {
                    self.problem(ProblemKind::SketchNotFree { state: other }, loc);
                    None
                }
            },
            Value::OpenSketch => {
                self.problem(ProblemKind::SketchStillOpen, loc);
                None
            }
            Value::Num(_)
            | Value::Point(..)
            | Value::Terminator(_)
            | Value::Plane(_)
            | Value::Faces(_)
            | Value::Edges(_)
            | Value::Centre(_)
            | Value::Solid(_)
            | Value::Datum(_)
            | Value::Interface(_)
            | Value::Part(_)
            | Value::Instance(_)
            | Value::Site(..)
            | Value::Sheet(_)
            | Value::View(_)
            | Value::Assembly
            | Value::Views(_)
            | Value::Pending(_)
            | Value::Unknown
            | Value::Poison => None,
        }
    }
}
