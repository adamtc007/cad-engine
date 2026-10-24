//! What "the same document" means (V&S, Substrate change detection): a
//! .FCStd's entries compared one by one, with what FreeCAD makes up afresh on
//! every run taken out: the library's normaliser (`normalised_document`),
//! shared by the conformance runner, `cad-mcp demo` and the drawings'
//! byte-stability tests.

use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn normalised(fcstd: &Path) -> BTreeMap<String, String> {
    cad_engine::api::conformance::normalised_document(fcstd)
        .unwrap_or_else(|e| panic!("{}: {e}", fcstd.display()))
}
