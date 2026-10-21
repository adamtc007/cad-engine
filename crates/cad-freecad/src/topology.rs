//! The topology the kernel reports for each feature, as the board's plain data.
//!
//! The report carries one line per face and per edge: the kernel's surface or
//! curve type, its geometry, which faces bound an edge, and the names the
//! kernel's element map gave it. This module reads those lines and classifies
//! each element's *origin* from the map's tags (`FAC`: the profile's own face;
//! `:G0;XTR`: the end of a sweep; `:G;XTR`: swept from an edge or vertex;
//! `:U;XTR`: a profile edge carried to the end; `CUT`: made by a cut). Nothing
//! else of the kernel's naming leaves this crate.

use cad_board::api::{
    Curve, Curve2, EdgeInfo, ElementName, FaceInfo, Origin, Shape, Surface, Topology, Vec3,
    VertexInfo, ViewEdge, ViewGeometry, ViewVertex,
};

use crate::run::Report;

fn vec3(s: &str) -> Option<Vec3> {
    let mut it = s.split(',').map(|x| x.parse::<f64>());
    let v = [it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?];
    it.next().is_none().then_some(v)
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn face_origin(names: &str) -> Origin {
    if names.contains("CUT") {
        Origin::Cut
    } else if names.contains(";FAC;") {
        Origin::StartCap
    } else if names.contains(":G0;XTR") {
        Origin::EndCap
    } else if names.contains(":G;XTR") {
        Origin::Lateral
    } else {
        Origin::Other
    }
}

fn edge_origin(names: &str) -> Origin {
    if names.contains("CUT") {
        Origin::Cut
    } else if names.contains(":U;XTR") {
        Origin::EndRim
    } else if names.contains(":G;XTR") {
        Origin::Lateral
    } else {
        Origin::Other
    }
}

fn face(name: &str, value: &str) -> Option<FaceInfo> {
    let f: Vec<&str> = value.split('|').collect();
    let [
        kind,
        normal,
        centre,
        boundary,
        area,
        axis,
        radius,
        point,
        at,
        names,
    ] = f.as_slice()
    else {
        return None;
    };
    let (normal, centre, boundary, axis, point, at) = (
        vec3(normal)?,
        vec3(centre)?,
        vec3(boundary)?,
        vec3(axis)?,
        vec3(point)?,
        vec3(at)?,
    );
    // a cylinder whose normal at a point on it faces its axis has the material
    // outside it: the wall of a hole
    let radial = {
        let d = [at[0] - point[0], at[1] - point[1], at[2] - point[2]];
        let t = dot(d, axis);
        [d[0] - t * axis[0], d[1] - t * axis[1], d[2] - t * axis[2]]
    };
    let inward = *kind == "Cylinder" && dot(radial, normal) < 0.0;
    let surface = match *kind {
        "Plane" => Surface::Plane {
            normal,
            offset: dot(normal, centre),
        },
        "Cylinder" => Surface::Cylinder {
            axis,
            radius: radius.parse().ok()?,
            point,
        },
        _ => Surface::Other,
    };
    Some(FaceInfo {
        name: ElementName::new(name),
        surface,
        centre,
        boundary,
        area: area.parse().ok()?,
        origin: face_origin(names),
        inward,
    })
}

fn edge(name: &str, value: &str) -> Option<EdgeInfo> {
    let f: Vec<&str> = value.split('|').collect();
    let [kind, from, to, centre, axis, radius, faces, names] = f.as_slice() else {
        return None;
    };
    let curve = match *kind {
        "Line" => Curve::Line {
            from: vec3(from)?,
            to: vec3(to)?,
        },
        "Circle" => Curve::Circle {
            centre: vec3(centre)?,
            axis: vec3(axis)?,
            radius: radius.parse().ok()?,
        },
        _ => Curve::Other,
    };
    Some(EdgeInfo {
        name: ElementName::new(name),
        curve,
        faces: faces.split_whitespace().map(ElementName::new).collect(),
        origin: edge_origin(names),
    })
}

/// Where the kernel put a sketch: the origin of its frame and its two axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub origin: Vec3,
    pub x: Vec3,
    pub y: Vec3,
}

/// The frame the report gives a sketch, if it gives one well formed.
pub fn frame(report: &Report, sketch: &str) -> Option<Frame> {
    frame_at(report, &format!("sketch.{sketch}.frame"))
}

/// The placement the report gives a datum, if it gives one well formed.
pub fn datum_frame(report: &Report, datum: &str) -> Option<Frame> {
    frame_at(report, &format!("datum.{datum}.frame"))
}

fn frame_at(report: &Report, key: &str) -> Option<Frame> {
    let value = report.get(key)?;
    let mut parts = value.split('|').map(vec3);
    let frame = Frame {
        origin: parts.next()??,
        x: parts.next()??,
        y: parts.next()??,
    };
    parts.next().is_none().then_some(frame)
}

/// The shape of one kernel object, if the report holds every line of it well formed.
fn shape(report: &Report, object: &str) -> Option<Shape> {
    let prefix = format!("topo.{object}.");
    let mut out = Shape::default();
    let mut seen = false;
    for (key, value) in report.range(prefix.clone()..) {
        let Some(name) = key.strip_prefix(&prefix) else {
            break;
        };
        seen = true;
        if name.starts_with("Face") {
            out.faces.push(face(name, value)?);
        } else if name.starts_with("Edge") {
            out.edges.push(edge(name, value)?);
        } else if name.starts_with("Vertex") {
            out.vertices.push(VertexInfo {
                name: ElementName::new(name),
                point: vec3(value)?,
            });
        }
    }
    seen.then_some(out)
}

/// The topology of each feature, keyed by its board label. `objects` pairs a
/// board label with the kernel object built for it. A feature the report has
/// no (or a malformed) shape for is left out, and the board calls it gone.
pub fn topology(report: &Report, objects: &[(String, String)]) -> Topology {
    let mut t = Topology::new();
    for (label, object) in objects {
        if let Some(s) = shape(report, object) {
            t.insert(label.clone(), s);
        }
    }
    t
}

/// What the kernel drew of the view object `name`: the point of the solid its
/// edges are drawn about, and each edge and vertex by its index in the view's
/// own geometry (`Edge0`, `Vertex0`, ...), as a dimension's 2D references name them.
pub fn view_geometry(r: &Report, name: &str) -> Option<ViewGeometry> {
    let centre = vec3(r.get(&format!("view.{name}.centre"))?)?;
    let mut edges = Vec::new();
    for i in 0.. {
        let key = format!("Edge{i}");
        let Some(line) = r.get(&format!("view.{name}.{key}")) else {
            break;
        };
        let f: Vec<&str> = line.split('|').collect();
        let [kind, from, to, arc_centre, radius] = f.as_slice() else {
            return None;
        };
        let flat = |s: &str| vec3(s).map(|v| [v[0], v[1]]);
        let curve = match *kind {
            "Line" | "LineSegment" => Curve2::Line {
                from: flat(from)?,
                to: flat(to)?,
            },
            "Circle" => Curve2::Circle {
                centre: flat(arc_centre)?,
                radius: radius.parse().ok()?,
            },
            _ => Curve2::Other,
        };
        edges.push(ViewEdge {
            name: ElementName::new(key),
            curve,
        });
    }
    let mut vertices = Vec::new();
    for i in 0.. {
        let key = format!("Vertex{i}");
        let Some(at) = r.get(&format!("view.{name}.{key}")) else {
            break;
        };
        let at = vec3(at)?;
        vertices.push(ViewVertex {
            name: ElementName::new(key),
            at: [at[0], at[1]],
        });
    }
    Some(ViewGeometry {
        centre,
        edges,
        vertices,
    })
}

/// The value the kernel shows for the dimension object `name`, in mm.
pub fn dimension_value(r: &Report, name: &str) -> Option<f64> {
    r.get(&format!("dim.{name}.value"))?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(pairs: &[(&str, &str)]) -> Report {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn origins_are_read_from_the_element_map_tags() {
        assert_eq!(face_origin("#d:1;FAC;:H126e:4,F"), Origin::StartCap);
        assert_eq!(face_origin("#14:1;:G0;XTR;:H126e:8,F"), Origin::EndCap);
        assert_eq!(face_origin("#d:2;:G;XTR;:H126e:7,F"), Origin::Lateral);
        assert_eq!(face_origin("#23:1;:M;CUT;:H-77a:7,F"), Origin::Cut);
        assert_eq!(face_origin("#16:1;:H779,F"), Origin::Other);
        assert_eq!(edge_origin("#16:1;:U;XTR;:H126e:7,E"), Origin::EndRim);
        assert_eq!(edge_origin("#f:1;:G;XTR;:H126e:7,E"), Origin::Lateral);
        assert_eq!(edge_origin("#1d:1;:M;CUT;:H-77a:7,E"), Origin::Cut);
        assert_eq!(edge_origin("#b:1;:H126e,E"), Origin::Other);
    }

    #[test]
    fn a_face_and_an_edge_are_read_from_their_lines() {
        let r = report(&[
            (
                "topo.pad.Face6",
                "Plane|0.0,0.0,1.0|20.0,10.0,10.0|20.0,10.0,10.0|800.0|0.0,0.0,1.0|0.0|0.0,0.0,10.0|0.0,0.0,10.0|#14:1;:G0;XTR;:H126e:8,F",
            ),
            (
                "topo.pad.Edge4",
                "Line|0.0,0.0,10.0|40.0,0.0,10.0|0.0,0.0,0.0|0.0,0.0,0.0|0.0|Face3 Face6|#16:1;:U;XTR;:H126e:7,E",
            ),
        ]);
        let t = topology(&r, &[("pad".into(), "pad".into())]);
        let s = t.shape("pad").unwrap();
        assert_eq!(s.faces.len(), 1);
        assert_eq!(s.faces[0].origin, Origin::EndCap);
        assert!(
            matches!(s.faces[0].surface, Surface::Plane { offset, .. } if (offset - 10.0).abs() < 1e-9)
        );
        assert_eq!(s.edges[0].origin, Origin::EndRim);
        assert_eq!(
            s.edges[0].faces,
            vec![ElementName::new("Face3"), ElementName::new("Face6")]
        );
    }

    #[test]
    fn a_cylinder_whose_normal_faces_its_axis_is_a_holes_wall() {
        // FreeCAD 1.1.4 on a Ø40 bore: the normal at (80, 40, 0) is -x, toward the axis at x = 60
        let bore = "Cylinder|-1.0,-0.0,-0.0|60.0,40.0,30.0|60.0,40.0,30.0|7539.8|0.0,0.0,1.0|20.0|60.0,40.0,60.0|80.0,40.0,0.0|#23:1;:M;CUT;:H-c66:7,F";
        let shaft = "Cylinder|1.0,0.0,0.0|0.0,0.0,15.0|0.0,0.0,15.0|1884.9|0.0,0.0,1.0|10.0|0.0,0.0,0.0|10.0,0.0,0.0|#1:1;:H1,F";
        assert!(face("Face7", bore).unwrap().inward);
        assert!(!face("Face1", shaft).unwrap().inward);
    }

    #[test]
    fn a_feature_with_no_lines_or_a_bad_line_has_no_shape() {
        let r = report(&[("topo.other.Face1", "Plane|garbage")]);
        let t = topology(
            &r,
            &[("pad".into(), "pad".into()), ("o".into(), "other".into())],
        );
        assert!(t.shape("pad").is_none());
        assert!(t.shape("o").is_none());
    }
}
