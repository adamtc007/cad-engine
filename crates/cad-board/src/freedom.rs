//! What a pairing leaves free: the table of causes (row T9.6, cad-core-100;
//! receipt cad-core-098, answer 2, with the owner's rulings of 2026-12-16
//! 20:11). For each way two interfaces meet, the movements it leaves between
//! the two parts, in the interface's own frame: its axis (`:about`, or the
//! normal of the face it sits on), and the directions square to it. What it
//! holds one way only, what it ties, and where its reading is the table's
//! ruling and not the parts' geometry, are said beside.
//!
//! Read once by the brief's derivation, as `mates_with` is (rule 16: the
//! kinds and the table are the board's). The board's own reading of a
//! pairing, `Mating::joint`, is not changed (rulings on cad-core-099): the
//! table reads two pairings otherwise, as ruled, a taper driven home and a
//! bolted joint, and names them (`ruled`).

use crate::mate::Mating;

/// One movement a pairing leaves between its two parts, in the frame of
/// the interface: its axis, through its point, and the plane square to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// The turn about the axis.
    TurnAbout,
    /// The slide along the axis.
    SlideAlong,
    /// The two turns about directions square to the axis, through its
    /// point.
    TurnsAcross,
    /// The two slides square to the axis: a face's plane.
    SlidesAcross,
    /// The turn about the axis and the slide along it as one, by the lead.
    Screw,
}

/// A pairing's reading by the table of causes: the movements it leaves, and
/// what is said beside them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MateFreedoms {
    leaves: &'static [Motion],
    one_way: Option<&'static str>,
    tie: Option<&'static str>,
    ruled: Option<&'static str>,
    counted: bool,
}

impl MateFreedoms {
    /// The movements it leaves; none where it holds the two parts as one.
    pub fn leaves(&self) -> &'static [Motion] {
        self.leaves
    }

    /// What it holds one way only, where it does (a face holds two parts
    /// apart, not together).
    pub fn one_way(&self) -> Option<&'static str> {
        self.one_way
    }

    /// What it ties, where it does: two movements made one (a gear's two
    /// turns, a dog's).
    pub fn tie(&self) -> Option<&'static str> {
        self.tie
    }

    /// Where its reading is the table's, ruled, and not what the parts'
    /// geometry gives: why.
    pub fn ruled(&self) -> Option<&'static str> {
        self.ruled
    }

    /// Whether rank and intersection count it: a rope pulls one way and is
    /// not a joint of the six freedoms; its reach is a limit's.
    pub fn counted(&self) -> bool {
        self.counted
    }
}

const ALL_SIX: &[Motion] = &[
    Motion::TurnAbout,
    Motion::SlideAlong,
    Motion::TurnsAcross,
    Motion::SlidesAcross,
];

const fn row(leaves: &'static [Motion]) -> MateFreedoms {
    MateFreedoms {
        leaves,
        one_way: None,
        tie: None,
        ruled: None,
        counted: true,
    }
}

impl Mating {
    /// What it leaves between its two parts, by the table of causes
    /// (cad-core-100; receipt cad-core-098, answer 2; the owner, 20:11).
    pub fn freedoms(self) -> MateFreedoms {
        match self {
            Mating::JournalInBore | Mating::AxisOnAxis => {
                row(&[Motion::TurnAbout, Motion::SlideAlong])
            }
            Mating::Pressed => row(&[]),
            Mating::Threaded => row(&[Motion::Screw]),
            Mating::FaceOnFace => MateFreedoms {
                one_way: Some("the push into the face: it holds them apart, not together"),
                ..row(&[Motion::SlidesAcross, Motion::TurnAbout])
            },
            // made up with a face on a face: rigid (the owner, 20:11);
            // the board reads the holes alone, the slide along the bolts
            Mating::BoltCircles | Mating::BoltPatterns => MateFreedoms {
                ruled: Some("a bolted joint, made up with a face on a face, is rigid"),
                ..row(&[])
            },
            // driven home: fixed, held one way along its axis (the owner,
            // 20:11); the board reads it revolute
            Mating::Tapers => MateFreedoms {
                one_way: Some("the seat along the axis"),
                ruled: Some("a taper driven home is fixed, held one way along its axis"),
                ..row(&[])
            },
            // a mesh removes no freedom and ties the turns, as the board
            // reads it
            Mating::Gears => MateFreedoms {
                tie: Some("the two turns, by the teeth, reversed"),
                ..row(ALL_SIX)
            },
            Mating::Dogs => MateFreedoms {
                one_way: Some("the dogs part by sliding apart"),
                tie: Some("the two turns, one to one, the same sense"),
                ..row(ALL_SIX)
            },
            // the seven kinds, passed provisionally (the owner, 20:11)
            Mating::Hinges => row(&[Motion::TurnAbout]),
            Mating::Slideways | Mating::Splines => row(&[Motion::SlideAlong]),
            Mating::Clamps => MateFreedoms {
                ruled: Some("a clamp engaged holds where it is set"),
                ..row(&[])
            },
            Mating::RopeEndOnEye => row(&[Motion::TurnAbout, Motion::TurnsAcross]),
            Mating::RopeOverSheave => MateFreedoms {
                one_way: Some("the rope bears inward only"),
                tie: Some("the run in and the run out, equal"),
                counted: false,
                ..row(&[Motion::SlideAlong])
            },
            Mating::RopeOnCleat => MateFreedoms {
                one_way: Some("a rope pulls, it does not push"),
                counted: false,
                ..row(&[])
            },
        }
    }
}
