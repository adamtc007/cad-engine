//! Check rule REG-B1 judged on the kernel's shape (cad-core-009 ruling 2):
//! a fillet whose edges reach both ends of a wall, however they are named,
//! is refused where r/t ≥ 0.5 once the kernel has given the shape of the
//! solid before it (the round that resolves the edges), before the kernel
//! is asked to round them; t is how far apart the two edges lie across the
//! face they both bound. The named selector (`sides-of edges-of`) keeps its
//! check-time form (crates/cad-vocab/tests/across_wall.rs).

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
    outcome::{Failure, Outcome, Status},
};
use std::path::Path;

const FLANGE: &str = "\
xy sketch base :at 0 mm
  origin 160 mm 100 mm rect
end-sketch
base 8 mm pad :as flange
";

/// Both of the flange's ends' edges, named as where its ends meet its sides.
const BOTH_ENDS: &str = "flange top-of flange bottom-of union flange sides-of between";

fn after(name: &str, line: &str) -> Outcome {
    build(
        &format!("{FLANGE}{line}\n"),
        &Path::new("target/across-wall-out").join(name),
    )
}

fn refusal(o: &Outcome) -> Option<String> {
    o.failures().iter().find_map(|f| {
        let Failure::Check(ps) = f else {
            return None;
        };
        ps.iter()
            .find(|p| p.kind.code() == "C0085")
            .map(|p| p.kind.message())
    })
}

#[test]
fn a_fillet_reaching_both_ends_of_a_wall_named_otherwise_is_refused_on_the_shape() {
    let o = after("both-5", &format!("{BOTH_ENDS} 5 mm fillet :as rounded"));
    assert_eq!(o.status(), Status::Failed, "{:?}", o.features());
    let why = refusal(&o).unwrap_or_else(|| panic!("{:?}", o.failures()));
    for part in ["r 5 mm", "t 8 mm", "0.625", "`rounded`"] {
        assert!(why.contains(part), "{part} not in {why}");
    }
    // refused before the kernel rounded it: the flange alone was built
    assert!(
        o.features().iter().all(|f| f.label != "rounded"),
        "{:?}",
        o.features()
    );
}

#[test]
fn a_fillet_short_of_half_the_wall_named_otherwise_is_built() {
    let o = after("both-3", &format!("{BOTH_ENDS} 3 mm fillet :as rounded"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(refusal(&o).is_none());
}

#[test]
fn a_fillet_round_one_end_only_named_otherwise_is_not_judged_across_the_wall() {
    let o = after(
        "top-5",
        "flange top-of flange sides-of between 5 mm fillet :as rounded",
    );
    assert!(refusal(&o).is_none(), "{:?}", o.failures());
}
