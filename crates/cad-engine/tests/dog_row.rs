//! The dog row (T7.5b step 1; V&S "Joints by mate pair"): a countershaft
//! runs in a frame and carries two wheels loose on it and a sleeve keyed to
//! it between them (a key on a flat: prismatic, so the sleeve turns with the
//! shaft and slides along it). An input pinion drives the first wheel. A
//! sleeve's dogs engaged with a wheel's couple the wheel's turn to the
//! shaft's, one to one, placing nothing: the selected ratio is the dog mate
//! written, verified where the sleeve stands; the other selection is the
//! sleeve's travel's other end, a fact.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use std::path::PathBuf;

use cad_engine::api::{build::build_file, outcome::Outcome};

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

/// The input: a Ø12 foot in the frame, a collar on its floor, a pinion of 20
/// teeth on Ø16 (module 0.8) in the first wheel's plane.
const INPUT: &str = "xy sketch profile :at 0 mm
  origin Ø12 mm shoulder :as foot-end
  15 mm journal :as foot
  Ø16 mm shoulder :as collar-under
  3 mm journal :as collar
  Ø12 mm shoulder :as neck-start
  3 mm journal :as neck
  Ø17.6 mm shoulder :as pinion-start
  8 mm journal :as pinion
  Ø0 mm shoulder :as end
  origin line :as axis
end-sketch
profile revolve :about x :as shaft
shaft.foot face-of expose :kind journal :nominal Ø12 mm :fit g6 :as foot
shaft.collar-under face-of expose :kind face :as collar-face
shaft.pinion face-of expose :kind gear :pcd Ø16 mm :teeth 20 off :as pinion
";

/// The countershaft: its foot in the frame, a collar on the floor (15..18),
/// the run Ø12 (18..60) with a keyway along its top (20..52), an end collar
/// (60..63) the second wheel stands against.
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

/// A loose wheel: 40 teeth on Ø32, 8 wide, bored Ø12 to run on the shaft;
/// its first side its seat, its second its dog ring.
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

/// The sleeve: Ø20 × 12, bored Ø12, a key 4 wide standing 2 into the bore
/// from its top (the shaft's keyway's floor its face); a dog ring at each
/// end.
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

fn rig(name: &str, sleeve_at: f64, engage: &str) -> Outcome {
    let d = PathBuf::from("target/engine-out").join(name);
    std::fs::create_dir_all(&d).unwrap();
    let w = |f: &str, s: &str| std::fs::write(d.join(f), s).unwrap();
    w("frame.cad", FRAME);
    w("input.cad", INPUT);
    w("counter.cad", COUNTER);
    w("wheel.cad", WHEEL);
    w("sleeve.cad", SLEEVE);
    // the sleeve's travel, along its freedom in the shaft's frame (its
    // `:at` is the frame's: the shaft stands 15 into it): its first ring on
    // the first wheel's (26) to its second on the second wheel's (52)
    w(
        "box.cad",
        &format!(
            "part \"frame.cad\" :as frame
part \"input.cad\" :as input
part \"counter.cad\" :as counter
part \"wheel.cad\" :as wheel
part \"sleeve.cad\" :as sleeve
frame instance :as frame-1
frame-1 ground
input instance :as input-1
input-1.foot frame-1.input-seat mate :as input-in-seat
input-1.collar-face frame-1.floor mate :as input-on-floor
counter instance :as counter-1
counter-1.foot frame-1.counter-seat mate :as counter-in-seat
counter-1.collar-face frame-1.floor mate :as counter-on-floor
wheel instance :as wheel-a
wheel-a.bore counter-1.run mate :as a-runs
wheel-a.side counter-1.wheel-seat mate :as a-seated
wheel instance :as wheel-b
wheel-b.bore counter-1.run mate :as b-runs
wheel-b.side counter-1.wheel-stop mate :as b-seated
sleeve instance :as sleeve-1
sleeve-1.bore counter-1.run mate :as sleeve-runs
sleeve-1.key counter-1.flat mate :as sleeve-keyed
sleeve-1 place :at {sleeve_at} mm 0 mm 0 mm :travel 26 mm 40 mm
wheel-a.teeth input-1.pinion mate :as meshed
{engage}
"
        ),
    );
    build_file(&d.join("box.cad"), &d.join("out"))
}

fn line(o: &Outcome, body: &str) -> (String, u32) {
    let a = o.assembly().unwrap();
    let l = a
        .dof
        .nested
        .iter()
        .find(|l| l.body == body)
        .unwrap_or_else(|| panic!("{body}: {:?}", a.dof.nested));
    (l.line(), l.dof)
}

/// The sleeve on the first wheel's dogs: the shaft turns once per turn of
/// the wheel, which the pinion turns by -0.5; the sleeve keeps its slide and
/// the second wheel its idle turn. At the far end of its travel the sleeve
/// engages the second wheel instead: a fact of the build.
#[test]
fn a_sleeve_engaged_with_a_loose_wheel_turns_the_shaft_with_the_wheel() {
    let o = rig(
        "dog-row-a",
        11.0,
        "sleeve-1.dogs-1 wheel-a.dogs mate :as selected",
    );
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let a = o.assembly().unwrap();
    let m = a.mates.iter().find(|m| m.name == "selected").unwrap();
    assert_eq!(m.state, "consistent", "{m:?}");
    assert_eq!(
        line(&o, "counter-1"),
        (
            "counter-1 about x by 1 per turn of wheel-a about x".to_owned(),
            0
        )
    );
    assert_eq!(
        line(&o, "wheel-a"),
        (
            "wheel-a about x by -0.5 per turn of input-1 about x".to_owned(),
            0
        )
    );
    assert_eq!(line(&o, "sleeve-1"), ("sleeve-1 along x".to_owned(), 1));
    assert_eq!(line(&o, "wheel-b"), ("wheel-b about x".to_owned(), 1));
    let ends: Vec<(f64, Vec<(String, String)>)> = a
        .travel
        .iter()
        .filter(|t| t.instance == "sleeve-1")
        .map(|t| (t.at, t.engaged.clone()))
        .collect();
    assert_eq!(
        ends,
        vec![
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

/// A dog mate written where the sleeve does not stand is not engaged: the
/// build says how far apart the rings are.
#[test]
fn a_dog_mate_the_sleeve_does_not_stand_at_is_refused_with_the_gap() {
    let o = rig(
        "dog-row-b",
        11.0,
        "sleeve-1.dogs-2 wheel-b.dogs mate :as selected",
    );
    let text = format!("{:?}", o.failures());
    assert!(text.contains("14.000 mm apart"), "{text}");
}
