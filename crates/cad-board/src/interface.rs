//! Interfaces (V&S: The board, layer 7; Validity is tiered): the named mating
//! sites a part exposes, each with a kind, a nominal size and a tolerance
//! class, resolving to topology inside the part through a reference. Mates
//! (T3) reference interfaces, and interfaces reference topology: assembly
//! never touches a raw face.
//!
//! What the board can say of an interface from the facts: whether the
//! topology it resolved to is of its kind and its size. A bore declared Ø40
//! whose face is Ø38 is a mismatch, named, never a guess.

use crate::select::{ElementSet, RefId};
use crate::topology::{Curve, Surface, Vec3, dot, near};

/// What an interface is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfaceKind {
    /// An outside cylinder that runs in a bore.
    Journal,
    /// An inside cylinder a journal runs in.
    Bore,
    /// A planar face square to an axis, that locates along it.
    Shoulder,
    /// A set of equal holes that bolt the part down.
    BoltCircle,
    /// A planar face that mates with another.
    Face,
}

impl InterfaceKind {
    pub(crate) const ALL: [InterfaceKind; 5] = [
        InterfaceKind::Journal,
        InterfaceKind::Bore,
        InterfaceKind::Shoulder,
        InterfaceKind::BoltCircle,
        InterfaceKind::Face,
    ];

    pub fn name(self) -> &'static str {
        match self {
            InterfaceKind::Journal => "journal",
            InterfaceKind::Bore => "bore",
            InterfaceKind::Shoulder => "shoulder",
            InterfaceKind::BoltCircle => "bolt-circle",
            InterfaceKind::Face => "face",
        }
    }

    pub fn parse(name: &str) -> Option<InterfaceKind> {
        InterfaceKind::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Whether it is sized by a diameter.
    pub fn sized(self) -> bool {
        match self {
            InterfaceKind::Journal
            | InterfaceKind::Bore
            | InterfaceKind::Shoulder
            | InterfaceKind::BoltCircle => true,
            InterfaceKind::Face => false,
        }
    }
}

/// The common ISO 286 classes: a fundamental deviation (capital for a hole,
/// small for a shaft) and an IT grade.
pub const FIT_CLASSES: [&str; 34] = [
    // holes
    "H6", "H7", "H8", "H9", "H11", "G6", "G7", "F7", "F8", "E8", "E9", "D9", "D10", "C11", "JS7",
    "K7", "M7", "N7", "P7", // shafts
    "h6", "h7", "h8", "h9", "h11", "g6", "f7", "e8", "d9", "c11", "js6", "k6", "m6", "n6", "p6",
];

/// A tolerance class from the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fit(&'static str);

impl Fit {
    /// The class written, if the table holds it.
    pub fn parse(class: &str) -> Option<Fit> {
        FIT_CLASSES.iter().find(|c| **c == class).map(|c| Fit(c))
    }

    pub fn class(self) -> &'static str {
        self.0
    }

    /// A hole's class (capital letter) or a shaft's.
    pub fn for_hole(self) -> bool {
        self.0.starts_with(|c: char| c.is_ascii_uppercase())
    }

    /// The IT grade.
    #[cfg(test)]
    pub(crate) fn grade(self) -> u32 {
        self.0
            .trim_start_matches(|c: char| c.is_ascii_alphabetic())
            .parse()
            .unwrap_or(0)
    }
}

/// An interface on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InterfaceId(pub(crate) usize);

/// An interface as declared.
#[derive(Clone, Debug, PartialEq)]
pub struct Interface {
    pub(crate) name: String,
    pub(crate) kind: InterfaceKind,
    /// The reference it resolves through.
    pub(crate) reference: RefId,
    /// The nominal diameter, in mm, for a kind sized by one.
    pub(crate) nominal: Option<f64>,
    pub(crate) fit: Option<Fit>,
    /// For a bolt circle: how many holes, and the centres they lie on (across
    /// and by, for holes on a rectangle).
    pub(crate) count: Option<u32>,
    pub(crate) centres: Option<(f64, f64)>,
}

impl Interface {
    /// An interface offered at `reference`: for a bolt circle, `count` holes
    /// of Ø`nominal` on `centres` (across, by).
    pub fn new(
        name: String,
        kind: InterfaceKind,
        reference: RefId,
        nominal: Option<f64>,
        fit: Option<Fit>,
        count: Option<u32>,
        centres: Option<(f64, f64)>,
    ) -> Interface {
        Interface {
            name,
            kind,
            reference,
            nominal,
            fit,
            count,
            centres,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> InterfaceKind {
        self.kind
    }

    /// The reference it resolves through.
    pub fn reference(&self) -> RefId {
        self.reference
    }

    /// The nominal diameter, in mm, for a kind sized by one.
    pub fn nominal(&self) -> Option<f64> {
        self.nominal
    }

    pub fn fit(&self) -> Option<Fit> {
        self.fit
    }
}

/// How the topology an interface resolved to differs from what it declares.
#[derive(Clone, Debug, PartialEq)]
pub struct Mismatch {
    pub expected: String,
    pub found: String,
}

fn mismatch(expected: impl Into<String>, found: impl Into<String>) -> Result<(), Mismatch> {
    Err(Mismatch {
        expected: expected.into(),
        found: found.into(),
    })
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// A cylinder or a circle: where its axis passes, which way, its radius, and
/// whether the material is outside it (for a face; unknown for an edge).
struct Round {
    point: Vec3,
    axis: Vec3,
    radius: f64,
    inward: Option<bool>,
}

fn rounds(set: &ElementSet) -> Option<Vec<Round>> {
    if !set.faces.is_empty() {
        set.faces
            .iter()
            .map(|f| match f.surface {
                Surface::Cylinder {
                    axis,
                    radius,
                    point,
                } => Some(Round {
                    point,
                    axis,
                    radius,
                    inward: Some(f.inward),
                }),
                Surface::Plane { .. } | Surface::Other => None,
            })
            .collect()
    } else {
        set.edges
            .iter()
            .map(|e| match e.curve {
                Curve::Circle {
                    centre,
                    axis,
                    radius,
                } => Some(Round {
                    point: centre,
                    axis,
                    radius,
                    inward: None,
                }),
                Curve::Line { .. } | Curve::Other => None,
            })
            .collect()
    }
}

/// Whether two rounds share one axis line.
fn coaxial(a: &Round, b: &Round) -> bool {
    let d = sub(b.point, a.point);
    let t = dot(d, a.axis);
    let perp = [
        d[0] - t * a.axis[0],
        d[1] - t * a.axis[1],
        d[2] - t * a.axis[2],
    ];
    near(dot(a.axis, b.axis).abs(), 1.0) && dot(perp, perp).sqrt() <= 1e-6
}

fn diameter(d: f64) -> String {
    format!("Ø{d}")
}

impl Interface {
    /// Whether the topology the reference resolved to is of the interface's
    /// kind and size. `largest_circle`, for a shoulder, is the diameter of the
    /// largest circle bounding its face, which the caller reads from the shape.
    pub fn check(&self, set: &ElementSet, largest_circle: Option<f64>) -> Result<(), Mismatch> {
        let kind = self.kind.name();
        match self.kind {
            InterfaceKind::Face => match set.faces.as_slice() {
                [only] if matches!(only.surface, Surface::Plane { .. }) => Ok(()),
                _ => mismatch(
                    "one planar face",
                    format!("{} elements, not one plane", set.names.len()),
                ),
            },
            InterfaceKind::Shoulder => {
                let ([only], Some(d)) = (set.faces.as_slice(), largest_circle) else {
                    return mismatch("one planar face bounded by a circle", "something else");
                };
                if !matches!(only.surface, Surface::Plane { .. }) {
                    return mismatch("a planar face", "a face that is not planar");
                }
                self.size(d)
            }
            InterfaceKind::Bore | InterfaceKind::Journal => {
                let Some(rounds) = rounds(set).filter(|r| !r.is_empty()) else {
                    return mismatch(
                        format!("the cylinder of a {kind}"),
                        "a face or edge that is not round",
                    );
                };
                let inside = self.kind == InterfaceKind::Bore;
                if rounds.iter().any(|r| r.inward.is_some_and(|i| i != inside)) {
                    return mismatch(
                        format!("a {kind}"),
                        if inside {
                            "an outside cylinder (a journal)"
                        } else {
                            "an inside cylinder (a bore)"
                        },
                    );
                }
                if !rounds
                    .iter()
                    .all(|r| coaxial(&rounds[0], r) && near(r.radius, rounds[0].radius))
                {
                    return mismatch(
                        "one cylinder",
                        format!(
                            "{} cylinders on different axes or of different sizes",
                            rounds.len()
                        ),
                    );
                }
                self.size(2.0 * rounds[0].radius)
            }
            InterfaceKind::BoltCircle => {
                let Some(rounds) = rounds(set).filter(|r| !r.is_empty()) else {
                    return mismatch("the walls of holes", "a face or edge that is not round");
                };
                if rounds.iter().any(|r| r.inward == Some(false)) {
                    return mismatch("holes", "an outside cylinder");
                }
                if let Some(n) = self.count
                    && usize::try_from(n).ok() != Some(rounds.len())
                {
                    return mismatch(format!("{n} holes"), format!("{} holes", rounds.len()));
                }
                if !rounds.iter().all(|r| near(r.radius, rounds[0].radius)) {
                    return mismatch("holes of one size", "holes of different sizes");
                }
                self.size(2.0 * rounds[0].radius)?;
                if let Some((across, by)) = self.centres {
                    // the centres' extents square to the axis, in either order
                    let axis = rounds[0].axis;
                    let (u, v) = crate::frame::square_to(axis);
                    let span = |dir: Vec3| {
                        let ts: Vec<f64> = rounds.iter().map(|r| dot(r.point, dir)).collect();
                        ts.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                            - ts.iter().copied().fold(f64::INFINITY, f64::min)
                    };
                    let (a, b) = (span(u), span(v));
                    let fits = (near(a, across) && near(b, by)) || (near(a, by) && near(b, across));
                    if !fits {
                        return mismatch(
                            format!("centres on {across} × {by}"),
                            format!("centres on {a} × {b}"),
                        );
                    }
                }
                Ok(())
            }
        }
    }

    fn size(&self, found: f64) -> Result<(), Mismatch> {
        match self.nominal {
            Some(d) if !near(d, found) => mismatch(diameter(d), diameter(found)),
            Some(_) | None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fit_table_holds_the_common_classes() {
        let h7 = Fit::parse("H7").unwrap();
        assert!(h7.for_hole());
        assert_eq!(h7.grade(), 7);
        let g6 = Fit::parse("g6").unwrap();
        assert!(!g6.for_hole());
        assert_eq!(Fit::parse("JS7").map(Fit::grade), Some(7));
        assert_eq!(Fit::parse("H5"), None);
        assert_eq!(Fit::parse("Q7"), None);
        assert_eq!(Fit::parse("h"), None);
    }

    #[test]
    fn kinds_read_by_name() {
        for k in InterfaceKind::ALL {
            assert_eq!(InterfaceKind::parse(k.name()), Some(k));
        }
        assert!(!InterfaceKind::Face.sized());
    }
}
