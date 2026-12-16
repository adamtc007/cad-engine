//! The table of causes against the board (cad-core-100, S2 and S3; receipt
//! cad-core-098, answer 2; the owner's rulings of 2026-12-16 20:11 and the
//! rulings on cad-core-099): for every pairing the board has, what the table
//! leaves is the joint the board reads, but for the two pairings ruled
//! otherwise, a taper driven home and a bolted joint, which are named. The
//! board's reading is not changed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)] // AGENTS rule 7: test code

use cad_board::api::assembly::{InterfaceKind, MateFreedoms, Mating, Motion};
use cad_board::api::ledger::MateKind;

/// Every pairing, each once, the board's before this row or one of the
/// seven kinds passed (S3): the match has no wildcard, so a pairing added
/// is a pairing listed, and said which.
fn all() -> Vec<(Mating, bool)> {
    use Mating::*;
    let all = [
        JournalInBore,
        FaceOnFace,
        BoltCircles,
        BoltPatterns,
        AxisOnAxis,
        Pressed,
        Threaded,
        Tapers,
        Gears,
        Dogs,
        Hinges,
        Slideways,
        Splines,
        Clamps,
        RopeEndOnEye,
        RopeOverSheave,
        RopeOnCleat,
    ];
    all.into_iter()
        .map(|m| {
            let existing = match m {
                JournalInBore | FaceOnFace | BoltCircles | BoltPatterns | AxisOnAxis | Pressed
                | Threaded | Tapers | Gears | Dogs => true,
                Hinges | Slideways | Splines | Clamps | RopeEndOnEye | RopeOverSheave
                | RopeOnCleat => false,
            };
            (m, existing)
        })
        .collect()
}

/// The board's pairings before this row.
fn existing() -> Vec<Mating> {
    all()
        .into_iter()
        .filter(|(_, e)| *e)
        .map(|(m, _)| m)
        .collect()
}

/// The joint of the board's table the movements a row leaves make, where
/// they make one.
fn as_joint(f: &MateFreedoms) -> Option<MateKind> {
    let has = |m: Motion| f.leaves().contains(&m);
    match f.leaves().len() {
        0 => Some(MateKind::Fixed),
        1 if has(Motion::TurnAbout) => Some(MateKind::Revolute),
        1 if has(Motion::SlideAlong) => Some(MateKind::Prismatic),
        1 if has(Motion::Screw) => Some(MateKind::Screw),
        2 if has(Motion::TurnAbout) && has(Motion::SlideAlong) => Some(MateKind::Cylindrical),
        2 if has(Motion::TurnAbout) && has(Motion::SlidesAcross) => Some(MateKind::Planar),
        2 if has(Motion::TurnAbout) && has(Motion::TurnsAcross) => Some(MateKind::Ball),
        _ => None,
    }
}

/// How many of the six freedoms a row leaves.
fn count(f: &MateFreedoms) -> usize {
    f.leaves()
        .iter()
        .map(|m| match m {
            Motion::TurnsAcross | Motion::SlidesAcross => 2,
            Motion::TurnAbout | Motion::SlideAlong | Motion::Screw => 1,
        })
        .sum()
}

/// S2: the table equals the board for every existing pair but the two
/// ruled, and the two are named: a taper driven home (the board reads it
/// revolute) and a bolted joint (the board reads the holes alone,
/// prismatic). A mesh, gears or dogs, the board reads as no freedom removed
/// and the turns tied, its `joint()` never read for one (its own word): the
/// table reads it the same, all six left and the tie said.
#[test]
fn the_table_is_the_board_but_for_the_two_ruled() {
    let mut differ: Vec<&str> = Vec::new();
    for m in existing() {
        let f = m.freedoms();
        match m {
            Mating::Tapers | Mating::BoltCircles | Mating::BoltPatterns => {
                assert_ne!(as_joint(&f), Some(m.joint()), "{}", m.name());
                assert_eq!(as_joint(&f), Some(MateKind::Fixed), "{}", m.name());
                assert!(f.ruled().is_some(), "{} names its ruling", m.name());
                differ.push(m.name());
            }
            Mating::Gears | Mating::Dogs => {
                assert_eq!(count(&f), 6, "{}: a mesh removes no freedom", m.name());
                assert!(f.tie().is_some(), "{}: it ties the turns", m.name());
                assert!(f.ruled().is_none(), "{}", m.name());
            }
            Mating::JournalInBore
            | Mating::FaceOnFace
            | Mating::AxisOnAxis
            | Mating::Pressed
            | Mating::Threaded => {
                assert_eq!(as_joint(&f), Some(m.joint()), "{}", m.name());
                assert!(f.ruled().is_none(), "{}", m.name());
                assert!(f.counted(), "{}", m.name());
            }
            Mating::Hinges
            | Mating::Slideways
            | Mating::Splines
            | Mating::Clamps
            | Mating::RopeEndOnEye
            | Mating::RopeOverSheave
            | Mating::RopeOnCleat => panic!("{} is S3's, not the board's before", m.name()),
        }
    }
    assert_eq!(
        differ,
        [
            "bolt-circle-on-bolt-circle",
            "bolt-pattern-on-bolt-pattern",
            "taper-in-taper"
        ]
    );
}

/// What a face holds one way, and a taper's seat, are said beside.
#[test]
fn one_way_holds_are_said() {
    assert!(Mating::FaceOnFace.freedoms().one_way().is_some());
    assert!(Mating::Tapers.freedoms().one_way().is_some());
    assert!(Mating::JournalInBore.freedoms().one_way().is_none());
}

/// S3: the seven kinds the owner passed provisionally (20:11), as interface
/// kinds and pairings: each kind read by its name, each pair made either
/// way round, and each row's reading what the table of 098 says.
#[test]
fn the_seven_kinds_are_rows_of_the_table() {
    let pairs = [
        ("hinge", "hinge", Mating::Hinges),
        ("slideway", "slideway", Mating::Slideways),
        ("spline", "spline", Mating::Splines),
        ("clamp", "clamp", Mating::Clamps),
        ("rope-end", "eye", Mating::RopeEndOnEye),
        ("rope", "sheave", Mating::RopeOverSheave),
        ("rope", "cleat", Mating::RopeOnCleat),
    ];
    for (a, b, m) in pairs {
        let (x, y) = (
            InterfaceKind::parse(a).expect(a),
            InterfaceKind::parse(b).expect(b),
        );
        assert_eq!(x.mates_with(y), Some(m), "{a} with {b}");
        assert_eq!(y.mates_with(x), Some(m), "{b} with {a}");
    }
    let new: Vec<Mating> = all()
        .into_iter()
        .filter(|(_, e)| !*e)
        .map(|(m, _)| m)
        .collect();
    assert_eq!(new.len(), 7);
    let reads = |m: Mating| as_joint(&m.freedoms());
    assert_eq!(reads(Mating::Hinges), Some(MateKind::Revolute));
    assert_eq!(reads(Mating::Slideways), Some(MateKind::Prismatic));
    assert_eq!(reads(Mating::Splines), Some(MateKind::Prismatic));
    assert_eq!(reads(Mating::Clamps), Some(MateKind::Fixed));
    assert!(Mating::Clamps.freedoms().ruled().is_some());
    assert_eq!(reads(Mating::RopeEndOnEye), Some(MateKind::Ball));
    // a rope pulls one way: not counted by rank, its reach a limit's
    for m in [Mating::RopeOverSheave, Mating::RopeOnCleat] {
        assert!(!m.freedoms().counted(), "{}", m.name());
        assert!(m.freedoms().one_way().is_some(), "{}", m.name());
    }
    // where the table counts a new row, the board's reading is the same
    for m in new.into_iter().filter(|m| m.freedoms().counted()) {
        assert_eq!(reads(m), Some(m.joint()), "{}", m.name());
    }
}
