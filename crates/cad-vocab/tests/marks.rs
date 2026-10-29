//! A drawing's marks, checked (T7.5 step 4, cad-core-029-R3): `finish` (ISO
//! 1302: a process or a preferred roughness) and `datum-mark` (ISO 5459: one
//! capital, not I, O or Q, once on a drawing) on faces in a view or on an
//! instance's interface in a view of the assembly, and `note` (text on a
//! sheet), each standing where the source places it. What the standard does
//! not say is refused at check (C0094).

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

use cad_board::api::core::Ops;
use cad_board::api::drawing::{MarkId, MarkKind};
use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

const PART: &str = include_str!("../../../examples/spindle-housing-drawing.cad");

fn marked(lines: &str) -> Report {
    check(
        &format!("{PART}\n{lines}"),
        &Lexicon::base().expect("lexicon"),
    )
}

/// The codes but the housing's own (C0034: what only the kernel predicts).
fn codes(r: &Report) -> Vec<&'static str> {
    r.problems()
        .iter()
        .map(|p| p.kind.code())
        .filter(|c| *c != "C0034")
        .collect()
}

/// The three words on the housing's sheet: each on the board with what it
/// says, its view (none for a note) and where it stands; the finish and the
/// datum name the faces they are on.
#[test]
fn a_finish_a_datum_and_a_note_are_marks_on_the_sheet() {
    let r = marked(
        "block bottom-of housing-views front-of datum-mark :letter \"A\" :at 0 mm -20 mm :as datum-a\n\
         block top-of housing-views front-of finish :surface \"ground\" :at 10 mm 18 mm :as ground-a\n\
         bored walls-of section-a finish :surface \"Ra 0.8\" :at 12 mm 0 mm :as bore-finish\n\
         drawing note :text \"Break all sharp edges\" :at 20 mm 40 mm :as edges-note\n",
    );
    assert!(codes(&r).is_empty(), "{:?}", r.problems());
    let b = r.board();
    let marks: Vec<(String, MarkKind, bool, [f64; 2], bool)> = b
        .iter::<MarkId>()
        .into_iter()
        .filter_map(|m| b.get(m))
        .map(|m| {
            (
                m.name().to_owned(),
                m.kind().clone(),
                m.view().is_some(),
                m.at(),
                m.on().is_some(),
            )
        })
        .collect();
    assert_eq!(
        marks,
        vec![
            (
                "datum-a".to_owned(),
                MarkKind::Datum("A".to_owned()),
                true,
                [0.0, -20.0],
                true
            ),
            (
                "ground-a".to_owned(),
                MarkKind::Finish("ground".to_owned()),
                true,
                [10.0, 18.0],
                true
            ),
            (
                "bore-finish".to_owned(),
                MarkKind::Finish("Ra 0.8".to_owned()),
                true,
                [12.0, 0.0],
                true
            ),
            (
                "edges-note".to_owned(),
                MarkKind::Note("Break all sharp edges".to_owned()),
                false,
                [20.0, 40.0],
                false
            ),
        ]
    );
}

/// What ISO 1302 and ISO 5459 do not say is refused by name: a roughness
/// off the preferred series, a process the drawing office does not write, a
/// letter that is not one capital or is I, O or Q, a letter twice, and an
/// empty note.
#[test]
fn what_the_standards_do_not_say_is_refused() {
    for line in [
        "block top-of housing-views front-of finish :surface \"Ra 0.7\" :at 0 mm 0 mm :as f",
        "block top-of housing-views front-of finish :surface \"polished\" :at 0 mm 0 mm :as f",
        "block top-of housing-views front-of datum-mark :letter \"I\" :at 0 mm 0 mm :as d",
        "block top-of housing-views front-of datum-mark :letter \"AB\" :at 0 mm 0 mm :as d",
        "block top-of housing-views front-of datum-mark :letter \"a\" :at 0 mm 0 mm :as d",
        "drawing note :text \" \" :at 0 mm 0 mm :as n",
    ] {
        let r = marked(&format!("{line}\n"));
        assert_eq!(codes(&r), vec!["C0094"], "{line}: {:?}", r.problems());
    }
    let twice = marked(
        "block bottom-of housing-views front-of datum-mark :letter \"A\" :at 0 mm 0 mm :as d1\n\
         block top-of housing-views front-of datum-mark :letter \"A\" :at 0 mm 0 mm :as d2\n",
    );
    assert_eq!(codes(&twice), vec!["C0094"], "{:?}", twice.problems());
    assert!(
        twice
            .problems()
            .last()
            .unwrap()
            .kind
            .message()
            .contains("marked already")
    );
}

/// `options-table` (T7.5, cad-core-029-R5): a mark of the sheet on a design
/// of alternatives, its rows the engine's; on a design with no `variant` it
/// has no configurations to table, and is refused by name (C0094).
#[test]
fn an_options_table_needs_a_design_of_alternatives() {
    let r = marked("drawing options-table :at 300 mm 60 mm :as options\n");
    assert_eq!(codes(&r), vec!["C0094"], "{:?}", r.problems());
    assert!(
        r.problems()
            .last()
            .unwrap()
            .kind
            .message()
            .contains("no `variant`")
    );
    let r = marked("variant :as only\ndrawing options-table :at 300 mm 60 mm :as options\n");
    assert!(codes(&r).is_empty(), "{:?}", r.problems());
    let b = r.board();
    let kinds: Vec<MarkKind> = b
        .iter::<MarkId>()
        .into_iter()
        .filter_map(|m| b.get(m))
        .map(|m| m.kind().clone())
        .collect();
    assert_eq!(kinds, vec![MarkKind::Options]);
}
