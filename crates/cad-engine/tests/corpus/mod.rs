//! The tests' corpus (cad-core-004 ruling 4): with `CAD_CORPUS` set (check-exit
//! sets it), a test writes its outcome there as facts, `<name>.facts`, in the
//! conformance format (`example`, `key`, `value`, tab-separated) with each
//! step's record beside them (`record.<step>`, cad-core-004 ruling 5), so an
//! import's Lost and a choice's refutations feed the register's next run.
//! Unset, nothing is written.

use cad_engine::api::{conformance::conformance_facts, outcome::Outcome};
use std::path::{Path, PathBuf};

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
                "at {at} | kind {} | profile {} | extent {} | placed {} | length {}",
                r.kind(),
                r.profile(),
                r.extent(),
                r.placed(),
                r.length()
                    .map_or_else(|| "-".to_owned(), |l| format!("{l}"))
            ),
        );
    }
    let text: String = facts
        .iter()
        .map(|(k, v)| format!("{name}\t{k}\t{}\n", v.replace(['\t', '\n'], " ")))
        .collect();
    std::fs::write(dir.join(format!("{name}.facts")), text).unwrap();
}
