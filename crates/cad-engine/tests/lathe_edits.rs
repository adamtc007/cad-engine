//! The bounded volume run (T6.5; at T4's exit it was the spindle's): the
//! lathe edited twenty times in a row across its sub-assemblies, as a design
//! is edited, each edit a dimension changed in one part file and built from
//! the one before it, each build the whole lathe: the spindle's relief, slots,
//! bolts and taper, the tailstock body's split, the tool post's strap screws,
//! the leadscrew's flat, the pulleys' keyways, the housing's tapped depth,
//! the caps' clearances, the bed's tapped depth, and some of it put back.
//! None moves a face another part is mated to, so every mate is still met;
//! after every edit each reference in every part re-resolves (Law 10): the
//! liveness ledger is read every time, Lost and Ambiguous 0 throughout, the
//! lathe Built, and each outcome written to the corpus (`CAD_CORPUS`) for
//! the register. Tranche exit only.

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

use cad_engine::api::{build::build_file, outcome::Status};
use std::path::Path;

/// Each edit: the part file, the line as it stands, and as it is written after.
const EDITS: [(&str, &str, &str); 20] = [
    (
        "spindle.cad",
        "relief :depth 1 mm :width 3 mm",
        "relief :depth 1.5 mm :width 3 mm",
    ),
    (
        "tailstock-body.cad",
        "split-outline 55 mm to-depth",
        "split-outline 50 mm to-depth",
    ),
    (
        "carriage-tool-post.cad",
        "strap-screws 15 mm to-depth",
        "strap-screws 12 mm to-depth",
    ),
    (
        "feed-leadscrew.cad",
        "flat 1 mm to-depth",
        "flat 1.5 mm to-depth",
    ),
    (
        "drive-pulley.cad",
        "keyway 4.3 mm to-depth",
        "keyway 4 mm to-depth",
    ),
    (
        "headstock-housing.cad",
        "drive-bolts 12 mm to-depth",
        "drive-bolts 14 mm to-depth",
    ),
    (
        "spindle.cad",
        "slotted polar :count 24 off",
        "slotted polar :count 20 off",
    ),
    (
        "drive-cap.cad",
        "origin Ø42 mm circle :as clearance",
        "origin Ø44 mm circle :as clearance",
    ),
    (
        "nose-cap.cad",
        "origin Ø62 mm circle :as clearance",
        "origin Ø64 mm circle :as clearance",
    ),
    (
        "motor-pulley.cad",
        "keyway 3.3 mm to-depth",
        "keyway 3 mm to-depth",
    ),
    (
        "bed.cad",
        ":dia Ø10.2 mm :depth 25 mm :as end-tapped",
        ":dia Ø10.2 mm :depth 22 mm :as end-tapped",
    ),
    (
        "spindle.cad",
        "42 mm 0 mm at Ø8 mm circle :as bolt",
        "42 mm 0 mm at Ø7 mm circle :as bolt",
    ),
    ("spindle.cad", "bolt 8 off polar", "bolt 12 off polar"),
    ("spindle.cad", "slot 3 mm to-depth", "slot 2.5 mm to-depth"),
    (
        "spindle.cad",
        "taper :to Ø50 mm :over 30 mm",
        "taper :to Ø50 mm :over 34 mm",
    ),
    (
        "tailstock-body.cad",
        "split-outline 50 mm to-depth",
        "split-outline 55 mm to-depth",
    ),
    ("spindle.cad", "bolt 12 off polar", "bolt 8 off polar"),
    (
        "drive-cap.cad",
        "origin Ø44 mm circle :as clearance",
        "origin Ø42 mm circle :as clearance",
    ),
    // the relief's depth, not its width: a wider undercut moves every face
    // after it along the axis, the drive step the pulley is homed on
    // (`pulley-home`, T6.6) among them, and the belt is then refused
    (
        "spindle.cad",
        "relief :depth 1.5 mm :width 3 mm",
        "relief :depth 1.2 mm :width 3 mm",
    ),
    (
        "feed-leadscrew.cad",
        "flat 1.5 mm to-depth",
        "flat 1 mm to-depth",
    ),
];

#[test]
#[ignore = "volume run: at a tranche exit only"]
fn the_lathe_holds_every_reference_through_twenty_edits() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let root = Path::new("target/lathe-edits");
    let _ = std::fs::remove_dir_all(root);
    // a scratch copy of the examples, edited in place, file by file
    let project = root.join("project");
    std::fs::create_dir_all(&project).unwrap();
    for e in std::fs::read_dir(&examples).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad" || x == "step") {
            std::fs::copy(&p, project.join(p.file_name().unwrap())).unwrap();
        }
    }
    let mut rows = Vec::new();
    for (k, (file, from, to)) in EDITS.iter().enumerate() {
        let path = project.join(file);
        let src = std::fs::read_to_string(&path).unwrap();
        assert!(
            src.contains(from),
            "edit {}: `{from}` is not in {file}",
            k + 1
        );
        std::fs::write(&path, src.replacen(from, to, 1)).unwrap();
        let out = root.join(format!("edit-{:02}", k + 1));
        let o = build_file(&project.join("lathe.cad"), &out);
        let l = o.liveness();
        corpus::record(&format!("lathe-edit-{:02}", k + 1), &o, &out);
        rows.push(format!(
            "| {} | {file}: `{from}` → `{to}` | {:?} | {} | {} | {} | {} | {} | {} |",
            k + 1,
            o.status(),
            l.resolved,
            l.ambiguous,
            l.lost,
            l.pending,
            l.needs_rehearsal.len(),
            o.budget().used
        ));
        assert_eq!(
            o.status(),
            Status::Built,
            "edit {}: {:?}",
            k + 1,
            o.failures()
        );
        assert_eq!((l.ambiguous, l.lost), (0, 0), "edit {}: {l:?}", k + 1);
    }
    println!(
        "| edit | change | status | resolved | ambiguous | lost | pending | needs-rehearsal | kernel calls |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    for r in &rows {
        println!("{r}");
    }
    std::fs::write(root.join("liveness.md"), rows.join("\n")).unwrap();
}
