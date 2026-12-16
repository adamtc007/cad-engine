//! Mates (V&S: The board, layer 8; Validity is tiered: "mates reference
//! interfaces, and interfaces reference topology"; "Do two interfaces fit").
//! A mate joins two instances, each at an interface its part offers, and is
//! one of the kind pairs: a journal in a bore, a face (or a shoulder) on a
//! face, a bolt circle on a bolt circle, a bolt pattern on a bolt pattern,
//! an axis on an axis.
//! Whether the two fit is static: the kinds pair, the nominals match, the
//! holes' count and spacing match, and a journal in a bore reports its fit
//! from the ISO 286 classes. Assembly never touches a raw face.

use crate::assembly::{InstanceId, PartInterface};
use crate::board::{Board, BoardError};
use crate::dof::MateKind;
use crate::interface::{Fit, InterfaceKind, Layout, Thread};
use crate::iso286::limits;
use crate::kinds::EdgeKind;
use crate::table::{Key, no_facts};
use crate::topology::near;
use board_core::api::Handle;
use board_core::api::Ops;

/// How two interfaces mate, by their kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mating {
    /// A journal runs in a bore of its nominal: they share an axis.
    JournalInBore,
    /// A face sits on a face: their planes meet, their normals opposed.
    FaceOnFace,
    /// Holes on a pitch circle over holes on one: count and pcd equal.
    BoltCircles,
    /// Holes on a rectangle over holes on one: count and spacings equal.
    BoltPatterns,
    /// An axis on an axis: they share a line.
    AxisOnAxis,
    /// A journal pressed into a bore of its nominal: they share an axis and
    /// are one piece, a fixed joint (cad-core-005 OQ2).
    Pressed,
    /// A threaded journal in a bore threaded alike: they share an axis, and
    /// the turn about it carries the travel along it by the lead, a helical
    /// joint (T6.3, the helical row).
    Threaded,
    /// A taper in a taper of its gauge and angle: they share an axis and the
    /// cone seats them along it, a revolute joint (cad-core-023 S4).
    Tapers,
    /// A gear on a gear: their axes are parallel at half the sum of their
    /// pitch circles, and their turns are coupled by the teeth, the sense
    /// reversed (the gear row, T7.4). It removes no freedom and never places.
    Gears,
    /// A dog ring in a dog ring: their planes one, and their turns coupled
    /// one to one, the same sense (the dog row, T7.5b): a sleeve's dogs
    /// engaged with a loose wheel's. It removes no freedom and never places.
    Dogs,
    /// A hinge on a hinge: the turn about the pin (the seven kinds of a
    /// brief, passed provisionally, the owner 2026-12-16 20:11; cad-core-100).
    /// Said in a brief; no drawn mate is one yet.
    Hinges,
    /// A slideway in a slideway: the slide along it.
    Slideways,
    /// A spline in a spline: the slide along it, the turn among the teeth.
    Splines,
    /// A clamp on a clamp: engaged, it holds where it is set.
    Clamps,
    /// A rope's end on an eye: three turns.
    RopeEndOnEye,
    /// A rope over a sheave: the run along its length, in equal to out.
    RopeOverSheave,
    /// A rope made fast on a cleat: nothing of the run.
    RopeOnCleat,
}

impl Mating {
    pub fn name(self) -> &'static str {
        match self {
            Mating::JournalInBore => "journal-in-bore",
            Mating::FaceOnFace => "face-on-face",
            Mating::BoltCircles => "bolt-circle-on-bolt-circle",
            Mating::BoltPatterns => "bolt-pattern-on-bolt-pattern",
            Mating::AxisOnAxis => "axis-on-axis",
            Mating::Pressed => "journal-pressed-in-bore",
            Mating::Threaded => "journal-threaded-in-bore",
            Mating::Tapers => "taper-in-taper",
            Mating::Gears => "gear-on-gear",
            Mating::Dogs => "dog-in-dog",
            Mating::Hinges => "hinge-on-hinge",
            Mating::Slideways => "slideway-in-slideway",
            Mating::Splines => "spline-in-spline",
            Mating::Clamps => "clamp-on-clamp",
            Mating::RopeEndOnEye => "rope-end-on-eye",
            Mating::RopeOverSheave => "rope-over-sheave",
            Mating::RopeOnCleat => "rope-on-cleat",
        }
    }

    /// The joint it makes alone, by the mate table (V&S: Joints by mate
    /// pair): a journal in a bore and an axis on an axis are cylindrical, a
    /// face on a face planar, a bolt layout prismatic (the slide along the
    /// holes remains), a journal pressed into a bore fixed, a threaded
    /// journal in a bore threaded alike helical.
    pub fn joint(self) -> MateKind {
        match self {
            Mating::Pressed | Mating::Clamps | Mating::RopeOnCleat => MateKind::Fixed,
            Mating::Hinges => MateKind::Revolute,
            Mating::Slideways | Mating::Splines | Mating::RopeOverSheave => MateKind::Prismatic,
            Mating::RopeEndOnEye => MateKind::Ball,
            Mating::Threaded => MateKind::Screw,
            Mating::Tapers => MateKind::Revolute,
            Mating::JournalInBore | Mating::AxisOnAxis => MateKind::Cylindrical,
            // a mesh couples two turns and holds nothing: the table never
            // reads a joint from it, as from a belt
            Mating::FaceOnFace | Mating::Gears | Mating::Dogs => MateKind::Planar,
            Mating::BoltCircles | Mating::BoltPatterns => MateKind::Prismatic,
        }
    }

    /// The pair two kinds make, if they make one; and whether the second is
    /// the bore (a journal in a bore is read either way round).
    fn of(a: InterfaceKind, b: InterfaceKind) -> Option<(Mating, bool)> {
        use InterfaceKind::*;
        match (a, b) {
            (Journal, Bore) => Some((Mating::JournalInBore, true)),
            (Bore, Journal) => Some((Mating::JournalInBore, false)),
            // a shoulder is a plane square to its axis: on a face, planar
            // (cad-core-002 ruling 7)
            (Face | Shoulder, Face) | (Face, Shoulder) => Some((Mating::FaceOnFace, true)),
            (BoltCircle, BoltCircle) => Some((Mating::BoltCircles, true)),
            (BoltPattern, BoltPattern) => Some((Mating::BoltPatterns, true)),
            (Axis, Axis) => Some((Mating::AxisOnAxis, true)),
            (Taper, Taper) => Some((Mating::Tapers, true)),
            (Gear, Gear) => Some((Mating::Gears, true)),
            (Dog, Dog) => Some((Mating::Dogs, true)),
            // the seven kinds of a brief (cad-core-100)
            (Hinge, Hinge) => Some((Mating::Hinges, true)),
            (Slideway, Slideway) => Some((Mating::Slideways, true)),
            (Spline, Spline) => Some((Mating::Splines, true)),
            (Clamp, Clamp) => Some((Mating::Clamps, true)),
            (RopeEnd, Eye) | (Eye, RopeEnd) => Some((Mating::RopeEndOnEye, true)),
            (Rope, Sheave) | (Sheave, Rope) => Some((Mating::RopeOverSheave, true)),
            (Rope, Cleat) | (Cleat, Rope) => Some((Mating::RopeOnCleat, true)),
            (
                Journal | Bore | Shoulder | BoltCircle | BoltPattern | Face | Axis | Taper | Gear
                | Dog | Hinge | Slideway | Spline | Clamp | Eye | RopeEnd | Rope | Sheave | Cleat,
                _,
            ) => None,
        }
    }
}

impl InterfaceKind {
    /// The pair it makes with `other` by the mate table, read either way
    /// round; `None` where the two make no pair. The one reading of the
    /// table outside the board: the brief's match holds two sides' kinds to
    /// it (cad-core-071; the rulings on cad-core-072, `Mating::of`).
    pub fn mates_with(self, other: InterfaceKind) -> Option<Mating> {
        Mating::of(self, other).map(|(mating, _)| mating)
    }
}

/// One end of a mate: an instance, and the interface of its part it is
/// joined at, as the part offers it.
#[derive(Clone, Debug, PartialEq)]
pub struct MateEnd {
    instance: InstanceId,
    offer: PartInterface,
}

impl MateEnd {
    pub fn new(instance: InstanceId, offer: PartInterface) -> MateEnd {
        MateEnd { instance, offer }
    }

    pub fn instance(&self) -> InstanceId {
        self.instance
    }

    /// The interface, as its part offers it.
    pub fn interface(&self) -> &PartInterface {
        &self.offer
    }
}

/// A journal-in-bore fit by its ISO 286 classes at its nominal: the bore's
/// limits and the journal's, in µm from the nominal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FitReport {
    hole: Fit,
    shaft: Fit,
    nominal: f64,
    hole_limits: (f64, f64),
    shaft_limits: (f64, f64),
}

impl FitReport {
    /// The least and the greatest clearance, in µm: negative is interference.
    pub(crate) fn clearance(&self) -> (f64, f64) {
        (
            self.hole_limits.0 - self.shaft_limits.1,
            self.hole_limits.1 - self.shaft_limits.0,
        )
    }

    /// `clearance`, `transition` or `interference`, as ISO 286 names a fit.
    pub(crate) fn kind(&self) -> &'static str {
        match self.clearance() {
            (least, _) if least >= 0.0 => "clearance",
            (_, most) if most <= 0.0 => "interference",
            _ => "transition",
        }
    }

    /// The fit as a drawing office says it: `Ø40 H7/g6: a clearance fit, 9 to
    /// 50 µm`.
    pub fn describe(&self) -> String {
        let (least, most) = self.clearance();
        let range = match self.kind() {
            "clearance" => format!("clearance {least} to {most} µm"),
            "interference" => format!("interference {} to {} µm", -most, -least),
            _ => format!(
                "clearance up to {most} µm, interference up to {} µm",
                -least
            ),
        };
        format!(
            "Ø{} {}/{}: a {} fit, {range}",
            self.nominal,
            self.hole.class(),
            self.shaft.class(),
            self.kind()
        )
    }
}

/// Why two interfaces do not mate, or a mate cannot be made.
#[derive(Clone, Debug, PartialEq)]
pub enum MateRefusal {
    /// A mate joins two instances, not one to itself.
    SameInstance,
    /// The kinds make no pair of the table.
    Kinds { a: InterfaceKind, b: InterfaceKind },
    /// `pressed` is a journal pressed into a bore; these kinds are not one.
    NotPressed { a: InterfaceKind, b: InterfaceKind },
    /// A threaded journal in a bore threaded otherwise (T6.3): both
    /// designations named.
    Threads { journal: String, bore: String },
    /// A journal in a bore of another nominal; the fit, as far as it is
    /// declared, named.
    Nominal {
        journal: f64,
        bore: f64,
        fit: String,
    },
    /// A taper in a taper of another gauge or angle, both named as written.
    Taper { a: String, b: String },
    /// Holes laid out otherwise than the holes they meet.
    Layout {
        mating: Mating,
        expected: String,
        found: String,
    },
    /// A bolt layout tapped, mated to one cleared, whose holes are not the thread's
    /// (T5.5, the joint rule): the tap drill is the major less the pitch, the
    /// clearance one of ISO 273's three series for the major.
    Joint { why: String },
    /// The mates would take an instance below no freedom (the ledger, Law 9).
    OverConstrained { instance: String, why: String },
    /// A belt between two instances not joined already by other mates or
    /// the ground: it would close no loop, and a belt holds nothing (T6.6,
    /// cad-core-016 ruling 3).
    BeltOpen {
        row: &'static str,
        a: String,
        b: String,
    },
    /// The mates on one pair count to six or fewer but make no joint the
    /// solver places: not yet solved (Law 8).
    Unsolved { matings: String },
    /// The instance is placed by hand (`place`) and by its mates, which
    /// leave it no freedom.
    PlacedTwice { instance: String },
    /// The instance is placed by hand where its mates, which leave it a
    /// freedom, do not put it (T6.1).
    PlacedOff { instance: String, why: String },
    /// The mates on one pair cannot be met together, by their geometry.
    Unmet { why: String },
    /// A redundant mate (one closing a loop), verified against where the
    /// tree placed its instances, is not met there (cad-core-005 ruling 3).
    Inconsistent { why: String },
}

impl MateRefusal {
    pub fn message(&self) -> String {
        match self {
            MateRefusal::SameInstance => {
                "a mate joins two instances: both its interfaces are of one".to_owned()
            }
            MateRefusal::Kinds { a, b } => format!(
                "a {} does not mate with a {}: the pairs are journal in bore, face on face, bolt circle on bolt circle, bolt pattern on bolt pattern, axis on axis, taper in taper",
                a.name(),
                b.name()
            ),
            MateRefusal::NotPressed { a, b } => format!(
                "`pressed` presses a journal into a bore: a {} and a {} are not one (`mate` joins them)",
                a.name(),
                b.name()
            ),
            MateRefusal::Nominal { journal, bore, fit } => format!(
                "a Ø{journal} journal does not run in a Ø{bore} bore ({fit}): a journal in a bore is of its nominal"
            ),
            MateRefusal::BeltOpen { row, a, b } => format!(
                "a {row} couples two turns and holds nothing: `{a}` and `{b}` are not joined by other mates or the ground, so it would close no loop; mate each where it turns first, and write the {row} after them"
            ),
            MateRefusal::Threads { journal, bore } => format!(
                "a {journal} thread does not run in a {bore} one: a threaded journal in a threaded bore is of its thread, form, diameter and pitch"
            ),
            MateRefusal::Taper { a, b } => format!(
                "a {a} taper does not seat in a {b} one: a taper in a taper is of its gauge diameter and its included angle"
            ),
            MateRefusal::Layout {
                mating,
                expected,
                found,
            } => format!(
                "a {} needs {expected} on both: one has {found}",
                mating.name()
            ),
            MateRefusal::Joint { why } => format!("the bolted joint is not the bolt's: {why}"),
            MateRefusal::OverConstrained { instance, why } => {
                format!("over-constrained, `{instance}` below 0: {why}")
            }
            MateRefusal::Unsolved { matings } => format!(
                "not yet solved: {matings} on one pair make no joint of the mate table the solver places (an explicit gap)"
            ),
            MateRefusal::PlacedTwice { instance } => format!(
                "`{instance}` is placed by hand and by its mates: a mated instance is placed by the solver from the grounded one, so `place` it only where it is grounded, the first of its group, or where its mates leave it a freedom"
            ),
            MateRefusal::PlacedOff { instance, why } => format!(
                "`{instance}` is placed by hand off its mates: a mated instance's place says where it is along the freedoms its mates leave, and must lie where its mates put it, and {why}"
            ),
            MateRefusal::Unmet { why } => format!("its mates cannot be met together: {why}"),
            MateRefusal::Inconsistent { why } => format!(
                "it closes a loop, so it is verified against where the tree placed its instances, not placed by, and it is not met there: {why}"
            ),
        }
    }
}

/// A mate on the board (layer 8): its name, its two ends as written, how
/// they mate, and for a journal in a bore its fit, or why the fit is open.
#[derive(Clone, Debug, PartialEq)]
pub struct Mate {
    name: String,
    ends: Box<[MateEnd; 2]>,
    mating: Mating,
    fit: Option<Result<FitReport, String>>,
    /// A threaded journal in a threaded bore: the thread they share.
    thread: Option<Thread>,
}

/// An interface's class, as a fit's report names it.
fn class(fit: Option<Fit>) -> &'static str {
    fit.map_or("no class", Fit::class)
}

fn layout_text(l: Layout) -> String {
    match l {
        Layout::Circle { count, pcd, .. } => format!("{count} holes on a Ø{pcd} pitch circle"),
        Layout::Pattern { count, across, by } => format!("{count} holes on {across} × {by}"),
        Layout::Row { count, pitch } => format!("{count} holes in a row, {pitch} apart"),
        Layout::Pitch { pcd } => format!("a Ø{pcd} pitch circle"),
        Layout::Cone { angle } => format!("a cone of {angle}° included"),
        Layout::Gear { pcd, teeth } => format!("a Ø{pcd} gear of {teeth} teeth"),
    }
}

/// Whether two layouts put their holes alike: count and pcd, or count and
/// the two spacings in either order.
fn alike(a: Layout, b: Layout) -> bool {
    match (a, b) {
        (
            Layout::Circle {
                count: n, pcd: p, ..
            },
            Layout::Circle {
                count: m, pcd: q, ..
            },
        ) => n == m && near(p, q),
        (
            Layout::Pattern {
                count: n,
                across: a1,
                by: b1,
            },
            Layout::Pattern {
                count: m,
                across: a2,
                by: b2,
            },
        ) => n == m && ((near(a1, a2) && near(b1, b2)) || (near(a1, b2) && near(b1, a2))),
        (Layout::Row { count: n, pitch: p }, Layout::Row { count: m, pitch: q }) => {
            n == m && near(p, q)
        }
        (Layout::Pitch { .. }, Layout::Pitch { .. }) => true,
        (Layout::Cone { angle: a }, Layout::Cone { angle: b }) => near(a, b),
        // meshing gears share a module: the pitch circle over the teeth
        (Layout::Gear { pcd: p, teeth: n }, Layout::Gear { pcd: q, teeth: m }) => {
            near(p * f64::from(m), q * f64::from(n))
        }
        (
            Layout::Circle { .. },
            Layout::Pattern { .. }
            | Layout::Row { .. }
            | Layout::Pitch { .. }
            | Layout::Cone { .. }
            | Layout::Gear { .. },
        )
        | (
            Layout::Pattern { .. },
            Layout::Circle { .. }
            | Layout::Row { .. }
            | Layout::Pitch { .. }
            | Layout::Cone { .. }
            | Layout::Gear { .. },
        )
        | (
            Layout::Row { .. },
            Layout::Circle { .. }
            | Layout::Pattern { .. }
            | Layout::Pitch { .. }
            | Layout::Cone { .. }
            | Layout::Gear { .. },
        )
        | (
            Layout::Pitch { .. },
            Layout::Circle { .. }
            | Layout::Pattern { .. }
            | Layout::Row { .. }
            | Layout::Cone { .. }
            | Layout::Gear { .. },
        )
        | (
            Layout::Cone { .. },
            Layout::Circle { .. }
            | Layout::Pattern { .. }
            | Layout::Row { .. }
            | Layout::Pitch { .. }
            | Layout::Gear { .. },
        )
        | (
            Layout::Gear { .. },
            Layout::Circle { .. }
            | Layout::Pattern { .. }
            | Layout::Row { .. }
            | Layout::Pitch { .. }
            | Layout::Cone { .. },
        ) => false,
    }
}

impl Mate {
    /// A mate named `name` between `a` and `b`, if their interfaces fit: the
    /// kinds pair, a journal and a bore are of one nominal, holes meet holes
    /// laid out alike. What a placeholder has not declared (a `?` nominal, a
    /// tbd part's layout or class) is not held against it: open, not wrong.
    pub fn new(name: impl Into<String>, a: MateEnd, b: MateEnd) -> Result<Mate, MateRefusal> {
        if a.instance == b.instance {
            return Err(MateRefusal::SameInstance);
        }
        let (x, y) = (&a.offer, &b.offer);
        let (mating, bore_second) = Mating::of(x.kind, y.kind).ok_or(MateRefusal::Kinds {
            a: x.kind,
            b: y.kind,
        })?;
        let mut thread = None;
        let fit = match mating {
            Mating::JournalInBore | Mating::Pressed | Mating::Threaded => {
                let (journal, bore) = if bore_second { (x, y) } else { (y, x) };
                thread = threads(journal, bore)?;
                Some(journal_in_bore(journal, bore)?)
            }
            Mating::BoltCircles | Mating::BoltPatterns | Mating::Gears => {
                if let (Some(p), Some(q)) = (x.layout, y.layout)
                    && !alike(p, q)
                {
                    return Err(MateRefusal::Layout {
                        mating,
                        expected: layout_text(p),
                        found: layout_text(q),
                    });
                }
                joint(x, y)?;
                None
            }
            Mating::Tapers => {
                let text = |i: &PartInterface| {
                    let gauge = i.nominal.map_or("?".to_owned(), |d| format!("Ø{d}"));
                    let angle = i
                        .layout
                        .and_then(Layout::cone)
                        .map_or("?".to_owned(), |deg| format!("{deg}°"));
                    format!("{gauge} {angle}")
                };
                let gauges = matches!((x.nominal, y.nominal), (Some(p), Some(q)) if !near(p, q));
                let angles = matches!(
                    (x.layout.and_then(Layout::cone), y.layout.and_then(Layout::cone)),
                    (Some(p), Some(q)) if !near(p, q)
                );
                if gauges || angles {
                    return Err(MateRefusal::Taper {
                        a: text(x),
                        b: text(y),
                    });
                }
                None
            }
            Mating::FaceOnFace | Mating::AxisOnAxis | Mating::Dogs => None,
            // the seven kinds of a brief (cad-core-100): said in a brief, no
            // drawn mate is made of them yet
            Mating::Hinges
            | Mating::Slideways
            | Mating::Splines
            | Mating::Clamps
            | Mating::RopeEndOnEye
            | Mating::RopeOverSheave
            | Mating::RopeOnCleat => {
                return Err(MateRefusal::Kinds {
                    a: x.kind,
                    b: y.kind,
                });
            }
        };
        Ok(Mate {
            name: name.into(),
            ends: Box::new([a, b]),
            // both threaded: the helical row
            mating: if thread.is_some() {
                Mating::Threaded
            } else {
                mating
            },
            fit,
            thread,
        })
    }

    /// A journal pressed into a bore (`pressed`, cad-core-005 OQ2): the
    /// journal-in-bore mate, a fixed joint; any other pair of kinds is
    /// refused as `mate` refuses it.
    pub fn pressed(name: impl Into<String>, a: MateEnd, b: MateEnd) -> Result<Mate, MateRefusal> {
        let mut m = Mate::new(name, a, b)?;
        if !matches!(m.mating, Mating::JournalInBore | Mating::Threaded) {
            let [x, y] = &*m.ends;
            return Err(MateRefusal::NotPressed {
                a: x.offer.kind,
                b: y.offer.kind,
            });
        }
        m.mating = Mating::Pressed;
        m.thread = None;
        Ok(m)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its two ends, as written.
    pub fn ends(&self) -> &[MateEnd; 2] {
        &self.ends
    }

    pub fn mating(&self) -> Mating {
        self.mating
    }

    /// A journal in a bore: its fit by the classes declared, or why it is
    /// open (a class not given, a nominal outside the tables); `None` for
    /// any other pair.
    pub fn fit(&self) -> Option<&Result<FitReport, String>> {
        self.fit.as_ref()
    }

    /// A threaded journal in a threaded bore: the thread they share, whose
    /// pitch couples the turn to the travel; `None` for any other mate.
    pub fn thread(&self) -> Option<Thread> {
        self.thread
    }

    /// A face on a face, both carrying pitch circles (the belt row,
    /// cad-core-015 ruling 1): the ratio the first end turns by per turn of
    /// the second, the second's pitch circle over the first's; `None` for
    /// any other mate. A belt removes no freedom and never places: it closes
    /// a loop, is verified there, and couples the two turns.
    pub fn belt(&self) -> Option<f64> {
        let [a, b] = &*self.ends;
        let pitch = |e: &MateEnd| e.offer.layout.and_then(Layout::pitch);
        if self.mating != Mating::FaceOnFace {
            return None;
        }
        Some(pitch(b)? / pitch(a)?)
    }

    /// Two gears meshing (the gear row, T7.4): the ratio the first turns by
    /// per turn of the second, the second's teeth over the first's, negative
    /// for the reversed sense; `None` for any other mate (or a gear whose
    /// teeth are not declared). A mesh removes no freedom and never places.
    pub fn gear(&self) -> Option<f64> {
        let [a, b] = &*self.ends;
        if self.mating != Mating::Gears {
            return None;
        }
        let teeth = |e: &MateEnd| e.offer.layout.and_then(Layout::gear).map(|(_, n)| n);
        Some(-f64::from(teeth(b)?) / f64::from(teeth(a)?))
    }

    /// Two dog rings engaged (the dog row, T7.5b): the first end's turn is
    /// the second's, one per turn, the same sense; `None` for any other mate.
    /// An engagement removes no freedom and never places; the first end's
    /// turn is its shaft's where it slides on one (a sleeve).
    pub fn dog(&self) -> Option<f64> {
        (self.mating == Mating::Dogs).then_some(1.0)
    }

    /// The two turns this mate couples by a ratio, a belt's, a mesh's or an
    /// engagement's: it is a loop's, verified, and counts no joint.
    pub fn coupling(&self) -> Option<f64> {
        self.belt().or_else(|| self.gear()).or_else(|| self.dog())
    }

    /// The centre distance a mesh stands at, half the sum of the pitch
    /// circles; `None` for any other mate.
    pub fn centre_distance(&self) -> Option<f64> {
        let [a, b] = &*self.ends;
        if self.mating != Mating::Gears {
            return None;
        }
        let pcd = |e: &MateEnd| e.offer.layout.and_then(Layout::gear).map(|(p, _)| p);
        Some((pcd(a)? + pcd(b)?) / 2.0)
    }
}

/// ISO 273's clearance holes for a bolt of major diameter `major` (mm): fine,
/// medium, coarse. The majors it holds are the coarse metric sizes M3 to M20;
/// any other is open (an explicit gap), not wrong.
fn clearance_series(major: f64) -> Option<[f64; 3]> {
    const SERIES: [(f64, [f64; 3]); 9] = [
        (3.0, [3.2, 3.4, 3.6]),
        (4.0, [4.3, 4.5, 4.8]),
        (5.0, [5.3, 5.5, 5.8]),
        (6.0, [6.4, 6.6, 7.0]),
        (8.0, [8.4, 9.0, 10.0]),
        (10.0, [10.5, 11.0, 12.0]),
        (12.0, [13.0, 13.5, 14.5]),
        (16.0, [17.0, 17.5, 18.5]),
        (20.0, [21.0, 22.0, 24.0]),
    ];
    SERIES
        .iter()
        .find(|(m, _)| near(*m, major))
        .map(|(_, s)| *s)
}

/// A bolt layout tapped, mated to one that is not: the tapped holes are the
/// thread's tap drill (the major less the pitch), the other's the clearance of one
/// of ISO 273's series for the major. What a layout has not declared (a nominal,
/// a thread) is not held against it.
fn joint(x: &PartInterface, y: &PartInterface) -> Result<(), MateRefusal> {
    let (tapped, cleared) = match (x.thread, y.thread) {
        (Some(_), None) => (x, y),
        (None, Some(_)) => (y, x),
        (Some(_), Some(_)) | (None, None) => return Ok(()),
    };
    let Some(thread) = tapped.thread else {
        return Ok(());
    };
    let drill = thread.major() - thread.pitch();
    if let Some(d) = tapped.nominal
        && !near(d, drill)
    {
        return Err(MateRefusal::Joint {
            why: format!(
                "{} is tapped with a Ø{drill} drill (its major less its pitch), the holes are Ø{d}",
                thread.designation()
            ),
        });
    }
    if let (Some(d), Some(series)) = (cleared.nominal, clearance_series(thread.major()))
        && !series.iter().any(|c| near(*c, d))
    {
        return Err(MateRefusal::Joint {
            why: format!(
                "{} clears in Ø{} (fine), Ø{} (medium) or Ø{} (coarse) by ISO 273, the holes are Ø{d}",
                thread.designation(),
                series[0],
                series[1],
                series[2]
            ),
        });
    }
    Ok(())
}

/// A journal in a bore, both threaded: their thread, which must be one; one
/// or neither threaded, none (a thread may pass through a plain bore).
fn threads(journal: &PartInterface, bore: &PartInterface) -> Result<Option<Thread>, MateRefusal> {
    match (journal.thread, bore.thread) {
        (Some(j), Some(b)) if j == b => Ok(Some(j)),
        (Some(j), Some(b)) => Err(MateRefusal::Threads {
            journal: j.designation(),
            bore: b.designation(),
        }),
        (Some(_), None) | (None, Some(_) | None) => Ok(None),
    }
}

/// A journal in a bore: their nominals equal where both are given, and the
/// fit their classes make there, or why it is open.
fn journal_in_bore(
    journal: &PartInterface,
    bore: &PartInterface,
) -> Result<Result<FitReport, String>, MateRefusal> {
    if let (Some(j), Some(b)) = (journal.nominal, bore.nominal)
        && !near(j, b)
    {
        return Err(MateRefusal::Nominal {
            journal: j,
            bore: b,
            fit: format!("{}/{}", class(bore.fit), class(journal.fit)),
        });
    }
    let Some(d) = journal.nominal.or(bore.nominal) else {
        return Ok(Err("open: neither nominal is given".to_owned()));
    };
    let (Some(hole), Some(shaft)) = (bore.fit, journal.fit) else {
        let missing = match (bore.fit, journal.fit) {
            (None, None) => "neither class is given",
            (None, Some(_)) => "the bore's class is not given",
            (Some(_), None | Some(_)) => "the journal's class is not given",
        };
        return Ok(Err(format!(
            "open at Ø{d} {}/{}: {missing}",
            class(bore.fit),
            class(journal.fit)
        )));
    };
    match (limits(hole.class(), d), limits(shaft.class(), d)) {
        (Some(hole_limits), Some(shaft_limits)) => Ok(Ok(FitReport {
            hole,
            shaft,
            nominal: d,
            hole_limits,
            shaft_limits,
        })),
        (None, _) | (_, None) => Ok(Err(format!(
            "open at Ø{d} {}/{}: outside the ISO 286 tables here (to 500 mm)",
            hole.class(),
            shaft.class()
        ))),
    }
}

/// A mate on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MateId(pub(crate) usize);

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for MateId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownMate(self)
    }
    /// Its instances are on the board, and the ledger takes it: no pair
    /// over-constrained (a loop it closes is verified, not refused).
    fn admit(board: &Board, record: &Mate) -> Result<(), BoardError> {
        for end in record.ends.iter() {
            board
                .get(end.instance)
                .ok_or(BoardError::UnknownInstance(end.instance))?;
        }
        board.admit_mate(record).map_err(BoardError::Mate)
    }
    /// A mate `mates-with` each instance it joins.
    fn edges(_: &crate::board::Board, record: &Mate) -> Vec<(EdgeKind, Key)> {
        record
            .ends
            .iter()
            .map(|e| (EdgeKind::MatesWith, e.instance.key()))
            .collect()
    }
    no_facts!();
}

impl board_core::api::Handle<crate::table::Cad> for MateId {
    type Record = Mate;
    type Fact = std::convert::Infallible;
    type Resolved = std::convert::Infallible;
    crate::table::handle_common!(MateId, Mate, Mate);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Mate {
    type Id = MateId;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(kind: InterfaceKind, nominal: Option<f64>, fit: Option<&str>) -> PartInterface {
        PartInterface {
            name: kind.name().to_owned(),
            kind,
            nominal,
            fit: fit.and_then(Fit::parse),
            thread: None,
            layout: None,
            geometry: None,
        }
    }

    fn bolts(nominal: f64, thread: Option<&str>) -> PartInterface {
        PartInterface {
            nominal: Some(nominal),
            thread: thread.map(|t| Thread::parse(t).unwrap()),
            layout: Some(Layout::Circle {
                count: 4,
                pcd: 50.0,
                at: None,
            }),
            ..offer(InterfaceKind::BoltCircle, None, None)
        }
    }

    /// The kinds pair by the mate table, read either way round, through the
    /// one reading the brief's match takes (cad-core-071).
    #[test]
    fn kinds_mate_by_the_table() {
        use InterfaceKind::*;
        assert_eq!(Journal.mates_with(Bore), Some(Mating::JournalInBore));
        assert_eq!(Bore.mates_with(Journal), Some(Mating::JournalInBore));
        assert_eq!(Shoulder.mates_with(Face), Some(Mating::FaceOnFace));
        assert_eq!(Dog.mates_with(Dog), Some(Mating::Dogs));
        assert_eq!(Journal.mates_with(Face), None);
        assert_eq!(Shoulder.mates_with(Shoulder), None);
    }

    /// The joint rule (T5.5, R5): the tapped holes are the tap drill, the cleared
    /// holes a clearance of ISO 273 for the thread's major. The pair that is both
    /// is mated; one drilled to either size wrong is refused, the thread named.
    #[test]
    fn a_tapped_layout_and_a_cleared_one_make_the_joint_of_their_bolt() {
        let mate = |a: PartInterface, b: PartInterface| Mate::new("joint", end(0, a), end(1, b));
        assert!(mate(bolts(5.0, Some("M6x1")), bolts(6.6, None)).is_ok());
        assert!(mate(bolts(6.4, None), bolts(5.0, Some("M6x1"))).is_ok());
        // M10x1.5, tapped Ø8.5 and cleared Ø11: the toolroom's
        assert!(mate(bolts(8.5, Some("M10x1.5")), bolts(11.0, None)).is_ok());
        // the tap drill wrong
        let why = |r: Result<Mate, MateRefusal>| match r {
            Err(MateRefusal::Joint { why }) => why,
            other => panic!("{other:?}"),
        };
        assert!(
            why(mate(bolts(5.5, Some("M6x1")), bolts(6.6, None)))
                .contains("tapped with a Ø5 drill")
        );
        // the clearance none of the series
        assert!(why(mate(bolts(5.0, Some("M6x1")), bolts(6.5, None))).contains("ISO 273"));
        // a thread the table does not hold is open, and so is a layout with no nominal
        assert!(mate(bolts(12.0, Some("M14x2")), bolts(9.9, None)).is_ok());
        let open = PartInterface {
            nominal: None,
            ..bolts(0.0, None)
        };
        assert!(mate(bolts(5.0, Some("M6x1")), open).is_ok());
    }

    fn end(i: usize, o: PartInterface) -> MateEnd {
        MateEnd::new(InstanceId(i), o)
    }

    /// H7/g6 at Ø40: the bore 0 to +25 µm, the journal −9 to −25: a
    /// clearance fit, 9 to 50 µm; read either way round.
    #[test]
    fn a_journal_in_a_bore_reports_its_fit() {
        let journal = offer(InterfaceKind::Journal, Some(40.0), Some("g6"));
        let bore = offer(InterfaceKind::Bore, Some(40.0), Some("H7"));
        for (a, b) in [
            (journal.clone(), bore.clone()),
            (bore.clone(), journal.clone()),
        ] {
            let m = Mate::new("m", end(0, a), end(1, b)).unwrap();
            assert_eq!(m.mating(), Mating::JournalInBore);
            let fit = m.fit().unwrap().as_ref().unwrap();
            assert_eq!(fit.clearance(), (9.0, 50.0));
            assert_eq!(fit.kind(), "clearance");
            assert_eq!(
                fit.describe(),
                "Ø40 H7/g6: a clearance fit, clearance 9 to 50 µm"
            );
        }
        let press = offer(InterfaceKind::Journal, Some(40.0), Some("p6"));
        let m = Mate::new("m", end(0, press), end(1, bore.clone())).unwrap();
        let fit = m.fit().unwrap().as_ref().unwrap();
        assert_eq!(
            (fit.kind(), fit.clearance()),
            ("interference", (-42.0, -1.0))
        );
        let k6 = offer(InterfaceKind::Journal, Some(40.0), Some("k6"));
        let m = Mate::new("m", end(0, k6), end(1, bore.clone())).unwrap();
        let fit = m.fit().unwrap().as_ref().unwrap();
        assert_eq!((fit.kind(), fit.clearance()), ("transition", (-18.0, 23.0)));
        // a tbd journal declares no class: the fit is open, not wrong
        let tbd = offer(InterfaceKind::Journal, Some(40.0), None);
        let m = Mate::new("m", end(0, tbd), end(1, bore)).unwrap();
        assert_eq!(
            m.fit().unwrap().as_ref().unwrap_err(),
            "open at Ø40 H7/no class: the journal's class is not given"
        );
    }

    /// Red: a Ø38 journal in a Ø40 H7 bore is refused, the fit named.
    #[test]
    fn a_journal_of_another_nominal_is_refused_with_the_fit_named() {
        let journal = offer(InterfaceKind::Journal, Some(38.0), Some("g6"));
        let bore = offer(InterfaceKind::Bore, Some(40.0), Some("H7"));
        let r = Mate::new("m", end(0, journal), end(1, bore)).unwrap_err();
        assert_eq!(
            r,
            MateRefusal::Nominal {
                journal: 38.0,
                bore: 40.0,
                fit: "H7/g6".to_owned()
            }
        );
        assert!(r.message().contains("H7/g6"), "{}", r.message());
    }

    /// The helical row (T6.3): a threaded journal in a bore threaded alike
    /// is a helical joint, the thread on the mate; one threaded in a plain
    /// bore runs in it as a journal does; red, threads that differ are
    /// refused, both named.
    #[test]
    fn a_thread_in_a_thread_alike_is_helical_and_threads_that_differ_are_refused() {
        let threaded = |kind, t: &str| PartInterface {
            thread: Some(Thread::parse(t).unwrap()),
            ..offer(kind, Some(16.0), None)
        };
        let screw = threaded(InterfaceKind::Journal, "Tr16x4");
        let m = Mate::new(
            "m",
            end(0, screw.clone()),
            end(1, threaded(InterfaceKind::Bore, "Tr16x4")),
        )
        .unwrap();
        assert_eq!(m.mating(), Mating::Threaded);
        assert_eq!(m.mating().joint(), MateKind::Screw);
        assert_eq!(m.thread().map(Thread::pitch), Some(4.0));
        let plain = offer(InterfaceKind::Bore, Some(16.0), None);
        let m = Mate::new("m", end(0, screw.clone()), end(1, plain)).unwrap();
        assert_eq!((m.mating(), m.thread()), (Mating::JournalInBore, None));
        let r = Mate::new(
            "m",
            end(1, threaded(InterfaceKind::Bore, "M16x2")),
            end(0, screw),
        )
        .unwrap_err();
        assert_eq!(
            r,
            MateRefusal::Threads {
                journal: "Tr16x4".to_owned(),
                bore: "M16x2".to_owned()
            }
        );
        assert!(
            r.message().contains("Tr16x4") && r.message().contains("M16x2"),
            "{}",
            r.message()
        );
    }

    /// Red: kinds that make no pair are refused naming both; and a mate is
    /// between two instances.
    #[test]
    fn kinds_that_make_no_pair_are_refused_naming_both() {
        let face = offer(InterfaceKind::Face, None, None);
        let bore = offer(InterfaceKind::Bore, Some(40.0), Some("H7"));
        let r = Mate::new("m", end(0, face.clone()), end(1, bore.clone())).unwrap_err();
        assert_eq!(
            r,
            MateRefusal::Kinds {
                a: InterfaceKind::Face,
                b: InterfaceKind::Bore
            }
        );
        assert!(r.message().contains("a face does not mate with a bore"));
        for (a, b) in [
            (InterfaceKind::Bore, InterfaceKind::Bore),
            (InterfaceKind::Shoulder, InterfaceKind::Bore),
            (InterfaceKind::Shoulder, InterfaceKind::Shoulder),
            (InterfaceKind::BoltCircle, InterfaceKind::BoltPattern),
            (InterfaceKind::Axis, InterfaceKind::Journal),
        ] {
            assert!(Mating::of(a, b).is_none(), "{a:?} {b:?}");
        }
        let f = Mate::new("m", end(0, face.clone()), end(0, face)).unwrap_err();
        assert_eq!(f, MateRefusal::SameInstance);
    }

    /// A shoulder sits on a face as a face does, either way round: planar.
    #[test]
    fn a_shoulder_on_a_face_is_a_face_on_a_face() {
        for (a, b) in [
            (InterfaceKind::Shoulder, InterfaceKind::Face),
            (InterfaceKind::Face, InterfaceKind::Shoulder),
        ] {
            assert_eq!(Mating::of(a, b), Some((Mating::FaceOnFace, true)));
        }
        assert_eq!(Mating::FaceOnFace.joint(), MateKind::Planar);
    }

    /// A face on a face and an axis on an axis: no size to match.
    #[test]
    fn faces_and_axes_mate_alike() {
        for (kind, mating) in [
            (InterfaceKind::Face, Mating::FaceOnFace),
            (InterfaceKind::Axis, Mating::AxisOnAxis),
        ] {
            let m = Mate::new(
                "m",
                end(0, offer(kind, None, None)),
                end(1, offer(kind, None, None)),
            )
            .unwrap();
            assert_eq!((m.mating(), m.fit()), (mating, None));
        }
        assert_eq!(Mating::AxisOnAxis.joint(), MateKind::Cylindrical);
        assert_eq!(Mating::FaceOnFace.joint(), MateKind::Planar);
    }

    /// A taper seats in a taper of its gauge and included angle, a revolute
    /// joint by itself; another gauge or angle is refused as a fit's nominal
    /// is (cad-core-023 S4).
    #[test]
    fn a_taper_seats_in_a_taper_of_its_gauge_and_angle() {
        let taper = |gauge: f64, angle: f64| PartInterface {
            layout: Some(Layout::Cone { angle }),
            ..offer(InterfaceKind::Taper, Some(gauge), None)
        };
        let end = |i: usize, p: PartInterface| MateEnd::new(InstanceId(i), p);
        let m = Mate::new(
            "nose",
            end(0, taper(53.975, 14.25)),
            end(1, taper(53.975, 14.25)),
        )
        .unwrap();
        assert_eq!(m.mating(), Mating::Tapers);
        assert_eq!(m.mating().joint(), MateKind::Revolute);
        for other in [taper(53.975, 8.0), taper(80.0, 14.25)] {
            let refused = Mate::new("nose", end(0, taper(53.975, 14.25)), end(1, other));
            assert!(
                matches!(refused, Err(MateRefusal::Taper { .. })),
                "{refused:?}"
            );
        }
        // a taper with no angle declared yet (a tbd's) is open, not wrong
        let open = PartInterface {
            layout: None,
            ..taper(53.975, 0.0)
        };
        assert!(Mate::new("nose", end(0, taper(53.975, 14.25)), end(1, open)).is_ok());
        assert!(Mating::of(InterfaceKind::Taper, InterfaceKind::Journal).is_none());
    }

    /// Bolt layouts mate when their count and spacing are equal (a pattern's
    /// spacings in either order).
    #[test]
    fn bolt_layouts_mate_by_count_and_spacing() {
        let layout = |l: Layout| {
            let kind = match l {
                Layout::Circle { .. } => InterfaceKind::BoltCircle,
                Layout::Pattern { .. } | Layout::Row { .. } => InterfaceKind::BoltPattern,
                Layout::Pitch { .. } => InterfaceKind::Face,
                Layout::Cone { .. } => InterfaceKind::Taper,
                Layout::Gear { .. } => InterfaceKind::Gear,
            };
            PartInterface {
                layout: Some(l),
                ..offer(kind, Some(8.0), None)
            }
        };
        let feet = layout(Layout::Pattern {
            count: 4,
            across: 80.0,
            by: 50.0,
        });
        let turned = layout(Layout::Pattern {
            count: 4,
            across: 50.0,
            by: 80.0,
        });
        let m = Mate::new("m", end(0, feet.clone()), end(1, turned)).unwrap();
        assert_eq!(m.mating(), Mating::BoltPatterns);
        assert_eq!(m.mating().joint(), MateKind::Prismatic);
        let wide = layout(Layout::Pattern {
            count: 4,
            across: 90.0,
            by: 50.0,
        });
        let r = Mate::new("m", end(0, feet), end(1, wide)).unwrap_err();
        assert!(
            r.message().contains("4 holes on 80 × 50")
                && r.message().contains("4 holes on 90 × 50"),
            "{}",
            r.message()
        );
        let six = layout(Layout::Circle {
            count: 6,
            pcd: 60.0,
            at: None,
        });
        let five = layout(Layout::Circle {
            count: 5,
            pcd: 60.0,
            at: Some(0.0),
        });
        assert!(Mate::new("m", end(0, six.clone()), end(1, six.clone())).is_ok());
        assert!(Mate::new("m", end(0, six), end(1, five)).is_err());
    }
}
