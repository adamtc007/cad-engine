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
    brief::{
        boxes::{Arrangement, Closure},
        concept::Concept,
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
            "an interface is a part's, an assembly's or a capability's: `kit` is the product",
        ),
        (
            "define kit.sailing.seat :kind interface :on top",
            "a state holds nothing",
        ),
        (
            "define kit.deck.light.seat :kind interface :on top",
            "an interface is a part's, an assembly's or a capability's: `kit.deck.light` is an alternative",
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
        // `:crosses water` is no longer refused: what crosses is a name,
        // the domain's to say (ruled on cad-core-078, answer 9;
        // cad-core-079, tests/brief_domain.rs)
        (
            "define kit.hull.pad :kind interface :on top :crosses",
            "`:crosses` names what crosses it, one name or more",
        ),
        (
            // a rope is one of the seven kinds passed (cad-core-100)
            "define kit.hull.pad :kind interface :on top :offers string",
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
    // a capability's interface, its public side, is admitted (cad-core-093,
    // answer 2; cad-core-095)
    let r = checked(&format!(
        "{base}define kit.rig.seat :kind interface :on top\n"
    ));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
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
              matched: face on face, 200 mm by 200 mm, 4 to 4, rigid, load crosses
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
              matched: bolt circle on bolt circle, 300 mm by 300 mm, 1 to 1, turn about z, load and power cross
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

// ---------------------------------------------------------------------------
// The boxes (slice 3): each side's box stands on its own part's face, at its
// place, outward, and moves and turns with that part; the click places what
// comes by its first pair and checks the rest; a side is placed through the
// click while its part is not.
// ---------------------------------------------------------------------------

fn arrangement<'a>(c: &'a Concept, state: &str) -> &'a Arrangement {
    c.arrangements()
        .iter()
        .find(|a| a.state() == state)
        .unwrap_or_else(|| panic!("no arrangement in {state}"))
}

type Span = (&'static str, [f64; 3], [f64; 3]);

const KIT_BOXES: [Span; 11] = [
    ("kit.hull", [0.0, 0.0, 0.0], [8000.0, 1000.0, 800.0]),
    (
        "kit.hull.seat[1]",
        [2400.0, 400.0, 800.0],
        [2600.0, 600.0, 820.0],
    ),
    (
        "kit.hull.seat[2]",
        [3400.0, 400.0, 800.0],
        [3600.0, 600.0, 820.0],
    ),
    (
        "kit.hull.seat[3]",
        [4400.0, 400.0, 800.0],
        [4600.0, 600.0, 820.0],
    ),
    (
        "kit.hull.seat[4]",
        [5400.0, 400.0, 800.0],
        [5600.0, 600.0, 820.0],
    ),
    (
        "kit.beam[1]",
        [2250.0, -1500.0, 920.0],
        [3750.0, 2500.0, 1220.0],
    ),
    (
        "kit.beam[2]",
        [4250.0, -1500.0, 920.0],
        [5750.0, 2500.0, 1220.0],
    ),
    (
        "kit.beam[1].socket[1]",
        [2400.0, 400.0, 820.0],
        [2600.0, 600.0, 920.0],
    ),
    (
        "kit.beam[1].socket[2]",
        [3400.0, 400.0, 820.0],
        [3600.0, 600.0, 920.0],
    ),
    (
        "kit.beam[2].socket[1]",
        [4400.0, 400.0, 820.0],
        [4600.0, 600.0, 920.0],
    ),
    (
        "kit.beam[2].socket[2]",
        [5400.0, 400.0, 820.0],
        [5600.0, 600.0, 920.0],
    ),
];

/// The kit's four seats, four sockets and two beams placed: beam copy 1 by
/// its first socket on seat 1, checked on seat 2; copy 2 on seats 3 and 4.
/// The predicted boxes of answer 2.
#[test]
fn the_kit_s_seats_sockets_and_beams_are_placed() {
    let r = checked(&kit());
    let c = concept(&r);
    println!("{c}");
    let a = arrangement(c, "");
    assert_eq!(a.boxes(), KIT_BOXES);
    assert_eq!(
        a.closures(),
        [("kit.beam-seats", Closure::Places("kit.beam".to_owned()))]
    );
    assert!(a.overlaps().is_empty(), "{:?}", a.overlaps());
    assert_eq!(a.envelope(), Some([8000.0, 4000.0, 1220.0]));
    // a side's box is marked as one on the sheet
    let svg = &sheets(c)[0].1;
    assert!(
        svg.contains("<rect data-box=\"kit.hull.seat[1]\"") && svg.contains(" data-interface=\"\""),
        "{svg}"
    );
}

/// A pair after the first that does not meet is a gap, as a connection
/// that does not close: the sockets 900 apart, the seats 1000.
#[test]
fn a_later_pair_that_does_not_meet_is_a_gap() {
    let r = checked(&kit().replace(
        ":on bottom :off 2 :spaced 1000 mm",
        ":on bottom :off 2 :spaced 900 mm",
    ));
    let a = arrangement(concept(&r), "");
    assert_eq!(
        a.closures(),
        [("kit.beam-seats", Closure::Gap([-100.0, 0.0, 0.0]))]
    );
}

/// The drive's flange: the mount placed on the hull's underside by the
/// click's position line, the flange on the mount, the drive not placed;
/// the report says the flange is placed and its part is not.
#[test]
fn the_flange_is_placed_while_the_drive_is_not() {
    let r = checked(DRIVE);
    let c = concept(&r);
    println!("{c}");
    let a = arrangement(c, "");
    assert_eq!(
        a.boxes(),
        [
            ("boat.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 600.0]),
            (
                "boat.hull.drive-mount",
                [2850.0, 350.0, -20.0],
                [3150.0, 650.0, 0.0]
            ),
            (
                "boat.drive.flange",
                [2850.0, 350.0, -70.0],
                [3150.0, 650.0, -20.0]
            ),
        ]
    );
    assert_eq!(
        a.closures(),
        [(
            "boat.drive-mount",
            Closure::NotPlaced("`boat.drive` has a `?` in its envelope".to_owned())
        )]
    );
    let printed = a.to_string();
    for line in [
        "  boat.hull.drive-mount  x 2850..3150  y 350..650  z -20..0\n",
        "  boat.drive.flange  x 2850..3150  y 350..650  z -70..-20\n",
        "  not placed        boat.drive: `boat.drive` has a `?` in its envelope\n",
        "  interface         boat.drive.flange: placed, on `boat.hull.drive-mount`; its part `boat.drive` is not: `boat.drive` has a `?` in its envelope\n",
        "  envelope          so far 4000 mm 1000 mm 670 mm; not yet in: `boat.drive`\n",
    ] {
        assert!(printed.contains(line), "{line}\n{printed}");
    }
    assert!(
        !printed.contains("  not placed        boat.drive-mount"),
        "{printed}"
    );
}

/// The flange moved by the click's position line alone; the drive's lines
/// are untouched.
#[test]
fn the_flange_moves_by_the_click_s_position_alone() {
    let moved = DRIVE.replace(":at 1000 mm 0 mm", ":at -500 mm 200 mm");
    let drive = |b: &str| -> Vec<String> {
        b.lines()
            .filter(|l| l.contains("boat.drive ") || l.contains("boat.drive.flange :kind"))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(drive(&moved), drive(DRIVE));
    let r = checked(&moved);
    let a = arrangement(concept(&r), "");
    assert_eq!(
        a.boxes(),
        [
            ("boat.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 600.0]),
            (
                "boat.hull.drive-mount",
                [1350.0, 550.0, -20.0],
                [1650.0, 850.0, 0.0]
            ),
            (
                "boat.drive.flange",
                [1350.0, 550.0, -70.0],
                [1650.0, 850.0, -20.0]
            ),
        ]
    );
}

/// The kit's beams with a `?` across: the sockets are placed on the seats
/// all the same, each said placed while its beam is not.
#[test]
fn each_side_is_placed_while_its_part_is_not() {
    let r = checked(&kit().replace(
        ":kind part :envelope 1500 mm 4000 mm 300 mm",
        ":kind part :envelope 1500 mm ? 300 mm",
    ));
    let a = arrangement(concept(&r), "");
    let labels: Vec<&str> = a.boxes().iter().map(|(l, ..)| *l).collect();
    assert_eq!(
        labels[5..],
        [
            "kit.beam[1].socket[1]",
            "kit.beam[1].socket[2]",
            "kit.beam[2].socket[1]",
            "kit.beam[2].socket[2]"
        ]
    );
    let printed = a.to_string();
    for line in [
        "  not placed        kit.beam: `kit.beam` has a `?` in its envelope\n",
        "  interface         kit.beam[1].socket[1]: placed, on `kit.hull.seat[1]`; its part `kit.beam[1]` is not: `kit.beam` has a `?` in its envelope\n",
        "  interface         kit.beam[2].socket[2]: placed, on `kit.hull.seat[4]`; its part `kit.beam[2]` is not: `kit.beam` has a `?` in its envelope\n",
    ] {
        assert!(printed.contains(line), "{line}\n{printed}");
    }
}

/// A side stands with its part as the part stands: a deck turned a
/// quarter-turn about z carries its cleat round with it, the cleat's place
/// and box turned with the deck.
#[test]
fn a_side_turns_with_its_part() {
    let brief = "define k :kind product
define k.hull :kind part :envelope 4000 mm 1000 mm 600 mm
define k.deck :kind part :envelope 1000 mm 400 mm 100 mm
define k.deck.cleat :kind interface :on top :at 100 mm 0 mm :envelope 200 mm 50 mm 10 mm
connect k.deck :to k.hull :as deck-step :on top :from bottom :turned 90 deg :about z
";
    let r = checked(brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = arrangement(concept(&r), "");
    assert_eq!(
        a.boxes(),
        [
            ("k.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 600.0]),
            ("k.deck", [1800.0, 0.0, 600.0], [2200.0, 1000.0, 700.0]),
            (
                "k.deck.cleat",
                [1975.0, 500.0, 700.0],
                [2025.0, 700.0, 710.0]
            ),
        ]
    );
}

/// Two sides that, as their parts stand, do not face each other place
/// nothing, and say why; nothing is turned over to make them meet.
#[test]
fn sides_that_do_not_face_each_other_place_nothing() {
    let r = checked(&kit().replace(":offers face :on bottom", ":offers face :on top"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let a = arrangement(concept(&r), "");
    assert_eq!(
        a.closures(),
        [(
            "kit.beam-seats",
            Closure::NotPlaced(
                "`kit.beam.socket` faces top and `kit.hull.seat` faces top as their parts stand: the two sides do not meet face to face"
                    .to_owned()
            )
        )]
    );
}

// ---------------------------------------------------------------------------
// The match (cad-core-071 slice 1; answer 3 of cad-core-069): the two sides of
// every click held to each other, on kind, footprint, how many, movement and
// what crosses; each line of the click allowing no more than its sides. A
// report, never a refusal: the click still places what it can.
// ---------------------------------------------------------------------------

/// The line after a click's own: what its match says.
fn matched(c: &Concept) -> String {
    connections(c)
        .lines()
        .nth(2)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// The kit's sockets on its seats: every comparison matched.
#[test]
fn the_kit_s_sides_match() {
    let r = checked(&kit());
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(
        connections(c),
        "connections
  fixed       kit.beam-seats, kit.beam.socket to kit.hull.seat: rigid in every state
              matched: face on face, 200 mm by 200 mm, 4 to 4, rigid, load crosses
"
    );
}

/// Each difference in turn, named, the coming side's first; the click
/// still places what it can, and nothing is refused.
#[test]
fn each_difference_is_named() {
    for (from, to, says) in [
        (
            ":offers face :on bottom",
            ":offers journal :on bottom",
            "do not match: a journal and a face make no pair",
        ),
        (
            ":envelope 200 mm 200 mm 20 mm",
            ":envelope 250 mm 200 mm 20 mm",
            "do not match: 200 mm by 200 mm to 250 mm by 200 mm",
        ),
        (
            ":on top :off 4",
            ":on top :off 3",
            "do not match: 4 off to 3",
        ),
        (
            ":envelope 200 mm 200 mm 100 mm :crosses load",
            ":envelope 200 mm 200 mm 100 mm :allows turn :about z :crosses load",
            "do not match: turn about z to rigid",
        ),
        (
            ":envelope 200 mm 200 mm 100 mm :crosses load",
            ":envelope 200 mm 200 mm 100 mm :crosses load power",
            "do not match: load and power cross `kit.beam.socket`, load crosses `kit.hull.seat`",
        ),
    ] {
        let brief = kit().replace(from, to);
        assert_ne!(brief, kit(), "{from}");
        let r = checked(&brief);
        assert!(r.problems().is_empty(), "{from}: {:?}", problems(&r));
        let c = concept(&r);
        println!("{c}");
        assert_eq!(matched(c), says, "{from}");
        // reported, not refused: the beams are placed all the same
        assert_eq!(
            arrangement(c, "").closures(),
            [("kit.beam-seats", Closure::Places("kit.beam".to_owned()))],
            "{from}"
        );
    }
}

/// Four sockets to three seats: the fourth socket has no other side.
#[test]
fn a_side_left_over_has_no_other_side() {
    let r = checked(&kit().replace(":on top :off 4", ":on top :off 3"));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(
        connections(c),
        "connections
  fixed       kit.beam-seats, kit.beam.socket to kit.hull.seat: rigid in every state
              do not match: 4 off to 3
  no other side  kit.beam[2].socket[2]: on `kit.beam[2]`; left over, `kit.beam-seats` pairs 3 of 4
"
    );
}

/// A spare seat no connection joins: one line, and where the design stands
/// does not change.
#[test]
fn a_spare_seat_has_no_other_side() {
    let brief = format!(
        "{}define kit.hull.spare-seat :kind interface :offers face :on top :at 3500 mm 0 mm :envelope 200 mm 200 mm 20 mm\n",
        kit()
    );
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    let text = c.to_string();
    assert!(
        text.contains(
            "  no other side  kit.hull.spare-seat: on `kit.hull`, 1 off; no connection joins it\n"
        ),
        "{text}"
    );
    assert!(text.contains("design  outline\n"), "{text}");
    assert!(text.contains("open questions\n  none\n"), "{text}");
}

/// A side that does not say what it offers, or a figure of `?`, leaves that
/// part of the match open: matched so far.
#[test]
fn a_kind_not_said_is_matched_so_far() {
    let r = checked(&kit().replace(
        "define kit.hull.seat :kind interface :offers face :on top",
        "define kit.hull.seat :kind interface :on top",
    ));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(
        matched(concept(&r)),
        "matched so far: 200 mm by 200 mm, 4 to 4, rigid, load crosses; open: `kit.hull.seat` does not say what it offers"
    );
    let r = checked(&kit().replace(":envelope 200 mm 200 mm 20 mm", ":envelope ? 200 mm 20 mm"));
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    assert_eq!(
        matched(concept(&r)),
        "matched so far: face on face, 4 to 4, rigid, load crosses; open: the size of `kit.hull.seat` is `?`"
    );
}

/// A line of the click allowing more than its sides: named with its state.
#[test]
fn a_click_line_allows_no_more_than_its_sides() {
    let brief = kit()
        .replace(
            "define kit :kind product\n",
            "define kit :kind product\ndefine kit.sailing :kind state\ndefine kit.folding :kind state\n",
        )
        + "connect kit.beam-seats :allows turn :about x :when folding\n";
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(
        matched(c),
        "do not match: when folding it allows turn about x, its sides allow none"
    );
}

/// The drive's flange on the hull's mount: a bolt circle on a bolt circle,
/// each permitting the turn the click allows.
#[test]
fn the_drive_s_flange_matches_its_mount() {
    let r = checked(DRIVE);
    assert_eq!(
        matched(concept(&r)),
        "matched: bolt circle on bolt circle, 300 mm by 300 mm, 1 to 1, turn about z, load and power cross"
    );
}

/// A part several off whose own `:spaced` disagrees with where its
/// interfaces put its copies: one line, both figures.
#[test]
fn a_part_s_spacing_against_its_interfaces() {
    let r = checked(&kit().replace(
        ":off 2 :spaced 2000 mm :along length",
        ":off 2 :spaced 2500 mm :along length",
    ));
    let a = arrangement(concept(&r), "");
    let printed = a.to_string();
    assert!(
        printed.contains("  spaced            kit.beam: 2500 mm apart along its length, as it says; its interfaces put its copies 2000 mm apart\n"),
        "{printed}"
    );
    // where they agree, nothing is said
    let r = checked(&kit());
    let printed = arrangement(concept(&r), "").to_string();
    assert!(!printed.contains("  spaced  "), "{printed}");
}

// ---------------------------------------------------------------------------
// An interface on an assembly (cad-core-071 slice 2; the owner's ruling of
// 2026-12-03): public, what the rest of the design sees of it; each
// alternative says, privately, which of its parts carries a click made to
// it (`:carried-by`, as today).
// ---------------------------------------------------------------------------

/// A leg, a foil's strut or a drive's pod: its top is the assembly's, one
/// public side, clicked into the hull's socket; each alternative carries it
/// on its own part.
const LEG: &str = "define m :kind product
define m.hull :kind part :envelope 4000 mm 1000 mm 600 mm
define m.hull.socket :kind interface :offers bore :on bottom :envelope 200 mm 200 mm 20 mm
define m.leg :kind assembly
define m.leg.top :kind interface :offers journal :on top :envelope 200 mm 200 mm 20 mm
define m.leg.foil :kind alternative
define m.leg.foil.strut :kind part :envelope 200 mm 200 mm 900 mm
define m.leg.drive :kind alternative
define m.leg.drive.pod :kind part :envelope 300 mm 300 mm 500 mm
connect m.leg.top :to m.hull.socket :as leg-in
connect m.leg-in :carried-by m.leg.foil.strut
connect m.leg-in :carried-by m.leg.drive.pod
";

/// The side is the assembly's and matched once; each alternative's part
/// carries it, and stands under the hull's socket.
#[test]
fn an_interface_on_an_assembly_is_carried_by_each_alternative() {
    let r = checked(LEG);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    assert_eq!(
        connections(c),
        "connections
  fixed       m.leg-in, m.leg.top to m.hull.socket: rigid in every state
              matched: journal in bore, 200 mm by 200 mm, 1 to 1, rigid, nothing crosses
                carried by m.leg.foil.strut: in every state
                carried by m.leg.drive.pod: in every state
"
    );
    assert_eq!(c.connections()[0].ends(), ("m.leg", "m.hull"));
    let boxes = |alt: &str| {
        c.arrangements()
            .iter()
            .find(|a| a.taking() == [alt.to_owned()])
            .unwrap_or_else(|| panic!("no arrangement taking {alt}"))
            .boxes()
    };
    assert_eq!(
        boxes("m.leg.foil"),
        [
            ("m.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 600.0]),
            (
                "m.hull.socket",
                [1900.0, 400.0, -20.0],
                [2100.0, 600.0, 0.0]
            ),
            (
                "m.leg.foil.strut",
                [1900.0, 400.0, -940.0],
                [2100.0, 600.0, -40.0]
            ),
            ("m.leg.top", [1900.0, 400.0, -40.0], [2100.0, 600.0, -20.0]),
        ]
    );
    assert_eq!(
        boxes("m.leg.drive"),
        [
            ("m.hull", [0.0, 0.0, 0.0], [4000.0, 1000.0, 600.0]),
            (
                "m.hull.socket",
                [1900.0, 400.0, -20.0],
                [2100.0, 600.0, 0.0]
            ),
            (
                "m.leg.drive.pod",
                [1850.0, 350.0, -540.0],
                [2150.0, 650.0, -40.0]
            ),
            ("m.leg.top", [1900.0, 400.0, -40.0], [2100.0, 600.0, -20.0]),
        ]
    );
    for a in c.arrangements() {
        assert_eq!(
            a.closures(),
            [(
                "m.leg-in",
                Closure::Places(
                    a.taking()[0].clone()
                        + if a.taking()[0].ends_with("foil") {
                            ".strut"
                        } else {
                            ".pod"
                        }
                )
            )],
            "{a}"
        );
    }
}

/// A carrier says where on its part the side sits, `:on` and `:at`; it
/// does not say a face of the other side (`:from`).
#[test]
fn a_carrier_places_the_assembly_s_side_on_its_part() {
    let brief = LEG.replace(
        "connect m.leg-in :carried-by m.leg.drive.pod\n",
        "connect m.leg-in :carried-by m.leg.drive.pod :on top :at 50 mm 0 mm\n",
    );
    let r = checked(&brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    let drive = c
        .arrangements()
        .iter()
        .find(|a| a.taking() == ["m.leg.drive".to_owned()])
        .unwrap();
    assert_eq!(
        drive.boxes()[2],
        (
            "m.leg.drive.pod",
            [1800.0, 350.0, -540.0],
            [2100.0, 650.0, -40.0]
        )
    );
    let from = LEG.replace(
        "connect m.leg-in :carried-by m.leg.drive.pod\n",
        "connect m.leg-in :carried-by m.leg.drive.pod :on top :from bottom\n",
    );
    let got = problems(&checked(&from));
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("each side says its own face"), "{got:?}");
}

// ---------------------------------------------------------------------------
// A side joined only in an alternative set aside (cad-core-085, item 1;
// rulings on cad-core-071, open question 4): set aside is not in the design,
// so that side has no other side, and the line says which alternative would
// have joined it.
// ---------------------------------------------------------------------------

/// The kit's hull, its deck an assembly of two alternatives: beams with
/// sockets clicked to the hull's seats, or a slab clicked to nothing. The
/// slab is chosen, so the beams are set aside.
const DECK: &str = "define kit :kind product
define kit.hull :kind part :envelope 8000 mm 1000 mm 800 mm
define kit.hull.seat :kind interface :offers face :on top :off 4 :spaced 1000 mm :along length :envelope 200 mm 200 mm 20 mm :crosses load
define kit.deck :kind assembly
define kit.deck.beams :kind alternative
define kit.deck.beams.beam :kind part :envelope 1500 mm 4000 mm 300 mm :off 2 :spaced 2000 mm :along length
define kit.deck.beams.beam.socket :kind interface :offers face :on bottom :off 2 :spaced 1000 mm :along length :envelope 200 mm 200 mm 100 mm :crosses load
define kit.deck.slab :kind alternative
define kit.deck.slab.plate :kind part :envelope 8000 mm 4000 mm 50 mm
connect kit.deck.beams.beam.socket :to kit.hull.seat :as beam-seats
choose kit.deck.slab :because \"one piece\"
";

/// The seats are joined only by the beams' click, and the beams are set
/// aside: the seats have no other side, and the line names the beams.
#[test]
fn a_side_joined_only_in_an_alternative_set_aside_has_no_other_side() {
    let r = checked(DECK);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    let c = concept(&r);
    println!("{c}");
    let text = c.to_string();
    assert!(
        text.contains(
            "  no other side  kit.hull.seat: on `kit.hull`, 4 off; joined only in `kit.deck.beams`, which is set aside\n"
        ),
        "{text}"
    );
    // the beams' own socket is set aside with them, and says nothing
    assert!(!text.contains("no other side  kit.deck.beams"), "{text}");
    // with the beams chosen, the seats are joined and no line is said
    let r = checked(&DECK.replace("choose kit.deck.slab", "choose kit.deck.beams"));
    let text = concept(&r).to_string();
    assert!(!text.contains("no other side"), "{text}");
}
