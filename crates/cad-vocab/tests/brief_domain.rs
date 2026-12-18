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
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    brief::{
        concept::Concept,
        domain::{designs_made_from, designs_of, domain_delta, later_version, listed_with_designs},
        print::{Asking, delta, listed, printed, printed_beside, printed_beside_later},
        sheet::sheets,
    },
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
measures and limits
  kit.external-envelope.width  the box round every instance, across y
    at most ? mm when folded: each design gives it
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

// ---------------------------------------------------------------------------
// A design names its domain (slice 2; receipt cad-core-078, answers 3, 4, 6
// and 8): `:domain "<file>"` on its product line. It reads by its own lines
// alone; the domain is only compared against, by path under the root.
// ---------------------------------------------------------------------------

/// A design made from the kit that leaves the `beams` module out and adds a
/// module of its own, `rig`.
const BOAT: &str = "define  boat :kind product :domain \"../domains/kit_v1.cad\"
define  boat.sailing :kind state
define  boat.folding :kind state
define  boat.folded :kind state
define  boat.hulls :kind module :provides \"floats and carries the crew\"
define  boat.hulls.hull :kind part :envelope 6000 mm 1200 mm 800 mm
define  boat.hulls.hull.seat :kind interface :offers face :on top :at 0 mm 0 mm :crosses load
define  boat.rig :kind module :provides \"drives the hull by wind\"
define  boat.rig.mast :kind part :envelope 200 mm 200 mm 7000 mm
connect boat.rig.mast :to boat.hulls.hull :as mast-step :on top :from bottom
limit   boat.external-envelope.width :at-most 2500 mm :when folded
";

/// A design made from the kit, every kind kept and its figures given, that
/// departs on a movement: the float turns on its mount when folding.
const RAFT: &str = "define  raft :kind product :domain \"../domains/kit_v1.cad\"
define  raft.sailing :kind state
define  raft.folding :kind state
define  raft.folded :kind state
define  raft.hulls :kind module :provides \"floats and carries the crew\"
define  raft.hulls.hull :kind part :envelope 4000 mm 1000 mm 600 mm
define  raft.beams :kind module :provides \"holds the float at its width\"
define  raft.beams.beam :kind part :envelope 400 mm 2400 mm 200 mm
define  raft.beams.float :kind part :envelope 3000 mm 400 mm 400 mm
define  raft.hulls.hull.seat :kind interface :offers face :on top :at 0 mm 0 mm :crosses load
define  raft.beams.beam.socket :kind interface :offers face :on bottom :crosses load
connect raft.beams.beam.socket :to raft.hulls.hull.seat :as seat
connect raft.beams.float :to raft.beams.beam :as float-mount :on bottom :from top
connect raft.float-mount :allows turn :about y :when folding
require raft.beams.float :locked-to raft.hulls.hull :when sailing
limit   raft.external-envelope.width :at-most 2400 mm :when folded
";

/// The report's domain section: its line, and the lines under it.
fn section(report: &str) -> String {
    let start = report.find("\ndomain  ").expect("a domain section") + 1;
    let mut lines = report[start..].lines();
    let mut out = format!("{}\n", lines.next().unwrap());
    for l in lines.take_while(|l| l.starts_with("  ")) {
        out.push_str(l);
        out.push('\n');
    }
    out
}

#[test]
fn a_design_that_leaves_a_module_out_and_adds_its_own_is_reported_so() {
    let (r, kit) = (checked(BOAT), checked(KIT));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(concept(&r).domain(), Some("../domains/kit_v1.cad"));
    let report = printed_beside(&r, None, Some(&kit)).unwrap();
    assert_eq!(
        section(&report),
        "domain  kit (../domains/kit_v1.cad): 6 of its 12 kinds here, 6 left out, 3 this design's own, 0 depart
  left out   boat.beams, boat.beams.beam, boat.beams.beam.socket, boat.beams.float, boat.seat, boat.float-mount: the domain's; this design has none
  its own    boat.rig, boat.rig.mast, boat.mast-step
  limits and requirements: 1 of its 2 here, 1 left out, 0 this design's own
  left out   require boat.beams.float locked to boat.hulls.hull when sailing: the domain's; this design has none
",
        "{report}"
    );
    // after `sources`, and nothing else of the report is the domain's
    assert!(
        report.contains("say neither\ndomain  kit (../domains/kit_v1.cad): "),
        "{report}"
    );
}

#[test]
fn a_design_that_departs_on_a_movement_is_reported_with_both_values() {
    let (r, kit) = (checked(RAFT), checked(KIT));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed_beside(&r, None, Some(&kit)).unwrap();
    assert_eq!(
        section(&report),
        "domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs
  limits and requirements: 2 of its 2 here, 0 left out, 0 this design's own
  departs    raft.float-mount: the domain's is rigid when folding; here, turn about y when folding
",
        "{report}"
    );
}

/// The same design with `:domain` taken off: its report the same but for
/// that section; and where it stands does not change.
#[test]
fn a_design_reads_by_its_own_lines_alone() {
    let kit = checked(KIT);
    for design in [BOAT, RAFT] {
        let named = checked(design);
        let beside = printed_beside(&named, None, Some(&kit)).unwrap();
        let section = section(&beside);
        let bare = checked(&design.replacen(" :domain \"../domains/kit_v1.cad\"", "", 1));
        let alone = printed(&bare, None).unwrap();
        assert_eq!(beside.replacen(&section, "", 1), alone);
        // and printed alone, a design naming a domain has no section
        assert_eq!(printed(&named, None).unwrap(), alone);
    }
}

/// A design beside a domain that is its own copy: nothing departs.
#[test]
fn a_design_with_nothing_different_says_so() {
    let copy = KIT.replace("kit", "copy").replacen(
        ":kind domain",
        ":kind product :domain \"kit_v1.cad\"",
        1,
    );
    let (r, kit) = (checked(&copy), checked(KIT));
    let report = printed_beside(&r, None, Some(&kit)).unwrap();
    assert_eq!(
        section(&report),
        "domain  kit (kit_v1.cad): every kind here; nothing departs\n"
    );
}

/// Matched by path under the root and by nothing else: a part moved to
/// another module is left out where it was and its own where it is.
#[test]
fn matching_is_by_path_under_the_root_alone() {
    let moved = BOAT.replace("boat.rig.mast", "boat.hulls.mast");
    let r = checked(&moved);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed_beside(&r, None, Some(&checked(KIT))).unwrap();
    assert!(
        section(&report).contains("its own    boat.hulls.mast, boat.rig, boat.mast-step\n"),
        "{report}"
    );
}

/// `:domain` names a `.cad` file within the project that is a domain; it is
/// said on a design's product line only.
#[test]
fn a_domain_named_that_is_none_is_refused() {
    let kit = checked(KIT);
    // not read
    let r = checked(BOAT);
    let refused = printed_beside(&r, None, None).unwrap_err();
    assert!(
        refused.contains(
            "line 1  C0097 brief: line 1: `:domain \"../domains/kit_v1.cad\"`: it was not read"
        ),
        "{refused}"
    );
    // a design, not a domain
    let product = checked(&KIT.replacen(":kind domain", ":kind product", 1));
    let refused = printed_beside(&r, None, Some(&product)).unwrap_err();
    assert!(refused.contains("it is no domain"), "{refused}");
    // a domain refused
    let broken = checked("define kit :kind domain\ndefine kit.hull :kind part :off 0\n");
    let refused = printed_beside(&r, None, Some(&broken)).unwrap_err();
    assert!(refused.contains("it is refused"), "{refused}");
    for (src, says) in [
        (
            "define boat :kind product :domain \"../domains/kit.md\"\n",
            "`:domain`: a domain is a `.cad` file",
        ),
        (
            "define boat :kind product :domain \"/domains/kit.cad\"\n",
            "`:domain`: a domain's file is relative to the file that names it",
        ),
        (
            "define kit :kind domain :domain \"other.cad\"\n",
            "a domain is made from nothing",
        ),
        (
            "define boat :kind product\ndefine boat.hull :kind part :domain \"kit.cad\"\n",
            "`:domain` names the domain the design is made from, said on the product",
        ),
    ] {
        let all = problems(&checked(src)).join("\n");
        assert!(all.contains(says), "{src}: {all}");
    }
    let _ = kit;
}

/// Every brief that names no domain prints as before, beside a domain or
/// not: the frozen briefs, which name none, byte for byte. No file under
/// `briefs/` is read (cad-core-089): the owner's; the lathe's is its copy
/// beside the tests. The premise is checked of each brief here, not assumed.
#[test]
fn a_brief_naming_no_domain_is_printed_as_before() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let kit = checked(KIT);
    for file in [
        "crates/cad-vocab/tests/toolroom-lathe-brief.cad",
        "examples/proa/proa-brief.cad",
    ] {
        let src = std::fs::read_to_string(format!("{root}/{file}")).unwrap();
        let r = checked(&src);
        assert_eq!(concept(&r).domain(), None, "{file} names a domain");
        assert_eq!(
            printed_beside(&r, None, Some(&kit)),
            printed(&r, None),
            "{file}"
        );
    }
}

// ---------------------------------------------------------------------------
// What crosses a joint is a name, and the domain's to say (slice 3; ruled on
// cad-core-078, answer 9): `:crosses` takes any names; the match holds the
// two sides to the same names; a design using one its domain's interface
// does not departs.
// ---------------------------------------------------------------------------

/// The induction heater of answer 3, the coil's leads carrying coolant.
const HEATER: &str = "define  induction-heater :kind domain
define  induction-heater.heating :kind state
define  induction-heater.power :kind module :provides \"turns mains into high-frequency current\"
define  induction-heater.power.inverter :kind part :envelope ? ? ?
define  induction-heater.tank :kind module :provides \"resonates the current through the work coil\"
define  induction-heater.tank.capacitor-bank :kind part :envelope ? ? ?
define  induction-heater.tank.work-coil :kind part :envelope ? ? ?
define  induction-heater.power.inverter.tank-busbar :kind interface :offers bolt-pattern :on right :at ? ? :crosses power
define  induction-heater.tank.capacitor-bank.tank-busbar :kind interface :offers bolt-pattern :on left :crosses power
connect induction-heater.tank.capacitor-bank.tank-busbar :to induction-heater.power.inverter.tank-busbar :as tank-busbar
define  induction-heater.tank.capacitor-bank.coil-leads :kind interface :offers bolt-pattern :on top :crosses power coolant
define  induction-heater.tank.work-coil.leads :kind interface :offers bolt-pattern :on bottom :crosses power coolant
connect induction-heater.tank.work-coil.leads :to induction-heater.tank.capacitor-bank.coil-leads :as coil-leads
require induction-heater.tank.work-coil :clear-of induction-heater.power.inverter :by ? mm
require induction-heater.tank :needs trials :says \"the tank holds resonance at full power without the capacitors overheating\"
";

/// The line under a connection's: its two sides held to each other.
fn matched_line<'a>(report: &'a str, connection: &str) -> &'a str {
    let mut lines = report.lines();
    lines
        .by_ref()
        .find(|l| l.starts_with("  fixed") && l.contains(&format!(" {connection}, ")))
        .expect("the connection's line");
    lines.next().expect("its match").trim_start()
}

#[test]
fn what_crosses_a_joint_is_any_name_the_domain_says() {
    let r = checked(HEATER);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r, None).unwrap();
    assert!(
        report.contains(
            "leads  interface, offers bolt-pattern, on its bottom, crosses power and coolant\n"
        ),
        "{report}"
    );
    assert_eq!(
        matched_line(&report, "induction-heater.coil-leads"),
        "matched so far: bolt pattern on bolt pattern, 1 to 1, rigid, power and coolant cross; open: the size of `induction-heater.tank.work-coil.leads` is not said",
        "{report}"
    );
    assert_eq!(
        matched_line(&report, "induction-heater.tank-busbar"),
        "matched so far: bolt pattern on bolt pattern, 1 to 1, rigid, power crosses; open: the size of `induction-heater.tank.capacitor-bank.tank-busbar` is not said",
        "{report}"
    );
}

#[test]
fn two_sides_naming_different_crossings_do_not_match() {
    let src = HEATER.replacen(
        "work-coil.leads :kind interface :offers bolt-pattern :on bottom :crosses power coolant",
        "work-coil.leads :kind interface :offers bolt-pattern :on bottom :crosses power",
        1,
    );
    let r = checked(&src);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r, None).unwrap();
    let said = matched_line(&report, "induction-heater.coil-leads");
    assert!(
        said.starts_with("do not match: ") && said.contains(
                "power crosses `induction-heater.tank.work-coil.leads`, power and coolant cross `induction-heater.tank.capacitor-bank.coil-leads`"
            ),
        "{said}"
    );
}

#[test]
fn a_name_crossing_twice_or_none_is_refused_and_any_word_is_a_name() {
    let base = "define kit :kind product
define kit.hull :kind part
";
    for (line, says) in [
        (
            "define kit.hull.seat :kind interface :on top :crosses coolant coolant",
            Some("`coolant` is said twice in `:crosses`"),
        ),
        (
            "define kit.hull.seat :kind interface :on top :crosses",
            Some("`:crosses` names what crosses it, one name or more"),
        ),
        (
            "define kit.hull.seat :kind interface :on top :crosses signal data-bus",
            None,
        ),
    ] {
        let all = problems(&checked(&format!("{base}{line}\n"))).join("\n");
        match says {
            Some(s) => assert!(all.contains(s), "{line}: {all}"),
            None => assert!(all.is_empty(), "{line}: {all}"),
        }
    }
}

/// A design using a crossing its domain's interface does not: a departure,
/// on each side, with both values; its own two sides still match.
#[test]
fn a_design_using_a_crossing_its_domain_does_not_departs() {
    let design = HEATER
        .replace("induction-heater", "heater-1")
        .replacen(
            ":kind domain",
            ":kind product :domain \"../domains/induction-heater_v1.cad\"",
            1,
        )
        .replace(
            ":on right :at ? ? :crosses power",
            ":on right :at 0 mm 0 mm :crosses power signal",
        )
        .replace(":on left :crosses power", ":on left :crosses power signal");
    let (r, domain) = (checked(&design), checked(HEATER));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed_beside(&r, None, Some(&domain)).unwrap();
    assert_eq!(
        section(&report),
        "domain  induction-heater (../domains/induction-heater_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 2 depart
  limits and requirements: 2 of its 2 here, 0 left out, 0 this design's own
  departs    heater-1.power.inverter.tank-busbar: the domain's crosses power; here, power and signal
  departs    heater-1.tank.capacitor-bank.tank-busbar: the domain's crosses power; here, power and signal
",
        "{report}"
    );
    assert!(
        matched_line(&report, "heater-1.tank-busbar").contains("power and signal cross"),
        "{report}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-080, slice 1 (rulings on cad-core-079, open questions 1 to 4): a
// domain lists its measures and limits; the comparison takes in limits and
// requirements, as kinds are, departures counted by path; a requirement's
// `:by ?`; a drawn design bringing a domain in is refused.
// ---------------------------------------------------------------------------

/// The report's `measures and limits` section, whole.
fn measures(report: &str) -> String {
    let start = report.find("\nmeasures and limits\n").expect("the section") + 1;
    let mut lines = report[start..].lines();
    let mut out = format!("{}\n", lines.next().unwrap());
    for l in lines.take_while(|l| l.starts_with("  ")) {
        out.push_str(l);
        out.push('\n');
    }
    out
}

/// Item 1: each measure the domain defines or limits, each limit under it
/// with its bound or "each design gives it"; a measure with no limit says so.
#[test]
fn a_domain_lists_its_measures_and_limits() {
    let src = format!(
        "{KIT}define kit.float-span :from hull.lee-side :to float.outer-side
define kit.beam-depth :from beam.top-side :to beam.under-side
limit kit.float-span :at-least 1800 mm :when sailing
limit kit.float-span :at-most ? mm
"
    );
    let r = checked(&src);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r, None).unwrap();
    assert_eq!(
        measures(&report),
        "measures and limits
  kit.external-envelope.width  the box round every instance, across y
    at most ? mm when folded: each design gives it
  kit.float-span  from hull.lee-side to float.outer-side
    at least 1800 mm when sailing
    at most ? mm: each design gives it
  kit.beam-depth  from beam.top-side to beam.under-side
    no limit
",
        "{report}"
    );
    // a design's report has no such section: it is a domain's nouns
    let design = checked(&src.replacen(":kind domain", ":kind product", 1));
    assert!(
        !printed(&design, None)
            .unwrap()
            .contains("measures and limits")
    );
}

/// The kit with its limit's bound given, the domain a design departs from.
fn kit_bounded() -> String {
    KIT.replacen("width :at-most ? mm", "width :at-most 2500 mm", 1)
}

/// Item 2: a design that departs on a limit, adds a limit and a requirement
/// of its own, and departs twice at one path: each line shown, the count by
/// path. Its requirement in another state than the domain's is its own, the
/// domain's left out (cad-core-089).
#[test]
fn limits_and_requirements_are_compared_as_kinds_are() {
    let design =
        RAFT.replacen(
            "require raft.beams.float :locked-to raft.hulls.hull :when sailing",
            "require raft.beams.float :locked-to raft.hulls.hull :when folded",
            1,
        )
        .replacen(
            "width :at-most 2400 mm :when folded",
            "width :at-most 2600 mm :when folded",
            1,
        )
        .replacen(
            "socket :kind interface :offers face :on bottom :crosses load",
            "socket :kind interface :offers bore :on top :crosses load",
            1,
        ) + "limit raft.external-envelope.length :at-most 5000 mm
require raft.hulls.hull :needs trials :says \"it floats level with two aboard\"
";
    let r = checked(&design);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed_beside(&r, None, Some(&checked(&kit_bounded()))).unwrap();
    assert_eq!(
        section(&report),
        "domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 3 depart
  limits and requirements: 1 of its 2 here, 1 left out, 3 this design's own
  left out   require raft.beams.float locked to raft.hulls.hull when sailing: the domain's; this design has none
  its own    limit raft.external-envelope.length, require raft.beams.float locked to raft.hulls.hull when folded, require raft.hulls.hull
  departs    raft.beams.beam.socket: the domain's offers face; here, bore
  departs    raft.beams.beam.socket: the domain's sits on its part's bottom; here, its top
  departs    raft.float-mount: the domain's is rigid when folding; here, turn about y when folding
  departs    raft.external-envelope.width: the domain's is at most 2500 mm when folded; here, at most 2600 mm when folded
",
        "{report}"
    );
}

/// cad-core-091, slice 1 (rulings on cad-core-089, open question 1): a limit
/// is matched to its domain's by its measure and its state. A design's
/// further limit on the same measure in another state is its own, not a
/// departure; a limit moved to another state leaves the domain's out.
#[test]
fn a_limit_is_matched_by_its_measure_and_its_state() {
    let kit = checked(&kit_bounded());
    let further =
        format!("{RAFT}limit   raft.external-envelope.width :at-most 3000 mm :when sailing\n");
    let r = checked(&further);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed_beside(&r, None, Some(&kit)).unwrap();
    assert_eq!(
        section(&report),
        "domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 2 depart
  limits and requirements: 2 of its 2 here, 0 left out, 1 this design's own
  its own    limit raft.external-envelope.width when sailing
  departs    raft.float-mount: the domain's is rigid when folding; here, turn about y when folding
  departs    raft.external-envelope.width: the domain's is at most 2500 mm when folded; here, at most 2400 mm when folded
",
        "{report}"
    );
    let moved = RAFT.replacen(
        "width :at-most 2400 mm :when folded",
        "width :at-most 2400 mm :when folding",
        1,
    );
    let report = printed_beside(&checked(&moved), None, Some(&kit)).unwrap();
    assert_eq!(
        section(&report),
        "domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs
  limits and requirements: 1 of its 2 here, 1 left out, 1 this design's own
  left out   limit raft.external-envelope.width when folded: the domain's; this design has none
  its own    limit raft.external-envelope.width when folding
  departs    raft.float-mount: the domain's is rigid when folding; here, turn about y when folding
",
        "{report}"
    );
}

/// Item 2: the domain's `?` is the design's to give, in a limit's bound and
/// a requirement's gap alike: any figure there is not a departure; and two
/// requirements at one path are held each to its like, by condition and
/// state (cad-core-089).
#[test]
fn a_question_mark_in_a_domains_limit_or_requirement_is_the_designs_to_give() {
    let domain =
        format!("{KIT}require kit.beams.float :clear-of kit.hulls.hull :by ? mm :when folded\n");
    let design = format!(
        "{RAFT}require raft.beams.float :clear-of raft.hulls.hull :by 150 mm :when folded\n"
    );
    let r = checked(&design);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed_beside(&r, None, Some(&checked(&domain))).unwrap();
    assert_eq!(
        section(&report),
        "domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs
  limits and requirements: 3 of its 3 here, 0 left out, 0 this design's own
  departs    raft.float-mount: the domain's is rigid when folding; here, turn about y when folding
",
        "{report}"
    );
    // a design that keeps one of the two and not the other leaves it out
    let one = RAFT.to_owned();
    let report = printed_beside(&checked(&one), None, Some(&checked(&domain))).unwrap();
    assert!(
        section(&report).contains(
            "  left out   require raft.beams.float clear of raft.hulls.hull when folded: the domain's; this design has none\n"
        ),
        "{report}"
    );
}

/// A design that is its domain's copy, limits and requirements included:
/// nothing departs.
#[test]
fn a_copy_with_its_limits_and_requirements_departs_in_nothing() {
    let domain = kit_bounded();
    let copy = domain.replace("kit", "copy").replacen(
        ":kind domain",
        ":kind product :domain \"kit_v1.cad\"",
        1,
    );
    let report = printed_beside(&checked(&copy), None, Some(&checked(&domain))).unwrap();
    assert_eq!(
        section(&report),
        "domain  kit (kit_v1.cad): every kind here; nothing departs\n"
    );
}

/// Item 3: a requirement's `:by ?` is an open question in a design, by its
/// subject, what it keeps clear of and its state; "each design gives it" in
/// a domain.
#[test]
fn a_requirements_gap_written_question_mark_is_an_open_question_of_a_design() {
    let line = "require kit.beams.float :clear-of kit.hulls.hull :by ? mm :when folded\n";
    let q = "`kit.beams.float`: the gap it keeps clear of `kit.hulls.hull` by is `?` when folded (`:by`)";
    let domain = checked(&format!("{KIT}{line}"));
    assert!(domain.problems().is_empty(), "{:?}", problems(&domain));
    assert!(concept(&domain).questions().is_empty());
    let report = printed(&domain, None).unwrap();
    assert!(
        report.contains("each design gives it\n") && report.contains(&format!("  {q}\n")),
        "{report}"
    );
    let design = checked(&format!("{KIT}{line}").replacen(":kind domain", ":kind product", 1));
    assert!(
        concept(&design).questions().contains(&q.to_owned()),
        "{:?}",
        concept(&design).questions()
    );
    // a gap with a figure is no question
    let given = checked(
        &format!("{KIT}{}", line.replace("? mm", "150 mm")).replacen(
            ":kind domain",
            ":kind product",
            1,
        ),
    );
    assert!(
        !concept(&given)
            .questions()
            .iter()
            .any(|q| q.contains("(`:by`)")),
        "{:?}",
        concept(&given).questions()
    );
}

/// Item 4: a drawn design realises a design, not a domain: one that brings a
/// domain in with `brief` is refused at the line.
#[test]
fn a_drawn_design_that_brings_a_domain_in_is_refused() {
    let mut lex = Lexicon::base().expect("lexicon");
    lex.add_library("kit.cad", KIT);
    let r = check(
        "brief \"kit.cad\"\ntbd part :as body :envelope 10 mm 10 mm 10 mm\n",
        &lex,
    );
    let all = problems(&r).join("\n");
    assert!(
        all.contains(
            "C0097 brief \"kit.cad\": `kit` is a domain: a drawn design realises a design made from it, not the domain (`define <name> :kind product :domain \"…\"`) (line 1)"
        ),
        "{all}"
    );
    // a design made from the domain is brought in as any brief is
    let mut lex = Lexicon::base().expect("lexicon");
    lex.add_library("raft.cad", RAFT);
    let r = check(
        "brief \"raft.cad\"\ntbd part :as body :envelope 10 mm 10 mm 10 mm\n",
        &lex,
    );
    assert!(
        !problems(&r).join("\n").contains("is a domain"),
        "{:?}",
        problems(&r)
    );
}

// ---------------------------------------------------------------------------
// cad-core-080, slice 2 (receipt cad-core-078, answer 6 and slice S3): a
// domain's change. A design checked `against` another version of its domain
// is answered with the delta, statement by statement by verb and path:
// reads differently, gone, new, each with the design's statement at that
// path or "none here". A design whose domain has a later version beside it
// says so in one line.
// ---------------------------------------------------------------------------

/// The kit's second version: the float moved from the beams to the hulls, a
/// requirement added, the seat's movement changed.
const KIT_V2: &str = "define  kit :kind domain
define  kit.sailing :kind state
define  kit.folding :kind state
define  kit.folded :kind state
define  kit.hulls :kind module :provides \"floats and carries the crew\"
define  kit.hulls.hull :kind part :envelope ? ? ?
define  kit.beams :kind module :provides \"holds the float at its width\"
define  kit.beams.beam :kind part :envelope ? ? ?
define  kit.hulls.float :kind part :envelope ? ? ?
define  kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load :allows turn :about z
define  kit.beams.beam.socket :kind interface :offers face :on bottom :crosses load
connect kit.beams.beam.socket :to kit.hulls.hull.seat :as seat
connect kit.hulls.float :to kit.beams.beam :as float-mount :on bottom :from top
require kit.hulls.float :locked-to kit.hulls.hull :when sailing
limit   kit.external-envelope.width :at-most ? mm :when folded
require kit.hulls.hull :needs trials :says \"it floats level with two aboard\"
";

const V1: &str = "../domains/kit_v1.cad";
const V2: &str = "../domains/kit_v2.cad";
/// Where a design asked is, as the caller has it.
const DESIGN: &str = "designs/raft.cad";
/// The second version asked alone, as the caller has it.
const V2_ASKED: &str = "domains/kit_v2.cad";

fn against_v2(design: &str) -> String {
    domain_delta(
        &checked(design),
        DESIGN,
        &checked(KIT),
        &checked(KIT_V2),
        V2,
    )
    .unwrap()
}

#[test]
fn the_second_version_checks_by_itself() {
    let r = checked(KIT_V2);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
}

#[test]
fn a_design_against_a_later_version_of_its_domain_is_answered_with_the_delta() {
    // cad-core-097, S0: the later version by its file's name (v2, given) is
    // "is", the design's domain (v1) "was": a delta reads forward in time
    assert_eq!(
        against_v2(RAFT),
        "delta  ../domains/kit_v1.cad, the domain the design names, against ../domains/kit_v2.cad
statements  2 read differently, 2 gone, 3 new, 11 read the same
reads differently
  define hulls.hull.seat
    was   define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load
    is    define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load :allows turn :about z
    here  define raft.hulls.hull.seat :kind interface :offers face :on top :at 0 mm 0 mm :crosses load
  connect float-mount
    was   connect kit.beams.float :to kit.beams.beam :as float-mount :on bottom :from top
    is    connect kit.hulls.float :to kit.beams.beam :as float-mount :on bottom :from top
    here  connect raft.beams.float :to raft.beams.beam :as float-mount :on bottom :from top
    here  connect raft.float-mount :allows turn :about y :when folding
gone
  define beams.float
    was   define kit.beams.float :kind part :envelope ? ? ?
    here  define raft.beams.float :kind part :envelope 3000 mm 400 mm 400 mm
  require beams.float
    was   require kit.beams.float :locked-to kit.hulls.hull :when sailing
    here  require raft.beams.float :locked-to raft.hulls.hull :when sailing
new
  define hulls.float
    is    define kit.hulls.float :kind part :envelope ? ? ?
    here  none here
  require hulls.float
    is    require kit.hulls.float :locked-to kit.hulls.hull :when sailing
    here  none here
  require hulls.hull
    is    require kit.hulls.hull :needs trials :says \"it floats level with two aboard\"
    here  none here
reads the same
  11 statements: the design's at them stand
each is changed or said to stand; only then does the design name ../domains/kit_v2.cad
"
    );
}

/// The design that left the beams out: what is new of them (its domain's,
/// not the version given's) is none here.
#[test]
fn a_design_that_left_a_part_out_has_none_here_where_it_goes() {
    let delta = against_v2(BOAT);
    assert!(
        delta.contains("  define beams.float\n    was   define kit.beams.float :kind part :envelope ? ? ?\n    here  none here\n"),
        "{delta}"
    );
    assert!(
        delta.contains("  define hulls.hull.seat\n    was   define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load\n    is    define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load :allows turn :about z\n    here  define boat.hulls.hull.seat :kind interface :offers face :on top :at 0 mm 0 mm :crosses load\n"),
        "{delta}"
    );
}

/// A version with nothing changed: every statement reads the same.
#[test]
fn a_domain_against_itself_reads_the_same() {
    let delta = domain_delta(&checked(RAFT), DESIGN, &checked(KIT), &checked(KIT), V1).unwrap();
    assert!(
        delta.contains("statements  0 read differently, 0 gone, 0 new, 15 read the same\n"),
        "{delta}"
    );
}

#[test]
fn a_delta_needs_a_design_naming_a_domain_and_two_domains() {
    let bare = checked(&RAFT.replacen(" :domain \"../domains/kit_v1.cad\"", "", 1));
    let no = domain_delta(&bare, DESIGN, &checked(KIT), &checked(KIT_V2), V2).unwrap_err();
    assert_eq!(
        no,
        "no delta\n  `raft` names no domain (`:domain`): there is nothing to compare\n"
    );
    let product = checked(&KIT_V2.replacen(":kind domain", ":kind product", 1));
    let no = domain_delta(&checked(RAFT), DESIGN, &checked(KIT), &product, V2).unwrap_err();
    assert!(no.contains("`../domains/kit_v2.cad` is no domain"), "{no}");
}

// ---------------------------------------------------------------------------
// cad-core-096, A1 (finding 2 of the proa's domain v2): a domain is compared
// with another version of itself asked alone, the domain asked as it is and
// the version given as it was; asked through a design, the same way: the
// design's domain is "is", the version given "was".
// ---------------------------------------------------------------------------

/// The second version asked alone against the first: v2 as it is, v1 as it
/// was; no design, so no line of one and nothing for one to name.
#[test]
fn a_domain_asked_alone_is_compared_with_another_version_of_itself() {
    let delta = domain_delta(&checked(KIT_V2), V2_ASKED, &checked(""), &checked(KIT), V1).unwrap();
    assert_eq!(
        delta,
        "delta  `kit`, the domain asked, against ../domains/kit_v1.cad
statements  2 read differently, 2 gone, 3 new, 11 read the same
reads differently
  define hulls.hull.seat
    was   define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load
    is    define kit.hulls.hull.seat :kind interface :offers face :on top :at ? ? :crosses load :allows turn :about z
  connect float-mount
    was   connect kit.beams.float :to kit.beams.beam :as float-mount :on bottom :from top
    is    connect kit.hulls.float :to kit.beams.beam :as float-mount :on bottom :from top
gone
  define beams.float
    was   define kit.beams.float :kind part :envelope ? ? ?
  require beams.float
    was   require kit.beams.float :locked-to kit.hulls.hull :when sailing
new
  define hulls.float
    is    define kit.hulls.float :kind part :envelope ? ? ?
  require hulls.float
    is    require kit.hulls.float :locked-to kit.hulls.hull :when sailing
  require hulls.hull
    is    require kit.hulls.hull :needs trials :says \"it floats level with two aboard\"
"
    );
    // the version given must be a domain and check, as through a design
    let product = checked(&KIT.replacen(":kind domain", ":kind product", 1));
    let no = domain_delta(&checked(KIT_V2), V2_ASKED, &checked(""), &product, V1).unwrap_err();
    assert!(no.contains("`../domains/kit_v1.cad` is no domain"), "{no}");
}

/// The raft made from the second version, asked against the first: its
/// domain as it is, the version given as it was, as the domain alone reads;
/// the design is not told to name the earlier version.
#[test]
fn through_a_design_its_domain_is_as_it_is_and_the_version_given_as_it_was() {
    let raft = RAFT.replacen("kit_v1.cad", "kit_v2.cad", 1);
    let through =
        domain_delta(&checked(&raft), DESIGN, &checked(KIT_V2), &checked(KIT), V1).unwrap();
    let alone = domain_delta(&checked(KIT_V2), V2_ASKED, &checked(""), &checked(KIT), V1).unwrap();
    let body = |d: &str| -> String {
        d.lines()
            .skip(1)
            .filter(|l| {
                !l.starts_with("    here")
                    && !l.starts_with("reads the same")
                    && !l.starts_with("  11 statements")
            })
            .map(|l| format!("{l}\n"))
            .collect()
    };
    assert_eq!(body(&through), body(&alone), "{through}");
    assert!(
        through.starts_with("delta  ../domains/kit_v2.cad, the domain the design names, against ../domains/kit_v1.cad\n"),
        "{through}"
    );
    assert!(
        through.contains("  define hulls.float\n    is    define kit.hulls.float :kind part :envelope ? ? ?\n    here  none here\n"),
        "{through}"
    );
    assert!(
        !through.contains("only then does the design name"),
        "{through}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-097, S0 (rulings on cad-core-096, question 2): in a delta the
// later version by its file's name is "is" and the earlier "was", whichever
// is asked against which.
// ---------------------------------------------------------------------------

/// The first version asked alone against the second reads as the second
/// asked against the first: forward in time, v2 "is", v1 "was".
#[test]
fn a_domain_asked_against_a_later_version_reads_forward_in_time() {
    let forward =
        domain_delta(&checked(KIT_V2), V2_ASKED, &checked(""), &checked(KIT), V1).unwrap();
    let backward = domain_delta(
        &checked(KIT),
        "domains/kit_v1.cad",
        &checked(""),
        &checked(KIT_V2),
        V2,
    )
    .unwrap();
    let body = |d: &str| -> String { d.lines().skip(1).map(|l| format!("{l}\n")).collect() };
    assert_eq!(body(&backward), body(&forward), "{backward}");
    assert!(
        backward.starts_with("delta  `kit`, the domain asked, against ../domains/kit_v2.cad\n"),
        "{backward}"
    );
}

/// Through a design, the same: the design on v1 asked against v2 and the
/// design on v2 asked against v1 give one body.
#[test]
fn through_a_design_the_later_version_is_as_it_is_whichever_is_asked() {
    let on_v2 = RAFT.replacen("kit_v1.cad", "kit_v2.cad", 1);
    let up = domain_delta(&checked(RAFT), DESIGN, &checked(KIT), &checked(KIT_V2), V2).unwrap();
    let down = domain_delta(
        &checked(&on_v2),
        DESIGN,
        &checked(KIT_V2),
        &checked(KIT),
        V1,
    )
    .unwrap();
    let body = |d: &str| -> String {
        d.lines()
            .skip(1)
            .filter(|l| !l.starts_with("    here") && !l.starts_with("each is changed"))
            .map(|l| format!("{l}\n"))
            .collect()
    };
    assert_eq!(body(&up), body(&down), "{up}");
    assert!(
        up.contains("  connect float-mount\n    was   connect kit.beams.float :to kit.beams.beam :as float-mount :on bottom :from top\n    is    connect kit.hulls.float :to kit.beams.beam :as float-mount :on bottom :from top\n"),
        "{up}"
    );
}

/// The later version beside the domain a design names, by the version in
/// its file's name; none where there is none later.
#[test]
fn a_later_version_is_found_by_the_files_name() {
    let beside: Vec<String> = [
        "kit_v1.cad",
        "kit_v2.cad",
        "kit_v10.cad",
        "other_v3.cad",
        "kit.cad",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(
        later_version(V1, &beside).as_deref(),
        Some("../domains/kit_v10.cad")
    );
    assert_eq!(later_version("../domains/kit_v10.cad", &beside), None);
    assert_eq!(later_version("../domains/kit.cad", &beside), None);
}

#[test]
fn a_design_whose_domain_has_a_later_version_says_so_in_one_line() {
    let r = checked(RAFT);
    let report = printed_beside_later(&r, None, Some(&checked(KIT)), Some(V2)).unwrap();
    assert!(
        section(&report).starts_with(
            "domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs
  a later version of its domain is beside it: ../domains/kit_v2.cad
"
        ),
        "{report}"
    );
    // and with none later, as printed_beside gives it
    assert_eq!(
        printed_beside_later(&r, None, Some(&checked(KIT)), None),
        printed_beside(&r, None, Some(&checked(KIT)))
    );
}

// ---------------------------------------------------------------------------
// cad-core-080, slice 3 (receipt cad-core-078, answer 5 and slice S4;
// rulings on it, open question 2): one V&S for the product, a generic
// section the domain rests on and a section for each design. A design's
// product line takes `:rests-on "<sections>"`, read as on a module: its own
// part of the V&S. A product with no domain, and a domain, keep the refusal.
// Reported, never refused: a statement of the domain that rests on a
// section this design names as its own.
// ---------------------------------------------------------------------------

/// The kit's V&S: the generic section, then the raft's and the boat's.
const KIT_VS: &str = "# The kit: vision and scope

## 1. The kit

What every design of the kit holds.

### 1.1 Limits

Folded, it goes on a trailer.

## 2. The raft

### 2.1 Its sizes

## 3. The boat

### 3.1 Its rig
";

/// The kit resting on its V&S: its modules and limit on the generic section,
/// and the float, by a slip, on the raft's own sizes.
fn kit_on_its_vs() -> String {
    KIT.replacen(
        "define  kit :kind domain",
        "define  kit :kind domain :vision-and-scope \"kit-vs.md\"",
        1,
    )
    .replacen(
        "carries the crew\"",
        "carries the crew\" :rests-on \"1\"",
        1,
    )
    .replacen(
        "define  kit.beams.float :kind part :envelope ? ? ?",
        "define  kit.beams.float :kind part :envelope ? ? ? :rests-on \"2.1\"",
        1,
    )
    .replacen(
        "width :at-most ? mm :when folded",
        "width :at-most ? mm :when folded :rests-on \"1.1\"",
        1,
    )
}

/// A design made from the kit, resting on its V&S, its own part `own`.
fn on_its_own(design: &str, own: &str) -> String {
    design.replacen(
        ":domain \"../domains/kit_v1.cad\"",
        &format!(
            ":domain \"../domains/kit_v1.cad\" :vision-and-scope \"kit-vs.md\" :rests-on \"{own}\""
        ),
        1,
    )
}

#[test]
fn a_designs_product_line_takes_its_own_part_of_the_vs() {
    let kit = checked(&kit_on_its_vs());
    assert!(kit.problems().is_empty(), "{:?}", problems(&kit));
    for (design, own) in [(RAFT, "2"), (BOAT, "3")] {
        let r = checked(&on_its_own(design, own));
        assert!(r.problems().is_empty(), "{:?}", problems(&r));
        let report = printed_beside(&r, Some(KIT_VS), Some(&kit)).unwrap();
        assert!(
            report.contains(&format!(
                "say neither\nits own part of the V&S  {own}: each statement naming no section rests on it\ndomain  kit"
            )),
            "{report}"
        );
        assert!(report.contains("open questions\n  none\n"), "{report}");
    }
}

/// A product with no domain, and a domain, rest on nothing: the refusal
/// stands.
#[test]
fn a_product_with_no_domain_and_a_domain_keep_the_refusal() {
    for src in [
        "define boat :kind product :rests-on \"3\"\n",
        "define kit :kind domain :rests-on \"1\"\n",
        "define boat :kind product :domain \"kit_v1.cad\" :chosen \"the boat\"\n",
    ] {
        let all = problems(&checked(src)).join("\n");
        assert!(
            all.contains(
                "the product rests on nothing: it is its V&S; its statements say what they rest on"
            ),
            "{src}: {all}"
        );
    }
}

/// The domain's statement resting on the raft's own section: reported in
/// the raft's report, never refused; the boat's names no such section.
#[test]
fn a_domain_statement_resting_on_a_designs_own_section_is_reported() {
    let kit = checked(&kit_on_its_vs());
    let raft = checked(&on_its_own(RAFT, "2"));
    let report = printed_beside(&raft, Some(KIT_VS), Some(&kit)).unwrap();
    assert!(
        section(&report).contains(
            "  on its own  line 9 of the domain rests on 2.1, this design's own part of the V&S (2): define kit.beams.float :kind part :envelope ? ? ?\n"
        ),
        "{report}"
    );
    let boat = checked(&on_its_own(BOAT, "3"));
    let report = printed_beside(&boat, Some(KIT_VS), Some(&kit)).unwrap();
    assert!(!report.contains("on its own"), "{report}");
}

/// A section the design names as its own that its V&S does not have is an
/// open question, as any section rested on is.
#[test]
fn an_own_section_the_vs_lacks_is_an_open_question() {
    let r = checked(&on_its_own(RAFT, "9"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed(&r, Some(KIT_VS)).unwrap();
    assert!(
        report.contains("open questions\n  `9` is no numbered heading of `kit-vs.md` (line 1)\n"),
        "{report}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-081, slice 1 (rulings on cad-core-080, open questions 1 to 4): a
// design's statements count as resting on its own part of the V&S in
// `sources`, as what lies under a module rests on its capability;
// `--rests-on <section>` names the design whose own part the section is; the
// delta's closing line gives the path as the design would write it; and a
// design's statement resting on another design's own section is reported
// where the other designs are in hand, the domain's designs listed.
// ---------------------------------------------------------------------------

#[test]
fn a_designs_statements_count_as_resting_on_its_own_part() {
    let r = checked(&on_its_own(RAFT, "2"));
    let report = printed(&r, Some(KIT_VS)).unwrap();
    assert!(
        report.contains(
            "sources  of 15 statements, 15 rest on the V&S, 0 hold something chosen, 0 say neither
its own part of the V&S  2: each statement naming no section rests on it
"
        ),
        "{report}"
    );
    // and none rests on nothing
    assert_eq!(
        listed(&r, &Asking::Nothing).unwrap(),
        "resting on nothing\n  none\n"
    );
    // a design with no own part reads as before
    let report = printed(&checked(RAFT), None).unwrap();
    assert!(
        report.contains(
            "sources  of 15 statements, 0 rest on the V&S, 0 hold something chosen, 15 say neither\ndomain  "
        ) || report.contains(
            "sources  of 15 statements, 0 rest on the V&S, 0 hold something chosen, 15 say neither\n"
        ),
        "{report}"
    );
    assert!(!report.contains("its own part"), "{report}");
}

#[test]
fn rests_on_a_designs_own_section_names_the_design() {
    let r = checked(&on_its_own(RAFT, "2"));
    for section in ["2", "2.1"] {
        let list = listed(&r, &Asking::RestsOn(section.to_owned())).unwrap();
        assert!(
            list.ends_with(
                "whose own part  raft: its product's line (line 1) names 2 as its own (:rests-on); each statement naming no section rests on it\n"
            ),
            "{section}: {list}"
        );
    }
    // a generic section is no design's own
    let list = listed(&r, &Asking::RestsOn("1".to_owned())).unwrap();
    assert!(!list.contains("whose own part"), "{list}");
}

#[test]
fn the_deltas_closing_line_gives_the_path_from_the_designs_file() {
    let delta = domain_delta(
        &checked(RAFT),
        DESIGN,
        &checked(KIT),
        &checked(KIT_V2),
        "domains/kit_v2.cad",
    )
    .unwrap();
    assert!(
        delta.starts_with(
            "delta  ../domains/kit_v1.cad, the domain the design names, against domains/kit_v2.cad\n"
        ),
        "{delta}"
    );
    assert!(
        delta.ends_with(
            "each is changed or said to stand; only then does the design name ../domains/kit_v2.cad\n"
        ),
        "{delta}"
    );
}

/// The boat, its own part §3, its mast resting by a slip on the raft's §2.1.
fn boat_on_the_rafts_section() -> String {
    on_its_own(BOAT, "3").replacen(
        "define  boat.rig.mast :kind part :envelope 200 mm 200 mm 7000 mm",
        "define  boat.rig.mast :kind part :envelope 200 mm 200 mm 7000 mm :rests-on \"2.1\"",
        1,
    )
}

#[test]
fn a_designs_statement_resting_on_another_designs_own_section_is_reported() {
    let kit = checked(&kit_on_its_vs());
    let (boat, raft) = (
        checked(&boat_on_the_rafts_section()),
        checked(&on_its_own(RAFT, "2")),
    );
    assert!(boat.problems().is_empty(), "{:?}", problems(&boat));
    assert_eq!(
        designs_of(&[
            ("briefs/boat.cad", &boat, Some(&kit)),
            ("briefs/raft.cad", &raft, Some(&kit)),
        ], &[]),
        "designs  2 made from it in the project
  boat  briefs/boat.cad, on ../domains/kit_v1.cad: outline; 7 left out, 3 its own, 0 depart
    on another's  line 9 rests on 2.1, raft's own part of the V&S (2): define boat.rig.mast :kind part :envelope 200 mm 200 mm 7000 mm
  raft  briefs/raft.cad, on ../domains/kit_v1.cad: outline; 0 left out, 0 its own, 1 departs
"
    );
}

#[test]
fn two_designs_of_one_root_name_are_both_listed_and_neither_chosen() {
    let kit = checked(KIT);
    let raft = checked(RAFT);
    let list = designs_of(
        &[
            ("briefs/raft-again.cad", &raft, Some(&kit)),
            ("briefs/raft.cad", &raft, Some(&kit)),
        ],
        &[],
    );
    assert!(
        list.starts_with("designs  2 made from it in the project\n  raft  briefs/raft-again.cad, "),
        "{list}"
    );
    assert!(list.contains("\n  raft  briefs/raft.cad, "), "{list}");
    assert!(
        list.ends_with(
            "ambiguous  raft: briefs/raft-again.cad and briefs/raft.cad name the same root; neither is chosen\n"
        ),
        "{list}"
    );
    assert_eq!(
        designs_of(&[], &[]),
        "designs  none made from it in the project\n"
    );
}

#[test]
fn a_design_refused_or_whose_domain_is_not_read_is_listed_so() {
    let raft = checked(RAFT);
    let refused = checked(&RAFT.replacen(
        ":kind part :envelope 4000",
        ":kind nonesuch :envelope 4000",
        1,
    ));
    let list = designs_of(
        &[
            ("briefs/a.cad", &raft, None),
            ("briefs/b.cad", &refused, Some(&checked(KIT))),
        ],
        &[],
    );
    assert_eq!(
        list,
        "designs  2 made from it in the project
  raft  briefs/a.cad, on ../domains/kit_v1.cad: outline; its domain is not read
  raft  briefs/b.cad, on ../domains/kit_v1.cad: refused: check it by itself
ambiguous  raft: briefs/a.cad and briefs/b.cad name the same root; neither is chosen
"
    );
}

/// A design naming an older version of its domain than the latest beside
/// it is marked, with the latest as it would name it (cad-core-085; rulings
/// on cad-core-081, open question 1); one naming the latest is not.
#[test]
fn a_design_naming_an_older_version_is_marked_in_the_list() {
    let (kit, raft) = (checked(KIT), checked(RAFT));
    let raft_b = checked(&RAFT.replace("kit_v1.cad", "kit_v2.cad"));
    let beside: Vec<String> = ["kit_v1.cad", "kit_v2.cad"].map(str::to_owned).to_vec();
    let list = designs_of(
        &[
            ("briefs/raft.cad", &raft, Some(&kit)),
            ("briefs/raft-b.cad", &raft_b, None),
        ],
        &beside,
    );
    assert!(
        list.contains(
            "  raft  briefs/raft.cad, on ../domains/kit_v1.cad: outline; 0 left out, 0 its own, 1 departs\n    older  it names an older version of its domain; the latest is ../domains/kit_v2.cad\n  raft  briefs/raft-b.cad, "
        ),
        "{list}"
    );
    assert_eq!(list.matches("    older  ").count(), 1, "{list}");
}

// ---------------------------------------------------------------------------
// cad-core-085, slice 3 (rulings on cad-core-081, open questions 4 and 5):
// `--rests-on <section>` asked of a domain names the designs whose own part
// of the V&S that section is; the V&S delta counts a design's statements
// naming no section as resting on its own part, as `sources` does.
// ---------------------------------------------------------------------------

#[test]
fn rests_on_asked_of_a_domain_names_the_designs_whose_own_part_it_is() {
    let kit = checked(&kit_on_its_vs());
    let (raft, boat) = (
        checked(&on_its_own(RAFT, "2")),
        checked(&on_its_own(BOAT, "3")),
    );
    let designs = [("briefs/raft.cad", &raft), ("briefs/boat.cad", &boat)];
    let asked = |s: &str| {
        let asking = Asking::RestsOn(s.to_owned());
        (
            listed(&kit, &asking).unwrap(),
            listed_with_designs(&kit, &asking, &designs).unwrap(),
        )
    };
    for (section, design) in [
        (
            "2",
            "raft  briefs/raft.cad: its product's line (line 1) names 2",
        ),
        (
            "2.1",
            "raft  briefs/raft.cad: its product's line (line 1) names 2",
        ),
        (
            "3",
            "boat  briefs/boat.cad: its product's line (line 1) names 3",
        ),
    ] {
        let (alone, with) = asked(section);
        assert_eq!(
            with,
            format!(
                "{alone}whose own part  {design} as its own (:rests-on); each statement naming no section rests on it\n"
            ),
            "{section}"
        );
    }
    // a generic section is no design's own: the list as before
    let (alone, with) = asked("1");
    assert_eq!(with, alone);
    // asked of a design, or asked anything else, the list as `listed` gives it
    let asking = Asking::RestsOn("2".to_owned());
    assert_eq!(
        listed_with_designs(&raft, &asking, &designs),
        listed(&raft, &asking)
    );
    assert_eq!(
        listed_with_designs(&kit, &Asking::Nothing, &designs),
        listed(&kit, &Asking::Nothing)
    );
}

#[test]
fn the_vs_delta_counts_a_designs_statements_as_resting_on_its_own_part() {
    // the raft's own part 2; its limit rests on 1.1 by name
    let raft = checked(&on_its_own(RAFT, "2").replacen(
        ":at-most 2400 mm :when folded",
        ":at-most 2400 mm :when folded :rests-on \"1.1\"",
        1,
    ));
    assert!(raft.problems().is_empty(), "{:?}", problems(&raft));
    let report = printed(&raft, Some(KIT_VS)).unwrap();
    assert!(
        report.contains("sources  of 15 statements, 15 rest on the V&S,"),
        "{report}"
    );
    let later = KIT_VS.replace("### 2.1 Its sizes\n", "### 2.1 Its sizes\n\nFour metres.\n");
    let d = delta(&raft, KIT_VS, &later, "kit-vs-2.md")
        .unwrap()
        .printed(None, false);
    println!("{d}");
    for said in [
        "  1  The kit: the same, 1 statement rests on it\n",
        "  1.1  Limits: the same, 1 statement rests on it\n",
        "  2  The raft: the same, 14 statements rest on it\n",
        "  2.1  Its sizes: reads differently, 0 statements rest on it\n",
        "  3  The boat: the same, 0 statements rest on it\n",
    ] {
        assert!(d.contains(said), "{said}\n---\n{d}");
    }
    // a design with no own part counts as before
    let bare = checked(&RAFT.replacen(
        ":domain \"../domains/kit_v1.cad\"",
        ":domain \"../domains/kit_v1.cad\" :vision-and-scope \"kit-vs.md\"",
        1,
    ));
    let d = delta(&bare, KIT_VS, &later, "kit-vs-2.md")
        .unwrap()
        .printed(None, false);
    assert!(
        d.contains("  2  The raft: the same, 0 statements rest on it\n"),
        "{d}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-089, item 1 (the dispatch's finding 1): a requirement is matched
// to its domain's by its verb, its path, its condition and its state; a
// design's further requirement of the same thing in another state or under
// another condition is the design's own, not a departure.
// ---------------------------------------------------------------------------

/// The kit requires the float locked to the hull when sailing; the raft
/// keeps that and adds that the float is clear of the hull when folded: its
/// own, said with its condition and state; nothing departs but the movement.
#[test]
fn a_further_requirement_in_another_state_is_the_designs_own() {
    let design = format!(
        "{RAFT}require raft.beams.float :clear-of raft.hulls.hull :by 150 mm :when folded\n"
    );
    let r = checked(&design);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let report = printed_beside(&r, None, Some(&checked(KIT))).unwrap();
    assert_eq!(
        section(&report),
        "domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs
  limits and requirements: 2 of its 2 here, 0 left out, 1 this design's own
  its own    require raft.beams.float clear of raft.hulls.hull when folded
  departs    raft.float-mount: the domain's is rigid when folding; here, turn about y when folding
",
        "{report}"
    );
}

/// The same requirement in another state only: the domain's is left out and
/// the design's is its own; and under another condition in the same state,
/// the same.
#[test]
fn a_requirement_in_another_state_or_condition_is_not_the_domains() {
    let kit = checked(KIT);
    for (now, own) in [
        (
            "require raft.beams.float :locked-to raft.hulls.hull :when folded",
            "require raft.beams.float locked to raft.hulls.hull when folded",
        ),
        (
            "require raft.beams.float :bears-on raft.hulls.hull :when sailing",
            "require raft.beams.float bears on raft.hulls.hull when sailing",
        ),
    ] {
        let design = RAFT.replacen(
            "require raft.beams.float :locked-to raft.hulls.hull :when sailing",
            now,
            1,
        );
        let r = checked(&design);
        assert!(r.problems().is_empty(), "{now}: {:?}", problems(&r));
        let report = printed_beside(&r, None, Some(&kit)).unwrap();
        assert_eq!(
            section(&report),
            format!(
                "domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs
  limits and requirements: 1 of its 2 here, 1 left out, 1 this design's own
  left out   require raft.beams.float locked to raft.hulls.hull when sailing: the domain's; this design has none
  its own    {own}
  departs    raft.float-mount: the domain's is rigid when folding; here, turn about y when folding
"
            ),
            "{report}"
        );
    }
}

// ---------------------------------------------------------------------------
// cad-core-089, item 3: no test reads a file under briefs/ or domains/; those
// are the owner's and the app's. A test that needs such a brief keeps its own
// copy beside the tests.
// ---------------------------------------------------------------------------

/// No test's code names a file under the repository's `briefs/` or
/// `domains/` (comments aside): the directories' names are listed, never a
/// file in them opened.
#[test]
fn no_test_names_a_file_under_briefs_or_domains() {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let mut owners: Vec<String> = Vec::new();
    for dir in ["briefs", "domains"] {
        for e in std::fs::read_dir(root.join(dir))
            .into_iter()
            .flatten()
            .flatten()
        {
            owners.push(format!("{dir}/{}", e.file_name().to_string_lossy()));
        }
    }
    let mut hits = Vec::new();
    for c in std::fs::read_dir(root.join("crates")).unwrap().flatten() {
        let mut stack = vec![c.path().join("tests")];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                if p.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&p).unwrap();
                for (n, line) in text.lines().enumerate() {
                    if line.trim_start().starts_with("//") {
                        continue;
                    }
                    if let Some(o) = owners.iter().find(|o| line.contains(o.as_str())) {
                        hits.push(format!("{}:{}: {o}", p.display(), n + 1));
                    }
                }
            }
        }
    }
    assert!(
        hits.is_empty(),
        "a test names the owner's file:\n{}",
        hits.join("\n")
    );
}

// ---------------------------------------------------------------------------
// cad-core-089, item 4: the scan for a domain's designs, one implementation,
// used by the server's `domain` and `check` and by the check-brief example.
// ---------------------------------------------------------------------------

/// The designs made from a domain in a scratch project: each `.cad` file
/// whose product line names it or a version of it beside it, by its path
/// from the root, in that order, each with the version it names checked;
/// hidden directories and `target/` left out, another domain's designs and a
/// brief naming none not listed. The scan reads; it writes nothing.
#[test]
fn the_scan_for_a_domains_designs_finds_each_by_its_product_line() {
    let root = std::env::temp_dir().join(format!("cad-vocab-scan-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for d in [
        ".git",
        "domains",
        "briefs",
        "sub/deeper",
        ".hidden",
        "target",
    ] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    let v2 = KIT.replacen("require kit.beams.float", "require kit.beams.beam", 1);
    let on = |text: &str, from: &str| text.replacen("../domains/kit_v1.cad", from, 1);
    for (file, text) in [
        ("domains/kit_v1.cad", KIT.to_owned()),
        ("domains/kit_v2.cad", v2),
        ("domains/other_v1.cad", KIT.replace("kit", "other")),
        ("briefs/raft.cad", RAFT.to_owned()),
        ("briefs/boat.cad", on(BOAT, "../domains/kit_v2.cad")),
        ("briefs/skiff.cad", on(RAFT, "../domains/other_v1.cad")),
        (
            "briefs/plain.cad",
            RAFT.replacen(" :domain \"../domains/kit_v1.cad\"", "", 1),
        ),
        ("sub/deeper/far.cad", on(RAFT, "../../domains/kit_v1.cad")),
        (".hidden/raft.cad", on(RAFT, "../domains/kit_v1.cad")),
        ("target/raft.cad", on(RAFT, "../domains/kit_v1.cad")),
    ] {
        std::fs::write(root.join(file), text).unwrap();
    }
    let lexicon = Lexicon::base().unwrap();
    let found = designs_made_from(&root.join("domains/kit_v1.cad"), &root, &lexicon);
    let said: Vec<(&str, &str, Option<&str>)> = found
        .iter()
        .map(|(f, r, d)| {
            (
                f.as_str(),
                concept(r).domain().unwrap(),
                d.as_ref()
                    .and_then(|d| d.concept())
                    .map(|c| c.domain().unwrap_or("its own domain")),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            (
                "briefs/boat.cad",
                "../domains/kit_v2.cad",
                Some("its own domain")
            ),
            (
                "briefs/raft.cad",
                "../domains/kit_v1.cad",
                Some("its own domain")
            ),
            (
                "sub/deeper/far.cad",
                "../../domains/kit_v1.cad",
                Some("its own domain")
            ),
        ]
    );
    // the version each names, checked: the boat's is v2
    let boat = found[0].2.as_ref().unwrap();
    assert!(
        printed(boat, None)
            .unwrap()
            .contains("require kit.beams.beam"),
        "{:?}",
        printed(boat, None)
    );
    // a domain not there: none
    assert!(designs_made_from(&root.join("domains/none_v1.cad"), &root, &lexicon).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------------
// cad-core-089, item 5 (rulings on cad-core-085, open question 1): the
// `--in-full` list of what is gone includes a design's unsectioned
// statements when the section that is its own part is gone.
// ---------------------------------------------------------------------------

/// The raft's own part is 2; its limit rests on 1.1 by name. A version of
/// the V&S with 2 gone leaves each statement naming no section resting on
/// nothing that exists, listed under 2 by its line; the limit is not, and
/// 2.1, which is not its own part, lists none.
#[test]
fn the_in_full_delta_lists_a_designs_unsectioned_statements_when_its_own_part_is_gone() {
    let raft = checked(&on_its_own(RAFT, "2").replacen(
        ":at-most 2400 mm :when folded",
        ":at-most 2400 mm :when folded :rests-on \"1.1\"",
        1,
    ));
    assert!(raft.problems().is_empty(), "{:?}", problems(&raft));
    let without = KIT_VS.replace("## 2. The raft\n\n### 2.1 Its sizes\n\n", "");
    let d = delta(&raft, KIT_VS, &without, "kit-vs-2.md")
        .unwrap()
        .printed(None, true);
    let gone = d
        .split_once("gone\n")
        .map(|(_, g)| g.split_once("reads the same\n").map_or(g, |(g, _)| g))
        .unwrap_or_else(|| panic!("{d}"));
    println!("{gone}");
    let two = gone
        .split_once("  2.1  Its sizes\n")
        .map(|(a, _)| a)
        .unwrap_or_else(|| panic!("{gone}"));
    assert!(
        two.starts_with("  2  The raft\n    left resting on nothing that exists\n      line 2  define raft.sailing :kind state\n"),
        "{two}"
    );
    assert!(
        two.ends_with(
            "      line 15  require raft.beams.float :locked-to raft.hulls.hull :when sailing\n"
        ),
        "{two}"
    );
    assert_eq!(two.matches("\n      line ").count(), 14, "{two}");
    assert!(!two.contains("limit"), "{two}");
    assert!(
        gone.ends_with("  2.1  Its sizes\n    left resting on nothing that exists\n      none\n"),
        "{gone}"
    );
    // a design with no own part: as before, none under 2
    let bare = checked(&RAFT.replacen(
        ":domain \"../domains/kit_v1.cad\"",
        ":domain \"../domains/kit_v1.cad\" :vision-and-scope \"kit-vs.md\"",
        1,
    ));
    let d = delta(&bare, KIT_VS, &without, "kit-vs-2.md")
        .unwrap()
        .printed(None, true);
    assert!(
        d.contains("  2  The raft\n    left resting on nothing that exists\n      none\n"),
        "{d}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-111 S2: the comparison reads freedoms (rulings on cad-core-110,
// question 1)
// ---------------------------------------------------------------------------

/// The kit with its float's mount stated as a hinge: a joint leaving one
/// freedom, a turn about the beam's width.
fn hinged_kit() -> String {
    KIT.replace(
        "connect kit.beams.float :to kit.beams.beam :as float-mount :on bottom :from top\n",
        "connect kit.beams.float :to kit.beams.beam :as float-mount :freedoms 1 :on bottom :from top\ndefine  kit.float-mount.turn :kind freedom :about width\n",
    )
}

/// The raft, its float's mount written as the domain's: `mount` the line
/// that makes it and the lines after, in place of the old word.
fn raft_with(mount: &str) -> String {
    RAFT.replace(
        "connect raft.beams.float :to raft.beams.beam :as float-mount :on bottom :from top\nconnect raft.float-mount :allows turn :about y :when folding\n",
        mount,
    )
}

const SAME: &str = "connect raft.beams.float :to raft.beams.beam :as float-mount :freedoms 1 :on bottom :from top\ndefine  raft.float-mount.turn :kind freedom :about width\n";

fn beside(design: &str, domain: &str) -> String {
    let (r, d) = (checked(design), checked(domain));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert!(d.problems().is_empty(), "{:?}", problems(&d));
    section(&printed_beside(&r, None, Some(&d)).unwrap())
}

/// A design stating the domain's freedom as the domain states it departs
/// in nothing; the freedom is a kind, counted.
#[test]
fn a_freedom_stated_as_the_domain_states_it_departs_in_nothing() {
    assert_eq!(
        beside(&raft_with(SAME), &hinged_kit()),
        "domain  kit (../domains/kit_v1.cad): every kind here; nothing departs\n"
    );
    // counted as a kind: left out of a design with another kind left out
    let boat = beside(BOAT, &hinged_kit());
    assert!(
        boat.starts_with(
            "domain  kit (../domains/kit_v1.cad): 6 of its 13 kinds here, 7 left out,"
        ),
        "{boat}"
    );
    assert!(
        boat.contains(", boat.float-mount, boat.float-mount.turn: the domain's"),
        "{boat}"
    );
}

/// A freedom by the domain's path that goes another way departs, both
/// said.
#[test]
fn a_freedom_in_another_direction_departs() {
    let s = beside(
        &raft_with(&SAME.replace(":about width", ":about length")),
        &hinged_kit(),
    );
    assert_eq!(
        s,
        "domain  kit (../domains/kit_v1.cad): 13 of its 13 kinds here, 0 left out, 0 this design's own, 1 departs
  limits and requirements: 2 of its 2 here, 0 left out, 0 this design's own
  departs    raft.float-mount.turn: the domain's is a turn about its width; here, a turn about its length
"
    );
}

/// A design whose mount leaves no freedom: the joint departs, read aloud
/// as the ruling reads it, and the domain's freedom is left out.
#[test]
fn a_joint_leaving_none_where_the_domain_leaves_one_departs() {
    let s = beside(
        &raft_with(
            "connect raft.beams.float :to raft.beams.beam :as float-mount :on bottom :from top\n",
        ),
        &hinged_kit(),
    );
    assert_eq!(
        s,
        "domain  kit (../domains/kit_v1.cad): 12 of its 13 kinds here, 1 left out, 0 this design's own, 1 departs
  left out   raft.float-mount.turn: the domain's; this design has none
  limits and requirements: 2 of its 2 here, 0 left out, 0 this design's own
  departs    raft.float-mount: the domain's leaves 1 freedom, a turn about its width; here, none
"
    );
}

/// One freedom more than the domain's: the count departs and the further
/// freedom is the design's own.
#[test]
fn one_freedom_more_than_the_domain_s_departs_and_is_its_own() {
    let s = beside(
        &raft_with(
            "connect raft.beams.float :to raft.beams.beam :as float-mount :freedoms 2 :on bottom :from top\ndefine  raft.float-mount.turn :kind freedom :about width\ndefine  raft.float-mount.travel :kind freedom :along length\n",
        ),
        &hinged_kit(),
    );
    assert_eq!(
        s,
        "domain  kit (../domains/kit_v1.cad): 13 of its 13 kinds here, 0 left out, 1 this design's own, 1 departs
  its own    raft.float-mount.travel
  limits and requirements: 2 of its 2 here, 0 left out, 0 this design's own
  departs    raft.float-mount: the domain's leaves 1 freedom, a turn about its width; here, 2 freedoms, a turn about its width and a slide along its length
"
    );
}

/// A `?` in the domain is each design's to give: its count, and a
/// freedom's distance; a distance both say is compared.
#[test]
fn a_question_mark_in_the_domain_s_joint_is_the_design_s_to_give() {
    let kit = hinged_kit()
        .replace(":freedoms 1", ":freedoms ?")
        .replace(":about width\n", ":about width ? deg\n");
    assert_eq!(
        beside(
            &raft_with(&SAME.replace(":about width", ":about width 90 deg")),
            &kit
        ),
        "domain  kit (../domains/kit_v1.cad): every kind here; nothing departs\n"
    );
    let kit = hinged_kit().replace(":about width\n", ":about width 90 deg\n");
    let s = beside(
        &raft_with(&SAME.replace(":about width", ":about width 180 deg")),
        &kit,
    );
    assert!(
        s.ends_with("  departs    raft.float-mount.turn: the domain's is a turn about its width 90 deg; here, a turn about its width 180 deg\n"),
        "{s}"
    );
}

/// A domain in the old word against a design in the new: the movement is
/// not compared until both are in one form, and the printer is named; the
/// design's freedoms are not counted against a domain that says none.
#[test]
fn the_old_word_against_a_joint_s_freedoms_cannot_be_compared() {
    let old = format!("{KIT}connect kit.float-mount :allows turn :about y :when folding\n");
    let s = beside(&raft_with(SAME), &old);
    assert_eq!(
        s,
        "domain  kit (../domains/kit_v1.cad): 12 of its 12 kinds here, 0 left out, 0 this design's own, 1 departs
  limits and requirements: 2 of its 2 here, 0 left out, 0 this design's own
  departs    raft.float-mount: the movement cannot be compared until both are in one form: the domain's says `:allows`, here a joint's freedoms; print the other in the new form (`scripts/check-brief.sh <file> --print flat`)
"
    );
    // and the other way about
    let s = beside(RAFT, &hinged_kit());
    assert!(
        s.ends_with("  departs    raft.float-mount: the movement cannot be compared until both are in one form: the domain's says a joint's freedoms, here `:allows`; print the other in the new form (`scripts/check-brief.sh <file> --print flat`)\n"),
        "{s}"
    );
}
