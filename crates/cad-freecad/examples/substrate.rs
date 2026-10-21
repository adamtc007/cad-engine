//! The substrate the installed FreeCAD is: its version, revision, OCCT and
//! schema hash, probed once per version and cached. With `--pin`, its live
//! schema is written as the pinned one, `substrate/<version>.json`, for review
//! and commit (a pinned schema changes only by a reviewed diff).
//!
//!     cargo run -p cad-freecad --example substrate [-- --pin]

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

fn main() {
    let pin = std::env::args().any(|a| a == "--pin");
    match cad_freecad::api::substrate(pin) {
        Ok(s) => {
            println!("freecad  {} ({})", s.freecad, s.revision);
            println!("occt     {}", s.occt);
            println!("schema   {}", s.schema);
            match &s.pinned {
                Some(p) => println!("pinned   {}", p.display()),
                None => println!("pinned   none"),
            }
        }
        Err(e) => {
            eprintln!("substrate: {e}");
            std::process::exit(1);
        }
    }
}
