//! The housing drawing (T2.4 step 6), `examples/spindle-housing-drawing.cad`:
//! the interfaces housing on one A4 sheet as a third-angle projection group
//! at 1:2, a section through the bore's axis, and the drawing office's
//! dimensions: the bore Ø40 in the section, overall 120 and 80 on the top,
//! the height 60 on the front, the bolt pattern 80 × 50 centre to centre on
//! the top. It checks clean, builds Built with every dimension read back from
//! the kernel against the board's number and every interface still Resolved,
//! exports DXF headless, and regenerates byte-stable (the V&S normalisation).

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
    build::build,
    outcome::{Executor, Outcome, Status},
};
use cad_vocab::api::{check::check, lexicon::Lexicon};
use common::normalised;
use std::path::{Path, PathBuf};

const SOURCE: &str = include_str!("../../../examples/spindle-housing-drawing.cad");

fn built(src: &str, name: &str) -> (Outcome, PathBuf) {
    let out = Path::new("target/engine-out").join(name);
    let _ = std::fs::remove_dir_all(&out);
    let o = build(src, &out);
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    (o, out)
}

const HOUSING: &str = include_str!("../../../examples/spindle-housing-interfaces.cad");

/// Clean of errors, as the dressed housing is (the precedent of its own
/// example): its warnings are the housing's, the dress-ups the kernel settles,
/// and the drawing adds none.
#[test]
fn the_housing_drawing_checks_clean() {
    let lexicon = Lexicon::base().expect("lexicon");
    let r = check(SOURCE, &lexicon);
    assert!(!r.has_errors(), "{:?}", r.problems());
    assert_eq!(
        r.problems(),
        check(HOUSING, &lexicon).problems(),
        "the drawing adds a problem"
    );
    assert!(r.queries().is_empty());
    let b = r.board();
    assert_eq!(
        (
            b.sheets().len(),
            b.view_groups().len(),
            b.views().len(),
            b.dimensions().len(),
            b.exports().len()
        ),
        // three items and the section
        (1, 1, 4, 6, 1)
    );
}

/// What the drawing says of the housing, dimension by dimension: where it
/// is drawn, the board's number and the kernel's.
type Read<'a> = (&'a str, &'a str, Option<f64>, Option<f64>);

#[test]
fn the_housing_drawing_builds_dimensioned_by_the_kernel_and_regenerates_byte_stable() {
    let (o, first) = built(SOURCE, "housing-drawing-1");
    let dims: Vec<Read> = o
        .dimensions()
        .iter()
        .map(|d| (d.name.as_str(), d.view.as_str(), d.predicted, d.measured))
        .collect();
    assert_eq!(
        dims,
        [
            ("bore-diameter", "section-a", Some(40.0), Some(40.0)),
            (
                "overall-length",
                "housing-views.top",
                Some(120.0),
                Some(120.0)
            ),
            ("overall-width", "housing-views.top", Some(80.0), Some(80.0)),
            (
                "overall-height",
                "housing-views.front",
                Some(60.0),
                Some(60.0)
            ),
            ("bolts-across", "housing-views.top", Some(80.0), Some(80.0)),
            ("bolts-by", "housing-views.top", Some(50.0), Some(50.0)),
        ]
    );
    let bore = &o.dimensions()[0];
    assert_eq!(bore.text.as_deref(), Some("⌀40.00 mm"), "{bore:?}");
    // every interface the housing offers is still what it claims
    let interfaces: Vec<(&str, bool)> = o
        .interfaces()
        .iter()
        .map(|i| (i.name.as_str(), i.resolved))
        .collect();
    assert_eq!(interfaces, [("bore", true), ("top", true), ("feet", true)]);
    // the DXF, headless, its six dimensions drawn
    let [x] = o.exports() else {
        panic!("{:?}", o.exports());
    };
    assert_eq!(
        (x.of.as_str(), x.format, x.executor),
        ("drawing", "dxf", Executor::Headless)
    );
    let dxf = |d: &Path| std::fs::read(d.join("spindle-housing-drawing.dxf")).expect("the DXF");
    let text = String::from_utf8_lossy(&dxf(&first)).into_owned();
    assert_eq!(
        text.lines().filter(|l| l.trim() == "DIMENSION").count(),
        6,
        "six dimension entities"
    );
    for d in o.dimensions() {
        eprintln!("dimension {d:?}");
    }
    // the same source again: the same document and DXF
    let (_, second) = built(SOURCE, "housing-drawing-2");
    let (a, b) = (
        normalised(&first.join("Part.FCStd")),
        normalised(&second.join("Part.FCStd")),
    );
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "the document's entries"
    );
    for (name, text) in &a {
        assert_eq!(Some(text), b.get(name), "{name} differs between builds");
    }
    assert_eq!(dxf(&first), dxf(&second), "the DXF differs between builds");
    eprintln!(
        "byte-stable: {} entries of the document and {} bytes of DXF",
        a.len(),
        dxf(&first).len()
    );
    // and the comparison has teeth: a Ø42 bore is another document
    let (other, third) = built(
        &SOURCE
            .replace("Ø40 mm circle", "Ø42 mm circle")
            .replace(":nominal Ø40 mm :fit H7", ":nominal Ø42 mm :fit H7"),
        "housing-drawing-42",
    );
    assert_eq!(other.dimensions()[0].measured, Some(42.0));
    assert_ne!(normalised(&third.join("Part.FCStd")), a);
    assert_ne!(dxf(&third), dxf(&first));
}

/// A part view is held against its sheet once the part's box is a fact
/// (cad-asm-005 ruling 3): the housing's group moved down to 60, 45 on its
/// A4 sheet puts the right view over the title block. The check, with no
/// box for the solid, says nothing; the build, the box reported after the
/// first round, refuses naming the view (C0089, the frame-fit row of
/// cad-core-021; a warning, W0001, before) and writes no sheet. As the
/// example has it, nothing is said.
#[test]
fn a_part_view_over_the_title_block_is_refused_at_build() {
    let moved = SOURCE.replace(
        ":scale 1:2 :at 85 mm 85 mm :as housing-views",
        ":scale 1:2 :at 60 mm 45 mm :as housing-views",
    );
    assert_ne!(moved, SOURCE);
    let c0089 = |o: &Outcome| -> Vec<String> {
        o.problems()
            .iter()
            .filter(|p| p.kind.code() == "C0089")
            .map(|p| p.kind.message())
            .collect()
    };
    let lexicon = Lexicon::base().expect("lexicon");
    assert!(
        check(&moved, &lexicon)
            .problems()
            .iter()
            .all(|p| p.kind.code() != "C0089")
    );
    let out = Path::new("target/engine-out").join("housing-a4-moved");
    let _ = std::fs::remove_dir_all(&out);
    let o = build(&moved, &out);
    assert_eq!(o.status(), Status::Failed);
    assert!(o.exports().is_empty(), "{:?}", o.exports());
    let red = c0089(&o);
    assert_eq!(red.len(), 1, "{red:?}");
    assert!(
        red[0].contains("`housing-views.right`") && red[0].contains("over the title block"),
        "{red:?}"
    );
    let (o, _) = built(SOURCE, "housing-a4-as-written");
    assert!(c0089(&o).is_empty(), "{:?}", c0089(&o));
}
