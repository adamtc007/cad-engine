//! `cad-mcp demo <name>|all` (cad-core-006 ruling 9): run a demo headless
//! from a release, as `demos/run.sh` does in the source tree. The demo's
//! README states its example and the facts it claims, in a `facts` block;
//! the example is built from `examples/` with no GUI renderer, every fact it
//! is recorded by is compared with the packed `conformance/<version>.facts`,
//! and each stated fact is held against the build's.
//!
//! The release's directory is the one the binary is in when it holds
//! `demos/`, else the working directory; `--root DIR` names another.

use cad_engine::api::{
    build::{Persistent, build_file_with},
    conformance::{conformance_facts, differences, read_facts},
    outcome::Status,
};
use std::path::{Path, PathBuf};

/// The baseline a release packs, by its FreeCAD version.
const BASELINE: &str = "1.1.4";

/// What a demo's README says of it: the example it builds and the facts it
/// states, each `key` and `value` as the facts file records them.
struct Stated {
    example: String,
    facts: Vec<(String, String)>,
}

/// The README's `facts` block: a fenced block opened by ```` ```facts ````,
/// one `key<TAB>value` a line, the first `example<TAB><name>`.
fn stated(readme: &str) -> Option<Stated> {
    let (_, block) = readme.split_once("```facts\n")?;
    let (block, _) = block.split_once("```")?;
    let mut lines = block.lines().filter_map(|l| l.split_once('\t'));
    let (key, example) = lines.next()?;
    (key == "example").then(|| Stated {
        example: example.to_owned(),
        facts: lines.map(|(k, v)| (k.to_owned(), v.to_owned())).collect(),
    })
}

/// The demos in the index's order (`demos/README.md`, each linked as
/// `](<name>/README.md)`).
fn demos(root: &Path) -> Vec<String> {
    let index = std::fs::read_to_string(root.join("demos/README.md")).unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    for link in index.split("](").skip(1) {
        if let Some((name, _)) = link.split_once("/README.md)")
            && !name.contains('/')
            && !out.iter().any(|n| n == name)
        {
            out.push(name.to_owned());
        }
    }
    out
}

/// Where the release is: `--root`, else the binary's directory if it holds
/// `demos/`, else the working directory.
fn root(given: Option<&String>) -> PathBuf {
    if let Some(r) = given {
        return PathBuf::from(r);
    }
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_path_buf))
        .filter(|d| d.join("demos").is_dir())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn status(s: Status) -> &'static str {
    match s {
        Status::Built => "built",
        Status::Partial => "partial",
        Status::Breached => "breached",
        Status::Failed => "failed",
    }
}

/// One demo: built, compared, held to its README. Whether it is green.
fn run_one(root: &Path, name: &str) -> bool {
    let readme = root.join("demos").join(name).join("README.md");
    let Some(s) = std::fs::read_to_string(&readme)
        .ok()
        .and_then(|t| stated(&t))
    else {
        eprintln!(
            "demo: {name}: no demo, or its README has no facts block ({})",
            readme.display()
        );
        return false;
    };
    let source = root.join("examples").join(format!("{}.cad", s.example));
    println!("== {name} (examples/{}.cad)", s.example);
    let out = std::env::temp_dir().join("cad-mcp-demo").join(&s.example);
    let _ = std::fs::remove_dir_all(&out);
    let o = build_file_with(&source, &Persistent::undrawn(), &out);
    let built = conformance_facts(&o, &out);
    let facts_file = root.join("conformance").join(format!("{BASELINE}.facts"));
    let baseline = read_facts(&std::fs::read_to_string(&facts_file).unwrap_or_default());
    let mut green = true;
    if !baseline.keys().any(|(e, _)| *e == s.example) {
        eprintln!(
            "demo: {name}: {} records nothing of {}",
            facts_file.display(),
            s.example
        );
        green = false;
    }
    let differing = differences(&baseline, &s.example, &built.facts, false);
    for d in &differing {
        eprintln!(
            "demo: {name}: {} differs: {BASELINE} {:?}, this build {:?}",
            d.key, d.baseline, d.now
        );
    }
    println!(
        "{} {}; {} facts, {} differing from {BASELINE}",
        s.example,
        status(o.status()),
        built.facts.len(),
        differing.len()
    );
    for (k, v) in &built.facts {
        if !(k.starts_with("fcstd.") || k.starts_with("export.") || k.starts_with("interference."))
        {
            println!("  {k}\t{v}");
        }
    }
    for (k, v) in &s.facts {
        if built.facts.get(k) != Some(v) {
            eprintln!(
                "demo: {name}: the README states {k} = {v}; the build reports {:?}",
                built.facts.get(k)
            );
            green = false;
        }
    }
    green = green && differing.is_empty();
    println!("demo: {name}: {}", if green { "green" } else { "RED" });
    green
}

/// `demo <name>|all [--root DIR]`: the exit status, 0 when every demo asked
/// for is green, 1 when one is not, 2 for a usage error.
pub(crate) fn run(args: &[String]) -> i32 {
    let mut name = None;
    let mut given_root = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--root" {
            given_root = it.next();
        } else if name.is_none() {
            name = Some(a.as_str());
        } else {
            name = None;
            break;
        }
    }
    let root = root(given_root);
    let all = demos(&root);
    let asked: Vec<String> = match name {
        Some("all") => all.clone(),
        Some(n) if all.iter().any(|d| d == n) => vec![n.to_owned()],
        _ => {
            eprintln!("usage: cad-mcp demo <{}|all> [--root DIR]", all.join("|"));
            return 2;
        }
    };
    let red: Vec<&String> = asked.iter().filter(|d| !run_one(&root, d)).collect();
    if red.is_empty() {
        println!("demo: {} green", asked.len());
        0
    } else {
        eprintln!("demo: red: {red:?}");
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_readmes_facts_block_names_its_example_and_its_facts() {
        let readme =
            "# x\n\n```facts\nexample\tplate\nstatus\tbuilt\nbody.volume\t7214.6018\n```\n";
        let Some(s) = stated(readme) else {
            panic!("no facts block read");
        };
        assert_eq!(s.example, "plate");
        assert_eq!(
            s.facts,
            [
                ("status".to_owned(), "built".to_owned()),
                ("body.volume".to_owned(), "7214.6018".to_owned())
            ]
        );
        assert!(stated("```facts\nstatus\tbuilt\n```").is_none());
        assert!(stated("no block").is_none());
    }

    #[test]
    fn the_demos_are_the_indexs_links_in_order() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(
            demos(&root),
            [
                "lathe",
                "plate",
                "spindle-housing-drawing",
                "spindle-housing-choice",
                "broken-reference",
                "headstock"
            ]
        );
        for d in demos(&root) {
            let Ok(readme) = std::fs::read_to_string(root.join("demos").join(&d).join("README.md"))
            else {
                panic!("{d}: no README");
            };
            let Some(s) = stated(&readme) else {
                panic!("{d}: no facts block");
            };
            assert!(
                root.join("examples")
                    .join(format!("{}.cad", s.example))
                    .is_file(),
                "{d}"
            );
            assert!(!s.facts.is_empty(), "{d}");
        }
    }
}
