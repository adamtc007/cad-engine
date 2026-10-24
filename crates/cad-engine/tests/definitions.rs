//! Word definitions (T4.3 step 3; V&S Lexicon model, derived words, and
//! Vocabulary discipline; AGENTS rule 11): `: name ( sig ) gloss "…"
//! example "…" body ;` in the design's own pack. The signature is checked
//! against the body's effect, the gloss and example are mandatory, a body
//! of more than about seven words is a warning (W0003). A use is one node
//! of the outline, of the definition's word, its expansion beneath it and
//! shut until it is asked for; `vocabulary` serves the file's definitions
//! under the file's name.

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

use cad_board::api::core::{Outlines, Phase};
use cad_engine::api::{
    build::{build, check_design},
    outcome::Status,
};
use cad_vocab::api::lexicon::Lexicon;
use std::path::Path;

const BRACKET: &str = "\
: slab ( sketch -- solid )
  gloss \"the profile padded 10 thick\" example \"outline slab :as left\"
  10 mm pad :as top ;
xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch
b slab :as left
xy sketch hole :at 10 mm
  20 mm 10 mm at Ø6 mm circle
end-sketch
hole through pocket :as drilled
";

/// The use reads as one line of its word, with how many it holds; asked
/// for, it opens on what the expansion made, named inside it as the source
/// names it (`left.top`); the profile it was given is the design's (`b`).
#[test]
fn a_use_is_one_node_with_its_expansion_beneath() {
    let r = check_design(BRACKET, &Lexicon::base().unwrap(), Path::new("."));
    assert!(r.is_clean(), "{:?}", r.problems());
    let t = r.board().outline("bracket").unwrap();
    let text = t.text("").unwrap();
    assert!(
        text.contains("\n  left  slab  predicted  [1 inside]\n"),
        "{text}"
    );
    assert!(!text.contains("left.top"), "{text}");
    assert_eq!(
        t.text("left").unwrap(),
        "left  slab  predicted\n\
         \x20 left.top  pad  predicted  state=built  solids=1  euler=V8 E12 F6 L6 S1 G0\n\
         \x20   b  sketch  predicted  dof=0\n\
         \x20     b.1  line  predicted  profile=1\n\
         \x20     b.2  line  predicted  profile=1\n\
         \x20     b.3  line  predicted  profile=1\n\
         \x20     b.4  line  predicted  profile=1\n"
    );
    // the JSON carries the expansion, marked shut, for a reader to open
    let json = t.json("left").unwrap();
    assert!(
        json.starts_with(
            "{\"path\":\"left\",\"name\":\"left\",\"kind\":\"slab\",\"phase\":\"predicted\",\"collapsed\":true"
        ),
        "{json}"
    );
    assert!(json.contains("\"path\":\"left.top\""), "{json}");
}

/// Built, the use is settled with what it holds, and the design with it.
#[test]
fn a_built_use_is_settled_with_its_expansion() {
    let o = build(BRACKET, Path::new("target/definitions-out/bracket"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    let t = o.outline("bracket").unwrap();
    assert_eq!(t.at("left").unwrap().phase(), Phase::Settled);
    assert_eq!(t.at("left.top").unwrap().phase(), Phase::Settled);
    assert_eq!(t.root().phase(), Phase::Settled);
}

/// A use inside a definition's body is its own node inside the outer use.
#[test]
fn a_use_inside_a_definition_is_held_by_the_outer_use() {
    let src = "\
: plate-outline ( -- sketch )
  gloss \"the 40 by 20 outline\" example \"plate-outline :as base\"
  xy sketch b :at 0 mm origin 40 mm 20 mm rect end-sketch b ;
: slab ( -- solid )
  gloss \"the outline 10 thick\" example \"slab :as left\"
  plate-outline :as base 10 mm pad :as top ;
slab :as left
";
    let r = check_design(src, &Lexicon::base().unwrap(), Path::new("."));
    assert!(r.is_clean(), "{:?}", r.problems());
    let t = r.board().outline("nested").unwrap();
    let left = t.at("left").unwrap();
    assert_eq!(left.kind(), "slab");
    let inner: Vec<(&str, &str)> = left
        .children()
        .iter()
        .map(|c| (c.path(), c.kind()))
        .collect();
    assert_eq!(inner, [("left.top", "pad"), ("left.base", "plate-outline")]);
    // the inner use's sketch is the pad's profile, printed in full once
    assert_eq!(t.at("left.base.b").map(|e| e.kind()), Some("sketch"));
}

/// The file's own words, served under its name, each with its signature,
/// gloss and example; the base packs are unchanged by them.
#[test]
fn vocabulary_serves_a_files_definitions_under_its_name() {
    let lexicon = Lexicon::base().unwrap();
    let r = check_design(BRACKET, &lexicon, Path::new("."));
    let own = r.vocabulary("bracket");
    assert_eq!(own.len(), 1);
    let slab = &own[0];
    assert_eq!(
        (
            slab.name.as_str(),
            slab.signature.as_str(),
            slab.gloss.as_str(),
            slab.example.as_str(),
            slab.domain.as_str()
        ),
        (
            "slab",
            "( sketch -- solid )",
            "the profile padded 10 thick",
            "outline slab :as left",
            "bracket"
        )
    );
    assert!(lexicon.vocabulary(None).iter().all(|w| w.name != "slab"));
}
