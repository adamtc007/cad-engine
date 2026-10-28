//! Solid operations (T4.3 step 2; V&S Lexicon model, solid ops): `fuse`,
//! `cut` and `common` of two solids, each the last made of its body, lowered
//! to Part's own operations on the two features, outside any history; the
//! history going on in a body whose base is what they made. `blank` raises
//! a solid on nothing, a body of its own. The delta is predicted where the
//! two lie apart or one holds the other, or the tool is a prism through or
//! into the base as a pocket would go; the kernel says the rest (Law 14).
//! Faces kept from a solid keep its names (a reference to them carries on);
//! the faces kept of the tool are `a b between`.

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
use cad_engine::api::{
    build::build,
    outcome::{Outcome, Source, Status},
};
use std::path::Path;

fn built(name: &str, src: &str) -> Outcome {
    let o = build(src, &Path::new("target/solid-ops-out").join(name));
    assert_eq!(
        o.status(),
        Status::Built,
        "{name}: {:?} {:?}",
        o.failures(),
        o.problems()
    );
    o
}

fn facts(o: &Outcome, label: &str) -> ((u32, u32, u32, u32, u32, u32), u32, Source) {
    let f = o
        .features()
        .iter()
        .find(|f| f.label == label)
        .unwrap_or_else(|| panic!("{label}"));
    let e = f.facts.euler;
    (
        (e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus),
        f.facts.solids,
        f.source,
    )
}

const HOUSING: &str = "\
xy sketch outline :at 0 mm
  origin 100 mm 60 mm rect
end-sketch
outline 20 mm pad :as housing
";

/// The boss stands on the housing's top: the two meet, so the fuse is the
/// kernel's to count; the dowel goes through the housing clear of the boss,
/// a prism through the base's pad, so the cut is the through cut of its
/// circle, predicted; the history goes on from the cut, a bore through the
/// housing clear of both, predicted; the dowel's wall is `bossed dowel
/// between`, and the housing's top carries on to the finished piece.
#[test]
fn a_boss_fused_on_and_a_dowel_cut_through() {
    let src = format!(
        "{HOUSING}\
xy sketch boss-end :at 20 mm
  50 mm 30 mm at Ø20 mm circle
end-sketch
boss-end 15 mm blank :as boss
housing boss fuse :as bossed
xy sketch pin-end :at -5 mm
  20 mm 20 mm at Ø8 mm circle
end-sketch
pin-end 30 mm blank :as dowel
bossed dowel cut :as doweled
xy sketch bore :at 20 mm
  80 mm 30 mm at Ø10 mm circle
end-sketch
bore through pocket :as bored
bossed dowel between
housing bottom-of
"
    );
    let o = built("boss-dowel", &src);
    assert_eq!(facts(&o, "housing").0, (8, 12, 6, 6, 1, 0));
    assert_eq!(
        facts(&o, "boss"),
        ((2, 3, 3, 3, 1, 0), 1, Source::Predicted)
    );
    // the boss on the top: a face fewer (its foot), a loop more (the top's hole)
    let (bossed, solids, source) = facts(&o, "bossed");
    assert_eq!(
        (bossed, solids, source),
        ((10, 15, 8, 9, 1, 0), 1, Source::Settled)
    );
    assert_eq!(
        facts(&o, "doweled"),
        ((12, 18, 9, 12, 1, 1), 1, Source::Predicted)
    );
    assert_eq!(
        facts(&o, "bored"),
        ((14, 21, 10, 15, 1, 2), 1, Source::Predicted)
    );
    let b = o.board();
    let refs: Vec<RefId> = b.iter::<RefId>();
    let wall = match b.resolution(refs[0]) {
        Some(Resolution::Resolved(set)) => set.faces().to_vec(),
        other => panic!("{}: {other:?}", b.describe_ref(refs[0])),
    };
    assert_eq!(b.describe_ref(refs[0]), "bossed dowel between");
    assert!(
        matches!(wall.as_slice(), [f] if matches!(f.surface, Surface::Cylinder { radius, .. } if (radius - 4.0).abs() < 1e-6)),
        "{wall:?}"
    );
    // a face kept from the housing keeps its name past both booleans
    let bottom = match b.resolution(refs[1]) {
        Some(Resolution::Resolved(set)) => set.faces().to_vec(),
        other => panic!("{}: {other:?}", b.describe_ref(refs[1])),
    };
    assert!(
        matches!(bottom.as_slice(), [f] if matches!(f.surface, Surface::Plane { normal, .. } if (normal[2] + 1.0).abs() < 1e-9)),
        "{bottom:?}"
    );
    assert_eq!(
        o.liveness()
            .needs_rehearsal
            .iter()
            .map(|(s, _)| s.as_str())
            .collect::<Vec<_>>(),
        ["bossed"]
    );
}

/// Apart, a fuse is both (two solids, read back as two); a common with a
/// block strictly inside is the block; a cut of it leaves a void (a second
/// shell); each predicted and the kernel agreeing.
#[test]
fn apart_and_inside_are_predicted() {
    let far = format!(
        "{HOUSING}\
xy sketch far-end :at 0 mm
  200 mm 0 mm at 10 mm 10 mm rect
end-sketch
far-end 10 mm blank :as far
housing far fuse :as pair
"
    );
    let o = built("apart", &far);
    assert_eq!(
        facts(&o, "pair"),
        ((16, 24, 12, 12, 2, 0), 2, Source::Predicted)
    );
    let inner = |op: &str| {
        format!(
            "{HOUSING}\
xy sketch inner-end :at 5 mm
  40 mm 20 mm at 10 mm 10 mm rect
end-sketch
inner-end 5 mm blank :as inner
housing inner {op} :as made
"
        )
    };
    let o = built("common-inside", &inner("common"));
    assert_eq!(
        facts(&o, "made"),
        ((8, 12, 6, 6, 1, 0), 1, Source::Predicted)
    );
    let o = built("cut-inside", &inner("cut"));
    assert_eq!(
        facts(&o, "made"),
        ((16, 24, 12, 12, 2, 0), 1, Source::Predicted)
    );
}

/// What would leave nothing is refused at check, and a boolean takes each
/// solid as its body ends.
#[test]
fn what_leaves_nothing_is_refused() {
    let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
    let refused = |src: &str, why: &str| {
        let r = cad_vocab::api::check::check(src, &lexicon);
        assert!(
            r.problems()
                .iter()
                .any(|p| p.kind.code() == "C0081" && p.kind.message().contains(why)),
            "{why}: {:?}",
            r.problems()
        );
    };
    let far = format!(
        "{HOUSING}\
xy sketch far-end :at 0 mm
  200 mm 0 mm at 10 mm 10 mm rect
end-sketch
far-end 10 mm blank :as far
housing far common :as nothing
"
    );
    refused(&far, "nothing in common");
    let around = format!(
        "{HOUSING}\
xy sketch big :at -10 mm
  -10 mm -10 mm at 120 mm 80 mm rect
end-sketch
big 40 mm blank :as block
housing block cut :as nothing
"
    );
    refused(&around, "nothing is left");
    // the hole from the housing's top: from its underside it would cut
    // nothing, refused before this (cad-core-023 P2, C0090)
    let not_last = format!(
        "{HOUSING}\
xy sketch hole :at 20 mm
  50 mm 30 mm at Ø10 mm circle
end-sketch
hole through pocket :as holed
xy sketch far-end :at 0 mm
  200 mm 0 mm at 10 mm 10 mm rect
end-sketch
far-end 10 mm blank :as far
housing far fuse :as pair
"
    );
    refused(&not_last, "not the last made of its body");
}
