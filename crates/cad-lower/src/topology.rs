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
    drawing::{Curve2, ViewEdge, ViewGeometry, ViewVertex},
    shape::{
        Curve, EdgeInfo, ElementName, FaceInfo, Origin, Shape, Surface, Swept, Topology, Vec3,
        VertexInfo,
    },
};

use cad_document::api::kernel::Report;

/// A step's volume changed by no more than this has removed nothing: the
/// report's volumes are rounded to four places.
const VOLUME_LOOSE: f64 = 1e-3;

fn vec3(s: &str) -> Option<Vec3> {
    let mut it = s.split(',').map(|x| x.parse::<f64>());
    let v = [it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?];
    it.next().is_none().then_some(v)
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn face_origin(names: &str) -> Origin {
    if names.contains(":G;FLT") || names.contains(":G;CHF") {
        Origin::Dressed
    } else if names.contains("CUT") {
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

/// The sketch element a face's history names, from the kernel's line for
/// it (`profile:g3;SKT`, `profile:g2v22;SKT`): the board label of the
/// sketch the history reaches (`objects` pairs labels with object names),
/// the element's place (the kernel's geometry number, which lowering keeps
/// in the board's place order) and, for a corner, which of its ends.
fn swept(text: &str, objects: &[(String, String)]) -> Option<Swept> {
    let (object, name) = text.split_once(':')?;
    // a cut's own face: its history stops at the tool shape (no object), at
    // one of the tool's faces
    if object.is_empty()
        && let Some(n) = name
            .strip_prefix("Face")
            .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    {
        return Some(Swept::of_tool(n.parse().ok()?));
    }
    let sketch = objects
        .iter()
        .find(|(_, o)| o == object)
        .map(|(l, _)| l.clone())?;
    let geometry = name.strip_suffix(";SKT")?.strip_prefix('g')?;
    let digits: String = geometry.chars().take_while(char::is_ascii_digit).collect();
    let n: u32 = digits.parse().ok()?;
    let corner = match geometry.get(digits.len()..)?.strip_prefix('v') {
        None => None,
        Some(v) => match v.chars().next()? {
            '1' => Some(false),
            '2' => Some(true),
            _ => return None,
        },
    };
    // The pinned kernel writes a face generated from an edge (`;:G;`) with the
    // element's index in decimal digits read back as hexadecimal: element 10
    // is `g16`, 12 `g18` (found on the spindle, cad-core-002); a corner's is
    // as written. Undone here, the mapping's to know (Law 13); a decode
    // that were wrong would disagree with the geometry, and the reference
    // would be Ambiguous, never wrongly Resolved.
    let element = match corner {
        Some(_) => n,
        None => format!("{n:x}").parse().ok()?,
    };
    Some(Swept::new(sketch, element, corner))
}

fn face(name: &str, value: &str, objects: &[(String, String)]) -> Option<FaceInfo> {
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
        rest @ ..,
    ] = f.as_slice()
    else {
        return None;
    };
    // a report that gives each face's box, a cone's half-angle and the
    // history's source (T4.2), or one from before that does not
    // and the names the history passes through (T4.3), where it gives them
    let (bounds, half_angle, source, steps) = match rest {
        [lo, hi, semi, src] => (
            Some([vec3(lo)?, vec3(hi)?]),
            semi.parse::<f64>().ok()?,
            swept(src, objects),
            "",
        ),
        [lo, hi, semi, src, steps] => (
            Some([vec3(lo)?, vec3(hi)?]),
            semi.parse::<f64>().ok()?,
            swept(src, objects),
            *steps,
        ),
        [] => (None, 0.0, None, ""),
        _ => return None,
    };
    // the kernel's refine renames a feature's own faces, its tags left in
    // the history it passes through: a face whose history starts at a
    // sketch is the feature's own, and takes its origin from there (faces
    // carried from before start at the shape they were fused into)
    let own = source.is_some() && rest.get(3).is_some_and(|src| !src.starts_with(':'));
    // the object the history names first, by its board label (a boolean's
    // face: the solid it came from, T4.3)
    let from = rest
        .get(3)
        .and_then(|src| src.split_once(':'))
        .and_then(|(object, _)| objects.iter().find(|(_, o)| o == object))
        .map(|(label, _)| label.clone());
    // a cut's own face carries the tool's tag, negative, where the cut made
    // it; carried into a later shape it is renamed, the step kept in its
    // history: so the name and every step are read
    let carved = std::iter::once(*names)
        .chain(steps.split_whitespace())
        .chain(
            rest.get(3)
                .and_then(|src| src.split_once(':'))
                .map(|(_, n)| n),
        )
        .any(carved_by);
    let nearest = face_origin(steps.split_whitespace().next().unwrap_or(""));
    let origin = match face_origin(names) {
        // the nearest step of the history says what the face is
        Origin::Other if own => nearest,
        // a cap the cut modified where it meets an edge of the solid (a
        // pocket from edge to edge: its floor) is still the cut's cap
        Origin::Cut if own && matches!(nearest, Origin::StartCap | Origin::EndCap) => nearest,
        tagged @ (Origin::StartCap
        | Origin::EndCap
        | Origin::Lateral
        | Origin::EndRim
        | Origin::Cut
        | Origin::Dressed
        | Origin::Other) => tagged,
    };
    let (normal, centre, boundary, axis, point, at) = (
        vec3(normal)?,
        vec3(centre)?,
        vec3(boundary)?,
        vec3(axis)?,
        vec3(point)?,
        vec3(at)?,
    );
    // a cylinder or a cone whose normal at a point on it faces its axis has
    // the material outside it: the wall of a hole
    let radial = {
        let d = [at[0] - point[0], at[1] - point[1], at[2] - point[2]];
        let t = dot(d, axis);
        [d[0] - t * axis[0], d[1] - t * axis[1], d[2] - t * axis[2]]
    };
    let inward = matches!(*kind, "Cylinder" | "Cone") && dot(radial, normal) < 0.0;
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
        "Cone" => Surface::Cone {
            axis,
            radius: radius.parse().ok()?,
            point,
            half_angle,
        },
        _ => Surface::Other,
    };
    Some(FaceInfo {
        name: ElementName::new(name),
        surface,
        centre,
        boundary,
        area: area.parse().ok()?,
        origin,
        inward,
        bounds,
        source,
        from,
        carved,
    })
}

/// Whether a step of a face's history is a cut's tool face (`CUT` with the
/// tool's negative tag: a face the cut only changed keeps its own, positive)
/// or a dress-up's round or bevel.
fn carved_by(step: &str) -> bool {
    step.contains("CUT;:H-") || step.contains(":G;FLT") || step.contains(":G;CHF")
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
        ends: [vec3(from)?, vec3(to)?],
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
/// What a face of a shape was carried from: the board label of the earlier
/// object its history names and the element map's name for it there.
type CarriedFrom = Option<(String, String)>;

/// A face's own names in the element map, and what it was carried from.
type Lineage = (Vec<String>, CarriedFrom);

/// A face's own names in the element map, and what it was carried from.
fn lineage(value: &str, objects: &[(String, String)]) -> Lineage {
    let f: Vec<&str> = value.split('|').collect();
    let names = f
        .get(9)
        .map(|n| n.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default();
    let from = f
        .get(13)
        .and_then(|src| src.split_once(':'))
        .and_then(|(object, mapped)| {
            let (label, _) = objects.iter().find(|(_, o)| o == object)?;
            Some((label.clone(), mapped.to_owned()))
        });
    (names, from)
}

fn shape(report: &Report, object: &str, objects: &[(String, String)]) -> Option<Shape> {
    let prefix = format!("topo.{object}.");
    let mut out = Shape {
        geometry_only: report.get("topo.history").is_some_and(|h| h == "none"),
        ..Shape::default()
    };
    let mut seen = false;
    // a groove's tool shape, face by face, where the report gives it
    let tool = format!("tool.{object}.");
    for (key, value) in report.range(tool.clone()..) {
        let Some(name) = key.strip_prefix(&tool) else {
            break;
        };
        if name.starts_with("Face") {
            out.tool.push(face(name, value, objects)?);
        }
    }
    for (key, value) in report.range(prefix.clone()..) {
        let Some(name) = key.strip_prefix(&prefix) else {
            break;
        };
        seen = true;
        if name.starts_with("Face") {
            out.faces.push(face(name, value, objects)?);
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
/// board label with the kernel object built for it (the sketches too, which a
/// face's history names). A feature the report has no (or a malformed) shape
/// for is left out, and the board calls it gone.
///
/// A face is carved where a cut's tool or a dress-up made it at any step of
/// its history (T5.0); the kernel's history of a face names one step back,
/// so a face carried through later features is carved where the face it was
/// carried from was (T5.1: a chamfer's bevels after a cut).
pub fn topology(report: &Report, objects: &[(String, String)]) -> Topology {
    let mut shapes: Vec<(String, Shape, Vec<Lineage>)> = Vec::new();
    for (label, object) in objects {
        if let Some(s) = shape(report, object, objects) {
            let prefix = format!("topo.{object}.");
            let lines = s
                .faces
                .iter()
                .map(|f| {
                    report
                        .get(&format!("{prefix}{}", f.name.as_str()))
                        .map(|v| lineage(v, objects))
                        .unwrap_or_default()
                })
                .collect();
            shapes.push((label.clone(), s, lines));
        }
    }
    // no history to read: each step's marks from the step before it
    let volume = |label: &str| -> Option<f64> {
        let (_, object) = objects.iter().find(|(l, _)| l == label)?;
        report
            .get(&format!("feature.{object}.volume"))?
            .parse()
            .ok()
    };
    for at in 1..shapes.len() {
        let (done, rest) = shapes.split_at_mut(at);
        if let (Some((before_label, before, _)), Some((label, after, _))) =
            (done.last(), rest.first_mut())
            && after.geometry_only
        {
            let removed = volume(before_label)
                .zip(volume(label))
                .is_some_and(|(was, is)| is < was - VOLUME_LOOSE);
            let dressed = report.contains_key(&format!(
                "feature.{}.dress",
                objects
                    .iter()
                    .find(|(l, _)| l == label)
                    .map_or("", |(_, o)| o.as_str())
            ));
            after.marked_from(before, removed, dressed);
        }
    }
    // each pass carries the mark one step further down the history
    for _ in 0..shapes.len() {
        let found: Vec<(usize, usize)> = shapes
            .iter()
            .enumerate()
            .flat_map(|(i, (_, s, lines))| {
                s.faces
                    .iter()
                    .zip(lines)
                    .enumerate()
                    .filter(|(_, (f, _))| !f.carved)
                    .filter_map(move |(j, (_, (_, from)))| from.as_ref().map(|w| (i, j, w)))
            })
            .filter(|(_, _, (label, mapped))| {
                shapes.iter().any(|(l, s, lines)| {
                    l == label
                        && s.faces
                            .iter()
                            .zip(lines)
                            .any(|(f, (names, _))| f.carved && names.contains(mapped))
                })
            })
            .map(|(i, j, _)| (i, j))
            .collect();
        if found.is_empty() {
            break;
        }
        for (i, j) in found {
            if let Some(f) = shapes.get_mut(i).and_then(|(_, s, _)| s.faces.get_mut(j)) {
                f.carved = true;
            }
        }
    }
    let mut t = Topology::new();
    for (label, s, _) in shapes {
        t.insert(label, s);
    }
    t
}

/// What the kernel drew of the view object `name`: the point of the solid its
/// edges are drawn about, and each edge and vertex by its index in the view's
/// own geometry (`Edge0`, `Vertex0`, ...), as a dimension's 2D references name them.
pub fn view_geometry(r: &Report, name: &str) -> Option<ViewGeometry> {
    let centre = vec3(r.get(&format!("view.{name}.centre"))?)?;
    let edges = view_edges(r, &format!("view.{name}"))?;
    // each instance drawn alone as the view draws it (cad-core-007 ruling 4)
    let prefix = format!("own.{name}.");
    let mut own = Vec::new();
    for (key, value) in r.range(prefix.clone()..) {
        let Some(rest) = key.strip_prefix(&prefix) else {
            break;
        };
        if let Some(instance) = rest.strip_suffix(".centre") {
            own.push((
                instance.to_owned(),
                vec3(value)?,
                view_edges(r, &format!("{prefix}{instance}"))?,
            ));
        }
    }
    let mut vertices = Vec::new();
    for i in 0.. {
        let key = format!("Vertex{i}");
        let Some(at) = r.get(&format!("view.{name}.{key}")) else {
            break;
        };
        let at = vec3(at)?;
        vertices.push(ViewVertex::new(ElementName::new(key), [at[0], at[1]]));
    }
    Some(own.into_iter().fold(
        ViewGeometry::new(centre, edges, vertices),
        |g, (i, c, e)| g.with_own(i, c, e),
    ))
}

/// The edges reported under `at` (`view.<name>`, `own.<view>.<instance>`),
/// `Edge0` on, each a line, a circle or another curve in the view's plane.
fn view_edges(r: &Report, at: &str) -> Option<Vec<ViewEdge>> {
    let mut edges = Vec::new();
    for i in 0.. {
        let key = format!("Edge{i}");
        let Some(line) = r.get(&format!("{at}.{key}")) else {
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
        edges.push(ViewEdge::new(ElementName::new(key), curve));
    }
    Some(edges)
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
        // a fillet's round and a chamfer's bevel; a face a chamfer only trimmed is not one
        assert_eq!(face_origin("#13a:1;:G;FLT;:H104e:7,F"), Origin::Dressed);
        assert_eq!(face_origin("#17d:1;:G;CHF;:H104f:7,F"), Origin::Dressed);
        assert_eq!(face_origin("#17e:1;:M;CHF;:H104f:7,F"), Origin::Other);
        assert_eq!(edge_origin("#16:1;:U;XTR;:H126e:7,E"), Origin::EndRim);
        assert_eq!(edge_origin("#f:1;:G;XTR;:H126e:7,E"), Origin::Lateral);
        assert_eq!(edge_origin("#1d:1;:M;CUT;:H-77a:7,E"), Origin::Cut);
        assert_eq!(edge_origin("#b:1;:H126e,E"), Origin::Other);
    }

    /// The history a face's report line ends with names the sketch object
    /// and the element (`g3`), or a corner of one (`g2v2`, its end), or for
    /// a cut only its tool's face; the object is read back as its label.
    #[test]
    fn a_faces_source_is_read_from_its_history() {
        let objects = [
            ("profile".to_owned(), "profile".to_owned()),
            ("spindle".to_owned(), "spindle".to_owned()),
        ];
        assert_eq!(
            swept("profile:g3;SKT", &objects),
            Some(Swept::new("profile", 3, None))
        );
        assert_eq!(
            swept("profile:g2v2;SKT", &objects),
            Some(Swept::new("profile", 2, Some(true)))
        );
        assert_eq!(swept(":Face4", &objects), Some(Swept::of_tool(4)));
        // a generated face past the ninth element: its index re-read as hex
        assert_eq!(
            swept("profile:g16;SKT", &objects),
            Some(Swept::new("profile", 10, None))
        );
        assert_eq!(
            swept("profile:g22;SKT", &objects),
            Some(Swept::new("profile", 16, None))
        );
        // a corner's index is as written
        assert_eq!(
            swept("profile:g10v22;SKT", &objects),
            Some(Swept::new("profile", 10, Some(true)))
        );
        // digits that are no hex reading of a decimal index: no source
        assert_eq!(swept("profile:g26;SKT", &objects), None);
        // a hashed name of an earlier shape, an unknown object: no source
        assert_eq!(swept(":#17:7;:G;RVL;:He5a:7,F", &objects), None);
        assert_eq!(swept("other:g3;SKT", &objects), None);
        let line = "Cylinder|0.0,0.0,1.0|30.0,0.0,0.0|30.0,0.0,0.0|7539.8|1.0,0.0,0.0|20.0|0.0,0.0,0.0|0.0,20.0,0.0|Face2;:G;RVL|0.0,-20.0,-20.0|60.0,20.0,20.0|0.0|profile:g3;SKT";
        let f = face("Face2", line, &objects).unwrap();
        assert_eq!(f.source, Some(Swept::new("profile", 3, None)));
        assert_eq!(f.bounds, Some([[0.0, -20.0, -20.0], [60.0, 20.0, 20.0]]));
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
        // the pinned kernel on a Ø40 bore: the normal at (80, 40, 0) is -x, toward the axis at x = 60
        let bore = "Cylinder|-1.0,-0.0,-0.0|60.0,40.0,30.0|60.0,40.0,30.0|7539.8|0.0,0.0,1.0|20.0|60.0,40.0,60.0|80.0,40.0,0.0|#23:1;:M;CUT;:H-c66:7,F";
        let shaft = "Cylinder|1.0,0.0,0.0|0.0,0.0,15.0|0.0,0.0,15.0|1884.9|0.0,0.0,1.0|10.0|0.0,0.0,0.0|10.0,0.0,0.0|#1:1;:H1,F";
        assert!(face("Face7", bore, &[]).unwrap().inward);
        assert!(!face("Face1", shaft, &[]).unwrap().inward);
    }

    /// A kernel with no element map says so, and its faces carry no history.
    #[test]
    fn a_kernel_with_no_history_says_so() {
        let line = "Plane|0.0,0.0,1.0|20.0,10.0,10.0|20.0,10.0,10.0|800.0|0.0,0.0,1.0|0.0|0.0,0.0,10.0|0.0,0.0,10.0||0.0,0.0,10.0|40.0,20.0,10.0|0.0|";
        let objects = [("pad".to_owned(), "pad".to_owned())];
        let mut r = report(&[("topo.pad.Face1", line)]);
        assert!(!topology(&r, &objects).shape("pad").unwrap().geometry_only);
        r.insert("topo.history".to_owned(), "none".to_owned());
        let t = topology(&r, &objects);
        let s = t.shape("pad").unwrap();
        assert!(s.geometry_only);
        assert_eq!(
            (s.faces[0].origin, s.faces[0].source.is_none()),
            (Origin::Other, true)
        );
    }

    /// With no history, the marks come from each step's shape and the one
    /// before: a pad carves nothing, a cut's wall is carved and stays carved, a
    /// chamfer's bevel is carved; the top the cut entered is not, and the cut's
    /// own edges are `Cut` in its own shape only.
    #[test]
    fn with_no_history_the_marks_come_from_the_shapes_before_and_after() {
        let plane = |z: f64, hi: f64| {
            format!(
                "Plane|0.0,0.0,1.0|20.0,10.0,{z}|20.0,10.0,{z}|800.0|0.0,0.0,1.0|0.0|0.0,0.0,{z}|0.0,0.0,{z}||0.0,0.0,{z}|{hi},20.0,{z}|0.0|"
            )
        };
        let wall = "Cylinder|-1.0,0.0,0.0|20.0,10.0,5.0|20.0,10.0,5.0|300.0|0.0,0.0,1.0|5.0|20.0,10.0,10.0|25.0,10.0,5.0||15.0,5.0,0.0|25.0,15.0,10.0|0.0|";
        let cone = "Cone|-1.0,0.0,0.0|20.0,10.0,9.5|20.0,10.0,9.5|30.0|0.0,0.0,1.0|6.0|20.0,10.0,10.0|26.0,10.0,10.0||14.0,4.0,9.0|26.0,16.0,10.0|0.7853981|";
        let side = "Line|0.0,0.0,10.0|40.0,0.0,10.0|0.0,0.0,0.0|0.0,0.0,0.0|0.0|Face1|";
        let ring = |r: f64| {
            format!("Circle|0.0,0.0,0.0|0.0,0.0,0.0|20.0,10.0,10.0|0.0,0.0,1.0|{r}|Face1 Face2|")
        };
        let top = plane(10.0, 40.0);
        let (rim, far) = (ring(5.0), ring(6.0));
        let r = report(&[
            ("topo.history", "none"),
            ("feature.pad.volume", "8000.0"),
            ("feature.cut.volume", "7215.0"),
            ("feature.lead.volume", "7200.0"),
            ("topo.pad.Face1", top.as_str()),
            ("topo.pad.Edge1", side),
            ("topo.cut.Face1", top.as_str()),
            ("topo.cut.Face2", wall),
            ("topo.cut.Edge1", side),
            ("topo.cut.Edge2", rim.as_str()),
            ("topo.lead.Face1", top.as_str()),
            ("topo.lead.Face2", wall),
            ("topo.lead.Face3", cone),
            ("topo.lead.Edge1", side),
            ("topo.lead.Edge2", far.as_str()),
        ]);
        let objects: Vec<(String, String)> = ["pad", "cut", "lead"]
            .map(|n| (n.to_owned(), n.to_owned()))
            .to_vec();
        let t = topology(&r, &objects);
        let carved = |step: &str| -> Vec<bool> {
            t.shape(step)
                .unwrap()
                .faces
                .iter()
                .map(|f| f.carved)
                .collect()
        };
        assert_eq!(carved("pad"), [false]);
        assert_eq!(carved("cut"), [false, true]);
        assert_eq!(carved("lead"), [false, true, true]);
        let origins = |step: &str| -> Vec<Origin> {
            t.shape(step)
                .unwrap()
                .edges
                .iter()
                .map(|e| e.origin)
                .collect()
        };
        assert_eq!(origins("cut"), [Origin::Other, Origin::Cut]);
        // a step that removed nothing marks nothing: a pad onto the solid
        let mut grown = r.clone();
        grown.insert("feature.cut.volume".to_owned(), "8500.0".to_owned());
        let t = topology(&grown, &objects);
        assert!(!t.shape("cut").unwrap().faces[1].carved);
        // the same, but a dress-up (a concave round adds material): its new face is
        // made by the dress-up, and carved, though no edge of it is a cut
        grown.insert("feature.cut.dress".to_owned(), "1".to_owned());
        let t = topology(&grown, &objects);
        let cut = t.shape("cut").unwrap();
        assert!(cut.faces[1].carved);
        assert!(cut.edges.iter().all(|e| e.origin != Origin::Cut));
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
