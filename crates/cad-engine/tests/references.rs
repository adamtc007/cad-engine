//! Semantic references through the loop: resolved against the kernel's shapes,
//! and the Law 10 cases (V&S: identity is explicit, never a silent re-bind).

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
    board::{Board, Why},
    select::{Binding, ElementSet, LostReason, Rebind, RefId, Resolution},
    shape::{Curve, Surface},
};
use cad_document::api::part::Body;
use cad_engine::api::{
    build::{Headless, Kernel, build, build_with},
    outcome::{Failure, Outcome, Source, Status},
};
use cad_freecad::api::{Report, RunError};
use cad_vocab::api::check::ProblemKind;
use std::path::Path;

fn dir(name: &str) -> std::path::PathBuf {
    Path::new("target/engine-out").join(name)
}

/// A 120 x 80 block `h` high with a Ø40 through bore, and the references taken of it.
fn housing(h: u32, tail: &str) -> String {
    format!(
        "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint {h} mm pad :as block\nxy sketch centre :at {h} mm\n  60 mm 40 mm at Ø40 mm circle\nend-sketch\ncentre through pocket :as bore\n{tail}"
    )
}

const REFS: &str = "block top-of\nblock bottom-of\nblock sides-of edges-of vertical\nbore around\n";

fn resolution(o: &Outcome, id: usize) -> &Resolution<ElementSet> {
    o.board()
        .ref_resolution(RefId::from_index(id))
        .unwrap_or_else(|| panic!("reference {id} was not resolved: {:?}", o.failures()))
}

fn set(o: &Outcome, id: usize) -> &ElementSet {
    match resolution(o, id) {
        Resolution::Resolved(s) => s,
        other @ (Resolution::Ambiguous(_) | Resolution::Lost(_) | Resolution::Pending(_)) => {
            panic!("{other:?}")
        }
    }
}

#[test]
fn the_housings_references_resolve_to_the_sets_they_name() {
    let o = build(&housing(60, REFS), &dir("refs-housing"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let said: Vec<String> = o
        .board()
        .refs()
        .iter()
        .map(|r| o.board().describe_ref(*r))
        .collect();
    assert_eq!(
        said,
        [
            "block top-of",
            "block bottom-of",
            "block sides-of",
            "block sides-of edges-of",
            "block sides-of edges-of vertical",
            "bore around"
        ]
    );
    // the top: one planar face facing up at the block's height, with the bore cut in it
    let top = set(&o, 0);
    assert_eq!(top.names().len(), 1);
    assert!(
        matches!(top.faces()[0].surface, Surface::Plane { normal, offset }
        if normal == [0.0, 0.0, 1.0] && (offset - 60.0).abs() < 1e-6)
    );
    // the bottom: facing down at zero
    let bottom = set(&o, 1);
    assert!(
        matches!(bottom.faces()[0].surface, Surface::Plane { normal, offset }
        if normal == [0.0, 0.0, -1.0] && offset.abs() < 1e-6)
    );
    // the sides: the four vertical walls, and not the bore's cylinder
    let sides = set(&o, 2);
    assert_eq!(sides.names().len(), 4);
    assert!(
        sides
            .faces()
            .iter()
            .all(|f| matches!(f.surface, Surface::Plane { .. }))
    );
    // edges of the sides: twelve (four up each corner, four along the top, four along the bottom)
    assert_eq!(set(&o, 3).names().len(), 12);
    // the vertical ones: the four corners, at the footprint's corners
    let corners = set(&o, 4);
    assert_eq!(corners.names().len(), 4);
    let mut xy: Vec<(i64, i64)> = corners
        .edges()
        .iter()
        .map(|e| match e.curve {
            Curve::Line { from, to } => {
                assert!((from[0] - to[0]).abs() < 1e-9 && (from[1] - to[1]).abs() < 1e-9);
                (from[0].round() as i64, from[1].round() as i64)
            }
            Curve::Circle { .. } | Curve::Other => panic!("{:?}", e.curve),
        })
        .collect();
    xy.sort_unstable();
    assert_eq!(xy, [(0, 0), (0, 80), (120, 0), (120, 80)]);
    // the rim: one circle, Ø40, in the plane the bore enters by, not the one at the bottom
    let rim = set(&o, 5);
    assert_eq!(rim.names().len(), 1);
    assert!(
        matches!(rim.edges()[0].curve, Curve::Circle { centre, radius, .. }
        if (centre[2] - 60.0).abs() < 1e-6 && (radius - 20.0).abs() < 1e-6)
    );
    // the references are all of the tip the kernel built last
    assert_eq!(o.board().label(top.base()), Some("bore"));
}

/// Law 10: edit the height upstream and every reference still resolves to the
/// same semantic set. Binding each from the first build and re-resolving it in
/// the second finds it held, never moved.
#[test]
fn a_height_change_upstream_leaves_every_reference_held() {
    let before = build(&housing(60, REFS), &dir("refs-h60"));
    let after = build(&housing(75, REFS), &dir("refs-h75"));
    assert_eq!(before.status(), Status::Built);
    assert_eq!(after.status(), Status::Built, "{:?}", after.failures());
    assert_eq!(before.board().refs().len(), after.board().refs().len());
    for id in before.board().refs() {
        let was = Binding::bind(resolution(&before, id.index()).clone()).expect("resolved before");
        let now = was.rebind(resolution(&after, id.index()).clone());
        assert!(
            matches!(now, Rebind::Held(_)),
            "{}: {now:?}",
            before.board().describe_ref(id)
        );
    }
    // and the sets did follow the edit: the top is now at 75
    assert!(
        matches!(set(&after, 0).faces()[0].surface, Surface::Plane { offset, .. }
        if (offset - 75.0).abs() < 1e-6)
    );
}

/// A kernel that reports some of what the real one does, doctored.
struct Doctored(fn(&mut Report));

impl Kernel for Doctored {
    fn profile(&self) -> cad_board::api::ledger::KernelProfile {
        cad_board::api::ledger::KernelProfile::Occt
    }

    fn run(&self, body: &Body, out: &Path) -> Result<Report, RunError> {
        let mut r = Headless.run(body, out)?;
        (self.0)(&mut r);
        Ok(r)
    }
}

/// Law 10: the producer is gone. The kernel reports no shape for the pocket, so
/// `bore around` is Lost naming it, and the word that would consume it is refused.
#[test]
fn a_missing_bore_loses_its_rim_and_refuses_the_word_that_needs_it() {
    let kernel = Doctored(|r| r.retain(|k, _| !k.starts_with("topo.bore.")));
    let src = housing(60, "bore around\nbore around vertical\n");
    let o = build_with(&src, &kernel, &dir("refs-lost"));
    assert_eq!(o.status(), Status::Failed);
    // the first rim is Lost, with its producer named in the description
    assert_eq!(
        resolution(&o, 0),
        &Resolution::Lost(LostReason::ProducerGone)
    );
    assert!(
        o.board()
            .describe_resolution(RefId::from_index(0))
            .contains("`bore`")
    );
    // `vertical` was refused, with the reason in Why
    let refused: Vec<_> = match o.failures() {
        [Failure::Check(problems)] => problems.iter().map(|p| &p.kind).collect(),
        other => panic!("{other:?}"),
    };
    match refused.as_slice() {
        [
            ProblemKind::ReferenceRefused {
                word,
                reference,
                why,
                detail,
            },
        ] => {
            assert_eq!(word, "vertical");
            assert_eq!(reference, "bore around");
            // the second rim is the one `vertical` was given
            assert_eq!(
                *why,
                Why::ReferenceLost(RefId::from_index(1), LostReason::ProducerGone)
            );
            assert!(detail.contains("`bore`"), "{detail}");
        }
        other => panic!("{other:?}"),
    }
}

/// Law 10: a selector that matches two faces is Ambiguous and both are listed.
#[test]
fn a_top_the_kernel_reports_twice_is_ambiguous_and_listed() {
    let kernel = Doctored(|r| {
        // every up-facing planar face is reported twice, as two coplanar faces would be
        let copies: Vec<(String, String)> = r
            .iter()
            .filter(|(k, v)| {
                k.starts_with("topo.") && k.contains(".Face") && v.starts_with("Plane|0.0,0.0,1.0|")
            })
            .map(|(k, v)| (format!("{k}0"), v.clone()))
            .collect();
        r.extend(copies);
    });
    let src = housing(60, "block top-of\nblock top-of edges-of\n");
    let o = build_with(&src, &kernel, &dir("refs-ambiguous"));
    assert_eq!(o.status(), Status::Failed);
    let Resolution::Ambiguous(c) = resolution(&o, 0) else {
        panic!("{:?}", resolution(&o, 0));
    };
    assert_eq!(c.as_slice().len(), 2);
    assert!(c.as_slice().iter().all(|s| s.names().len() == 1));
    let detail = o.board().describe_resolution(RefId::from_index(0));
    assert!(
        detail.starts_with("ambiguous: {Face") && detail.contains(" or {Face"),
        "{detail}"
    );
    match o.failures() {
        [Failure::Check(problems)] => {
            let ProblemKind::ReferenceRefused { word, why, .. } = &problems[0].kind else {
                panic!("{:?}", problems[0]);
            };
            assert_eq!(word, "edges-of");
            // the second `top-of` is the one `edges-of` was given
            assert_eq!(*why, Why::ReferenceAmbiguous(RefId::from_index(1)));
        }
        other => panic!("{other:?}"),
    }
}

/// A source with no reference words is checked and run once, as before.
#[test]
fn a_source_without_references_costs_no_extra_round() {
    let o = build(&housing(60, ""), &dir("refs-none"));
    assert_eq!(o.status(), Status::Built);
    assert_eq!(o.rounds(), 1);
    assert!(o.board().refs().is_empty());
}

#[test]
fn the_board_is_a_board() {
    // the references live on the board the outcome returns
    let o = build(&housing(60, "block top-of\n"), &dir("refs-board"));
    let _: &Board = o.board();
    assert_eq!(o.rounds(), 2);
}

/// Law 10, from the source: remove the bore and the word that named it has nothing to name.
#[test]
fn removing_the_bore_from_the_source_refuses_the_rim_before_any_kernel_runs() {
    let src = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nbore around\n";
    let o = build(src, &dir("refs-removed"));
    assert_eq!(o.status(), Status::Failed);
    assert_eq!(o.rounds(), 1);
    match o.failures() {
        [Failure::Check(problems)] => {
            assert_eq!(problems[0].kind, ProblemKind::UnknownWord("bore".into()));
        }
        other => panic!("{other:?}"),
    }
    assert!(o.board().refs().is_empty());
}

// ---- fillet and chamfer through the loop ----------------------------------------------

const DRESS: &str = "block sides-of edges-of vertical 5 mm fillet :as corners\nbore around 1 mm chamfer :as lead-in\n";

/// The hand value for the dressed housing, h high: the block, less the bore, less
/// four corner fillets of radius 5 (each removes r²(1 − π/4) per unit height), less
/// the 1 mm chamfer on the bore's rim (a right triangle with 1 mm legs, revolved:
/// area 1/2, its centroid at radius 20 + 1/3 from the axis, so 2π · (61/3) · 1/2).
fn hand_volume(h: f64) -> f64 {
    let pi = std::f64::consts::PI;
    120.0 * 80.0 * h - pi * 20.0 * 20.0 * h - 4.0 * 25.0 * (1.0 - pi / 4.0) * h - pi * (61.0 / 3.0)
}

#[test]
fn the_corners_and_the_rim_are_predicted() {
    let o = build(&housing(60, DRESS), &dir("dress"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert_eq!(o.unpredicted(), 0);
    let by_label = |l: &str| o.features().iter().find(|f| f.label == l).unwrap();
    // block, bore: predicted, as before. The four corners: four isolated line edges, four
    // local operations of (2,3,1,1) on the bored block's (10,15,7,9,1,1), and the kernel agrees.
    assert_eq!(by_label("block").source, Source::Predicted);
    assert_eq!(by_label("bore").source, Source::Predicted);
    let corners = by_label("corners");
    assert_eq!(corners.source, Source::Predicted);
    assert_eq!(
        (
            corners.facts.euler.vertices,
            corners.facts.euler.edges,
            corners.facts.euler.faces,
            corners.facts.euler.loops,
            corners.facts.euler.genus
        ),
        (18, 27, 11, 13, 1)
    );
    // the chamfer of the bore's rim, one full circle strictly inside the top
    // and apart from the corners: (1,2,1,1) more (REG-A2, T5.0), and the kernel agrees
    let lead_in = by_label("lead-in");
    assert_eq!(lead_in.source, Source::Predicted);
    assert_eq!(
        (
            lead_in.facts.euler.vertices,
            lead_in.facts.euler.edges,
            lead_in.facts.euler.faces,
            lead_in.facts.euler.loops,
            lead_in.facts.euler.genus
        ),
        (19, 29, 12, 14, 1)
    );
    assert!(o.settled().is_empty(), "{:?}", o.settled());
    let k = o.kernel().unwrap();
    assert!(k.valid && k.solids == 1);
    assert!(
        (k.volume - hand_volume(60.0)).abs() < 1e-3,
        "{} vs {}",
        k.volume,
        hand_volume(60.0)
    );
    // each reference resolved, to the sets it names
    assert!(
        o.board()
            .refs()
            .iter()
            .all(|r| matches!(o.board().ref_resolution(*r), Some(Resolution::Resolved(_))))
    );
    // the rim is found in the shape of the tip it was made at: the corners fillet's
    let rim = o.board().refs().into_iter().last().unwrap();
    assert_eq!(o.board().describe_ref(rim), "bore around");
    match o.board().ref_resolution(rim) {
        Some(Resolution::Resolved(s)) => assert_eq!(o.board().label(s.base()), Some("corners")),
        other => panic!("{other:?}"),
    }
}

/// Law 10 across an edit: the references of the dressed housing hold when the block grows.
#[test]
fn a_height_change_leaves_the_dress_ups_references_held_and_the_volume_follows() {
    let a = build(&housing(60, DRESS), &dir("dress-60"));
    let b = build(&housing(75, DRESS), &dir("dress-75"));
    assert_eq!(
        (a.status(), b.status()),
        (Status::Built, Status::Built),
        "{:?}",
        b.failures()
    );
    for id in a.board().refs() {
        let was = Binding::bind(resolution(&a, id.index()).clone()).expect("resolved");
        let now = was.rebind(resolution(&b, id.index()).clone());
        assert!(
            matches!(now, Rebind::Held(_)),
            "{}: {now:?}",
            a.board().describe_ref(id)
        );
    }
    let v = b.kernel().unwrap().volume;
    assert!(
        (v - hand_volume(75.0)).abs() < 1e-3,
        "{v} vs {}",
        hand_volume(75.0)
    );
}

/// Red: a prediction the kernel does not bear out is a typed failure, naming the feature.
#[test]
fn a_fillet_the_kernel_did_not_make_is_a_mismatch_naming_it() {
    // the kernel's report for the corners is that of the bored block: nothing was rounded
    let kernel = Doctored(|r| {
        for what in ["vertices", "edges", "faces", "wires", "shells", "solids"] {
            if let Some(v) = r.get(&format!("feature.bore.{what}")).cloned() {
                r.insert(format!("feature.corners.{what}"), v);
            }
        }
    });
    let o = build_with(&housing(60, DRESS), &kernel, &dir("dress-mismatch"));
    assert_eq!(o.status(), Status::Failed);
    match o.failures() {
        [
            Failure::Mismatch {
                feature,
                predicted,
                reported,
            },
        ] => {
            assert_eq!(feature, "corners");
            assert_eq!(predicted.euler.vertices, 18);
            assert_eq!(reported.euler.vertices, 10);
        }
        other => panic!("{other:?}"),
    }
}

/// Law 10: the bore is gone from the kernel's report; the chamfer that needs its rim is refused.
#[test]
fn a_chamfer_of_a_rim_whose_bore_is_gone_is_refused_with_that_why() {
    let kernel = Doctored(|r| r.retain(|k, _| !k.starts_with("topo.bore.")));
    let o = build_with(
        &housing(60, "bore around 1 mm chamfer :as lead-in\n"),
        &kernel,
        &dir("dress-lost"),
    );
    assert_eq!(o.status(), Status::Failed);
    match o.failures() {
        [Failure::Check(problems)] => {
            let ProblemKind::ReferenceRefused {
                word,
                reference,
                why,
                detail,
            } = &problems[0].kind
            else {
                panic!("{:?}", problems[0]);
            };
            assert_eq!(word, "chamfer");
            assert_eq!(reference, "bore around");
            assert_eq!(
                *why,
                Why::ReferenceLost(RefId::from_index(0), LostReason::ProducerGone)
            );
            assert!(detail.contains("`bore`"), "{detail}");
        }
        other => panic!("{other:?}"),
    }
    // and no chamfer was made
    assert!(!o.board().names().contains(&"lead-in"));
}

/// Law 10: a fillet of edges the kernel will not name uniquely is not run.
#[test]
fn a_fillet_of_an_ambiguous_set_is_refused_before_it_is_run() {
    let kernel = Doctored(|r| {
        let copies: Vec<(String, String)> = r
            .iter()
            .filter(|(k, v)| {
                k.starts_with("topo.") && k.contains(".Face") && v.starts_with("Plane|0.0,0.0,1.0|")
            })
            .map(|(k, v)| (format!("{k}0"), v.clone()))
            .collect();
        r.extend(copies);
    });
    let o = build_with(
        &housing(60, "block top-of edges-of 1 mm fillet\n"),
        &kernel,
        &dir("dress-ambiguous"),
    );
    assert_eq!(o.status(), Status::Failed);
    match o.failures() {
        [Failure::Check(problems)] => {
            let ProblemKind::ReferenceRefused { word, why, .. } = &problems[0].kind else {
                panic!("{:?}", problems[0]);
            };
            // the refusal is at the first word that consumes the ambiguous top
            assert_eq!(word, "edges-of");
            assert!(matches!(why, Why::ReferenceAmbiguous(_)));
        }
        other => panic!("{other:?}"),
    }
}

// ---- placement from a face -------------------------------------------------------------

/// The block with its bore drawn from the block's top face and placed by the centre of it.
fn faced(h: u32, tail: &str) -> String {
    format!(
        "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint {h} mm pad :as block\nblock top-of sketch centre :at 0 mm\n  block top-of centre-of Ø40 mm circle\nend-sketch\ncentre through pocket :as bore\n{tail}"
    )
}

#[test]
fn a_bore_drawn_from_the_top_face_lands_at_its_centre() {
    let o = build(&faced(60, "bore around\n"), &dir("faced"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    // the same bore the plane-placed housing has, predicted as before
    let bore = o.features().iter().find(|f| f.label == "bore").unwrap();
    assert_eq!(bore.source, cad_engine::api::outcome::Source::Predicted);
    let rim = o.board().refs().into_iter().last().unwrap();
    let Some(Resolution::Resolved(s)) = o.board().ref_resolution(rim) else {
        panic!("{:?}", o.board().ref_resolution(rim));
    };
    let Curve::Circle { centre, radius, .. } = s.edges()[0].curve else {
        panic!("{:?}", s.edges()[0]);
    };
    assert!(
        (centre[0] - 60.0).abs() < 1e-6 && (centre[1] - 40.0).abs() < 1e-6,
        "{centre:?}"
    );
    assert!(
        (centre[2] - 60.0).abs() < 1e-6 && (radius - 20.0).abs() < 1e-6,
        "{centre:?} {radius}"
    );
    let pi = std::f64::consts::PI;
    let v = o.kernel().unwrap().volume;
    assert!((v - (576000.0 - 24000.0 * pi)).abs() < 1e-3, "{v}");
}

/// Law 10 across an edit: raise the block and the bore, drawn from the top face, goes with it.
#[test]
fn the_bore_follows_its_face_when_the_block_grows() {
    let was = build(&faced(60, "bore around\n"), &dir("faced-60"));
    let now = build(&faced(75, "bore around\n"), &dir("faced-75"));
    assert_eq!(
        (was.status(), now.status()),
        (Status::Built, Status::Built),
        "{:?}",
        now.failures()
    );
    for id in was.board().refs() {
        let bound = Binding::bind(resolution(&was, id.index()).clone()).expect("resolved");
        let again = bound.rebind(resolution(&now, id.index()).clone());
        assert!(
            matches!(again, Rebind::Held(_)),
            "{}: {again:?}",
            was.board().describe_ref(id)
        );
    }
    let rim = now.board().refs().into_iter().last().unwrap();
    let Some(Resolution::Resolved(s)) = now.board().ref_resolution(rim) else {
        panic!("not resolved");
    };
    let Curve::Circle { centre, .. } = s.edges()[0].curve else {
        panic!("{:?}", s.edges()[0]);
    };
    assert!((centre[2] - 75.0).abs() < 1e-6, "{centre:?}");
}

/// Law 6: the frame of a sketch on a face is the kernel's to confirm, not ours to trust.
#[test]
fn a_sketch_the_kernel_places_elsewhere_is_a_typed_failure_naming_it() {
    let kernel = Doctored(|r| {
        r.insert(
            "sketch.centre.frame".into(),
            "1.0,2.0,60.0|1.0,0.0,0.0|0.0,1.0,0.0".into(),
        );
    });
    let o = build_with(&faced(60, ""), &kernel, &dir("faced-frame"));
    assert_eq!(o.status(), Status::Failed);
    match o.failures() {
        [
            Failure::Frame {
                label,
                expected,
                found,
            },
        ] => {
            assert_eq!(label, "centre");
            assert!(expected.contains("60.0"), "{expected}");
            assert!(found.contains("2.0"), "{found}");
        }
        other => panic!("{other:?}"),
    }
}

/// The broken-reference demo (T4.6 step 1), examples/spindle-housing-plugged.cad:
/// the housing with a plug padded back into the bore before the chamfer, on
/// the real kernel. Before the kernel speaks, `check` can only say the kernel
/// will be needed; once it has, the rim the chamfer was written on and the
/// walls the bore interface names are each Lost, nothing in the shape matching
/// what `bored` made, and the chamfer and the interface are refused before they
/// run: nothing is re-bound to the plug's faces on the same axis.
#[test]
fn the_plugged_housings_rim_and_walls_are_lost_and_nothing_is_re_bound() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/spindle-housing-plugged.cad");
    let src = std::fs::read_to_string(&path).unwrap();
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let r = cad_engine::api::build::check_design(&src, &lexicon, path.parent().unwrap());
    assert!(!r.has_errors(), "{:?}", r.problems());
    assert!(
        r.problems().iter().all(|p| p.kind.code() == "C0034"),
        "{:?}",
        r.problems()
    );
    let o = cad_engine::api::build::build_file(&path, &dir("plugged"));
    assert_eq!(o.status(), Status::Failed);
    let refused: Vec<(&str, &str, &Why, &str)> = match o.failures() {
        [Failure::Check(problems)] => problems
            .iter()
            .filter_map(|p| {
                if let ProblemKind::ReferenceRefused {
                    word,
                    reference,
                    why,
                    detail,
                } = &p.kind
                {
                    Some((word.as_str(), reference.as_str(), why, detail.as_str()))
                } else {
                    None
                }
            })
            .collect(),
        other => panic!("{other:?}"),
    };
    assert_eq!(refused.len(), 2, "{:?}", o.failures());
    for ((word, reference, why, detail), (w, r)) in refused
        .iter()
        .zip([("chamfer", "bored around"), ("expose", "bored walls-of")])
    {
        assert_eq!((*word, *reference), (w, r));
        assert!(
            matches!(why, Why::ReferenceLost(_, LostReason::NoMatch)),
            "{why:?}"
        );
        assert!(
            detail.contains("nothing in the shape matches") && detail.contains("`bored`"),
            "{detail}"
        );
    }
    // no chamfer was made, and the bore is not offered
    assert!(!o.board().names().contains(&"lead-in"));
    assert!(
        o.interfaces()
            .iter()
            .all(|i| i.name != "bore" || !i.resolved)
    );
    assert_eq!(o.liveness().lost, 2);
}
