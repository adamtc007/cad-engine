//! The spike through a live Fusion (T5.3 steps 2–3): the plate's pad and
//! hole sent by the worker to the cad-transport add-in, realised as facts
//! on the plate's board, and the STEP it exported read by cad-inspect.
//! Ignored: run by check-exit only (dispatch T5, standing ruling 3), and
//! even then only where `CAD_FUSION=1` and the add-in's port file exists;
//! otherwise it says why and stops.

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

use cad_board::api::{
    board::Board,
    core::{Oracle, Order},
};
use cad_fusion::api::{Fusion, Worker, port_file};
use std::path::Path;

fn reachable() -> bool {
    if std::env::var("CAD_FUSION").as_deref() != Ok("1") {
        eprintln!("skipped: CAD_FUSION is not 1");
        return false;
    }
    if !port_file().is_file() {
        eprintln!(
            "skipped: no {} (is the cad-transport add-in running?)",
            port_file().display()
        );
        return false;
    }
    true
}

#[test]
#[ignore = "drives a live Fusion: check-exit with CAD_FUSION=1"]
fn the_plates_pad_and_hole_through_fusion() {
    if !reachable() {
        return;
    }
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let source = std::fs::read_to_string("../../examples/plate.cad").unwrap();
    let r = cad_vocab::api::check::check(&source, &lexicon);
    let out = Path::new("../../target/fusion-out/spike")
        .canonicalize()
        .unwrap_or_else(|_| {
            std::fs::create_dir_all("../../target/fusion-out/spike").unwrap();
            Path::new("../../target/fusion-out/spike")
                .canonicalize()
                .unwrap()
        });
    let mut fusion = Fusion::new(Worker::new(port_file()), &out);
    let upto = r.board().cursors().last().unwrap();
    let facts = fusion.realise(r.board(), &(), upto).unwrap();
    let reply = fusion.reply().unwrap();
    assert!(reply.ok(), "{:?}\n{}", reply.error(), reply.stderr());
    let res = reply.results();
    eprintln!("Fusion {}: {res:#?}", reply.fusion());
    assert_eq!(res["body.count"], "1");
    // validity is the board's reads, not isValid (T5 rulings on cad-core-034-R2,
    // ruling 1): the solid and its shells here, Euler, volume and cad-inspect below
    assert_eq!(res["body.reference_live"], "True");
    assert_eq!(res["body.isSolid"], "True");
    assert_eq!(res["body.shells_closed"], "True");
    let volume = res["body.volume_cm3"].parse::<f64>().unwrap() * 1000.0;
    let plate = 40.0 * 20.0 * 10.0 - std::f64::consts::PI * 25.0 * 10.0;
    assert!((volume - plate).abs() < 1e-6 * plate, "{volume} mm³");
    // a fact on each of the plate's steps
    assert_eq!(facts.len(), 2, "{res:?}");
    let hole = facts
        .iter()
        .find(|(k, _)| *k == cad_board::api::core::Handle::key(r.board().find("hole").unwrap()))
        .map(|(_, f)| Board::built_counts(f).unwrap())
        .unwrap();
    // the STEP it exported, read by the kernel-neutral reader
    let text = std::fs::read_to_string(out.join("Part.step")).unwrap();
    let i = cad_inspect::api::inspect(&text).unwrap();
    eprintln!(
        "cad-inspect: {:?}, seams {}, volume {:?}",
        i.counts, i.seams, i.volume
    );
    assert!((i.volume.unwrap() - plate).abs() < 1e-6 * plate);
    assert_eq!(i.counts.genus, Some(1));
    // measured (cad-core-034-R3): the kernel's own B-rep has no seam, its
    // ring edges one vertex each, as `Unseamed` predicted; the STEP Fusion
    // writes has one, and counts as OCCT's does
    assert_eq!(
        (
            hole.euler.vertices,
            hole.euler.edges,
            hole.euler.faces,
            hole.euler.loops
        ),
        (10, 14, 7, 10)
    );
    assert_eq!(i.seams, 1);
    assert_eq!(
        (
            i.counts.vertices,
            i.counts.edges,
            i.counts.faces,
            i.counts.loops
        ),
        (10, 15, 7, 9)
    );
    eprintln!("B-rep: {:?}", hole);
}
