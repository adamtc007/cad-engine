//! Parts as units (V&S: The board, layers 7–8; Validity is tiered, "mates
//! reference interfaces, and interfaces reference topology"; ruling 7 on
//! cad-asm-000). A part made in a file of its own is built there, as its own
//! design, and only its recorded facts come onto the assembly board: its
//! envelope, its volume and each interface with its resolved geometry in the
//! part's frame. Its history, sketches and features are not here, so nothing
//! on the assembly board can reference them. A `tbd` part brings its name, its
//! envelope if declared and the interfaces it declares (Law 12).

use crate::interface::{Fit, InterfaceKind};
use crate::topology::{Curve, Vec3};

/// An axis-aligned box: its least and greatest corners, in mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundingBox {
    pub min: Vec3,
    pub max: Vec3,
}

/// The space a `tbd` part is declared to take, in its own frame: a box from
/// its origin along x, y and z, or a cylinder on its z axis from its origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Envelope {
    Box { x: f64, y: f64, z: f64 },
    Cylinder { diameter: f64, length: f64 },
}

impl Envelope {
    pub fn bbox(self) -> BoundingBox {
        match self {
            Envelope::Box { x, y, z } => BoundingBox {
                min: [0.0; 3],
                max: [x, y, z],
            },
            Envelope::Cylinder { diameter, length } => {
                let r = diameter / 2.0;
                BoundingBox {
                    min: [-r, -r, 0.0],
                    max: [r, r, length],
                }
            }
        }
    }

    pub fn volume(self) -> f64 {
        match self {
            Envelope::Box { x, y, z } => x * y * z,
            Envelope::Cylinder { diameter, length } => {
                std::f64::consts::PI * diameter * diameter / 4.0 * length
            }
        }
    }
}

/// A cylinder an interface resolved to, in the part's frame: where its axis
/// starts (the end of the cylinder whose position along the axis is least),
/// the axis's direction (its first clear component positive), its diameter,
/// and how far it runs along the axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CylinderSite {
    pub point: Vec3,
    pub direction: Vec3,
    pub diameter: f64,
    pub length: f64,
}

/// A planar face an interface resolved to, in the part's frame: the centroid
/// of its outline, its normal out of the material, and the edges that bound it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaneSite {
    pub origin: Vec3,
    pub normal: Vec3,
    pub outline: Vec<Curve>,
}

/// What an interface resolved to inside its part: bore and journal, one
/// cylinder; face and shoulder, one plane; bolt circle and bolt pattern, the
/// holes' cylinders.
#[derive(Clone, Debug, PartialEq)]
pub enum InterfaceGeometry {
    Cylinder(CylinderSite),
    Plane(PlaneSite),
    Holes(Vec<CylinderSite>),
}

/// An interface of a made part, as its own build left it: declared, and its
/// geometry where it resolved there, of its kind and size; `None` where the
/// part's build left it pending or did not resolve it.
#[derive(Clone, Debug, PartialEq)]
pub struct PartInterface {
    pub name: String,
    pub kind: InterfaceKind,
    pub nominal: Option<f64>,
    pub fit: Option<Fit>,
    pub geometry: Option<InterfaceGeometry>,
}

/// A made part's recorded facts, from its own build: the hash of its source,
/// whether that build was complete (`false`: it was Partial, and these are the
/// facts of what it determined), the box it fills and its volume, in its own
/// frame, and its interfaces.
#[derive(Clone, Debug, PartialEq)]
pub struct PartFacts {
    pub hash: String,
    pub complete: bool,
    pub envelope: BoundingBox,
    pub volume: f64,
    pub interfaces: Vec<PartInterface>,
}

/// Where a part on the board comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum PartSource {
    /// Made in a file of its own (as written, relative to the file that names
    /// it); its facts once its own build has given them, `None` before (a
    /// check runs no build).
    Made {
        file: String,
        facts: Option<PartFacts>,
    },
    /// Not yet designed (`tbd part`): the space it takes, if declared.
    Tbd { envelope: Option<Envelope> },
}

/// A part on the board: the name it is known by here, and where it comes from.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub source: PartSource,
}

impl Part {
    pub fn is_tbd(&self) -> bool {
        matches!(self.source, PartSource::Tbd { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_envelope_is_a_box_from_the_origin_or_a_cylinder_on_z() {
        let b = Envelope::Box {
            x: 100.0,
            y: 80.0,
            z: 20.0,
        };
        assert_eq!(
            b.bbox(),
            BoundingBox {
                min: [0.0; 3],
                max: [100.0, 80.0, 20.0]
            }
        );
        assert_eq!(b.volume(), 160_000.0);
        let c = Envelope::Cylinder {
            diameter: 50.0,
            length: 300.0,
        };
        assert_eq!(
            c.bbox(),
            BoundingBox {
                min: [-25.0, -25.0, 0.0],
                max: [25.0, 25.0, 300.0]
            }
        );
        assert!((c.volume() - 589_048.622_548_086_2).abs() < 1e-6);
    }
}
