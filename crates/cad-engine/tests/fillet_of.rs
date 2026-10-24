//! A dress-up's faces by provenance (T4.2 step 2; V&S Selection, the
//! provenance table: "a dress-up's face is `fillet-of <edge>`"): the faces a
//! fillet or a chamfer made, by the kernel's tag on each and the geometry
//! agreeing, carried to the finished piece.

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

use cad_board::api::{
    core::Ops,
    select::{RefId, Resolution},
    shape::Surface,
};
use cad_engine::api::{build::build_file, outcome::Status};
use std::path::Path;

/// The housing's four corners rounded: four cylinders of R5, each a face
/// the fillet made; the bore's lead-in: one cone. Where no fillet or
/// chamfer stands, `fillet-of` is illegal.
#[test]
fn the_faces_a_fillet_and_a_chamfer_made() {
    let src = std::fs::read_to_string("../../examples/spindle-housing-dressed.cad").unwrap();
    let src = format!("{src}\ncorners fillet-of\nlead-in fillet-of\n");
    // beside the shop library it reads (`drill-through`)
    let dir = Path::new("target/dressed-out/housing");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::copy("../../examples/shop.cad", dir.join("shop.cad")).unwrap();
    std::fs::write(dir.join("dressed.cad"), src).unwrap();
    let o = build_file(&dir.join("dressed.cad"), &dir.join("out"));
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    let b = o.board();
    let faces = |text: &str| {
        let r = b
            .iter::<RefId>()
            .into_iter()
            .find(|r| b.describe_ref(*r) == text)
            .unwrap_or_else(|| panic!("{text}"));
        match b.resolution(r) {
            Some(Resolution::Resolved(set)) => set.faces().to_vec(),
            other => panic!("{text}: {other:?}"),
        }
    };
    let rounds = faces("corners fillet-of");
    assert_eq!(rounds.len(), 4, "{rounds:?}");
    assert!(rounds.iter().all(
        |f| matches!(f.surface, Surface::Cylinder { radius, .. } if (radius - 5.0).abs() < 1e-6)
    ));
    let bevel = faces("lead-in fillet-of");
    assert!(
        matches!(bevel.as_slice(), [f] if matches!(f.surface, Surface::Cone { .. })),
        "{bevel:?}"
    );
    let refused = cad_vocab::api::check::check(
        "xy sketch s :at 0 mm\n  origin 10 mm 10 mm rect\nend-sketch\ns 5 mm pad :as p\np fillet-of\n",
        &cad_vocab::api::lexicon::Lexicon::base().unwrap(),
    );
    // no fillet or chamfer stands: the word is illegal there
    assert!(
        refused
            .problems()
            .iter()
            .any(|p| p.kind.message().contains("fillet-of") && p.is_error()),
        "{:?}",
        refused.problems()
    );
}
