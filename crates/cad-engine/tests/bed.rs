//! The lathe's bed (T4.5 step 3), examples/bed.cad: a cast bed section 600
//! long on two feet, a rail along each side whose top is a way, the track
//! between them, the headstock's seat at the left end with four tapped
//! holes (the shop's `blind-bore`); every interface resolved, the two ways
//! one plane (the datum the sub-assemblies mate to), the volume the hand
//! value, and the drawing's dimensions the board's numbers read back.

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

use cad_board::api::{InterfaceId, Ops, Resolution, Surface};
use cad_engine::api::{Failure, Status, build_file};
use std::path::{Path, PathBuf};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

#[test]
fn the_bed_offers_its_ways_seat_track_and_feet_and_is_drawn() {
    let out = Path::new("target/bed-out");
    let o = build_file(&examples().join("bed.cad"), out);
    assert_eq!(
        o.status(),
        Status::Built,
        "{:?} {:?}",
        o.failures(),
        o.problems()
    );
    // the base, the rails, the feet and the seat, less four Ø10.2 holes 30 deep
    let want = 600.0 * 240.0 * 80.0
        + 2.0 * 600.0 * 60.0 * 30.0
        + 2.0 * 100.0 * 240.0 * 30.0
        + 220.0 * 240.0 * 20.0
        - 4.0 * std::f64::consts::PI * 5.1_f64.powi(2) * 30.0;
    let k = o.kernel().unwrap();
    assert!((k.volume - want).abs() < 1e-3, "{} {want}", k.volume);
    assert_eq!(k.bbox, [600.0, 240.0, 160.0]);
    // what it offers, each resolved and checked
    let names: Vec<&str> = o.interfaces().iter().map(|i| i.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "front-way",
            "rear-way",
            "track",
            "seat",
            "seat-bolts",
            "feet"
        ]
    );
    assert!(
        o.interfaces().iter().all(|i| i.resolved),
        "{:?}",
        o.interfaces()
    );
    assert_eq!(o.liveness().lost, 0);
    assert_eq!(o.liveness().ambiguous, 0);
    // the two ways are one plane, 140 up, facing up: the datum
    let b = o.board();
    for way in ["front-way", "rear-way"] {
        let id = b
            .iter::<InterfaceId>()
            .into_iter()
            .find(|i| b.get(*i).is_some_and(|x| x.name() == way))
            .unwrap();
        match b.resolution(id) {
            Some(Resolution::Resolved(set)) => match set.faces() {
                [f] => assert!(
                    matches!(f.surface, Surface::Plane { normal, offset }
                        if (normal[2] - 1.0).abs() < 1e-9 && (offset - 140.0).abs() < 1e-6),
                    "{way}: {f:?}"
                ),
                other => panic!("{way}: {other:?}"),
            },
            other => panic!("{way}: {other:?}"),
        }
    }
    // the drawing office's dimensions, each read back as the board says
    let want = [
        ("overall-length", 600.0),
        ("overall-width", 240.0),
        ("overall-height", 160.0),
        ("seat-length", 220.0),
        ("seat-bolts-across", 180.0),
        ("seat-bolts-by", 136.0),
        ("way-width", 60.0),
        ("track-width", 120.0),
    ];
    assert_eq!(o.dimensions().len(), want.len());
    for (name, v) in want {
        let d = o.dimensions().iter().find(|d| d.name == name).unwrap();
        assert_eq!((d.predicted, d.measured), (Some(v), Some(v)), "{d:?}");
    }
    assert!(out.join("bed.dxf").is_file());
}

/// T4.6 step 0 (OQ5): why the overall height, drawn elsewhere, read 200 or
/// 412 against the board's 160. The board draws a dimension between two
/// lines at each line's own end on the side it is drawn (ruling 2 on
/// cad-ref-005), and a true DistanceY in TechDraw is the 3D length between
/// its references, not their distance up the view (Appendix A, proposed).
/// So the reading is the length between the two ends the board chose:
/// on the front view's right, the seat's top ends at 220 along the bed and
/// the left foot's bottom at 100, 120 apart across the view; in the right
/// view, the seat's end and the right foot's are 380 apart along the line
/// of sight. Each is refused, the board's number standing.
#[test]
fn a_height_between_lines_that_end_apart_reads_their_length_and_is_refused() {
    let src = std::fs::read_to_string(examples().join("bed.cad")).unwrap();
    let line = "left-foot bottom-of seat-block top-of union bed-views front-of dimension :kind distance-y :offset -72 mm 0 mm :as overall-height";
    assert!(src.contains(line));
    for (case, moved, apart) in [
        (
            "front-right",
            "left-foot bottom-of seat-block top-of union bed-views front-of dimension :kind distance-y :on right :offset 72 mm 0 mm :as overall-height",
            220.0 - 100.0,
        ),
        (
            "right-view",
            "right-foot bottom-of seat-block top-of union bed-views right-of dimension :kind distance-y :offset 40 mm 0 mm :as overall-height",
            600.0 - 220.0,
        ),
    ] {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bed-height-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::copy(examples().join("shop.cad"), dir.join("shop.cad")).unwrap();
        std::fs::write(dir.join("bed.cad"), src.replace(line, moved)).unwrap();
        let o = build_file(&dir.join("bed.cad"), &dir.join("out"));
        assert_eq!(o.status(), Status::Failed, "{case}");
        let d = o
            .dimensions()
            .iter()
            .find(|d| d.name == "overall-height")
            .unwrap();
        assert_eq!(d.predicted, Some(160.0), "{case}: {d:?}");
        assert!(
            d.refs.iter().all(|r| r.starts_with("Vertex")),
            "{case}: {d:?}"
        );
        let [
            Failure::DimensionMismatch {
                predicted,
                reported,
                ..
            },
        ] = o.failures()
        else {
            panic!("{case}: {:?}", o.failures());
        };
        assert_eq!(*predicted, 160.0, "{case}");
        let length = f64::hypot(apart, 160.0);
        assert!(
            (reported - length).abs() < 1e-6,
            "{case}: {reported} {length}"
        );
    }
}
