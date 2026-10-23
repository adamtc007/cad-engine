//! The libraries a design names (`library "shop.cad"`; T4.3 step 4), read
//! beside it, relative to the file that names them and inside the project,
//! and handed to the checker with the lexicon: its definitions in scope by
//! their names. A file that cannot be read is left out, and the check says
//! the library was not read.

use std::path::Path;

use cad_vocab::api::{Lexicon, Report};

use crate::assembly::outside_the_project;

/// The lexicon with the libraries `first` names read from beside `base`;
/// `None` where it names none, and the lexicon it was checked with serves.
pub(crate) fn with_libraries(first: &Report, base: &Path) -> Option<Lexicon> {
    if first.libraries().is_empty() {
        return None;
    }
    let mut lexicon = Lexicon::base().ok()?;
    for (file, _) in first.libraries() {
        let path = base.join(file);
        if outside_the_project(base, &path).is_some() {
            continue;
        }
        if let Ok(source) = std::fs::read_to_string(&path) {
            lexicon.add_library(file.clone(), source);
        }
    }
    Some(lexicon)
}
