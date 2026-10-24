//! The T4 entry gate, measured (T4.2 step 6; V&S Scope, the T4 entry gate):
//! the liveness ledger per build, beside the three, for (a) the spindle
//! alone, (b) the two identical journals, (c) the composite bore, (d) a
//! mid-history edit (a shoulder moved 10 mm toward the tail; a journal's
//! diameter changed), every downstream interface re-resolving and Lost
//! counted, and (e) the pair mated. The gate: Lost near zero on every row
//! (zero here), no Ambiguous, NeedsRehearsal bounded and explained step by
//! step, kernel calls and wall-clock stated. The table is written to
//! `target/gate/liveness.md` for the receipt.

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

use cad_board::api::{assembly::InterfaceId, core::Ops, select::Resolution, shape::Surface};
use cad_engine::api::{
    build::{Persistent, build_file_with},
    outcome::{LivenessFacts, Outcome, Status},
};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const EXAMPLES: &str = "../../examples";

/// Build `src` as the file `name` beside the examples it names, in a
/// directory of its own.
fn built(row: &str, name: &str, src: &str) -> Outcome {
    let dir = PathBuf::from("target/gate").join(row);
    std::fs::create_dir_all(&dir).unwrap();
    for f in ["spindle.cad", "bearing-shell.cad"] {
        std::fs::copy(Path::new(EXAMPLES).join(f), dir.join(f)).unwrap();
    }
    std::fs::write(dir.join(name), src).unwrap();
    let o = build_file_with(&dir.join(name), &Persistent::new(), &dir.join("out"));
    assert_eq!(
        o.status(),
        Status::Built,
        "row {row}: {:?} {:?}",
        o.failures(),
        o.problems()
    );
    o
}

fn example(file: &str) -> String {
    std::fs::read_to_string(Path::new(EXAMPLES).join(file)).unwrap()
}

/// What an interface of the design resolved to: its one face's surface and
/// where along the axis it lies.
fn site(o: &Outcome, name: &str) -> (Surface, f64) {
    let b = o.board();
    let id = b
        .iter::<InterfaceId>()
        .into_iter()
        .find(|i| b.get(*i).is_some_and(|f| f.name() == name))
        .unwrap_or_else(|| panic!("{name}"));
    match b.resolution(id) {
        Some(Resolution::Resolved(set)) => {
            let f = &set.faces()[0];
            (f.surface, f.centre[0])
        }
        other => panic!("{name}: {other:?}"),
    }
}

fn row(table: &mut String, label: &str, l: &LivenessFacts) {
    let steps: Vec<String> = l
        .needs_rehearsal
        .iter()
        .map(|(s, why)| format!("`{s}` {why}"))
        .collect();
    let _ = writeln!(
        table,
        "| {label} | {} | {} | {} | {} | {} | {} | {} ms | {} |",
        l.resolved,
        l.ambiguous,
        l.lost,
        l.pending,
        l.needs_rehearsal.len(),
        l.kernel_calls,
        l.wall_clock_ms,
        steps.join("; ")
    );
}

/// The gate holds on a row, or the row is the fraying one and the test
/// says which and how.
fn holds(label: &str, l: &LivenessFacts, bound: usize) {
    assert_eq!(l.lost, 0, "row {label} frays: {} Lost", l.lost);
    assert_eq!(
        l.ambiguous, 0,
        "row {label} frays: {} Ambiguous",
        l.ambiguous
    );
    assert!(
        l.needs_rehearsal.len() <= bound,
        "row {label}: {} steps need the kernel, more than the {bound} its cuts explain: {:?}",
        l.needs_rehearsal.len(),
        l.needs_rehearsal
    );
    for (step, why) in &l.needs_rehearsal {
        assert!(
            !why.is_empty(),
            "row {label}: `{step}` settled with no reason"
        );
    }
    assert!(l.kernel_calls > 0, "row {label}: no kernel call stated");
}

const SHAFT: &str = "\
\\ Two journals of one size either side of a body: told apart by provenance.
xy sketch profile :at 0 mm
  origin Ø40 mm shoulder :as end-1
  60 mm journal :as journal-1
  Ø50 mm shoulder :as shoulder-1
  80 mm journal :as body
  Ø40 mm shoulder :as shoulder-2
  60 mm journal :as journal-2
  Ø0 mm shoulder :as end-2
  origin line :as core
end-sketch
profile revolve :about x :as shaft
shaft.journal-1 face-of expose :kind journal :nominal Ø40 mm :as j1
shaft.journal-2 face-of expose :kind journal :nominal Ø40 mm :as j2
";

#[test]
fn the_liveness_gate_holds_on_every_row() {
    let mut table = String::from(
        "| Row | Resolved | Ambiguous | Lost | Pending | NeedsRehearsal | Kernel calls | Wall-clock | Steps the kernel settled, and why |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    // (a) the spindle alone: its groove, keyway, bolt holes and slots are
    // judged against its half-section (cad-core-003; five steps were the
    // kernel's at cad-core-002); the pattern of slots, its copies turned
    // off the world's axes, is the one step left to it
    let a = built("a", "spindle.cad", &example("spindle.cad"));
    row(&mut table, "(a) the spindle alone", a.liveness());
    holds("(a)", a.liveness(), 1);

    // (b) the two identical journals, and the same with the body 20 longer:
    // each journal stays the face of its own element, journal-2 moving with
    // the body, journal-1 where it was
    let b = built("b", "shaft.cad", SHAFT);
    row(&mut table, "(b) the two identical journals", b.liveness());
    holds("(b)", b.liveness(), 0);
    let longer = built(
        "b-longer",
        "shaft.cad",
        &SHAFT.replace("80 mm journal :as body", "100 mm journal :as body"),
    );
    row(&mut table, "(b) … the body 20 longer", longer.liveness());
    holds("(b) longer", longer.liveness(), 0);
    let (j1, j1_at) = site(&b, "j1");
    let (j2, j2_at) = site(&b, "j2");
    let (k1, k1_at) = site(&longer, "j1");
    let (_, k2_at) = site(&longer, "j2");
    // one cylinder: one axis line, one radius (the kernel's point on the
    // axis is where each face starts)
    let line = |s: Surface| {
        let Surface::Cylinder {
            axis,
            radius,
            point,
        } = s
        else {
            panic!("{s:?}");
        };
        (axis, radius, [point[1], point[2]])
    };
    assert_eq!(line(j1), line(j2), "one cylinder");
    assert_eq!(line(j1), line(k1));
    assert!((j1_at - k1_at).abs() < 1e-6, "journal-1 stays");
    assert!(
        (k2_at - j2_at - 20.0).abs() < 1e-6,
        "journal-2 moves with the body"
    );

    // (c) the composite bore
    let c = built("c", "bearing-shell.cad", &example("bearing-shell.cad"));
    row(&mut table, "(c) the composite bore", c.liveness());
    holds("(c)", c.liveness(), 0);

    // (d) a mid-history edit: shoulder-2 10 mm toward the tail (the body
    // 10 shorter), journal-2 Ø45 (its interface's nominal with it): every
    // interface downstream re-resolves, by its element, to the new geometry
    let edited = example("spindle.cad")
        .replace("120 mm journal :as body", "110 mm journal :as body")
        .replace(
            "  Ø40 mm shoulder :as shoulder-2",
            "  Ø45 mm shoulder :as shoulder-2",
        )
        .replace(
            ":kind journal :nominal Ø40 mm :fit g6 :as bearing-2",
            ":kind journal :nominal Ø45 mm :fit g6 :as bearing-2",
        );
    let d = built("d", "spindle.cad", &edited);
    row(&mut table, "(d) a mid-history edit", d.liveness());
    holds("(d)", d.liveness(), 1);
    assert_eq!(d.interfaces().len(), a.interfaces().len());
    for i in d.interfaces() {
        assert!(i.resolved, "(d) {}: {}", i.name, i.resolution);
    }
    let (before, before_at) = site(&a, "bearing-2");
    let (after, after_at) = site(&d, "bearing-2");
    assert!(matches!(before, Surface::Cylinder { radius, .. } if (radius - 20.0).abs() < 1e-9));
    assert!(matches!(after, Surface::Cylinder { radius, .. } if (radius - 22.5).abs() < 1e-9));
    assert!(
        (before_at - after_at - 10.0).abs() < 1e-6,
        "{before_at} {after_at}"
    );
    let (_, seat_before) = site(&a, "seat-2");
    let (_, seat_after) = site(&d, "seat-2");
    assert!((seat_before - seat_after - 10.0).abs() < 1e-6);
    let (one_before, _) = site(&a, "bearing-1");
    let (one_after, _) = site(&d, "bearing-1");
    assert_eq!(
        line(one_before),
        line(one_after),
        "upstream of the edit, journal-1 is as it was"
    );

    // (e) the pair mated: the assembly's own and both parts' builds
    let e = built(
        "e",
        "spindle-in-shell.cad",
        &example("spindle-in-shell.cad"),
    );
    row(&mut table, "(e) the pair mated", e.liveness());
    holds("(e)", e.liveness(), 1);
    let mobility = e.assembly().unwrap().dof.mobility;
    assert_eq!(mobility, 1);

    std::fs::write("target/gate/liveness.md", &table).unwrap();
    eprintln!("{table}");
}
