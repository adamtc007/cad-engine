//! The four contradictions the tier-3 differential run found at the T4 exit
//! (seed 20261024, cad-core-007 open question 1), kept as regression
//! fixtures, each design as the walk wrote it. Ruled (cad-core-007 ruling
//! 1): a dress-up whose edges end on, or lie on, a face an earlier dress-up
//! or cut made is `NeedsRehearsal` until its delta is catalogued (Law 14:
//! allow and verify, never allow and assume); gen-33 and gen-58 are
//! catalogue bugs, fixed with their rows (T5.0 step 1). Each step must now be
//! the kernel's to say, or predicted and agreed: never contradicted. Each
//! was contradicted at `b109a22`.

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
    outcome::{Failure, Outcome, Source},
};
use std::path::Path;

/// Nothing the board predicted is contradicted, and the step the run found
/// contradicted is the kernel's (settled), or predicted and agreed.
fn holds(src: &str, name: &str, step: &str) -> (Outcome, Source) {
    let o = build(src, &Path::new("target/contradictions-out").join(name));
    assert!(
        !o.failures()
            .iter()
            .any(|f| matches!(f, Failure::Mismatch { .. })),
        "{name}: {:?}",
        o.failures()
    );
    let source = o
        .features()
        .iter()
        .find(|f| f.label == step)
        .unwrap_or_else(|| panic!("{name}: no {step}: {:?} {:?}", o.features(), o.failures()))
        .source;
    (o, source)
}

/// gen-4 `ft4` (the walk to it; its later lines are refused at check once
/// the kernel has spoken, a face sketch on a face with no lower-left corner,
/// which T5.0 step 3 takes up): a fillet of the block's vertical edges after a
/// chamfer of its top: each edge ends on a chamfer's face. At `b109a22`
/// predicted (20,32,14,14,1,0), the kernel (24,36,14,14,1,0); the kernel's
/// from T5.0; predicted and agreed from T5.1, the class catalogued (register
/// v0.3 REG-A2: the sides after the top is chamfered round, (+3,+4,+1,+1)
/// an edge).
#[test]
fn gen_4_is_the_kernels_or_agreed() {
    let (_, source) = holds(GEN_4, "gen-4", "ft4");
    assert_eq!(source, Source::Predicted);
}

const GEN_4: &str = r#"xy sketch sk1 :at 0 mm
  origin 127 mm 50 mm rect
end-sketch
sk1 73 mm pad :as ft2
ft2 top-of edges-of horizontal 2 mm chamfer :as ft3
ft2 sides-of edges-of vertical 3 mm fillet :as ft4
"#;

/// gen-6 `ft12`: a fillet of the vertical edges after a boss, a hole and a
/// chamfer of the top: each edge ends on a chamfer's face. At `b109a22`
/// predicted (26,42,19,22,1,1), the kernel (30,46,19,22,1,1).
#[test]
fn gen_6_is_the_kernels_or_agreed() {
    let (_, source) = holds(GEN_6, "gen-6", "ft12");
    assert_eq!(source, Source::Settled);
}

const GEN_6: &str = r#"xy sketch sk1 :at 0 mm
  origin 133 mm 112 mm rect
end-sketch
sk1 43 mm pad :as ft2
ft2 top-of expose :kind face :as if3
ft2 top-of sketch sk4 :from lower-left :at 0 mm
  96 mm 22 mm at Ø19 mm circle
end-sketch
sk4 56 mm pad :as ft5
ft2 top-of sketch sk6 :from lower-left :at 0 mm
  21 mm 25 mm at Ø4 mm circle
end-sketch
ft2 left-of 123 mm plane-at :as dp7
sk6 through pocket :as ft8
ft2 front-of 133 mm plane-at :as dp9
73 mm 45 mm at axis-through :as ax10
ft2 top-of edges-of horizontal 2 mm chamfer :as ft11
ft2 sides-of edges-of vertical 2 mm fillet :as ft12
ft2 top-of sketch sk13 :from lower-left :at 0 mm
  14 mm 28 mm at Ø3 mm circle
end-sketch
sk13 through pocket :as ft14
"#;

/// gen-33 `ft7`: a through pocket on the block's top after a boss: with two
/// pads the board cannot judge the rectangle inside both faces it passes (in
/// the top's own frame, along its longer edge, it lies off the block). At
/// `b109a22` predicted a through cut (20,31,13,15,1,1), the kernel left the
/// solid as it was (12,19,9,9,1,0).
#[test]
fn gen_33_is_the_kernels_or_agreed() {
    let (_, source) = holds(GEN_33, "gen-33", "ft7");
    assert_eq!(source, Source::Settled);
}

const GEN_33: &str = r#"xy sketch sk1 :at 0 mm
  origin 87 mm 179 mm rect
end-sketch
sk1 70 mm pad :as ft2
ft2 top-of sketch sk3 :from lower-left :at 0 mm
  18 mm 83 mm at Ø11 mm circle
end-sketch
ft2 bottom-of expose :kind face :as if4
sk3 19 mm pad :as ft5
ft5 export :as stl :to solid-1.stl
ft2 top-of sketch sk6 :from lower-left :at 0 mm
  42 mm 140 mm at 25 mm 23 mm rect
end-sketch
sk6 through pocket :as ft7
ft2 top-of sketch sk8 :from lower-left :at 0 mm
  7 mm 13 mm at 23 mm 19 mm rect
end-sketch
sk8 through pocket :as ft9
ft2 top-of expose :kind face :as if10
ft9 linear :count 3 off :spacing 25 mm :along x :as ft11
ft11 linear :count 2 off :spacing 24 mm :along y :as ft12
sheet :size A3 :title "Part 13" :number "GEN-174" :as sh13
"#;

/// gen-58 `ft5` (the walk to it, as gen-4's): a fillet of the vertical edges
/// after a pocket that runs off the top: some of the edges lie on the pocket's
/// walls. At `b109a22` predicted (28,42,16,16,1,0), the kernel
/// (30,44,16,16,1,0).
#[test]
fn gen_58_is_the_kernels_or_agreed() {
    let (_, source) = holds(GEN_58, "gen-58", "ft5");
    assert_eq!(source, Source::Settled);
}

const GEN_58: &str = r#"xy sketch sk1 :at 0 mm
  origin 120 mm 159 mm rect
end-sketch
sk1 23 mm pad :as ft2
ft2 top-of sketch sk3 :from lower-left :at 0 mm
  69 mm 54 mm at 29 mm 71 mm rect
end-sketch
sk3 14 mm to-depth pocket :as ft4
ft2 sides-of edges-of vertical 10 mm fillet :as ft5
"#;

/// Ruling 1 on a class the catalogue does predict: a chamfer round the top
/// (REG-A1) is a loop of edges, but after the corners are rounded each of
/// its corners ends on a fillet's face, so it is the kernel's.
#[test]
fn a_chamfer_round_a_top_whose_corners_are_rounded_is_the_kernels() {
    let src = "\
xy sketch base :at 0 mm
  origin 160 mm 100 mm rect
end-sketch
base 20 mm pad :as block
block sides-of edges-of vertical 5 mm fillet :as corners
block top-of edges-of horizontal 2 mm chamfer :as edge
";
    let (o, source) = holds(src, "chamfer-after-fillet", "edge");
    assert_eq!(source, Source::Settled, "{:?}", o.problems());
    let corners = o.features().iter().find(|f| f.label == "corners").unwrap();
    assert_eq!(corners.source, Source::Predicted);
}
