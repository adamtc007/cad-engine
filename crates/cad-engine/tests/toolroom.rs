//! The toolroom lathe's structure over envelopes (T7.0 step 2–3,
//! cad-core-024): `examples/toolroom-lathe/toolroom-lathe.cad`, every
//! sub-assembly a tbd whose envelope and nominal place are read from
//! `brief.cad`, checks clean and builds Partial; its mobility is the
//! structure's, each freedom predicted from its mates' kinds (S2) and named
//! on its instance; interference is read over the envelopes where they stand.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_engine::api::{
    build::build_file,
    outcome::{Outcome, Status},
};
use std::path::Path;

#[test]
fn the_toolroom_structure_builds_partial_with_its_freedoms_over_envelopes() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe.cad");
    let out = Path::new("target/engine-out/toolroom/structure");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    // T7.2 step 5: two modes on footprint 2, alternatives of one design
    // (`variant`; S5, the Huron and the common holder in one place before):
    // the outcome is the first's, `huron`, each beside it by name
    let names: Vec<&str> = o.variants().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["huron", "two-plane", "direct-mount"]);
    let a = o.assembly().expect("the structure's facts");
    // T7.1 (cad-core-025-R4): the bed, the headstock and the spindle are the
    // made parts, the spindle's drive pulley a tbd pressed on its journal;
    // T7.2 step 4 (cad-core-026): the saddle, the cross-slide, the rotary
    // table and the flush table (its own plate, A12) made too: 19 instances
    // (the huron variant: no common holder); T7.5 step 5 (cad-core-029-R4):
    // the two Babbitt shells pressed in the headstock's bore, 20
    assert_eq!((a.dof.instances, a.dof.grounded), (20, 1));
    // removed: T7.1's 90, the locks (S3c) 92; the flush table fixed on the
    // table's top, the table locked by its quartering index: 98, mobility 10;
    // the shells fixed, 6 each: 104, the mobility the same
    assert_eq!((a.dof.removed, a.dof.mobility), (104, 10));
    let one = |n: &str| {
        a.dof
            .each
            .iter()
            .find(|e| e.name == n)
            .map(|e| (e.dof, e.freedoms.clone(), e.pending))
            .unwrap()
    };
    let named = |f: &str| vec![f.to_owned()];
    // Z1 and X on the made parts, named on their axes; Z2 on the made bed's
    // rear way, an envelope; the spindle in its line-bored bearing
    assert_eq!(one("saddle-1"), (1, named("along x"), false));
    assert_eq!(one("cross-slide-1"), (1, named("along y"), false));
    assert_eq!(one("rear-carriage-1"), (1, named("along x"), true));
    assert_eq!(one("spindle-1"), (1, named("about x"), false));
    // the table on the D1-6 nose's taper (revolute), locked by its quartering
    // index at its nominal (A4); the tilt locked by its clamp (S3c) on the
    // made holder (T7.3 step 1), about the pivot's axis, at the radial
    // position its cardinal datums seat it at
    assert_eq!(
        one("table-1"),
        (0, named("about z, locked at 0 deg"), false)
    );
    assert_eq!(
        one("huron-output-1"),
        (0, named("about y, locked at 0 deg"), false)
    );
    // the made bed and headstock fixed, nothing pending
    for n in ["bed-1", "headstock-1"] {
        assert_eq!(one(n), (0, Vec::new(), false), "{n}");
    }
    // fixed: face and bolts; taper and face; face and a dowel pair; pressed
    for n in [
        "flush-1",
        "carrier-1",
        "qsm-1",
        "large-wheel-1",
        "radford-1",
        "huron-base-1",
        "pulley-1",
    ] {
        assert_eq!(one(n).0, 0, "{n}");
    }
    // read for interference where they stand: none of the made parts in
    // another; the envelopes over what they are pressed on or stand on (the
    // pulley on its journal, the holders over the flush table's pins), the
    // alternatives in one place (S5), and Z2 at x 900 against the slide's end
    // (design facts at guessed figures)
    let hits: Vec<(&str, &str)> = a
        .interference
        .iter()
        .filter(|i| i.interferes)
        .map(|i| (i.a.as_str(), i.b.as_str()))
        .collect();
    let made = [
        "bed-1",
        "headstock-1",
        "spindle-1",
        "saddle-1",
        "cross-slide-1",
        "table-1",
        "flush-1",
        "huron-base-1",
        "huron-output-1",
    ];
    assert!(
        !hits
            .iter()
            .any(|(x, y)| made.contains(x) && made.contains(y)),
        "{hits:?}"
    );
    for pair in [
        ("spindle-1", "pulley-1"),
        ("flush-1", "radford-1"),
        ("huron-output-1", "carrier-1"),
        ("qsm-1", "large-wheel-1"),
        ("cross-slide-1", "rear-carriage-1"),
        ("flush-1", "rear-carriage-1"),
        // the made Huron holder (T7.3 step 1): its pins in its dowel bores,
        // no hit on the flush table; its 160 swivel face over the Radford's
        // envelope at the 100 pitch (A5, swivel-face-dia), the carrier's
        // envelope over the base's cheek (carrier-x, carrier-z: A9, A10)
        ("radford-1", "huron-base-1"),
        ("radford-1", "huron-output-1"),
        ("huron-base-1", "carrier-1"),
    ] {
        assert!(hits.contains(&pair), "{pair:?} in {hits:?}");
    }
    assert_eq!(hits.len(), 9, "{hits:?}");
    // each variant builds with its own mobility, interference and bill: the
    // Huron and the common holder never in one build, the bill naming what
    // its variant holds
    let bill = |v: &cad_engine::api::outcome::Outcome| -> Vec<String> {
        v.assembly()
            .unwrap()
            .bom
            .as_ref()
            .unwrap()
            .iter()
            .map(|i| i.part.clone())
            .collect()
    };
    for (name, v) in o.variants() {
        let va = v.assembly().unwrap();
        assert!(v.failures().is_empty(), "{name}: {:?}", v.failures());
        assert_eq!(va.dof.mobility, 10, "{name}");
        assert!(
            !va.interference.iter().any(|i| i.interferes
                && [i.a.as_str(), i.b.as_str()].contains(&"common-1")
                && [i.a.as_str(), i.b.as_str()]
                    .iter()
                    .any(|x| x.starts_with("huron"))),
            "{name}"
        );
    }
    let (huron, direct) = (&o.variants()[0].1, &o.variants()[2].1);
    assert!(
        bill(huron).contains(&"huron-base".to_owned())
            && !bill(huron).contains(&"common-holder".to_owned())
    );
    assert!(
        bill(direct).contains(&"common-holder".to_owned())
            && !bill(direct).contains(&"huron-base".to_owned())
    );
    assert_eq!(direct.assembly().unwrap().dof.instances, 19);
    // Z1 swept over its travel (M4, T7.2): built at both ends, all the
    // saddle carries moved with it, the interference read at each
    let ends: Vec<(&str, f64)> = a
        .travel
        .iter()
        .map(|t| (t.instance.as_str(), t.at))
        .collect();
    assert_eq!(ends, [("saddle-1", 300.0), ("saddle-1", 900.0)]);
    for t in &a.travel {
        assert_eq!(t.not_swept, None, "{t:?}");
    }
    // design facts at the guessed figures (brief.cad, OQ2 ruled as guessed), not lexicon
    // gaps: at the headstock end the slide and the table reach the spindle
    // nose; at the far end Z1 runs into the Z2 carriage standing at x 900
    let at = |x: f64| -> Vec<(String, String)> {
        a.travel
            .iter()
            .find(|t| t.at == x)
            .unwrap()
            .interferes
            .clone()
    };
    let pair = |x: &str, y: &str| (x.to_owned(), y.to_owned());
    assert!(
        at(300.0).contains(&pair("spindle-1", "table-1")),
        "{:?}",
        at(300.0)
    );
    assert!(
        at(900.0).contains(&pair("saddle-1", "rear-carriage-1")),
        "{:?}",
        at(900.0)
    );
}

/// T7.1 step 1 (cad-core-023 S4): the spindle's D1-3 nose is a taper, its
/// cone exposed by gauge and included angle, Resolved on the `taper` sketch
/// feature's face and of its size there (C0047 as a journal before it).
#[test]
fn the_spindle_nose_is_a_d1_3_taper_resolved_on_its_cone() {
    let path = Path::new("../../examples").join("toolroom-lathe/spindle.cad");
    let out = Path::new("target/engine-out/toolroom/spindle");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let nose = o
        .interfaces()
        .iter()
        .find(|i| i.name == "nose-taper")
        .expect("the nose's taper");
    assert_eq!((nose.kind, nose.nominal), ("taper", Some(53.975)));
    assert!(nose.resolved, "{}", nose.resolution);
    // step 9: its sheet, the three views on it (rendered to sheets/)
    let t = o.outline("spindle").unwrap();
    assert_eq!(t.at("drawing").map(|n| n.kind()), Some("sheet"));
    assert_eq!(t.at("sheet-views").map(|n| n.kind()), Some("view-group"));
    assert_eq!(t.at("sheet-views.front").map(|n| n.kind()), Some("view"));
}

/// A7 (ruled 2026-10-28 on cad-core-025): the receiver is a taper. The
/// carrier body's socket is a cone cut about its z on a datum plane through
/// the receiver's axis (P3 serves that sketch's axes); the cassette's
/// register, turned, is its counterpart: both Ø80 at the gauge, the large
/// end at the face, at the D1 proportion.
#[test]
fn the_receiver_and_the_cassettes_register_are_tapers() {
    for (file, name) in [
        ("toolroom-lathe/carrier-body.cad", "receiver-register"),
        ("toolroom-lathe/qsm-housing.cad", "register"),
    ] {
        let path = Path::new("../../examples").join(file);
        let out = Path::new("target/engine-out").join(file.trim_end_matches(".cad"));
        let _ = std::fs::remove_dir_all(&out);
        let o = build_file(&path, &out);
        assert!(o.failures().is_empty(), "{file}: {:?}", o.failures());
        let i = o
            .interfaces()
            .iter()
            .find(|i| i.name == name)
            .unwrap_or_else(|| panic!("{file}: {name}"));
        assert_eq!((i.kind, i.nominal), ("taper", Some(80.0)), "{file}");
        assert!(i.resolved, "{file}: {}", i.resolution);
    }
}

/// P3 (cad-core-023): a face sketch's axes are served in the outline, in
/// the part's frame, so `0 mm -20 mm at` on a downward face is read before
/// the assembly finds it: on the radford holder's seat the sketch's u is
/// the part's y, its normal out of the material, down.
#[test]
fn a_face_sketchs_axes_are_served_in_the_outline() {
    let path = Path::new("../../examples").join("toolroom-lathe/radford-holder.cad");
    let out = Path::new("target/engine-out/toolroom/radford");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let t = o.outline("radford-holder").unwrap();
    let text = t.text("round-hole").unwrap();
    let first = text.lines().next().unwrap();
    for fact in ["origin=40,45,0", "u=0,1,0", "v=1,0,0", "normal=0,0,-1"] {
        assert!(first.contains(fact), "{fact} in {first}");
    }
    // on the XY plane the axes are the part's own: nothing to say
    let xy = t.text("block-outline").unwrap();
    assert!(!xy.lines().next().unwrap().contains("u="), "{xy}");
}

/// OQ1(b) on cad-core-025-R2: the plate a pin is pressed into offers it as
/// a journal, and face + pin + pin + clamps on one pair is the dowel-pair
/// row: each holder stands on the flush table's face, its round bore on the
/// table's round pin, its other on the relieved one, the clamps verified —
/// fixed, with no pin part between them (two dowel instances before, pressed
/// and home on their bores' floors). Step 8's three ride along.
#[test]
fn the_made_assemblys_holders_locate_on_the_tables_pins() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/toolroom/made");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let a = o.assembly().expect("the made assembly's facts");
    let state = |n: &str| a.mates.iter().find(|m| m.name == n).unwrap().state;
    let dof = |n: &str| a.dof.each.iter().find(|e| e.name == n).unwrap().dof;
    for n in ["radford-1", "huron-base-1"] {
        assert_eq!(dof(n), 0, "{n}");
    }
    for n in [
        "radford-located",
        "radford-oriented",
        "huron-located",
        "huron-oriented",
    ] {
        assert_eq!(state(n), "solved", "{n}");
    }
    for n in ["radford-clamped", "huron-clamped"] {
        assert_eq!(state(n), "consistent", "{n}");
    }
    assert!(!a.dof.each.iter().any(|e| e.name.ends_with("-pin")));
    // T7.3 step 2's entry (cad-core-027-R3): the made file's Huron seated on
    // its cardinal datum and locked by its clamp, as the structure's is
    let tilt = a
        .dof
        .each
        .iter()
        .find(|e| e.name == "huron-output-1")
        .unwrap();
    assert_eq!(
        (tilt.dof, tilt.freedoms.clone()),
        (0, vec!["about y, locked at 0 deg".to_owned()])
    );
    assert_eq!(state("tilt-cardinal"), "consistent");
    let holders: Vec<_> = a
        .interference
        .iter()
        .filter(|i| {
            let holder = |n: &str| n == "radford-1" || n == "huron-base-1";
            let on = |a: &str, b: &str| holder(a) && b == "flush-1";
            i.interferes && (on(&i.a, &i.b) || on(&i.b, &i.a))
        })
        .collect();
    assert!(holders.is_empty(), "{holders:?}");
    // T7.3 step 0 (cad-core-026 finding 6): the tbd main drive is placed at
    // brief.cad's figures, as the structure file places it, not left at the
    // origin inside the bed (the rear cassette is made and mated since T7.4
    // step 4: where it stands is a design fact, in the Z2 test)
    let unplaced: Vec<_> = a
        .interference
        .iter()
        .filter(|i| {
            let tbd = |n: &str| n == "main-drive-1";
            i.interferes && (tbd(&i.a) || tbd(&i.b))
        })
        .collect();
    assert!(unplaced.is_empty(), "{unplaced:?}");
    the_three_are_mated_at_the_briefs_centre_height(&o, "toolroom-lathe-made.cad");
}

/// P1 (cad-core-023, the coplanar-merge row): the bed's end plate is flush
/// with the bottom plate's end, and the two fuse into one face; `end-plate
/// left-of` resolves to it, and says it is merged (Lost C0041 before the
/// row; the bed one body of plates then, the bottom plate since step 8).
#[test]
fn a_plates_face_fused_flush_with_others_resolves_and_reports_the_merge() {
    let path = Path::new("../../examples").join("toolroom-lathe/bed-bottom.cad");
    let out = Path::new("target/engine-out/toolroom/bed-bottom");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let end = o
        .interfaces()
        .iter()
        .find(|i| i.name == "drive-end")
        .expect("the drive end");
    assert!(end.resolved, "{}", end.resolution);
    assert!(end.resolution.contains("merged"), "{}", end.resolution);
}

/// P2 (cad-core-023, a check row: Law 5): a pocket whose sketch plane bounds
/// the solid on the side it cuts toward cuts nothing, and the check refuses
/// it (the kernel left its walls Lost, C0041, and the check passed it): the
/// radford holder's dowel bores first written from an xy sketch at its
/// seat, cutting down and away from the block above.
#[test]
fn a_pocket_that_cuts_away_from_the_solid_is_refused_at_check() {
    let dir = Path::new("../../examples/toolroom-lathe");
    let src = std::fs::read_to_string(dir.join("radford-holder.cad")).unwrap();
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let nothing = |src: &str| -> Vec<String> {
        let report = cad_engine::api::build::check_design(src, &lexicon, dir);
        report
            .problems()
            .iter()
            .filter(|p| p.kind.code() == "C0090")
            .map(|p| p.kind.message())
            .collect()
    };
    assert!(nothing(&src).is_empty());
    let away = src.replacen(
        "block bottom-of sketch round-hole :at 0 mm",
        "xy sketch round-hole :at 0 mm",
        1,
    );
    let said = nothing(&away);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("cuts nothing"), "{said:?}");
}

/// P5 (cad-core-023): `:thread` on a bolt layout, the holes tapped to the
/// designation (C0010 before it): the flush table's clamp patterns are
/// M10x1.5, drawn at the tap drill, Resolved; holes wider than the thread's
/// major are no tapping, and refused.
#[test]
fn the_flush_tables_clamp_patterns_are_tapped_m10() {
    let path = Path::new("../../examples").join("toolroom-lathe/flush-table.cad");
    let out = Path::new("target/engine-out/toolroom/flush-table");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    for n in ["fp1-clamps", "fp2-clamps"] {
        let i = o.interfaces().iter().find(|i| i.name == n).unwrap();
        assert_eq!(
            (i.kind, i.nominal, i.thread.as_deref()),
            ("bolt-pattern", Some(8.5), Some("M10x1.5")),
            "{n}"
        );
        assert!(i.resolved, "{n}: {}", i.resolution);
    }
    let dir = Path::new("../../examples/toolroom-lathe");
    let src = std::fs::read_to_string(dir.join("flush-table.cad")).unwrap();
    let wide = src.replacen(
        "fp1-tapped walls-of expose :kind bolt-pattern :nominal clamp-tapping :thread M10x1.5",
        "fp1-tapped walls-of expose :kind bolt-pattern :nominal clamp-tapping :thread M8x1.25",
        1,
    );
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let report = cad_engine::api::build::check_design(&wide, &lexicon, dir);
    let said: Vec<String> = report
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "C0010")
        .map(|p| p.kind.message())
        .collect();
    assert_eq!(said.len(), 1, "{:?}", report.problems());
    assert!(said[0].contains("M8x1.25"), "{said:?}");
}

/// Step 8 (rulings on cad-core-025-R2, finding 1): the headstock's nose cheek
/// is flush with its base's end again (set 5 in before), its face fused with
/// the base's and reported merged (P1), the spindle's thrust face; the
/// bearing is bored from a datum plane 160 above the base's underside (the
/// face it stands on the bed by), not from the merged face's centre, which
/// moved it to 150.
#[test]
fn the_headstocks_cheek_is_flush_and_its_bearing_bored_from_the_base() {
    let path = Path::new("../../examples").join("toolroom-lathe/headstock.cad");
    let out = Path::new("target/engine-out/toolroom/headstock");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let face = |n: &str| o.interfaces().iter().find(|i| i.name == n).unwrap();
    assert!(
        face("shell-bore").resolved,
        "{}",
        face("shell-bore").resolution
    );
    let thrust = face("nose-face");
    assert!(
        thrust.resolved && thrust.resolution.contains("merged"),
        "{}",
        thrust.resolution
    );
    let t = o.outline("headstock").unwrap();
    let text = t.text("bearing-section").unwrap();
    let first = text.lines().next().unwrap();
    for fact in ["origin=150,100,160", "u=1,0,0"] {
        assert!(first.contains(fact), "{fact} in {first}");
    }
}

/// T7.5 step 5 (cad-core-029-R4): the Babbitt shell, one part pressed in
/// each cheek: its back Ø76 p6 for the line-bored H7 bore, its bore Ø60 H7
/// for the spindle's g6 journals, its flange's back the seat on the cheek and
/// its end the thrust face; its sheet marks the back as datum A, ground, the
/// bore's roughness, and the lining's bond in a note, each read back.
#[test]
fn the_babbitt_shell_is_a_pressed_lined_bearing_with_its_bond_noted() {
    let path = Path::new("../../examples").join("toolroom-lathe/babbitt-shell.cad");
    let out = Path::new("target/engine-out/toolroom/babbitt-shell");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    for n in ["bearing", "back", "seat", "end-face"] {
        let i = o.interfaces().iter().find(|i| i.name == n).unwrap();
        assert!(i.resolved, "{n}: {}", i.resolution);
    }
    // each mark on the board (its text read back from the kernel: a failure
    // above if it were not)
    let t = o.outline("babbitt-shell").unwrap();
    for n in [
        "datum-a",
        "ground-a",
        "bore-finish",
        "bond-note",
        "bond-test-note",
    ] {
        assert!(t.text(n).is_some(), "{n}");
    }
}

/// Step 8 (rulings on cad-core-025-R2): the bed is bolted, dowelled plates,
/// not one body — each wall on the bottom plate and the top on each wall by
/// a face, the two pins pressed in the plate below and one row of tie bolts
/// (OQ1(a), (b)): every plate fixed, the ties verified, the top on the rear
/// wall closing a loop and verified; no plate in another.
#[test]
fn the_bed_is_bolted_dowelled_plates() {
    let path = Path::new("../../examples").join("toolroom-lathe/bed.cad");
    let out = Path::new("target/engine-out/toolroom/bed");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let a = o.assembly().expect("the bed's facts");
    assert_eq!((a.dof.instances, a.dof.grounded), (4, 1));
    assert_eq!(a.dof.mobility, 0);
    let state = |n: &str| a.mates.iter().find(|m| m.name == n).unwrap().state;
    for n in ["front-wall-located", "rear-wall-oriented", "top-located"] {
        assert_eq!(state(n), "solved", "{n}");
    }
    for n in [
        "front-wall-tied",
        "rear-wall-tied",
        "top-tied-front",
        "top-on-rear",
        "top-located-rear",
        "top-oriented-rear",
        "top-tied-rear",
    ] {
        assert_eq!(state(n), "consistent", "{n}");
    }
    let hits: Vec<_> = a.interference.iter().filter(|i| i.interferes).collect();
    assert!(hits.is_empty(), "{hits:?}");
}

/// Step 8: the bed, the headstock and the spindle at the brief's depth,
/// mated in the made assembly: the bed grounded; the headstock on its seat, bolted (fixed); the
/// spindle in the line-bored bearing on its flange's back (revolute, its
/// rear journal verified) — its axis 160 over the seat, z 360, y 100 (§3.1
/// "approximately 150 mm" over the ways' top); its one freedom named; none
/// of the three in another. (The structure's three are still envelopes: on
/// the made parts, its GA built beside the made file's with the run store on
/// lost the bed's view — a finding of cad-core-025-R3.)
fn the_three_are_mated_at_the_briefs_centre_height(o: &Outcome, file: &str) {
    let a = o.assembly().expect("the assembly's facts");
    let one = |n: &str| {
        a.dof
            .each
            .iter()
            .find(|e| e.name == n)
            .map(|e| (e.dof, e.freedoms.clone()))
            .unwrap()
    };
    assert_eq!(one("headstock-1").0, 0, "{file}");
    assert_eq!(one("spindle-1"), (1, vec!["about x".to_owned()]), "{file}");
    let state = |n: &str| a.mates.iter().find(|m| m.name == n).unwrap().state;
    assert_eq!(state("spindle-rear-bearing"), "consistent", "{file}");
    let spindle = o
        .instances()
        .iter()
        .find(|i| i.name == "spindle-1")
        .unwrap();
    let b = spindle.bbox.unwrap();
    let centre = |k: usize| (b.min[k] + b.max[k]) / 2.0;
    assert!((centre(1) - 100.0).abs() < 1e-6, "{file}: {b:?}");
    assert!((centre(2) - 360.0).abs() < 1e-6, "{file}: {b:?}");
    // T7.5 step 5 (cad-core-029-R4; T7.1's ruling on cad-core-025-R2
    // OQ1(c)): a Babbitt shell pressed in each cheek of the line-bored bore
    // and seated by its flange (fixed, placed along the axis by the face);
    // the spindle runs in the nose shell on its end, the rear journal in the
    // tail shell verified — the loop through the headstock
    for n in ["tail-shell-1", "nose-shell-1"] {
        assert_eq!(one(n), (0, Vec::new()), "{file}: {n}");
    }
    for n in [
        "tail-shell-pressed",
        "tail-shell-seated",
        "nose-shell-pressed",
        "nose-shell-seated",
        "spindle-in-bearing",
        "spindle-thrust",
    ] {
        assert_eq!(state(n), "solved", "{file}: {n}");
    }
    let shell = |n: &str| {
        o.instances()
            .iter()
            .find(|i| i.name == n)
            .unwrap()
            .bbox
            .unwrap()
    };
    // the tail shell's back in the tail cheek (x 0 to 40), its flange outside
    // (−8); the nose shell's in the nose cheek (260 to 300), flange to 308
    let (t, s) = (shell("tail-shell-1"), shell("nose-shell-1"));
    for (got, want) in [
        (t.min[0], -8.0),
        (t.max[0], 40.0),
        (s.min[0], 260.0),
        (s.max[0], 308.0),
    ] {
        assert!((got - want).abs() < 1e-6, "{file}: {t:?} {s:?}");
    }
    assert!(
        (b.max[0] - 334.0).abs() < 1e-6,
        "{file}: the spindle on the shell's end: {b:?}"
    );
    let three = [
        "bed-1",
        "headstock-1",
        "spindle-1",
        "tail-shell-1",
        "nose-shell-1",
    ];
    let hits: Vec<_> = a
        .interference
        .iter()
        .filter(|i| i.interferes && three.contains(&i.a.as_str()) && three.contains(&i.b.as_str()))
        .collect();
    assert!(hits.is_empty(), "{file}: {hits:?}");
}

/// P6 (cad-core-023, ruled 2026-10-27; T7.2 step 3): the clamp matrix is one
/// 4-hole feature per footprint position — on the flush table two, at the
/// A5 pitch of 100 mm, each tapped M10 (P5) — never one interface: the whole
/// matrix written as one `bolt-pattern` of eight across and by is refused at
/// check (it passed before, an eight-hole "rectangle").
#[test]
fn the_clamp_matrix_is_one_four_hole_feature_per_footprint() {
    let dir = Path::new("../../examples/toolroom-lathe");
    let src = std::fs::read_to_string(dir.join("flush-table.cad")).unwrap();
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let report = cad_engine::api::build::check_design(&src, &lexicon, dir);
    let errors: Vec<_> = report
        .problems()
        .iter()
        .filter(|p| p.kind.code() != "C0034")
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let patterns: Vec<String> = report
        .offers()
        .iter()
        .filter(|o| o.kind.name() == "bolt-pattern")
        .map(|o| format!("{} {:?}", o.name, o.layout))
        .collect();
    assert_eq!(patterns.len(), 2, "{patterns:?}");
    for p in &patterns {
        assert!(p.contains("count: 4"), "{p}");
    }
    let one = src.replace(
        "fp1-tapped walls-of expose :kind bolt-pattern :nominal clamp-tapping :thread M10x1.5 :count clamp-count :across clamps-across :by clamps-by :as fp1-clamps",
        "fp1-tapped walls-of expose :kind bolt-pattern :nominal clamp-tapping :thread M10x1.5 :count 8 off :across 40 mm :by clamps-by :as clamp-matrix",
    );
    assert_ne!(one, src);
    let report = cad_engine::api::build::check_design(&one, &lexicon, dir);
    let said: Vec<String> = report
        .problems()
        .iter()
        .filter(|p| p.kind.message().contains("P6"))
        .map(|p| p.kind.message())
        .collect();
    assert_eq!(said.len(), 1, "{:?}", report.problems());
    assert!(
        said[0].contains("one 4-hole feature at each footprint position"),
        "{said:?}"
    );
}

/// T7.3 step 0 (ruled 2026-10-28 on cad-core-026 OQ1–OQ4): the figures
/// cad-core-026 kept in `lacking.cad` are the owner's ruled guesses in
/// brief.cad, not in a `lacking.cad`; the flush face
/// is brief.cad's `table-top` (A12), not a let of its own.
#[test]
fn the_briefs_figures_are_in_brief_cad_alone() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/toolroom-lathe");
    let brief = std::fs::read_to_string(dir.join("brief.cad")).unwrap();
    for name in [
        "tilt-clamp-pcd",
        "tilt-clamp-count",
        "tilt-clamp-bolt",
        "z1-travel-from",
        "z1-travel-to",
        "quarter-index-pcd",
        "quarter-index-count",
        "quarter-index-dia",
        "huron-output-stack-z",
        "carrier-stack-z",
        "cassette-stack-z",
        "common-stack-z",
        "tcp-gauge-length",
        "qsm-tcp-offset",
        // the T7.4 figures, ruled guesses (cad-core-028 ruling OQ4; A17)
        "er25-taper-dia",
        "er25-taper-angle",
        "large-wheel-dressed",
        "small-wheel-dressed",
        "z2-travel-from",
        "z2-travel-to",
    ] {
        assert!(brief.contains(&format!("let {name} ")), "{name}");
    }
    // a later item's lacking.cad (T7.3 step 1) holds none of them
    let lacking = std::fs::read_to_string(dir.join("lacking.cad")).unwrap_or_default();
    assert!(
        !lacking.contains("tilt-clamp")
            && !lacking.contains("stack-z")
            && !lacking.contains("tcp-")
            && !lacking.contains("er25-")
            && !lacking.contains("-dressed")
            && !lacking.contains("z2-travel")
    );
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad") {
            let src = std::fs::read_to_string(&p).unwrap();
            assert!(!src.contains("flush-face-z"), "{}", p.display());
        }
    }
}

/// T7.3 step 1 (§5.8): the Huron holder made in the structure — its base on
/// the common footprint with the dowel bores the table's pins enter (the
/// envelope-over-pins hits go), the output body on its swivel faces about
/// the pivot (revolute), locked by the tilt clamp and seated on its cardinal
/// datums at a principal working position; single-tilt (`huron`) and
/// two-plane (`two-plane`, a second swivel member) as variants of the
/// design beside the direct-mount mode.
#[test]
fn the_huron_holder_is_made_and_its_tilt_locked_at_a_cardinal_datum() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe.cad");
    let out = Path::new("target/engine-out/toolroom/huron");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    let names: Vec<&str> = o.variants().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["huron", "two-plane", "direct-mount"]);
    for (name, v) in o.variants().iter().filter(|(n, _)| n != "direct-mount") {
        assert!(v.failures().is_empty(), "{name}: {:?}", v.failures());
        let a = v.assembly().unwrap();
        let bom = a.bom.as_ref().unwrap();
        for part in ["huron-base", "huron-output"] {
            let item = bom.iter().find(|i| i.part == part).unwrap();
            assert!(!item.tbd, "{name}: {part} made");
        }
        let pins: Vec<_> = a
            .interference
            .iter()
            .filter(|i| {
                i.interferes
                    && [i.a.as_str(), i.b.as_str()].contains(&"flush-1")
                    && [i.a.as_str(), i.b.as_str()].contains(&"huron-base-1")
            })
            .collect();
        assert!(pins.is_empty(), "{name}: {pins:?}");
        let state = |n: &str| a.mates.iter().find(|m| m.name == n).unwrap().state;
        assert_eq!(state("tilt-cardinal"), "consistent", "{name}");
        let out = a
            .dof
            .each
            .iter()
            .find(|e| e.name == "huron-output-1")
            .unwrap();
        assert_eq!(out.dof, 0, "{name}: {out:?}");
        assert!(!out.pending, "{name}: {out:?}");
        assert_eq!(a.dof.mobility, 10, "{name}");
    }
    let two = &o.variants()[1].1.assembly().unwrap().dof.each;
    let swivel = two.iter().find(|e| e.name == "huron-swivel-1").unwrap();
    assert_eq!(swivel.dof, 0, "{swivel:?}");
    assert!(swivel.freedoms[0].contains("locked"), "{swivel:?}");
}

/// T7.3 step 2 (§5.8, §5.1; M5): the TCP as a frame on the carrier and the
/// cassette's own, resolved through the mates, the sub-assembly and the
/// locked tilt — one point where the cassette sits in the receiver; where it
/// stands against the tilt axis, the table's axis and the spindle's centre
/// line, as numbers (design facts at the ruled figures, for the owner).
#[test]
fn the_tcp_is_one_point_and_its_place_against_the_axes_is_a_number() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/toolroom/frames");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    let a = o.assembly().expect("the made assembly's facts");
    let f = |n: &str| a.frames.iter().find(|f| f.name == n).unwrap();
    let off = |p: [f64; 3], axis_of: &str| {
        let ax = f(axis_of);
        let d = [0, 1, 2].map(|k| p[k] - ax.origin[k]);
        let along: f64 = (0..3).map(|k| d[k] * ax.axis[k]).sum();
        (0..3)
            .map(|k| (d[k] - along * ax.axis[k]).powi(2))
            .sum::<f64>()
            .sqrt()
    };
    let (tcp, qsm) = (f("tcp"), f("qsm-tcp"));
    // §5.8 "shall resolve to the same TCP geometry": the carrier's and the
    // cassette's frames are the same point
    for k in 0..3 {
        assert!(
            (tcp.origin[k] - qsm.origin[k]).abs() < 1e-6,
            "{tcp:?} {qsm:?}"
        );
    }
    // on the tilt axis (the tool vector along it at this setting); the tilt
    // axis does not meet the table's: 52.2 from it, and the TCP 328.82
    assert!(off(tcp.origin, "tilt") < 1e-6);
    assert!((off(f("tilt").origin, "table") - 52.2015).abs() < 1e-3);
    assert!((off(tcp.origin, "table") - 328.8237).abs() < 1e-3);
    // M5, A6: the tool point against the spindle's centre height — above it
    // by 130, where A6's stack expected 70
    let over = tcp.origin[2] - f("spindle-centre").origin[2];
    assert!((over - 130.0).abs() < 1e-6, "{over}");
}

/// T7.3 step 4 (brief §5.9.2): the centre of gravity of what the tilt carries,
/// at each of its principal positions (radial 0 deg, axial 90 deg), against
/// the support polygon of the clamped faces, as numbers.
#[test]
fn the_carried_centre_of_gravity_is_swept_over_the_tilts_travel_against_the_clamped_faces() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/toolroom/cog");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    let a = o.assembly().expect("the made assembly's facts");
    let ends: Vec<_> = a
        .travel
        .iter()
        .filter(|t| t.instance == "huron-output-1")
        .collect();
    assert_eq!(ends.len(), 2, "{:?}", a.travel);
    let tilt = a.frames.iter().find(|f| f.name == "tilt").unwrap();
    for t in &ends {
        assert!(t.not_swept.is_none(), "{t:?}");
        let m = t.carried.expect("a mass fact at each position");
        assert!(t.carried_massless.is_empty(), "{t:?}");
        // the output body, the carrier's body and motor, the cassette (its housing, grown cavity, shafts, loose wheels, selectors and forks: T7.5b step 2)
        assert!((m.kg - 36.0234).abs() < 1e-3, "{m:?}");
        // the clamped faces: the Huron base's footprint, 80 x 90 on footprint 2
        assert_eq!(
            t.support,
            [[760.0, 75.0], [840.0, 75.0], [840.0, 165.0], [760.0, 165.0]]
        );
        // the turn about y moves the centre round the tilt axis (38.56 mm off it at both
        // positions) and leaves its y: outside the polygon by 71.22 mm in -y, at both
        let off = (0..3)
            .filter(|k| *k != 1)
            .map(|k| (m.centre[k] - tilt.origin[k]).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((off - 38.5551).abs() < 1e-3, "{off}");
        assert!((m.centre[1] - 3.7816).abs() < 1e-3, "{m:?}");
        let margin = t.support_margin.unwrap();
        assert!((margin + 71.2184).abs() < 1e-3, "{margin}");
    }
    // radial (0 deg): the centre 38.56 out along +x of the axis; axial (90 deg): 38.56 down
    let (at0, at90) = (ends[0].carried.unwrap(), ends[1].carried.unwrap());
    assert!((at0.centre[0] - tilt.origin[0] - 38.5551).abs() < 1e-3);
    assert!(
        (at90.centre[2] - tilt.origin[2] + 38.5551).abs() < 1e-3,
        "{at90:?}"
    );
}

/// T7.3 step 5: the cassette seated in the powered carrier's receiver
/// touches the carrier and does not cut into it. The motor on its boss stood
/// 110 from the receiver's axis, with the Ø120 motor body and the Ø110
/// cassette body 5 mm into each other (10 756.3 mm3 at the made file, traced
/// to the lens the two bodies share); the boss stands at 135 (a boss at 125 is tangent to the Huron bolt circle's hole), 20 mm clear of that Ø110, 5 mm clear of the re-laid Ø140 (T7.5b step 2).
#[test]
fn the_cassette_in_the_powered_carrier_does_not_interfere_with_it() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/toolroom/carrier-qsm");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    let a = o.assembly().expect("the made assembly's facts");
    let pair = a
        .interference
        .iter()
        .find(|i| i.a == "carrier-1" && i.b == "qsm-1")
        .expect("the pair is asked");
    assert!(!pair.interferes, "{pair:?}");
    assert!(pair.volume.unwrap_or(0.0) < 1e-3, "{pair:?}");
}

/// T7.3 step 6: the Huron base, output body and powered carrier each have
/// their sheet (a title block, the three views, the carrier's balloons and
/// parts list), and the GA is a sheet for each of the three modes, each with
/// its bill. (Direct-mount has no articulation, so single and two-plane are
/// two ways of the Huron mode, not a mode each of direct-mount: three GAs,
/// not four.)
#[test]
fn the_huron_parts_have_their_sheets_and_the_ga_is_one_sheet_per_mode() {
    let dir = Path::new("../../examples/toolroom-lathe");
    for (file, extra) in [
        ("huron-base.cad", &[][..]),
        ("huron-output.cad", &[][..]),
        (
            "powered-carrier.cad",
            &["body-balloon", "motor-balloon", "parts-list"][..],
        ),
    ] {
        let out = Path::new("target/engine-out/toolroom/sheets").join(file);
        let _ = std::fs::remove_dir_all(&out);
        let o = build_file(&dir.join(file), &out);
        assert_ne!(o.status(), Status::Failed, "{file}: {:?}", o.failures());
        let t = o.outline("part").unwrap();
        assert_eq!(t.at("drawing").map(|n| n.kind()), Some("sheet"), "{file}");
        for view in ["front", "top", "right"] {
            let path = format!("sheet-views.{view}");
            assert_eq!(t.at(&path).map(|n| n.kind()), Some("view"), "{file} {path}");
        }
        for name in extra {
            assert!(t.at(name).is_some(), "{file}: {name}");
        }
    }
    let o = build_file(
        &dir.join("toolroom-lathe.cad"),
        Path::new("target/engine-out/toolroom/ga-sheets"),
    );
    let names: Vec<&str> = o.variants().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["huron", "two-plane", "direct-mount"]);
    for (name, v) in o.variants() {
        let t = v.outline("part").unwrap();
        assert_eq!(t.at("ga").map(|n| n.kind()), Some("sheet"), "{name}");
        assert_eq!(t.at("ga-bill").map(|n| n.kind()), Some("sheet"), "{name}");
    }
    for p in [
        "ga-huron",
        "ga-two-plane",
        "ga-direct-mount",
        "ga-bill-huron",
        "ga-bill-two-plane",
        "ga-bill-direct-mount",
        "huron-base",
        "huron-output",
        "powered-carrier",
    ] {
        for ext in ["svg", "pdf"] {
            let f = dir.join("sheets").join(format!("{p}.{ext}"));
            assert!(
                std::fs::metadata(&f).is_ok_and(|m| m.len() > 10_000),
                "{}",
                f.display()
            );
        }
    }
}

/// T7.5b step 4 (ruling on cad-core-030 OQ2): the gearbox sheet draws the
/// sleeves in the bores at their three positions, no neutral: three pages of
/// TL-GB-001, each the cassette line for line with its own selection, read
/// from the train; the section through the shafts on each; the lid bolted.
#[test]
fn the_gearbox_sheet_draws_the_sleeves_at_their_three_positions() {
    let dir = Path::new("../../examples/toolroom-lathe");
    let lines = |file: &str| -> Vec<String> {
        std::fs::read_to_string(dir.join(file))
            .unwrap()
            .lines()
            .filter(|l| {
                !l.starts_with('\\')
                    && !l.is_empty()
                    && !l.contains(" place ")
                    && !l.contains("-selected ")
            })
            .take_while(|l| !l.starts_with("variant ") && !l.starts_with("bom"))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(lines("qsm-gearbox.cad"), lines("qsm-cassette.cad"));
    let out = Path::new("target/engine-out/toolroom/gearbox-sheet");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&dir.join("qsm-gearbox.cad"), out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    let want = [
        ("selection-1", "fine-1-wheel", "counter-1"),
        ("selection-2", "fine-2-wheel", "back-stage-wheel"),
        ("selection-3", "fine-3-wheel", "compound-wheel"),
    ];
    assert_eq!(o.variants().len(), want.len());
    for (name, fine, coarse) in want {
        let v = &o.variants().iter().find(|(n, _)| n == name).unwrap().1;
        let a = v.assembly().unwrap();
        let lines: Vec<String> = a.dof.nested.iter().map(|l| l.line()).collect();
        for l in [
            format!("counter-1 about x by 1 per turn of {fine} about x"),
            format!("spindle-1 about x by 1 per turn of {coarse} about x"),
        ] {
            assert!(lines.contains(&l), "{name}: {l}: {lines:?}");
        }
        let t = v.outline("part").unwrap();
        assert_eq!(t.at("drawing").map(|n| n.kind()), Some("sheet"), "{name}");
        assert!(t.at("gear-section").is_some(), "{name}");
        assert!(
            a.interference.iter().all(|i| !i.interferes),
            "{name}: {:?}",
            a.interference
        );
        for ext in ["svg", "pdf"] {
            let f = dir.join("sheets").join(format!("qsm-gearbox-{name}.{ext}"));
            assert!(
                std::fs::metadata(&f).is_ok_and(|m| m.len() > 10_000),
                "{}",
                f.display()
            );
        }
    }
}

/// T7.5b step 3 (ruling on cad-core-029-R5): the made file carries its own
/// bill: the GA and its parts list are two sheets of one number, on every
/// configuration; the structure's envelope bill stays the structure's.
#[test]
fn the_made_files_ga_and_its_bill_are_two_sheets_of_one_number() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/toolroom/made-bill");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert_ne!(o.status(), Status::Failed, "{:?}", o.failures());
    assert_eq!(o.variants().len(), 6);
    for (name, v) in o.variants() {
        let t = v.outline("part").unwrap();
        assert_eq!(t.at("drawing").map(|n| n.kind()), Some("sheet"), "{name}");
        assert_eq!(t.at("made-bill").map(|n| n.kind()), Some("sheet"), "{name}");
        assert!(t.at("made-parts-list").is_some(), "{name}");
    }
    let source = std::fs::read_to_string(&path).unwrap();
    let pages: Vec<&str> = source
        .lines()
        .filter(|l| l.contains("\"TL-GA-001\""))
        .filter_map(|l| l.split(":page \"").nth(1)?.split('"').next())
        .collect();
    assert_eq!(pages, ["1 of 2", "2 of 2"]);
    for mode in ["huron", "two-plane", "direct-mount"] {
        for ext in ["svg", "pdf"] {
            let f = Path::new("../../examples/toolroom-lathe/sheets")
                .join(format!("ga-made-bill-{mode}.{ext}"));
            assert!(
                std::fs::metadata(&f).is_ok_and(|m| m.len() > 10_000),
                "{}",
                f.display()
            );
        }
    }
}

/// T7.4 step 0 (cad-core-028): a bolt circle's holes are drawn at the
/// declared radius and turned with `polar :from`, not placed at seven-figure
/// coordinates; and `steel-density` is a brief figure (A16), not a guess in
/// `lacking.cad`.
#[test]
fn no_toolroom_file_draws_a_hole_at_a_seven_figure_literal() {
    let dir = Path::new("../../examples/toolroom-lathe");
    let mut long = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad") {
            for (n, l) in std::fs::read_to_string(&p).unwrap().lines().enumerate() {
                let code = l.split('\\').next().unwrap_or("");
                let digits = code
                    .split(|c: char| !(c.is_ascii_digit() || c == '.'))
                    .any(|w| w.split_once('.').is_some_and(|(_, f)| f.len() >= 5));
                if digits {
                    long.push(format!(
                        "{}:{}",
                        p.file_name().unwrap().to_string_lossy(),
                        n + 1
                    ));
                }
            }
        }
    }
    assert!(long.is_empty(), "{long:?}");
    let brief = std::fs::read_to_string(dir.join("brief.cad")).unwrap();
    let lacking = std::fs::read_to_string(dir.join("lacking.cad")).unwrap_or_default();
    assert!(brief.contains("let steel-density 7800 kg/m3") && brief.contains("tbd A16"));
    assert!(!lacking.contains("steel-density"));
}

/// A selector, a travel end, the rings it engages there.
type Engaged = (String, f64, Vec<(String, String)>);

/// T7.5b step 2 (cad-core-030; brief §6.1.2; A17; the dog row): the QSM
/// cassette's gearbox drawn whole — the input's three pinions in constant
/// mesh with three wheels loose on the countershaft, the back gear, two
/// wheels loose on the spindle, a selector keyed in each shaft and a fork on
/// rails for each. Every mesh and both dog mates are consistent where the
/// tree placed them; the report names the selected train through the
/// engaged dogs (fine 2 and the back gear); each selector's travel ends name
/// the rings it engages there; nothing interferes at the nominal.
#[test]
fn the_qsm_cassettes_gearbox_is_a_ratio_train_through_its_engaged_dogs() {
    let path = Path::new("../../examples").join("toolroom-lathe/qsm-cassette.cad");
    let out = Path::new("target/engine-out/toolroom/qsm-cassette");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let a = o.assembly().expect("the cassette's facts");
    let lines: Vec<String> = a
        .dof
        .nested
        .iter()
        .map(|l| format!("{} [{}]", l.line(), l.dof))
        .collect();
    for m in &a.mates {
        assert!(
            ["consistent", "solved", "grounded"].contains(&m.state),
            "{m:?}"
        );
    }
    assert_eq!(
        lines,
        [
            "input-1 about x [1]",
            "counter-1 about x by 1 per turn of fine-2-wheel about x [0]",
            "back-1 about x by -0.25 per turn of counter-1 about x [0]",
            "fine-fork along the holes [1]",
            "coarse-fork along the holes [1]",
            "spindle-1 about x by 1 per turn of back-stage-wheel about x [0]",
            "fine-1-wheel about x by -1 per turn of input-1 about x [0]",
            "fine-2-wheel about x by -0.6216216216216216 per turn of input-1 about x [0]",
            "fine-3-wheel about x by -0.3953488372093023 per turn of input-1 about x [0]",
            "fine-selector along x [1]",
            "back-stage-wheel about x by -0.9767441860465116 per turn of back-1 about x [0]",
            "compound-wheel about x by -0.25 per turn of back-1 about x [0]",
            "coarse-selector along x [1]",
        ]
    );
    // the other selections: each selector's travel ends, the rings engaged there
    let ends: Vec<Engaged> = a
        .travel
        .iter()
        .filter(|t| t.instance.ends_with("selector"))
        .map(|t| (t.instance.clone(), t.at, t.engaged.clone()))
        .collect();
    let ring = |x: &str, y: &str| vec![(x.to_owned(), y.to_owned())];
    assert_eq!(
        ends,
        [
            (
                "fine-selector".to_owned(),
                18.0,
                ring("fine-selector.dogs", "fine-1-wheel.dogs")
            ),
            (
                "fine-selector".to_owned(),
                44.0,
                ring("fine-selector.dogs", "fine-3-wheel.dogs")
            ),
            (
                "coarse-selector".to_owned(),
                -1.0,
                ring("coarse-selector.dogs", "counter-1.direct-dogs")
            ),
            (
                "coarse-selector".to_owned(),
                14.0,
                ring("coarse-selector.dogs", "compound-wheel.dogs")
            ),
        ]
    );
    assert!(
        a.interference.iter().all(|i| !i.interferes),
        "{:?}",
        a.interference
            .iter()
            .filter(|i| i.interferes)
            .collect::<Vec<_>>()
    );
}

/// T7.5b step 2 (cad-core-030): each of the nine ratios selected by its dog
/// mates — the two selectors placed at their engagements and the two dog
/// mates written — and read from the train the report names: the spindle's
/// turn per turn of the input, the product of the lines from the spindle
/// back to the input. Each within 4 % of the brief's 1.6 progression from
/// 4,000 rpm (§6.1.2), checked against the A17 lets' arithmetic.
#[test]
fn each_of_the_nine_ratios_is_selected_by_its_dogs_and_read_from_the_train() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/toolroom-lathe");
    let source = std::fs::read_to_string(dir.join("qsm-cassette.cad")).unwrap();
    // the cassette without its sheet or its travels: the selection alone
    let body: String = source
        .lines()
        .take_while(|l| !l.starts_with("\\ The sheet"))
        .filter(|l| !l.contains(" place ") && !l.contains("-selected "))
        .map(|l| format!("{l}\n"))
        .collect();
    let fine = [
        ("18", "fine-1-wheel"),
        ("32", "fine-2-wheel"),
        ("44", "fine-3-wheel"),
    ];
    let coarse = [
        ("-1", "counter-1.direct-dogs"),
        ("2", "back-stage-wheel.dogs"),
        ("14", "compound-wheel.dogs"),
    ];
    let mut nine = Vec::new();
    for (f_at, f_wheel) in fine {
        for (c_at, c_ring) in coarse {
            let name = format!("nine-{f_at}-{c_at}");
            let at = |shaft_from: f64, along: &str| shaft_from + along.parse::<f64>().unwrap();
            let src = format!(
                "{body}fine-selector place :at {} mm 0 mm 0 mm\ncoarse-selector place :at {} mm 0 mm 0 mm\nfine-selector.dogs {f_wheel}.dogs mate :as fine-selected\ncoarse-selector.dogs {c_ring} mate :as coarse-selected\n",
                at(40.0, f_at),
                at(105.0, c_at),
            );
            let file = dir.join(format!("zz-{name}.cad"));
            std::fs::write(&file, src).unwrap();
            let out = Path::new("target/engine-out/toolroom/nine").join(&name);
            let o = build_file(&file, &out);
            let _ = std::fs::remove_file(&file);
            assert!(o.failures().is_empty(), "{name}: {:?}", o.failures());
            let a = o.assembly().unwrap();
            // the spindle's turn per turn of the input, line by line
            let mut body_at = "spindle-1".to_owned();
            let mut by = 1.0;
            while body_at != "input-1" {
                let l = a
                    .dof
                    .nested
                    .iter()
                    .find(|l| l.body == body_at)
                    .unwrap_or_else(|| panic!("{name}: {body_at}"));
                let d = l
                    .driven
                    .as_ref()
                    .unwrap_or_else(|| panic!("{name}: {}", l.line()));
                by *= d.by.parse::<f64>().unwrap();
                body_at = d.driver.clone();
            }
            nine.push(1.0 / by.abs());
        }
    }
    nine.sort_by(f64::total_cmp);
    let brief = [
        4000.0, 2500.0, 1600.0, 1000.0, 630.0, 400.0, 250.0, 160.0, 100.0,
    ];
    for (r, rpm) in nine.iter().zip(brief) {
        let at = 4000.0 / r;
        assert!((at / rpm - 1.0).abs() < 0.04, "{at} for {rpm}: {nine:?}");
    }
    let want = [
        1.0, 1.6087, 2.5294, 4.0952, 6.5880, 10.3585, 16.0, 25.7391, 40.4706,
    ];
    for (r, w) in nine.iter().zip(want) {
        assert!((r - w).abs() < 1e-4, "{nine:?}");
    }
}

/// T7.4 step 3 (brief §5.8, §6.2.2): the QSM and the two grinders are
/// alternatives in the powered carrier's receiver, each owning its transform
/// to the common TCP: every cassette's frames (from its spindle bore and the
/// cassette face at the gauge length; the grinders' also from the working
/// face of the wheel or the point) are the carrier's `tcp`, to 1e-9 mm. The
/// grinders' belts: 1:1 and 3:1 by the pulleys' pitch circles; the cassette
/// interferes with nothing. T7.5 step 0: the slot was a file of its own
/// while the budget was the design's; the variants are the machine's now.
#[test]
fn the_cassettes_are_variants_of_the_machine_each_resolving_to_the_common_tcp() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/toolroom/cassettes");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    let want = [
        (
            "huron",
            "qsm-1",
            &["qsm-tcp"][..],
            "by -0.25 per turn of qsm-1's counter-1",
        ),
        (
            "large-wheel-grinder",
            "large-wheel-1",
            &["lw-tcp", "lw-tool"][..],
            "by 1 per turn of large-wheel-1's spindle-1",
        ),
        (
            "small-tool-grinder",
            "small-tool-1",
            &["st-tcp", "st-tool"][..],
            "by 0.3333333333333333 per turn of small-tool-1's spindle-1",
        ),
    ];
    for (name, cassette, frames, belt) in want {
        let v = &o.variants().iter().find(|(n, _)| n == name).unwrap().1;
        let a = v.assembly().expect("the variant's facts");
        let tcp = a.frames.iter().find(|f| f.name == "tcp").unwrap();
        for f in frames {
            let own = a
                .frames
                .iter()
                .find(|x| x.name == *f)
                .unwrap_or_else(|| panic!("{name}: {f}"));
            for k in 0..3 {
                assert!(
                    (own.origin[k] - tcp.origin[k]).abs() < 1e-9,
                    "{name} {f}: {own:?} {tcp:?}"
                );
            }
        }
        assert!(
            a.interference
                .iter()
                .all(|i| !i.interferes || (i.a != cassette && i.b != cassette)),
            "{name}: {:?}",
            a.interference
        );
        let lines: Vec<String> = a.dof.nested.iter().map(|l| l.line()).collect();
        assert!(lines.iter().any(|l| l.contains(belt)), "{name}: {lines:?}");
    }
}

/// T7.4 step 4 (brief §3.3): the rear carriage's vertical seat takes a centre
/// or a die head, the variants of the cassette slot on Z2; each stands its tool's
/// axis on the main spindle's centre line (y 100, z 360) and Z2 travels 600 to
/// 950 along the bed. The interferences at the ruled figures are design
/// facts, read at the nominal place (900) and at both ends of the travel.
#[test]
fn z2_takes_a_centre_or_a_die_head_on_the_spindles_centre_line_and_travels() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/toolroom/z2");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    let names: Vec<&str> = o.variants().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        [
            "huron",
            "two-plane",
            "direct-mount",
            "die-head",
            "large-wheel-grinder",
            "small-tool-grinder"
        ]
    );
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    for (name, v) in o.variants() {
        let a = v.assembly().expect("the variant's facts");
        let tool = a.frames.iter().find(|f| f.name == "z2-tool").unwrap();
        let centre = a
            .frames
            .iter()
            .find(|f| f.name == "spindle-centre")
            .unwrap();
        // the tool's axis is the spindle's centre line: the same y and z
        assert!(
            (tool.origin[1] - centre.origin[1]).abs() < 1e-6,
            "{name}: {tool:?}"
        );
        assert!(
            (tool.origin[2] - centre.origin[2]).abs() < 1e-6,
            "{name}: {tool:?}"
        );
        let ends: Vec<_> = a
            .travel
            .iter()
            .filter(|t| t.instance == "rear-carriage-1")
            .collect();
        let at: Vec<f64> = ends.iter().map(|t| t.at).collect();
        assert_eq!(at, [600.0, 950.0], "{name}");
        // the interferences below are the Huron mode's (T7.5 step 2: the
        // two-plane and direct-mount modes' are the whole machine's test)
        if name == "two-plane" || name == "direct-mount" {
            continue;
        }
        // the far end clears everything but what the Radford and the Huron base stand on already
        assert_eq!(
            ends[1].interferes,
            [
                pair("radford-1", "huron-base-1"),
                pair("radford-1", "huron-output-1")
            ],
            "{name}"
        );
        // the near end swings the carriage and its cassette into the cross-slide, the table,
        // the flush plate, the Radford, the Huron base and output, and the carrier
        for with in [
            "cross-slide-1",
            "table-1",
            "flush-1",
            "radford-1",
            "huron-base-1",
        ] {
            assert!(
                ends[0]
                    .interferes
                    .iter()
                    .any(|p| p.0 == with && p.1 == "rear-carriage-1"),
                "{name}: {with}: {:?}",
                ends[0].interferes
            );
        }
        assert!(
            ends[0]
                .interferes
                .contains(&pair("carrier-1", "rear-cassette-1")),
            "{name}: {:?}",
            ends[0].interferes
        );
        // at the nominal place: the cassette stands in the carrier's box (5 250 mm3), as
        // the carriage does in the cross-slide (20 000) and the flush plate (12 000)
        let hit = |x: &str, y: &str| {
            a.interference
                .iter()
                .find(|i| i.a == x && i.b == y)
                .and_then(|i| i.volume)
        };
        assert_eq!(hit("carrier-1", "rear-cassette-1"), Some(5250.0), "{name}");
        assert_eq!(
            hit("cross-slide-1", "rear-carriage-1"),
            Some(20000.0),
            "{name}"
        );
        assert_eq!(hit("flush-1", "rear-carriage-1"), Some(12000.0), "{name}");
    }
}

/// T7.4 step 5 (brief §5.9.2): every made part has its density, so the whole
/// machine has a mass and each sweep carries everything it carries: the
/// saddle along Z1 (the cross-slide, the table, the plate, the holders, the
/// carrier and the cassette), the tilt, and Z2 (the carriage and its
/// cassette). The margin is the distance of the carried centre inside the
/// support polygon, as a number per position; negative is outside.
///
/// T7.5 step 0: the cassette slot's variants are the made file's (the QSM
/// with the centre the reference; the die head; each grinder), each built on
/// a kernel budget of its own (cad-core-028 ruling OQ3) and the design's
/// total reported beside; a margin outside the polygon is a W0005 warning
/// naming the instance, the position and the margin (cad-core-027-R4 ruling
/// OQ3), never a refusal. T7.5 step 2 (cad-core-029 ruling OQ2): six named
/// configurations — the three structural modes with the QSM and the centre,
/// the die head and the grinders on the Huron mode; in the two-plane mode the
/// first swivel is what turns, and direct-mount has no tilt to warn of.
#[test]
fn the_whole_machines_mass_and_the_margins_are_numbers_per_position() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/toolroom/whole-mass");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert_ne!(o.status(), Status::Failed, "{:?}", o.failures());
    // T7.5 step 5: each whole 0.5505 kg more, the two Babbitt shells less
    // the headstock's bore grown from Ø60 to their Ø76 backs
    // T7.5b step 2: the QSM cassette re-laid; the two-plane tilt's margin now
    // differs between its ends
    // (variant, whole kg, Z1's kg and margins at 300 and 900, the tilt (what
    // turns, its kg and margins at 0 and 90; none in direct-mount), Z2's kg and
    // margins at 600 and 950)
    type Row = (
        &'static str,
        f64,
        (f64, f64, f64),
        Option<(&'static str, f64, f64, f64)>,
        (f64, f64, f64),
    );
    let z2 = (35.4200, 39.4844, 20.0699);
    let want: [Row; 6] = [
        (
            "huron",
            382.9077,
            (139.2038, 74.3531, 41.0710),
            Some(("huron-output-1", 36.0234, -71.2184, -71.2184)),
            z2,
        ),
        (
            "two-plane",
            414.6883,
            (170.9844, 65.9330, 32.6510),
            Some(("huron-swivel-1", 67.8039, -56.0008, -49.9496)),
            z2,
        ),
        (
            "direct-mount",
            372.5206,
            (128.8167, 76.3476, 43.0656),
            None,
            z2,
        ),
        (
            "die-head",
            382.5631,
            (139.2038, 74.3531, 41.0710),
            Some(("huron-output-1", 36.0234, -71.2184, -71.2184)),
            (35.0754, 39.0943, 19.6798),
        ),
        (
            "large-wheel-grinder",
            384.7202,
            (141.0163, 72.0128, 38.7308),
            Some(("huron-output-1", 37.8358, -76.0115, -76.0115)),
            z2,
        ),
        (
            "small-tool-grinder",
            382.0351,
            (138.3312, 76.5420, 43.2600),
            Some(("huron-output-1", 35.1507, -64.5898, -64.5898)),
            z2,
        ),
    ];
    assert_eq!(o.variants().len(), want.len());
    let mut total = 0;
    for (name, whole, (z1_kg, z1_near, z1_far), tilt, (z2_kg, z2_near, z2_far)) in want {
        let v = &o.variants().iter().find(|(n, _)| n == name).unwrap().1;
        // each variant its own build, within a budget of its own
        let b = v.budget();
        assert!(
            b.used > 0 && b.used <= b.limit && b.limit == 200,
            "{name}: {b:?}"
        );
        total += b.used;
        let a = v.assembly().expect("the variant's facts");
        assert!(a.massless.is_empty(), "{name}: {:?}", a.massless);
        assert!(
            (a.mass.unwrap().kg - whole).abs() < 1e-3,
            "{name}: {:?}",
            a.mass
        );
        let at = |who: &str, x: f64| {
            a.travel
                .iter()
                .find(|t| t.instance == who && (t.at - x).abs() < 1e-9)
                .unwrap_or_else(|| panic!("{name}: {who} at {x}"))
        };
        for t in &a.travel {
            assert!(
                t.not_swept.is_none() && t.carried_massless.is_empty(),
                "{name}: {t:?}"
            );
        }
        let mut swept = vec![
            ("saddle-1", z1_kg, [(300.0, z1_near), (900.0, z1_far)]),
            (
                "rear-carriage-1",
                z2_kg,
                [(600.0, z2_near), (950.0, z2_far)],
            ),
        ];
        if let Some((who, kg, at_0, at_90)) = tilt {
            swept.push((who, kg, [(0.0, at_0), (90.0, at_90)]));
        }
        for (who, kg, ends) in swept {
            for (x, margin) in ends {
                let t = at(who, x);
                assert!((t.carried.unwrap().kg - kg).abs() < 1e-3, "{name}: {t:?}");
                assert!(
                    (t.support_margin.unwrap() - margin).abs() < 1e-3,
                    "{name}: {t:?}"
                );
            }
        }
        // the tilt's two ends outside the clamped footprint: a warning each,
        // naming the instance, the position in its freedom's unit (ruling
        // OQ3) and the margin; nothing else warns so
        let warned: Vec<String> = v
            .problems()
            .iter()
            .filter(|p| p.kind.code() == "W0005")
            .map(|p| p.kind.message())
            .collect();
        assert!(v.problems().iter().all(|p| !p.is_error()), "{name}");
        let Some((who, _, at_0, at_90)) = tilt else {
            assert!(warned.is_empty(), "{name}: {warned:?}");
            continue;
        };
        assert_eq!(warned.len(), 2, "{name}: {warned:?}");
        for (w, (deg, margin)) in warned.iter().zip([("0", at_0), ("90", at_90)]) {
            assert!(
                w.contains(&format!("`{who}`"))
                    && w.contains(&format!("at {deg} deg of its travel"))
                    && w.contains(&format!("{:.4} mm outside", -margin)),
                "{name}: {w}"
            );
        }
    }
    // the design's total beside: more than one variant's budget, which is
    // why the budget is per variant
    assert_eq!(o.budget().total, total);
    assert!(total > 200, "{total}");
}

/// T7.4 step 6: the cassettes and the rear carriage have their sheets — the
/// three cassette assemblies each a bill, front, top and right views, a
/// balloon on every body and a parts list; the rear carriage's own — each
/// rendered to sheets/ as SVG and PDF.
#[test]
fn the_cassettes_and_the_rear_carriage_have_their_sheets() {
    let dir = Path::new("../../examples/toolroom-lathe");
    let grinder = &["housing-balloon-0", "input-balloon-1", "spindle-balloon-2"][..];
    for (file, balloons) in [
        (
            "qsm-cassette.cad",
            &["housing-balloon-0", "lid-balloon", "spindle-balloon-1"][..],
        ),
        ("large-wheel-cassette.cad", grinder),
        ("small-tool-cassette.cad", grinder),
        ("rear-carriage.cad", &[][..]),
    ] {
        let out = Path::new("target/engine-out/toolroom/sheets-t74").join(file);
        let _ = std::fs::remove_dir_all(&out);
        let o = build_file(&dir.join(file), &out);
        assert_ne!(o.status(), Status::Failed, "{file}: {:?}", o.failures());
        let t = o.outline("part").unwrap();
        assert_eq!(t.at("drawing").map(|n| n.kind()), Some("sheet"), "{file}");
        for view in ["front", "top", "right"] {
            let path = format!("sheet-views.{view}");
            assert_eq!(t.at(&path).map(|n| n.kind()), Some("view"), "{file} {path}");
        }
        for name in balloons {
            assert!(t.at(name).is_some(), "{file}: {name}");
        }
        if !balloons.is_empty() {
            assert!(t.at("parts-list").is_some(), "{file}");
        }
    }
    for p in [
        "qsm-cassette",
        "large-wheel-cassette",
        "small-tool-cassette",
        "rear-carriage",
    ] {
        for ext in ["svg", "pdf"] {
            let f = dir.join("sheets").join(format!("{p}.{ext}"));
            assert!(
                std::fs::metadata(&f).is_ok_and(|m| m.len() > 10_000),
                "{}",
                f.display()
            );
        }
    }
}

/// T7.5 step 2 (cad-core-029 ruling OQ2): the machine whole is six named
/// configurations of one design, each its own build; the mobility report of
/// each names exactly the brief's freedoms — Z1 and Z2 along the bed, X
/// across it, the main spindle's turn, the rotary table and the tilt(s)
/// locked at their indexes, the cassette's ratio train nested (the main
/// drive is tbd, its three freedoms pending until it is made: Law 12) — and
/// interference is read at the nominal and at both ends of every travel
/// (the slides and the articulation). The two-plane and direct-mount modes'
/// interferences at the ruled figures are design facts, with the lets that
/// move them.
#[test]
fn the_machine_whole_is_six_configurations_naming_the_briefs_freedoms() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/toolroom/whole");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert_ne!(o.status(), Status::Failed, "{:?}", o.failures());
    let common = [
        "main-drive-1 along y, along z, about x [3]",
        "saddle-1 along x [1]",
        "rear-carriage-1 along x [1]",
        "cross-slide-1 along y [1]",
        "spindle-1 about x [1]",
        "table-1 about z, locked at 0 deg [0]",
    ];
    let qsm = [
        "qsm-1's input-1 about x [1]",
        "qsm-1's counter-1 about x by 1 per turn of qsm-1's fine-2-wheel about x [0]",
        "qsm-1's back-1 about x by -0.25 per turn of qsm-1's counter-1 about x [0]",
        "qsm-1's fine-fork along the holes [1]",
        "qsm-1's coarse-fork along the holes [1]",
        "qsm-1's spindle-1 about x by 1 per turn of qsm-1's back-stage-wheel about x [0]",
        "qsm-1's fine-1-wheel about x by -1 per turn of qsm-1's input-1 about x [0]",
        "qsm-1's fine-2-wheel about x by -0.6216216216216216 per turn of qsm-1's input-1 about x [0]",
        "qsm-1's fine-3-wheel about x by -0.3953488372093023 per turn of qsm-1's input-1 about x [0]",
        "qsm-1's fine-selector along x [1]",
        "qsm-1's back-stage-wheel about x by -0.9767441860465116 per turn of qsm-1's back-1 about x [0]",
        "qsm-1's compound-wheel about x by -0.25 per turn of qsm-1's back-1 about x [0]",
        "qsm-1's coarse-selector along x [1]",
    ];
    let tilt = ["huron-output-1 about y, locked at 0 deg [0]"];
    let two = [
        "huron-swivel-1 about y, locked at 0 deg [0]",
        "huron-output-1 about x, locked at -90 deg [0]",
    ];
    let mode: [(&str, &[&str], &[&str]); 4] = [
        ("huron", &tilt, &qsm),
        ("two-plane", &two, &qsm),
        ("direct-mount", &[], &qsm),
        ("die-head", &tilt, &qsm),
    ];
    for (name, holder, cassette) in mode {
        let v = &o.variants().iter().find(|(n, _)| n == name).unwrap().1;
        let a = v.assembly().expect("the variant's facts");
        let lines: Vec<String> = a
            .dof
            .nested
            .iter()
            .map(|l| format!("{} [{}]", l.line(), l.dof))
            .collect();
        let want: Vec<&str> = common
            .iter()
            .chain(holder)
            .chain(cassette)
            .copied()
            .collect();
        assert_eq!(lines, want, "{name}");
        // every travel swept at both ends, its interference read there
        assert!(
            a.travel.iter().all(|t| t.not_swept.is_none()),
            "{name}: {:?}",
            a.travel
        );
    }
    for name in ["large-wheel-grinder", "small-tool-grinder"] {
        let v = &o.variants().iter().find(|(n, _)| n == name).unwrap().1;
        let lines: Vec<String> = v
            .assembly()
            .unwrap()
            .dof
            .nested
            .iter()
            .map(|l| format!("{} [{}]", l.line(), l.dof))
            .collect();
        assert_eq!(
            lines[..7],
            common
                .iter()
                .chain(&tilt)
                .map(|l| (*l).to_owned())
                .collect::<Vec<_>>()[..],
            "{name}"
        );
    }
    let hit = |name: &str, x: &str, y: &str| {
        let v = &o.variants().iter().find(|(n, _)| n == name).unwrap().1;
        v.assembly()
            .unwrap()
            .interference
            .iter()
            .find(|i| i.a == x && i.b == y && i.interferes)
            .and_then(|i| i.volume)
            .map(|v| (v * 1e4).round() / 1e4)
    };
    // the two-plane mode at the ruled figures: the second swivel turns the
    // output to -90 deg about x, so the carrier stands out along +x, its TCP
    // at (1190, 25, 490), into the rear cassette (the second swivel's
    // cardinal seating, `swivel-block` and Z2's place, `rear-carriage-x`, move it)
    assert_eq!(
        hit("two-plane", "carrier-1", "rear-cassette-1"),
        Some(242068.7244)
    );
    assert_eq!(
        hit("two-plane", "qsm-1", "rear-cassette-1"),
        Some(30761.072)
    );
    assert_eq!(
        hit("two-plane", "radford-1", "huron-swivel-1"),
        Some(20198.6729)
    );
    // direct-mount: the Ø160 receiver disc and the carrier on it reach over
    // footprint 1's Radford holder (`footprint-pitch`, A5, moves them)
    assert_eq!(
        hit("direct-mount", "radford-1", "common-1"),
        Some(37391.1261)
    );
    assert_eq!(
        hit("direct-mount", "radford-1", "carrier-1"),
        Some(33463.1639)
    );
    assert_eq!(
        hit("direct-mount", "carrier-1", "rear-cassette-1"),
        Some(18000.0)
    );
    let tcp = |name: &str| {
        let v = &o.variants().iter().find(|(n, _)| n == name).unwrap().1;
        v.assembly()
            .unwrap()
            .frames
            .iter()
            .find(|f| f.name == "tcp")
            .unwrap()
            .origin
            .map(|c| (c * 1e6).round() / 1e6)
    };
    assert_eq!(tcp("huron"), [800.0, -205.0, 490.0]);
    assert_eq!(tcp("two-plane"), [1190.0, 25.0, 490.0]);
    assert_eq!(tcp("direct-mount"), [800.0, 120.0, 690.0]);
    // the design's total: six builds of their own, none past its budget
    let used: Vec<u32> = o.variants().iter().map(|(_, v)| v.budget().used).collect();
    assert!(used.iter().all(|u| *u <= 200), "{used:?}");
    assert_eq!(o.budget().total, used.iter().sum::<u32>());
}

/// T7.5 step 3 (brief §6.1.2; ruling on cad-core-028 OQ2): the gearbox's
/// layout as a `let` set proposed for the owner's brief (A17), in
/// lacking.cad: a 3 × 3 of a fine stage (three constant-mesh pairs on one
/// centre, a dog sleeve between) and a coarse stage on the spindle's axis
/// (direct; through a back-gear shaft, 17/68 then 42/43; the compound 17/68
/// twice), the belt 1:1. The nine spindle reductions are the
/// brief's 1.6 progression (100 – 160 – … – 4,000 rpm) within 4 % each,
/// the range past 40:1, and each stage's pairs share a centre distance.
#[test]
fn the_gearboxs_nine_ratios_are_the_briefs_progression_from_the_layouts_lets() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/toolroom-lathe");
    let lacking = std::fs::read_to_string(dir.join("lacking.cad")).unwrap();
    let teeth = |name: &str| -> f64 {
        let line = lacking
            .lines()
            .find(|l| l.starts_with(&format!("let {name} ")))
            .unwrap_or_else(|| panic!("{name}"));
        assert!(line.contains(";; tbd A17"), "{line}");
        line.split_whitespace().nth(2).unwrap().parse().unwrap()
    };
    let fine: Vec<(f64, f64)> = (1..=3)
        .map(|k| {
            (
                teeth(&format!("fine-{k}-pinion")),
                teeth(&format!("fine-{k}-wheel")),
            )
        })
        .collect();
    let coarse = (teeth("coarse-pinion"), teeth("coarse-wheel"));
    let back = (teeth("back-pinion"), teeth("back-wheel"));
    // one centre a stage: the pairs' tooth sums equal
    assert!(fine.iter().all(|(p, w)| p + w == 60.0), "{fine:?}");
    assert!(coarse.0 + coarse.1 == 85.0 && back.0 + back.1 == 85.0);
    // the coarse stage: direct, through the back gear's two pairs, the compound
    let by = coarse.1 / coarse.0;
    let stages = [1.0, by * back.1 / back.0, by * by];
    let mut nine: Vec<f64> = stages
        .iter()
        .flat_map(|c| fine.iter().map(move |(p, w)| w / p * c))
        .collect();
    nine.sort_by(f64::total_cmp);
    let brief = [
        4000.0, 2500.0, 1600.0, 1000.0, 630.0, 400.0, 250.0, 160.0, 100.0,
    ];
    for (r, rpm) in nine.iter().zip(brief) {
        let at = 4000.0 / r;
        assert!((at / rpm - 1.0).abs() < 0.04, "{at} for {rpm}: {nine:?}");
    }
    assert!(nine[8] / nine[0] > 40.0, "{nine:?}");
}

/// The balloon crowding (T7.5, cad-core-029-R5; the V&S balloon row): on
/// each GA, no two bubbles in one view nearer than a bubble's clearance on
/// the sheet (15 mm; the views at 1:15), where the saddle stack's shared
/// the one place before; each tip still on its instance's edge.
#[test]
fn the_gas_bubbles_stand_clear_of_each_other() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe.cad");
    let out = Path::new("target/engine-out/toolroom/ga-bubbles");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file(&path, out);
    assert!(o.failures().is_empty(), "{:?}", o.failures());
    for (name, v) in o.variants() {
        let a = v.assembly().expect("the variant's facts");
        for (i, p) in a.balloons.iter().enumerate() {
            assert!(p.edge.is_some(), "{name}: {p:?}");
            for q in a.balloons.iter().skip(i + 1).filter(|q| q.view == p.view) {
                let d = (p.bubble[0] - q.bubble[0]).hypot(p.bubble[1] - q.bubble[1]) / 15.0;
                assert!(
                    d >= 15.0 - 1e-6,
                    "{name}: {} and {} {d:.1} mm apart",
                    p.name,
                    q.name
                );
            }
        }
    }
}
