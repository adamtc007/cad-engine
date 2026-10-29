//! A groove whose section ends on a face of the solid it cuts (T7.5 step 5,
//! cad-core-029-R4; the Law 8 row of cad-core-026 finding 2): built, but the
//! kernel's faces there are not byte-stable under 1.1.4 (Appendix A), so the
//! checker says so where it is written (W0006, a warning); a section run past
//! the face is not said.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)] // AGENTS rule 7: test code

use cad_vocab::api::{check::check, lexicon::Lexicon};

/// A 40 × 60 block 40 high, and a Ø20 groove about x through it at z 20 from
/// x `from` to x `to`.
fn grooved(from: &str, to: &str) -> Vec<(&'static str, String)> {
    let src = format!(
        "xy sketch block-outline :at 0 mm\n\
         \x20 0 mm -30 mm at 40 mm 60 mm rect\n\
         end-sketch\n\
         block-outline 40 mm pad :as block\n\
         xy sketch section :at 20 mm\n\
         \x20 {from} 0 mm at {from} 10 mm at line :as mouth\n\
         \x20 {from} 10 mm at {to} 10 mm at line :as wall\n\
         \x20 {to} 10 mm at {to} 0 mm at line :as floor\n\
         \x20 {to} 0 mm at {from} 0 mm at line :as axis\n\
         end-sketch\n\
         section groove :about x :as socket\n"
    );
    let r = check(&src, &Lexicon::base().expect("lexicon"));
    r.problems()
        .iter()
        .map(|p| (p.kind.code(), p.kind.message()))
        .filter(|(c, _)| *c != "C0034")
        .collect()
}

#[test]
fn a_groove_whose_section_ends_on_a_face_is_warned() {
    // through, flush with both faces; blind, its mouth on the face at x 0
    for (from, to, at) in [("0 mm", "40 mm", "x 0 mm"), ("0 mm", "20 mm", "x 0 mm")] {
        let said = grooved(from, to);
        assert_eq!(said.len(), 1, "{from}..{to}: {said:?}");
        assert_eq!(said[0].0, "W0006");
        assert!(said[0].1.contains(at), "{}", said[0].1);
    }
    // run 1 mm past each face, or blind from 1 mm outside: nothing said
    for (from, to) in [("-1 mm", "41 mm"), ("-1 mm", "20 mm")] {
        assert!(
            grooved(from, to).is_empty(),
            "{from}..{to}: {:?}",
            grooved(from, to)
        );
    }
}
