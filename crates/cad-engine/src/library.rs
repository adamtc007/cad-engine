//! The files a design reads beside it (T4.3): the libraries it names
//! (`library "shop.cad"`, step 4), their definitions in scope by their
//! names, and the files it imports (`import "cap.step"`, step 5), each by
//! where it was read from and the content hash of what was read; relative
//! to the file that names them and inside the project, and handed to the
//! checker with the lexicon. A file that cannot be read is left out, and
//! the check says it was not read.

use std::path::Path;

use cad_board::api::core::Hash;
use cad_vocab::api::{check::Report, lexicon::Lexicon};

use crate::assembly::outside_the_project;

/// The lexicon with the libraries and imports `first` names read from
/// beside `base`; `None` where it names none, and the lexicon it was
/// checked with serves.
pub(crate) fn with_libraries(first: &Report, base: &Path) -> Option<Lexicon> {
    if first.libraries().is_empty() && first.imports().is_empty() {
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
    for file in first.imports() {
        let path = base.join(file);
        if outside_the_project(base, &path).is_some() {
            continue;
        }
        if let (Ok(bytes), Ok(at)) = (std::fs::read(&path), std::fs::canonicalize(&path)) {
            if let Ok(solids) = std::str::from_utf8(&bytes)
                .map_err(|e| e.to_string())
                .and_then(|t| cad_inspect::api::inspect_solids(t).map_err(|e| e.to_string()))
            {
                // each body's hash, which an `import :hash` pin is held against (T7.5)
                lexicon.add_import_hashes(
                    file.clone(),
                    solids
                        .iter()
                        .map(|(n, f)| (n.clone(), f.hash.clone()))
                        .collect(),
                );
                // a file of several bodies names each (T6.6): `:as` picks one
                if solids.len() > 1 {
                    lexicon.add_import_bodies(
                        file.clone(),
                        solids.into_iter().map(|(n, _)| n).collect(),
                    );
                }
            }
            lexicon.add_import(file.clone(), at.to_string_lossy(), Hash::of(&bytes));
        }
    }
    Some(lexicon)
}
