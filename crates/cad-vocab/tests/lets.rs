//! `let` (T7.0 step 1; the V&S gaps row "design-level named values shared
//! across files", ruled for T7.0): a named value in a library, read by any
//! file that brings the library in — `let centre-height 150 mm` — standing
//! wherever its name is written after the `library` line, as the literal it
//! names, positional or named. One figure in one place: two files that read
//! it cannot disagree, and a changed `let` moves every fact that read it.
//! Until the owner's pack entry lands, `let` is the library's own syntax: a
//! line of a library file, refused anywhere else.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_board::api::assembly::{InterfaceId, Layout, PartInterface};
use cad_board::api::core::Ops;
use cad_vocab::api::{
    check::{Report, check},
    lexicon::Lexicon,
};

const BRIEF: &str = "\\ the brief's figures (a test's)
let headstock-bolts-across 160 mm   \\ §3.1
let headstock-bolts-by 120 mm       \\ §3.1
let headstock-bolt Ø13 mm
let bed-length 1200 mm              \\ ;; tbd A1
let bed-width 200 mm
let bed-height 200 mm
let centre-height 150 mm
let clamp-count 4 off
";

fn with(brief: &str, src: &str) -> Report {
    let mut lex = Lexicon::base().expect("lexicon");
    lex.add_library("brief.cad", brief);
    check(src, &lex)
}

/// Every interface the board holds, as offered.
fn offered(r: &Report) -> Vec<PartInterface> {
    let b = r.board();
    b.iter::<InterfaceId>()
        .into_iter()
        .filter_map(|i| b.get(i).map(cad_board::api::assembly::Interface::offer))
        .collect()
}

fn codes(r: &Report) -> Vec<&'static str> {
    r.problems().iter().map(|p| p.kind.code()).collect()
}

/// The headstock's bolts as the audit found them: the structure's tbd says
/// 160 × 160, the headstock's own file 160 × 120 — two figures for one, and
/// since S1 the mate between them is refused (C0068).
const WRITTEN_TWICE: &str = "tbd part :as bed :envelope 1200 mm 200 mm 200 mm
bed expose :kind face :as seat
bed expose :kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 160 mm :as seat-bolts
tbd part :as headstock :envelope 300 mm 200 mm 250 mm
headstock expose :kind face :as base
headstock expose :kind bolt-pattern :nominal Ø13 mm :count 4 off :across 160 mm :by 120 mm :as feet
bed instance :as bed-1
bed-1 ground
headstock instance :as headstock-1
headstock-1.base bed-1.seat mate :as on-seat
headstock-1.feet bed-1.seat-bolts mate :as bolted
";

/// The same, every figure read from the brief once.
const READ_ONCE: &str = "library \"brief.cad\"
tbd part :as bed :envelope bed-length bed-width bed-height
bed expose :kind face :as seat
bed expose :kind bolt-pattern :nominal headstock-bolt :count clamp-count :across headstock-bolts-across :by headstock-bolts-by :as seat-bolts
tbd part :as headstock :envelope 300 mm bed-width 250 mm
headstock expose :kind face :as base
headstock expose :kind bolt-pattern :nominal headstock-bolt :count clamp-count :across headstock-bolts-across :by headstock-bolts-by :as feet
bed instance :as bed-1
bed-1 ground
headstock instance :as headstock-1
headstock-1 place :at 0 mm 0 mm bed-height
headstock-1.base bed-1.seat mate :as on-seat
headstock-1.feet bed-1.seat-bolts mate :as bolted
";

#[test]
fn a_figure_written_in_two_places_disagrees() {
    let r = check(WRITTEN_TWICE, &Lexicon::base().unwrap());
    assert_eq!(codes(&r), ["C0068"], "{:?}", r.problems());
}

/// Red before T7.0: refused C0082, "a library holds definitions and nothing else".
#[test]
fn a_figure_read_from_a_let_is_one_figure() {
    let r = with(BRIEF, READ_ONCE);
    assert!(r.is_clean(), "{:?}", r.problems());
    let feet = offered(&r).into_iter().find(|o| o.name == "feet").unwrap();
    assert_eq!(
        feet.layout,
        Some(Layout::Pattern {
            count: 4,
            across: 160.0,
            by: 120.0
        })
    );
    assert_eq!(feet.nominal, Some(13.0));
}

/// A changed `let` moves every fact that read it, and nothing else.
#[test]
fn a_changed_let_moves_what_read_it() {
    let changed = BRIEF.replace(
        "let headstock-bolts-by 120 mm",
        "let headstock-bolts-by 140 mm",
    );
    let r = with(&changed, READ_ONCE);
    assert!(r.is_clean(), "{:?}", r.problems());
    let offers = offered(&r);
    for name in ["feet", "seat-bolts"] {
        let o = offers.iter().find(|o| o.name == name).unwrap();
        assert_eq!(
            o.layout,
            Some(Layout::Pattern {
                count: 4,
                across: 160.0,
                by: 140.0
            }),
            "{name}"
        );
    }
    // the design's own source is unchanged; only the library moved
    assert_ne!(
        cad_board::api::core::Hash::of(BRIEF.as_bytes()),
        cad_board::api::core::Hash::of(changed.as_bytes())
    );
}

/// What a `let` is not: a value of no literal, a name in use, one given twice,
/// or a name read before its library is brought in.
#[test]
fn a_let_is_refused_with_why() {
    for (brief, why) in [
        ("let centre-height\n", "a literal"),
        ("let centre-height 150\n", ""),
        ("let pad 10 mm\n", "a word here already"),
        ("let h 10 mm\nlet h 12 mm\n", "given twice"),
    ] {
        let r = with(brief, "library \"brief.cad\"\n");
        assert_eq!(codes(&r), ["C0082"], "{brief}: {:?}", r.problems());
        assert!(
            r.problems()[0].kind.message().contains(why),
            "{brief}: {}",
            r.problems()[0].kind.message()
        );
    }
    // a let and a definition side by side in one library
    let r = with(
        &format!("{BRIEF}: lift ( -- length ) gloss \"a lift\" example \"lift\" 10 mm ;\n"),
        "library \"brief.cad\"\ntbd part :as bed :envelope bed-length bed-width bed-height\n",
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    // a name used before the library line is no let there
    let r = with(
        BRIEF,
        "tbd part :as bed :envelope bed-length bed-width bed-height\nlibrary \"brief.cad\"\n",
    );
    assert!(codes(&r).contains(&"C0004"), "{:?}", r.problems());
    // and a let is a library's: written in a design, beside its own lines, it is no word (yet)
    let r = check(
        "let centre-height 150 mm\nxy sketch s :at 0 mm\n",
        &Lexicon::base().unwrap(),
    );
    assert!(r.has_errors(), "{:?}", r.problems());
}

/// A name the design labels (`:as`, a sketch's name) that is also a `let` in
/// scope is refused where it is labelled (C0019), never silently read as the
/// literal (Law 10), and the name is not read as the let anywhere in the file.
#[test]
fn a_let_the_design_labels_is_refused_not_rebound() {
    let r = with(
        BRIEF,
        "library \"brief.cad\"\ntbd part :as centre-height\ncentre-height expose :kind face :as seat\n",
    );
    assert_eq!(codes(&r)[0], "C0019", "{:?}", r.problems());
    assert!(
        r.problems()[0].kind.message().contains("centre-height"),
        "{}",
        r.problems()[0].kind.message()
    );
    let r = with(
        BRIEF,
        "library \"brief.cad\"\nxy sketch bed-width :at 0 mm\n  origin 10 mm 10 mm rect\nend-sketch\n",
    );
    assert_eq!(codes(&r)[0], "C0019", "{:?}", r.problems());
}

/// A library checked as a file of its own (the conformance corpus builds
/// every file): its `let`s are checked as `library` checks them and stand for
/// nothing in it; a `let` beside a design's own lines is still refused.
#[test]
fn a_library_of_lets_checks_as_a_library() {
    let r = check(BRIEF, &Lexicon::base().unwrap());
    assert!(r.is_clean(), "{:?}", r.problems());
    let r = check("let h 10 mm\nlet h 12 mm\n", &Lexicon::base().unwrap());
    assert_eq!(codes(&r), ["C0082"], "{:?}", r.problems());
    let r = check("let h 10 mm\ntbd part :as bed\n", &Lexicon::base().unwrap());
    assert!(r.has_errors(), "{:?}", r.problems());
}
