//! The tests' corpus (cad-core-004 ruling 4): with `CAD_CORPUS` set (check-exit
//! sets it), a test writes its outcome there as facts, `<name>.facts`, in the
//! conformance format (`example`, `key`, `value`, tab-separated) with each
//! step's record beside them (`record.<step>`, cad-core-004 ruling 5, its
//! ratios across a wall cad-core-007 ruling 6), so an
//! import's Lost and a choice's refutations feed the register's next run.
//! Unset, nothing is written.

use cad_engine::api::{conformance::conformance_facts, outcome::Outcome};
use std::path::{Path, PathBuf};

/// A ratio across a wall (cad-core-007 ruling 6), to four places; `-` where
/// the board holds none.
fn ratio(x: Option<f64>) -> String {
    x.map_or_else(|| "-".to_owned(), |x| format!("{x:.4}"))
}

pub(crate) fn record(name: &str, o: &Outcome, out: &Path) {
    let Some(dir) = std::env::var_os("CAD_CORPUS").map(PathBuf::from) else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    let mut facts = conformance_facts(o, out).facts;
    for (at, f) in o.features().iter().enumerate() {
        let r = &f.record;
        facts.insert(
            format!("record.{}", f.label),
            format!(
                "at {at} | kind {} | profile {} | extent {} | placed {} | length {} | across-wall {} | depth-over-thickness {} | hole-over-wall {}",
                r.kind(),
                r.profile(),
                r.extent(),
                r.placed(),
                r.length()
                    .map_or_else(|| "-".to_owned(), |l| format!("{l}")),
                ratio(r.across_wall()),
                ratio(r.depth_over_thickness()),
                ratio(r.hole_over_wall()),
            ),
        );
    }
    let text: String = facts
        .iter()
        .map(|(k, v)| format!("{name}\t{k}\t{}\n", v.replace(['\t', '\n'], " ")))
        .collect();
    std::fs::write(dir.join(format!("{name}.facts")), text).unwrap();
}
