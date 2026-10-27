//! The owner-text ratchet (T6.7 step 2): what the code knows, the owner's
//! text names. Every word of the base lexicon appears by name (in backticks,
//! as the V&S writes a word) in the V&S's "Lexicon model" section, and every
//! joint row the mate table reads appears in its "Joints by mate pair"
//! paragraph. The V&S is the owner's: a session never edits it to make this
//! green. What is missing today is listed in `owner_text.missing`, one line an
//! item; the list only shrinks: an item missing and not listed reds the
//! gate, and so does an item listed that the V&S now names.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::shadow_unrelated
)] // AGENTS rule 7: test code

use cad_vocab::api::lexicon::Lexicon;
use std::collections::BTreeSet;

/// The V&S, by its id: the one `docs/eop/EOP-VS-CAD-DSL-001_*.md` (its full
/// name carries the substrate's, which rule 8 keeps out of every crate but
/// cad-freecad).
fn vs() -> String {
    let dir = format!("{}/../../docs/eop", env!("CARGO_MANIFEST_DIR"));
    let path = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("EOP-VS-CAD-DSL-001_") && n.ends_with(".md"))
        })
        .expect("the V&S in docs/eop");
    std::fs::read_to_string(path).unwrap()
}

/// The joint rows the mate table reads (`cad-board` `solve::joint` and
/// `Mating::joint`), each with the words one sentence of the paragraph must
/// carry to name it.
const JOINTS: &[(&str, &[&str])] = &[
    (
        "cylindrical: journal-in-bore or axis-on-axis",
        &["journal-in-bore", "axis-on-axis", "cylindrical"],
    ),
    ("planar: face-on-face", &["face-on-face", "planar"]),
    (
        "prismatic: a bolt circle or bolt pattern alone",
        &["bolt circle", "bolt pattern", "prismatic"],
    ),
    (
        "prismatic: two face-on-face mates, normals not parallel",
        &["two face-on-face", "not parallel", "prismatic"],
    ),
    (
        "prismatic: a journal-in-bore with a face parallel to the axis",
        &["journal-in-bore", "parallel to the axis", "prismatic"],
    ),
    (
        "revolute: a cylindrical mate with a face",
        &["cylindrical mate", "face", "revolute"],
    ),
    (
        "fixed: a face with a bolt layout",
        &["face", "bolt layout", "fixed"],
    ),
    (
        "fixed: pressed, a journal pressed into a bore",
        &["pressed", "fixed"],
    ),
    (
        "fixed: three face-on-face mates in a corner, a key in its keyway",
        &["three", "face-on-face", "fixed"],
    ),
    (
        "helical: both interfaces threaded",
        &["threaded", "helical"],
    ),
    (
        "belt: faces carrying pitch circles, closing a loop",
        &["pitch circles", "belt"],
    ),
];

/// The text from the heading `## {title}` to the next heading of its level.
fn section<'a>(text: &'a str, title: &str) -> &'a str {
    let head = format!("\n## {title}\n");
    let at = text
        .find(&head)
        .unwrap_or_else(|| panic!("no section {title}"))
        + head.len();
    let rest = &text[at..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

/// The paragraph opened by `**{title}`.
fn paragraph<'a>(text: &'a str, title: &str) -> &'a str {
    let at = text
        .find(&format!("**{title}"))
        .unwrap_or_else(|| panic!("no paragraph {title}"));
    let rest = &text[at..];
    &rest[..rest.find("\n\n").unwrap_or(rest.len())]
}

/// What the V&S does not name today, as `word <name>` and `joint <row>`.
fn missing() -> BTreeSet<String> {
    let vs = vs();
    let lexicon = section(&vs, "Lexicon model");
    let mut out = BTreeSet::new();
    for v in Lexicon::base().unwrap().vocabulary(None) {
        if !lexicon.contains(&format!("`{}`", v.name)) {
            out.insert(format!("word {}", v.name));
        }
    }
    let joints = paragraph(&vs, "Joints by mate pair").to_lowercase();
    let sentences: Vec<&str> = joints.split(". ").flat_map(|s| s.split("; ")).collect();
    for (row, needs) in JOINTS {
        if !sentences
            .iter()
            .any(|s| needs.iter().all(|n| s.contains(n)))
        {
            out.insert(format!("joint {row}"));
        }
    }
    out
}

#[test]
fn the_owners_text_names_every_word_and_joint_row_the_code_knows() {
    let listed: BTreeSet<String> = include_str!("owner_text.missing")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect();
    let now = missing();
    let new: Vec<&String> = now.difference(&listed).collect();
    let named: Vec<&String> = listed.difference(&now).collect();
    assert!(
        new.is_empty(),
        "the V&S does not name {} item(s) the code knows (the owner's to add; not listed in owner_text.missing): {new:#?}",
        new.len()
    );
    assert!(
        named.is_empty(),
        "the V&S now names {} listed item(s): take them out of owner_text.missing: {named:#?}",
        named.len()
    );
}
