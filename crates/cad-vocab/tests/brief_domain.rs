//! A domain, and a design made from it (T9.3, cad-core-079; the form of
//! receipt cad-core-078, answers 2, 3, 4, 6 and 8, accepted by the ruler and
//! given the owner's "yes" on 2026-12-15). A domain is a brief that says it
//! is one, `define <name> :kind domain`: read as a brief and reported as a
//! domain, its tree, its interfaces and clicks, its structural verdicts, each
//! `?` worded "each design gives it" and not an open question, and no boxes.
//! A limit whose bound is `?` is an open question of a design (receipt
//! cad-core-078, answer 2, point 4; rulings on it, open question 5).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    brief::{Concept, printed, sheets},
    check::{Report, check},
    lexicon::Lexicon,
};

fn checked(brief: &str) -> Report {
    check(brief, &Lexicon::base().expect("lexicon"))
}

fn problems(r: &Report) -> Vec<String> {
    r.problems()
        .iter()
        .map(|p| {
            format!(
                "{} {} (line {})",
                p.kind.code(),
                p.kind.message(),
                p.loc.line
            )
        })
        .collect()
}

fn concept(r: &Report) -> &Concept {
    r.concept()
        .expect("a brief checked alone reports its concept")
}

/// The small domain of slice 1: three states, two modules, three parts
/// `? ? ?`, one click, one structural requirement, one limit `?`.
const KIT: &str = "define  kit :kind domain
define  kit.sailing :kind state
define  kit.folding :kind state
define  kit.folded :kind state
define  kit.hulls :kind module :provides \"floats and carries the crew\"
define  kit.hulls.hull :kind part :envelope ? ? ?
define  kit.beams :kind module :provides \"holds the float at its width\"
define  kit.beams.beam :kind part :envelope ? ? ?
define  kit.beams.float :kind part :envelope ? ? ?
define  kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load
define  kit.beams.beam.socket :kind interface :offers face :on bottom :crosses load
connect kit.beams.beam.socket :to kit.hulls.hull.seat :as seat
connect kit.beams.float :to kit.beams.beam :as float-mount :on bottom :from top
require kit.beams.float :locked-to kit.hulls.hull :when sailing
limit   kit.external-envelope.width :at-most ? mm :when folded
";

/// The domain's report, whole: its tree, its click matched so far, the
/// requirement judged with no figure, each `?` each design's to give, no
/// boxes and no open question.
const KIT_REPORT: &str = "modules
  hulls  provides \"floats and carries the crew\"
    public   kit.seat, to beams
  beams  provides \"holds the float at its width\"
    public   kit.seat, to hulls
    private  kit.float-mount
tree
  kit  domain
    sailing  state
    folding  state
    folded  state
    hulls  module
      hull  part, envelope ? ? ?
        seat  interface, offers face, on its top at ? ?, crosses load
    beams  module
      beam  part, envelope ? ? ?
        socket  interface, offers face, on its bottom, crosses load
      float  part, envelope ? ? ?
connections
  fixed       kit.seat, kit.beams.beam.socket to kit.hulls.hull.seat: rigid in every state
              matched so far: face on face, 1 to 1, rigid, load crosses; open: the size of `kit.beams.beam.socket` is not said
  fixed       kit.float-mount, kit.beams.float to kit.beams.beam: rigid in every state, on its bottom from the top at 0 mm 0 mm
domain  outline: each design made from it gives its figures
sources  of 14 statements, 0 rest on the V&S, 0 hold something chosen, 14 say neither
requirements, sailing
  met               require kit.beams.float :locked-to kit.hulls.hull :when sailing: nothing between them is free to move in this state
each design gives it
  `kit.hulls.hull`: its envelope's length, width and height are `?`
  `kit.beams.beam`: its envelope's length, width and height are `?`
  `kit.beams.float`: its envelope's length, width and height are `?`
  `kit.hulls.hull.seat`: where it sits on its part's top is `?` along x and y (`:at`)
  `kit.external-envelope.width`: its bound is `?` when folded (`:at-most`)
open questions
  none
";

#[test]
fn a_domain_is_read_as_a_brief_and_reported_as_a_domain() {
    let r = checked(KIT);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r, None).unwrap();
    assert_eq!(report, KIT_REPORT, "{report}");
}

#[test]
fn a_domains_question_marks_are_not_open_questions_and_it_has_no_boxes() {
    let r = checked(KIT);
    let c = concept(&r);
    assert!(c.questions().is_empty(), "{:?}", c.questions());
    let report = printed(&r, None).unwrap();
    assert!(!report.contains("boxes,"), "{report}");
    assert!(!report.contains("not placed"), "{report}");
    assert!(!report.contains("envelope          "), "{report}");
    assert!(sheets(c).is_empty(), "a domain draws no sheet");
}

/// The same statements as a product: a design not yet sized, every `?` an
/// open question, as before, and now the limit's bound among them.
#[test]
fn the_same_statements_as_a_design_keep_every_question_mark_open() {
    let r = checked(&KIT.replacen(":kind domain", ":kind product", 1));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    let report = printed(&r, None).unwrap();
    assert!(report.contains("\ndesign  outline\n"), "{report}");
    assert!(report.contains("\nboxes, sailing\n"), "{report}");
    assert!(!report.contains("each design gives it"), "{report}");
    assert_eq!(
        c.questions(),
        [
            "`kit.hulls.hull`: its envelope's length, width and height are `?`",
            "`kit.beams.beam`: its envelope's length, width and height are `?`",
            "`kit.beams.float`: its envelope's length, width and height are `?`",
            "`kit.hulls.hull.seat`: where it sits on its part's top is `?` along x and y (`:at`)",
            "`kit.external-envelope.width`: its bound is `?` when folded (`:at-most`)",
        ]
    );
}

/// Item 5: a limit whose bound is `?` is an open question of a design, by
/// its measure, its state and its bound; one with a figure is not.
#[test]
fn a_limit_whose_bound_is_a_question_mark_is_an_open_question() {
    let base = "define boat :kind product
define boat.hull :kind part :envelope 1000 mm 400 mm 300 mm
";
    for (line, question) in [
        (
            "limit boat.external-envelope.length :at-most ?",
            Some("`boat.external-envelope.length`: its bound is `?` (`:at-most`)"),
        ),
        (
            "limit boat.external-envelope.width :at-least ? mm",
            Some("`boat.external-envelope.width`: its bound is `?` (`:at-least`)"),
        ),
        ("limit boat.external-envelope.width :at-most 500 mm", None),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        assert!(r.problems().is_empty(), "{line}: {:?}", problems(&r));
        let qs = concept(&r).questions();
        match question {
            Some(q) => assert_eq!(qs, [q], "{line}"),
            None => assert!(qs.is_empty(), "{line}: {qs:?}"),
        }
    }
}

/// `:kind domain` is the product's place: stated once, first, one name.
#[test]
fn a_domain_is_stated_in_the_products_place() {
    for (src, says) in [
        (
            "define kit :kind product\ndefine kit2 :kind domain\n",
            "the product is stated once, and it is `kit`",
        ),
        (
            "define kit.hull :kind domain\n",
            "the product is one name, not a path",
        ),
    ] {
        let r = checked(src);
        let all = problems(&r).join("\n");
        assert!(all.contains(says), "{src}: {all}");
    }
}
