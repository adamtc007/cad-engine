//! A "may cross" is NeedsRehearsal, never a refusal (cad-asm-007 ruling 7):
//! the made base plate of the T3 exit with its seats sketched on its top
//! face, each after the cut before it, waits for the kernel round by round
//! and builds.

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

use cad_engine::api::{
    build::build,
    outcome::{Source, Status},
};
use std::path::Path;

const SEATS: usize = 10;

/// A deck 220 mm a seat; at each seat four Ø8 holes, sketched on the deck.
fn plate() -> String {
    let mut s = format!(
        "xy sketch outline :at 0 mm\n  origin {} mm 220 mm rect\nend-sketch\noutline 20 mm pad :as plate\n",
        220 * SEATS
    );
    for k in 0..SEATS {
        s.push_str(&format!(
            "plate top-of sketch holes-{k} :from lower-left :at 0 mm\n"
        ));
        for (dx, dy) in [(20, 15), (100, 15), (20, 65), (100, 65)] {
            s.push_str(&format!(
                "  {} mm {} mm at Ø8 mm circle\n",
                20 + 220 * k + dx,
                20 + dy
            ));
        }
        s.push_str(&format!(
            "end-sketch\nholes-{k} through pocket :as bolted-{k}\n"
        ));
    }
    s.push_str("plate top-of expose :kind face :as deck\n");
    for k in 0..SEATS {
        s.push_str(&format!(
            "bolted-{k} walls-of expose :kind bolt-pattern :nominal Ø8 mm :count 4 off :across 80 mm :by 50 mm :as seat-{k}\n"
        ));
    }
    s
}

#[test]
fn a_plate_with_its_seats_sketched_on_its_face_builds() {
    let o = build(&plate(), Path::new("target/liveness-out/face-plate"));
    assert_eq!(o.status(), Status::Built, "{:?}", o.failures());
    // each seat's sketch waited for the cut before it: a round each
    assert!(o.rounds() > SEATS, "{} rounds", o.rounds());
    // once the kernel has said where each face is, the board predicts each
    // pocket on it (its footprint is placed): no prediction was given up
    assert_eq!(o.features().len(), SEATS + 1);
    assert!(
        o.features().iter().all(|f| f.source == Source::Predicted),
        "{:?}",
        o.features()
    );
    assert_eq!(o.unpredicted(), 0);
    assert!(o.failures().is_empty());
    let exposed: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    for k in 0..SEATS {
        assert!(
            exposed.contains(&format!("seat-{k}").as_str()),
            "{exposed:?}"
        );
    }
}
