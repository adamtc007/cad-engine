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
const TWINS: [(&str, &str, &str); 7] = [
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
    (
        "hatch",
        include_str!("movement/hatch.cad"),
        include_str!("nested/hatch.cad"),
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
fn each_nested_twin_reads_as_its_flat_fixture() {
    for (name, flat, nested) in TWINS {
        let (f, n) = (report(name, flat), report(name, nested));
        assert_eq!(sorted(&f), sorted(&n), "{name}: flat\n{f}\nnested\n{n}");
    }
}

/// The verdicts, section by section, in the same order: the movement and
/// the boxes of each state are the same in both forms. Within a section the
/// requirements are listed in the order written, and a requirement nested
/// under its freedom may be listed later (F6's `require box.select.drive
/// :driven`, after `travel`'s); so a section's lines are compared as a set,
/// and the sections in order.
#[test]
fn the_verdicts_are_the_same_in_order() {
    for (name, flat, nested) in TWINS {
        let (f, n) = (report(name, flat), report(name, nested));
        let verdicts = |r: &str| -> Vec<(String, Vec<String>)> {
            let mut out: Vec<(String, Vec<String>)> = Vec::new();
            for line in unlined(r).lines() {
                if !line.starts_with(' ') {
                    out.push((line.to_owned(), Vec::new()));
                } else if let Some((_, lines)) = out.last_mut() {
                    lines.push(line.to_owned());
                }
            }
            out.retain(|(h, _)| h.starts_with("movement") || h.starts_with("boxes"));
            for (_, lines) in &mut out {
                lines.sort();
            }
            out
        };
        assert_eq!(verdicts(&f), verdicts(&n), "{name}");
    }
}

/// F6 nested lists `require box.select.drive :driven` after `travel`'s
/// requirements, where its freedom sits; flat, where it is written.
#[test]
fn a_requirement_moved_into_its_freedom_is_listed_where_it_sits() {
    let (_, flat, nested) = TWINS[5];
    let order = |r: &str| -> Vec<String> {
        r.lines()
            .filter(|l| l.contains("met         require box.select"))
            .take(2)
            .map(str::to_owned)
            .collect()
    };
    let (f, n) = (order(&report("F6", flat)), order(&report("F6", nested)));
    assert!(f[0].contains("drive") && f[1].contains("travel"), "{f:?}");
    assert!(n[0].contains("travel") && n[1].contains("drive"), "{n:?}");
}

/// The refusals of answer 4: one form to a file; the indent and the
/// brackets agree; at most five deep; a subject named from its encloser; a
/// connection that joins two things at the product's level, its ends in
/// full; every bracket closed; a statement on its own line; a group closes
/// on its line and holds no group.
#[test]
fn the_nested_form_refuses_what_it_cannot_place() {
    let refused = |brief: &str, why: &str| {
        let p = problems(&checked(brief));
        assert!(
            p.iter().any(|m| m.contains(why)),
            "{why}\nnot in {p:#?}\nfor\n{brief}"
        );
    };
    let head = "define kit :kind product\n(define base :kind part :envelope 100 mm 100 mm 10 mm)\n";
    refused(
        &format!("{head}define kit.arm :kind part :envelope 10 mm 10 mm 10 mm\n"),
        "a nested brief is nested throughout",
    );
    refused(
        "define kit :kind product\ndefine kit.base :kind part :envelope 100 mm 100 mm 10 mm\n(define arm :kind part :envelope 10 mm 10 mm 10 mm)\n",
        "brackets are the nested form's",
    );
    refused(
        "define kit :kind product\ndefine kit.base :kind part :envelope 100 mm 100 mm 10 mm (on top :at 0 mm 0 mm)\n",
        "brackets are the nested form's",
    );
    refused(
        &format!(
            "{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm\n(define pin :kind interface :offers journal))\n"
        ),
        "indented 0 spaces and sits inside 1 statement",
    );
    refused(
        &format!("{head}  (define arm :kind part :envelope 10 mm 10 mm 10 mm)\n"),
        "indented 2 spaces and sits inside 0 statements",
    );
    refused(
        &format!("{head}(define kit.arm :kind part :envelope 10 mm 10 mm 10 mm)\n"),
        "is written in full inside `kit`",
    );
    refused(
        &format!(
            "{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm\n  (connect kit.arm :to kit.base :as swing))\n"
        ),
        "sits at the product's level",
    );
    refused(
        &format!(
            "{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm)\n(connect arm :to kit.base :as swing)\n"
        ),
        "written in full from the product",
    );
    refused(
        &format!("{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm\n"),
        "is not closed",
    );
    refused(
        &format!(
            "{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm) (define leg :kind part)\n"
        ),
        "a statement begins on its own line",
    );
    refused(
        &format!("{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm)\n)\n"),
        "never on a line of its own",
    );
    refused(
        &format!("{head}(about height)\n"),
        "opens a value inside a statement",
    );
    refused(
        &format!("{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm (off 2 (on top)))\n"),
        "no other group",
    );
    refused(
        &format!("{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm (off 2 :spaced 20 mm\n"),
        "closes on its own line",
    );
    // six deep: a module, an assembly, an alternative, an assembly, a part, an interface
    refused(
        "define kit :kind product\n(define m :kind module :provides \"x\"\n  (define a :kind assembly\n    (define b :kind alternative\n      (define c :kind assembly\n        (define d :kind alternative\n          (define e :kind part :envelope 1 mm 1 mm 1 mm)))))))\n",
        "at most 5 deep",
    );
}

/// A refused line's place is kept: the statements after it are read where
/// they sit, and only the line at fault is refused.
#[test]
fn a_refused_line_leaves_the_rest_in_place() {
    let brief = "define kit :kind product\n(define base :kind part :envelope 100 mm 100 mm 10 mm\n  (define kit.pin :kind interface :offers journal :on top))\n(define arm :kind part :envelope 10 mm 10 mm 10 mm)\n";
    let p = problems(&checked(brief));
    assert_eq!(p.len(), 1, "{p:#?}");
    assert!(p[0].contains("line 3"), "{p:#?}");
}

// ---------------------------------------------------------------------------
// S1: the tokens
// ---------------------------------------------------------------------------

/// The `.cad` files under `dir`, every level down, but `skip`'s.
fn cad_files(dir: &std::path::Path, skip: &[&std::path::Path], out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if skip.iter().any(|s| p.starts_with(s)) {
            continue;
        }
        if p.is_dir() {
            cad_files(&p, skip, out);
        } else if p.extension().is_some_and(|x| x == "cad") {
            out.push(p);
        }
    }
}

/// Every design, brief and fixture under `examples/` and the crates' tests
/// reads to the tokens it read to before the brackets: no `Open` and no
/// `Close` in any of them, the nested twins aside (cad-core-102 answer 7, S1; a stop condition
/// of cad-core-103). A file read no `Open` or `Close` reads as before: only
/// a run beginning `(` with no blank after it, or ending in `)`, reads
/// differently.
#[test]
fn no_committed_cad_file_reads_a_bracket() {
    use cad_vocab::api::read::{TokenKind, read};
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = here.join("../..").canonicalize().unwrap();
    let nested = here.join("tests/nested").canonicalize().unwrap();
    let mut files = Vec::new();
    // not briefs/ or domains/: no test reads the owner's files (cad-core-089,
    // item 3); those were measured by the session (receipt cad-core-103)
    cad_files(&root.join("examples"), &[], &mut files);
    for krate in std::fs::read_dir(root.join("crates")).unwrap().flatten() {
        cad_files(
            &krate.path().join("tests"),
            &[nested.as_path(), krate.path().join("tests/fuzz").as_path()],
            &mut files,
        );
    }
    assert!(files.len() > 100, "{} files", files.len());
    let mut found = Vec::new();
    for f in &files {
        let src = std::fs::read_to_string(f).unwrap();
        for t in read(&src).tokens() {
            if matches!(t.kind(), TokenKind::Open(_) | TokenKind::Close) {
                found.push(format!("{}:{}", f.display(), t.loc().line));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

// ---------------------------------------------------------------------------
// S3: value groups, in the verbs' signatures
// ---------------------------------------------------------------------------

/// A group the verb's signature does not have, or a companion its head does
/// not take, is refused; a value with no companion is written plain.
#[test]
fn a_group_is_read_by_its_verbs_signature() {
    let refused = |brief: &str, why: &str| {
        let p = problems(&checked(brief));
        assert!(p.iter().any(|m| m.contains(why)), "{why}\nnot in {p:#?}");
    };
    let head = "define kit :kind product\n(define base :kind part :envelope 100 mm 100 mm 10 mm)\n";
    refused(
        &format!("{head}(define arm :kind part (envelope 10 mm 10 mm 10 mm))\n"),
        "`(envelope` heads no group of `define`, whose groups are `(about`, `(along`, `(off`, `(on`, `(allows`, `(from`",
    );
    refused(
        &format!(
            "{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm)\n(limit arm.x (at-most 3 mm))\n"
        ),
        "heads no group of `limit`, which has none",
    );
    refused(
        &format!(
            "{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm (off 2 :about length))\n"
        ),
        "`:about` is no companion of `(off`, which takes `:spaced`, `:along`",
    );
    // a group of its signature, with its companions, reads
    let ok = format!(
        "{head}(define arm :kind part :envelope 10 mm 10 mm 10 mm (off 2 :spaced 20 mm :along length))\n(connect kit.arm :to kit.base :as seat (on top :from bottom :at 0 mm 0 mm))\n"
    );
    let p = problems(&checked(&ok));
    assert!(p.is_empty(), "{p:#?}");
}

/// Each brief verb's signature shows its groups, as Appendix F prints it.
#[test]
fn the_signature_shows_the_groups() {
    let words = Lexicon::base().unwrap().vocabulary(Some("brief"));
    let sig = |w: &str| {
        words
            .iter()
            .find(|v| v.name == w)
            .unwrap()
            .signature
            .clone()
    };
    assert_eq!(
        sig("define"),
        "( -- ) groups (about :tilted :toward :all-round) (along :in-steps) (off :spaced :along) (on :at) (allows :about) (from :to)"
    );
    assert_eq!(sig("require"), "( -- ) groups (held :at)");
    assert_eq!(
        sig("connect"),
        "( -- ) groups (on :from :at :inside) (turned :about) (allows :about)"
    );
    assert_eq!(sig("limit"), "( -- )");
}

// ---------------------------------------------------------------------------
// S4: the printer, `--print nested|flat`
// ---------------------------------------------------------------------------

use cad_vocab::api::brief::print::{in_flat_form, in_nested_form};

/// A brief's text less its first line, the comment that names the file.
fn after_header(text: &str) -> &str {
    text.split_once('\n').map_or("", |(_, rest)| rest)
}

/// The statement lines of a flat brief, their words one space apart.
fn statement_lines(flat: &str) -> Vec<String> {
    flat.lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty() && !l.starts_with('\\'))
        .collect()
}

/// Each nested twin is the printer's own print of its flat fixture, and
/// prints as itself: nested to flat to nested is the identity.
#[test]
fn the_printer_writes_each_twin_and_reads_it_back() {
    let lex = Lexicon::base().unwrap();
    for (name, flat, nested) in TWINS {
        let (printed, _) = in_nested_form(flat, &lex);
        assert_eq!(after_header(&printed), after_header(nested), "{name}");
        let (again, moved) = in_nested_form(&in_flat_form(nested, &lex).0, &lex);
        assert_eq!(again, nested, "{name}");
        assert!(moved.is_empty(), "{name}: {moved:?}");
    }
}

/// Flat to nested to flat gives the flat brief's statements, each the same,
/// in the order of the tree; the statements moved are listed, as many as
/// cad-core-102 measured (answer 1: 5, 0, 16, 8, 8, 16), and none of the
/// hatch's (cad-core-106), written in the order of its tree.
#[test]
fn flat_to_nested_to_flat_keeps_every_statement() {
    let lex = Lexicon::base().unwrap();
    for ((name, flat, _), count) in TWINS.iter().zip([5, 0, 16, 8, 8, 16, 0]) {
        let (nested, moved) = in_nested_form(flat, &lex);
        assert_eq!(moved.len(), count, "{name}: {moved:#?}");
        let mut a = statement_lines(flat);
        let mut b = statement_lines(&in_flat_form(&nested, &lex).0);
        assert_eq!(a.len(), b.len(), "{name}");
        a.sort();
        b.sort();
        assert_eq!(a, b, "{name}");
    }
}

/// A flat brief prints flat as it is; a flat print of a nested brief is
/// read back to the same report.
#[test]
fn a_flat_print_reads_as_the_nested_brief() {
    let lex = Lexicon::base().unwrap();
    for (name, flat, nested) in TWINS {
        assert_eq!(in_flat_form(flat, &lex).0, flat, "{name}");
        let back = in_flat_form(nested, &lex).0;
        assert_eq!(
            sorted(&report(name, &back)),
            sorted(&report(name, nested)),
            "{name}"
        );
    }
}

/// The repository's file at `path`, read in place and never written.
fn committed(path: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(path)).unwrap()
}

/// A statement line less its `:rests-on`, which the nested print leaves out
/// where it says what the statement inherits by its path (cad-core-109 S4).
fn less_rests_on(line: &str) -> String {
    match line.find(" :rests-on \"") {
        Some(at) => {
            let after = &line[at + " :rests-on \"".len()..];
            let end = after.find('"').map_or(after.len(), |e| e + 1);
            format!("{}{}", &line[..at], &after[end..])
        }
        None => line.to_owned(),
    }
}

/// Every list of what rests on what: on each section a brief's statements
/// name, and on nothing; the lines each cites aside.
fn every_rests_on(brief: &str) -> Vec<String> {
    use cad_vocab::api::brief::print::{Asking, listed};
    let r = checked(brief);
    let mut sections: Vec<String> = Vec::new();
    for l in statement_lines(brief) {
        if let Some(at) = l.find(":rests-on \"") {
            let after = &l[at + ":rests-on \"".len()..];
            let said = &after[..after.find('"').unwrap_or(after.len())];
            for s in said.split(',').map(str::trim) {
                if !sections.iter().any(|x| x == s) {
                    sections.push(s.to_owned());
                }
            }
        }
    }
    sections.sort();
    sections
        .into_iter()
        .map(Asking::RestsOn)
        .chain([Asking::Nothing])
        .map(|a| {
            // each list's lines as a set: the nested print lists a moved
            // statement where it sits
            let mut lines: Vec<String> = unlined(&listed(&r, &a).unwrap_or_default())
                .lines()
                .map(str::to_owned)
                .collect();
            lines.sort();
            lines.join("\n")
        })
        .collect()
}

/// Both frozen briefs, each printed nested and read back: no problem, the
/// same statements but for a `:rests-on` the print leaves out as inherited
/// (cad-core-109 S4), every list of what rests on what the same, the same
/// report but for the lines it cites and the order of the statements
/// moved, every verdict the same (stop conditions
/// of cad-core-103: a verdict that differs; a reference before its maker,
/// which the reader refuses). The designs and domains under `briefs/` and
/// `domains/` are the owner's, never read by a test (cad-core-089, item
/// 3): the session measured them with `--print nested` (receipt
/// cad-core-103, where the two proa designs halt it). Since cad-core-110 the
/// print writes `:allows` in the form that replaces it, so a brief is
/// compared with its own flat print, the rewrite in both.
#[test]
fn the_frozen_briefs_read_the_same_nested() {
    let lex = Lexicon::base().unwrap();
    for path in [
        "examples/proa/proa-brief.cad",
        "crates/cad-vocab/tests/toolroom-lathe-brief.cad",
    ] {
        // the printer writes `:allows` in the form that replaces it
        // (cad-core-110): the nested print is of the brief so rewritten
        let flat = in_flat_form(&committed(path), &lex).0;
        let (nested, _) = in_nested_form(&flat, &lex);
        let n = checked(&nested);
        assert!(n.problems().is_empty(), "{path}: {:?}", problems(&n));
        let mut a: Vec<String> = statement_lines(&flat)
            .iter()
            .map(|l| less_rests_on(l))
            .collect();
        let mut b: Vec<String> = statement_lines(&in_flat_form(&nested, &lex).0)
            .iter()
            .map(|l| less_rests_on(l))
            .collect();
        a.sort();
        b.sort();
        assert_eq!(a, b, "{path}");
        assert_eq!(every_rests_on(&flat), every_rests_on(&nested), "{path}");
        let f = cad_vocab::api::brief::print::printed(&checked(&flat), None);
        let n = cad_vocab::api::brief::print::printed(&n, None);
        match (f, n) {
            (Ok(f), Ok(n)) => assert_eq!(sorted(&f), sorted(&n), "{path}"),
            (f, n) => assert_eq!(f.is_ok(), n.is_ok(), "{path}"),
        }
        // and back: the nested print's flat print is read as the brief
        let (again, moved) = in_nested_form(&in_flat_form(&nested, &lex).0, &lex);
        assert_eq!(again, nested, "{path}");
        // nothing moved; a use of `:allows` left as written is listed
        // (cad-core-110: the proa's three)
        assert!(
            moved.iter().all(|m| m.starts_with("not rewritten: ")),
            "{path}: {moved:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// cad-core-105 S1: the reordering (the owner, 2026-12-16 22:52; rulings on
// cad-core-103): each maker before what names it, the written order kept
// wherever it can be; a line in a ring printed after, at the margin
// ---------------------------------------------------------------------------

const REORDER: &str = include_str!("nested/reorder.cad");

/// A report's lines, sorted, each line's words sorted too: a print that
/// puts a module before another lists their parts and alternatives in that
/// order within a line (`taking …`, `not yet in: …`), every verdict the same.
fn unordered(report: &str) -> Vec<String> {
    let mut lines: Vec<String> = unlined(report)
        .lines()
        .map(|l| {
            let mut w: Vec<&str> = l
                .split_whitespace()
                .map(|x| x.trim_matches(['(', ')', ',', ';']))
                .collect();
            w.sort_unstable();
            w.join(" ")
        })
        .collect();
    lines.sort();
    lines
}

/// The line of `text` that is `line` once trimmed, by its index.
fn at(text: &str, line: &str) -> usize {
    text.lines()
        .position(|l| l.trim() == line)
        .unwrap_or_else(|| panic!("no line\n{line}\nin\n{text}"))
}

/// The three cases of cad-core-103's halt, printed nested: read back with no
/// refusal, the same statements and the same report; the arm, whose state
/// the float's requirement and the lashing's line name, comes before both;
/// in the ring, the helm's requirement is printed after, at the margin with
/// its path from the product, and the print says which and why.
#[test]
fn the_nested_print_puts_each_maker_before_what_names_it() {
    let lex = Lexicon::base().unwrap();
    let (nested, moved) = in_nested_form(REORDER, &lex);
    let n = checked(&nested);
    assert!(n.problems().is_empty(), "{:?}\n{nested}", problems(&n));
    let mut a = statement_lines(REORDER);
    let mut b = statement_lines(&in_flat_form(&nested, &lex).0);
    a.sort();
    b.sort();
    assert_eq!(a, b, "{nested}");
    assert_eq!(
        unordered(&report("reorder", REORDER)),
        unordered(&report("reorder nested", &nested))
    );
    // cases 1 and 2: the arm before the float and before the lashing
    let arm = at(
        &nested,
        "(define arm :kind module :provides \"folds the float in\"",
    );
    let float = at(
        &nested,
        "(define float :kind module :provides \"keeps the boat upright\"",
    );
    let lashing = at(
        &nested,
        "(connect boat.float.hull.root :to boat.main.lug :as float-lashing",
    );
    assert!(arm < float && arm < lashing, "{nested}");
    // the written order kept where nothing names what comes later: main first
    assert!(
        at(
            &nested,
            "(define main :kind part :envelope 6000 mm 1500 mm 800 mm"
        ) < arm
    );
    // case 3: the ring; the helm first, the rig's requirement naming its
    // state; the helm's requirement after, at the margin
    let helm = at(
        &nested,
        "(define helm :kind module :provides \"steers the boat\"",
    );
    let rig = at(
        &nested,
        "(define rig :kind module :provides \"drives the boat\"",
    );
    let out = at(
        &nested,
        "(require helm.tiller :clear-of boat.rig.sail :when reefed)",
    );
    assert!(helm < rig && rig < out, "{nested}");
    assert!(
        moved.iter().any(|m| m
            == "require boat.helm.tiller: printed after, at the margin outside `boat.helm.tiller`, with its path from the product: it names `boat.rig.reefing.reefed`, and no order of `boat.rig` and `boat.helm` puts each maker before what names it (a ring)"),
        "{moved:#?}"
    );
    // and back: printed flat and nested again, the same print
    let (again, _) = in_nested_form(&in_flat_form(&nested, &lex).0, &lex);
    assert_eq!(again, nested);
}

// ---------------------------------------------------------------------------
// cad-core-109 S3: the nested print keeps the layout's start (rulings on
// cad-core-108): where no `:datum` is stated, the starting part stays first
// among the sized parts, a line that cannot follow its maker without moving
// it printed at the margin, saying so; where one is, as cad-core-105 built it
// ---------------------------------------------------------------------------

const START: &str = include_str!("nested/start.cad");

/// The halt's case of cad-core-105: the float, the first sized part written,
/// would follow the arm whose state its requirement names, and the layout
/// would start from the arm's beam. Printed nested, the float keeps its
/// place, the requirement is printed after, at the margin, and the print
/// says why; read back, the same statements and the same report, line for
/// line as a set, the names within each line in their written order.
#[test]
fn the_nested_print_keeps_the_starting_part_first() {
    let lex = Lexicon::base().unwrap();
    let flat = report("start", START);
    assert!(
        flat.contains(
            "laid out from  boat.float.hull, the first sized part written: no `:datum` is stated\n"
        ),
        "{flat}"
    );
    assert!(flat.contains("  boat.float.hull  x 0..4000  y 0..600  z 0..400\n"));
    assert!(flat.contains("  boat.arm.beam  x -2400..0  y 225..375  z 125..275\n"));
    let (nested, moved) = in_nested_form(START, &lex);
    let n = checked(&nested);
    assert!(n.problems().is_empty(), "{:?}\n{nested}", problems(&n));
    let mut a = statement_lines(START);
    let mut b = statement_lines(&in_flat_form(&nested, &lex).0);
    a.sort();
    b.sort();
    assert_eq!(a, b, "{nested}");
    assert_eq!(
        sorted(&flat),
        sorted(&report("start nested", &nested)),
        "{nested}"
    );
    let float = at(
        &nested,
        "(define float :kind module :provides \"keeps the boat upright\"",
    );
    let arm = at(
        &nested,
        "(define arm :kind module :provides \"holds the float out, and folds it in\"",
    );
    let out = at(&nested, "(require float.hull :clear-of boat.main :when in)");
    assert!(float < arm && arm < out, "{nested}");
    assert_eq!(
        moved,
        [
            "require boat.float.hull: printed after, at the margin outside `boat.float.hull`, with its path from the product: it names `boat.arm.folding.in`, and it cannot follow its maker without moving `boat.float.hull`, where the layout starts, from first among the sized parts (no `:datum` is stated)"
        ],
        "{nested}"
    );
    let (again, _) = in_nested_form(&in_flat_form(&nested, &lex).0, &lex);
    assert_eq!(again, nested);
}

/// Where a datum is stated the print orders as cad-core-105 built it: the
/// arm before the float, the requirement inside the float; read back, the
/// same report, the layout starting from the datum either way.
#[test]
fn with_a_datum_the_nested_print_orders_each_maker_first() {
    let lex = Lexicon::base().unwrap();
    let datum = START.replace(
        "define boat.float.hull :kind part :envelope 4000 mm 600 mm 400 mm\n",
        "define boat.float.hull :kind part :envelope 4000 mm 600 mm 400 mm :datum\n",
    );
    let flat = report("start, a datum", &datum);
    assert!(flat.contains("laid out from  boat.float.hull, the datum (`:datum`)\n"));
    let (nested, moved) = in_nested_form(&datum, &lex);
    assert!(
        at(
            &nested,
            "(define arm :kind module :provides \"holds the float out, and folds it in\""
        ) < at(
            &nested,
            "(define float :kind module :provides \"keeps the boat upright\""
        ),
        "{nested}"
    );
    assert!(
        nested.contains("    (require :clear-of boat.main :when in)))\n"),
        "{nested}"
    );
    assert!(
        moved.iter().all(|m| !m.contains("at the margin")),
        "{moved:#?}"
    );
    assert_eq!(
        unordered(&flat),
        unordered(&report("start, a datum, nested", &nested))
    );
}

// ---------------------------------------------------------------------------
// cad-core-109 S4: `:rests-on` inherited by path, in both forms; the printer
// leaves out what is inherited (rulings on cad-core-102, question 2)
// ---------------------------------------------------------------------------

const RESTS: &str = include_str!("nested/rests.cad");

/// What rests on a section, and what rests on nothing, as listed.
fn rests(brief: &str) -> Vec<String> {
    use cad_vocab::api::brief::print::{Asking, listed};
    let r = checked(brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    ["3", "4", "4.1", "4.2"]
        .iter()
        .map(|s| Asking::RestsOn((*s).to_owned()))
        .chain([Asking::Nothing])
        .map(|a| unlined(&listed(&r, &a).unwrap()))
        .collect()
}

/// A statement naming no section rests on what the nearest thing its path
/// is under rests on: the mast and its heel on the rig's 4, the luff on the
/// sail's 4.2, the step's position line on its connection's 4.1; the
/// connection joining the sail to the mast is the product's, and rests on
/// nothing.
#[test]
fn a_statement_naming_no_section_rests_on_what_its_path_is_under() {
    let lists = rests(RESTS);
    let at = |i: usize| lists[i].as_str();
    assert_eq!(
        at(1),
        "resting on 4
  line _  define boat.rig.mast :kind part :envelope 150 mm 150 mm 6000 mm
  line _  define boat.rig.mast.heel :kind interface :offers face :on bottom
  line _  define boat.rig.sail :kind part :envelope 3000 mm 10 mm 5500 mm
  line _  define boat.rig.sail.luff :kind interface :offers face :on left
  line _  define boat.rig.mast.track :kind interface :offers face :on right
  line _  the interface `boat.mast-in-step`: connect boat.rig.mast.heel :to boat.hull.mast-step :as mast-in-step
  line _  the position of `boat.mast-in-step`: connect boat.mast-in-step :at 1500 mm 0 mm
modules whose capability rests on 4
  line _  boat.rig provides \"drives the boat\": what is under it rests on its capability
",
    );
    assert_eq!(
        at(2),
        "resting on 4.1
  line _  the interface `boat.mast-in-step`: connect boat.rig.mast.heel :to boat.hull.mast-step :as mast-in-step
  line _  the position of `boat.mast-in-step`: connect boat.mast-in-step :at 1500 mm 0 mm
modules whose capability rests on 4.1
  none
"
    );
    assert!(
        at(0).contains("define boat.hull.mast-step :kind interface"),
        "{}",
        at(0)
    );
    assert!(
        at(3).contains("define boat.rig.sail.luff :kind interface"),
        "{}",
        at(3)
    );
    assert_eq!(
        at(4),
        "resting on nothing
  line _  connect boat.rig.sail.luff :to boat.rig.mast.track :as luff-on-track
"
    );
    let report = report("rests", RESTS);
    assert!(
        report.contains("sources  of 11 statements, 10 rest on the V&S, 0 hold something chosen, 1 says neither\n"),
        "{report}"
    );
}

/// Printed nested, a `:rests-on` that says what the statement inherits is
/// left out, and one that says another section is kept; read back, every
/// list and the report are as the flat brief's.
#[test]
fn the_nested_print_leaves_out_what_is_inherited() {
    let lex = Lexicon::base().unwrap();
    let (nested, _) = in_nested_form(RESTS, &lex);
    assert!(
        nested
            .contains("(define hull :kind part :envelope 6000 mm 1500 mm 800 mm :rests-on \"3\"\n"),
        "{nested}"
    );
    assert!(
        nested.contains("  (define mast-step :kind interface :offers face :on top)"),
        "{nested}"
    );
    assert!(
        nested.contains(
            "  (define sail :kind part :envelope 3000 mm 10 mm 5500 mm :rests-on \"4.2\"\n"
        ),
        "{nested}"
    );
    assert!(
        nested.contains("(connect boat.rig.mast.heel :to boat.hull.mast-step :as mast-in-step :rests-on \"4.1\"\n"),
        "{nested}"
    );
    let written: Vec<&str> = nested
        .lines()
        .filter(|l| !l.trim_start().starts_with('\\') && l.contains(":rests-on"))
        .collect();
    assert_eq!(written.len(), 4, "{nested}");
    assert_eq!(every_rests_on(&nested), every_rests_on(RESTS), "{nested}");
    assert_eq!(
        sorted(&report("rests", RESTS)),
        sorted(&report("rests nested", &nested))
    );
    let (again, _) = in_nested_form(&in_flat_form(&nested, &lex).0, &lex);
    assert_eq!(again, nested);
}
