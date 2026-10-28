//! The sketch pack (layer 4): `xy`, `sketch`, `end-sketch`, `rect`, `circle`,
//! `line`, `arc`, `origin` and `at` (`sketch.dsl`), and what each does: the
//! open sketch, its profiles and their DoF, the elements they are drawn
//! with and their names, and the sketch put on the board when it closes.
//! A repeat in the sketch (`lobe 5 off polar :about z`) is the feature
//! pack's word with an element in place of a feature (T4.2).

use cad_board::api::core::Ops;
use cad_board::api::{
    board::{NodeFact, NodeId, SketchState},
    kinds::EdgeKind,
    ledger::{ProfileShape, SketchDof, Unsupported},
    select::{Datum, Query, Resolution},
    shape::{ElementGeom, ElementKind, Frame, FrameOrigin, NoFrame, SketchElement},
};

use crate::geom::{Misplaced, Profile, Seg, crossings, dist};
use crate::lexicon::Entry;
use crate::problem::{NamedWhy, ProblemKind};
use crate::program::{Item, SketchItem};
use crate::types::{Loc, Plane, Ty};

use crate::check::*;

/// The turner's words, each a line or lines from the pen.
#[derive(Clone, Copy)]
pub(crate) enum Turn {
    Shoulder,
    Journal,
    Taper,
    Relief,
}

/// Where a repeat in a sketch puts each copy from the one before.
#[derive(Clone, Copy)]
enum Step {
    /// Turned by so many degrees about the sketch's origin.
    Turn(f64),
    /// Moved by so much along x and along y.
    Move(f64, f64),
}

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
            drawn: Vec::new(),
            chain: Vec::new(),
            datum,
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
        // a chain of lines that never closed, an arc never rung round
        if let Some(first) = open.chain.first().and_then(|i| open.drawn.get(*i)) {
            self.problem(
                ProblemKind::Profile {
                    word: e.name.clone(),
                    why: format!(
                        "the lines drawn from line {} on never close: the last must end where the first starts",
                        first.loc.line
                    ),
                },
                loc,
            );
            return None;
        }
        if let Some(seed) = open.drawn.iter().find(|d| d.seed.is_some()) {
            self.problem(
                ProblemKind::Profile {
                    word: e.name.clone(),
                    why: format!(
                        "the arc `{}` meets nothing: an arc's ends are where it meets the arcs beside it, so it is repeated round (`{} 5 off polar :about z`)",
                        seed.name.as_deref().unwrap_or("?"),
                        seed.name.as_deref().unwrap_or("lobe")
                    ),
                },
                loc,
            );
            return None;
        }
        // a definition's body is inferred for its types, its geometry
        // unknown (a turned line's pen is not placed); its expansion is
        // checked in full where it is used
        if open.profiles.is_empty() && self.mode == Mode::Check {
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
        if !self.no_chain_open(e, loc) {
            return None;
        }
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
        // its four sides, in the order lowering draws them
        let sides: Vec<Option<ElementGeom>> = match (&geom, centre) {
            (Some(p), None) => {
                let (x, y) = p.at();
                let (w, h) = (
                    width.value.num().unwrap_or(0.0),
                    height.value.num().unwrap_or(0.0),
                );
                let c = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
                c.iter()
                    .zip(c.iter().cycle().skip(1))
                    .map(|(a, b)| Some(ElementGeom::Line { a: *a, b: *b }))
                    .collect()
            }
            _ => vec![None; 4],
        };
        let at_origin = centre.is_none() && at.is_none_or(|(x, y)| x == 0.0 && y == 0.0);
        let out = self.profile(e, loc, ProfileShape::Polygon { sides: 4 }, geom, |d| {
            rect_dof(d, at_origin)
        })?;
        let made = self.last_profile();
        for g in sides {
            self.drawn(ElementKind::Line, g, None, made, loc);
        }
        Some(out)
    }

    pub(crate) fn circle(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
        label: Option<String>,
    ) -> Option<Vec<Value>> {
        let [point, diameter] = args else {
            return None;
        };
        if !self.no_chain_open(e, loc) {
            return None;
        }
        let name = self.element_name(label, loc)?;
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
        let drawn = match (at, diameter.value.num()) {
            (Some((x, y)), Some(d)) => Some(ElementGeom::Circle {
                c: [x, y],
                r: d / 2.0,
            }),
            _ => None,
        };
        let at_origin = centre.is_none() && at.is_none_or(|(x, y)| x == 0.0 && y == 0.0);
        let out = self.profile(e, loc, ProfileShape::Circle, geom, |d| {
            circle_dof(d, at_origin)
        })?;
        let made = self.last_profile();
        self.drawn(ElementKind::Circle, drawn, name, made, loc);
        Some(out)
    }

    /// `line`: a line from one point to another, the next of the chain being
    /// drawn, or the first of a new one; the chain closes into a profile when
    /// a line ends where its first started (T4.2).
    pub(crate) fn line(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
        label: Option<String>,
    ) -> Option<Vec<Value>> {
        let [from, to] = args else {
            return None;
        };
        if self.mode == Mode::Infer {
            return Some(Vec::new());
        }
        let refused = |why: String| ProblemKind::Profile {
            word: e.name.clone(),
            why,
        };
        let (Some(start), Some(stop)) = (from.value.point(), to.value.point()) else {
            if !(from.value.is_poison() || to.value.is_poison()) {
                self.problem(
                    refused(
                        "a line runs between two points given in the sketch: a point not given yet, or a face's centre, has no place for its chain to meet (an explicit gap, Law 8)"
                            .to_owned(),
                    ),
                    loc,
                );
            }
            return None;
        };
        self.line_from(e, (start, stop), label, None, loc)?;
        Some(Vec::new())
    }

    /// A line from `start` to `stop` in the open sketch, named by `label`,
    /// or the `k`th of the set `set` names: the next of the chain being
    /// drawn, or the first of a new one, closing the chain into a profile
    /// where it ends at the chain's start.
    fn line_from(
        &mut self,
        e: &Entry,
        (start, stop): ((f64, f64), (f64, f64)),
        label: Option<String>,
        set: Option<(&str, u32)>,
        loc: Loc,
    ) -> Option<()> {
        let refused = |why: String| ProblemKind::Profile {
            word: e.name.clone(),
            why,
        };
        if dist(start, stop) <= 1e-7 {
            self.problem(
                refused(format!(
                    "a line from ({}, {}) to itself has no length",
                    start.0, start.1
                )),
                loc,
            );
            return None;
        }
        let Some(open) = self.open.as_ref() else {
            self.problem(
                ProblemKind::NoOpenSketch {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        // the next of the chain starts where the one before ended
        let line_of = |k: Option<&usize>| {
            k.and_then(|k| open.drawn.get(*k))
                .and_then(|d| match d.geom {
                    Some(ElementGeom::Line { a, b }) => Some(((a[0], a[1]), (b[0], b[1]))),
                    Some(ElementGeom::Arc { .. } | ElementGeom::Circle { .. }) | None => None,
                })
        };
        let before = line_of(open.chain.last());
        let last = before.map(|(_, ended)| ended);
        // one line drawn on along the line before it, or along the chain's
        // first where it closes the chain, is one face to the kernel, not
        // two: a line is drawn once (each element sweeps one face)
        let along = |(p, q): ((f64, f64), (f64, f64))| {
            let (u, v) = ((q.0 - p.0, q.1 - p.1), (stop.0 - start.0, stop.1 - start.1));
            (u.0 * v.1 - u.1 * v.0).abs() <= 1e-9 * (u.0.hypot(u.1) * v.0.hypot(v.1)).max(1.0)
        };
        let opening = line_of(open.chain.first());
        let closes = opening.is_some_and(|(s0, _)| dist(s0, stop) <= 1e-7);
        if before.is_some_and(along) || (closes && opening.is_some_and(along)) {
            self.problem(
                refused(format!(
                    "the line from ({}, {}) runs on along the line it meets: draw it as one line, once",
                    start.0, start.1
                )),
                loc,
            );
            return None;
        }
        if let Some(end) = last
            && dist(end, start) > 1e-7
        {
            self.problem(
                refused(format!(
                    "this line starts at ({}, {}), not where the line before it ended ({}, {}): a chain is drawn end to end",
                    start.0, start.1, end.0, end.1
                )),
                loc,
            );
            return None;
        }
        let name = self.element_name(label, loc)?;
        let i = self.drawn(
            ElementKind::Line,
            Some(ElementGeom::Line {
                a: [start.0, start.1],
                b: [stop.0, stop.1],
            }),
            name,
            None,
            loc,
        );
        if let Some((set, k)) = set
            && let Some(d) = self.open.as_mut().and_then(|o| o.drawn.get_mut(i))
        {
            d.set = Some((set.to_owned(), k));
        }
        let sketch = self.open.as_mut()?;
        sketch.chain.push(i);
        let chain = sketch.chain.clone();
        let segs: Vec<Seg> = chain
            .iter()
            .filter_map(|k| sketch.drawn.get(*k))
            .filter_map(|d| match d.geom {
                Some(ElementGeom::Line { a: p, b: q }) => Some(Seg::Line {
                    a: (p[0], p[1]),
                    b: (q[0], q[1]),
                }),
                Some(ElementGeom::Arc { .. } | ElementGeom::Circle { .. }) | None => None,
            })
            .collect();
        let Some(first) = segs.first().map(|s| s.start()) else {
            return Some(());
        };
        if dist(first, stop) > 1e-7 {
            return Some(());
        }
        // closed: the chain is a profile
        sketch.chain.clear();
        if segs.len() < 3 {
            self.problem(
                refused("two lines close on themselves and bound nothing".to_owned()),
                loc,
            );
            return None;
        }
        let corners: Vec<(f64, f64)> = segs.iter().map(|s| s.start()).collect();
        let n = u32::try_from(segs.len()).ok()?;
        let profile = Profile::chain(segs);
        self.profile(e, loc, ProfileShape::Polygon { sides: n }, profile, |d| {
            chain_dof(d, &corners)
        })?;
        let made = self.open.as_ref()?.profiles.len().checked_sub(1)?;
        if let Some(drawing) = self.open.as_mut() {
            for k in chain {
                if let Some(d) = drawing.drawn.get_mut(k) {
                    d.profile = Some(made);
                }
            }
        }
        Some(())
    }

    /// The turner's words (T4.2): a turned profile drawn as the turner reads
    /// it, the axis along the sketch's x, the pen where the last line ended.
    /// `shoulder` a line square to the axis to a diameter (Ø0 is the axis);
    /// `journal` a line along it, so long, at the diameter the pen is at;
    /// `taper` a slanted line to a diameter over a length; `relief` an
    /// undercut, in so deep and along so wide, two lines named by its name
    /// and 1 and 2, the word after it rising out of it (a shoulder: the
    /// undercut at its root). Each is lines, so revolve's delta is theirs:
    /// none needs a delta of its own.
    pub(crate) fn turned(
        &mut self,
        e: &Entry,
        op: Turn,
        args: &[Slot],
        named: &[Named],
        loc: Loc,
        label: Option<String>,
    ) -> Option<Vec<Value>> {
        if self.mode == Mode::Infer {
            return Some(vec![Value::Unknown]);
        }
        if args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![Value::Poison]);
        }
        let refuse = |m: &mut Self, why: &str| {
            m.problem(
                ProblemKind::Profile {
                    word: e.name.clone(),
                    why: why.to_owned(),
                },
                loc,
            );
        };
        let Some((x, y)) = args.first().and_then(|a| a.value.point()) else {
            refuse(
                self,
                "a turned profile is drawn on from a point given: a point not given yet has no place for the next line to start (an explicit gap, Law 8)",
            );
            return None;
        };
        let number = args.get(1).and_then(|a| a.value.num());
        let ends: Vec<(f64, f64)> = match op {
            Turn::Shoulder => match number {
                Some(d) if d >= 0.0 => vec![(x, d / 2.0)],
                Some(_) | None => {
                    refuse(self, "a shoulder runs to a diameter given, Ø0 for the axis");
                    return None;
                }
            },
            Turn::Journal => {
                if !args
                    .get(1)
                    .is_some_and(|l| self.positive(&e.name, "length", l, loc))
                {
                    return None;
                }
                let Some(len) = number else {
                    refuse(self, "a journal runs a length given");
                    return None;
                };
                vec![(x + len, y)]
            }
            Turn::Taper => match (named_num(named, "to"), named_num(named, "over")) {
                (Some(d), Some(over)) if d >= 0.0 && over > 0.0 => vec![(x + over, d / 2.0)],
                (Some(_) | None, Some(_) | None) => {
                    refuse(
                        self,
                        "a taper runs to a diameter given over a length given: `:to Ø30 mm :over 20 mm`",
                    );
                    return None;
                }
            },
            // the wall in and the floor: what follows rises out of it (a
            // shoulder, the undercut at its root)
            Turn::Relief => match (named_num(named, "depth"), named_num(named, "width")) {
                (Some(depth), Some(width)) if depth > 0.0 && width > 0.0 && depth < y => {
                    vec![(x, y - depth), (x + width, y - depth)]
                }
                (Some(_) | None, Some(_) | None) => {
                    refuse(
                        self,
                        "a relief is cut in so deep and along so wide, both given, short of the axis: `:depth 1 mm :width 3 mm`",
                    );
                    return None;
                }
            },
        };
        let many = ends.len() > 1;
        // a relief's three lines are a set, named by its name and index
        let set = match (many, label) {
            (true, Some(name)) => {
                let name = self.element_name(Some(name), loc)?;
                (None, name)
            }
            (true, None) => (None, None),
            (false, label) => (label, None),
        };
        let mut from = (x, y);
        for (k, to) in (1u32..).zip(ends) {
            let in_set = set.1.as_deref().map(|n| (n, k));
            self.line_from(e, (from, to), set.0.clone(), in_set, loc)?;
            from = to;
        }
        Some(vec![Value::Point(from.0, from.1)])
    }

    /// `arc`: an arc of the circle about a point, its ends where it meets
    /// the arcs beside it: it is a seed until a repeat rings it round.
    pub(crate) fn arc(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
        label: Option<String>,
    ) -> Option<Vec<Value>> {
        let [point, diameter] = args else {
            return None;
        };
        if self.mode == Mode::Infer {
            return Some(Vec::new());
        }
        if !self.no_chain_open(e, loc) || !self.positive(&e.name, "diameter", diameter, loc) {
            return None;
        }
        let (Some(c), Some(d)) = (point.value.point(), diameter.value.num()) else {
            if !(point.value.is_poison() || diameter.value.is_poison()) {
                self.problem(
                    ProblemKind::Profile {
                        word: e.name.clone(),
                        why: "an arc's centre and diameter are numbers given: one not given yet has no place for its neighbours to meet (an explicit gap, Law 8)".to_owned(),
                    },
                    loc,
                );
            }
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
        let name = self.element_name(label, loc)?;
        let i = self.drawn(ElementKind::Arc, None, name, None, loc);
        if let Some(d0) = self.open.as_mut().and_then(|o| o.drawn.get_mut(i)) {
            d0.seed = Some((c, d));
        }
        Some(Vec::new())
    }

    /// A repeat in the sketch (`bolt 6 off polar :about z`, `slot 3 off
    /// linear :spacing 20 mm :along x`): `count` in all of a named circle,
    /// each its own profile, or of an arc rung round about z into one
    /// profile whose arcs meet where their circles cross nearer the centre.
    /// The instances are named by the element's name and index, the first
    /// the one drawn (`lobe.1` … `lobe.5`).
    pub(crate) fn repeat(
        &mut self,
        e: &Entry,
        polar: bool,
        args: &[Slot],
        named: &[Named],
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let [element, count] = args else {
            return None;
        };
        if self.mode == Mode::Infer {
            return Some(Vec::new());
        }
        let refused = |why: String| ProblemKind::Profile {
            word: e.name.clone(),
            why,
        };
        if label_of(named).is_some() {
            self.problem(
                refused(
                    "a repeat in a sketch names its instances by the element's own name and their index; it takes no `:as`"
                        .to_owned(),
                ),
                loc,
            );
            return None;
        }
        let Value::Element(i) = element.value else {
            return None;
        };
        let Some(n) = crate::types::Count::parse(count.value.num()?).map(|c| c.get()) else {
            self.problem(
                ProblemKind::NotACount {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let drawn = self.open.as_ref()?.drawn.get(i)?.clone();
        let Some(name) = drawn.name.clone() else {
            self.problem(
                refused(
                    "a repeat names its instances by the element's name: give it `:as`".to_owned(),
                ),
                loc,
            );
            return None;
        };
        if drawn.set.is_some() {
            self.problem(refused(format!("`{name}` is repeated already")), loc);
            return None;
        }
        // where each copy is: turned about z, or moved along x or y
        let step = if polar {
            match named_name(named, "about") {
                Some("z") => Step::Turn(360.0 / f64::from(n)),
                _ => {
                    self.problem(
                        refused(
                            "a repeat in a sketch turns about z, the sketch's normal through its origin".to_owned(),
                        ),
                        loc,
                    );
                    return None;
                }
            }
        } else {
            match (named_name(named, "along"), named_num(named, "spacing")) {
                (Some("x"), Some(s)) if s > 0.0 => Step::Move(s, 0.0),
                (Some("y"), Some(s)) if s > 0.0 => Step::Move(0.0, s),
                _ => {
                    self.problem(
                        refused(
                            "a row in a sketch runs along x or y, at a spacing greater than nothing"
                                .to_owned(),
                        ),
                        loc,
                    );
                    return None;
                }
            }
        };
        // `:from <angle>`: the set is turned that far from where its element is
        // drawn, the element with it: the first hole is drawn on the axis at
        // its radius, and stands at the angle
        let from = named_num(named, "from").filter(|a| *a != 0.0);
        let (mut drawn, mut name_geom) = (drawn, None);
        if let (Some(a), Step::Turn(_)) = (from, step) {
            match (drawn.kind, drawn.geom, drawn.profile) {
                (ElementKind::Circle, Some(ElementGeom::Circle { c, r }), Some(idx)) => {
                    let (s, co) = a.to_radians().sin_cos();
                    let at = (c[0] * co - c[1] * s, c[0] * s + c[1] * co);
                    name_geom = Some((idx, at, r));
                    drawn.geom = Some(ElementGeom::Circle { c: [at.0, at.1], r });
                }
                _ => {
                    self.problem(
                        refused(format!(
                            "`:from` turns a set of circles; `{name}` is not a circle placed"
                        )),
                        loc,
                    );
                    return None;
                }
            }
        } else if from.is_some() {
            self.problem(
                refused("`:from` turns a polar set; a row has no angle".to_owned()),
                loc,
            );
            return None;
        }
        if let Some((idx, at, r)) = name_geom
            && let Some(open) = self.open.as_mut()
        {
            if let Some(entry) = open.profiles.get_mut(idx) {
                entry.1 = Some(Profile::circle(at, 2.0 * r));
            }
            if let Some(d) = open.drawn.get_mut(i) {
                d.geom = drawn.geom;
            }
        }
        let place = |k: u32, p: (f64, f64)| match step {
            Step::Turn(by) => {
                let (s, c) = (by * f64::from(k)).to_radians().sin_cos();
                (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
            }
            Step::Move(dx, dy) => (p.0 + dx * f64::from(k), p.1 + dy * f64::from(k)),
        };
        match (drawn.kind, drawn.geom, drawn.seed) {
            (ElementKind::Circle, Some(ElementGeom::Circle { c, r }), _) => {
                self.name_set(i, &name);
                for k in 1..n {
                    let at = place(k, (c[0], c[1]));
                    let d = 2.0 * r;
                    let at_origin = at == (0.0, 0.0);
                    self.profile(
                        e,
                        loc,
                        ProfileShape::Circle,
                        Some(Profile::circle(at, d)),
                        |dof| circle_dof(dof, at_origin),
                    )?;
                    let made = self.last_profile();
                    let j = self.drawn(
                        ElementKind::Circle,
                        Some(ElementGeom::Circle { c: [at.0, at.1], r }),
                        None,
                        made,
                        loc,
                    );
                    if let Some(copy) = self.open.as_mut().and_then(|sk| sk.drawn.get_mut(j)) {
                        copy.set = Some((name.clone(), k.saturating_add(1)));
                    }
                }
                Some(Vec::new())
            }
            (ElementKind::Arc, _, Some((c, d))) => {
                let Step::Turn(_) = step else {
                    self.problem(
                        refused("arcs meet their neighbours only rung round: repeat an arc with `polar`".to_owned()),
                        loc,
                    );
                    return None;
                };
                self.ring(e, i, &name, c, d, n, loc)
            }
            (ElementKind::Circle, _, _) => {
                self.problem(
                    refused(format!(
                        "`{name}` is not placed yet (a size or centre to come): its copies have no place"
                    )),
                    loc,
                );
                None
            }
            (ElementKind::Line | ElementKind::Arc, _, _) => {
                self.problem(
                    refused(format!(
                        "a repeated line makes no closed profile of its own: `{name}` is drawn into its chain (an explicit gap, Law 8)"
                    )),
                    loc,
                );
                None
            }
        }
    }

    /// The seed arc `i`, of a circle of diameter `d` about `c`, rung round
    /// `n` times about the sketch's origin into one profile.
    #[allow(clippy::too_many_arguments)]
    fn ring(
        &mut self,
        e: &Entry,
        i: usize,
        name: &str,
        c: (f64, f64),
        d: f64,
        n: u32,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let refused = |why: String| ProblemKind::Profile {
            word: e.name.clone(),
            why,
        };
        let r = d / 2.0;
        let o = (0.0, 0.0);
        if n < 3 {
            self.problem(refused("a ring is three arcs or more".to_owned()), loc);
            return None;
        }
        if dist(c, o) <= 1e-7 || dist(c, o) >= r - 1e-7 {
            self.problem(
                refused(format!(
                    "the arcs of `{name}` ring the origin only if their circles hold it and are not centred on it: the centre is {} from it, the radius {r}",
                    dist(c, o)
                )),
                loc,
            );
            return None;
        }
        let by = 360.0 / f64::from(n);
        let centres: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let (s, cs) = (by * f64::from(k)).to_radians().sin_cos();
                (c.0 * cs - c.1 * s, c.0 * s + c.1 * cs)
            })
            .collect();
        // where each arc meets the next: where their circles cross nearer the centre
        let mut ridges = Vec::with_capacity(centres.len());
        for (a, b) in centres.iter().zip(centres.iter().cycle().skip(1)) {
            let Some((near, _)) = crossings(*a, *b, r, o) else {
                self.problem(
                    refused(format!(
                        "the circles of `{name}` do not cross their neighbours"
                    )),
                    loc,
                );
                return None;
            };
            ridges.push(near);
        }
        // arc k runs from where it meets the one before to where it meets the
        // one after, round by the point of its circle nearest the centre
        let mut segs = Vec::with_capacity(centres.len());
        for (k, ck) in centres.iter().enumerate() {
            let before = *ridges.get(k.checked_sub(1).unwrap_or(ridges.len().saturating_sub(1)))?;
            let after = *ridges.get(k)?;
            let toward = ((o.0 - ck.0) / dist(*ck, o), (o.1 - ck.1) / dist(*ck, o));
            let nearest = (ck.0 + r * toward.0, ck.1 + r * toward.1);
            let ccw = Seg::Arc {
                c: *ck,
                r,
                a: before,
                b: after,
                ccw: true,
            };
            let seg = if ccw.passes(nearest) {
                ccw
            } else {
                Seg::Arc {
                    c: *ck,
                    r,
                    a: before,
                    b: after,
                    ccw: false,
                }
            };
            segs.push(seg);
        }
        let geoms: Vec<ElementGeom> = segs
            .iter()
            .filter_map(|s| match *s {
                Seg::Arc {
                    c: centre,
                    r: radius,
                    a,
                    b,
                    ccw,
                } => Some(ElementGeom::Arc {
                    c: [centre.0, centre.1],
                    r: radius,
                    a: [a.0, a.1],
                    b: [b.0, b.1],
                    ccw,
                }),
                Seg::Line { .. } => None,
            })
            .collect();
        let Some(profile) = Profile::chain(segs) else {
            self.problem(
                refused(format!("the arcs of `{name}` do not close round")),
                loc,
            );
            return None;
        };
        let at_origin: Vec<bool> = centres.iter().map(|p| *p == (0.0, 0.0)).collect();
        self.profile(
            e,
            loc,
            ProfileShape::Polygon { sides: n },
            Some(profile),
            |dof| ring_dof(dof, &at_origin),
        )?;
        let made = self.open.as_ref()?.profiles.len().checked_sub(1)?;
        self.name_set(i, name);
        let mut geoms = geoms.into_iter();
        if let Some(first) = self.open.as_mut().and_then(|sk| sk.drawn.get_mut(i)) {
            first.geom = geoms.next();
            first.seed = None;
            first.profile = Some(made);
        }
        for (k, g) in (2..).zip(geoms) {
            let j = self.drawn(ElementKind::Arc, Some(g), None, Some(made), loc);
            if let Some(copy) = self.open.as_mut().and_then(|sk| sk.drawn.get_mut(j)) {
                copy.set = Some((name.to_owned(), k));
                copy.profile = Some(made);
            }
        }
        Some(Vec::new())
    }

    /// The element `i` is the first of the set its name now names.
    fn name_set(&mut self, i: usize, name: &str) {
        if let Some(d) = self.open.as_mut().and_then(|o| o.drawn.get_mut(i)) {
            d.set = Some((name.to_owned(), 1));
            d.name = None;
        }
    }

    /// Note an element drawn in the open sketch, bounding `profile` where
    /// that is made already; its index there.
    fn drawn(
        &mut self,
        kind: ElementKind,
        geom: Option<ElementGeom>,
        name: Option<String>,
        profile: Option<usize>,
        loc: Loc,
    ) -> usize {
        let Some(open) = self.open.as_mut() else {
            return 0;
        };
        open.drawn.push(Drawn {
            kind,
            geom,
            name,
            set: None,
            profile,
            seed: None,
            loc,
        });
        open.drawn.len().saturating_sub(1)
    }

    /// The last profile made in the open sketch.
    fn last_profile(&self) -> Option<usize> {
        self.open.as_ref()?.profiles.len().checked_sub(1)
    }

    /// The name `:as` gives an element, if it is free in its sketch.
    fn element_name(&mut self, label: Option<String>, loc: Loc) -> Option<Option<String>> {
        let Some(name) = label else {
            return Some(None);
        };
        let open = self.open.as_ref()?;
        if open.drawn.iter().any(|d| {
            d.name.as_deref() == Some(name.as_str())
                || d.set.as_ref().is_some_and(|(s, _)| *s == name)
        }) {
            let path = format!("{}.{name}", open.name);
            self.problem(ProblemKind::NameTaken(path), loc);
            return None;
        }
        Some(Some(name))
    }

    /// A rectangle or a circle is not drawn while a chain of lines is open.
    fn no_chain_open(&mut self, e: &Entry, loc: Loc) -> bool {
        let open_at = self
            .open
            .as_ref()
            .and_then(|o| o.chain.first().and_then(|i| o.drawn.get(*i)))
            .map(|d| d.loc.line);
        match open_at {
            Some(line) => {
                self.problem(
                    ProblemKind::Profile {
                        word: e.name.clone(),
                        why: format!(
                            "the chain of lines from line {line} is not closed: close it before drawing another profile"
                        ),
                    },
                    loc,
                );
                false
            }
            None => true,
        }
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
                drawn: Vec::new(),
                chain: Vec::new(),
                datum: None,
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
        let known: Option<Vec<Profile>> = open.profiles.iter().map(|(_, g)| g.clone()).collect();
        let parent = match (&geom, known) {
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
                .filter_map(|(_, g)| g.as_ref().and_then(|p| p.centre_of)),
        );
        for r in placed_by.collect::<Vec<_>>() {
            done = done.and_then(|()| self.board.link(EdgeKind::ReferencesFace, id, r));
        }
        // drawn on a datum plane, it is attached to it and rests on it
        if let Some(d) = open.datum {
            done = done.and_then(|()| self.board.link(EdgeKind::AttachedTo, id, d));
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
        // its elements, in the order of the profiles they bound, each by its
        // place (T4.2): what the outline's atoms and a sweep's faces are named by
        let mut drawn: Vec<(usize, &Drawn)> = open
            .drawn
            .iter()
            .filter_map(|d| d.profile.map(|p| (p, d)))
            .collect();
        drawn.sort_by_key(|(p, _)| *p);
        for (place, (p, d)) in (1u32..).zip(drawn) {
            let profile = u32::try_from(p).unwrap_or(u32::MAX).saturating_add(1);
            let mut element = SketchElement::new(d.kind, place, profile, d.geom);
            if let Some(n) = &d.name {
                element = element.named(n.clone());
            }
            if let Some((set, k)) = &d.set {
                element = element.in_set(set.clone(), *k);
            }
            done = done.and_then(|()| self.board.record_fact(id, NodeFact::Element(element)));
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
                    open.profiles.iter().map(|(_, g)| g.clone()).collect();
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
                            (Some(g), _) => Some(g.clone()),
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
            | Value::Element(_)
            | Value::Swept(..)
            | Value::Views(_)
            | Value::Pending(_)
            | Value::Unknown
            | Value::Poison => None,
        }
    }
}
