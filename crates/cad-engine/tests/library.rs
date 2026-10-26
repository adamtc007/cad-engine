//! The shop library (T4.3 step 4; V&S Lexicon model, derived words):
//! `library "shop.cad"` brings a file of definitions into a design's scope
//! by their names, read beside it and content-hashed as a part is. The
//! fixture plate and the housing are built from its words, and the kernel's
//! volume is the one the words say; a definition changed in the library
//! changes the content hash of every step it expands to and of nothing
//! else; what cannot be brought in is refused, saying why (C0082).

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

use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use cad_board::api::core::{Hash, Order};
use cad_engine::api::{
    build::{build_file, check_design},
    outcome::{Outcome, Status},
};
use cad_vocab::api::lexicon::Lexicon;

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn built(name: &str) -> Outcome {
    let o = build_file(
        &examples().join(format!("{name}.cad")),
        &Path::new("target/library-out").join(name),
    );
    assert_eq!(
        o.status(),
        Status::Built,
        "{name}: {:?} {:?}",
        o.failures(),
        o.problems()
    );
    o
}

/// An M6 counterbore from a face `depth` thick: the head Ø11 6.5 deep, the
/// shank Ø6.6 through the rest.
fn counterbore(depth: f64) -> f64 {
    PI * 5.5_f64.powi(2) * 6.5 + PI * 3.3_f64.powi(2) * (depth - 6.5)
}

/// The plate: 160 x 100 x 20, less the T-slot (throat 12 x 8, undercut 22
/// x 6, 100 long), the dovetail across it (24 at the floor 7 down, its
/// flanks rising 8 over 4 to a mouth 1 above the top: 160 long), less the
/// dovetail's share of the throat it crosses, and four counterbores.
#[test]
fn the_fixture_plate_is_its_shop_words() {
    let o = built("fixture-plate");
    let at_top = 24.0 - 2.0 * 7.0 / 2.0;
    let dovetail = (24.0 + at_top) / 2.0 * 7.0;
    let want = 160.0 * 100.0 * 20.0 - (12.0 * 8.0 + 22.0 * 6.0) * 100.0 - dovetail * 160.0
        + dovetail * 12.0
        - 4.0 * counterbore(20.0);
    let volume = o.kernel().unwrap().volume;
    assert!((volume - want).abs() < 1e-3, "{volume} {want}");
    // each use is one node of its word; asked for, the steps it made
    let t = o.outline("fixture-plate").unwrap();
    for (path, word) in [
        ("slot", "t-slot"),
        ("slide", "dovetail"),
        ("bolt-1", "counterbore"),
        ("slot.neck", "throat"),
        ("slot.foot", "undercut"),
        ("bolt-1.head", "head-recess"),
    ] {
        assert_eq!(t.at(path).map(|e| e.kind()), Some(word), "{path}");
    }
    assert_eq!(t.at("slot.neck.cut-in").map(|e| e.kind()), Some("pocket"));
    // the library's words are served under its name
    let r = check_design(
        &std::fs::read_to_string(examples().join("fixture-plate.cad")).unwrap(),
        &Lexicon::base().unwrap(),
        &examples(),
    );
    let served: Vec<(String, String)> = r
        .vocabulary("fixture-plate")
        .into_iter()
        .map(|w| (w.name, w.domain))
        .collect();
    for w in ["bearing-seat", "counterbore", "t-slot", "dovetail"] {
        assert!(
            served.contains(&(w.to_owned(), "shop".to_owned())),
            "{w}: {served:?}"
        );
    }
}

/// The shop's T-slot cuts its undercut along its throat (T6.6, cad-core-013
/// ruling 3): on a plate 160 × 100 the throat runs 100 across the top's
/// shorter side, and so does the undercut below it, out to both edges. A
/// post Ø6 stood on the undercut's floor 10 from the front edge stands in
/// it, adding its volume; across the throat, it would stand in metal.
#[test]
fn the_shops_t_slot_cuts_its_undercut_along_its_throat() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("t-slot-along");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(examples().join("shop.cad"), dir.join("shop.cad")).unwrap();
    std::fs::write(
        dir.join("probe.cad"),
        "library \"shop.cad\"
xy sketch outline :at 0 mm
  origin 160 mm 100 mm rect
end-sketch
outline 20 mm pad :as plate
plate top-of t-slot :as slot
xy sketch post-outline :at 6 mm
  80 mm 10 mm at Ø6 mm circle
end-sketch
post-outline 6 mm pad :as post
",
    )
    .unwrap();
    let o = build_file(&dir.join("probe.cad"), &dir.join("out"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let want = 160.0 * 100.0 * 20.0 - (12.0 * 8.0 + 22.0 * 6.0) * 100.0 + PI * 9.0 * 6.0;
    let volume = o.kernel().unwrap().volume;
    assert!((volume - want).abs() < 1e-3, "{volume} {want}");
}

/// The library itself, built as a design, makes nothing: no kernel run.
#[test]
fn the_library_alone_builds_nothing() {
    let o = built("shop");
    assert!(o.features().is_empty() && o.kernel().is_none());
}

/// The housing: 120 x 80 x 60, less a 6204's seat (Ø47 14 deep) and two
/// counterbores through its 60.
#[test]
fn the_housing_is_its_shop_words() {
    let o = built("spindle-housing-shop");
    let want = 120.0 * 80.0 * 60.0 - PI * 23.5_f64.powi(2) * 14.0 - 2.0 * counterbore(60.0);
    let volume = o.kernel().unwrap().volume;
    assert!((volume - want).abs() < 1e-3, "{volume} {want}");
    let t = o.outline("spindle-housing-shop").unwrap();
    assert_eq!(t.at("seat").map(|e| e.kind()), Some("bearing-seat"));
    assert_eq!(t.at("bolt-2").map(|e| e.kind()), Some("counterbore"));
}

/// Each step's content hash, by its label.
fn hashes(dir: &Path) -> (BTreeMap<String, Hash>, Option<Hash>) {
    let src = std::fs::read_to_string(dir.join("fixture-plate.cad")).unwrap();
    let r = check_design(&src, &Lexicon::base().unwrap(), dir);
    assert!(!r.has_errors(), "{:?}", r.problems());
    let b = r.board();
    let steps = b
        .steps()
        .into_iter()
        .zip(b.content_hashes())
        .filter_map(|(n, h)| b.label(n).map(|l| (l.to_owned(), h)))
        .collect();
    (steps, r.libraries()[0].1)
}

/// The counterbore's head let in 7 deep, not 6.5: the library's hash
/// changes, and so does every step a counterbore made and nothing else.
#[test]
fn a_changed_definition_changes_what_depends_on_it_and_nothing_else() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("library-hash");
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["fixture-plate.cad", "shop.cad"] {
        std::fs::copy(examples().join(f), dir.join(f)).unwrap();
    }
    let (before, lib_before) = hashes(&dir);
    let shop = std::fs::read_to_string(dir.join("shop.cad")).unwrap();
    std::fs::write(
        dir.join("shop.cad"),
        shop.replace(
            "  6.5 mm to-depth pocket :as recess ;",
            "  7 mm to-depth pocket :as recess ;",
        ),
    )
    .unwrap();
    let (after, lib_after) = hashes(&dir);
    assert!(lib_before.is_some() && lib_before != lib_after);
    assert_eq!(
        before.keys().collect::<Vec<_>>(),
        after.keys().collect::<Vec<_>>()
    );
    let changed: Vec<&str> = before
        .iter()
        .filter(|(l, h)| after.get(*l) != Some(h))
        .map(|(l, _)| l.as_str())
        .collect();
    assert!(!changed.is_empty());
    assert!(
        changed
            .iter()
            .all(|l| l.starts_with("bolt-") || l.starts_with("head-")),
        "{changed:?}"
    );
    for kept in [
        "plate",
        "slot.neck.cut-in",
        "slot.foot.cut-in",
        "slide.slot",
    ] {
        assert_eq!(before.get(kept), after.get(kept), "{kept}");
    }
    assert!(changed.contains(&"bolt-1.head.recess"));
}

/// What cannot be brought in is refused, saying why.
#[test]
fn a_library_that_cannot_be_brought_in_is_refused() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("library-refused");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("loose.cad"),
        ": w ( -- point2 )\n  gloss \"a point\" example \"w\"\n  origin ;\nxy sketch s :at 0 mm origin 5 mm 5 mm rect end-sketch\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("shop.cad"),
        std::fs::read_to_string(examples().join("shop.cad")).unwrap(),
    )
    .unwrap();
    let refused = |src: &str, why: &str| {
        let r = check_design(src, &Lexicon::base().unwrap(), &dir);
        assert!(
            r.problems()
                .iter()
                .any(|p| p.kind.code() == "C0082" && p.kind.message().contains(why)),
            "{why}: {:?}",
            r.problems()
        );
    };
    refused("library \"missing.cad\"\n", "was not read");
    refused("library \"/etc/shop.cad\"\n", "relative to the file");
    refused("library \"loose.cad\"\n", "definitions and nothing else");
    refused(
        ": counterbore ( -- point2 )\n  gloss \"mine\" example \"counterbore\"\n  origin ;\nlibrary \"shop.cad\"\n",
        "`counterbore` is a word here already",
    );
    refused(
        "library \"shop.cad\"\nlibrary \"shop.cad\"\n",
        "in scope already",
    );
    // before it is named, its words are not in scope
    let r = check_design(
        "xy sketch s :at 0 mm origin 50 mm 50 mm rect end-sketch\ns 20 mm pad :as p\np top-of bearing-seat :as seat\nlibrary \"shop.cad\"\n",
        &Lexicon::base().unwrap(),
        &dir,
    );
    assert!(
        r.problems()
            .iter()
            .any(|p| p.kind.code() == "C0004" && p.kind.message().contains("bearing-seat")),
        "{:?}",
        r.problems()
    );
}

/// cad-core-003 ruling 4: a library's own warnings are shown once, at the
/// design's `library` line, as a count and the codes, the library's file
/// named for the detail; checking the library alone shows each (here a
/// definition of more than about seven words, W0003, twice).
#[test]
fn a_librarys_warnings_are_summarised_once_at_its_line() {
    let long = ": long-seat ( faces -- solid )\n  gloss \"a seat\" example \"block top-of long-seat :as seat\"\n  sketch ring :at 0 mm origin Ø47 mm circle end-sketch ring 14 mm to-depth pocket :as seat ;\n";
    let lib = format!("{long}{}", long.replace("long-seat", "long-bore"));
    let dir = Path::new("target/engine-out/library-warnings");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("long.cad"), &lib).unwrap();
    let alone = cad_vocab::api::check::check(&lib, &Lexicon::base().unwrap());
    let own: Vec<&str> = alone
        .problems()
        .iter()
        .filter(|p| !p.is_error())
        .map(|p| p.kind.code())
        .collect();
    assert_eq!(own, ["W0003", "W0003"], "{:?}", alone.problems());
    let src = "library \"long.cad\"\nxy sketch base :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nbase 60 mm pad :as block\nblock top-of long-seat :as seat\nblock top-of long-bore :as bore\n";
    let r = check_design(src, &Lexicon::base().unwrap(), dir);
    // the library's, once at its line; none of them repeated (the pockets'
    // C0034 are the design's own)
    let codes: Vec<(&str, u32)> = r
        .problems()
        .iter()
        .filter(|p| p.kind.code().starts_with('W'))
        .map(|p| (p.kind.code(), p.loc.line))
        .collect();
    assert_eq!(codes, [("W0004", 1)], "{:?}", r.problems());
    assert_eq!(
        r.problems()[0].kind.message(),
        "library \"long.cad\": 2 warnings of its own (W0003 ×2); check `long.cad` for each"
    );
}
