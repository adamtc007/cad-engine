//! The lathe (T4.5 step 5; V&S Intent, the proving case), examples/lathe.cad:
//! the bed grounded, the headstock sub-assembly fixed on the bed's seat, the
//! tailstock sub-assembly (T6.1) on the rear way, free to slide along it, its
//! centre checked on the spindle's axis; the carriage sub-assembly (T6.2) on
//! the front way, free to slide along it; the feed sub-assembly (T6.3) bolted
//! into the track, its half-nut bolted to the carriage's seat, a loop
//! verified; and the drive sub-assembly (T6.4) bolted to the bed's end, the
//! spindle's pulley pressed on its drive journal, the belt the two grooves in
//! one plane, a loop verified. No tbd is left: it checks clean, builds, prints
//! its outline, bills the sub-assemblies nested, balloons every instance,
//! and its documents are byte-stable.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: test code

mod common;

use cad_board::api::core::Phase;
use cad_engine::api::{
    build::{Persistent, build_file_with, check_design},
    outcome::{Failure, Outcome, Status},
};
use cad_vocab::api::lexicon::Lexicon;
use std::path::{Path, PathBuf};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn built(out: &str) -> Outcome {
    let o = build_file_with(
        &examples().join("lathe.cad"),
        &Persistent::new(),
        &Path::new("target/lathe-out").join(out),
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    o
}

/// A part of the drive (T6.4) built on the kernel: Built, its volume
/// `want`, its interfaces `names` each resolved, nothing Lost or Ambiguous.
fn drive_part(file: &str, want: f64, names: &[&str]) -> Outcome {
    let o = cad_engine::api::build::build_file(
        &examples().join(file),
        &Path::new("target/drive-out").join(file.trim_end_matches(".cad")),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{file}: {:?} {:?}",
        o.failures(),
        o.problems()
    );
    let k = o.kernel().unwrap();
    assert!(
        (k.volume - want).abs() < 1e-3,
        "{file}: {} {want}",
        k.volume
    );
    let got: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(got, names, "{file}");
    assert!(
        o.interfaces().iter().all(|i| i.resolved),
        "{file}: {:?}",
        o.interfaces()
    );
    assert_eq!(
        (o.liveness().lost, o.liveness().ambiguous),
        (0, 0),
        "{file}"
    );
    o
}

/// The drive's mount (T6.4): a foot plate on the bed's left end, its four
/// bolts on the bed's grown pattern, a base, and the motor plate whose outer
/// face the motor's flange is bolted to, its bolts on a Ø100 pitch circle and
/// the shaft's hole through its middle; drawn in the lathe's frame.
#[test]
fn the_drive_mount_is_a_foot_a_base_and_a_motor_plate() {
    let pi = std::f64::consts::PI;
    let want = 12.0 * 160.0 * 80.0 + 54.0 * 160.0 * 14.0 + 12.0 * 160.0 * 152.0
        - 4.0 * pi * 6.5_f64.powi(2) * 12.0
        - pi * 20.0_f64.powi(2) * 12.0
        - 4.0 * pi * 5.5_f64.powi(2) * 12.0;
    let o = drive_part(
        "drive-mount.cad",
        want,
        &["foot", "bolts", "motor-seat", "motor-bolts"],
    );
    let kinds: Vec<&str> = o.interfaces().iter().map(|i| i.kind).collect();
    assert_eq!(kinds, ["face", "bolt-pattern", "face", "bolt-circle"]);
    assert_eq!(o.kernel().unwrap().bbox, [72.0, 160.0, 166.0]);
}

/// The area a keyway takes across a bore of radius `r`, from `lo` to `hi`
/// across it and from the bore up to `top`: the rectangle less the circle's
/// part under it.
fn keyway_area(lo: f64, hi: f64, r: f64, top: f64) -> f64 {
    let under = |y: f64| 0.5 * (y * (r * r - y * y).sqrt() + r * r * (y / r).asin());
    (hi - lo) * top - (under(hi) - under(lo))
}

/// The volume a V-groove takes from a rim, its floor `floor` wide at radius
/// `r0` and its flanks opening 1 in 2 each side to radius `r1`: ∫ 2πr w(r) dr.
fn vee(r0: f64, r1: f64, floor: f64) -> f64 {
    let pi = std::f64::consts::PI;
    let k = floor - r0;
    let f = |r: f64| r.powi(3) / 3.0 + k * r * r / 2.0;
    2.0 * pi * (f(r1) - f(r0))
}

/// The pulleys (T6.4): turned, the same V-groove (12 wide at the rim, 4 at
/// its floor, 8 deep), its mid-plane at x −51 on both, each groove offered in
/// that plane, carrying its pitch
/// circle, the floor's Ø120 and Ø60 (T6.5, the belt row: the `pitch`
/// journals retired); each bore H7 with a keyway at its top.
#[test]
fn the_pulleys_share_a_groove_and_face_each_other_in_its_plane() {
    let pi = std::f64::consts::PI;
    let names = ["bore", "groove", "key-side", "hub-end"];
    let want = pi
        * (68.0_f64.powi(2) * 14.0 + 25.0_f64.powi(2) * 16.0
            - 15.0_f64.powi(2) * 30.0
            - (54.0_f64.powi(2) - 25.0_f64.powi(2)) * 7.0)
        - vee(60.0, 68.0, 4.0)
        - keyway_area(-4.0, 4.0, 15.0, 18.3) * 30.0;
    // the spindle's also offers its hub's end, home on the spindle's step (T6.6)
    let spindle = drive_part("drive-pulley.cad", want, &names);
    let names = &names[..3];
    let want = pi
        * (38.0_f64.powi(2) * 14.0
            - 7.0_f64.powi(2) * 14.0
            - (24.0_f64.powi(2) - 15.0_f64.powi(2)) * 7.0)
        - vee(30.0, 38.0, 4.0)
        - keyway_area(-3.5, 1.5, 7.0, 9.3) * 14.0;
    let motor = drive_part("motor-pulley.cad", want, names);
    for (o, pitch, bore) in [(&spindle, 120.0, 30.0), (&motor, 60.0, 14.0)] {
        use cad_board::api::{assembly::InterfaceId, core::Ops};
        let i = o.interfaces();
        assert_eq!((i[0].nominal, i[0].fit), (Some(bore), Some("H7")));
        assert_eq!(i[1].kind, "face");
        let b = o.board();
        let groove = b
            .iter::<InterfaceId>()
            .into_iter()
            .filter_map(|i| b.get(i))
            .find(|i| i.name() == "groove")
            .unwrap()
            .offer();
        assert_eq!(
            groove
                .layout
                .and_then(cad_board::api::assembly::Layout::pitch),
            Some(pitch)
        );
    }
    // the groove's planes: the spindle's its mid-plane, a datum between the
    // rim's two ends (T6.6, cad-core-017 ruling OQ1); the motor's its web's
    // face, facing the bed
    let plane = |o: &Outcome| {
        use cad_board::api::{
            assembly::InterfaceId, core::Ops, select::Resolution, shape::Surface,
        };
        let b = o.board();
        let id = b
            .iter::<InterfaceId>()
            .into_iter()
            .find(|i| b.get(*i).is_some_and(|x| x.name() == "groove"))
            .unwrap();
        if let Some(d) = b.get(id).unwrap().datum() {
            let f = b.datum_frame(d).unwrap();
            let (n, p) = (f.n(), f.origin());
            return (n, n[0] * p[0] + n[1] * p[1] + n[2] * p[2]);
        }
        match b.resolution(id) {
            Some(Resolution::Resolved(set)) => match set.faces() {
                [f] => {
                    let Surface::Plane { normal, offset } = f.surface else {
                        panic!("{:?}", f.surface)
                    };
                    (normal, offset)
                }
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    };
    // the plane x = −51 either way: n·p = offset
    assert_eq!(plane(&spindle), ([-1.0, 0.0, 0.0], 51.0));
    assert_eq!(plane(&motor), ([1.0, 0.0, 0.0], -51.0));
}

/// The spindle's key (T6.4): 8 × 7 × 20, its underside, front side and end
/// the three faces that seat it in the spindle's keyway, its back side the
/// one the pulley's keyway bears on.
#[test]
fn the_key_is_a_part_with_three_seating_faces_and_a_driving_side() {
    let o = drive_part(
        "drive-key.cad",
        8.0 * 7.0 * 20.0,
        &["seat", "side", "end", "drive-side"],
    );
    assert_eq!(o.kernel().unwrap().bbox, [20.0, 8.0, 7.0]);
}

/// The placeholder motor (T6.4; its rotor T6.5), a test fixture and not a
/// part of ours, two bodies: the stator, a body Ø80 × 120 and a flange Ø120
/// × 12 with four holes tapped M10 (Ø8.5) on a Ø100 pitch circle and the
/// rotor's bore Ø12 × 12 in its face at x −72; the rotor, a journal Ø12 × 12
/// in that bore, a collar Ø20 × 2 on the flange's face and the shaft Ø14 ×
/// 28 toward the bed, with a key 5 wide standing 2 above it, set 1 off the
/// shaft's centre line. Each exported as STEP, one body a file, and the
/// two imported together and written out as one file of two bodies named
/// `stator` and `rotor`, as a supplier's motor comes: `examples/motor.step`.
const STATOR: &str = "\
xy sketch profile :at 0 mm
  -204 mm 0 mm at Ø80 mm shoulder :as back
  120 mm journal :as body
  Ø120 mm shoulder :as flange-back
  12 mm journal :as flange-rim
  Ø0 mm shoulder :as flange-face
  -204 mm 0 mm at line :as axis
end-sketch
profile revolve :about x :as stator
stator.flange-face face-of sketch holes :at 0 mm
  50 mm 0 mm at Ø8.5 mm circle :as bolt
  bolt 4 off polar :about z
  origin Ø12 mm circle
end-sketch
holes 12 mm to-depth pocket :as bored
bored export :as step :to motor-stator.step
";

const ROTOR: &str = "\
xy sketch profile :at 0 mm
  -84 mm 0 mm at Ø12 mm shoulder :as inner-end
  12 mm journal :as journal
  Ø20 mm shoulder :as collar-back
  2 mm journal :as collar-rim
  Ø14 mm shoulder :as collar-front
  28 mm journal :as shaft
  Ø0 mm shoulder :as shaft-end
  -84 mm 0 mm at line :as axis
end-sketch
profile revolve :about x :as rotor
xy sketch key-outline :at 4 mm
  -64 mm -3.5 mm at 20 mm 5 mm rect
end-sketch
key-outline 5 mm pad :as keyed
keyed export :as step :to motor-rotor.step
";

/// The stator's and the rotor's volumes by hand: the stator less its holes
/// and the bore; the rotor with the key less what stands inside the shaft.
fn motor_volumes() -> (f64, f64) {
    let pi = std::f64::consts::PI;
    let stator = pi * (40.0_f64.powi(2) * 120.0 + 60.0_f64.powi(2) * 12.0)
        - 4.0 * pi * 4.25_f64.powi(2) * 12.0
        - pi * 6.0_f64.powi(2) * 12.0;
    let rotor = pi * (6.0_f64.powi(2) * 12.0 + 10.0_f64.powi(2) * 2.0 + 7.0_f64.powi(2) * 28.0)
        + 20.0 * keyway_area(-3.5, 1.5, 7.0, 9.0);
    (stator, rotor)
}

/// Contact against overlap (T6.6, cad-core-016): of every pair the kernel
/// is asked about, nothing in common, and the kernel's distance says which
/// touch (the carriage's saddle on the bed's way, 0 apart) and which are
/// apart, their boxes merely meeting (the drive 40 from the headstock, the
/// feed 10 under the tailstock).
#[test]
fn the_lathes_pairs_touch_or_stand_apart_by_the_kernels_distance() {
    let o = built("contact");
    let a = o.assembly().unwrap();
    let asked: Vec<_> = a
        .interference
        .iter()
        .filter(|i| i.volume.is_some())
        .collect();
    for i in &asked {
        let d = i.distance.unwrap_or_else(|| panic!("{i:?}"));
        assert!(!i.interferes, "{i:?}");
        assert_eq!(i.touching, d <= 1e-3, "{i:?}");
    }
    let pair = |x: &str, y: &str| {
        asked
            .iter()
            .find(|i| (i.a == x && i.b == y) || (i.a == y && i.b == x))
            .unwrap_or_else(|| panic!("{x} {y}: {asked:?}"))
    };
    assert!(pair("bed-1", "carriage-1").touching);
    // apart: the drive 40 clear of the headstock, the feed 10 under the
    // tailstock's base
    for (x, y, d) in [
        ("headstock-1", "drive-1", 40.0),
        ("tailstock-1", "feed-1", 10.0),
    ] {
        let i = pair(x, y);
        assert!(!i.touching && i.distance == Some(d), "{i:?}");
    }
    // a sub-assembly's own pairs, asked inside the lathe's build where the
    // lathe stands it (T6.6, cad-core-016): the quill in the tailstock's
    // body, touching, and the body on its base; the spindle in its shells
    assert!(pair("tailstock-1's quill-1", "tailstock-1's body-1").touching);
    assert!(pair("tailstock-1's base-1", "tailstock-1's body-1").touching);
    assert!(
        asked
            .iter()
            .any(|i| i.a.starts_with("headstock-1's ") && i.b.starts_with("headstock-1's ")),
        "{asked:?}"
    );
}

/// A face's pitch circle is the groove's (T6.6, cad-core-016): the face
/// carrying `:pcd` lies across the floor of a groove of that diameter about
/// its normal. The pulley's Ø120 is its groove's floor; Ø118, a pitch circle
/// no groove of the pulley has, is refused at check, naming the interface.
#[test]
fn a_faces_pitch_circle_is_held_to_its_grooves_floor() {
    let src = std::fs::read_to_string(examples().join("drive-pulley.cad")).unwrap();
    let at = ":kind face :pcd Ø120 mm :as groove";
    assert!(src.contains(at));
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("pitch-off-the-floor");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("drive-pulley.cad"),
        src.replace(at, ":kind face :pcd Ø118 mm :as groove"),
    )
    .unwrap();
    let o = cad_engine::api::build::build_file(&dir.join("drive-pulley.cad"), &dir.join("out"));
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    let m = problems[0].kind.message();
    assert!(m.contains("`groove`") && m.contains("Ø118"), "{m}");
}

/// The fixture builds each body and exports it, then imports the two into
/// one design, whose STEP is a file of two bodies, each named by its
/// import; the committed `motor.step` is what it makes: each body imported
/// from it by the name `:as` gives (T6.6, cad-core-016 ruling 1), the same
/// solid, its volume the hand value; a name the file does not hold is
/// refused at check, listing the names it does. `CAD_WRITE_MOTOR=1` writes
/// the fixture's file over the committed one.
#[test]
fn the_placeholder_motor_is_the_fixtures() {
    let (stator, rotor) = motor_volumes();
    let both = Path::new("target/drive-out/motor-fixture/both");
    let _ = std::fs::remove_dir_all(both);
    std::fs::create_dir_all(both).unwrap();
    for (src, file, want) in [
        (STATOR, "motor-stator.step", stator),
        (ROTOR, "motor-rotor.step", rotor),
    ] {
        let out = Path::new("target/drive-out/motor-fixture").join(file);
        let o = cad_engine::api::build::build(src, &out);
        assert_eq!(o.status(), Status::Built, "{file}: {:?}", o.failures());
        let k = o.kernel().unwrap();
        assert!(
            (k.volume - want).abs() < 1e-3,
            "{file}: {} {want}",
            k.volume
        );
        std::fs::copy(out.join(file), both.join(file)).unwrap();
    }
    std::fs::write(
        both.join("motor.cad"),
        "import \"motor-stator.step\" :as stator\nimport \"motor-rotor.step\" :as rotor\n",
    )
    .unwrap();
    let o = cad_engine::api::build::build_file(&both.join("motor.cad"), &both.join("out"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let made = std::fs::read_dir(both.join("out"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|x| x == "step"))
        .unwrap();
    if std::env::var_os("CAD_WRITE_MOTOR").is_some() {
        std::fs::copy(&made, examples().join("motor.step")).unwrap();
    }
    for step in [made, examples().join("motor.step")] {
        let names: Vec<String> =
            cad_inspect::api::inspect_solids(&std::fs::read_to_string(&step).unwrap())
                .unwrap()
                .into_iter()
                .map(|(n, _)| n)
                .collect();
        assert_eq!(names, ["stator", "rotor"], "{step:?}");
        for (body, want, bbox) in [
            ("stator", stator, [132.0, 120.0, 120.0]),
            ("rotor", rotor, [42.0, 20.0, 20.0]),
        ] {
            let dir = both.join(format!("imported-{body}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::copy(&step, dir.join("motor.step")).unwrap();
            std::fs::write(
                dir.join("body.cad"),
                format!("import \"motor.step\" :as {body}\n"),
            )
            .unwrap();
            let o = cad_engine::api::build::build_file(&dir.join("body.cad"), &dir.join("out"));
            assert_eq!(o.status(), Status::Built, "{body}: {:?}", o.failures());
            let i = o.kernel().unwrap();
            assert!(
                (i.volume - want).abs() < 1e-3,
                "{step:?} {body}: {}",
                i.volume
            );
            assert_eq!(i.bbox, bbox, "{step:?} {body}");
        }
    }
    // a name the file does not hold
    let dir = both.join("imported-shaft");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(examples().join("motor.step"), dir.join("motor.step")).unwrap();
    std::fs::write(dir.join("body.cad"), "import \"motor.step\" :as shaft\n").unwrap();
    let o = cad_engine::api::build::build_file(&dir.join("body.cad"), &dir.join("out"));
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    let m = problems[0].kind.message();
    assert!(
        m.contains("`stator`") && m.contains("`rotor`") && m.contains("`shaft`"),
        "{m}"
    );
}

/// The motor's two bodies adopted (T6.5): the stator's flange face, its
/// four holes on Ø100 and the rotor's bore Ø12 H7; the rotor's journal Ø12
/// g6, its collar's back, its shaft Ø14 k6 and its key's side nearer the
/// shaft, each named once by the geometric selectors and offered.
#[test]
fn the_motor_is_imported_and_its_faces_adopted() {
    let (stator, rotor) = motor_volumes();
    let o = drive_part(
        "motor-stator.cad",
        stator,
        &["flange", "flange-bolts", "bore"],
    );
    let kinds: Vec<(&str, Option<&str>)> = o.interfaces().iter().map(|i| (i.kind, i.fit)).collect();
    assert_eq!(
        kinds,
        [("face", None), ("bolt-circle", None), ("bore", Some("H7"))]
    );
    let o = drive_part(
        "motor-rotor.cad",
        rotor,
        &["journal", "collar", "shaft", "key"],
    );
    let kinds: Vec<(&str, Option<&str>)> = o.interfaces().iter().map(|i| (i.kind, i.fit)).collect();
    assert_eq!(
        kinds,
        [
            ("journal", Some("g6")),
            ("face", None),
            ("journal", Some("k6")),
            ("face", None)
        ]
    );
}

/// The motor (T6.5), a sub-assembly of its two bodies: the stator its
/// ground, the rotor's journal in its bore and its collar on the flange's
/// face, a revolute joint, `rotor-1 about x`, and only that; nothing
/// interferes; it offers the flange, its bolts, the shaft and the key.
#[test]
fn the_motors_rotor_turns_in_its_stator() {
    let o = build_file_with(
        &examples().join("motor.cad"),
        &Persistent::new(),
        &Path::new("target/drive-out").join("motor"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let a = o.assembly().unwrap();
    let report: Vec<(String, u32)> = a.dof.nested.iter().map(|l| (l.line(), l.dof)).collect();
    assert_eq!(report, [("rotor-1 about x".to_owned(), 1)]);
    let fit = a.mates.iter().find(|m| m.name == "runs-in").unwrap();
    assert!(
        fit.fit
            .as_deref()
            .is_some_and(|f| f.starts_with("Ø12 H7/g6: a clearance fit")),
        "{fit:?}"
    );
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    let offered: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(offered, ["flange", "flange-bolts", "shaft", "key"]);
    // its sheet: a balloon on each body, the bill, the DXF
    assert_eq!(a.balloons.len(), 2, "{:?}", a.balloons);
    assert!(Path::new("target/drive-out/motor/motor.dxf").is_file());
}

/// The sheet set (T6.5): the lathe's GA, and each sub-assembly's own sheet
/// written as DXF headless by the one build of the lathe, every one current
/// (built from the files as they are): the headstock's, the tailstock's,
/// the carriage's, the feed's, the drive's and the motor's within it; and
/// the parts' own drawings the bed's, the spindle's and the bearing
/// shell's.
#[test]
fn the_lathes_build_writes_the_whole_sheet_set() {
    built("sheets");
    let root = Path::new("target/lathe-out/sheets");
    for dxf in [
        "lathe.dxf",
        "headstock/headstock.dxf",
        "tailstock/tailstock.dxf",
        "carriage/carriage.dxf",
        "feed/feed.dxf",
        "drive/drive.dxf",
        "drive/motor/motor.dxf",
        "bed/bed.dxf",
        "headstock/spindle/spindle.dxf",
        "headstock/bearing-shell/bearing-shell.dxf",
    ] {
        let f = root.join(dxf);
        assert!(f.is_file(), "{dxf}");
        assert!(
            std::fs::read_to_string(&f).unwrap().contains("ENTITIES"),
            "{dxf}"
        );
    }
}

/// The drive (T6.4), a sub-assembly in the lathe's frame: the mount
/// grounded, the motor's flange on its plate and bolted (fixed, the motor
/// clamped where the belt is tensioned), the motor's pulley pressed on the
/// shaft and keyed to the motor's key (pressed with a face along the axis:
/// fixed); nothing free, nothing interfering; the motor's shaft on y 120 at
/// z 120, its pulley's groove at x −51; the bill, a balloon on each instance,
/// the DXF; and what it offers the lathe.
#[test]
fn the_drive_is_the_motor_clamped_on_its_mount_with_its_pulley_keyed() {
    let o = build_file_with(
        &examples().join("drive.cad"),
        &Persistent::new(),
        &Path::new("target/drive-out").join("drive"),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    assert!(o.problems().is_empty(), "{:?}", o.problems());
    let a = o.assembly().unwrap();
    let report: Vec<(&str, u32)> = a
        .dof
        .each
        .iter()
        .map(|i| (i.name.as_str(), i.dof))
        .collect();
    assert_eq!(report, [("mount-1", 0), ("motor-1", 0), ("pulley-1", 0)]);
    assert_eq!((a.dof.mobility, a.dof.pending), (0, 0));
    // nested (T6.5): the motor's rotor turns, and the pulley with it
    let nested: Vec<(String, u32)> = a.dof.nested.iter().map(|l| (l.line(), l.dof)).collect();
    assert_eq!(nested, [("motor-1's rotor-1 about x".to_owned(), 1)]);
    let mates: Vec<(&str, &str, &str)> = a
        .mates
        .iter()
        .map(|m| (m.name.as_str(), m.mating, m.state))
        .collect();
    assert_eq!(
        mates,
        [
            ("motor-seated", "face-on-face", "solved"),
            ("motor-bolted", "bolt-circle-on-bolt-circle", "solved"),
            ("pulley-on", "journal-pressed-in-bore", "solved"),
            ("pulley-keyed", "face-on-face", "solved"),
        ]
    );
    assert!(
        a.mates[2]
            .fit
            .as_deref()
            .is_some_and(|f| f.starts_with("Ø14 H7/k6: a transition fit")),
        "{:?}",
        a.mates[2]
    );
    let at = |n: &str| o.instances().iter().find(|i| i.name == n).unwrap();
    let boxes: Vec<([f64; 3], [f64; 3])> = ["mount-1", "motor-1", "pulley-1"]
        .iter()
        .map(|n| {
            let b = at(n).bbox.unwrap();
            (b.min, b.max)
        })
        .collect();
    assert_eq!(
        boxes,
        [
            ([-72.0, 40.0, 30.0], [0.0, 200.0, 196.0]),
            ([-204.0, 60.0, 60.0], [-42.0, 180.0, 180.0]),
            ([-58.0, 82.0, 82.0], [-44.0, 158.0, 158.0]),
        ]
    );
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    let bill: Vec<(&str, u32)> = a
        .bom
        .as_ref()
        .unwrap()
        .iter()
        .map(|i| (i.part.as_str(), i.count))
        .collect();
    assert_eq!(
        bill,
        [("mount", 1), ("drive-motor", 1), ("motor-pulley", 1)]
    );
    assert_eq!(a.balloons.len(), 3, "{:?}", a.balloons);
    assert!(Path::new("target/drive-out/drive/drive.dxf").is_file());
    let offered: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        offered,
        ["mount-foot", "mount-bolts", "motor-groove", "shaft"]
    );
}

#[test]
fn the_lathe_checks_clean_with_no_tbd_left() {
    let src = std::fs::read_to_string(examples().join("lathe.cad")).unwrap();
    let r = check_design(&src, &Lexicon::base().unwrap(), &examples());
    assert!(r.is_clean(), "{:?}", r.problems());
    let queries: Vec<&str> = r.queries().iter().map(|q| q.node.as_str()).collect();
    assert!(queries.is_empty(), "{queries:?}");
}

#[test]
fn the_lathe_builds_what_is_determined_and_waits_on_the_rest() {
    let o = built("a");
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let a = o.assembly().unwrap();
    let mates: Vec<(&str, &str)> = a.mates.iter().map(|m| (m.name.as_str(), m.state)).collect();
    assert_eq!(
        mates,
        [
            ("on-the-seat", "solved"),
            ("bolted-down", "solved"),
            ("tailstock-on-the-way", "solved"),
            ("tailstock-on-the-rail", "solved"),
            ("on-centre", "consistent"),
            ("carriage-on-the-way", "solved"),
            ("carriage-on-the-rail", "solved"),
            ("feed-in-the-track", "solved"),
            ("feed-bolted-down", "solved"),
            ("feed-bolted-right", "consistent"),
            ("nut-on-the-carriage", "consistent"),
            ("nut-bolted", "consistent"),
            ("drive-on-the-end", "solved"),
            ("drive-bolted", "solved"),
            ("driven", "solved"),
            // the hub home on the spindle's step: with the press, it places the
            // pulley along the axis (T6.6, cad-core-017 OQ2 (b))
            ("pulley-home", "solved"),
            ("belted", "consistent"),
            ("key-seated", "solved"),
            ("key-sided", "solved"),
            ("key-home", "solved"),
            ("keyed", "consistent"),
        ]
    );
    // the headstock on the seat, 160 up, its spindle's drive end 58 past the bed's end
    let at = |n: &str| o.instances().iter().find(|i| i.name == n).unwrap();
    let h = at("headstock-1").bbox.unwrap();
    assert_eq!(
        (h.min, h.max),
        ([-58.0, 40.0, 160.0], [250.0, 200.0, 360.0])
    );
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    // nothing pending: no tbd is left (T6.4)
    let pending: Vec<&str> = o
        .interfaces()
        .iter()
        .filter(|i| i.resolution.starts_with("pending"))
        .map(|i| i.name.as_str())
        .collect();
    assert!(pending.is_empty(), "{pending:?}");
    // the bill: the bed, the headstock with its own five nested, the
    // tailstock with its four, the carriage with its three, the feed with its
    // three, the drive with its three, the spindle's pulley and its key
    let bill = a.bom.as_ref().unwrap();
    let items: Vec<(&str, bool, usize)> = bill
        .iter()
        .map(|i| (i.part.as_str(), i.tbd, i.nested.len()))
        .collect();
    assert_eq!(
        items,
        [
            ("lathe-bed", false, 0),
            ("headstock", false, 5),
            ("tailstock", false, 4),
            ("carriage", false, 3),
            ("feed", false, 3),
            ("drive", false, 3),
            ("drive-pulley", false, 0),
            ("drive-key", false, 0)
        ]
    );
    assert_eq!(a.balloons.len(), 7, "{:?}", a.balloons);
    assert!(Path::new("target/lathe-out/a/lathe.dxf").is_file());
    // the key, wholly inside the pulley's hub, has no edge to balloon; the
    // sheet's parts list names it, item 8 (cad-core-015 F8, T6.6)
    let doc = common::normalised(Path::new("target/lathe-out/a/Assembly.FCStd"));
    let xml = doc.get("Document.xml").unwrap();
    for cell in ["&apos;8", "&apos;drive-key", "&apos;drive-key.cad"] {
        assert!(xml.contains(&format!("content=\"{cell}\"")), "{cell}");
    }
    assert!(!xml.contains("name=\"key_balloon\""));
    // the outline: the lathe's taxonomy down through the headstock's own files
    let t = o.outline("lathe").unwrap();
    assert_eq!(t.at("headstock-1.headstock").unwrap().kind(), "part");
    let text = t.text("").unwrap();
    std::fs::write("target/lathe-out/outline.txt", &text).unwrap();
    assert_eq!(t.at("drive-1.drive").unwrap().kind(), "part", "{text}");
    assert!(!text.contains("pending"), "nothing waits on a tbd: {text}");
    assert!(text.contains("spindle-1"), "{text}");
    // a solved mate is settled in the outline, a pending one is not, and so
    // is a drawn view (cad-core-006 ruling 5)
    for (path, phase) in [
        ("on-the-seat", Phase::Settled),
        ("bolted-down", Phase::Settled),
        ("tailstock-on-the-way", Phase::Settled),
        ("on-centre", Phase::Settled),
        ("carriage-on-the-way", Phase::Settled),
        ("carriage-on-the-rail", Phase::Settled),
        ("feed-in-the-track", Phase::Settled),
        ("nut-on-the-carriage", Phase::Settled),
        ("driven", Phase::Settled),
        ("pulley-home", Phase::Settled),
        ("belted", Phase::Settled),
        // a view the kernel drew is settled, whether or not anything is
        // dimensioned or ballooned on it, and its group with it
        ("lathe-views.right", Phase::Settled),
        ("lathe-views", Phase::Settled),
    ] {
        assert_eq!(t.at(path).map(|e| e.phase()), Some(phase), "{path}: {text}");
    }
}

/// The tailstock on the rear way (T6.1, the dispatch's first ruling), its
/// tongue against the rear rail's inner side (T6.2): two faces whose normals
/// cross, prismatic, the slide along the way named in the lathe's axes,
/// along x, and only that (standing ruling 4); its place is where it stands
/// along it, 420 along the bed, the mates meeting it there; its centre is on
/// the spindle's axis, 270 up. Red, unplaced: its slide at zero from its
/// frame, it stands at the bed's end inside the headstock, hidden; set over
/// 10 across: off the rail, its place is refused (C0086) before its centre is
/// checked. Its box runs from the clamp screw's head, 58 across.
#[test]
fn the_tailstock_slides_on_the_rear_way_on_centre_with_the_spindle() {
    let o = built("tailstock");
    let a = o.assembly().unwrap();
    let report: Vec<(&str, u32, Vec<&str>, bool)> = a
        .dof
        .each
        .iter()
        .map(|i| {
            (
                i.name.as_str(),
                i.dof,
                i.freedoms.iter().map(String::as_str).collect(),
                i.pending,
            )
        })
        .collect();
    assert_eq!(
        report,
        [
            ("bed-1", 0, vec![], false),
            ("headstock-1", 0, vec![], false),
            ("tailstock-1", 1, vec!["along x"], false),
            ("carriage-1", 1, vec!["along x"], false),
            ("feed-1", 0, vec![], false),
            ("drive-1", 0, vec![], false),
            ("drive-pulley-1", 0, vec![], false),
            ("key-1", 0, vec![], false),
        ]
    );
    assert_eq!((a.dof.mobility, a.dof.pending), (2, 0), "{:?}", a.dof);
    let at = |n: &str| o.instances().iter().find(|i| i.name == n).unwrap();
    let t = at("tailstock-1");
    assert_eq!(t.placement.at(), [420.0, 0.0, 140.0]);
    assert_eq!(
        (t.bbox.unwrap().min, t.bbox.unwrap().max),
        ([420.0, 58.0, 120.0], [580.0, 240.0, 330.0])
    );
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    let src = std::fs::read_to_string(examples().join("lathe.cad")).unwrap();
    let place = "tailstock-1 place :at 420 mm 0 mm 140 mm                                    ( instance -- instance )\n";
    assert!(src.contains(place));
    // unplaced: at the bed's end, in the headstock, so hidden in the front
    // view that its balloon has nothing of it to touch (C0078)
    let o = in_project("tailstock-unplaced", &src.replace(place, ""));
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(problems[0].kind.code(), "C0078", "{problems:?}");
    assert!(
        problems[0]
            .kind
            .message()
            .contains("`tailstock-1` has no visible edge in `lathe-views.front`"),
        "{problems:?}"
    );
    // set over 10 across: off the spindle's axis, refused
    let o = in_project(
        "tailstock-set-over",
        &src.replace(place, "tailstock-1 place :at 420 mm 10 mm 140 mm\n"),
    );
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(problems[0].kind.code(), "C0086", "{problems:?}");
    let m = problems[0].kind.message();
    assert!(
        m.contains("`tailstock-1` is placed by hand off its mates") && m.contains("10.000 mm"),
        "{m}"
    );
}

/// The carriage on the front way (T6.2): its saddle's underside on the way
/// and its tongue against the front rail's inner side, prismatic by row (i):
/// `carriage-1 along x` and only that in the lathe's report (the
/// cross-slide's travel across the bed is the carriage's own report's); its
/// place, 280 along the bed, kept, the mates meeting it there; its box from
/// x 280 to 400, 20 clear of the tailstock's and 30 of the headstock's, its
/// tool post's top 281 up; nothing interferes. Red: set over 10 across, off
/// the rail, its place is refused (C0086).
#[test]
fn the_carriage_slides_on_the_front_way_clear_of_the_tailstock() {
    let o = built("carriage");
    let a = o.assembly().unwrap();
    let c = a.dof.each.iter().find(|i| i.name == "carriage-1").unwrap();
    assert_eq!(
        (
            c.dof,
            c.freedoms.iter().map(String::as_str).collect::<Vec<_>>(),
            c.pending
        ),
        (1, vec!["along x"], false)
    );
    // nested (T6.5, cad-core-014 ruling 1): the half-nut bolted to it makes
    // its slide the screw's turn, carried through the loop, counted once at
    // the screw; the nut's own line is the carriage's
    let line = |body: &str| {
        a.dof
            .nested
            .iter()
            .find(|l| l.body == body)
            .map(|l| (l.line(), l.dof))
    };
    assert_eq!(
        line("carriage-1"),
        Some((
            "carriage-1 along x, by 4 mm per turn of feed-1's screw-1 about x".to_owned(),
            0
        ))
    );
    assert_eq!(
        line("feed-1's screw-1"),
        Some(("feed-1's screw-1 about x".to_owned(), 1))
    );
    assert_eq!(line("feed-1's nut-1"), None);
    let at = |n: &str| o.instances().iter().find(|i| i.name == n).unwrap();
    assert_eq!(at("carriage-1").placement.at(), [280.0, 0.0, 140.0]);
    let bbox = |n: &str| at(n).bbox.unwrap();
    let (c, t, h) = (bbox("carriage-1"), bbox("tailstock-1"), bbox("headstock-1"));
    assert_eq!(
        (c.min, c.max),
        ([280.0, -10.0, 120.0], [400.0, 200.0, 281.0])
    );
    assert_eq!((t.min[0] - c.max[0], c.min[0] - h.max[0]), (20.0, 30.0));
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    let src = std::fs::read_to_string(examples().join("lathe.cad")).unwrap();
    let place = "carriage-1 place :at 280 mm 0 mm 140 mm";
    assert!(src.contains(place));
    let o = in_project(
        "carriage-set-over",
        &src.replace(place, "carriage-1 place :at 280 mm 10 mm 140 mm"),
    );
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(problems[0].kind.code(), "C0086", "{problems:?}");
    let m = problems[0].kind.message();
    assert!(m.contains("`carriage-1`") && m.contains("10.000 mm"), "{m}");
}

/// The feed in the track (T6.3): its left block's foot on the track's floor
/// and bolted down, fixed, so it stands where it is drawn (the lathe's frame,
/// its screw on y 120 at z 126); its half-nut's seat and bolts on the
/// carriage's, a loop through the bed (the carriage on the way, the nut on
/// the carriage, the feed in the track): both verified where the carriage
/// stands, x 280, never placed by, and consistent there, the nut on the
/// thread 260 from its start. The carriage's slide is the screw's turn
/// through the nut, the feed's own report's coupling; nothing interferes.
/// Red: the carriage placed 20 further along, off the nut, the loop is
/// refused (C0070), the holes off the holes they are bolted to.
#[test]
fn the_feed_lies_in_the_track_and_its_nut_meets_the_carriage() {
    let o = built("feed");
    let a = o.assembly().unwrap();
    let f = a.dof.each.iter().find(|i| i.name == "feed-1").unwrap();
    assert_eq!((f.dof, f.pending), (0, false));
    let at = |n: &str| o.instances().iter().find(|i| i.name == n).unwrap();
    assert_eq!(at("feed-1").placement.at(), [0.0, 0.0, 0.0]);
    let b = at("feed-1").bbox.unwrap();
    assert_eq!((b.min, b.max), ([10.0, 90.0, 110.0], [620.0, 150.0, 140.0]));
    let state = |m: &str| a.mates.iter().find(|x| x.name == m).unwrap().state;
    assert_eq!(
        ["nut-on-the-carriage", "nut-bolted"].map(state),
        ["consistent", "consistent"]
    );
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
    );
    let src = std::fs::read_to_string(examples().join("lathe.cad")).unwrap();
    let place = "carriage-1 place :at 280 mm 0 mm 140 mm";
    let o = in_project(
        "carriage-off-the-nut",
        &src.replace(place, "carriage-1 place :at 300 mm 0 mm 140 mm"),
    );
    let [Failure::Check(problems)] = o.failures() else {
        panic!("{:?}", o.failures());
    };
    assert_eq!(problems[0].kind.code(), "C0070", "{problems:?}");
    let m = problems[0].kind.message();
    assert!(
        m.contains("nut-bolted") && m.contains("off the hole"),
        "{m}"
    );
}

/// The belt (T6.5, the belt row; cad-core-015 ruling 1): the two grooves'
/// faces carry their pitch circles, Ø120 on the spindle's pulley and Ø60 on
/// the motor's, so their mate is a belt: on no pair's joint, verified
/// coplanar where the two stand, and coupling the spindle's turn to the
/// drive's by 60 / 120. The spindle's pulley is pressed on the headstock's
/// drive end, which rides on its spindle; so the lathe's report, nested,
/// names the spindle (`headstock-1's spindle-1 about x`) driven by the
/// belt, and counts it 0; the motor's pulley rides on the motor's rotor
/// (T6.5 step 2), the driver, counted there.
#[test]
fn the_belt_couples_the_spindles_turn_to_the_drives_by_the_pitch_circles() {
    let o = built("belt");
    let a = o.assembly().unwrap();
    let report: Vec<String> = a
        .dof
        .nested
        .iter()
        .map(|l| format!("{} [{}]", l.line(), l.dof))
        .collect();
    std::fs::write("target/lathe-out/report.txt", report.join("\n")).unwrap();
    let belted = a.mates.iter().find(|m| m.name == "belted").unwrap();
    assert_eq!(belted.state, "consistent");
    let spindle = a
        .dof
        .nested
        .iter()
        .find(|l| l.body == "headstock-1's spindle-1")
        .unwrap_or_else(|| panic!("{:?}", a.dof.nested));
    assert_eq!(
        (spindle.line().as_str(), spindle.dof),
        (
            "headstock-1's spindle-1 about x by 0.5 per turn of drive-1's motor-1's rotor-1 about x",
            0
        )
    );
}

/// Standing ruling 4, the proof of the machine (T6.5): the lathe's report,
/// nested through its sub-assemblies, names exactly the machine's freedoms
/// and nothing else: the tailstock along the bed; the carriage along it,
/// driven by the leadscrew's turn through the half-nut; the spindle about
/// its axis, driven by the belt from the motor's rotor; the quill along its
/// bore; the cross-slide across the bed; the tailstock's clamp screw about
/// its axis; the leadscrew about its axis; and the rotor about its own. Each
/// driven freedom is counted once, at its driver: six. Any other line is a
/// missing mate and any line short an over-constraint, both red: the
/// tailstock off its rail is planar, and the report says so.
#[test]
fn the_lathes_report_names_exactly_the_machines_freedoms() {
    let report = |o: &Outcome| -> (Vec<(String, u32)>, u32) {
        let n = &o.assembly().unwrap().dof.nested;
        (
            n.iter().map(|l| (l.line(), l.dof)).collect(),
            n.iter().map(|l| l.dof).sum(),
        )
    };
    let want: Vec<(String, u32)> = [
        (
            "headstock-1's spindle-1 about x by 0.5 per turn of drive-1's motor-1's rotor-1 about x",
            0,
        ),
        ("tailstock-1 along x", 1),
        ("tailstock-1's quill-1 along x", 1),
        ("tailstock-1's screw-1 about y", 1),
        (
            "carriage-1 along x, by 4 mm per turn of feed-1's screw-1 about x",
            0,
        ),
        ("carriage-1's cross-slide-1 along y", 1),
        ("feed-1's screw-1 about x", 1),
        ("drive-1's motor-1's rotor-1 about x", 1),
    ]
    .iter()
    .map(|(l, n)| ((*l).to_owned(), *n))
    .collect();
    assert_eq!(report(&built("ruling-4")), (want.clone(), 6));
    // red: the tailstock's tongue off its rail, a mate missing: planar
    let src = std::fs::read_to_string(examples().join("lathe.cad")).unwrap();
    let rail = "tailstock-1.tongue-side bed-1.rear-way-side mate :as tailstock-on-the-rail ( interface interface -- )\n";
    assert!(src.contains(rail));
    let o = in_project("tailstock-off-the-rail", &src.replace(rail, ""));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let (got, _) = report(&o);
    assert_ne!(got, want);
    assert!(
        got.contains(&("tailstock-1 along x, along y, about z".to_owned(), 3)),
        "{got:?}"
    );
}

/// A scratch copy of the examples with `edits` written over the files
/// they name, and `top` built.
fn edited(name: &str, edits: &[(&str, String)], top: &str) -> Outcome {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(examples()).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad" || x == "step") {
            std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
        }
    }
    for (file, src) in edits {
        std::fs::write(dir.join(file), src).unwrap();
    }
    build_file_with(&dir.join(top), &Persistent::new(), &dir.join("out"))
}

/// Interference beyond the nominal (T6.5): the two slides and the
/// cross-slide swept over their travels, five places each, each a whole
/// build with every pair checked, and nothing interferes anywhere. The
/// travels are the parts' own numbers: the carriage (120 long) from x 250,
/// where it would meet the headstock (to x 250), to 300, where it would
/// meet the tailstock (from 420), its half-nut carried with it (the feed's
/// nut placed 40 along from the carriage's end, on the thread); the
/// tailstock (160 long) from x 400, where it would meet the carriage (to
/// 400), to 440, the bed's end (600); the cross-slide (120 across) from 30
/// toward the front to 60 toward the back, its ends at the saddle's bridge's
/// (y −10 to 200), its 90. At each end the two that would meet have boxes
/// that meet and nothing in common (the kernel asked); the table, each pair
/// the kernel was asked about at each place, is written to
/// `target/lathe-out/sweep.txt`.
#[test]
fn the_slides_swept_over_their_travels_interfere_nowhere() {
    let lathe = std::fs::read_to_string(examples().join("lathe.cad")).unwrap();
    let feed = std::fs::read_to_string(examples().join("feed.cad")).unwrap();
    let carriage = std::fs::read_to_string(examples().join("carriage.cad")).unwrap();
    let five = |lo: f64, hi: f64| (0..5).map(move |k| lo + (hi - lo) * f64::from(k) / 4.0);
    let mut table = vec!["slide\tat\tpairs\tboxes meeting, nothing in common".to_owned()];
    let mut check = |slide: &str, at: f64, outcomes: &[&Outcome]| {
        let mut asked = 0;
        let mut meeting = Vec::new();
        for o in outcomes {
            assert_eq!(
                o.status(),
                Status::Built,
                "{slide} {at}: {:?}",
                o.failures()
            );
            let a = o.assembly().unwrap();
            for i in &a.interference {
                assert!(!i.interferes, "{slide} at {at}: {i:?}");
                if let Some(v) = i.volume {
                    asked += 1;
                    assert!(v.abs() < 1e-6, "{slide} at {at}: {i:?}");
                    meeting.push(format!("{}/{}", i.a, i.b));
                }
            }
        }
        table.push(format!("{slide}\t{at}\t{asked}\t{}", meeting.join(" ")));
    };
    let carriage_at = "carriage-1 place :at 280 mm 0 mm 140 mm";
    let nut_at = "nut-1 place :at 320 mm 120 mm 126 mm";
    assert!(lathe.contains(carriage_at) && feed.contains(nut_at));
    for x in five(250.0, 300.0) {
        let o = edited(
            &format!("sweep-carriage-{x}"),
            &[
                (
                    "lathe.cad",
                    lathe.replace(
                        carriage_at,
                        &format!("carriage-1 place :at {x} mm 0 mm 140 mm"),
                    ),
                ),
                (
                    "feed.cad",
                    feed.replace(
                        nut_at,
                        &format!("nut-1 place :at {} mm 120 mm 126 mm", x + 40.0),
                    ),
                ),
            ],
            "lathe.cad",
        );
        let c = o
            .instances()
            .iter()
            .find(|i| i.name == "carriage-1")
            .unwrap_or_else(|| panic!("{:?}", o.failures()));
        assert_eq!(c.placement.at(), [x, 0.0, 140.0]);
        check("carriage along x", x, &[&o]);
    }
    let tailstock_at = "tailstock-1 place :at 420 mm 0 mm 140 mm";
    assert!(lathe.contains(tailstock_at));
    for x in five(400.0, 440.0) {
        let o = edited(
            &format!("sweep-tailstock-{x}"),
            &[(
                "lathe.cad",
                lathe.replace(
                    tailstock_at,
                    &format!("tailstock-1 place :at {x} mm 0 mm 140 mm"),
                ),
            )],
            "lathe.cad",
        );
        let t = o
            .instances()
            .iter()
            .find(|i| i.name == "tailstock-1")
            .unwrap_or_else(|| panic!("{:?}", o.failures()));
        assert_eq!(t.placement.at(), [x, 0.0, 140.0]);
        check("tailstock along x", x, &[&o]);
    }
    let slide = "carriage-cross-slide instance :as cross-slide-1                             ( part -- instance )\n";
    assert!(carriage.contains(slide));
    for y in five(-30.0, 60.0) {
        let moved = carriage.replace(
            slide,
            &format!("{slide}cross-slide-1 place :at 0 mm {y} mm 0 mm\n"),
        );
        let edits = [("carriage.cad", moved)];
        let o = edited(&format!("sweep-cross-slide-{y}"), &edits, "lathe.cad");
        let own = edited(
            &format!("sweep-cross-slide-own-{y}"),
            &edits,
            "carriage.cad",
        );
        let c = own
            .instances()
            .iter()
            .find(|i| i.name == "cross-slide-1")
            .unwrap_or_else(|| panic!("{:?}", own.failures()));
        assert_eq!(c.placement.at(), [0.0, y, 0.0]);
        check("cross-slide along y", y, &[&o, &own]);
    }
    std::fs::create_dir_all("target/lathe-out").unwrap();
    std::fs::write("target/lathe-out/sweep.txt", table.join("\n")).unwrap();
}

/// The lathe built from `src` in a scratch copy of the examples.
fn in_project(name: &str, src: &str) -> Outcome {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(examples()).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad" || x == "step") {
            std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
        }
    }
    std::fs::write(dir.join("lathe.cad"), src).unwrap();
    build_file_with(&dir.join("lathe.cad"), &Persistent::new(), &dir.join("out"))
}

#[test]
fn the_lathes_documents_are_byte_stable() {
    built("stable-a");
    built("stable-b");
    let root = Path::new("target/lathe-out");
    for doc in [
        "Assembly.FCStd",
        "headstock/Assembly.FCStd",
        "bed/Part.FCStd",
        "tailstock/Assembly.FCStd",
        "feed/Assembly.FCStd",
    ] {
        assert_eq!(
            common::normalised(&root.join("stable-a").join(doc)),
            common::normalised(&root.join("stable-b").join(doc)),
            "{doc} differs"
        );
    }
}
