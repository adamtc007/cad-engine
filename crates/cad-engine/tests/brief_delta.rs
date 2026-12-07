//! The delta between two versions of a V&S, asked of a drawn design that
//! brings its brief in (cad-core-061): as asked of the brief, and under
//! each section that reads differently what is drawn under it, the part
//! files and the designs to rebuild, as `--rests-on` gives them. No kernel.

#![allow(clippy::unwrap_used, clippy::expect_used)] // AGENTS rule 7: test code

use cad_engine::api::build::brief_delta;
use std::path::{Path, PathBuf};

const BRIEF: &str = "define  boat :kind product :vision-and-scope \"vs-v1.md\"
define  boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm :rests-on \"2\"
define  boat.mast :kind part :envelope 100 mm 100 mm 3000 mm :rests-on \"3\"
";

const DESIGN: &str = "brief \"boat-brief.cad\"
tbd part :as hull-body :envelope 4000 mm 1000 mm 500 mm
tbd part :as mast-body :envelope 100 mm 100 mm 3000 mm
hull-body instance :as hull
hull place :at 0 mm 0 mm 0 mm
hull ground
mast-body instance :as mast
mast place :at 2000 mm 450 mm 500 mm
mast ground
realise boat.hull :by hull
realise boat.mast :by mast
";

const V1: &str = "# Boat\n\n## 1. Vision\n\nA small boat.\n\n## 2. Limits\n\nAt most 4 m long.\n\n## 3. Rig\n\nA sail.\n";
const V2: &str = "# Boat\n\n## 1. Vision\n\nA small boat.\n\n## 2. Limits\n\nAt most 5 m long.\n\n## 4. Power\n\nAn outboard.\n";

fn laid_out() -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("brief-delta");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for (f, t) in [
        ("boat-brief.cad", BRIEF),
        ("boat.cad", DESIGN),
        ("vs-v1.md", V1),
        ("vs-v2.md", V2),
    ] {
        std::fs::write(d.join(f), t).unwrap();
    }
    d
}

#[test]
fn asked_of_a_design_each_changed_section_says_what_is_drawn_under_it() {
    let d = laid_out();
    let got = brief_delta(&d.join("boat.cad"), &d.join("vs-v2.md"), true).unwrap();
    let first = brief_delta(&d.join("boat.cad"), &d.join("vs-v2.md"), false).unwrap();
    assert!(
        first.contains(
            "  2  Limits: reads differently, 1 statement rests on it, 1 drawn under it\n"
        ),
        "{first}"
    );
    let against = d.join("vs-v2.md").display().to_string();
    assert_eq!(
        got,
        format!(
            "delta  vs-v1.md, the V&S the brief names, against {against}
sections  1 reads differently, 1 gone, 1 new, 1 reads the same
reads differently
  2  Limits
    resting on 2
      line 2  define boat.hull :kind part :envelope 4000 mm 1000 mm 500 mm
    modules whose capability rests on 2
      none
    drawn under it, in boat.cad
      line 10  realise boat.hull :by hull
    part files
      none
    designs to rebuild
      boat.cad
gone
  3  Rig
    left resting on nothing that exists
      line 3  define boat.mast :kind part :envelope 100 mm 100 mm 3000 mm
new
  4  Power: nothing rests on it yet
reads the same
  1 section: what rests on it stands
"
        )
    );
}

/// A version not read, and a design bringing no brief in, have no delta.
#[test]
fn a_version_not_read_or_a_design_with_no_brief_has_no_delta() {
    let d = laid_out();
    let missing = brief_delta(&d.join("boat.cad"), &d.join("vs-v9.md"), true).unwrap_err();
    assert!(missing.starts_with("no delta\n"), "{missing}");
    std::fs::write(
        d.join("plain.cad"),
        "tbd part :as hull :envelope 10 mm 10 mm 10 mm\n",
    )
    .unwrap();
    let plain = brief_delta(&d.join("plain.cad"), &d.join("vs-v2.md"), true).unwrap_err();
    assert!(plain.contains("brings in no brief"), "{plain}");
}
