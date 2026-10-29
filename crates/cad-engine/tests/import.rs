//! Import (T4.3 step 5; V&S Selection, adoption): `import "cap.step" :as
//! cap`, a solid read from a file with no history, a body of its own. Its
//! faces are named only at adoption, by the geometric selectors; interfaces
//! are exposed on the names, a cut into it takes a named face as its plane,
//! and it mates as any part does. The file is content-hashed: a changed file
//! runs every adoption selector again, and each name is Resolved or Lost.
//! The fixture is ours: the turned cap (examples/spigot-cap.cad) exported as
//! STEP by the `export` word, and again with a Ø80 flange.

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

mod corpus;

use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use cad_board::api::core::Standing;
use cad_engine::api::{
    build::{build, build_file},
    outcome::{Outcome, Status},
};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// The turned cap, its flange `flange` across, exported as STEP to `to`.
fn export_cap(flange: &str, to: &Path) {
    let src = std::fs::read_to_string(examples().join("spigot-cap.cad"))
        .unwrap()
        .replace("Ø70 mm shoulder", &format!("{flange} shoulder"));
    let out = to.with_extension(format!("export-{}", flange.replace(' ', "")));
    let o = build(&format!("{src}cap export :as step :to cap.step\n"), &out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    std::fs::copy(out.join("cap.step"), to).unwrap();
}

/// The cap adopted: its spigot (Ø40), its bore (Ø20), its front (the
/// largest plane), its flange's rim (Ø70); three of them exposed; a dowel
/// hole 4 deep sketched on the adopted front.
const CAP: &str = "\
import \"cap.step\" :as cap
cap faces-of Ø40 mm of-diameter adopt :as od
cap faces-of Ø20 mm of-diameter adopt :as id
cap faces-of planes largest adopt :as front
cap faces-of Ø70 mm of-diameter adopt :as flange
cap.od expose :kind journal :nominal Ø40 mm :as od
cap.id expose :kind bore :nominal Ø20 mm :fit H7 :as id
cap.front expose :kind face :as front
cap.front sketch dowel :at 0 mm
  25 mm 0 mm at Ø6 mm circle
end-sketch
dowel 4 mm to-depth pocket :as doweled
";

/// The housing grounded, the cap's spigot in its bore.
const ASSEMBLY: &str = "\
part \"spindle-housing-interfaces.cad\" :as housing
part \"cap-import.cad\" :as spigot-cap
housing instance :as housing-1
housing-1 ground
spigot-cap instance :as cap-1
cap-1 interface od housing-1 interface bore mate :as cap-in-bore
";

fn project(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("cap-import.cad"), CAP).unwrap();
    std::fs::write(dir.join("headstock-cap.cad"), ASSEMBLY).unwrap();
    std::fs::copy(
        examples().join("spindle-housing-interfaces.cad"),
        dir.join("spindle-housing-interfaces.cad"),
    )
    .unwrap();
    dir
}

fn built(path: &Path, out: &str) -> Outcome {
    let o = build_file(path, &path.parent().unwrap().join(out));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    o
}

/// Each adopted name and where it stands.
fn adopted(o: &Outcome) -> Vec<(String, Standing)> {
    let t = o.outline("cap-import").unwrap();
    t.at("cap")
        .unwrap()
        .children()
        .iter()
        .filter(|c| c.kind() == "adopted")
        .map(|c| (c.path().to_owned(), c.standing().unwrap()))
        .collect()
}

#[test]
fn an_imported_cap_is_adopted_exposed_mated_and_cut_and_a_changed_file_is_reported_by_name() {
    let dir = project("import-project");
    export_cap("Ø70 mm", &dir.join("cap.step"));
    let o = built(&dir.join("cap-import.cad"), "out-70");
    // read, not made: the kernel's counts, a bore through a turned solid
    let cap = o.features().iter().find(|f| f.label == "cap").unwrap();
    let e = cap.facts.euler;
    assert_eq!(
        (e.vertices, e.edges, e.faces, e.loops, e.genus),
        (6, 9, 6, 9, 1)
    );
    let cap_volume = PI * (20.0_f64.powi(2) - 10.0_f64.powi(2)) * 10.0
        + PI * (35.0_f64.powi(2) - 10.0_f64.powi(2)) * 6.0;
    let volume = o.kernel().unwrap().volume;
    let want = cap_volume - PI * 9.0 * 4.0;
    assert!((volume - want).abs() < 1e-3, "{volume} {want}");
    let every = |s: Standing| {
        ["cap.od", "cap.id", "cap.front", "cap.flange"]
            .into_iter()
            .map(|n| (n.to_owned(), s))
            .collect::<Vec<_>>()
    };
    assert_eq!(adopted(&o), every(Standing::Resolved));
    for i in ["od", "id", "front"] {
        assert!(
            o.interfaces().iter().any(|f| f.name == i),
            "{i}: {:?}",
            o.interfaces()
        );
    }
    // the cap mated: its spigot in the housing's bore, the fit reported
    let a = built(&dir.join("headstock-cap.cad"), "out-assembly");
    let mates = &a.assembly().unwrap().mates;
    assert_eq!(mates.len(), 1, "{mates:?}");
    let m = &mates[0];
    assert_eq!(m.name, "cap-in-bore");
    assert!(m.fit.is_some(), "{m:?}");
    println!("mate {} {} {} {:?}", m.name, m.mating, m.state, m.fit);

    // the file changed: a Ø80 flange; every selector runs again
    let before = o.outline("cap-import").unwrap();
    export_cap("Ø80 mm", &dir.join("cap.step"));
    let o = build_file(&dir.join("cap-import.cad"), &dir.join("out-80"));
    let report = adopted(&o);
    assert_eq!(
        report,
        [
            ("cap.od".to_owned(), Standing::Resolved),
            ("cap.id".to_owned(), Standing::Resolved),
            ("cap.front".to_owned(), Standing::Resolved),
            ("cap.flange".to_owned(), Standing::Lost),
        ]
    );
    // a changed file is a changed step: its hash is the file's
    let after = o.outline("cap-import").unwrap();
    let file = |t: &cad_board::api::core::Outline| {
        t.at("cap")
            .unwrap()
            .facts()
            .iter()
            .find(|(k, _)| k == "file")
            .map(|(_, v)| v.clone())
    };
    assert_ne!(file(&before), file(&after));
    assert_eq!(o.liveness().lost, 1);
    corpus::record("cap-import-changed", &o, &dir.join("out-80"));
    // printed for the receipt: the Lost report, a name a line
    for (name, s) in &report {
        println!("{name} {}", s.name());
    }
}

/// What cannot be imported or adopted is refused, saying why (C0083).
#[test]
fn what_cannot_be_imported_or_adopted_is_refused() {
    let dir = project("import-refused");
    export_cap("Ø70 mm", &dir.join("cap.step"));
    let check = |src: &str| {
        cad_engine::api::build::check_design(
            src,
            &cad_vocab::api::lexicon::Lexicon::base().unwrap(),
            &dir,
        )
    };
    let refused = |src: &str, why: &str| {
        let r = check(src);
        assert!(
            r.problems()
                .iter()
                .any(|p| p.kind.code() == "C0083" && p.kind.message().contains(why)),
            "{why}: {:?}",
            r.problems()
        );
    };
    refused("import \"missing.step\" :as cap\n", "was not read");
    refused("import \"cap.iges\" :as cap\n", "`.step` file");
    refused("import \"/tmp/cap.step\" :as cap\n", "relative to the file");
    // adopted faces are an import's: with none on the board the word is not legal
    let r = check(
        "xy sketch s :at 0 mm origin 10 mm 10 mm rect end-sketch\ns 5 mm pad :as block\nblock top-of adopt :as seat\n",
    );
    assert!(
        r.problems()
            .iter()
            .any(|p| p.kind.code() == "C0007" && p.kind.message().contains("adopt")),
        "{:?}",
        r.problems()
    );
    // with one, faces of anything else are refused, saying why
    refused(
        "import \"cap.step\" :as cap\nxy sketch s :at 0 mm origin 10 mm 10 mm rect end-sketch\ns 5 mm pad :as block\nblock top-of adopt :as seat\n",
        "faces of an import",
    );
}

/// T7.5 (ruled 2026-10-29): `import … :hash <blake3>` pins a bought part to
/// its body — cad-inspect's content hash over its faces, kernel-neutral, as
/// `cad-mcp inspect` reports it — and the check refuses it by name when the
/// file's body differs: a bought part cannot change under its filename. On
/// the supplier's motor, `examples/motor.step`, two bodies.
#[test]
fn a_bought_part_pinned_by_its_hash_is_refused_when_its_body_differs() {
    const STATOR: &str = "e7d69bb7c3a8837d55161705ca7a68303eed0a35b4284edd915520304f65a3d9";
    let check = |src: &str| {
        cad_engine::api::build::check_design(
            src,
            &cad_vocab::api::lexicon::Lexicon::base().unwrap(),
            &examples(),
        )
    };
    let r = check(&format!(
        "import \"motor.step\" :as stator :hash \"{STATOR}\"\n"
    ));
    assert!(
        r.problems().iter().all(|p| !p.is_error()),
        "{:?}",
        r.problems()
    );
    // the rotor is another body: its hash is not the stator's
    let r = check(&format!(
        "import \"motor.step\" :as rotor :hash \"{STATOR}\"\n"
    ));
    let refused: Vec<String> = r
        .problems()
        .iter()
        .filter(|p| p.kind.code() == "C0083")
        .map(|p| p.kind.message())
        .collect();
    assert!(
        refused.len() == 1
            && refused[0].contains("the body `rotor`")
            && refused[0].contains(&format!("`:hash` pins {STATOR}")),
        "{:?}",
        r.problems()
    );
    // a pin that is not a BLAKE3 hash is refused as one
    let r = check("import \"motor.step\" :as stator :hash \"abc\"\n");
    assert!(
        r.problems()
            .iter()
            .any(|p| p.kind.code() == "C0083" && p.kind.message().contains("64 hex digits")),
        "{:?}",
        r.problems()
    );
}
