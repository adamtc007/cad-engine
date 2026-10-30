//! Unknowns on the sheet (Law 12 on drawings, T2.4 step 4): a dimension whose
//! referenced value is pending is drawn with the text `?` and listed under its
//! query; the sheet builds Partial and is still written out. Given the value,
//! the same source draws the number, and regenerates byte-stable.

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

use cad_engine::api::{
    build::build,
    outcome::{Outcome, Status},
};
use std::path::{Path, PathBuf};

fn dir(name: &str) -> PathBuf {
    Path::new("target/engine-out").join(name)
}

/// The housing with its bore's diameter not yet given, drawn from the top,
/// cut on the mid-plane of its front and back (through the bore's axis;
/// written after the bore, the block's faces resolve where the block was
/// made, ruling 2 on cad-ref-006), the bore dimensioned in the section, and
/// the sheet written out as DXF.
const HOUSING: &str = "xy sketch footprint :at 0 mm\n  origin 120 mm 80 mm rect\nend-sketch\nfootprint 60 mm pad :as block\nxy sketch centre :at 60 mm\n  60 mm 40 mm at Ø? mm circle\nend-sketch\ncentre through pocket :as bored\nblock front-of block back-of mid-plane :as centre-plane\nsheet :size A4 :as drawing\nblock drawing views :from top :scale 1:2 :at 70 mm 150 mm :as plan\nplan top-of section-view :through centre-plane :from below :scale 1:2 :at 200 mm 150 mm :as section-a\nbored walls-of section-a dimension :kind diameter :as bore\ndrawing export :as dxf :to housing.dxf\n";

fn dxf(out: &Path) -> String {
    std::fs::read_to_string(out.join("housing.dxf")).expect("the DXF")
}

/// The texts a DXF's dimensions are drawn with: the value of group code 1
/// in each DIMENSION entity.
fn dimension_texts(dxf: &str) -> Vec<String> {
    let lines: Vec<&str> = dxf.lines().map(str::trim).collect();
    let mut texts = Vec::new();
    let mut i = 0;
    while i + 1 < lines.len() {
        if lines[i] == "0" && lines[i + 1] == "DIMENSION" {
            let mut j = i + 2;
            while j + 1 < lines.len() && lines[j] != "0" {
                if lines[j] == "1" {
                    texts.push(lines[j + 1].to_owned());
                }
                j += 2;
            }
            i = j;
        } else {
            i += 1;
        }
    }
    texts
}

fn built(src: &str, name: &str, status: Status) -> (Outcome, PathBuf) {
    let out = dir(name);
    let _ = std::fs::remove_dir_all(&out);
    let o = build(src, &out);
    assert_eq!(o.status(), status, "{:?} {:?}", o.failures(), o.problems());
    (o, out)
}

#[test]
fn a_dimension_on_a_value_not_yet_given_is_drawn_with_a_question_mark_and_still_exported() {
    let (o, out) = built(HOUSING, "unknown-bore", Status::Partial);
    // the query, with the dimension waiting on it
    let [q] = o.queries() else {
        panic!("{:?}", o.queries());
    };
    assert_eq!((q.node.as_str(), q.kind), ("centre", "diameter"), "{q:?}");
    assert!(q.blocks.iter().any(|b| b == "bore"), "{q:?}");
    let d = o
        .dimensions()
        .iter()
        .find(|d| d.name == "bore")
        .expect("the dimension");
    assert!(d.resolution.starts_with("pending: "), "{d:?}");
    assert_eq!((d.predicted, d.measured), (None, None), "{d:?}");
    assert_eq!(d.text.as_deref(), Some("?"), "{d:?}");
    // written out still, the dimension drawn with `?`
    let [x] = o.exports() else {
        panic!("{:?}", o.exports());
    };
    assert_eq!(x.path, "housing.dxf");
    assert_eq!(dimension_texts(&dxf(&out)), ["?"]);
}

/// Given the value, the same source draws the number: Ø40, from the kernel,
/// against the board's own; and regenerates byte-stable (the V&S's rule).
#[test]
fn given_the_value_the_same_source_draws_40_and_regenerates_byte_stable() {
    let filled = HOUSING.replace("Ø? mm", "Ø40 mm");
    let (o, first) = built(&filled, "filled-bore-1", Status::Built);
    assert!(o.queries().is_empty());
    let d = o
        .dimensions()
        .iter()
        .find(|d| d.name == "bore")
        .expect("the dimension");
    assert_eq!((d.predicted, d.measured), (Some(40.0), Some(40.0)), "{d:?}");
    assert_eq!(d.text.as_deref(), Some("⌀40.00 mm"), "{d:?}");
    assert_eq!(dimension_texts(&dxf(&first)).len(), 1);
    assert!(dimension_texts(&dxf(&first))[0].contains("40"));
    let (_, second) = built(&filled, "filled-bore-2", Status::Built);
    assert_eq!(dxf(&first), dxf(&second), "the DXF differs between builds");
}

/// Without the kernel, `check` already knows the dimension waits: it is
/// listed under the bore's query, and the query's diagnostic names it.
#[test]
fn check_lists_the_dimension_under_the_query_it_waits_on() {
    let r = cad_vocab::api::check::check(
        HOUSING,
        &cad_vocab::api::lexicon::Lexicon::base().expect("lexicon"),
    );
    assert!(r.is_clean(), "{:?}", r.problems());
    let [q] = r.queries() else {
        panic!("{:?}", r.queries());
    };
    assert!(q.blocks.iter().any(|b| b == "bore"), "{q:?}");
    assert!(
        q.message().contains("waiting on it: ") && q.message().contains("bore"),
        "{}",
        q.message()
    );
}
