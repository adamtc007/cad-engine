//! The frame fit (T6.7b step 1, the V&S's Law 8 row of 2026-10-27): a
//! sheet's views, its sections and its tables lie inside its frame, clear of
//! its title block, or the check refuses (C0089), naming the sheet, the item
//! and by how much. A view of an assembly is ruled in the build's own check,
//! where its parts' boxes are known (cad-core-021 ruling 1); a table at the
//! bare check. Red on the three sheets as they stood at f555c87 (the lathe
//! GA's bill on its first sheet, the feed's views past the left edge, the
//! headstock's section over the title block); clean as the examples have it.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_engine::api::{
    build::{Persistent, build_file_with, check_design},
    outcome::{Outcome, Status},
};
use cad_vocab::api::lexicon::Lexicon;
use std::path::{Path, PathBuf};

const EXAMPLES: &str = "../../examples";
const LATHE: &str = include_str!("../../../examples/lathe.cad");
const FEED: &str = include_str!("../../../examples/feed.cad");
const HEADSTOCK: &str = include_str!("../../../examples/headstock.cad");

/// `src` with each of `swaps` made, each found first.
fn swapped(src: &str, swaps: &[(&str, &str)]) -> String {
    let mut s = src.to_owned();
    for (now, then) in swaps {
        assert!(s.contains(now), "{now}");
        s = s.replace(now, then);
    }
    s
}

/// The lathe as f555c87 had it: the bill on the GA's first sheet.
fn lathe_then() -> String {
    swapped(
        LATHE,
        &[(
            "sheet :size A3 :title \"Lathe, parts list\" :number \"LA-ASM-001\" :revision \"A\" :date \"2026-10-27\" :drawn-by \"cad-engine\" :page \"2 of 2\" :as bill  ( -- sheet )\nbill bom-table :at 120 mm 180 mm :as parts-list                                           ( sheet -- )\nbill export :as dxf :to lathe-bill.dxf                                                    ( sheet -- )\n",
            "drawing bom-table :at 120 mm 45 mm :as parts-list\n",
        )],
    )
}

/// The feed as f555c87 had it: its group at 70, 230.
fn feed_then() -> String {
    swapped(
        FEED,
        &[(
            ":scale 1:5 :at 85 mm 230 mm :as feed-views",
            ":scale 1:5 :at 70 mm 230 mm :as feed-views",
        )],
    )
}

/// The headstock as f555c87 had it: its group at 120, 175, its section at
/// 310, 70.
fn headstock_then() -> String {
    swapped(
        HEADSTOCK,
        &[
            (
                ":scale 1:2 :at 120 mm 195 mm :as headstock-views",
                ":scale 1:2 :at 120 mm 175 mm :as headstock-views",
            ),
            (
                ":scale 1:2 :at 310 mm 100 mm :as bearing-section",
                ":scale 1:2 :at 310 mm 70 mm :as bearing-section",
            ),
        ],
    )
}

/// A scratch design directory holding every example's file, `top` written
/// as `src`; the path of `top` in it.
fn design(name: &str, src: &str, top: &str) -> PathBuf {
    let dir = Path::new("target/engine-out/frame-fit").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(EXAMPLES).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "cad" || x == "step") {
            std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
        }
    }
    std::fs::write(dir.join(top), src).unwrap();
    dir.join(top)
}

fn build(name: &str, src: &str, top: &str) -> Outcome {
    let path = design(name, src, top);
    build_file_with(&path, &Persistent::new(), &path.with_file_name("out"))
}

/// The C0089 refusals' messages.
fn refusals<'a>(
    problems: impl IntoIterator<Item = &'a cad_vocab::api::check::Problem>,
) -> Vec<String> {
    problems
        .into_iter()
        .filter(|p| p.kind.code() == "C0089")
        .map(|p| p.kind.message())
        .collect()
}

#[test]
fn the_lathe_gas_bill_on_its_first_sheet_is_refused_in_the_build() {
    // the bill's rows are its parts' own, from their files: the build's
    // check, where they are known, rules the table (cad-core-021 ruling 1)
    let o = build("lathe-then", &lathe_then(), "lathe.cad");
    assert_ne!(o.status(), Status::Built);
    let red = refusals(o.problems());
    assert_eq!(red.len(), 1, "{:?}", o.problems());
    assert!(
        red[0].contains("`parts-list` on the sheet `drawing`")
            && red[0].contains("out of the frame by"),
        "{red:?}"
    );
    eprintln!("{red:?}");
    let lexicon = Lexicon::base().unwrap();
    let path = design("lathe-now", LATHE, "lathe.cad");
    let r = check_design(LATHE, &lexicon, path.parent().unwrap());
    assert!(refusals(r.problems()).is_empty(), "{:?}", r.problems());
}

#[test]
fn the_feeds_views_past_the_left_edge_are_refused_in_the_build() {
    let o = build("feed-then", &feed_then(), "feed.cad");
    assert_ne!(o.status(), Status::Built);
    let red = refusals(o.problems());
    assert_eq!(red.len(), 2, "{red:?}");
    for (r, view) in red.iter().zip(["`feed-views.front`", "`feed-views.top`"]) {
        assert!(
            r.contains(&format!("{view} on the sheet `drawing`"))
                && r.contains("out of the frame by 11.0 mm"),
            "{red:?}"
        );
    }
    let o = build("feed-now", FEED, "feed.cad");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(refusals(o.problems()).is_empty(), "{:?}", o.problems());
}

#[test]
fn the_headstocks_section_over_the_title_block_is_refused_in_the_build() {
    let o = build("headstock-then", &headstock_then(), "headstock.cad");
    assert_ne!(o.status(), Status::Built);
    let red = refusals(o.problems());
    assert_eq!(red.len(), 1, "{red:?}");
    assert!(
        red[0].contains("`bearing-section` on the sheet `drawing`")
            && red[0].contains("over the title block by 28.0 mm"),
        "{red:?}"
    );
    let o = build("headstock-now", HEADSTOCK, "headstock.cad");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(refusals(o.problems()).is_empty(), "{:?}", o.problems());
    // the bill drawn at the size the board predicted it, its cells' extent
    // read back (cad-core-021 ruling 2): six rows, 121.92 by 38.10
    let tables = &o.assembly().unwrap().tables;
    assert_eq!(tables.len(), 1, "{tables:?}");
    let t = &tables[0];
    assert_eq!(
        (t.name.as_str(), t.sheet.as_str()),
        ("parts-list", "drawing")
    );
    assert!(
        (t.extent[0] - 121.92).abs() < 1e-6 && (t.extent[1] - 38.1).abs() < 1e-6,
        "{t:?}"
    );
}

#[test]
fn the_lathe_as_committed_builds_with_no_refusal() {
    let o = build("lathe-built", LATHE, "lathe.cad");
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    assert!(refusals(o.problems()).is_empty(), "{:?}", o.problems());
}
