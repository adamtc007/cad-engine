//! Parts as units (T3.1; ruling 7 on cad-asm-000). Each part an assembly
//! names is checked and built from its own file, as its own design, into its
//! own directory under the build's output directory; what comes onto the
//! assembly board is only what that build recorded: the hash of its source,
//! its envelope and volume, and each interface with the geometry it resolved
//! to, in the part's frame. Nothing here re-reads the part's history: the
//! geometry is read from the shapes the part's own last round reported.

use cad_board::api::core::Ops;
use std::path::{Path, PathBuf};

use cad_board::api::{
    assembly::{
        BomId, CylinderSite, InterfaceGeometry, InterfaceId, InterfaceKind, PartFacts,
        PartInterface, PlaneSite, SubAssemblyFacts,
    },
    board::Board,
    select::{ElementSet, Resolution},
    shape::{Curve, Shape, Surface, Vec3},
};

use crate::outcome::{Outcome, Status};

/// The hash of a part's source: FNV-1a, 64 bits, over its bytes. A record of
/// which source the facts are of, not a defence against tampering.
pub(crate) fn source_hash(src: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in src.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("fnv1a64:{h:016x}")
}

/// Where a part's own build writes its files: a directory of its own under
/// the build's, named from its file as written (`../parts/cap.cad` →
/// `up/parts/cap`), so two parts' documents never meet.
pub(crate) fn part_dir(out_dir: &Path, file: &str) -> PathBuf {
    let stem = file.strip_suffix(".cad").unwrap_or(file);
    stem.split('/')
        .map(|c| if c == ".." { "up" } else { c })
        .fold(out_dir.to_path_buf(), |p, c| p.join(c))
}

/// A part's recorded facts, from its own build: `None` for one that failed,
/// or that reported no body.
pub(crate) fn part_facts(o: &Outcome, src: &str) -> Option<PartFacts> {
    if o.status() == Status::Failed {
        return None;
    }
    let k = o.kernel()?;
    let board = o.board();
    let interfaces = board
        .iter::<InterfaceId>()
        .into_iter()
        .filter_map(|id| {
            let i = board.get(id)?;
            // the geometry of one resolved at the tip and of its kind and size
            let geometry = match (board.resolution(id), board.interface_check(id)) {
                // one on a datum plane lies in it, as the kernel placed it
                (Some(Resolution::Resolved(_)), Some(Ok(()))) if i.datum().is_some() => {
                    i.datum().and_then(|d| board.datum_frame(d)).map(|f| {
                        InterfaceGeometry::Plane(PlaneSite {
                            origin: f.origin(),
                            normal: f.n(),
                            outline: Vec::new(),
                        })
                    })
                }
                (Some(Resolution::Resolved(set)), Some(Ok(()))) => {
                    geometry(i.kind(), i.nominal(), set, shape_of(board, set, o)?)
                }
                _ => None,
            };
            Some(PartInterface {
                geometry,
                ..i.offer()
            })
        })
        .collect();
    Some(PartFacts {
        hash: source_hash(src),
        complete: o.status() == Status::Built,
        envelope: k.bounds?,
        volume: k.volume,
        mass: o.mass(),
        interfaces,
        assembly: None,
    })
}

/// A sub-assembly's recorded facts, from its own build as an assembly
/// (cad-asm-001 ruling 6): the box its links fill, its made parts' volume,
/// the interfaces it exposes outward (placed where its instances are, in its
/// own frame), and as an assembly how many instances it holds, the mobility
/// its own mates leave, and the volume its placeholders take. `None` for one
/// that failed, or that reported no body.
pub(crate) fn sub_facts(o: &Outcome, src: &str) -> Option<PartFacts> {
    if o.status() == Status::Failed {
        return None;
    }
    let k = o.kernel()?;
    let a = o.assembly()?;
    let board = o.board();
    Some(PartFacts {
        hash: source_hash(src),
        complete: o.status() == Status::Built,
        envelope: k.bounds?,
        volume: a.volume,
        mass: o.mass(),
        interfaces: board
            .iter::<InterfaceId>()
            .into_iter()
            .filter_map(|id| board.offer_through(id))
            .collect(),
        assembly: Some(Box::new(SubAssemblyFacts {
            instances: a.instances,
            mobility: a.dof.mobility,
            placeholders: o
                .instances()
                .iter()
                .filter(|i| i.tbd)
                .filter_map(|i| i.volume)
                .sum(),
            // its own bill: the one it records, else its instances collected
            bom: board
                .iter::<BomId>()
                .first()
                .and_then(|b| board.get(*b))
                .map_or_else(|| board.bill("bom"), Clone::clone)
                .items()
                .to_vec(),
            freedoms: board.freedom_report(),
            rides: board.rides(),
            pairs: a
                .interference
                .iter()
                .filter(|i| !i.clear_by_bounds)
                .map(|i| (i.a.clone(), i.b.clone()))
                .collect(),
        })),
    })
}

fn shape_of<'a>(board: &Board, set: &ElementSet, o: &'a Outcome) -> Option<&'a Shape> {
    o.topology.as_ref()?.shape(board.label(set.base())?)
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// An axis with its first clear component positive, so that it reads the
/// same whichever way the kernel reports it.
fn signed(a: Vec3) -> Vec3 {
    match a.iter().find(|c| c.abs() > 1e-9) {
        Some(c) if *c < 0.0 => [-a[0], -a[1], -a[2]],
        Some(_) | None => a,
    }
}

/// The points that bound a face along its surface: its edges' ends, and the
/// centres of its circular edges.
fn bounding_points(shape: &Shape, face: &cad_board::api::shape::ElementName) -> Vec<Vec3> {
    shape
        .edges
        .iter()
        .filter(|e| e.faces.contains(face))
        .flat_map(|e| match e.curve {
            Curve::Line { from, to } => vec![from, to],
            Curve::Circle { centre, .. } => vec![centre],
            Curve::Other => Vec::new(),
        })
        .collect()
}

/// The cylinder one or more faces of one surface make, from the least to the
/// greatest place along its axis that their edges reach.
fn cylinder(
    point: Vec3,
    axis: Vec3,
    radius: f64,
    bounds: impl IntoIterator<Item = Vec3>,
) -> CylinderSite {
    let direction = signed(axis);
    let along: Vec<f64> = bounds
        .into_iter()
        .map(|p| {
            dot(
                [p[0] - point[0], p[1] - point[1], p[2] - point[2]],
                direction,
            )
        })
        .collect();
    let lo = along.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = along.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let (lo, hi) = if lo.is_finite() { (lo, hi) } else { (0.0, 0.0) };
    CylinderSite {
        point: [
            point[0] + lo * direction[0],
            point[1] + lo * direction[1],
            point[2] + lo * direction[2],
        ],
        direction,
        diameter: 2.0 * radius,
        length: hi - lo,
    }
}

/// What the faces (or edges) an interface resolved to are, in the part's
/// frame, for its kind. The interface was checked of its kind and size there,
/// so a bore's faces are one cylinder, a face's one plane.
fn geometry(
    kind: InterfaceKind,
    nominal: Option<f64>,
    set: &ElementSet,
    shape: &Shape,
) -> Option<InterfaceGeometry> {
    let faces = set.faces();
    let round = |f: &cad_board::api::shape::FaceInfo| match f.surface {
        Surface::Cylinder {
            axis,
            radius,
            point,
        } => Some((point, axis, radius)),
        Surface::Plane { .. } | Surface::Cone { .. } | Surface::Other => None,
    };
    let circles = || {
        set.edges().iter().filter_map(|e| match e.curve {
            Curve::Circle {
                centre,
                axis,
                radius,
            } => Some((centre, axis, radius)),
            Curve::Line { .. } | Curve::Other => None,
        })
    };
    match kind {
        InterfaceKind::Bore
        | InterfaceKind::Journal
        | InterfaceKind::Axis
        | InterfaceKind::Gear => {
            let site = if faces.is_empty() {
                let (c, axis, r) = circles().next()?;
                cylinder(c, axis, r, circles().map(|(centre, _, _)| centre))
            } else {
                // the one circle the faces make: a lobed bore's is the
                // circle inscribed in its lobes (a composite interface, T4.2)
                let (point, axis, r) = set
                    .one_circle(kind == InterfaceKind::Bore)
                    .or_else(|| faces.first().and_then(round))?;
                let bounds: Vec<Vec3> = faces
                    .iter()
                    .flat_map(|f| bounding_points(shape, &f.name))
                    .collect();
                cylinder(point, axis, r, bounds)
            };
            Some(InterfaceGeometry::Cylinder(site))
        }
        InterfaceKind::BoltCircle | InterfaceKind::BoltPattern => {
            let holes = if faces.is_empty() {
                circles()
                    .map(|(c, axis, r)| cylinder(c, axis, r, [c]))
                    .collect()
            } else {
                faces
                    .iter()
                    .map(|f| {
                        let (point, axis, r) = round(f)?;
                        Some(cylinder(point, axis, r, bounding_points(shape, &f.name)))
                    })
                    .collect::<Option<Vec<_>>>()?
            };
            Some(InterfaceGeometry::Holes(holes))
        }
        // a taper: where its gauge diameter crosses the axis, and the way the
        // cone narrows (cad-core-023 S4)
        InterfaceKind::Taper => {
            let gauge = nominal?;
            let Surface::Cone {
                axis,
                radius,
                point,
                half_angle,
            } = faces.first()?.surface
            else {
                return None;
            };
            let slope = half_angle.tan();
            if slope.abs() < 1e-12 {
                return None;
            }
            let t = (gauge / 2.0 - radius) / slope;
            let narrows = if slope > 0.0 { axis.map(|c| -c) } else { axis };
            let span = cylinder(
                point,
                axis,
                radius,
                bounding_points(shape, &faces.first()?.name),
            );
            Some(InterfaceGeometry::Cone(CylinderSite {
                point: [
                    point[0] + t * axis[0],
                    point[1] + t * axis[1],
                    point[2] + t * axis[2],
                ],
                direction: narrows,
                diameter: gauge,
                length: span.length,
            }))
        }
        // the seven kinds a brief says (cad-core-100): no drawn interface is
        // one yet, so none has a site
        InterfaceKind::Hinge
        | InterfaceKind::Slideway
        | InterfaceKind::Spline
        | InterfaceKind::Clamp
        | InterfaceKind::Eye
        | InterfaceKind::RopeEnd
        | InterfaceKind::Rope
        | InterfaceKind::Sheave
        | InterfaceKind::Cleat => None,
        InterfaceKind::Face | InterfaceKind::Shoulder | InterfaceKind::Dog => {
            // one face, or a seat of several on one plane (checked so): the
            // plane, from the faces' outlines' centroid weighed by area
            let first = faces.first()?;
            let Surface::Plane { normal, .. } = first.surface else {
                return None;
            };
            let area: f64 = faces.iter().map(|f| f.area).sum();
            let origin = if faces.len() == 1 || area <= 0.0 {
                first.boundary
            } else {
                let w = faces.iter().fold([0.0; 3], |a, f| {
                    [
                        a[0] + f.boundary[0] * f.area,
                        a[1] + f.boundary[1] * f.area,
                        a[2] + f.boundary[2] * f.area,
                    ]
                });
                [w[0] / area, w[1] / area, w[2] / area]
            };
            Some(InterfaceGeometry::Plane(PlaneSite {
                origin,
                normal,
                outline: shape
                    .edges
                    .iter()
                    .filter(|e| faces.iter().any(|f| e.faces.contains(&f.name)))
                    .map(|e| e.curve)
                    .collect(),
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parts_directory_is_its_file_without_the_extension() {
        let out = Path::new("/o");
        assert_eq!(part_dir(out, "housing.cad"), Path::new("/o/housing"));
        assert_eq!(
            part_dir(out, "../parts/cap.cad"),
            Path::new("/o/up/parts/cap")
        );
    }

    #[test]
    fn the_source_hash_is_fnv1a_64() {
        // the published FNV-1a 64 test vectors
        assert_eq!(source_hash(""), "fnv1a64:cbf29ce484222325");
        assert_eq!(source_hash("a"), "fnv1a64:af63dc4c8601ec8c");
        assert_ne!(source_hash("120 mm"), source_hash("121 mm"));
    }

    #[test]
    fn a_cylinder_runs_from_its_least_place_along_the_axis() {
        // a Ø40 bore on (60, 40), its axis reported downward, its rims at z 0 and 59
        let site = cylinder(
            [60.0, 40.0, 30.0],
            [0.0, 0.0, -1.0],
            20.0,
            [[60.0, 40.0, 59.0], [60.0, 40.0, 0.0]],
        );
        assert_eq!(site.direction, [0.0, 0.0, 1.0]);
        assert_eq!(site.point, [60.0, 40.0, 0.0]);
        assert_eq!((site.diameter, site.length), (40.0, 59.0));
    }
}
