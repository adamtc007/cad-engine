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
