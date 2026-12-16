//! The brief written nested (row T9.7; the design of receipt cad-core-102,
//! answers 1 to 7; the rulings on cad-core-102 and its R2; build
//! cad-core-103). A statement sits inside the thing its path is under: its
//! subject is named from its encloser, by its own name or by none, and
//! every reference is written in full. A value and its companions are one
//! bracketed group, `(about height :tilted 45 deg :toward length)`. Each
//! nested statement expands to the flat statement the engine reads today,
//! with the same path, so the two forms are equal.
//!
//! The nested fixtures are the twins of the movement fixtures, under
//! `tests/nested/`, beside the flat ones under `tests/movement/`, not under
//! `examples/` (AGENTS rule 20 (b)).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

/// Each fixture: its name, the flat brief and its nested twin.
const TWINS: [(&str, &str, &str); 6] = [
    (
        "F1",
        include_str!("movement/f1_folding_beam.cad"),
        include_str!("nested/f1_folding_beam.cad"),
    ),
    (
        "F2",
        include_str!("movement/f2_azimuth.cad"),
        include_str!("nested/f2_azimuth.cad"),
    ),
    (
        "F3",
        include_str!("movement/f3_huron_head.cad"),
        include_str!("nested/f3_huron_head.cad"),
    ),
    (
        "F4",
        include_str!("movement/f4_halyard.cad"),
        include_str!("nested/f4_halyard.cad"),
    ),
    (
        "F5",
        include_str!("movement/f5_cardan.cad"),
        include_str!("nested/f5_cardan.cad"),
    ),
    (
        "F6",
        include_str!("movement/f6_dog_clutch.cad"),
        include_str!("nested/f6_dog_clutch.cad"),
    ),
];

fn checked(brief: &str) -> Report {
    check(brief, &Lexicon::base().expect("lexicon"))
}

fn problems(r: &Report) -> Vec<String> {
    r.problems().iter().map(|p| p.kind.message()).collect()
}

/// The report of a brief that checks with no problem.
fn report(name: &str, brief: &str) -> String {
    let r = checked(brief);
    assert!(r.problems().is_empty(), "{name}: {:?}", problems(&r));
    cad_vocab::api::brief::print::printed(&r, None).unwrap()
}

/// A report with each `line N` it cites made `line _`: the two forms put a
/// statement on different lines, and say the same of it.
fn unlined(report: &str) -> String {
    let mut out = String::new();
    let mut rest = report;
    while let Some(at) = rest.find("line ") {
        let (before, after) = rest.split_at(at + "line ".len());
        out.push_str(before);
        let digits = after.chars().take_while(char::is_ascii_digit).count();
        if digits > 0 {
            out.push('_');
        }
        rest = &after[digits..];
    }
    out.push_str(rest);
    out
}

/// The report's lines, sorted: the same statements, in whatever order the
/// nesting lists those it moved into their parts (receipt cad-core-102,
/// answer 3, point 1).
fn sorted(report: &str) -> Vec<String> {
    let mut lines: Vec<String> = unlined(report).lines().map(str::to_owned).collect();
    lines.sort();
    lines
}

// ---------------------------------------------------------------------------
// S0: the nested twins read to the same report as the flat fixtures
// ---------------------------------------------------------------------------

/// Each nested fixture checks with no problem, and its report says what its
/// flat twin's says: every line the same, the lines it cites aside.
#[test]
#[ignore = "red until S2 reads the nested form"]
fn each_nested_twin_reads_as_its_flat_fixture() {
    for (name, flat, nested) in TWINS {
        let (f, n) = (report(name, flat), report(name, nested));
        assert_eq!(sorted(&f), sorted(&n), "{name}: flat\n{f}\nnested\n{n}");
    }
}

/// The verdicts, section by section, in the same order: the movement and
/// the boxes of each state are the same report in both forms.
#[test]
#[ignore = "red until S2 reads the nested form"]
fn the_verdicts_are_the_same_in_order() {
    for (name, flat, nested) in TWINS {
        let (f, n) = (report(name, flat), report(name, nested));
        let verdicts = |r: &str| -> String {
            let mut out = String::new();
            let mut inside = false;
            for line in unlined(r).lines() {
                if !line.starts_with(' ') {
                    inside = line.starts_with("movement") || line.starts_with("boxes");
                }
                if inside {
                    out.push_str(line);
                    out.push('\n');
                }
            }
            out
        };
        assert_eq!(verdicts(&f), verdicts(&n), "{name}");
    }
}
