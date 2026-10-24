//! Revolve and the turner's words (T4.2 step 2; V&S Selection, the
//! provenance table): a profile drawn as the turner reads it, turned a full
//! turn about the sketch's x axis; each element sweeps one face by its kind,
//! the delta is theirs, and each face is named by the element it was swept
//! from (`spindle.journal-2 face-of`), resolved by the kernel's history and
//! the geometry agreeing, not by position.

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

use cad_board::api::{
    core::Ops,
    select::{RefId, Resolution},
    shape::Surface,
};
use cad_engine::api::{
    build::build,
    outcome::{Outcome, Source, Status},
};
use std::path::Path;

fn built(name: &str, src: &str) -> Outcome {
    let o = build(src, &Path::new("target/turned-out").join(name));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?}\n{:?}",
        o.failures(),
        o.problems()
    );
    o
}

fn euler(o: &Outcome, label: &str) -> (u32, u32, u32, u32, u32, u32) {
    let f = o
        .features()
        .iter()
        .find(|f| f.label == label)
        .map(|f| f.facts)
        .unwrap();
    let e = f.euler;
    (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus)
}

/// A shaft with two journals of one size, a body between them, and its ends.
const SHAFT: &str = "\
\\ A stepped shaft: two Ø40 journals 60 long either side of an Ø50 body.
xy sketch profile :at 0 mm
  origin Ø40 mm shoulder :as end-1
  60 mm journal :as journal-1
  Ø50 mm shoulder :as shoulder-1
  80 mm journal :as body
  Ø40 mm shoulder :as shoulder-2
  60 mm journal :as journal-2
  Ø0 mm shoulder :as end-2
  origin line :as core
end-sketch
profile revolve :about x :as spindle
spindle.journal-1 face-of
spindle.journal-2 face-of
spindle.shoulder-1 face-of
profile.end-2 face-of
";

/// The board predicts the revolve from its elements (three cylinders, two
/// annuli, two discs, nothing from the line on the axis) and the kernel
/// agrees; the two journals, one cylinder and one size, are two faces, each
/// named by its own element and resolved apart by where each was swept.
#[test]
fn a_turned_shaft_is_its_elements_and_each_face_is_named_by_one() {
    let o = built("shaft", SHAFT);
    // V = corners off the axis, E = their circles and a seam per cylinder,
    // F = one face per element off the axis, L = cylinders and discs one,
    // annuli two
    assert_eq!(euler(&o, "spindle"), (6, 9, 7, 9, 1, 0));
    let b = o.board();
    let refs: Vec<RefId> = b.iter::<RefId>();
    assert_eq!(refs.len(), 4);
    let face = |r: RefId| match b.resolution(r) {
        Some(Resolution::Resolved(set)) => {
            assert_eq!(set.faces().len(), 1, "{}", b.describe_ref(r));
            set.faces()[0].clone()
        }
        other => panic!("{}: {other:?}", b.describe_ref(r)),
    };
    let (j1, j2, s1, e2) = (face(refs[0]), face(refs[1]), face(refs[2]), face(refs[3]));
    assert_eq!(b.describe_ref(refs[1]), "spindle.journal-2 face-of");
    assert_ne!(j1.name, j2.name, "two journals, two faces");
    let axis_r = |f: &cad_board::api::shape::FaceInfo| {
        let Surface::Cylinder { axis, radius, .. } = f.surface else {
            panic!("{:?}", f.surface);
        };
        (axis[0].abs(), radius)
    };
    assert_eq!(axis_r(&j1), axis_r(&j2), "one cylinder");
    assert!(matches!(j1.surface, Surface::Cylinder { radius, .. } if (radius - 20.0).abs() < 1e-6));
    let x = |f: &cad_board::api::shape::FaceInfo| f.centre[0];
    assert!(x(&j1) < 60.0 && x(&j2) > 140.0, "each where it was swept");
    assert!(matches!(s1.surface, Surface::Plane { normal, .. } if normal[0].abs() > 0.99));
    assert!((x(&s1) - 60.0).abs() < 1e-6 && (x(&e2) - 200.0).abs() < 1e-6);
}

/// A taper, a relief and a groove: the taper a cone, the relief two faces
/// named `undercut.1` and `undercut.2` (the shoulder rising out of it), all
/// predicted; the groove (a ring cut from the solid) predicted from the
/// half-section (T4.3), and its faces named by their elements through the
/// tool shape's faces the kernel's history stops at (cad-core-002 ruling
/// 2). Faces named before the groove are carried past it.
const TURNED: &str = "\
\\ A shaft with a nose taper, a relief before the shoulder and a groove.
xy sketch profile :at 0 mm
  origin Ø30 mm shoulder :as nose-end
  taper :to Ø40 mm :over 20 mm :as nose
  40 mm journal :as journal-1
  relief :depth 1 mm :width 3 mm :as undercut
  Ø60 mm shoulder :as shoulder-1
  50 mm journal :as collar
  Ø0 mm shoulder :as end
  origin line
end-sketch
profile revolve :about x :as spindle
spindle.nose face-of
spindle.undercut faces-of
xy sketch ring :at 0 mm
  80 mm 25 mm at 84 mm 25 mm at line
  84 mm 25 mm at 84 mm 31 mm at line
  84 mm 31 mm at 80 mm 31 mm at line :as outer
  80 mm 31 mm at 80 mm 25 mm at line
end-sketch
ring groove :about x :as gash
spindle.collar faces-of
gash.1 face-of
";

#[test]
fn a_taper_a_relief_and_a_groove_are_named_by_their_elements() {
    let o = built("turned", TURNED);
    // nose-end disc, nose cone, journal, two relief faces, shoulder,
    // collar, end disc: 8 faces, the profile touching the axis
    let (_, _, f, _, s, g) = euler(&o, "spindle");
    assert_eq!((f, s, g), (8, 1, 0));
    let b = o.board();
    let refs: Vec<RefId> = b.iter::<RefId>();
    let set = |r: RefId| match b.resolution(r) {
        Some(Resolution::Resolved(set)) => set.faces().to_vec(),
        other => panic!("{}: {other:?}", b.describe_ref(r)),
    };
    let nose = set(refs[0]);
    assert!(matches!(nose.as_slice(), [f] if matches!(f.surface, Surface::Cone { .. })));
    assert_eq!(set(refs[1]).len(), 2, "the relief's two faces");
    assert_eq!(b.describe_ref(refs[1]), "spindle.undercut faces-of");
    // the collar, cut by the groove: two faces either side of it, its
    // name on both; the groove's own floor by its element
    let collar = set(refs[2]);
    assert_eq!(collar.len(), 2, "{collar:?}");
    let floor = set(refs[3]);
    assert!(
        matches!(floor.as_slice(), [f] if matches!(f.surface, Surface::Cylinder { radius, .. } if (radius - 25.0).abs() < 1e-6))
    );
    assert_eq!(
        o.features()
            .iter()
            .find(|f| f.label == "gash")
            .map(|f| f.source),
        Some(Source::Predicted)
    );
}

/// The groove's own faces by its elements, through the tool shape: each
/// wall is the plane its line sweeps, at its end; the line outside the
/// material sweeps nothing of the result, so it names nothing (Lost, the
/// kernel's history and the geometry agreeing).
#[test]
fn a_grooves_faces_are_its_elements_through_its_tool() {
    let src = TURNED.replace(
        "gash.1 face-of\n",
        "gash.1 face-of\ngash.2 face-of\ngash.4 face-of\ngash.outer faces-of\n",
    );
    let o = built("groove-faces", &src);
    let b = o.board();
    let refs: Vec<RefId> = b.iter::<RefId>();
    let wall = |r: RefId| match b.resolution(r) {
        Some(Resolution::Resolved(set)) => match set.faces() {
            [f] => {
                assert!(
                    matches!(f.surface, Surface::Plane { normal, .. } if normal[0].abs() > 0.99),
                    "{f:?}"
                );
                f.centre[0]
            }
            other => panic!("{other:?}"),
        },
        other => panic!("{}: {other:?}", b.describe_ref(r)),
    };
    assert!((wall(refs[4]) - 84.0).abs() < 1e-6);
    assert!((wall(refs[5]) - 80.0).abs() < 1e-6);
    assert!(
        matches!(b.resolution(refs[6]), Some(Resolution::Lost(_))),
        "{}",
        b.describe_resolution(refs[6])
    );
}

/// A pad's sides are named by the lines they were swept from, as the
/// kernel's history says.
#[test]
fn a_pads_side_is_named_by_its_line() {
    let src = "\
\\ An L plate drawn line by line.
xy sketch outline :at 0 mm
  origin 60 mm 0 mm at line
  60 mm 0 mm at 60 mm 20 mm at line :as foot-end
  60 mm 20 mm at 20 mm 20 mm at line
  20 mm 20 mm at 20 mm 60 mm at line
  20 mm 60 mm at 0 mm 60 mm at line
  0 mm 60 mm at origin line :as back
end-sketch
outline 10 mm pad :as plate
plate.foot-end face-of
outline.back face-of
";
    let o = built("pad-sides", src);
    let b = o.board();
    let refs: Vec<RefId> = b.iter::<RefId>();
    let normal = |r: RefId| match b.resolution(r) {
        Some(Resolution::Resolved(set)) => match set.faces() {
            [f] => {
                let Surface::Plane { normal, .. } = f.surface else {
                    panic!("{:?}", f.surface);
                };
                normal
            }
            many => panic!("{many:?}"),
        },
        other => panic!("{}: {other:?}", b.describe_ref(r)),
    };
    assert!(
        (normal(refs[0])[0] - 1.0).abs() < 1e-6,
        "the foot's end faces +x"
    );
    assert!((normal(refs[1])[0] + 1.0).abs() < 1e-6, "the back faces -x");
}

/// Red: what is not a turned profile or a swept element is refused,
/// naming why.
#[test]
fn what_is_not_turned_or_not_swept_is_refused() {
    let codes = |src: &str| {
        let r =
            cad_vocab::api::check::check(src, &cad_vocab::api::lexicon::Lexicon::base().unwrap());
        r.problems()
            .iter()
            .map(|p| p.kind.code())
            .collect::<Vec<_>>()
    };
    let shaft = "xy sketch p :at 0 mm\n  origin Ø40 mm shoulder\n  60 mm journal :as j\n  Ø0 mm shoulder\n  origin line\nend-sketch\n";
    // about the sketch's normal; with no axis
    assert!(!codes(&format!("{shaft}p revolve :about z :as s\n")).is_empty());
    assert!(!codes(&format!("{shaft}p revolve :as s\n")).is_empty());
    // a line run on along the one before it
    let run_on = "xy sketch p :at 0 mm\n  origin Ø40 mm shoulder\n  60 mm journal\n  20 mm journal\nend-sketch\n";
    assert_eq!(codes(run_on).first().copied(), Some("C0079"));
    // a relief deeper than the radius it is cut from
    let deep = "xy sketch p :at 0 mm\n  origin Ø4 mm shoulder\n  relief :depth 3 mm :width 1 mm\nend-sketch\n";
    assert_eq!(codes(deep).first().copied(), Some("C0079"));
    // an element no feature swept has no face
    let unswept = format!("{shaft}p.j face-of\n");
    assert!(!codes(&unswept).is_empty());
    // swept, it has one
    assert!(codes(&format!("{shaft}p revolve :about x :as s\ns.j face-of\n")).is_empty());
}

/// A ring clear of the axis turns into a solid with a hole through it:
/// genus one, as the board predicts from its four lines.
#[test]
fn a_ring_clear_of_the_axis_is_a_washer() {
    let src = "\
\\ A washer: a section 5 thick from Ø20 to Ø40, turned about x.
xy sketch section :at 0 mm
  0 mm 10 mm at 5 mm 10 mm at line :as bore
  5 mm 10 mm at 5 mm 20 mm at line :as back
  5 mm 20 mm at 0 mm 20 mm at line :as rim
  0 mm 20 mm at 0 mm 10 mm at line :as front
end-sketch
section revolve :about x :as washer
washer.bore face-of
";
    let o = built("washer", src);
    assert_eq!(euler(&o, "washer"), (4, 6, 4, 6, 1, 1));
    let b = o.board();
    let r = b.iter::<RefId>()[0];
    assert!(matches!(
        b.resolution(r),
        Some(Resolution::Resolved(set)) if matches!(set.faces(), [f] if f.inward)
    ));
}

/// The turner's selectors, over sets already named: `largest`, `nearest`
/// an end, `from :nth` an end; a split face asked for as one is two
/// candidates, and `nearest` an end picks one of them. The ridges of the
/// five-lobe hole are where its lobes meet, and `between` two lobes is one.
const SELECTED: &str = "\
\\ A collar cut in two by a groove, named by the turner's words.
xy sketch profile :at 0 mm
  origin Ø40 mm shoulder :as chuck-end
  40 mm journal :as journal-1
  Ø60 mm shoulder :as shoulder-1
  50 mm journal :as collar
  Ø0 mm shoulder :as tail
  origin line
end-sketch
profile revolve :about x :as spindle
xy sketch ring :at 0 mm
  60 mm 25 mm at 64 mm 25 mm at line
  64 mm 25 mm at 64 mm 31 mm at line
  64 mm 31 mm at 60 mm 31 mm at line
  60 mm 31 mm at 60 mm 25 mm at line
end-sketch
ring groove :about x :as gash
spindle.collar face-of
spindle.collar faces-of spindle.tail face-of nearest
spindle faces-of largest
spindle faces-of spindle.chuck-end face-of from :nth 2 off
";

#[test]
fn the_turners_selectors_pick_one_face_or_say_which_they_cannot() {
    let o = built("selected", SELECTED);
    let b = o.board();
    let refs: Vec<RefId> = b.iter::<RefId>();
    let named = |r: RefId| b.describe_ref(r);
    // the collar asked for as one face: the groove split it, two candidates
    let collar = refs
        .iter()
        .find(|r| named(**r) == "spindle.collar face-of")
        .unwrap();
    assert!(
        matches!(b.resolution(*collar), Some(Resolution::Ambiguous(c)) if c.as_slice().len() == 2),
        "{:?}",
        b.resolution(*collar)
    );
    let one = |text: &str| {
        let r = refs
            .iter()
            .find(|r| named(**r) == text)
            .unwrap_or_else(|| panic!("{text}"));
        match b.resolution(*r) {
            Some(Resolution::Resolved(set)) => match set.faces() {
                [f] => f.clone(),
                many => panic!("{text}: {many:?}"),
            },
            other => panic!("{text}: {other:?}"),
        }
    };
    // of the collar's two pieces, the one nearer the tail: past the groove
    let near_tail = one("spindle.collar faces-of spindle.tail face-of nearest");
    assert!(near_tail.centre[0] > 64.0, "{near_tail:?}");
    // counting out from the chuck end: the end itself, then journal-1
    let second = one("spindle faces-of spindle.chuck-end face-of from :nth 2 off");
    assert!(
        matches!(second.surface, Surface::Cylinder { radius, .. } if (radius - 20.0).abs() < 1e-6),
        "{second:?}"
    );
    // the largest face: journal-1 (Ø40 over 40, 5027 mm²), not the collar's
    // piece past the groove (Ø60 over 26, 4901 mm²)
    let largest = one("spindle faces-of largest");
    assert_eq!(largest.name, second.name);
}

#[test]
fn the_ridges_of_a_lobed_hole_are_where_its_lobes_meet() {
    let src = "\
\\ A five-lobe bearing shell: an Ø80 disc 40 long, its bore five arcs rung round.
xy sketch section :at 0 mm
  origin Ø80 mm circle :as rim
  0 mm -4 mm at Ø48 mm arc :as lobe
  lobe 5 off polar :about z
end-sketch
section 40 mm pad :as shell
shell.lobe faces-of
shell.lobe faces-of ridges-of
shell.lobe.2 face-of shell.lobe.3 face-of between
";
    let o = built("ridges", src);
    let b = o.board();
    let refs: Vec<RefId> = b.iter::<RefId>();
    let count = |r: RefId| match b.resolution(r) {
        Some(Resolution::Resolved(set)) => set.faces().len() + set.edges().len(),
        other => panic!("{}: {other:?}", b.describe_ref(r)),
    };
    let find = |text: &str| *refs.iter().find(|r| b.describe_ref(**r) == text).unwrap();
    assert_eq!(count(find("shell.lobe faces-of")), 5);
    assert_eq!(count(find("shell.lobe faces-of ridges-of")), 5);
    assert_eq!(
        count(find("shell.lobe.2 face-of shell.lobe.3 face-of between")),
        1
    );
}

/// Candidates on a picture (V&S Selection, layer 3): the collar asked for
/// as one face is two candidates, lettered A and B; each has the selector
/// that picks it alone (nearest the chuck end, nearest the tail), and the
/// front view rendered balloons both, A nearer the chuck end than B.
#[test]
fn an_ambiguous_face_is_ballooned_and_each_candidate_has_its_selector() {
    use cad_engine::api::build::{Persistent, render};
    let src = format!(
        "{SELECTED}sheet :size A3 :as drawing\nspindle drawing view :from front :scale 1:1 :at 200 mm 150 mm :as side\n"
    );
    let out = Path::new("target/turned-out/candidates");
    let png = out.join("side.png");
    let _ = std::fs::create_dir_all(out);
    let path = out.join("design.cad");
    std::fs::write(&path, &src).unwrap();
    let o = render(&path, &Persistent::new(), out, "side", &png);
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let c = o.candidates();
    assert_eq!(c.len(), 2, "{c:?}");
    assert_eq!(
        (c[0].letter(), c[1].letter(), c[0].reference()),
        ("A", "B", "spindle.collar face-of")
    );
    let picks = |k: usize| c[k].picks().join(" | ");
    let (a, b) = (picks(0), picks(1));
    let (chuck, tail) = (
        "spindle.collar faces-of spindle.chuck-end face-of nearest",
        "spindle.collar faces-of spindle.tail face-of nearest",
    );
    assert!(
        (a.contains(chuck) && b.contains(tail)) || (a.contains(tail) && b.contains(chuck)),
        "A: {a}\nB: {b}"
    );
    // written back, each pick resolves to its candidate alone
    for (k, pick) in [(0, c[0].picks()[0].clone()), (1, c[1].picks()[0].clone())] {
        let o = built(&format!("pick-{k}"), &format!("{SELECTED}{pick}\n"));
        let b = o.board();
        let r = *b.iter::<RefId>().last().unwrap();
        match b.resolution(r) {
            Some(Resolution::Resolved(set)) => {
                let names: Vec<String> =
                    set.names().iter().map(|n| n.as_str().to_owned()).collect();
                assert_eq!(names, c[k].elements(), "{pick}");
            }
            other => panic!("{pick}: {other:?}"),
        }
    }
    // the balloons: both in the view, where each candidate is along the axis
    let svg = std::fs::read_to_string(out.join("picture.svg")).unwrap();
    assert!(
        svg.contains("candidate-A") && svg.contains("candidate-B"),
        "{svg}"
    );
    let (ma, mb) = (c[0].mark("side").unwrap(), c[1].mark("side").unwrap());
    assert!((ma[0] - mb[0]).abs() > 20.0, "{ma:?} {mb:?}");
    assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
}
