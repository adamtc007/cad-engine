//! A part declares its interfaces; a design clicks them together (T9.2,
//! cad-core-070; the form of receipt cad-core-069, answer 2, ruled and given
//! the owner's "yes" on 2026-12-15). An interface is a node of the part it
//! belongs to, said by full path: `define <part>.<name> :kind interface`, with
//! what it offers, where it sits on its own part, its box, how many, what
//! movement it permits and what crosses it. Its count is per copy of its
//! part. The click is `connect <interface> :to <interface> :as <name>`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::{
    brief::Concept,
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

/// The kit of answer 2: a hull with four seats on its top, two beams each
/// with two sockets on its bottom. The parts and their interfaces, before
/// any click.
const KIT_PARTS: &str = "define kit :kind product
define kit.hull :kind part :envelope 8000 mm 1000 mm 800 mm
define kit.hull.seat :kind interface :offers face :on top :off 4 :spaced 1000 mm :along length :envelope 200 mm 200 mm 20 mm :crosses load
define kit.beam :kind part :envelope 1500 mm 4000 mm 300 mm :off 2 :spaced 2000 mm :along length
define kit.beam.socket :kind interface :offers face :on bottom :off 2 :spaced 1000 mm :along length :envelope 200 mm 200 mm 100 mm :crosses load
";

/// The tree's section of a report.
fn tree(c: &Concept) -> String {
    let all = c.to_string();
    let start = all.find("tree\n").expect("a tree");
    let end = all.find("connections\n").expect("connections");
    all[start..end].to_owned()
}

/// Each interface is a node of its part in the tree, with what it offers,
/// where it sits, its count (per copy of its part, and in all) and what
/// crosses it.
#[test]
fn an_interface_is_a_node_of_its_part() {
    let r = checked(KIT_PARTS);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(
        tree(c),
        "tree
  kit  product
    hull  part, envelope 8000 mm 1000 mm 800 mm
      seat  interface, 4 off, 1000 mm apart along its length, offers face, on its top, envelope 200 mm 200 mm 20 mm, crosses load
    beam  part, 2 off, 2000 mm apart along its length, envelope 1500 mm 4000 mm 300 mm
      socket  interface, 2 off on each copy of its part, 4 in all, 1000 mm apart along its length, offers face, on its bottom, envelope 200 mm 200 mm 100 mm, crosses load
"
    );
    assert!(c.to_string().contains("open questions\n  none\n"), "{c}");
}

/// What it permits and its place on its part are printed as written; an
/// interface that does not say what it offers is open on kind, not refused
/// (ruled on cad-core-069).
#[test]
fn an_interface_s_movement_place_and_open_kind_are_read() {
    let brief = "define boat :kind product
define boat.hull :kind part :envelope 4000 mm 1000 mm 600 mm
define boat.hull.drive-mount :kind interface :offers bolt-circle :on bottom :envelope 300 mm 300 mm 20 mm :allows turn :about z :crosses load power
define boat.hull.chock :kind interface :on top :at 1000 mm ? :envelope 100 mm 100 mm ?
";
    let r = checked(brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(
        tree(c),
        "tree
  boat  product
    hull  part, envelope 4000 mm 1000 mm 600 mm
      drive-mount  interface, offers bolt-circle, on its bottom, allows turn about z, envelope 300 mm 300 mm 20 mm, crosses load and power
      chock  interface, on its top at 1000 mm ?, envelope 100 mm 100 mm ?
"
    );
    let text = c.to_string();
    for q in [
        "  `boat.hull.chock`: its envelope's height is `?`\n",
        "  `boat.hull.chock`: where it sits on its part's top is `?` along y (`:at`)\n",
    ] {
        assert!(text.contains(q), "{q}\n{text}");
    }
}

/// The rules of the form (answer 2), each refused at its line.
#[test]
fn the_form_s_refusals_are_given_at_their_line() {
    let base = "define kit :kind product
define kit.sailing :kind state
define kit.rig :kind module :provides \"drives it\"
define kit.deck :kind assembly
define kit.deck.light :kind alternative
define kit.hull :kind part :envelope 8000 mm 1000 mm 800 mm
define kit.hull.seat :kind interface :offers face :on top
";
    for (line, says) in [
        (
            "define kit.seat :kind interface :on top",
            "an interface is a part's: `kit` is the product",
        ),
        (
            "define kit.rig.seat :kind interface :on top",
            "an interface is a part's: `kit.rig` is a module",
        ),
        (
            "define kit.sailing.seat :kind interface :on top",
            "a state holds nothing",
        ),
        (
            "define kit.deck.light.seat :kind interface :on top",
            "an interface is a part's: `kit.deck.light` is an alternative",
        ),
        (
            "define kit.hull.seat.pad :kind interface :on top",
            "an interface holds nothing: `kit.hull.seat` is an interface",
        ),
        (
            "define kit.hull.seat.pad :kind part",
            "an interface holds nothing: `kit.hull.seat` is an interface",
        ),
        (
            "define kit.deck.socket :kind interface :on top",
            "an interface on an assembly is not read yet",
        ),
        (
            "define kit.mast :kind part :on top",
            "`:on` is said on `define` only of an interface",
        ),
        (
            "define kit.mast :kind part :offers journal",
            "`:offers` is said on `define` only of an interface",
        ),
        (
            "define kit.mast :kind part :allows turn",
            "`:allows` is said on `define` only of an interface",
        ),
        (
            "define kit.mast :kind part :crosses load",
            "`:crosses` is said on `define` only of an interface",
        ),
        (
            "define kit.beam-gap :from hull.side :to ama.side :at 0 mm 0 mm",
            "`:at` is said on `define` only of an interface",
        ),
        (
            "define kit.hull.pad :kind interface :at 0 mm 0 mm",
            "`:at` is a place on the face `:on` names",
        ),
        (
            "define kit.hull.pad :kind interface :on top :about z",
            "`:about` is the axis of the movement `:allows` names",
        ),
        (
            "define kit.hull.pad :kind interface :on top :crosses water",
            "`:crosses` names what crosses it: load, power",
        ),
        (
            "define kit.hull.pad :kind interface :on top :offers rope",
            "`:offers` names an interface-kind",
        ),
        (
            "define kit.hull.pad :kind interface :on top :crosses load load",
            "`load` is said twice",
        ),
        (
            "define kit.hull.pad :kind interface :on top :provides \"x\"",
            "`:provides` is the capability a module provides",
        ),
    ] {
        let r = checked(&format!("{base}{line}\n"));
        let got = problems(&r);
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = base.lines().count() + 1;
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// The click (slice 2): `connect <interface> :to <interface> :as <name>`; the
// click is the position, and where the host's side fixes no place of its
// own, a line of the click's own gives it, `connect <name> :at u v`.
// ---------------------------------------------------------------------------

/// The kit, its beams' sockets clicked to the hull's seats.
fn kit() -> String {
    format!("{KIT_PARTS}connect kit.beam.socket :to kit.hull.seat :as beam-seats\n")
}

/// The drive's flange of answer 2: a drive not yet designed, its flange
/// clicked to the hull's mount, the mount's place on the hull said by the
/// click's position line.
const DRIVE: &str = "define boat :kind product
define boat.hull :kind part :envelope 4000 mm 1000 mm 600 mm
define boat.hull.drive-mount :kind interface :offers bolt-circle :on bottom :envelope 300 mm 300 mm 20 mm :allows turn :about z :crosses load power
define boat.drive :kind part :envelope ? ? ?
define boat.drive.flange :kind interface :offers bolt-circle :on top :envelope 300 mm 300 mm 50 mm :allows turn :about z :crosses load power
connect boat.drive.flange :to boat.hull.drive-mount :as drive-mount :allows turn :about z
connect boat.drive-mount :at 1000 mm 0 mm
";

/// The connections' section of a report.
fn connections(c: &Concept) -> String {
    let all = c.to_string();
    let start = all.find("connections\n").expect("connections");
    let end = all.find("design  ").expect("where the design stands");
    all[start..end].to_owned()
}

/// A click joins two sides; the connection names them, its ends are their
/// parts; it lands where its sides say, so it is no open question.
#[test]
fn a_click_joins_one_interface_to_its_other_side() {
    let r = checked(&kit());
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(
        connections(c),
        "connections
  fixed       kit.beam-seats, kit.beam.socket to kit.hull.seat: rigid in every state
"
    );
    let k = &c.connections()[0];
    assert_eq!(k.ends(), ("kit.beam", "kit.hull"));
    assert!(c.to_string().contains("open questions\n  none\n"), "{c}");
}

/// The click's position line says where the host's side goes on its part;
/// the drive's lines are the drive's.
#[test]
fn a_click_s_position_line_places_the_host_side_on_its_part() {
    let r = checked(DRIVE);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(
        connections(c),
        "connections
  fixed       boat.drive-mount, boat.drive.flange to boat.hull.drive-mount: turn about z in every state
              position in every state, at 1000 mm 0 mm
"
    );
    let open = c.to_string();
    assert!(open.contains("  `boat.drive`: its envelope's"), "{open}");
    // a figure not known on the position line is an open question by name
    let r = checked(&DRIVE.replace(":at 1000 mm 0 mm", ":at 1000 mm ?"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let text = concept(&r).to_string();
    assert!(
        text.contains("  `boat.drive-mount`: where `boat.hull.drive-mount` sits on its part's bottom is `?` along y (`:at`)\n"),
        "{text}"
    );
}

/// Two clicks on one side: in two states, allowed; in one, refused.
#[test]
fn a_side_takes_one_other_side_in_a_state() {
    let base = "define m :kind product
define m.milling :kind state
define m.grinding :kind state
define m.carrier :kind part :envelope 400 mm 400 mm 200 mm
define m.carrier.receiver :kind interface :offers dog :on top :envelope 100 mm 100 mm 10 mm
define m.head :kind part :envelope 100 mm 100 mm 200 mm
define m.head.shank :kind interface :offers dog :on bottom :envelope 100 mm 100 mm 10 mm
define m.wheel :kind part :envelope 100 mm 100 mm 100 mm
define m.wheel.shank :kind interface :offers dog :on bottom :envelope 100 mm 100 mm 10 mm
connect m.head.shank :to m.carrier.receiver :as head-in :when milling
";
    let ok =
        format!("{base}connect m.wheel.shank :to m.carrier.receiver :as wheel-in :when grinding\n");
    let r = checked(&ok);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let twice =
        format!("{base}connect m.wheel.shank :to m.carrier.receiver :as wheel-in :when milling\n");
    let got = problems(&checked(&twice));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("`m.carrier.receiver` takes one other side in a state and arrangement: `m.head.shank` joins it when milling (`m.head-in`)"),
        "{got:?}"
    );
    // two alternatives of one assembly may each bring a side to it
    let alts = "define m :kind product
define m.hull :kind part :envelope 4000 mm 1000 mm 600 mm
define m.hull.socket :kind interface :offers bore :on bottom :envelope 200 mm 200 mm 20 mm
define m.leg :kind assembly
define m.leg.foil :kind alternative
define m.leg.foil.strut :kind part :envelope 200 mm 200 mm 900 mm
define m.leg.foil.strut.top :kind interface :offers journal :on top :envelope 200 mm 200 mm 20 mm
define m.leg.drive :kind alternative
define m.leg.drive.pod :kind part :envelope 200 mm 200 mm 500 mm
define m.leg.drive.pod.top :kind interface :offers journal :on top :envelope 200 mm 200 mm 20 mm
connect m.leg.foil.strut.top :to m.hull.socket :as foil-in
connect m.leg.drive.pod.top :to m.hull.socket :as drive-in
";
    let r = checked(alts);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
}

/// The click's refusals (answer 2), each at its line; the existing form
/// between two parts reads as it did.
#[test]
fn the_click_s_refusals_are_given_at_their_line() {
    let base = format!(
        "{KIT_PARTS}define kit.hull.pad :kind interface :on top :at 0 mm 0 mm :envelope 100 mm 100 mm 10 mm
define kit.hull.spare :kind interface :on top :envelope 100 mm 100 mm 10 mm
define kit.mast :kind part :envelope 100 mm 100 mm 3000 mm
define kit.mast.heel :kind interface :on bottom :envelope 100 mm 100 mm 10 mm
define kit.mast.cap :kind interface :on top :envelope 100 mm 100 mm 10 mm
"
    );
    let joins = "`connect` joins a part to a part, or an interface to its other side";
    for (line, says) in [
        ("connect kit.beam.socket :to kit.hull :as x", joins),
        ("connect kit.beam :to kit.hull.seat :as x", joins),
        (
            "connect kit.beam.socket :to kit.hull.seat :as x :on top",
            "each side says its own face: no `:on` or `:from` on a click",
        ),
        (
            "connect kit.beam.socket :to kit.hull.seat :as x :from bottom",
            "each side says its own face: no `:on` or `:from` on a click",
        ),
        (
            "connect kit.beam.socket :to kit.hull.seat :as x :envelope 10 mm 10 mm 10 mm",
            "a click has no box of its own: each side has its box",
        ),
        (
            "connect kit.mast.heel :to kit.hull.pad :as x :at 10 mm 0 mm",
            "`kit.hull.pad` fixes its own place on its part (`:at`): the click says none",
        ),
        (
            "connect kit.mast.heel :to kit.hull.pad :as x\nconnect kit.x :at 10 mm 0 mm",
            "`kit.hull.pad` fixes its own place on its part (`:at`): the click says none",
        ),
        (
            "connect kit.mast.heel :to kit.hull.spare :as x\nconnect kit.x :on top :at 10 mm 0 mm",
            "each side says its own face: no `:on` or `:from` on a click",
        ),
        (
            "connect kit.mast.heel :to kit.hull.spare :as x :at 10 mm 0 mm\nconnect kit.x :at 20 mm 0 mm",
            "where `kit.x` lands is said on the line that makes it",
        ),
        (
            "connect kit.mast.heel :to kit.mast.cap :as x",
            "`kit.mast` is not connected to itself",
        ),
        (
            "connect kit.mast.heel :to kit.hull.seat :as x",
            "`kit.hull.seat` takes one other side in a state and arrangement: `kit.beam.socket` joins it in every state (`kit.beam-seats`)",
        ),
        (
            "connect kit.mast.heel :to kit.hull.spare",
            "`connect` names the connection it makes, `:as <name>`",
        ),
    ] {
        let brief =
            format!("{base}connect kit.beam.socket :to kit.hull.seat :as beam-seats\n{line}\n");
        let got = problems(&checked(&brief));
        assert_eq!(got.len(), 1, "{line}: {got:?}");
        let at = brief.lines().count();
        assert!(
            got[0].starts_with("C0097")
                && got[0].contains(says)
                && got[0].ends_with(&format!("(line {at})")),
            "{line}: {got:?}"
        );
    }
    // the existing form between two parts, as before
    let r = checked(&format!(
        "{base}connect kit.mast :to kit.hull :as step :on top :from bottom :at 1000 mm 0 mm\n"
    ));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
}
