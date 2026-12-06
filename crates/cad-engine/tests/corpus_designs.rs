//! A corpus's designs (ruling 1 on cad-core-061): every `.cad` in the
//! corpus's folder but a brief standing by itself (`define <product> :kind
//! product` …), which lowers nothing and no kernel sees; it is an input of
//! the designs that bring it in. No kernel.

#![allow(clippy::unwrap_used, clippy::expect_used)] // AGENTS rule 7: test code

use cad_engine::api::conformance::corpus_designs;
use std::path::{Path, PathBuf};

const BRIEF: &str = "define  boat :kind product
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm :chosen \"a box\"
";

const DESIGN: &str = "brief \"boat-brief.cad\"
tbd part :as hull :envelope 4000 mm 1000 mm 500 mm
realise boat.hull :by hull
";

const SIZES: &str = "let hull-length 4000 mm\n";

fn corpus(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("boat-brief.cad"), BRIEF).unwrap();
    std::fs::write(d.join("boat.cad"), DESIGN).unwrap();
    std::fs::write(d.join("sizes.cad"), SIZES).unwrap();
    std::fs::write(d.join("notes.txt"), "not a design").unwrap();
    d
}

#[test]
fn a_brief_standing_by_itself_is_no_design_of_its_corpus() {
    let d = corpus("corpus-designs");
    let names: Vec<String> = corpus_designs(&d).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["boat", "sizes"]);
}

/// The proa's: its 8 m brief beside the platform is an input, and the
/// corpus keeps the 18 designs it was recorded with.
#[test]
fn the_proa_s_brief_is_an_input_of_its_corpus_not_a_design() {
    let proa = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/proa");
    assert!(proa.join("proa-brief.cad").is_file());
    let names: Vec<String> = corpus_designs(&proa).into_iter().map(|(n, _)| n).collect();
    assert!(!names.iter().any(|n| n == "proa-brief"), "{names:?}");
    assert!(names.iter().any(|n| n == "platform"), "{names:?}");
    assert_eq!(names.len(), 18, "{names:?}");
}
