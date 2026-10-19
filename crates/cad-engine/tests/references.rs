//! Semantic references through the loop: resolved against the kernel's shapes,
//! and the Law 10 cases (V&S: identity is explicit, never a silent re-bind).

use cad_board::api::{
    Binding, Board, Curve, ElementSet, LostReason, Rebind, RefId, Resolution, Surface, Why,
};
use cad_engine::api::{Failure, Headless, Kernel, Outcome, Status, build, build_with};
use cad_freecad::api::{Report, RunError};
use cad_lower::api::Body;
use cad_vocab::api::ProblemKind;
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
    o.board
        .ref_resolution(RefId::from_index(id))
        .unwrap_or_else(|| panic!("reference {id} was not resolved: {:?}", o.failures))
}

fn set(o: &Outcome, id: usize) -> &ElementSet {
    match resolution(o, id) {
        Resolution::Resolved(s) => s,
        other @ (Resolution::Ambiguous(_) | Resolution::Lost(_)) => panic!("{other:?}"),
    }
}

#[test]
fn the_housings_references_resolve_to_the_sets_they_name() {
    let o = build(&housing(60, REFS), &dir("refs-housing"));
    assert_eq!(o.status, Status::Built, "{:?} {:?}", o.failures, o.problems);
    let said: Vec<String> = o
        .board
        .refs()
        .iter()
        .map(|r| o.board.describe_ref(*r))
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
    assert_eq!(top.names.len(), 1);
    assert!(
        matches!(top.faces[0].surface, Surface::Plane { normal, offset }
        if normal == [0.0, 0.0, 1.0] && (offset - 60.0).abs() < 1e-6)
    );
    // the bottom: facing down at zero
    let bottom = set(&o, 1);
    assert!(
        matches!(bottom.faces[0].surface, Surface::Plane { normal, offset }
        if normal == [0.0, 0.0, -1.0] && offset.abs() < 1e-6)
    );
    // the sides: the four vertical walls, and not the bore's cylinder
    let sides = set(&o, 2);
    assert_eq!(sides.names.len(), 4);
    assert!(
        sides
            .faces
            .iter()
            .all(|f| matches!(f.surface, Surface::Plane { .. }))
    );
    // edges of the sides: twelve (four up each corner, four along the top, four along the bottom)
    assert_eq!(set(&o, 3).names.len(), 12);
    // the vertical ones: the four corners, at the footprint's corners
    let corners = set(&o, 4);
    assert_eq!(corners.names.len(), 4);
    let mut xy: Vec<(i64, i64)> = corners
        .edges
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
    assert_eq!(rim.names.len(), 1);
    assert!(
        matches!(rim.edges[0].curve, Curve::Circle { centre, radius, .. }
        if (centre[2] - 60.0).abs() < 1e-6 && (radius - 20.0).abs() < 1e-6)
    );
    // the references are all of the tip the kernel built last
    assert_eq!(o.board.label(top.base), Some("bore"));
}

/// Law 10: edit the height upstream and every reference still resolves to the
/// same semantic set. Binding each from the first build and re-resolving it in
/// the second finds it held, never moved.
#[test]
fn a_height_change_upstream_leaves_every_reference_held() {
    let before = build(&housing(60, REFS), &dir("refs-h60"));
    let after = build(&housing(75, REFS), &dir("refs-h75"));
    assert_eq!(before.status, Status::Built);
    assert_eq!(after.status, Status::Built, "{:?}", after.failures);
    assert_eq!(before.board.refs().len(), after.board.refs().len());
    for id in before.board.refs() {
        let was = Binding::bind(resolution(&before, id.index()).clone()).expect("resolved before");
        let now = was.rebind(resolution(&after, id.index()).clone());
        assert!(
            matches!(now, Rebind::Held(_)),
            "{}: {now:?}",
            before.board.describe_ref(id)
        );
    }
    // and the sets did follow the edit: the top is now at 75
    assert!(
        matches!(set(&after, 0).faces[0].surface, Surface::Plane { offset, .. }
        if (offset - 75.0).abs() < 1e-6)
    );
}

/// A kernel that reports some of what the real one does, doctored.
struct Doctored(fn(&mut Report));

impl Kernel for Doctored {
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
    assert_eq!(o.status, Status::Failed);
    // the first rim is Lost, with its producer named in the description
    assert_eq!(
        resolution(&o, 0),
        &Resolution::Lost(LostReason::ProducerGone)
    );
    assert!(
        o.board
            .describe_resolution(RefId::from_index(0))
            .contains("`bore`")
    );
    // `vertical` was refused, with the reason in Why
    let refused: Vec<_> = match o.failures.as_slice() {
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
    assert_eq!(o.status, Status::Failed);
    let Resolution::Ambiguous(c) = resolution(&o, 0) else {
        panic!("{:?}", resolution(&o, 0));
    };
    assert_eq!(c.as_slice().len(), 2);
    assert!(c.as_slice().iter().all(|s| s.names.len() == 1));
    let detail = o.board.describe_resolution(RefId::from_index(0));
    assert!(
        detail.starts_with("ambiguous: {Face") && detail.contains(" or {Face"),
        "{detail}"
    );
    match o.failures.as_slice() {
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
    assert_eq!(o.status, Status::Built);
    assert_eq!(o.rounds, 1);
    assert!(o.board.refs().is_empty());
}

#[test]
fn the_board_is_a_board() {
    // the references live on the board the outcome returns
    let o = build(&housing(60, "block top-of\n"), &dir("refs-board"));
    let _: &Board = &o.board;
    assert_eq!(o.rounds, 2);
}

/// Law 10, from the source: remove the bore and the word that named it has nothing to name.
#[test]
fn removing_the_bore_from_the_source_refuses_the_rim_before_any_kernel_runs() {
    let src = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nbore around\n";
    let o = build(src, &dir("refs-removed"));
    assert_eq!(o.status, Status::Failed);
    assert_eq!(o.rounds, 1);
    match o.failures.as_slice() {
        [Failure::Check(problems)] => {
            assert_eq!(problems[0].kind, ProblemKind::UnknownWord("bore".into()));
        }
        other => panic!("{other:?}"),
    }
    assert!(o.board.refs().is_empty());
}
