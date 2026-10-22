//! The bounded volume run at the T3 exit (V&S Scope: volume runs at a
//! tranche exit only, never inline): ignored, so the gate never runs them;
//! run by hand, `cargo test --release -p cad-engine --test volume --
//! --ignored --nocapture`, and the numbers they print are the receipt's.
//!
//! (a) Assembly scale: 50 instances, 10 made parts from the examples 5
//! each, set out in a grid on a grounded tbd base plate and mated to its
//! deck and bolt-pattern seats where the part offers them; checked and built
//! once, then built again elsewhere and the documents compared.
//! (c) Rehearsal stress: six sequential independent choice points in one
//! part build within the budget; three that depend on each other are
//! refused.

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

use cad_engine::api::{Persistent, Status, build, build_file_with, check_design};
use cad_vocab::api::Lexicon;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The ten made parts, by file, the name each is known by in the assembly,
/// and the interfaces it seats by on the base (face, bolt pattern) where it
/// offers them.
const PARTS: [(&str, &str, Option<&str>, Option<&str>); 10] = [
    ("bearing-cap.cad", "cap", Some("seat"), Some("bolt-holes")),
    ("cube-drawing.cad", "cube", None, None),
    ("plate.cad", "plate", None, None),
    ("spindle-housing.cad", "housing", None, None),
    ("spindle-housing-blind.cad", "blind", None, None),
    ("spindle-housing-dressed.cad", "dressed", None, None),
    ("spindle-housing-joined.cad", "joined", None, None),
    ("spindle-housing-patterned.cad", "patterned", None, None),
    (
        "spindle-housing-interfaces.cad",
        "offering",
        Some("bottom"),
        Some("feet"),
    ),
    ("spindle-housing-drawing.cad", "drawn", None, Some("feet")),
];

/// Instances of each part.
const EACH: usize = 5;

/// The assembly: the base a 2240 x 1020 x 20 mm tbd plate, grounded, its
/// deck and its bolt-pattern seats offered; each part's instances in a
/// column, 220 mm apart across and 200 mm up, standing on the deck; each
/// mated to the deck and the seats by what its part offers, pending until
/// the base is designed (Law 12), so set out by hand meanwhile.
fn assembly() -> String {
    let mut s = String::from(
        "\\ The T3 exit's volume run: 50 instances of 10 made parts on a tbd base plate.\n\
         tbd part :as base :envelope 2240 mm 1020 mm 20 mm\n\
         base expose :kind face :as deck\n\
         base expose :kind bolt-pattern :nominal Ø8 mm :as seats\n\
         base instance :as base-1\n\
         base-1 ground\n",
    );
    for (file, name, _, _) in PARTS {
        s.push_str(&format!("part \"{file}\" :as {name}\n"));
    }
    for (i, (_, name, face, bolts)) in PARTS.iter().enumerate() {
        for j in 0..EACH {
            let at = format!("{} mm {} mm 20 mm", 20 + 220 * i, 20 + 200 * j);
            s.push_str(&format!(
                "{name} instance :as {name}-{j}\n{name}-{j} place :at {at}\n"
            ));
            if let Some(f) = face {
                s.push_str(&format!(
                    "{name}-{j} interface {f} base-1 interface deck mate :as {name}-{j}-on-deck\n"
                ));
            }
            if let Some(b) = bolts {
                s.push_str(&format!(
                    "{name}-{j} interface {b} base-1 interface seats mate :as {name}-{j}-bolted\n"
                ));
            }
        }
    }
    s.push_str("bom\n");
    s
}

/// The design written out with its parts beside it, their GUI exports (SVG,
/// PDF) taken out: a headless run.
fn design(dir: &Path) -> PathBuf {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    for (file, ..) in PARTS {
        let src = std::fs::read_to_string(Path::new("../../examples").join(file)).unwrap();
        let headless: String = src
            .lines()
            .filter(|l| !l.contains("export :as svg") && !l.contains("export :as pdf"))
            .map(|l| format!("{l}\n"))
            .collect();
        std::fs::write(dir.join(file), headless).unwrap();
    }
    let path = dir.join("volume.cad");
    std::fs::write(&path, assembly()).unwrap();
    path
}

#[test]
#[ignore = "volume run: at a tranche exit only"]
fn fifty_instances_check_and_build_and_regenerate_byte_stable() {
    let root = Path::new("target/engine-out/volume");
    let path = design(&root.join("a"));
    let source = std::fs::read_to_string(&path).unwrap();
    let lexicon = Lexicon::base().unwrap();
    let started = Instant::now();
    let checked = check_design(&source, &lexicon, path.parent().unwrap());
    let check_time = started.elapsed();
    let r = &checked;
    assert!(!r.has_errors(), "{:?}", r.problems());
    let kernel = Persistent::new();
    let started = Instant::now();
    let o = build_file_with(&path, &kernel, &root.join("a/out"));
    let build_time = started.elapsed();
    assert_eq!(o.status(), Status::Partial, "{:?}", o.failures());
    let a = o.assembly().expect("the assembly's facts");
    assert_eq!(a.instances, 51);
    let asked = a.interference.iter().filter(|p| p.volume.is_some()).count();
    let clear = a.interference.iter().filter(|p| p.clear_by_bounds).count();
    let interfering = a.interference.iter().filter(|p| p.interferes).count();
    let b = o.budget();
    println!("volume (a): check {check_time:?}; build {build_time:?}");
    println!(
        "volume (a): rounds {}; kernel calls {}/{} (shared {}, repeated {}); worker starts {:?}",
        o.rounds(),
        b.used,
        b.limit,
        b.shared,
        b.repeated,
        o.kernel().and_then(|k| k.worker_starts)
    );
    println!(
        "volume (a): instances {}; pairs {}: asked {asked}, clear by bounds {clear}, interfering {interfering}",
        a.instances,
        a.interference.len()
    );
    println!(
        "volume (a): mobility {} (grounded {}, removed {}, pending mates {}); mates {}",
        a.dof.mobility,
        a.dof.grounded,
        a.dof.removed,
        a.dof.pending,
        a.mates.len()
    );
    println!(
        "volume (a): problems {:?}",
        o.problems()
            .iter()
            .map(|p| p.kind.code())
            .collect::<Vec<_>>()
    );
    // built again elsewhere: the same documents
    let again = design(&root.join("b"));
    let o2 = build_file_with(&again, &kernel, &root.join("b/out"));
    assert_eq!(o2.status(), Status::Partial, "{:?}", o2.failures());
    let one = common::normalised(&root.join("a/out/Assembly.FCStd"));
    let two = common::normalised(&root.join("b/out/Assembly.FCStd"));
    assert!(one == two, "the assembly's document differs between builds");
    println!(
        "volume (a): byte-stable over 2 builds: yes ({} entries)",
        one.len()
    );
}

/// A block with `n` blind pockets in a row, each its own choice point: its
/// depth, `20 mm :or 15 mm`. Apart, each pocket is live at its own step
/// only; in a chain (each crossing the one before) all are live together.
fn pockets(n: usize, apart: bool) -> String {
    let mut src = String::from(
        "xy sketch outline :at 0 mm\n  origin 400 mm 80 mm rect\nend-sketch\noutline 60 mm pad :as block\n",
    );
    for k in 0..n {
        let (x, d) = if apart {
            (20 + 60 * k, "Ø10 mm")
        } else {
            (60 + 20 * k, "Ø40 mm")
        };
        src.push_str(&format!(
            "xy sketch s{k} :at 60 mm\n  {x} mm 40 mm at {d} circle\nend-sketch\ns{k} {} to-depth pocket :as p{k}\n",
            if apart { "20 mm :or 15 mm" } else { "30 mm :or 25 mm" }
        ));
    }
    src
}

#[test]
#[ignore = "volume run: at a tranche exit only"]
fn six_independent_choice_points_build_and_three_dependent_are_refused() {
    let out = Path::new("target/engine-out/volume/choices");
    let _ = std::fs::remove_dir_all(out);
    let started = Instant::now();
    let o = build(&pockets(6, true), &out.join("apart"));
    let took = started.elapsed();
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let b = o.budget();
    assert!(b.used <= b.limit);
    let r = o.rehearsal().expect("rehearsed");
    assert_eq!(r.choices.len(), 6);
    println!(
        "volume (c): {} independent: built in {took:?}; forks {}; kernel calls {}/{} (shared {}, repeated {})",
        r.choices.len(),
        r.forks.len(),
        b.used,
        b.limit,
        b.shared,
        b.repeated
    );
    let lexicon = Lexicon::base().unwrap();
    let chained = cad_vocab::api::check(&pockets(3, false), &lexicon);
    let refused: Vec<String> = chained
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "C0075")
        .map(|p| p.kind.message())
        .collect();
    assert_eq!(refused.len(), 1, "{:?}", chained.problems());
    let o = build(&pockets(3, false), &out.join("chained"));
    assert_eq!(o.status(), Status::Failed, "{:?}", o.failures());
    println!("volume (c): 3 dependent: refused, {}", refused[0]);
}
