//! Prints the coverage census's records, V&S Appendix G (ruled 2026-10-29 on
//! the owner's question "which moves have we still to test?"): every use of
//! a base word in the two corpora, the `:kind` and the named slots it is used
//! with, and every mate's (kind, kind) pair as the check of its design reads
//! it. Run by `scripts/coverage-appendix.py`, which counts the records and
//! splices the tables into the V&S between its markers (AGENTS rule 13).
//!
//! Records, one a line, tab-separated: `W word pack` for each word of the
//! base lexicon; `U corpus word`, `K corpus word kind`, `S corpus word slot`
//! for each use; `P corpus kind kind` for each mate, its kinds in name order.

#![allow(clippy::unwrap_used, clippy::expect_used)] // AGENTS rule 7: tool code

use cad_board::api::assembly::MateId;
use cad_board::api::core::Ops;
use cad_engine::api::build::check_design;
use cad_vocab::api::lexicon::Lexicon;
use cad_vocab::api::read::{TokenKind, read};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The words that take the next word as a name (`xy sketch profile`, `tbd
/// part`): their packs' `:names true`.
fn naming() -> BTreeSet<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cad-vocab/src/pack");
    let mut out = BTreeSet::new();
    for f in std::fs::read_dir(dir)
        .expect("the packs")
        .filter_map(Result::ok)
    {
        if f.path().extension().is_none_or(|x| x != "dsl") {
            continue;
        }
        let text = std::fs::read_to_string(f.path()).expect("a pack");
        for entry in text.split("(word ").skip(1) {
            let name = entry.split_whitespace().next().unwrap_or("");
            if entry.lines().any(|l| l.trim() == ":names true") {
                out.insert(name.to_owned());
            }
        }
    }
    out
}

/// The `.cad` files of a corpus, in name order.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut fs: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("the corpus directory")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "cad"))
        .collect();
    fs.sort();
    fs
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let lexicon = Lexicon::base().expect("the base lexicon");
    let vocab = lexicon.vocabulary(None);
    let words: BTreeSet<&str> = vocab.iter().map(|v| v.name.as_str()).collect();
    let naming = naming();
    for v in &vocab {
        println!("W\t{}\t{}", v.name, v.domain);
    }
    for (corpus, dir) in [
        ("t6", root.clone()),
        ("toolroom", root.join("toolroom-lathe")),
    ] {
        for f in files(&dir) {
            let src = std::fs::read_to_string(&f).expect("a corpus file");
            // a use is a base word not standing as a named value's first
            // token; the named values after it, to the next use, are its
            let mut word: Option<&str> = None;
            let mut key: Option<String> = None;
            // a definition's name, or a name a naming word takes, is no use
            let mut defining = false;
            for t in read(&src).tokens() {
                match t.kind() {
                    TokenKind::DefStart => defining = true,
                    TokenKind::Word(_) if defining => defining = false,
                    TokenKind::Named(k) => {
                        if let Some(w) = word
                            && k != "as"
                        {
                            println!("S\t{corpus}\t{w}\t{k}");
                        }
                        key = Some(k.clone());
                    }
                    TokenKind::Word(w) if key.is_some() => {
                        if let (Some(u), Some("kind")) = (word, key.as_deref()) {
                            println!("K\t{corpus}\t{u}\t{w}");
                        }
                        key = None;
                    }
                    TokenKind::Word(w) => {
                        if let Some(&base) = words.get(w.as_str()) {
                            println!("U\t{corpus}\t{base}");
                            word = Some(base);
                            defining = naming.contains(base);
                        }
                    }
                    TokenKind::Literal(_)
                    | TokenKind::Choice(_)
                    | TokenKind::BareNumber
                    | TokenKind::Text(_) => key = None,
                    TokenKind::Comment(_)
                    | TokenKind::Stack(_)
                    | TokenKind::Open(_)
                    | TokenKind::Close
                    | TokenKind::DefEnd => {}
                }
            }
            // the mates, as the check of the design reads them
            let r = check_design(&src, &lexicon, &dir);
            let b = r.board();
            for m in b.iter::<MateId>() {
                let Some(m) = b.get(m) else { continue };
                let mut kinds: Vec<&str> =
                    m.ends().iter().map(|e| e.interface().kind.name()).collect();
                kinds.sort_unstable();
                println!("P\t{corpus}\t{}", kinds.join("\t"));
            }
        }
    }
}
