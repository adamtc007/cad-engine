//! The bounded volume run (T4 exit): the spindle edited twenty times in a
//! row, as a design is edited, each edit built from the one before it: a
//! journal lengthened or shortened, the relief deepened, the taper drawn
//! out, the keyway and the slots and the bolt circle changed, and some of it
//! put back. After every edit each reference re-resolves (Law 10): the
//! liveness ledger is read every time, Lost and Ambiguous 0 throughout, and
//! each outcome is written to the corpus (`CAD_CORPUS`) for the register.
//! Tranche exit only.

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

/// Each edit: the line as it stands, and as it is written after. Edits the
/// designer makes without moving another feature to suit: the lengths past
/// the thread (whose relief is drawn where the thread's inner end is), the
/// relief, the taper, the keyway, the slots and the bolt circle, kept a
/// multiple of four so its dimension across stays between two holes.
/// (Lengthening the drive or the thread leaves the relief mid-thread and
/// splits the thread's face in two: Ambiguous, as it should be, Law 10.)
const EDITS: [(&str, &str); 20] = [
    ("40 mm journal :as journal-1", "42 mm journal :as journal-1"),
    (
        "relief :depth 1 mm :width 3 mm",
        "relief :depth 1.5 mm :width 3 mm",
    ),
    ("120 mm journal :as body", "126 mm journal :as body"),
    ("40 mm journal :as journal-2", "42 mm journal :as journal-2"),
    (
        "20 mm journal :as flange-rim",
        "22 mm journal :as flange-rim",
    ),
    (
        "taper :to Ø50 mm :over 30 mm",
        "taper :to Ø50 mm :over 34 mm",
    ),
    (
        "5 mm -4 mm at 20 mm 8 mm rect",
        "6 mm -4 mm at 18 mm 8 mm rect",
    ),
    ("keyway 4 mm to-depth", "keyway 3.5 mm to-depth"),
    (
        "42 mm 0 mm at Ø8 mm circle :as bolt",
        "42 mm 0 mm at Ø7 mm circle :as bolt",
    ),
    (
        "13 mm -1 mm at 6 mm 2 mm rect",
        "13 mm -1 mm at 5 mm 2 mm rect",
    ),
    ("slot 3 mm to-depth", "slot 2.5 mm to-depth"),
    ("slotted polar :count 24 off", "slotted polar :count 20 off"),
    ("bolt 8 off polar", "bolt 12 off polar"),
    (
        "Ø60 mm shoulder :as flange-face",
        "Ø62 mm shoulder :as flange-face",
    ),
    (
        "relief :depth 1.5 mm :width 3 mm",
        "relief :depth 1.5 mm :width 4 mm",
    ),
    (
        "42 mm 0 mm at Ø7 mm circle :as bolt",
        "41 mm 0 mm at Ø7 mm circle :as bolt",
    ),
    ("42 mm journal :as journal-1", "40 mm journal :as journal-1"),
    ("126 mm journal :as body", "118 mm journal :as body"),
    ("42 mm journal :as journal-2", "40 mm journal :as journal-2"),
    ("bolt 12 off polar", "bolt 8 off polar"),
];

#[test]
#[ignore = "volume run: at a tranche exit only"]
fn the_spindle_holds_every_reference_through_twenty_edits() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut src = std::fs::read_to_string(examples.join("spindle.cad")).unwrap();
    let root = Path::new("target/spindle-edits");
    let _ = std::fs::remove_dir_all(root);
    let mut rows = Vec::new();
    for (k, (from, to)) in EDITS.iter().enumerate() {
        assert!(
            src.contains(from),
            "edit {}: `{from}` is not in the source",
            k + 1
        );
        src = src.replacen(from, to, 1);
        let dir = root.join(format!("edit-{:02}", k + 1));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("spindle.cad"), &src).unwrap();
        let o = build_file(&dir.join("spindle.cad"), &dir.join("out"));
        let l = o.liveness();
        corpus::record(&format!("spindle-edit-{:02}", k + 1), &o, &dir.join("out"));
        rows.push(format!(
            "| {} | `{from}` → `{to}` | {:?} | {} | {} | {} | {} | {} | {} |",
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
