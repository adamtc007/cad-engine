//! Check rule REG-B1 (register v0.3, accepted on cad-core-008, T5.1): a
//! fillet round both ends of a pad's sides, of radius r on a pad t long, is
//! refused at check where r/t ≥ 0.5 — the two roundings meet across the
//! wall — before the kernel is asked: r/t the step record's ratio across
//! the wall. The register found it in four refutations (r 5 on t 8) and four
//! builds (r 3 on t 8). A fillet that does not go across the wall (one end
//! of the sides, the top's edges) is not judged by it.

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

use cad_vocab::api::{check::check, lexicon::Lexicon};

const FLANGE: &str = "\
xy sketch base :at 0 mm
  origin 160 mm 100 mm rect
end-sketch
base 8 mm pad :as flange
";

/// The codes and messages of the problems a fillet line after the flange
/// raises.
fn after(line: &str) -> Vec<(&'static str, String)> {
    check(
        &format!("{FLANGE}{line}\n"),
        &Lexicon::base().expect("lexicon"),
    )
    .problems()
    .iter()
    .map(|p| (p.kind.code(), p.kind.message()))
    .collect()
}

fn refused(found: &[(&'static str, String)]) -> Option<String> {
    found
        .iter()
        .find(|(c, _)| *c == "C0085")
        .map(|(_, m)| m.clone())
}

#[test]
fn a_fillet_across_a_wall_at_half_its_thickness_or_more_is_refused() {
    for (r, ratio) in [("5 mm", "0.625"), ("4 mm", "0.5")] {
        let found = after(&format!(
            "flange sides-of edges-of horizontal {r} fillet :as edges"
        ));
        let why = refused(&found).unwrap_or_else(|| panic!("{r}: {found:?}"));
        // the message names r, t and the wall
        for part in [&format!("r {r}"), "t 8 mm", "`flange`", ratio] {
            assert!(why.contains(part), "{r}: {part} not in {why}");
        }
    }
}

#[test]
fn a_fillet_short_of_half_the_wall_or_not_across_it_is_not_refused() {
    for line in [
        "flange sides-of edges-of horizontal 3 mm fillet :as edges",
        // the top's edges: one end of the sides, nothing meets across
        "flange top-of edges-of horizontal 5 mm fillet :as edges",
        // a chamfer is not a rounding: the rule is the fillet's
        "flange sides-of edges-of horizontal 5 mm chamfer :as edges",
    ] {
        let found = after(line);
        assert_eq!(refused(&found), None, "{line}: {found:?}");
    }
}
