//! `cargo run -p cad-inspect --example inspect -- <file.step>…`: what each
//! STEP file says of its solid, one line each, tab-separated: the file, the
//! counts V E F L S solids genus, the face kinds, the volume (or why not),
//! the box of the edges, the seams.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: an example is not library code

use cad_inspect::api::inspect;
use std::collections::BTreeMap;

fn main() {
    for path in std::env::args().skip(1) {
        let text = std::fs::read_to_string(&path).unwrap();
        match inspect(&text) {
            Err(e) => println!("{path}\terror\t{e}"),
            Ok(i) => {
                let c = i.counts;
                let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
                for f in &i.faces {
                    *kinds.entry(f.kind.name()).or_default() += 1;
                }
                let kinds: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} {n}")).collect();
                let volume = i.volume.map_or_else(
                    || format!("unmeasured: {}", i.unmeasured.unwrap_or_default()),
                    |v| format!("{v:.4}"),
                );
                let bounds = i.bounds.map_or_else(
                    || "-".to_owned(),
                    |b| {
                        b.iter()
                            .map(|x| format!("{x:.4}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    },
                );
                println!(
                    "{path}\t{} {} {} {} {} {} {:?}\t{}\t{volume}\t{bounds}\tseams {}",
                    c.vertices,
                    c.edges,
                    c.faces,
                    c.loops,
                    c.shells,
                    c.solids,
                    c.genus,
                    kinds.join(", "),
                    i.seams
                );
            }
        }
    }
}
