//! A size is a magnitude (cad-ref-007 step 5): a length or diameter where a
//! word needs one (a rect's width and height, a circle's diameter, a pad's
//! length, a depth, a fillet's radius, a chamfer's size, a pattern's spacing,
//! an interface's nominal, pitch circle or spacing) must be greater than
//! zero, refused at check (C0058) naming the word and the operand. Only an
//! offset or a coordinate is signed. The two inputs the reader fuzz found
//! (a rect `120 mm -48 mm`, which panicked the checker) are kept verbatim.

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

fn codes(src: &str) -> Vec<(&'static str, String)> {
    check(src, &Lexicon::base().expect("lexicon"))
        .problems()
        .iter()
        .map(|p| (p.kind.code(), p.kind.message()))
        .collect()
}

#[test]
fn the_fuzz_inputs_are_refused_not_panicked_on() {
    for (name, src) in [
        ("1", include_str!("fuzz/negative-rect-height-1.cad")),
        ("2", include_str!("fuzz/negative-rect-height-2.cad")),
    ] {
        let found = codes(src);
        assert!(
            found
                .iter()
                .any(|(c, m)| *c == "C0058" && m.contains("`rect`") && m.contains("height")),
            "{name}: {found:?}"
        );
    }
}

/// A count beyond what a count can hold is not a count (C0044); one the
/// checker will not lay out copy by copy is left to the kernel, and checking
/// it finishes. Found by the fuzz: the checker ran out of memory on it.
#[test]
fn a_huge_pattern_count_is_refused_and_a_large_one_finishes() {
    let found = codes(include_str!("fuzz/huge-pattern-count.cad"));
    assert!(found.iter().any(|(c, _)| *c == "C0044"), "{found:?}");
    let large = include_str!("fuzz/huge-pattern-count.cad")
        .replace("12345678901234567890 off", "1000000 off");
    let started = std::time::Instant::now();
    let found = codes(&large);
    assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
    assert!(found.iter().all(|(c, _)| *c != "C0044"), "{found:?}");
}

const BLOCK: &str = "xy sketch outline :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\noutline 10 mm pad :as block\n";

#[test]
fn each_magnitude_operand_is_named_when_it_is_not_greater_than_zero() {
    let cases = [
        (
            "xy sketch s :at 0 mm\n  origin -40 mm 20 mm rect\nend-sketch\n",
            "`rect`",
            "width",
        ),
        (
            "xy sketch s :at 0 mm\n  origin 40 mm 0 mm rect\nend-sketch\n",
            "`rect`",
            "height",
        ),
        (
            "xy sketch s :at 0 mm\n  origin Ø-8 mm circle\nend-sketch\n",
            "`circle`",
            "diameter",
        ),
        (
            "xy sketch s :at 0 mm\n  origin 40 mm 20 mm rect\nend-sketch\ns -10 mm pad\n",
            "`pad`",
            "length",
        ),
        (
            &format!(
                "{BLOCK}xy sketch c :at 10 mm\n  10 mm 10 mm at Ø4 mm circle\nend-sketch\nc -3 mm to-depth pocket\n"
            ),
            "`to-depth`",
            "depth",
        ),
        (
            &format!("{BLOCK}block sides-of edges-of vertical -2 mm fillet :as corners\n"),
            "`fillet`",
            "radius",
        ),
        (
            &format!("{BLOCK}block sides-of edges-of vertical 0 mm chamfer :as corners\n"),
            "`chamfer`",
            "size",
        ),
        (
            &format!(
                "{BLOCK}xy sketch b :at 10 mm\n  10 mm 10 mm at Ø4 mm circle\nend-sketch\nb through pocket :as holes\nholes walls-of expose :kind bolt-circle :nominal Ø4 mm :count 1 off :pcd Ø-20 mm :as flange\n"
            ),
            "`expose`",
            "pcd",
        ),
    ];
    for (src, word, operand) in cases {
        let found = codes(src);
        assert!(
            found
                .iter()
                .any(|(c, m)| *c == "C0058" && m.contains(word) && m.contains(operand)),
            "{word} {operand}: {found:?}"
        );
    }
}

/// An offset or a coordinate is signed: legal below zero.
#[test]
fn an_offset_or_a_coordinate_may_be_negative() {
    let r = check(
        "xy sketch s :at -5 mm\n  -20 mm -10 mm at 40 mm 20 mm rect\nend-sketch\ns 10 mm pad :as block\n",
        &Lexicon::base().expect("lexicon"),
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let r = check(
        &format!("{BLOCK}block top-of -4 mm plane-at :as below\n"),
        &Lexicon::base().expect("lexicon"),
    );
    assert!(
        r.problems().iter().all(|p| p.kind.code() != "C0058"),
        "{:?}",
        r.problems()
    );
}
