//! The title block on the kernel's document (T3.0): the template object's
//! `EditableTexts` carries the sheet's title, number, drawn-by and the scale
//! of its views, and every other field the template offers is written blank,
//! so nothing is left as the template shipped it. The SVG itself (the GUI
//! renderer's) is asserted in cad-freecad's render tests. A sheet's `:page`
//! is its Sheet field, `sheet_number` (cad-core-021-R4 ruling 3).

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
    build::{Persistent, build, build_file_with},
    outcome::Status,
};
use std::path::Path;

const SOURCE: &str = include_str!("../../../examples/spindle-housing-drawing.cad");

#[test]
fn the_template_carries_the_sheets_texts_and_nothing_as_shipped() {
    let out = Path::new("target/engine-out/title-block");
    let _ = std::fs::remove_dir_all(out);
    let o = build(SOURCE, out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let doc = common::normalised(&out.join("Part.FCStd"))
        .into_iter()
        .find(|(n, _)| n == "Document.xml")
        .expect("Document.xml")
        .1;
    let item = |key: &str| {
        let at = doc
            .find(&format!("<Item key=\"{key}\" value=\""))
            .unwrap_or_else(|| panic!("{key} not in the template's EditableTexts"));
        let rest = &doc[at..];
        let value = rest.split("value=\"").nth(1).expect("value");
        value.split('"').next().expect("closing quote").to_owned()
    };
    assert_eq!(item("title"), "Spindle housing");
    assert_eq!(item("drawing_number"), "SH-001");
    assert_eq!(item("creator"), "cad-engine");
    assert_eq!(item("scale"), "1:2");
    for blank in [
        "legal_owner_1",
        "revision_index",
        "date_of_issue",
        "sheet_number",
        "language_code",
        "approval_person",
        "document_type",
        "general_tolerances",
        "part_material",
    ] {
        assert_eq!(item(blank), "", "{blank} is not blank");
    }
    for shipped in [
        "A. Nemesis",
        "B. Hecate",
        "Stainless steel",
        "ISO 5457 template",
    ] {
        assert!(!doc.contains(shipped), "{shipped} is in the document");
    }
}

/// The lathe's GA is two sheets of one number: each says which it is, in the
/// template's Sheet field (cad-core-021-R4 ruling 3, cad-core-022 step 0).
#[test]
fn the_lathe_gas_two_sheets_say_which_sheet_each_is() {
    let src = Path::new("../../examples/lathe.cad");
    let out = Path::new("target/engine-out/title-block-lathe");
    let _ = std::fs::remove_dir_all(out);
    let o = build_file_with(src, &Persistent::new(), out);
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let doc = common::normalised(&out.join("Assembly.FCStd"))
        .into_iter()
        .find(|(n, _)| n == "Document.xml")
        .expect("Document.xml")
        .1;
    let key = "<Item key=\"sheet_number\" value=\"";
    let pages: Vec<&str> = doc
        .split(key)
        .skip(1)
        .map(|rest| rest.split('"').next().expect("closing quote"))
        .collect();
    assert_eq!(pages, ["1 of 2", "2 of 2"]);
}
