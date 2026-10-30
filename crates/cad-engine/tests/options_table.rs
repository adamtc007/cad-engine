//! The options table on the toolroom lathe's GA (T7.5, cad-core-029-R5; the
//! ruling on cad-core-028 OQ5, filled at render as ruled on cad-core-029-R4
//! OQ1): exporting the GA builds the design first, and the table on every
//! configuration's page carries every configuration's TCP, whole mass and
//! least support margin, as its own build reports them.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

mod common;

use cad_engine::api::{
    build::{Headless, build_file, export},
    outcome::Status,
};
use std::path::Path;

#[test]
fn the_gas_options_table_is_every_configurations_facts() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/options-table");
    let _ = std::fs::remove_dir_all(out);
    let facts = build_file(&path, &out.join("plain"));
    assert_ne!(facts.status(), Status::Failed, "{:?}", facts.failures());
    let o = export(
        &path,
        &Headless,
        &out.join("export"),
        Some("drawing"),
        &[("dxf", "ga.dxf")],
    );
    assert_ne!(o.status(), Status::Failed, "{:?}", o.failures());
    let want: Vec<(String, String, String)> = facts
        .variants()
        .iter()
        .map(|(name, v)| {
            let a = v.assembly().unwrap();
            let tcp = a.frames.iter().find(|f| f.name == "tcp").unwrap().origin;
            (
                name.clone(),
                format!("{:.1}, {:.1}, {:.1}", tcp[0], tcp[1], tcp[2]),
                format!("{:.1}", a.mass.unwrap().kg),
            )
        })
        .collect();
    assert_eq!(want.len(), 6);
    // each configuration's page: the table's cells, all six rows
    for (page, _, _) in &want {
        let dir = out.join("export").join(format!("variant-{page}"));
        let doc = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "FCStd"))
            .map(|p| common::normalised(&p))
            .find_map(|files| {
                files
                    .into_iter()
                    .find(|(n, d)| n == "Document.xml" && d.contains("options_cells"))
                    .map(|(_, d)| d)
            })
            .unwrap_or_else(|| panic!("{page}: no options table"));
        for (name, tcp, kg) in &want {
            for text in [name, tcp, kg] {
                assert!(
                    doc.contains(&format!("&apos;{text}")),
                    "{page}: {name} {text}"
                );
            }
        }
        // the margin: the huron's least, the cantilever §5.9.2 feared
        assert!(doc.contains("(huron-output-1 at "), "{page}");
    }
}

/// A page builds only what it draws (T7 exit, ruled on cad-core-030-R2): the
/// bill page has no options table, so writing it out takes no facts pass.
#[test]
fn a_page_without_an_options_table_builds_no_facts_pass() {
    let path = Path::new("../../examples").join("toolroom-lathe/toolroom-lathe-made.cad");
    let out = Path::new("target/engine-out/options-table-bill");
    let _ = std::fs::remove_dir_all(out);
    let o = export(
        &path,
        &Headless,
        out,
        Some("made-bill"),
        &[("dxf", "bill.dxf")],
    );
    assert_ne!(o.status(), Status::Failed, "{:?}", o.failures());
    assert!(
        !out.join("options-facts").exists(),
        "the bill page built the configurations for a table it does not draw"
    );
}
