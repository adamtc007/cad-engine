//! The delta between two versions of a V&S, asked of a brief (cad-core-061;
//! the owner's ruling of 2026-12-05: a changed V&S is delta'd, its impact
//! analysed, then the changes made). Section by section, by number, a
//! section's text its heading and all under it down to the next numbered
//! heading: the sections that read differently, each with the statements
//! resting on it; the sections gone, with the statements left resting on
//! nothing that exists; the sections new, nothing resting on them yet; and
//! a count of those that read the same. No kernel.

#![allow(clippy::unwrap_used, clippy::expect_used)] // AGENTS rule 7: test code

use cad_vocab::api::{brief::print::delta, check::check, lexicon::Lexicon};

const BRIEF: &str = "define  boat :kind product :vision-and-scope \"boat-vs-v1.md\"
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm :rests-on \"2\"
define  boat.mast :kind part :envelope 100 mm 100 mm 3000 mm :rests-on \"3\"
define  boat.deck :kind part :envelope 1000 mm 1000 mm 50 mm :rests-on \"1\" :chosen \"a flat deck\"
define  boat.seat :kind part :envelope 400 mm 400 mm 50 mm :chosen \"one seat\"
";

const V1: &str = "# Boat — Vision & Scope

## 1. Vision

A small boat.

## 2. Limits

At most 4 m long.

## 3. Rig

A sail.
";

/// 1 the same (a trailing space aside), 2 changed, 3 gone, 4 new.
const V2: &str = "# Boat — Vision & Scope

## 1. Vision 

A small boat.

## 2. Limits

At most 5 m long.

## 4. Power

An outboard.
";

#[test]
fn the_delta_lists_each_section_changed_gone_new_and_the_same() {
    let r = check(BRIEF, &Lexicon::base().unwrap());
    assert!(r.problems().is_empty(), "{:?}", r.problems());
    let got = delta(&r, V1, V2, "boat-vs-v2.md")
        .unwrap()
        .printed(None, true);
    assert_eq!(
        got,
        "delta  boat-vs-v1.md, the V&S the brief names, against boat-vs-v2.md
sections  1 reads differently, 1 gone, 1 new, 1 reads the same
reads differently
  2  Limits
    resting on 2
      line 2  define boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
    modules whose capability rests on 2
      none
gone
  3  Rig
    left resting on nothing that exists
      line 3  define boat.mast :kind part :envelope 100 mm 100 mm 3000 mm
new
  4  Power: nothing rests on it yet
reads the same
  1 section: what rests on it stands
"
    );
}

/// Asked of a design, each section that reads differently has what is
/// drawn under it after its statements, as the caller gives it.
#[test]
fn asked_of_a_design_each_changed_section_has_what_is_drawn_under_it() {
    let r = check(BRIEF, &Lexicon::base().unwrap());
    let got = delta(&r, V1, V2, "boat-vs-v2.md").unwrap().printed(
        Some(&|s| {
            (
                1,
                format!("drawn under {s}\n  line 9  realise boat.hull :by hull\n"),
            )
        }),
        true,
    );
    assert!(
        got.contains(
            "      none\n    drawn under 2\n      line 9  realise boat.hull :by hull\ngone\n"
        ),
        "{got}"
    );
}

/// Two versions alike: nothing reads differently, and everything stands.
#[test]
fn the_same_version_twice_leaves_everything_standing() {
    let r = check(BRIEF, &Lexicon::base().unwrap());
    let got = delta(&r, V1, V1, "boat-vs-v1.md")
        .unwrap()
        .printed(None, true);
    assert_eq!(
        got,
        "delta  boat-vs-v1.md, the V&S the brief names, against boat-vs-v1.md
sections  0 read differently, 0 gone, 0 new, 3 read the same
reads the same
  3 sections: what rests on them stands
"
    );
}

/// A brief that names no V&S has no delta, and says why; a refused brief
/// answers its refusal.
#[test]
fn a_brief_naming_no_v_and_s_has_no_delta() {
    let lex = Lexicon::base().unwrap();
    let none = BRIEF.replace(" :vision-and-scope \"boat-vs-v1.md\"", "");
    let got = delta(&check(&none, &lex), V1, V2, "boat-vs-v2.md")
        .err()
        .unwrap();
    assert!(got.contains("names no V&S"), "{got}");
    let refused = BRIEF.replace(":kind part :envelope 4000", ":kind part :envelop 4000");
    let answer = delta(&check(&refused, &lex), V1, V2, "boat-vs-v2.md")
        .err()
        .unwrap();
    assert!(answer.starts_with("refused\n"), "{answer}");
}

// cad-core-062, items 1 and 2: a section's number may end in a letter, and
// a section ends at the next heading at its own level or above, numbered
// or not.

const LETTERED_BRIEF: &str = "define  boat :kind product :vision-and-scope \"boat-vs-v1.md\"
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm :rests-on \"2\"
define  boat.motor :kind part :envelope 300 mm 300 mm 300 mm :rests-on \"2.1a\"
define  boat.mast :kind part :envelope 100 mm 100 mm 3000 mm :rests-on \"3\"
";

const L1: &str = "# Boat — Vision & Scope

## 2. Limits

At most 4 m long.

### 2.1 Length

Overall.

### 2.1a Power

An outboard.

## 3. Rig

A sail.

## Revision record

| 1 | first |
";

/// 2.1a and the revision record both change; 3 does not.
const L2: &str = "# Boat — Vision & Scope

## 2. Limits

At most 4 m long.

### 2.1 Length

Overall.

### 2.1a Power

An electric motor.

## 3. Rig

A sail.

## Revision record

| 1 | first |
| 2 | second |
";

#[test]
fn a_section_number_may_end_in_a_letter_and_a_statement_may_rest_on_it() {
    let r = check(LETTERED_BRIEF, &Lexicon::base().unwrap());
    assert!(r.problems().is_empty(), "{:?}", r.problems());
    let got = delta(&r, L1, L2, "boat-vs-v2.md")
        .unwrap()
        .printed(None, true);
    assert!(
        got.contains("sections  1 reads differently, 0 gone, 0 new, 3 read the same"),
        "{got}"
    );
    assert!(got.contains("  2.1a  Power\n"), "{got}");
    assert!(got.contains("line 3  define boat.motor"), "{got}");
    // 2.1 is not changed by what 2.1a says under it
    assert!(!got.contains("  2.1  Length"), "{got}");
}

#[test]
fn a_rests_on_a_section_takes_in_its_lettered_sibling_as_it_takes_in_a_child() {
    let r = check(LETTERED_BRIEF, &Lexicon::base().unwrap());
    let got = cad_vocab::api::brief::print::listed(
        &r,
        &cad_vocab::api::brief::print::Asking::RestsOn("2.1".to_owned()),
    )
    .unwrap();
    assert!(got.contains("define boat.motor"), "{got}");
    // and a V&S with 2.1a has the section, so it is no open question
    let with = cad_vocab::api::brief::print::printed(&r, Some(L1)).unwrap();
    assert!(!with.contains("2.1a"), "{with}");
}

#[test]
fn an_unnumbered_heading_ends_a_section_and_its_text_belongs_to_none() {
    let r = check(LETTERED_BRIEF, &Lexicon::base().unwrap());
    let got = delta(&r, L1, L2, "boat-vs-v2.md")
        .unwrap()
        .printed(None, true);
    // the revision record is no section: a new row changes none
    assert!(!got.contains("Revision"), "{got}");
    assert!(!got.contains("  3  Rig\n    resting"), "{got}");
    assert!(got.contains("3 read the same"), "{got}");
}

// cad-core-062, item 3: the delta answers first with one line for each
// section; the whole is asked for.

#[test]
fn the_delta_answers_first_with_one_line_for_each_section() {
    let r = check(BRIEF, &Lexicon::base().unwrap());
    let got = delta(&r, V1, V2, "boat-vs-v2.md")
        .unwrap()
        .printed(None, false);
    assert_eq!(
        got,
        "delta  boat-vs-v1.md, the V&S the brief names, against boat-vs-v2.md
sections  1 reads differently, 1 gone, 1 new, 1 reads the same
  1  Vision: the same, 1 statement rests on it
  2  Limits: reads differently, 1 statement rests on it
  4  Power: new, 0 statements rest on it
  3  Rig: gone, 1 statement rests on it
a section's statements: ask for them by the section (rests_on, --rests-on); the whole delta: in_full, --in-full
"
    );
}

#[test]
fn asked_of_a_design_each_line_says_how_many_are_drawn_under_the_section() {
    let r = check(BRIEF, &Lexicon::base().unwrap());
    let got = delta(&r, V1, V2, "boat-vs-v2.md")
        .unwrap()
        .printed(Some(&|s| (usize::from(s == "2") * 3, String::new())), false);
    assert!(
        got.contains("  2  Limits: reads differently, 1 statement rests on it, 3 drawn under it\n"),
        "{got}"
    );
    assert!(
        got.contains("  1  Vision: the same, 1 statement rests on it, 0 drawn under it\n"),
        "{got}"
    );
}
