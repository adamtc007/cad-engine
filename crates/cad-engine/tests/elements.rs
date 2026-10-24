//! Identity at the sketch element (T4.2 step 1; V&S Selection, naming
//! rules): a profile drawn line by line, each line an element named by its
//! place or by `:as`; a repeat in the sketch making instances named by the
//! element's name and index; a ring of arcs, each meeting the next where
//! their circles cross. These names are the outline's atoms, and the kernel
//! builds what the board predicts of each.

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

use cad_engine::api::{
    build::build,
    outcome::{Outcome, Status},
};
use cad_vocab::api::check::ProblemKind;
use std::path::Path;

fn built(name: &str, src: &str) -> Outcome {
    let o = build(src, &Path::new("target/elements-out").join(name));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?}\n{:?}",
        o.failures(),
        o.problems()
    );
    o
}

const ELL: &str = "\
\\ An L plate drawn line by line, with a row of holes drawn in its sketch.
xy sketch outline :at 0 mm
  origin 60 mm 0 mm at line
  60 mm 0 mm at 60 mm 20 mm at line :as foot-end
  60 mm 20 mm at 20 mm 20 mm at line
  20 mm 20 mm at 20 mm 60 mm at line
  20 mm 60 mm at 0 mm 60 mm at line
  0 mm 60 mm at origin line :as back
end-sketch
outline 10 mm pad :as plate
xy sketch holes :at 10 mm
  40 mm 10 mm at Ø4 mm circle :as bolt
  bolt 3 off linear :spacing 6 mm :along x
end-sketch
holes through pocket :as drilled
";

/// A chain of six lines is a hexagonal prism to the board, and the kernel
/// agrees; the lines are the sketch's atoms, named by place or by `:as`; the
/// row of holes drawn in a sketch is three circles named `bolt.1` … `bolt.3`,
/// three through holes the board predicted.
#[test]
fn a_profile_drawn_line_by_line_is_its_named_elements() {
    let o = built("ell", ELL);
    let facts = |l: &str| {
        o.features()
            .iter()
            .find(|f| f.label == l)
            .map(|f| f.facts)
            .unwrap()
    };
    // an L-prism: six sides; three through holes
    assert_eq!(
        (facts("plate").euler.vertices, facts("plate").euler.faces),
        (12, 8)
    );
    assert_eq!(facts("drilled").euler.genus, 3);
    let t = o.outline("ell").unwrap();
    let kinds = |p: &str| t.at(p).map(|e| e.kind().to_owned());
    assert_eq!(kinds("outline.1").as_deref(), Some("line"));
    assert_eq!(kinds("outline.foot-end").as_deref(), Some("line"));
    assert_eq!(kinds("outline.back").as_deref(), Some("line"));
    assert_eq!(t.at("outline.2"), None, "a named element has no place name");
    assert_eq!(kinds("outline.3").as_deref(), Some("line"));
    assert_eq!(kinds("holes.bolt").as_deref(), Some("circle"));
    for k in 1..=3 {
        assert_eq!(
            kinds(&format!("holes.bolt.{k}")).as_deref(),
            Some("circle"),
            "{k}"
        );
    }
}

const SHELL: &str = "\
\\ A five-lobe bearing shell: an Ø80 disc 40 long, its bore five arcs rung round.
xy sketch section :at 0 mm
  origin Ø80 mm circle :as rim
  0 mm -4 mm at Ø48 mm arc :as lobe
  lobe 5 off polar :about z
end-sketch
section 40 mm pad :as shell
";

/// The arc rung round five times is five arcs, each meeting the next where
/// their circles cross: a lobed hole in the disc, whose walls are five faces
/// with no seam (a part of a cylinder is not periodic), counted as a
/// pentagon's would be, and the kernel agrees.
#[test]
fn a_ring_of_arcs_is_a_lobed_hole_counted_as_its_elements() {
    let o = built("shell", SHELL);
    let shell = o
        .features()
        .iter()
        .find(|f| f.label == "shell")
        .map(|f| f.facts)
        .unwrap();
    // the disc (2,3,3,3,1,0) and a five-sided hole (+10,+15,+5,+7,0,+1)
    assert_eq!(
        (
            shell.euler.vertices,
            shell.euler.edges,
            shell.euler.faces,
            shell.euler.loops,
            shell.euler.genus
        ),
        (12, 18, 8, 10, 1)
    );
    let t = o.outline("shell").unwrap();
    assert_eq!(t.at("section.rim").map(|e| e.kind()), Some("circle"));
    let lobes = t.at("section.lobe").unwrap();
    assert_eq!(lobes.children().len(), 5);
    assert_eq!(t.at("section.lobe.3").map(|e| e.kind()), Some("arc"));
}

/// Red: what does not make a profile is refused, naming why (C0079).
#[test]
fn what_makes_no_profile_is_refused() {
    let refused = |src: &str| {
        let r =
            cad_vocab::api::check::check(src, &cad_vocab::api::lexicon::Lexicon::base().unwrap());
        r.problems()
            .iter()
            .filter(|p| matches!(p.kind, ProblemKind::Profile { .. }))
            .map(|p| p.kind.code())
            .collect::<Vec<_>>()
    };
    // a chain broken, a chain left open, an arc never rung round
    let broken = "xy sketch s :at 0 mm\n  origin 10 mm 0 mm at line\n  20 mm 0 mm at 20 mm 10 mm at line\nend-sketch\n";
    let open = "xy sketch s :at 0 mm\n  origin 10 mm 0 mm at line\n  10 mm 0 mm at 10 mm 10 mm at line\nend-sketch\n";
    let alone = "xy sketch s :at 0 mm\n  origin Ø80 mm circle\n  0 mm -4 mm at Ø48 mm arc :as lobe\nend-sketch\n";
    for src in [broken, open, alone] {
        assert_eq!(refused(src), ["C0079"], "{src}");
    }
}

/// `attached-to` carries dependence (cad-core-001 ruling 7): a sketch on a
/// datum plane is attached to the datum and rests on it, the datum on the
/// face it was made from, so the cut drawn there depends on the pad.
#[test]
fn a_sketch_on_a_datum_rests_on_the_datum() {
    use cad_board::api::{
        core::{Ops, Order},
        kinds::EdgeKind,
    };
    let src = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nblock top-of 10 mm plane-at :as above\nabove sketch lug :at 0 mm\n  30 mm 0 mm at Ø6 mm circle\nend-sketch\nlug through pocket :as hole\n";
    let r = cad_vocab::api::check::check(src, &cad_vocab::api::lexicon::Lexicon::base().unwrap());
    let b = r.board();
    let (lug, block, hole) = (
        b.find("lug").unwrap(),
        b.find("block").unwrap(),
        b.find("hole").unwrap(),
    );
    // the datum to the face it was made from, the sketch to the datum
    assert_eq!(b.edges(EdgeKind::AttachedTo).count(), 2);
    assert!(b.depends_on(lug).contains(&block));
    assert!(b.dependents(block).contains(&hole));
}
