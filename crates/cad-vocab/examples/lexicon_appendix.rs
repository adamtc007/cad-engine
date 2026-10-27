//! Prints the lexicon, V&S Appendix F, from the base lexicon as `vocabulary`
//! serves it: one row a word, in the order the packs write them, with its
//! pack, signature, gloss and example. Run by `scripts/lexicon-appendix.py`,
//! which splices the output into the V&S between its markers (AGENTS rule 13).

#![allow(clippy::unwrap_used, clippy::expect_used)] // AGENTS rule 7: tool code

use cad_vocab::api::lexicon::Lexicon;

/// A cell's text: on one line, its pipes escaped.
fn cell(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', "\\|")
}

fn main() {
    let words = Lexicon::base().expect("the base lexicon").vocabulary(None);
    println!("| Word | Pack | Signature | Gloss | Example |");
    println!("| --- | --- | --- | --- | --- |");
    for v in &words {
        println!(
            "| `{}` | {} | `{}` | {} | `{}` |",
            v.name,
            cell(&v.domain),
            cell(&v.signature),
            cell(&v.gloss),
            cell(&v.example)
        );
    }
    println!();
    println!("{} words.", words.len());
}
