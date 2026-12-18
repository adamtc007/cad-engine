//! How a joint moves: intent, then means, then verdict (row T9.6; the
//! design of receipts cad-core-098 and cad-core-099; the rulings on both and
//! the owner's answers of 20:11 and 20:23; build cad-core-100, slices S0 to
//! S4). The intent is a `connect … :freedoms n`, each freedom a noun under
//! it (`define <joint>.<name> :kind freedom`), bounded by `limit` and held,
//! set or carried by `require`; the means are the connections between the
//! two parts; the verdict, state by state, is what the engaged means leave
//! free, derived by rank and intersection, each line with its cause.
//!
//! The fixtures are briefs beside this file, under `tests/movement/`, not
//! under `examples/` (AGENTS rule 20 (b)).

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

const F1: &str = include_str!("movement/f1_folding_beam.cad");
const F2: &str = include_str!("movement/f2_azimuth.cad");
const F3: &str = include_str!("movement/f3_huron_head.cad");
const F4: &str = include_str!("movement/f4_halyard.cad");
const F5: &str = include_str!("movement/f5_cardan.cad");
const F6: &str = include_str!("movement/f6_dog_clutch.cad");
const TAPER: &str = include_str!("movement/contradiction_taper.cad");
const NOTHING: &str = include_str!("movement/nothing_engaged.cad");
const HATCH: &str = include_str!("movement/hatch.cad");

fn checked(brief: &str) -> Report {
    check(brief, &Lexicon::base().expect("lexicon"))
}

fn problems(r: &Report) -> Vec<String> {
    r.problems().iter().map(|p| p.kind.message()).collect()
}

/// The report of a brief that checks with no problem.
fn report(brief: &str) -> String {
    let r = checked(brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    cad_vocab::api::brief::print::printed(&r, None).unwrap()
}

/// The movement section headed `header`, from its heading to the next
/// line that is not indented.
fn section(report: &str, header: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in report.lines() {
        if inside && !line.starts_with(' ') {
            break;
        }
        if line == header {
            inside = true;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    assert!(!out.is_empty(), "no `{header}` in\n{report}");
    out
}

/// The block of one joint in a movement section: its header line and the
/// lines under it, to the next joint's header.
fn joint(section: &str, header: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in section.lines() {
        if inside && line.starts_with("  ") && !line.starts_with("    ") {
            break;
        }
        if line == header {
            inside = true;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    assert!(!out.is_empty(), "no `{header}` in\n{section}");
    out
}

/// Each line, whole, in `text`.
fn has_lines(text: &str, lines: &[&str]) {
    for l in lines {
        assert!(text.lines().any(|x| x == *l), "no line\n{l}\nin\n{text}");
    }
}

/// The refusal a brief's line gets, by its line.
fn refused(brief: &str) -> Vec<String> {
    problems(&checked(brief))
}

// ---------------------------------------------------------------------------
// S1: the form read; intent printed; "no means said"
// ---------------------------------------------------------------------------

/// F2, an intent with no means: the joint in the connections, with its
/// position; its movement in every state not yet testable, no means said.
#[test]
fn f2_an_intent_with_no_means_reads_no_means_said() {
    let r = report(F2);
    has_lines(
        &r,
        &[
            "  joint       drive.azimuth, drive.duct to drive.pod: leaves 1 freedom, steer, about the pod's height, all round",
            "              at rest, on its bottom from the top at 0 mm 0 mm",
        ],
    );
    let s = section(&r, "movement, every state");
    has_lines(
        &s,
        &[
            "  drive.azimuth, duct to pod: leaves 1 freedom, free here: not yet testable",
            "    steer       a freedom about the pod's height, all round; not yet testable: no means said: `drive.azimuth` places the duct and says no interface",
        ],
    );
}

/// F1's intent as the connections list says it (cad-core-101 S5a; the
/// owner, 20:35 to 20:39): a joint, its one freedom of three legs, each a
/// direction and its distance, which way is positive printed; and where it
/// rests, once, for every state.
#[test]
fn f1_the_joint_its_legs_and_its_rest_are_listed() {
    let r = report(F1);
    has_lines(
        &r,
        &[
            "  joint       proa.beam-fold, proa.beam.folding.ama-beam to proa.beam.folding.pod-beam: leaves 1 freedom, fold, about the pod beam's width 90 deg (+ anticlockwise seen from its back), along its length -1325 mm (+ toward its right), along its height -1325 mm (+ up)",
            "              at rest, on its right from the left at 0 mm 0 mm",
        ],
    );
    assert!(!r.contains("position when folded"), "{r}");
}

/// F4's: one leg, its distance the travel from rest, at the track's foot,
/// to the far stop (cad-core-107).
#[test]
fn f4_a_direction_carries_its_distance() {
    let r = report(F4);
    has_lines(
        &r,
        &[
            "  joint       rig.hoist, rig.head to rig.mast: leaves 1 freedom, luff, along the mast's height 5600 mm (+ up)",
        ],
    );
}

/// The part's place in a state comes from the freedom's value there, not
/// from a position line (cad-core-101 S5a): F1's ama beam, at rest on the
/// pod beam's right when deployed; folded (restated to the proa's V&S 27.8,
/// rulings on cad-core-104; cad-core-106), turned a quarter about the pod
/// beam's width, the fore-and-aft line, as it stands, and 1325 mm inboard
/// and 1325 mm down: on its side under the pod beam's end, touching it,
/// nothing moved fore and aft (y as deployed).
#[test]
fn f1_the_place_in_a_state_comes_from_the_value() {
    let r = report(F1);
    let deployed = section(&r, "boxes, deployed, taking proa.beam.folding");
    has_lines(
        &deployed,
        &["  proa.beam.folding.ama-beam  x 2400..4800  y 0..300  z 0..250"],
    );
    let folded = section(&r, "boxes, folded, taking proa.beam.folding");
    has_lines(
        &folded,
        &["  proa.beam.folding.ama-beam  x 2150..2400  y 0..300  z -2400..0"],
    );
}

/// A movement of several legs is said in the unit of its first; F1's
/// deployed and folded are its two ends.
#[test]
fn f1_the_freedom_reads_its_legs_in_the_movement() {
    let r = report(F1);
    let s = section(&r, "movement, when deployed, taking proa.beam.folding");
    has_lines(
        &s,
        &[
            "    fold        a freedom about the pod beam's width 90 deg, along its length -1325 mm, along its height -1325 mm; found held",
            "    met         require proa.beam-fold.fold :held :at 0 deg :when deployed: found held",
        ],
    );
}

/// F5's: two freedoms left, and the turn about the input's length driven
/// (`:driven`, cad-core-109; was `:carried`).
#[test]
fn f5_two_freedoms_left_and_one_driven_are_listed() {
    let r = report(F5);
    has_lines(
        &r,
        &[
            "  joint       shafts.cardan, shafts.output to shafts.input: leaves 2 freedoms, first-arm, about the input's width; second-arm, about the input's height; driven: drive",
        ],
    );
    // a plain joint its means place needs no landing (099, answer 3)
    assert!(
        !r.contains("`shafts.cardan`: where it lands is not said yet"),
        "{r}"
    );
}

/// F6's joints are clicks: each is listed with its pairing.
#[test]
fn f6_click_joints_are_listed_with_their_pairing() {
    let r = report(F6);
    has_lines(
        &r,
        &[
            "  joint       box.select, box.clutch.splines to box.shaft.splines, spline in spline: leaves 1 freedom, travel, along the shaft's length (+ toward its right), in steps; driven: drive",
            "  joint       box.first-on-shaft, box.first-gear.bore to box.shaft.first-seat, bore on journal: leaves 1 freedom, turn, about the shaft's length, all round",
        ],
    );
}

/// F3's inclined freedom reads its tilt.
#[test]
fn f3_an_inclined_freedom_reads_its_tilt() {
    let r = report(F3);
    has_lines(
        &r,
        &[
            "  joint       head.second-swivel, head.spindle-carrier to head.body: leaves 1 freedom, b, about the body's height tilted 45 deg toward its length (+ anticlockwise seen from above), all round",
        ],
    );
}

/// The count, checked once the brief is read (099, answer 5): fewer
/// freedoms said than left is an open question by name.
#[test]
fn a_freedom_not_said_is_an_open_question() {
    let brief = F5.replace(
        "define shafts.cardan.second-arm :kind freedom :about height\n",
        "",
    );
    let r = report(&brief);
    has_lines(
        &r,
        &["  `shafts.cardan` leaves 2 freedoms: the kind of 1 is not said"],
    );
}

/// `:freedoms ?` is allowed, and reads "at least" what is said under it.
#[test]
fn freedoms_not_known_read_at_least() {
    let brief = F2.replace(":freedoms 1 :on", ":freedoms ? :on");
    let r = report(&brief);
    assert!(
        r.contains("drive.azimuth, drive.duct to drive.pod: leaves at least 1 freedom, steer"),
        "{r}"
    );
}

/// The refusals of the form (099, answers 3 and 5, with the two rulings
/// of 20:23 and those 099 lists for S1), each at its line.
#[test]
fn the_form_refuses_what_it_cannot_read() {
    let azimuth = |line: &str| format!("{F2}{line}\n");
    let cases: Vec<(String, &str)> = vec![
        (
            F2.replace(":freedoms 1 :on", ":freedoms 7 :on"),
            "`:freedoms` is how many freedoms the joint leaves, 0 to 6, or `?`",
        ),
        (
            F2.replace(":freedoms 1 :on", ":freedoms 1 :allows turn :about z :on"),
            "say it once: `:freedoms`, and a freedom under it",
        ),
        (
            azimuth("connect drive.duct :to drive.pod :as second-joint :freedoms 1"),
            "`drive.second-joint` joins the parts `drive.azimuth` already joins as a joint: a pair has one joint; say its freedoms there",
        ),
        (
            azimuth("connect drive.azimuth :freedoms 2 :when x"),
            "`:freedoms` is said on the line that makes the connection",
        ),
        (
            azimuth(
                "connect drive.duct :to drive.pod :as mount\ndefine drive.mount.swing :kind freedom :about height",
            ),
            "`drive.mount` says no freedoms: say how many it leaves (`:freedoms 1`)",
        ),
        (
            azimuth("define drive.azimuth.tilt :kind freedom"),
            "a freedom says how it goes: `:about` a direction (a turn) or `:along` one (a slide), with its distance where it has one (`:along height 5800 mm`)",
        ),
        (
            azimuth("define drive.azimuth.tilt :kind freedom :about width :along height"),
            "a freedom of several legs gives each its distance, where the part ends from where it starts (`:about length 90 deg :along height 275 mm`): a leg with none is a freedom of its own",
        ),
        (
            azimuth("define drive.azimuth.angle :kind freedom :about width"),
            "`angle` is the joint's own measure, as `distance` is: name the freedom otherwise",
        ),
        (
            azimuth("define drive.azimuth.lift :kind freedom :along height :all-round"),
            "`:all-round` is a turn's: a slide has two ends",
        ),
        (
            azimuth("define drive.azimuth.tilt :kind freedom :about width :tilted 10 deg"),
            "`:tilted` leans the direction toward another extent of the part: say it, `:toward length`",
        ),
        (
            azimuth("define drive.azimuth.tilt :kind freedom :about width :off 2"),
            "a freedom is one of the joint's: no `:off`, `:spaced`, `:envelope`, `:offers`, `:on` or `:at`",
        ),
        (
            azimuth("define drive.azimuth.tilt :kind freedom :about z"),
            "a freedom's direction is the part's own, `length`, `width` or `height`",
        ),
        (
            azimuth("define drive.pod.tilt :kind part :all-round"),
            "`:all-round` is said on `define` only of a freedom",
        ),
        (
            azimuth(
                "define drive.azimuth.lift :kind freedom :along height\nlimit drive.azimuth.lift :at-most 30 deg",
            ),
            "`drive.azimuth.lift` is a slide: its limit is a length, not an angle",
        ),
        (
            azimuth("limit drive.azimuth.steer :at-most 30 deg"),
            "`drive.azimuth.steer` goes all round: it has no stop to limit",
        ),
        (
            azimuth("limit drive.azimuth.steer :from x :to y"),
            "`limit` takes no `:from`",
        ),
        // direction and distance (cad-core-101 S5a; the owner, 20:35 to 20:39)
        (
            azimuth("define drive.azimuth.lift :kind freedom :along path"),
            "`:along path` is gone: a movement with no single axis is several legs on the one freedom, each a direction and its distance (`:about length 90 deg :along height 275 mm`)",
        ),
        (
            azimuth("define drive.azimuth.lift :kind freedom :along height 30 deg"),
            "a slide's distance is a length, not an angle: `:along height 300 mm`",
        ),
        (
            azimuth("define drive.azimuth.tilt :kind freedom :about width 30 mm"),
            "a turn's distance is an angle, not a length: `:about width 30 deg`",
        ),
        (
            azimuth("define drive.azimuth.roll :kind freedom :about width 360 deg :all-round"),
            "`:all-round` goes all round: it has no distance",
        ),
        (
            azimuth(
                "define drive.azimuth.roll :kind freedom :about width 90 deg :along height 10 mm :all-round",
            ),
            "a freedom of several legs ends where its legs put it: no `:all-round`",
        ),
        (
            azimuth(
                "define drive.azimuth.roll :kind freedom :about width 90 deg :along height 10 mm :tilted 10 deg :toward length",
            ),
            "a freedom of several legs leans no leg: say a leaning leg by its components, or `:tilted` on a freedom of one leg",
        ),
        (
            azimuth(
                "define drive.azimuth.lift :kind freedom :along height 300 mm\nlimit drive.azimuth.lift :at-most 200 mm",
            ),
            "`drive.azimuth.lift` carries its distance, 300 mm from rest: a `limit` is for travel either side of rest, or a stop where no distance is said",
        ),
        (
            azimuth("define drive.pod.lift :kind part :along height 300 mm"),
            "a distance on `:along` is a freedom's: say it on `define <joint>.<name> :kind freedom`",
        ),
        (
            azimuth(
                "define drive.on :kind state\nconnect drive.azimuth :on top :from bottom :when on",
            ),
            "a joint's place in a state comes from its freedoms' values there (`require drive.azimuth.<freedom> :at <figure> :when <state>`): where it rests is said once, for every state",
        ),
        (
            azimuth(
                "define drive.on :kind state\ndefine drive.azimuth.roll :kind freedom :about width 90 deg :along height 10 mm\nrequire drive.azimuth.roll :at 5 mm :when on",
            ),
            "`drive.azimuth.roll` is said in the unit of its first leg, a turn: where it stands is an angle, not a length",
        ),
        (
            azimuth("limit drive.azimuth.angle :at-most 30 mm"),
            "`drive.azimuth.angle` is an angle: its limit is in deg",
        ),
        (
            azimuth("require drive.azimuth.steer :locked-to drive.pod"),
            "a freedom is held, set or driven: `:locked-to` is between parts",
        ),
        (
            azimuth("require drive.duct :held"),
            "a part is not held: hold a freedom of its joint (`require <joint>.<freedom> :held`)",
        ),
        (
            azimuth("define drive.on :kind state\nrequire drive.azimuth.steer :driven :when on"),
            "a freedom driven is driven in every state: no `:when`",
        ),
        (
            azimuth("require drive.azimuth.steer :driven :held"),
            "a freedom driven is not held: the joint takes the movement and passes it on",
        ),
        (
            azimuth("require drive.azimuth.steer :at 30 mm"),
            "`drive.azimuth.steer` is a turn: where it stands is an angle, not a length",
        ),
    ];
    for (brief, says) in cases {
        let all = refused(&brief).join("\n");
        assert!(
            all.contains(says),
            "wanted: {says}\ngot: {all}\nof:\n{brief}"
        );
    }
}

/// The count over: refused at the first freedom past it, with the means to
/// mend it (099, answer 5, `:carried` for "taken" as ruled at 20:23, the
/// word `:driven` since cad-core-109).
#[test]
fn more_freedoms_than_the_count_is_refused() {
    let brief = F5.replace("require shafts.cardan.drive :driven\n", "");
    let all = refused(&brief).join("\n");
    assert!(
        all.contains(
            "`shafts.cardan` leaves 2 freedoms, and 3 are defined under it, not driven: `first-arm`, `second-arm`, `drive`; say one is driven (`require … :driven`) or say `:freedoms 3`"
        ),
        "{all}"
    );
    let rigid = F2.replace(":freedoms 1 :on", ":freedoms 0 :on");
    let all = refused(&rigid).join("\n");
    assert!(
        all.contains("`drive.azimuth` leaves no freedom: `steer` is one, not driven"),
        "{all}"
    );
}

/// Nothing written before this row reads differently: a brief that says no
/// `:freedoms` has no movement section and no joint line.
#[test]
fn a_brief_with_no_joint_has_no_movement() {
    let plain = "define kit :kind product\ndefine kit.a :kind part :envelope 1 mm 1 mm 1 mm\ndefine kit.b :kind part :envelope 1 mm 1 mm 1 mm\nconnect kit.a :to kit.b :as ab :on top :from bottom\n";
    let r = report(plain);
    assert!(!r.contains("movement"), "{r}");
    assert!(!r.contains("  joint "), "{r}");
}

// ---------------------------------------------------------------------------
// S3: the seven kinds read
// ---------------------------------------------------------------------------

/// The fixtures that use the seven kinds the owner passed provisionally
/// read with no problem.
#[test]
fn the_seven_kinds_read() {
    for brief in [F1, F3, F4, F6, NOTHING] {
        report(brief);
    }
}

// ---------------------------------------------------------------------------
// S4: the derivation
// ---------------------------------------------------------------------------

/// F1 deployed: held by the sockets and the clamps; the linkage let go.
#[test]
fn f1_deployed_is_held_by_the_sockets_and_the_clamps() {
    let r = report(F1);
    // a brief with states: the joint moves state by state, and "every
    // state" is no state it stands in
    assert!(!r.contains("movement, every state"), "{r}");
    let s = section(&r, "movement, when deployed, taking proa.beam.folding");
    let j = joint(
        &s,
        "  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: met",
    );
    has_lines(
        &j,
        &[
            "    fold        a freedom about the pod beam's width 90 deg, along its length -1325 mm, along its height -1325 mm; found held",
            "                because `proa.fold-sockets`, journal in bore, 4 off on parallel axes, about the pod beam's length: leaves the slide along it",
            "                and `proa.fold-clamps`, clamp on clamp, 4 off, engaged: takes all six (from the table, not the geometry: a clamp engaged holds where it is set)",
            "    met         require proa.beam-fold.fold :held :at 0 deg :when deployed: found held",
        ],
    );
}

/// F1 folding and folded: the linkage alone, still considered.
#[test]
fn f1_folding_waits_on_the_linkage_considered() {
    let r = report(F1);
    let s = section(&r, "movement, when folding, taking proa.beam.folding");
    has_lines(
        &s,
        &[
            "  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, free here: not yet testable",
            "    fold        a freedom about the pod beam's width 90 deg, along its length -1325 mm, along its height -1325 mm; not yet testable: `proa.fold-linkage` is still considered (\"a Farrier-style linkage lifts the ama beam from its sockets and folds it up and under, the ama coming onto its side\")",
        ],
    );
    let s = section(&r, "movement, when folded, taking proa.beam.folding");
    has_lines(
        &s,
        &[
            "  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: not yet testable",
            "    not yet testable  require proa.beam-fold.fold :held :at 90 deg :when folded: `proa.fold-linkage` is still considered (\"a Farrier-style linkage lifts the ama beam from its sockets and folds it up and under, the ama coming onto its side\")",
        ],
    );
}

/// Nothing engaged: every means let go; six free, one intended.
#[test]
fn nothing_engaged_reads_six_free() {
    let r = report(NOTHING);
    let s = section(&r, "movement, when launching, taking proa.beam.folding");
    has_lines(
        &s,
        &[
            "  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, free here: not met",
            "    fold        a freedom about the pod beam's width 90 deg, along its length -1325 mm, along its height -1325 mm; found free",
            "    found       6 free: the ama beam is not attached to the pod beam: not met, 6 found, 1 intended",
            "    released    `proa.fold-sockets`, `proa.fold-clamps`, `proa.fold-linkage`: nothing engaged",
        ],
    );
}

/// F3: each swivel free while orienting, held by its clamp when set; the
/// inclined ring read about its own tilted axis.
#[test]
fn f3_each_swivel_is_free_orienting_and_held_when_set() {
    let r = report(F3);
    let s = section(&r, "movement, when orienting");
    let first = joint(
        &s,
        "  head.first-swivel, body to ram: leaves 1 freedom, free here: met",
    );
    has_lines(
        &first,
        &[
            "    a           a freedom about the ram's height, all round; found free",
            "    released    `head.first-clamp`",
        ],
    );
    assert!(
        first.contains("`head.first-ring`, journal in bore"),
        "{first}"
    );
    let second = joint(
        &s,
        "  head.second-swivel, spindle-carrier to body: leaves 1 freedom, free here: met",
    );
    has_lines(
        &second,
        &[
            "    b           a freedom about the body's height tilted 45 deg toward its length, all round; found free",
            "    released    `head.second-clamp`",
        ],
    );
    let s = section(&r, "movement, when compound");
    has_lines(
        &s,
        &[
            "  head.first-swivel, body to ram: leaves 1 freedom, held here: met",
            "    met         require head.first-swivel.a :held :at 30 deg :when compound: found held",
            "  head.second-swivel, spindle-carrier to body: leaves 1 freedom, held here: met",
            "    met         require head.second-swivel.b :held :at 90 deg :when compound: found held",
        ],
    );
}

/// F5: two turns left through the cross, and the drive driven through it.
#[test]
fn f5_the_cross_leaves_two_turns_and_carries_the_drive() {
    let r = report(F5);
    let s = section(&r, "movement, every state");
    let j = joint(
        &s,
        "  shafts.cardan, output to input: leaves 2 freedoms, free here: met",
    );
    has_lines(
        &j,
        &[
            "    first-arm   a freedom about the input's width; found free",
            "    second-arm  a freedom about the input's height; found free",
            "    drive       a freedom about the input's length, driven; found taken",
            "    met         require shafts.cardan.drive :driven: found taken",
        ],
    );
    assert!(j.contains("through `cross`"), "{j}");
}

/// F6: the clutch slides and carries the drive; the gear it is dogged to
/// is held, the other free.
#[test]
fn f6_the_dogs_engaged_decide_which_gear_is_held() {
    let r = report(F6);
    let s = section(&r, "movement, when first");
    let select = joint(
        &s,
        "  box.select, clutch to shaft: leaves 1 freedom, free here: met",
    );
    has_lines(
        &select,
        &[
            "    travel      a freedom along the shaft's length, in steps; found free",
            "    drive       a freedom about the shaft's length, driven; found taken",
            "    met         require box.select.drive :driven: found taken",
            "    met         require box.select.travel :at -8 mm :when first: within its limits",
        ],
    );
    let first = joint(
        &s,
        "  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, held here: met",
    );
    has_lines(
        &first,
        &[
            "    turn        a freedom about the shaft's length, all round; found held",
            "    met         require box.first-on-shaft.turn :held :when first: found held",
        ],
    );
    assert!(
        first.contains("through `clutch`: `box.first-dogs`, dog in dog"),
        "{first}"
    );
    let second = joint(
        &s,
        "  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met",
    );
    has_lines(&second, &["    released    `box.second-dogs`"]);
    let s = section(&r, "movement, when neutral");
    has_lines(
        &s,
        &[
            "  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, free here: met",
            "  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met",
        ],
    );
    let s = section(&r, "movement, when second");
    has_lines(
        &s,
        &[
            "  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, free here: met",
            "  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, held here: met",
        ],
    );
}

/// The contradiction: a taper said to slide. The table reads a taper
/// driven home as fixed (owner, 20:11), and the line says the cause is the
/// table's, not the parts' geometry.
#[test]
fn a_taper_said_to_slide_is_not_met_by_the_tables_reading() {
    let r = report(TAPER);
    let s = section(&r, "movement, every state");
    has_lines(
        &s,
        &[
            "  mill.quill, tool to spindle: leaves 1 freedom, free here: not met",
            "    feed        a freedom along the spindle's height; found taken: not met, it is meant to be free here",
            "                because `mill.tool-taper`, taper in taper, about the spindle's height: takes all six (from the table, not the geometry: a taper driven home is fixed, held one way along its axis)",
        ],
    );
}

// ---------------------------------------------------------------------------
// S5b (cad-core-101): limits and notes; and the terser cause, "released"
// that changes the verdict, a tilted face's slides in plain words
// ---------------------------------------------------------------------------

/// F4, the owner's test: hoisted, the sail's head is held, down by the
/// halyard made fast on the cleat, read in tension, up by nothing but where
/// it is set; its stops are judged from where it rests, the track's foot,
/// nought to the track's length less its own (rulings on cad-core-106,
/// cad-core-107); the halyard reaches. Lowered, the cleat let go, it is
/// free along the track.
#[test]
fn f4_the_halyard_holds_the_sail_hoisted() {
    let r = report(F4);
    let s = section(&r, "movement, when hoisted");
    has_lines(
        &s,
        &[
            "  rig.hoist, head to mast: leaves 1 freedom, held here: met",
            "    luff        a freedom along the mast's height 5600 mm; found held",
            "                because `rig.luff-track`, slideway in slideway, about the mast's height: leaves the slide along it",
            "    met         require rig.hoist.luff :held :at 5600 mm :when hoisted: found held",
            "    stops       0 mm and 5600 mm: the ends of `rig.mast.track`, 5800 mm long, less the 200 mm of `rig.head`: met",
            "    reach       `rig.halyard`, 14000 mm, runs 6709 mm from `rig.head.eye` over `rig.mast.sheave` to `rig.mast.cleat`: met",
            "    note        held one way by `rig.halyard-sheave` and `rig.halyard-cleat`: a rope holds only while it is in tension",
        ],
    );
    assert!(
        s.contains("`rig.halyard-cleat`, rope on cleat, engaged: takes all six (a rope, read in tension: it pulls, it does not push)"),
        "{s}"
    );
    let s = section(&r, "movement, when lowered");
    has_lines(
        &s,
        &[
            "  rig.hoist, head to mast: leaves 1 freedom, free here: met",
            "    luff        a freedom along the mast's height 5600 mm; found free",
            "    met         require rig.hoist.luff :at 0 mm :when lowered: within its limits",
            "    reach       `rig.halyard`, 14000 mm, runs 12301 mm from `rig.head.eye` over `rig.mast.sheave` to `rig.mast.cleat`: met",
            "    released    `rig.halyard-cleat`",
        ],
    );
    // the click puts the head at rest with its foot on the track's foot
    // (z 500, the track 500..6300); lowered, at nought, it stays there;
    // hoisted, 5600 mm up, its top is at the track's top
    has_lines(
        &section(&r, "boxes, lowered"),
        &["  rig.head  x -75..225  y 180..190  z 500..700"],
    );
    has_lines(
        &section(&r, "boxes, hoisted"),
        &["  rig.head  x -75..225  y 180..190  z 6100..6300"],
    );
}

/// A rope too short to reach is not met, by how much.
#[test]
fn a_rope_too_short_does_not_reach() {
    let brief = F4.replace(
        "define rig.halyard :kind part :envelope 14000 mm 8 mm 8 mm",
        "define rig.halyard :kind part :envelope 10000 mm 8 mm 8 mm",
    );
    let r = report(&brief);
    let s = section(&r, "movement, when lowered");
    has_lines(
        &s,
        &[
            "  rig.hoist, head to mast: leaves 1 freedom, free here: not met",
            "    reach       `rig.halyard`, 10000 mm, runs 12301 mm from `rig.head.eye` over `rig.mast.sheave` to `rig.mast.cleat`: not met, 2301 mm short",
        ],
    );
}

/// A slideway shorter than the travel intended stops it short.
#[test]
fn a_track_too_short_stops_the_travel() {
    let brief = F4.replace(
        ":about height :envelope 20 mm 30 mm 5800 mm",
        ":about height :envelope 20 mm 30 mm 4000 mm",
    );
    let r = report(&brief);
    has_lines(
        &section(&r, "movement, when hoisted"),
        &[
            "    stops       0 mm and 5600 mm: the ends of `rig.mast.track`, 4000 mm long, less the 200 mm of `rig.head`, stop it at 3800 mm of travel: not met",
        ],
    );
}

/// A slider that would go below where it rests, the track's start, is
/// stopped there (rulings on cad-core-106): its stops are nought to the
/// travel. A freedom written with no distance, bounded by its limits, so
/// the track's start is the end its own direction leaves from (cad-core-107
/// wrote this with a negative distance, which now rests at the far end:
/// rulings on cad-core-107, open question 1).
#[test]
fn a_slider_rests_at_its_track_s_start() {
    let brief = F4
        .replace(
            ":along height 5600 mm",
            ":along height\nlimit rig.hoist.luff :at-least -100 mm\nlimit rig.hoist.luff :at-most 5600 mm",
        )
        .replace(":held :at 5600 mm", ":held :at -100 mm");
    let r = report(&brief);
    has_lines(
        &section(&r, "movement, when hoisted"),
        &[
            "    stops       -100 mm and 5600 mm: the ends of `rig.mast.track`, 5800 mm long, less the 200 mm of `rig.head`, stop it at 0 mm, where it rests at the track's start: not met",
        ],
    );
}

/// A freedom written against its track's own direction rests at the far
/// end: the start is the end positive travel leaves from, by the freedom
/// (rulings on cad-core-107, open question 1). F4 written downward: the
/// head rests at the track's top, hoisted at nought, and comes down the
/// travel to the foot, lowered; its stops are the track's two ends.
#[test]
fn a_freedom_against_its_track_rests_at_the_far_end() {
    let brief = F4
        .replace(":along height 5600 mm", ":along height -5600 mm")
        .replace(
            ":held :at 5600 mm :when hoisted",
            ":held :at 0 mm :when hoisted",
        )
        .replace(":at 0 mm :when lowered", ":at -5600 mm :when lowered");
    let r = report(&brief);
    has_lines(
        &section(&r, "movement, when hoisted"),
        &[
            "    stops       -5600 mm and 0 mm: the ends of `rig.mast.track`, 5800 mm long, less the 200 mm of `rig.head`: met",
        ],
    );
    has_lines(
        &section(&r, "boxes, hoisted"),
        &["  rig.head  x -75..225  y 180..190  z 6100..6300"],
    );
    has_lines(
        &section(&r, "boxes, lowered"),
        &["  rig.head  x -75..225  y 180..190  z 500..700"],
    );
}

/// The slider's length along its track is its own side's envelope where
/// one is given, the whole part's where not (rulings on cad-core-107, open
/// question 2): the head's luff said 100 mm high, the travel is the
/// track's 5800 less those 100; the luff, centred on the head's front,
/// rests with its foot on the track's foot, so the head stands 50 mm below
/// (and 10 mm further out, the luff's own depth now standing between).
#[test]
fn a_slider_s_length_is_its_side_s_where_given() {
    let brief = F4
        .replace(
            "define rig.head.luff :kind interface :offers slideway :on front :about height",
            "define rig.head.luff :kind interface :offers slideway :on front :about height :envelope 20 mm 10 mm 100 mm",
        )
        .replace(":along height 5600 mm", ":along height 5700 mm")
        .replace(":held :at 5600 mm", ":held :at 5700 mm");
    let r = report(&brief);
    has_lines(
        &section(&r, "movement, when hoisted"),
        &[
            "    stops       0 mm and 5700 mm: the ends of `rig.mast.track`, 5800 mm long, less the 100 mm of `rig.head.luff`: met",
        ],
    );
    has_lines(
        &section(&r, "boxes, lowered"),
        &["  rig.head  x -75..225  y 190..200  z 450..650"],
    );
    has_lines(
        &section(&r, "boxes, hoisted"),
        &["  rig.head  x -75..225  y 190..200  z 6150..6350"],
    );
}

/// Stops the means say nothing of are not yet testable (F6's travel).
#[test]
fn stops_with_no_cause_in_the_means_are_not_yet_testable() {
    let r = report(F6);
    has_lines(
        &section(&r, "movement, when first"),
        &[
            "    stops       -8 mm and 8 mm: nothing in the means says what stops it: not yet testable",
        ],
    );
}

/// Held more than once: what each means takes less what all take (098,
/// answer 5): F1's sockets take five, its clamps six, all six.
#[test]
fn held_more_than_once_is_a_note() {
    let r = report(F1);
    has_lines(
        &section(&r, "movement, when deployed, taking proa.beam.folding"),
        &["    note        held more than once: 5 more than needed"],
    );
}

/// "Held more than once" is printed only where a freedom is held (ruling 3
/// on cad-core-106; cad-core-107): F4 hoisted, the head held, carries it;
/// lowered, free along the track, it does not; F6 in first, the first gear
/// held to the shaft carries it, the second, free on its journal, does not.
#[test]
fn held_more_than_once_only_where_a_freedom_is_held() {
    let note = "held more than once";
    let r = report(F4);
    assert!(section(&r, "movement, when hoisted").contains(note), "{r}");
    assert!(!section(&r, "movement, when lowered").contains(note), "{r}");
    let r = report(F6);
    let s = section(&r, "movement, when first");
    let held = joint(
        &s,
        "  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, held here: met",
    );
    assert!(held.contains(note), "{s}");
    let free = joint(
        &s,
        "  box.second-on-shaft, second-gear to shaft: leaves 1 freedom, free here: met",
    );
    assert!(!free.contains(note), "{s}");
    // in no fixture does a joint free here carry it
    for brief in [F1, F3, F4, F6, NOTHING, HATCH] {
        let r = report(brief);
        let mut free_here = false;
        for line in r.lines() {
            if line.starts_with("  ") && !line.starts_with("    ") {
                free_here = line.contains("free here");
            }
            assert!(!(free_here && line.contains(note)), "{line}\n{r}");
        }
    }
}

/// "released" lists only the means whose engaging would change the
/// verdict (rulings on cad-core-100, open question 4): folding, the clamps
/// would hold the fold; the sockets, beside a linkage still considered,
/// would leave it not yet testable, as it is.
#[test]
fn released_lists_only_what_would_change_the_verdict() {
    let r = report(F1);
    let s = section(&r, "movement, when folding, taking proa.beam.folding");
    has_lines(&s, &["    released    `proa.fold-clamps`"]);
    let s = section(&r, "movement, when deployed, taking proa.beam.folding");
    assert!(!s.contains("released"), "{s}");
}

/// A cause line names a direction once (cad-core-101, for terseness), and
/// a tilted face's slides are said in plain words (rulings on cad-core-100,
/// open question 5).
#[test]
fn a_cause_names_its_direction_once() {
    let r = report(F6);
    let s = section(&r, "movement, when first");
    assert!(
        s.contains("because `box.first-on-shaft`, bore on journal, about the shaft's length: leaves the turn about and the slide along it"),
        "{s}"
    );
    let r = report(F3);
    let s = section(&r, "movement, when orienting");
    assert!(
        s.contains("and `head.second-seat`, shoulder on face, about the body's height tilted 45 deg toward its length: leaves the turn about and the slides across it"),
        "{s}"
    );
    assert!(!r.contains("1 more"), "{r}");
}

/// A joint made to an assembly prints its `carried by` lines (rulings on
/// cad-core-100, deviation 7).
#[test]
fn a_joints_carriers_are_printed() {
    let brief = "define kit :kind product
define kit.base :kind part :envelope 100 mm 100 mm 100 mm
define kit.arm :kind assembly
define kit.arm.long :kind alternative
define kit.arm.long.link :kind part :envelope 300 mm 20 mm 20 mm
connect kit.arm :to kit.base :as swing :freedoms 1
define kit.swing.turn :kind freedom :about height :all-round
connect kit.swing :carried-by kit.arm.long.link :on top :from bottom
";
    let r = report(brief);
    assert!(
        r.lines()
            .any(|l| l.trim_start().starts_with("carried by kit.arm.long.link")),
        "{r}"
    );
}

// ---------------------------------------------------------------------------
// S6 (cad-core-101): the boxes from the intent
// ---------------------------------------------------------------------------

/// F3 set compound: the first swivel at 30 deg is no quarter turn, so the
/// body is not placed, and every means of the joint says why.
#[test]
fn f3_a_setting_not_a_quarter_turn_is_not_placed() {
    let r = report(F3);
    let s = section(&r, "boxes, compound");
    let why = "`head.first-swivel`: `head.first-swivel.a` at 30 deg is not a quarter turn: the boxes turn only by quarter turns";
    has_lines(
        &s,
        &[
            &format!("  not placed        head.body: {why}"),
            &format!("  not placed        head.first-ring: {why}"),
        ],
    );
    // vertical and horizontal, the first swivel at 0 deg: placed as at rest
    has_lines(
        &section(&r, "boxes, horizontal"),
        &["  head.body  x 25..375  y 25..375  z -300..0"],
    );
}

/// Two joints in series, each set a quarter turn: the second's direction
/// turns with the first, and the boxes compose them. Each turns about where
/// its joint lands (cad-core-106): the arm about the line up through the
/// middle of the base's top, its own centre line; the hand on a hinge along
/// the arm's front edge, a click on the hinge's two sides (ruling 4 on
/// cad-core-106; cad-core-107: a fixture is a thing that could be made), so
/// that rolled a quarter turn about the arm's length, the arm swung, it
/// stands up beside the arm, touching it along the hinge line, not in it
/// (cad-core-106's hand, rolled about its own underside's middle, stood
/// `x 200..220  y 150..250  z 120..180`, 30 mm into the arm).
#[test]
fn settings_in_series_compose() {
    let brief = "define kit :kind product
define kit.base :kind part :envelope 400 mm 400 mm 100 mm
define kit.arm :kind part :envelope 300 mm 100 mm 50 mm
define kit.arm.hinge :kind interface :offers hinge :on top :at 0 mm -50 mm :about length
define kit.hand :kind part :envelope 100 mm 60 mm 20 mm
define kit.hand.hinge :kind interface :offers hinge :on bottom :at 0 mm -30 mm :about length
define kit.rest :kind state
define kit.set :kind state
connect kit.arm :to kit.base :as swing :freedoms 1 :on top :from bottom
define kit.swing.turn :kind freedom :about height :all-round
require kit.swing.turn :at 90 deg :when set
connect kit.hand.hinge :to kit.arm.hinge :as wrist :freedoms 1
define kit.wrist.roll :kind freedom :about length :all-round
require kit.wrist.roll :at 90 deg :when set
";
    let r = report(brief);
    has_lines(
        &section(&r, "boxes, rest"),
        &[
            "  kit.arm  x 50..350  y 150..250  z 100..150",
            "  kit.hand  x 150..250  y 150..210  z 150..170",
        ],
    );
    has_lines(
        &section(&r, "boxes, set"),
        &[
            "  kit.arm  x 150..250  y 50..350  z 100..150",
            "  kit.hand  x 250..270  y 150..250  z 150..210",
        ],
    );
    assert!(
        !r.lines()
            .any(|l| l.starts_with("  overlap") && l.ends_with("kit.arm and kit.hand")),
        "{r}"
    );
}

/// A turn about a leaning direction: half a turn is a quarter-turn
/// arrangement and is placed; a quarter of one is not, and says why. The
/// head is on a hinge at its left-hand edge, a click on the hinge's two
/// sides, the line leaning through that edge where it stands on the base
/// (ruling 4 on cad-core-106; cad-core-107), and set, not held: a hinge
/// alone holds nothing. Over, half a turn about that line, it stands on its
/// end on the base, `x 100..150  y 150..250  z 100..300`, not in it
/// (cad-core-106's head, turned about its underside's middle, stood
/// `x 200..250  y 150..250  z 0..200`, 100 mm into the base).
#[test]
fn a_leaning_turn_is_placed_where_it_is_a_quarter_turn() {
    let brief = "define kit :kind product
define kit.base :kind part :envelope 400 mm 400 mm 100 mm
define kit.base.hinge :kind interface :offers hinge :on top :at -100 mm 0 mm :about height :tilted 45 deg :toward length
define kit.head :kind part :envelope 200 mm 100 mm 50 mm
define kit.head.hinge :kind interface :offers hinge :on bottom :at -100 mm 0 mm :about height :tilted 45 deg :toward length
define kit.up :kind state
define kit.over :kind state
define kit.half :kind state
connect kit.head.hinge :to kit.base.hinge :as swivel :freedoms 1
define kit.swivel.b :kind freedom :about height :tilted 45 deg :toward length :all-round
require kit.swivel.b :at 0 deg :when up
require kit.swivel.b :at 180 deg :when over
require kit.swivel.b :at 90 deg :when half
";
    let r = report(brief);
    has_lines(
        &section(&r, "boxes, up"),
        &["  kit.head  x 100..300  y 150..250  z 100..150"],
    );
    has_lines(
        &section(&r, "boxes, over"),
        &["  kit.head  x 100..150  y 150..250  z 100..300"],
    );
    assert!(
        !r.lines()
            .any(|l| l.starts_with("  overlap") && l.ends_with("kit.base and kit.head")),
        "{r}"
    );
    has_lines(
        &section(&r, "boxes, half"),
        &[
            "  not placed        kit.head: `kit.swivel`: `kit.swivel.b` at 90 deg is not a quarter turn: the boxes turn only by quarter turns",
        ],
    );
}

// ---------------------------------------------------------------------------
// S7 (cad-core-101): the old words read the derivation, in a brief that
// states a joint; `:allows` still read; a brief that states none as before
// ---------------------------------------------------------------------------

/// `:locked-to` across a joint's means is judged by the derivation: the
/// first gear is locked to the shaft in first, through the dogs and the
/// splines, and free to turn in neutral, by its bore.
#[test]
fn locked_to_reads_the_derivation() {
    let brief = format!(
        "{F6}require box.first-gear :locked-to box.shaft :when first\nrequire box.first-gear :locked-to box.shaft :when neutral\n"
    );
    let r = report(&brief);
    has_lines(
        &r,
        &[
            "  met               require box.first-gear :locked-to box.shaft :when first: nothing between them is free to move in this state, by `box.select`, `box.first-on-shaft`, `box.first-shoulders` and `box.first-dogs`",
            "  not met           require box.first-gear :locked-to box.shaft :when neutral: `box.first-gear` is free to move against `box.shaft` in this state: `box.first-on-shaft` and `box.first-shoulders` leave the turn about the shaft's length",
        ],
    );
}

/// The match line reads the pair by the table, not "rigid", where neither
/// side says the old word.
#[test]
fn the_match_line_reads_the_table() {
    let r = report(F6);
    has_lines(
        &r,
        &[
            "              matched so far: spline in spline, 1 to 1, by the table leaves the slide along it, nothing crosses; open: where `box.shaft.splines` sits on its part is not said",
        ],
    );
    assert!(!r.contains(", rigid,"), "{r}");
}

// ---------------------------------------------------------------------------
// S8 (cad-core-101): a freedom found that no stated intent covers
// ---------------------------------------------------------------------------

/// A shift lever hinged to F6's clutch, no joint stating it: the hinge
/// leaves a turn no intent covers, an open question, and the design does
/// not stand fixed (the owner, 20:11, answer 3).
#[test]
fn a_freedom_no_intent_covers_is_an_open_question() {
    let lever = "define box.lever :kind part :envelope 100 mm 20 mm 20 mm
define box.lever.pin :kind interface :offers hinge :about width
define box.clutch.fork :kind interface :offers hinge :about width
connect box.lever.pin :to box.clutch.fork :as fork-pin
";
    let r = report(&format!("{F6}{lever}"));
    has_lines(
        &r,
        &[
            "design  conceptual: 1 freedom no stated intent covers",
            "  `box.lever` is free against `box.clutch` when first, when neutral and when second: `box.fork-pin` leaves the turn about the clutch's width; no joint states it: say what it is meant to do (`connect … :freedoms`)",
        ],
    );
}

/// Only in a brief that states a joint (099, answer 6, S8): a brief that
/// states none reads as it did, its hinge no question, its design fixed.
#[test]
fn a_brief_with_no_joint_is_not_asked() {
    let brief = "define kit :kind product
define kit.a :kind part :envelope 100 mm 100 mm 100 mm
define kit.b :kind part :envelope 100 mm 100 mm 100 mm
define kit.a.pin :kind interface :offers hinge :on top :about width
define kit.b.eye :kind interface :offers hinge :on bottom :about width
connect kit.b.eye :to kit.a.pin :as hinge
";
    let r = report(brief);
    assert!(r.contains("design  outline"), "{r}");
    assert!(!r.contains("no joint states it"), "{r}");
}

// ---------------------------------------------------------------------------
// cad-core-106 S1: a turn is about the line through where the joint lands
// (the owner, 2026-12-16 22:06)
// ---------------------------------------------------------------------------

/// The hatch, 600 mm by 400 mm by 20 mm, shut on a coaming 600 by 400 by
/// 100, hinged at the right-hand edge of each (x 600, z 100). Opened a
/// quarter turn about the coaming's width, it turns about the hinge, as a
/// door does: it stands on the hinge's line, its underside toward the
/// opening, x 600..620, z 100..700. Turned about its own centre, as the
/// boxes turned it before, it stood x 290..310, z -190..410, half of it
/// down through the coaming: wrong.
#[test]
fn a_hatch_turns_about_its_hinge() {
    let r = report(HATCH);
    has_lines(
        &section(&r, "boxes, shut"),
        &[
            "  deck.coaming  x 0..600  y 0..400  z 0..100",
            "  deck.hatch  x 0..600  y 0..400  z 100..120",
        ],
    );
    let open = section(&r, "boxes, open");
    has_lines(&open, &["  deck.hatch  x 600..620  y 0..400  z 100..700"]);
    // not about the hatch's own centre
    assert!(
        !open.contains("  deck.hatch  x 290..310  y 0..400  z -190..410"),
        "{open}"
    );
    assert!(!open.contains("overlap"), "{open}");
}

/// Where the joint has no landing yet, the line its turn is about is not
/// said, and the part is not placed where it is turned, saying why: the
/// hatch's joint written between the parts, with no `:on`, the hinge a means
/// of it (the owner, 2026-12-16 22:06). Shut, at 0 deg, it is not turned
/// and stands where the hinge puts it.
#[test]
fn a_turn_with_no_landing_is_not_placed() {
    let brief = HATCH
        .replace(
            "connect deck.hatch.hinge :to deck.coaming.hinge :as lid :freedoms 1",
            "connect deck.hatch :to deck.coaming :as lid :freedoms 1\nconnect deck.hatch.hinge :to deck.coaming.hinge :as hinge-pin",
        );
    let r = report(&brief);
    has_lines(
        &section(&r, "boxes, open"),
        &[
            "  not placed        deck.hatch: `deck.lid`: where it lands is not said yet: a turn is about the line through the place where its two parts meet",
        ],
    );
    has_lines(
        &section(&r, "boxes, shut"),
        &["  deck.hatch  x 0..600  y 0..400  z 100..120"],
    );
}

// ---------------------------------------------------------------------------
// cad-core-109 S5: `:serves <joint> [<joint> …]`, on an interface's define
// and on a connection that is a means (rulings on cad-core-102 and its R2;
// on cad-core-108): the derivation takes the stated joints where given and
// finds them by their ends where not; a stated one the ends contradict is
// reported in the movement section, not refused
// ---------------------------------------------------------------------------

/// Every movement section of a report, in order.
fn movements(report: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in report.lines() {
        if !line.starts_with(' ') {
            inside = line.starts_with("movement, ");
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Each `from` replaced by `to`, once each, every one found.
fn said(brief: &str, edits: &[(&str, &str)]) -> String {
    let mut out = brief.to_owned();
    for (from, to) in edits {
        assert!(out.contains(from), "no `{from}` in\n{out}");
        out = out.replacen(from, to, 1);
    }
    out
}

/// F1 with what each means serves stated: the sockets' interface, the
/// clamps and the linkage serve the fold.
fn f1_served() -> String {
    said(
        F1,
        &[
            (
                "define proa.beam.folding.pod-beam.sockets :kind interface :offers bore :on right :off 4 :about length",
                "define proa.beam.folding.pod-beam.sockets :kind interface :offers bore :on right :off 4 :about length :serves proa.beam-fold",
            ),
            (":as fold-clamps", ":as fold-clamps :serves proa.beam-fold"),
            (
                ":as fold-linkage",
                ":as fold-linkage :serves proa.beam-fold",
            ),
        ],
    )
}

/// F4 with the halyard's three connections and the luff's track saying they
/// serve the hoist, the cleat's by its tail.
fn f4_served() -> String {
    said(
        F4,
        &[
            (":as luff-track", ":as luff-track :serves rig.hoist"),
            (
                ":as halyard-shackle",
                ":as halyard-shackle :serves rig.hoist",
            ),
            (":as halyard-sheave", ":as halyard-sheave :serves rig.hoist"),
            (
                "define rig.halyard.tail :kind interface :offers rope",
                "define rig.halyard.tail :kind interface :offers rope :serves rig.hoist",
            ),
        ],
    )
}

/// F6 with each dog's and shoulder's joints said: the first dogs serve the
/// selector and the first gear, the second the selector and the second gear
/// (the dogs serve two joints: receipt cad-core-102, answer 2); each gear's
/// shoulders its own gear, the first by its faces' interface.
fn f6_served() -> String {
    said(
        F6,
        &[
            (
                ":as first-dogs",
                ":as first-dogs :serves box.select box.first-on-shaft",
            ),
            (
                ":as second-dogs",
                ":as second-dogs :serves box.select box.second-on-shaft",
            ),
            (
                "define box.first-gear.faces :kind interface :offers face :off 2 :about length",
                "define box.first-gear.faces :kind interface :offers face :off 2 :about length :serves box.first-on-shaft",
            ),
            (
                ":as second-shoulders",
                ":as second-shoulders :serves box.second-on-shaft",
            ),
        ],
    )
}

/// Stated as the ends find them, the joints each means serves change
/// nothing: F1, F4 and F6 give the same movement, state by state, line for
/// line; and written nested, read back, the same again.
#[test]
fn serves_stated_as_the_ends_find_them_reads_the_same() {
    use cad_vocab::api::brief::print::in_nested_form;
    let lex = Lexicon::base().unwrap();
    for (name, plain, served) in [
        ("F1", F1, f1_served()),
        ("F4", F4, f4_served()),
        ("F6", F6, f6_served()),
    ] {
        let before = movements(&report(plain));
        assert!(!before.is_empty(), "{name}");
        assert_eq!(movements(&report(&served)), before, "{name}");
        let (nested, _) = in_nested_form(&served, &lex);
        assert!(nested.contains(":serves "), "{name}\n{nested}");
        // nested, a requirement moved into its freedom is listed where it
        // sits: the same lines (receipt cad-core-102, answer 3, point 1)
        let lines = |m: &str| {
            let mut v: Vec<String> = m.lines().map(str::to_owned).collect();
            v.sort();
            v
        };
        assert_eq!(
            lines(&movements(&report(&nested))),
            lines(&before),
            "{name} nested\n{nested}"
        );
    }
}

/// Where a means says the joints it serves, the derivation takes them:
/// the first dogs said to serve the second gear and not the first, the
/// first gear is no longer held when first, though the dogs are engaged.
#[test]
fn the_stated_joints_are_taken_where_given() {
    let wrong = said(
        F6,
        &[(
            ":as first-dogs",
            ":as first-dogs :serves box.second-on-shaft",
        )],
    );
    let r = report(&wrong);
    let s = section(&r, "movement, when first");
    let first = joint(
        &s,
        "  box.first-on-shaft, first-gear to shaft: leaves 1 freedom, held here: not met",
    );
    has_lines(
        &first,
        &[
            "    turn        a freedom about the shaft's length, all round; found free: not met, it is meant to be held here",
            "    not met     require box.first-on-shaft.turn :held :when first: found free",
        ],
    );
    assert!(!first.contains("box.first-dogs"), "{first}");
}

/// A stated joint the ends contradict is reported in the movement section,
/// and not counted: the pod beam's root on the hull said to serve the fold,
/// which lies on no way from the ama beam to the pod beam.
#[test]
fn a_stated_joint_the_ends_contradict_is_reported() {
    let rooted = said(
        F1,
        &[(
            "define proa.beam.folding.ama-beam :kind part :envelope 2400 mm 300 mm 250 mm\n",
            "define proa.beam.folding.ama-beam :kind part :envelope 2400 mm 300 mm 250 mm\ndefine proa.hull :kind part :envelope 11900 mm 2440 mm 1890 mm\n",
        )],
    ) + "connect proa.beam.folding.pod-beam :to proa.hull :as beam-root :on right :from left :serves proa.beam-fold\n";
    let r = report(&rooted);
    let s = section(&r, "movement, when deployed, taking proa.beam.folding");
    let fold = joint(
        &s,
        "  proa.beam-fold, ama-beam to pod-beam: leaves 1 freedom, held here: met",
    );
    has_lines(
        &fold,
        &[
            "    serves      `proa.beam-root` says it serves `proa.beam-fold`, and lies on no way from `proa.beam.folding.ama-beam` to `proa.beam.folding.pod-beam`: not counted",
        ],
    );
    // the verdicts are F1's
    let plain = section(
        &report(F1),
        "movement, when deployed, taking proa.beam.folding",
    );
    for l in plain.lines() {
        assert!(fold.contains(l) || !l.starts_with("    "), "{l}\n{fold}");
    }
}

/// Each refusal, at its line: `:serves` on a part, on a joint, naming no
/// joint declared above it, or naming one twice.
#[test]
fn serves_is_refused_where_it_cannot_be_read() {
    for (edit, says) in [
        (
            (
                "define rig.head :kind part :envelope 300 mm 10 mm 200 mm",
                "define rig.head :kind part :envelope 300 mm 10 mm 200 mm :serves rig.hoist",
            ),
            "`:serves` is said on an interface's `define` or on the line that makes a connection that is a means: the joints it serves, by their paths",
        ),
        (
            (
                ":as hoist :freedoms 1",
                ":as hoist :freedoms 1 :serves rig.hoist",
            ),
            "a joint is intent, and no one's means: `:serves` is said on a means",
        ),
        (
            (
                ":as halyard-sheave",
                ":as halyard-sheave :serves rig.halyard",
            ),
            "`:serves` names the joints it serves, each declared above it: `rig.halyard` is no joint",
        ),
        (
            (
                ":as halyard-sheave",
                ":as halyard-sheave :serves rig.hoist rig.hoist",
            ),
            "`rig.hoist` is said twice in `:serves`",
        ),
    ] {
        let p = refused(&said(F4, &[edit]));
        assert!(p.iter().any(|x| x.ends_with(says)), "{says}\n{p:#?}");
    }
}

// ---------------------------------------------------------------------------
// cad-core-109 S6: `--trail <path>` (rulings on cad-core-102, question 7):
// each encloser up to its capability's `:provides`, each step's
// `:rests-on`, and what it serves
// ---------------------------------------------------------------------------

/// F1, its `:serves` said, the module resting on the proa's 27 and the
/// folding alternative on 27.8 (the fold, V&S 27.8).
fn f1_trailed() -> String {
    said(
        &f1_served(),
        &[
            (
                ":provides \"holds the ama to the hull\"",
                ":provides \"holds the ama to the hull\" :rests-on \"27\"",
            ),
            (
                "define proa.beam.folding :kind alternative",
                "define proa.beam.folding :kind alternative :rests-on \"27.8\"",
            ),
        ],
    )
}

fn trail(brief: &str, path: &str) -> String {
    use cad_vocab::api::brief::print::{Asking, listed};
    let r = checked(brief);
    assert!(r.problems().is_empty(), "{:?}", problems(&r));
    listed(&r, &Asking::Trail(path.to_owned())).unwrap()
}

/// An interface's trail: itself, its part, its alternative and its module,
/// where the capability's `:provides` ends it; each step's sections, said
/// or inherited by its path; and what it serves, as said.
#[test]
fn a_trail_runs_up_to_the_capability() {
    let t = trail(&f1_trailed(), "proa.beam.folding.pod-beam.sockets");
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(
        lines,
        [
            "trail  proa.beam.folding.pod-beam.sockets",
            "  interface    proa.beam.folding.pod-beam.sockets, line 19: rests on 27.8, by its path from `proa.beam.folding`; serves `proa.beam-fold`, as said",
            "  part         proa.beam.folding.pod-beam, line 6: rests on 27.8, by its path from `proa.beam.folding`",
            "  alternative  proa.beam.folding, line 5: rests on 27.8",
            "  module       proa.beam, line 4: provides \"holds the ama to the hull\"; rests on 27",
        ],
        "{t}"
    );
}

/// A connection's trail: it sits at the product's level, so the product
/// ends it; what it serves as said, or as its ends find it; a joint is
/// intent; a path the brief does not have is said so.
#[test]
fn a_connection_s_trail_says_what_it_serves() {
    let brief = said(
        &f1_trailed(),
        &[(
            ":as fold-linkage :serves proa.beam-fold",
            ":as fold-linkage",
        )],
    );
    let t = trail(&brief, "proa.fold-clamps");
    assert!(
        t.contains("  connection   proa.fold-clamps, line 24: rests on nothing said; serves `proa.beam-fold`, as said\n"),
        "{t}"
    );
    assert!(t.ends_with("  product      proa\n"), "{t}");
    let t = trail(&brief, "proa.fold-linkage");
    assert!(
        t.contains("serves `proa.beam-fold`, found by its ends\n"),
        "{t}"
    );
    let t = trail(&brief, "proa.beam-fold");
    assert!(t.contains("a joint, intent: no one's means\n"), "{t}");
    let t = trail(&brief, "proa.beam.nothing");
    assert_eq!(
        t,
        "trail  proa.beam.nothing\n  none: `proa.beam.nothing` is no node or connection of `proa`\n"
    );
}

// ---------------------------------------------------------------------------
// cad-core-111 S1: `:locked-to` across a joint free with no means said
// (rulings on cad-core-110, question 2)
// ---------------------------------------------------------------------------

/// cad-core-110's LOCKED, its socket written as a joint: a beam socketed to
/// a hull, its turn held sailing and trailering and free folding, no means
/// said; an ama on the beam, let go trailering.
const LOCKED_JOINT: &str = "define  rig :kind product
define  rig.sailing :kind state
define  rig.folding :kind state
define  rig.trailering :kind state
define  rig.hull :kind part :envelope 4000 mm 1000 mm 500 mm
define  rig.beam :kind part :envelope 200 mm 2000 mm 200 mm
define  rig.ama  :kind part :envelope 3000 mm 400 mm 400 mm
define  rig.stay :kind part :envelope 100 mm 100 mm 100 mm
connect rig.beam :to rig.hull :as socket :freedoms 1 :on back :from front
define rig.socket.turn :kind freedom :about height
require rig.socket.turn :held :when sailing
require rig.socket.turn :held :when trailering
connect rig.ama :to rig.beam :as ama-socket :on back :from front
connect rig.ama-socket :released :when trailering
require rig.ama :locked-to rig.hull
require rig.stay :locked-to rig.hull :when sailing
";

/// The lines of the boxes section headed `header` that judge a
/// requirement.
fn locked_lines(report: &str, header: &str) -> Vec<String> {
    section(report, header)
        .lines()
        .filter(|l| l.contains(":locked-to"))
        .map(str::to_owned)
        .collect()
}

/// `:locked-to` across a joint whose freedom is free in the state and has
/// no means said reads not yet testable, as the derivation does, never met;
/// where the freedom is held, or a connection is let go, it reads as
/// before.
#[test]
fn locked_to_across_a_free_joint_with_no_means_is_not_yet_testable() {
    let r = report(LOCKED_JOINT);
    assert_eq!(
        locked_lines(&r, "boxes, folding"),
        [
            "  not yet testable  require rig.ama :locked-to rig.hull: across `rig.socket`, free in this state: no means said: `rig.socket` places the beam and says no interface"
        ],
        "{r}"
    );
    // and the derivation says the same of the joint
    has_lines(
        &section(&r, "movement, when folding"),
        &["  rig.socket, beam to hull: leaves 1 freedom, free here: not yet testable"],
    );
    assert_eq!(
        locked_lines(&r, "boxes, sailing"),
        [
            "  met               require rig.ama :locked-to rig.hull: nothing between them is free to move in this state",
            "  not yet testable  require rig.stay :locked-to rig.hull :when sailing: nothing joins `rig.stay` to `rig.hull` in this state: how it is held is not said yet",
        ],
        "{r}"
    );
    assert_eq!(
        locked_lines(&r, "boxes, trailering"),
        [
            "  not met           require rig.ama :locked-to rig.hull: let go in this state: `rig.ama-socket` is released"
        ],
        "{r}"
    );
}

// ---------------------------------------------------------------------------
// cad-core-111 S3: a joint's value moves the part that carries it (rulings on
// cad-core-110, question 3)
// ---------------------------------------------------------------------------

/// An arm socketed to a base, carried by a link in one alternative and by a
/// root in the other; its turn held deployed and a quarter turn stowed; a
/// carrier line said `:when stowed` says only which part carries there.
const CARRIED: &str = "define  rig :kind product
define  rig.deployed :kind state
define  rig.stowed :kind state
define  rig.base :kind part :envelope 1000 mm 1000 mm 100 mm
define  rig.arm :kind assembly
define  rig.arm.short :kind alternative
define  rig.arm.short.link :kind part :envelope 200 mm 400 mm 100 mm
define  rig.arm.long :kind alternative
define  rig.arm.long.root :kind part :envelope 300 mm 200 mm 100 mm
define  rig.arm.long.tip :kind part :envelope 200 mm 600 mm 100 mm
prefer  rig.arm.long
connect rig.arm :to rig.base :as arm-socket :freedoms 1
define  rig.arm-socket.turn :kind freedom :about height
require rig.arm-socket.turn :held :when deployed
require rig.arm-socket.turn :at 90 deg :when stowed
connect rig.arm-socket :carried-by rig.arm.short.link :on top :from bottom :at 0 mm 0 mm
connect rig.arm-socket :carried-by rig.arm.long.root :on top :from bottom :at 0 mm 100 mm
connect rig.arm-socket :carried-by rig.arm.long.root :when stowed
connect rig.arm.long.tip :to rig.arm.long.root :as elbow :on back :from front
";

/// The value turns the carrier taken, in each alternative, about where the
/// joint lands, as it turns a part joined directly; deployed, it stands
/// where its carrier line puts it.
#[test]
fn a_joint_s_value_moves_the_part_that_carries_it() {
    let r = report(CARRIED);
    has_lines(
        &section(&r, "boxes, deployed, taking rig.arm.long"),
        &["  rig.arm.long.root  x 350..650  y 500..700  z 100..200"],
    );
    has_lines(
        &section(&r, "boxes, stowed, taking rig.arm.long"),
        &[
            "  rig.arm.long.root  x 400..600  y 450..750  z 100..200",
            "  places            rig.arm-socket: rig.arm.long.root",
        ],
    );
    has_lines(
        &section(&r, "boxes, deployed, taking rig.arm.short"),
        &["  rig.arm.short.link  x 400..600  y 300..700  z 100..200"],
    );
    has_lines(
        &section(&r, "boxes, stowed, taking rig.arm.short"),
        &["  rig.arm.short.link  x 300..700  y 400..600  z 100..200"],
    );
}
