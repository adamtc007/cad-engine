//! The bounded volume run at the T3 exit (V&S Scope: volume runs at a
//! tranche exit only, never inline): ignored, so the gate never runs them;
//! run by hand, `cargo test --release -p cad-engine --test volume --
//! --ignored --nocapture`, and the numbers they print are the receipt's.
//!
//! (a) Assembly scale: 50 instances, 10 made parts from the examples 5
//! each, set out in a grid on a grounded tbd base plate and mated to its
//! deck and bolt-pattern seats where the part offers them; checked and built
//! once, then built again elsewhere and the documents compared.
//! (a2) The same scale on made base plates (cad-asm-006 ruling 4, T3
//! exit-c): a plate after the examples (a pad, a pocket of four holes per
//! seat, each exposed), a deck and a bolt pattern at each of its 10 seats,
//! five of them set out and grounded, 50 seats in all; 50 instances of the
//! examples' parts that offer a face and the same bolt pattern, each mated
//! face on a deck and holes on its seat, so that the solver places every
//! one; checked and built, then built again elsewhere. Five plates of ten,
//! not one of fifty: one plate of fifty seats takes the kernel about an
//! hour to build (10 seats 3.9 s, 25 seats 171 s; cad-asm-007).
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

use cad_engine::api::{
    build::{Persistent, build, build_file_with, check_design},
    outcome::Status,
};
use cad_vocab::api::lexicon::Lexicon;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The ten made parts, by file, the name each is known by in the assembly,
/// and the interfaces it seats by on the base (face, bolt pattern) where it
/// offers them.
const PARTS: [(&str, &str, Option<&str>, Option<&str>); 10] = [
    ("bearing-cap.cad", "cap", Some("seat"), Some("bolt-holes")),
    ("cube-drawing.cad", "block", None, None),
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
    // the shop library the housings bring in, read beside them (T4.3)
    std::fs::copy(Path::new("../../examples/shop.cad"), dir.join("shop.cad")).unwrap();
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
    let chained = cad_vocab::api::check::check(&pockets(3, false), &lexicon);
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

/// The parts that seat on the plate, by file, the name each is known by,
/// and its face and bolt pattern (four Ø8 holes 80 by 50, as the plate's).
const SEATED: [(&str, &str, &str, &str); 3] = [
    ("bearing-cap.cad", "cap", "seat", "bolt-holes"),
    (
        "spindle-housing-interfaces.cad",
        "offering",
        "bottom",
        "feet",
    ),
    ("spindle-housing-drawing.cad", "drawn", "top", "feet"),
];

/// Seats on a plate: ten across, 220 mm apart; five plates, 220 mm apart.
const PER_PLATE: usize = 10;
const PLATES: usize = 5;
const SEATS: usize = PER_PLATE * PLATES;

/// The plate: 2240 x 220 x 20 mm, after `spindle-housing-dressed.cad`'s
/// holes (each seat's four drawn on the xy plane at its top and pocketed
/// through, as the housing's bolts are), its top exposed as the deck and
/// each seat's holes as a bolt pattern.
fn base_plate() -> String {
    let mut s = String::from(
        "\\ The base plate of the T3 exit's volume run: a deck and 50 bolt-pattern seats.\n\
         xy sketch outline :at 0 mm\n  origin 2240 mm 220 mm rect\nend-sketch\n\
         outline 20 mm pad :as plate\n",
    );
    for k in 0..PER_PLATE {
        let (x, y) = (20 + 220 * k, 20);
        s.push_str(&format!("xy sketch holes-{k} :at 20 mm\n"));
        for (dx, dy) in [(20, 15), (100, 15), (20, 65), (100, 65)] {
            s.push_str(&format!("  {} mm {} mm at Ø8 mm circle\n", x + dx, y + dy));
        }
        s.push_str(&format!(
            "end-sketch\nholes-{k} through pocket :as bolted-{k}\n"
        ));
    }
    s.push_str("plate top-of expose :kind face :as deck\n");
    for k in 0..PER_PLATE {
        s.push_str(&format!(
            "bolted-{k} walls-of expose :kind bolt-pattern :nominal Ø8 mm :count 4 off :across 80 mm :by 50 mm :as seat-{k}\n"
        ));
    }
    s
}

/// The assembly: the plates set out side by side and grounded, and on each
/// seat an instance of one of the seated parts in turn, mated by its face to
/// its plate's deck and by its holes to the seat's; no part set out by hand.
fn seated_assembly() -> String {
    let mut s = String::from(
        "\\ The T3 exit's volume run on a made base plate: 50 instances placed by mates.\n\
         part \"base-plate.cad\" :as base\n",
    );
    for p in 0..PLATES {
        s.push_str(&format!(
            "base instance :as base-{p}\nbase-{p} place :at 0 mm {} mm 0 mm\nbase-{p} ground\n",
            220 * p
        ));
    }
    for (file, name, ..) in SEATED {
        s.push_str(&format!("part \"{file}\" :as {name}\n"));
    }
    for k in 0..SEATS {
        let (_, name, face, bolts) = SEATED[k % SEATED.len()];
        let (p, seat) = (k / PER_PLATE, k % PER_PLATE);
        s.push_str(&format!(
            "{name} instance :as {name}-{k}\n\
             {name}-{k} interface {face} base-{p} interface deck mate :as {name}-{k}-on-deck\n\
             {name}-{k} interface {bolts} base-{p} interface seat-{seat} mate :as {name}-{k}-bolted\n"
        ));
    }
    s.push_str("bom\n");
    s
}

fn seated_design(dir: &Path) -> PathBuf {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    for (file, ..) in SEATED {
        let src = std::fs::read_to_string(Path::new("../../examples").join(file)).unwrap();
        let headless: String = src
            .lines()
            .filter(|l| !l.contains("export :as svg") && !l.contains("export :as pdf"))
            .map(|l| format!("{l}\n"))
            .collect();
        std::fs::write(dir.join(file), headless).unwrap();
    }
    std::fs::write(dir.join("base-plate.cad"), base_plate()).unwrap();
    let path = dir.join("seated.cad");
    std::fs::write(&path, seated_assembly()).unwrap();
    path
}

#[test]
#[ignore = "volume run: at a tranche exit only"]
fn fifty_instances_placed_by_mates_on_a_made_base_plate() {
    let root = Path::new("target/engine-out/volume/seated");
    let path = seated_design(&root.join("a"));
    let source = std::fs::read_to_string(&path).unwrap();
    let lexicon = Lexicon::base().unwrap();
    let started = Instant::now();
    let checked = check_design(&source, &lexicon, path.parent().unwrap());
    let check_time = started.elapsed();
    assert!(!checked.has_errors(), "{:?}", checked.problems());
    let kernel = Persistent::new();
    let started = Instant::now();
    let o = build_file_with(&path, &kernel, &root.join("a/out"));
    let build_time = started.elapsed();
    let a = o.assembly().expect("the assembly's facts");
    let solved = a.mates.iter().filter(|m| m.state == "solved").count();
    let asked = a.interference.iter().filter(|p| p.volume.is_some()).count();
    let clear = a.interference.iter().filter(|p| p.clear_by_bounds).count();
    let interfering = a.interference.iter().filter(|p| p.interferes).count();
    let b = o.budget();
    println!(
        "volume (a2): check {check_time:?}; build {build_time:?}; status {:?}",
        o.status()
    );
    println!(
        "volume (a2): rounds {}; kernel calls {}/{} (shared {}, repeated {}); worker starts {:?}",
        o.rounds(),
        b.used,
        b.limit,
        b.shared,
        b.repeated,
        o.kernel().and_then(|k| k.worker_starts)
    );
    println!(
        "volume (a2): instances {}; mates {} ({solved} solved); mobility {} (grounded {}, removed {}, pending {})",
        a.instances,
        a.mates.len(),
        a.dof.mobility,
        a.dof.grounded,
        a.dof.removed,
        a.dof.pending
    );
    println!(
        "volume (a2): pairs {}: asked {asked}, clear by bounds {clear}, interfering {interfering}",
        a.interference.len()
    );
    println!(
        "volume (a2): problems {:?}",
        o.problems()
            .iter()
            .map(|p| p.kind.code())
            .collect::<Vec<_>>()
    );
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert_eq!(a.instances, SEATS + PLATES);
    assert_eq!(solved, 2 * SEATS, "every mate solved");
    assert_eq!(a.dof.mobility, 0, "every instance fixed to the plate");
    // built again elsewhere: the same documents
    let again = seated_design(&root.join("b"));
    let o2 = build_file_with(&again, &kernel, &root.join("b/out"));
    assert_eq!(o2.status(), Status::Built, "{:?}", o2.failures());
    let one = common::normalised(&root.join("a/out/Assembly.FCStd"));
    let two = common::normalised(&root.join("b/out/Assembly.FCStd"));
    assert!(one == two, "the assembly's document differs between builds");
    println!(
        "volume (a2): byte-stable over 2 builds: yes ({} entries)",
        one.len()
    );
}
