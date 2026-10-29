//! A drawing's marks on the kernel's document (T7.5 step 4, cad-core-029-R3):
//! a datum drawn as a square balloon with its filled triangle (ISO 5459), a
//! finish as the ISO 1302 symbol, a note as an annotation; each healthy, and
//! a datum's and a note's text and place read back as written (Law 6).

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

use cad_engine::api::{build::build, outcome::Status};
use std::path::Path;

const SOURCE: &str = include_str!("../../../examples/spindle-housing-drawing.cad");

#[test]
fn a_finish_a_datum_and_a_note_are_drawn_and_read_back() {
    let out = Path::new("target/engine-out/marks");
    let _ = std::fs::remove_dir_all(out);
    let src = format!(
        "{SOURCE}\n\
         block bottom-of housing-views front-of datum-mark :letter \"A\" :at 0 mm -15 mm :as datum-a\n\
         block top-of housing-views front-of finish :surface \"ground\" :at 10 mm 15 mm :as ground-a\n\
         drawing note :text \"Break all sharp edges\" :at 30 mm 30 mm :as edges-note\n"
    );
    let o = build(&src, out);
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let doc = common::normalised(&out.join("Part.FCStd"))
        .into_iter()
        .find(|(n, _)| n == "Document.xml")
        .expect("Document.xml")
        .1;
    for (object, kind) in [
        ("datum_a", "TechDraw::DrawViewBalloon"),
        ("ground_a", "TechDraw::DrawViewSymbol"),
        ("edges_note", "TechDraw::DrawViewAnnotation"),
    ] {
        assert!(
            doc.contains(&format!("type=\"{kind}\" name=\"{object}\"")),
            "{object} is not a {kind}"
        );
    }
    assert!(
        doc.contains("&gt;ground&lt;/text&gt;"),
        "the finish's symbol carries its text"
    );
    // cad-core-029-R5: the finish where its view's point is on the page —
    // the views' group at 85 85, the front its anchor, 1:2 — not off it by
    // the group counted twice (175, 177.5); the note's first line starting
    // at its :at, the kernel centring it half its width (21 characters of
    // 5 mm osifont at 0.58) to the right
    for (object, property, want) in [
        ("ground_a", "X", 90.0),
        ("ground_a", "Y", 92.5),
        ("edges_note", "X", 30.0 + 0.58 * 5.0 * 21.0 / 2.0),
        ("edges_note", "Y", 30.0),
    ] {
        let got = float_of(&doc, object, property);
        assert!(
            (got - want).abs() < 1e-6,
            "{object}.{property}: {got}, not {want}"
        );
    }
    // the datum's leader ends in the filled triangle (EndType 6) and its
    // frame is square (BubbleShape 5)
    for (property, value) in [("EndType", 6), ("BubbleShape", 5)] {
        let at = doc.find(&format!("name=\"{property}\"")).expect(property);
        assert!(
            doc[at..]
                .split("</Property>")
                .next()
                .unwrap()
                .contains(&format!("value=\"{value}\"")),
            "{property} is not {value}"
        );
    }
}

/// A float property of an object in the saved document's data.
fn float_of(doc: &str, object: &str, property: &str) -> f64 {
    let at = doc
        .rfind(&format!("<Object name=\"{object}\">"))
        .expect(object);
    let from = at
        + doc[at..]
            .find(&format!("name=\"{property}\""))
            .expect(property);
    let v = from + doc[from..].find("value=\"").unwrap() + 7;
    doc[v..v + doc[v..].find('"').unwrap()].parse().unwrap()
}

/// A mark off its page is a failure of the build (cad-core-029-R5): a note
/// whose first line runs past the sheet's right edge.
#[test]
fn a_mark_off_its_page_fails_the_build() {
    let out = Path::new("target/engine-out/marks-off");
    let _ = std::fs::remove_dir_all(out);
    let src = format!(
        "{SOURCE}\n\
         drawing note :text \"Break all sharp edges and remove every burr\" :at 250 mm 30 mm :as long-note\n"
    );
    let o = build(&src, out);
    let said = format!("{:?}", o.failures());
    assert!(
        said.contains("long_note") && said.contains("off its page"),
        "{said}"
    );
}
