//! T8.9 (cad-core-043): a travel that opens a loop is a failure.
//! The loop's mates are verified at each end of every travel (the stations
//! the sweep reads); a mate not met there fails the build, named, with its
//! gap. It is not refused at check: whether a loop opens is the positions'
//! to say. A travel on a part in no loop, and one that keeps its loop
//! closed, build as before.
//!
//! The four-bar is cad-core-042's: ground O1 (0,0) – O2 (200,0); crank O1 –
//! P (0,100); coupler P – Q (200,150); rocker O2 – Q; each pin axis on axis
//! with a face on a face (revolute). The sources are written under
//! `target/` by the test; nothing here is kept as a design.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)] // AGENTS rule 7: test code

use std::path::{Path, PathBuf};

use cad_engine::api::{
    build::build_file,
    outcome::{Outcome, Status},
};

/// A plate drawn where it stands, from its corner, raised from its level,
/// a pivot bored at each of its centres, the first and (where two) the
/// second; its top and underside offered as faces.
fn bar(corner: (i32, i32), w: i32, h: i32, level: i32, centres: &[(i32, i32)]) -> String {
    let top = level + 10;
    let mut s = format!(
        "library \"fittings.cad\"\n\
         8000 kg/m3 density\n\
         flat-plate :level {level} mm :corner {} mm {} mm :w {w} mm :h {h} mm :thick 10 mm :as plate\n",
        corner.0, corner.1
    );
    for (name, (x, y)) in ["first", "second"].iter().zip(centres) {
        s.push_str(&format!(
            "pin-bores :level {top} mm :centres {x} mm {y} mm :dia Ø10 mm :as {name}-bored\n\
             {name}-bored walls-of expose :kind axis :as {name}\n"
        ));
    }
    s.push_str(
        "plate top-of expose :kind face :as top\n\
         plate bottom-of expose :kind face :as underside\n",
    );
    s
}

/// The parts, each written to its own file, and the assembly's source from
/// `body`; built, its variants each an outcome of its own.
fn build(case: &str, parts: &[(&str, String)], body: &str) -> Outcome {
    let dir = PathBuf::from(format!("target/loop-travel/{case}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/proa");
    std::fs::copy(examples.join("fittings.cad"), dir.join("fittings.cad")).unwrap();
    let mut src = String::new();
    for (name, part) in parts {
        std::fs::write(dir.join(format!("{name}.cad")), part).unwrap();
        src.push_str(&format!("part \"{name}.cad\" :as {name}\n"));
    }
    src.push_str(body);
    std::fs::write(dir.join(format!("{case}.cad")), &src).unwrap();
    build_file(&dir.join(format!("{case}.cad")), &dir.join("out"))
}

fn ground_bar() -> (&'static str, String) {
    (
        "ground-bar",
        bar((-20, -20), 240, 40, 0, &[(0, 0), (200, 0)]),
    )
}

fn crank() -> (&'static str, String) {
    ("crank", bar((-20, -20), 40, 140, 10, &[(0, 0), (0, 100)]))
}

/// The ground, and the crank pinned on it at O1.
const CRANK_ON_GROUND: &str = "ground-bar instance :as ground-1\n\
     ground-1 ground\n\
     crank instance :as crank-1\n\
     crank-1.first ground-1.first mate :as crank-pin\n\
     crank-1.underside ground-1.top mate :as crank-on-ground\n";

/// The crank's travel, 0 to 30 deg about its pin.
const CRANK_TRAVEL: &str = "crank-1 place :travel 0 deg 30 deg\n";

fn why(o: &Outcome) -> String {
    format!("{:?}", o.failures())
}

/// The four-bar's crank travelled 30 deg: the tree carries the coupler with
/// the crank and leaves the rocker, so at 30 deg the loop's pin is 129.41
/// mm apart (cad-core-042, 1b). The build fails there, naming the mate and
/// stating the gap; the 0 deg end, where the loop is closed, says nothing.
#[test]
#[ignore = "T8.9 (cad-core-043) slice 1: red observed (the build passes, Built, no failure); un-ignored with the verification"]
fn a_travel_that_opens_the_four_bar_fails_with_the_gap() {
    let o = build(
        "four-bar",
        &[
            ground_bar(),
            crank(),
            (
                "rocker",
                bar((180, -20), 40, 190, 10, &[(200, 0), (200, 150)]),
            ),
            (
                "coupler",
                bar((-20, 80), 240, 90, 20, &[(0, 100), (200, 150)]),
            ),
        ],
        &format!(
            "{CRANK_ON_GROUND}\
             rocker instance :as rocker-1\n\
             rocker-1.first ground-1.second mate :as rocker-pin\n\
             rocker-1.underside ground-1.top mate :as rocker-on-ground\n\
             coupler instance :as coupler-1\n\
             coupler-1.first crank-1.second mate :as coupler-pin\n\
             coupler-1.underside crank-1.top mate :as coupler-on-crank\n\
             coupler-1.second rocker-1.second mate :as loop-pin\n\
             coupler-1.underside rocker-1.top mate :as loop-on-rocker\n\
             {CRANK_TRAVEL}"
        ),
    );
    assert_eq!(o.status(), Status::Failed, "{}", why(&o));
    let failures = why(&o);
    // one failure: the loop's pin at the 30 deg end, and nothing else (the
    // face on the rocker stays met: the turn is in its plane)
    assert_eq!(o.failures().len(), 1, "{failures}");
    assert!(failures.contains("LoopOpen"), "{failures}");
    assert!(failures.contains("\"loop-pin\""), "{failures}");
    assert!(failures.contains("\"crank-1\""), "{failures}");
    assert!(failures.contains("30 deg"), "{failures}");
    assert!(failures.contains("the two axes are 129.41"), "{failures}");
    assert!(!failures.contains("loop-on-rocker"), "{failures}");
}

/// The same crank with nothing closing a loop through it (the coupler and
/// the rocker left off): its travel builds as before, the crank carried to
/// 30 deg, no failure.
#[test]
fn a_travel_on_a_part_in_no_loop_is_unchanged() {
    let o = build(
        "open-chain",
        &[ground_bar(), crank()],
        &format!("{CRANK_ON_GROUND}{CRANK_TRAVEL}"),
    );
    assert_eq!(o.status(), Status::Built, "{}", why(&o));
    let ends = &o.assembly().unwrap().travel;
    assert_eq!(ends.len(), 2);
    for t in ends {
        assert!(t.not_swept.is_none() && t.interferes.is_empty(), "{t:?}");
    }
}

/// A loop the travel keeps closed: a bracket grounded over O1, its bore on
/// the crank's pin axis, so the crank's pin runs in two grounded bores (the
/// leadscrew's shape, T6.3). The bracket's mate closes the loop through the
/// ground; turned about that axis, the crank keeps it met at both ends, and
/// the build passes.
#[test]
fn a_travel_that_keeps_its_loop_closed_passes() {
    let o = build(
        "held-twice",
        &[
            ground_bar(),
            crank(),
            ("bracket", bar((-20, -20), 40, 40, 30, &[(0, 0)])),
        ],
        &format!(
            "{CRANK_ON_GROUND}\
             bracket instance :as bracket-1\n\
             bracket-1 ground\n\
             crank-1.first bracket-1.first mate :as crank-in-bracket\n\
             {CRANK_TRAVEL}"
        ),
    );
    assert_eq!(o.status(), Status::Built, "{}", why(&o));
    let a = o.assembly().unwrap();
    let state = |name: &str| a.mates.iter().find(|m| m.name == name).map(|m| m.state);
    assert_eq!(state("crank-in-bracket"), Some("consistent"));
    assert_eq!(a.travel.len(), 2);
    for t in &a.travel {
        assert!(t.not_swept.is_none() && t.interferes.is_empty(), "{t:?}");
    }
}

// The dog row's parts (T7.5b, `dog_row.rs`): a frame, a countershaft in it,
// two wheels loose on the shaft, and a sleeve keyed to it between them, a dog
// ring at each of its ends; without the input pinion, which this test does
// not need.
const FRAME: &str = "xy sketch profile :at 0 mm
  -20 mm 0 mm at Ø80 mm shoulder :as back
  20 mm journal :as rim
  Ø0 mm shoulder :as front
  -20 mm 0 mm at line :as axis
end-sketch
profile revolve :about x :as block
block.front face-of sketch counter-hole :at 0 mm
  origin Ø12 mm circle
end-sketch
counter-hole 15 mm to-depth pocket :as counter-seated
block.front face-of sketch input-hole :at 0 mm
  24 mm 0 mm at Ø12 mm circle
end-sketch
input-hole 15 mm to-depth pocket :as input-seated
block.front face-of expose :kind face :as floor
counter-seated walls-of expose :kind bore :nominal Ø12 mm :fit H7 :as counter-seat
input-seated walls-of expose :kind bore :nominal Ø12 mm :fit H7 :as input-seat
";

const COUNTER: &str = "xy sketch profile :at 0 mm
  origin Ø12 mm shoulder :as foot-end
  15 mm journal :as foot
  Ø16 mm shoulder :as collar-under
  3 mm journal :as collar
  Ø12 mm shoulder :as collar-top
  42 mm journal :as run
  Ø16 mm shoulder :as stop
  3 mm journal :as end-collar
  Ø0 mm shoulder :as end
  origin line :as axis
end-sketch
profile revolve :about x :as shaft
xy sketch keyway :at 6 mm
  20 mm -2 mm at 32 mm 4 mm rect
end-sketch
keyway 2 mm to-depth pocket :as keyed
shaft.foot face-of expose :kind journal :nominal Ø12 mm :fit g6 :as foot
shaft.collar-under face-of expose :kind face :as collar-face
shaft.run face-of expose :kind journal :nominal Ø12 mm :fit g6 :as run
shaft.collar-top face-of expose :kind face :as wheel-seat
shaft.stop face-of expose :kind face :as wheel-stop
keyed floor-of expose :kind face :as flat
";

const WHEEL: &str = "xy sketch profile :at 0 mm
  origin Ø33.6 mm shoulder :as side-1
  8 mm journal :as rim
  Ø0 mm shoulder :as side-2
  origin line :as axis
end-sketch
profile revolve :about x :as blank
xy sketch bore-section :at 0 mm
  -1 mm 0 mm at Ø12 mm shoulder :as mouth
  10 mm journal :as bore
  Ø0 mm shoulder :as past
  -1 mm 0 mm at line :as bore-axis
end-sketch
bore-section groove :about x :as bored
bored.bore face-of expose :kind bore :nominal Ø12 mm :fit H7 :as bore
blank.side-1 face-of expose :kind face :as side
blank.rim face-of expose :kind gear :pcd Ø32 mm :teeth 40 off :as teeth
blank.side-2 face-of expose :kind dog :as dogs
";

const SLEEVE: &str = "xy sketch profile :at 0 mm
  origin Ø20 mm shoulder :as end-1
  12 mm journal :as rim
  Ø0 mm shoulder :as end-2
  origin line :as axis
end-sketch
profile revolve :about x :as ring
xy sketch bore-section :at 0 mm
  -1 mm 0 mm at Ø12 mm shoulder :as mouth
  14 mm journal :as bore
  Ø0 mm shoulder :as past
  -1 mm 0 mm at line :as bore-axis
end-sketch
bore-section groove :about x :as bored
xy sketch key-outline :at 4 mm
  0 mm -2 mm at 12 mm 4 mm rect
end-sketch
key-outline 3 mm pad :as key-pad
bored.bore face-of expose :kind bore :nominal Ø12 mm :fit H7 :as bore
key-pad bottom-of expose :kind face :as key
ring.end-1 face-of expose :kind dog :as dogs-1
ring.end-2 face-of expose :kind dog :as dogs-2
";

/// An engagement is not a joint (rulings on cad-core-043, 1): the sleeve's
/// dog mate on the first wheel says which wheel is engaged at rest, and its
/// travel exists to leave it. Travelled from the first wheel (26) to the
/// second (40), the build passes, and each end reports what it engages.
#[test]
fn a_travel_that_leaves_an_engaged_dog_builds_and_reports_what_it_engages() {
    let o = build(
        "dog-left",
        &[
            ("frame", FRAME.to_owned()),
            ("counter", COUNTER.to_owned()),
            ("wheel", WHEEL.to_owned()),
            ("sleeve", SLEEVE.to_owned()),
        ],
        "frame instance :as frame-1\n\
         frame-1 ground\n\
         counter instance :as counter-1\n\
         counter-1.foot frame-1.counter-seat mate :as counter-in-seat\n\
         counter-1.collar-face frame-1.floor mate :as counter-on-floor\n\
         wheel instance :as wheel-a\n\
         wheel-a.bore counter-1.run mate :as a-runs\n\
         wheel-a.side counter-1.wheel-seat mate :as a-seated\n\
         wheel instance :as wheel-b\n\
         wheel-b.bore counter-1.run mate :as b-runs\n\
         wheel-b.side counter-1.wheel-stop mate :as b-seated\n\
         sleeve instance :as sleeve-1\n\
         sleeve-1.bore counter-1.run mate :as sleeve-runs\n\
         sleeve-1.key counter-1.flat mate :as sleeve-keyed\n\
         sleeve-1 place :at 11 mm 0 mm 0 mm :travel 26 mm 40 mm\n\
         sleeve-1.dogs-1 wheel-a.dogs mate :as selected\n",
    );
    assert!(o.failures().is_empty(), "{}", why(&o));
    let a = o.assembly().unwrap();
    let selected = a.mates.iter().find(|m| m.name == "selected").unwrap();
    assert_eq!(selected.state, "consistent", "{selected:?}");
    let ends: Vec<(f64, Vec<(String, String)>)> =
        a.travel.iter().map(|t| (t.at, t.engaged.clone())).collect();
    assert_eq!(
        ends,
        [
            (
                26.0,
                vec![("sleeve-1.dogs-1".to_owned(), "wheel-a.dogs".to_owned())]
            ),
            (
                40.0,
                vec![("sleeve-1.dogs-2".to_owned(), "wheel-b.dogs".to_owned())]
            ),
        ]
    );
}
