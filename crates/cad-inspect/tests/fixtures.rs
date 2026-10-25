//! cad-inspect on STEP files written by hand (tests/fixtures/*.step, made by
//! no kernel; each checked valid by a kernel's own reader when written, with the
//! volume below): a box, a box with a hole through it, a cylinder with its
//! seam, and a torus ring with its two; and (cad-core-011 step 0) the paths
//! a kernel without seams is likely to write: a whole sphere with its seam
//! and one bounded by a vertex loop alone, a solid with a void, a shell
//! written inward and used reversed, and a file of two named solids. What
//! each says is known from first principles: its counts and genus by Euler–Poincaré, its faces' kinds and
//! parameters, its bounding box and its volume in closed form.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: test code

use cad_inspect::api::{CountFacts, FaceKind, InspectError, InspectFacts, inspect, inspect_solids};
use std::f64::consts::PI;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("tests/fixtures/{name}.step")).unwrap()
}

fn read(name: &str) -> InspectFacts {
    inspect(&fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn counts(v: u32, e: u32, f: u32, l: u32, genus: u32) -> CountFacts {
    CountFacts {
        vertices: v,
        edges: e,
        faces: f,
        loops: l,
        shells: 1,
        solids: 1,
        genus: Some(genus),
    }
}

fn kinds(i: &InspectFacts) -> Vec<&'static str> {
    let mut k: Vec<&'static str> = i.faces.iter().map(|f| f.kind.name()).collect();
    k.sort_unstable();
    k
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

fn boxed(i: &InspectFacts, want: [f64; 6]) {
    let got = i.bounds.unwrap();
    assert!(
        got.iter().zip(want).all(|(g, w)| near(*g, w)),
        "{got:?} not {want:?}"
    );
}

#[test]
fn a_box_is_eight_vertices_twelve_edges_six_planes() {
    let b = read("box");
    assert_eq!(b.counts, counts(8, 12, 6, 6, 0));
    assert_eq!(kinds(&b), ["plane"; 6]);
    assert!(b.schema.starts_with("AUTOMOTIVE_DESIGN"), "{}", b.schema);
    assert!(near(b.volume.unwrap(), 6000.0), "{:?}", b.volume);
    assert_eq!(b.unmeasured, None);
    boxed(&b, [0.0, 0.0, 0.0, 10.0, 20.0, 30.0]);
    assert_eq!(b.seams, 0);
    // a plane's parameters: its outward normal and its offset along it
    let top = b
        .faces
        .iter()
        .find(|f| f.parameters[..3] == [0.0, 0.0, 1.0])
        .unwrap();
    assert_eq!(top.parameters, [0.0, 0.0, 1.0, 30.0]);
}

#[test]
fn a_box_with_a_hole_through_is_of_genus_one() {
    let b = read("box-with-hole");
    assert_eq!(b.counts, counts(10, 15, 7, 9, 1));
    assert_eq!(
        kinds(&b),
        [
            "cylinder", "plane", "plane", "plane", "plane", "plane", "plane"
        ]
    );
    assert!(b.schema.starts_with("AP242"), "{}", b.schema);
    assert!(
        near(b.volume.unwrap(), 40.0 * 30.0 * 10.0 - PI * 25.0 * 10.0),
        "{:?}",
        b.volume
    );
    boxed(&b, [0.0, 0.0, 0.0, 40.0, 30.0, 10.0]);
    // the hole's wall: one seam, used both ways in its one loop
    assert_eq!(b.seams, 1);
    let wall = b
        .faces
        .iter()
        .find(|f| f.kind == FaceKind::Cylinder)
        .unwrap();
    // its axis (made to point up), a point on it nearest the origin, its radius
    assert_eq!(wall.parameters, [0.0, 0.0, 1.0, 20.0, 15.0, 0.0, 5.0]);
}

#[test]
fn a_cylinder_has_two_vertices_three_edges_and_its_seam() {
    let c = read("cylinder");
    assert_eq!(c.counts, counts(2, 3, 3, 3, 0));
    assert_eq!(kinds(&c), ["cylinder", "plane", "plane"]);
    assert!(near(c.volume.unwrap(), PI * 25.0 * 10.0), "{:?}", c.volume);
    boxed(&c, [-5.0, -5.0, 0.0, 5.0, 5.0, 10.0]);
    assert_eq!(c.seams, 1);
}

#[test]
fn a_torus_ring_is_one_face_of_genus_one_with_two_seams() {
    let t = read("torus-ring");
    assert_eq!(t.counts, counts(1, 2, 1, 1, 1));
    assert_eq!(kinds(&t), ["torus"]);
    // 2π² R r²
    assert!(
        near(t.volume.unwrap(), 2.0 * PI * PI * 20.0 * 25.0),
        "{:?}",
        t.volume
    );
    // exact, where a kernel's box of the surface is not (the reference kernel's is ±27.06)
    boxed(&t, [-25.0, -25.0, -5.0, 25.0, 25.0, 5.0]);
    assert_eq!(t.seams, 2);
    assert_eq!(
        t.faces[0].parameters,
        [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 20.0, 5.0]
    );
}

/// A face is known by the content of its geometry, not by its number in
/// the file: the same box numbered afresh has the same identities, and no
/// two of its faces share one.
#[test]
fn a_face_is_known_by_its_geometry_not_its_number() {
    let text = fixture("box-with-hole");
    let renumbered: String = {
        let mut out = String::new();
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            out.push(c);
            if c == '#' {
                let mut digits = String::new();
                while let Some(d) = chars.peek().filter(|d| d.is_ascii_digit()) {
                    digits.push(*d);
                    chars.next();
                }
                let n: u64 = digits.parse().unwrap();
                out.push_str(&(n + 7000).to_string());
            }
        }
        out
    };
    let a = inspect(&text).unwrap();
    let b = inspect(&renumbered).unwrap();
    let ids = |i: &InspectFacts| {
        let mut v: Vec<String> = i.faces.iter().map(|f| f.identity.clone()).collect();
        v.sort();
        v
    };
    assert_eq!(ids(&a), ids(&b));
    let mut unique = ids(&a);
    unique.dedup();
    assert_eq!(unique.len(), 7);
    // the box alone shares no face with the box with a hole but by geometry:
    // its top is another face (another size), so another identity
    let plain = read("box");
    assert!(plain.faces.iter().all(|f| !ids(&a).contains(&f.identity)));
}

/// A face the reader cannot integrate exactly leaves the volume unmeasured,
/// naming the face; it is never approximated.
#[test]
fn a_surface_not_read_exactly_leaves_the_volume_unmeasured() {
    let text = fixture("torus-ring").replace("TOROIDAL_SURFACE", "SOME_OTHER_SURFACE");
    let t = inspect(&text).unwrap();
    assert_eq!(t.volume, None);
    let why = t.unmeasured.clone().unwrap();
    assert!(why.contains("SOME_OTHER_SURFACE"), "{why}");
    assert_eq!(kinds(&t), ["other"]);
    // the counts do not depend on it
    assert_eq!(t.counts, counts(1, 2, 1, 1, 1));
}

#[test]
fn a_file_that_is_not_step_or_has_no_solid_is_refused() {
    let e = inspect("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n#1 = A(;\n").unwrap_err();
    assert!(matches!(e, InspectError::Syntax { line: 5, .. }), "{e:?}");
    let e = inspect("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n#1 = CARTESIAN_POINT('',(0.,0.,0.));\nENDSEC;\nEND-ISO-10303-21;\n")
        .unwrap_err();
    assert!(e.to_string().contains("no solid"), "{e}");
}

/// Lengths are read in the file's unit and said in millimetres.
#[test]
fn a_file_in_metres_is_read_in_millimetres() {
    let text = fixture("box").replace("SI_UNIT(.MILLI.,.METRE.)", "SI_UNIT($,.METRE.)");
    let b = inspect(&text).unwrap();
    assert!(near(b.volume.unwrap(), 6000.0e9), "{:?}", b.volume);
    boxed(&b, [0.0, 0.0, 0.0, 10.0e3, 20.0e3, 30.0e3]);
}

/// A whole sphere as a kernel with seams writes it: one face, its one
/// bound a meridian from pole to pole used both ways; ⁴⁄₃πr³ though the
/// face reaches both poles (its centre is off the origin).
#[test]
fn a_whole_sphere_closed_by_its_seam_is_four_thirds_pi_r_cubed() {
    let s = read("sphere");
    assert_eq!(s.counts, counts(2, 1, 1, 1, 0));
    assert_eq!(kinds(&s), ["sphere"]);
    assert!(
        near(s.volume.unwrap(), 4.0 / 3.0 * PI * 1000.0),
        "{:?} {:?}",
        s.volume,
        s.unmeasured
    );
    assert_eq!(s.seams, 1);
    assert!(s.bulging);
    assert_eq!(s.faces[0].parameters, [5.0, -3.0, 2.0, 10.0]);
}

/// A whole sphere as a kernel without seams writes it: one face whose
/// only bound is a vertex loop; no edge, no seam, the same volume.
#[test]
fn a_whole_sphere_bounded_by_a_vertex_loop_has_no_edge() {
    let s = read("vertex-loop");
    assert_eq!(s.counts, counts(1, 0, 1, 1, 0));
    assert_eq!(kinds(&s), ["sphere"]);
    assert!(
        near(s.volume.unwrap(), 4.0 / 3.0 * PI * 1000.0),
        "{:?} {:?}",
        s.volume,
        s.unmeasured
    );
    assert_eq!(s.seams, 0);
}

/// A cube of 30 with a cube of 10 hollowed from its middle: two shells,
/// the inner used reversed; its volume the difference.
#[test]
fn a_solid_with_a_void_has_two_shells_and_the_difference_of_volumes() {
    let v = read("void");
    assert_eq!(
        v.counts,
        CountFacts {
            shells: 2,
            ..counts(16, 24, 12, 12, 0)
        }
    );
    assert!(v.schema.starts_with("AP242"), "{}", v.schema);
    assert!(near(v.volume.unwrap(), 27000.0 - 1000.0), "{:?}", v.volume);
    boxed(&v, [0.0, 0.0, 0.0, 30.0, 30.0, 30.0]);
}

/// A shell written inward and used reversed is the cube outward: its
/// volume positive, each plane's normal pointing out.
#[test]
fn a_shell_written_inward_and_used_reversed_faces_out() {
    let c = read("oriented-shell");
    assert_eq!(c.counts, counts(8, 12, 6, 6, 0));
    assert!(near(c.volume.unwrap(), 8000.0), "{:?}", c.volume);
    let top = c
        .faces
        .iter()
        .find(|f| f.parameters[..3] == [0.0, 0.0, 1.0])
        .unwrap();
    assert_eq!(top.parameters, [0.0, 0.0, 1.0, 20.0]);
}

/// A file of two solids, read solid by solid: each named by itself where
/// it has a name, else by the product it is the shape of.
#[test]
fn each_solid_in_a_file_is_read_by_its_name() {
    let each = inspect_solids(&fixture("steps")).unwrap();
    let names: Vec<&str> = each.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["pad", "hole"]);
    assert_eq!(each[0].1.counts, counts(8, 12, 6, 6, 0));
    assert!(near(each[0].1.volume.unwrap(), 1000.0));
    assert!(near(each[1].1.volume.unwrap(), 125.0));
    boxed(&each[1].1, [20.0, 0.0, 0.0, 25.0, 5.0, 5.0]);
    // the file as a whole: both
    let whole = read("steps");
    assert_eq!(whole.counts.solids, 2);
}
