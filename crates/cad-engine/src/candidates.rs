//! Candidates on a picture (V&S Selection, layer 3; T4.2 step 3): a
//! reference still Ambiguous when the kernel has said what the shape is
//! returns its candidates, each lettered (A, B, C …), with where it is in
//! every view drawn, so `render` can balloon it, and the selectors that
//! would have picked it uniquely, so the answer is written back into the
//! source as a selector, never as a pick.

use cad_board::api::{
    board::Board,
    core::Ops,
    drawing::{ViewGeometry, ViewId},
    select::{ElementSet, RefId, Resolution, picks},
    shape::{Curve, Topology, Vec3},
};
use std::collections::BTreeMap;

/// One candidate of an Ambiguous reference: its letter, the reference as
/// it reads, the kernel's names for what it is, the selectors that pick it
/// alone, and where it is in each view drawn (the view's own coordinates,
/// about the centre the kernel drew it about, unscaled).
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    letter: String,
    reference: String,
    elements: Vec<String>,
    picks: Vec<String>,
    marks: Vec<(String, [f64; 2])>,
}

impl Candidate {
    /// Its letter: A, B, C … across the design's ambiguous references.
    pub fn letter(&self) -> &str {
        &self.letter
    }

    /// The reference it is a candidate of, as the source reads.
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// What it is, by the kernel's names, in the shape it was found in.
    pub fn elements(&self) -> &[String] {
        &self.elements
    }

    /// The selectors that pick it alone, as source text to write back.
    pub fn picks(&self) -> &[String] {
        &self.picks
    }

    /// Where it is in the view of that label, if the view was drawn.
    pub fn mark(&self, view: &str) -> Option<[f64; 2]> {
        self.marks.iter().find(|(v, _)| v == view).map(|(_, p)| *p)
    }
}

/// The letter of the `n`th candidate: A … Z, then A2 … Z2, and so on.
fn letter(n: usize) -> String {
    let alphabet: Vec<char> = ('A'..='Z').collect();
    let at = alphabet
        .get(n.checked_rem(26).unwrap_or(0))
        .copied()
        .unwrap_or('A');
    match n.checked_div(26).unwrap_or(0) {
        0 => at.to_string(),
        round => format!("{at}{}", round.saturating_add(1)),
    }
}

/// Where a set is: the mean of its faces' centres, or of its edges' middles.
fn centre(set: &ElementSet) -> Option<Vec3> {
    let points: Vec<Vec3> = if set.faces().is_empty() {
        set.edges()
            .iter()
            .filter_map(|e| match e.curve {
                Curve::Line { from, to } => Some([
                    (from[0] + to[0]) / 2.0,
                    (from[1] + to[1]) / 2.0,
                    (from[2] + to[2]) / 2.0,
                ]),
                Curve::Circle { centre, .. } => Some(centre),
                Curve::Other => None,
            })
            .collect()
    } else {
        set.faces().iter().map(|f| f.centre).collect()
    };
    let n = u32::try_from(points.len()).ok().filter(|n| *n > 0)?;
    let k = f64::from(n);
    let sum = points
        .iter()
        .fold([0.0; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]);
    Some([sum[0] / k, sum[1] / k, sum[2] / k])
}

/// Every candidate of every reference the board holds Ambiguous, in the
/// order the references were made, with its picks against `topology` and
/// its place in each of `views` (the views the kernel drew, by label).
pub(crate) fn candidates(
    board: &Board,
    topology: &Topology,
    views: &BTreeMap<String, ViewGeometry>,
) -> Vec<Candidate> {
    let mut out = Vec::new();
    for r in board.iter::<RefId>() {
        let Some(Resolution::Ambiguous(found)) = board.resolution(r) else {
            continue;
        };
        let picked = picks(board, r, topology);
        for (k, set) in found.as_slice().iter().enumerate() {
            let marks = centre(set)
                .map(|at| {
                    board
                        .iter::<ViewId>()
                        .into_iter()
                        .filter_map(|v| board.get(v))
                        .filter_map(|v| {
                            let g = views.get(v.name())?;
                            let (x, y, c) = (v.x_direction(), v.y_direction(), g.centre());
                            let d = [at[0] - c[0], at[1] - c[1], at[2] - c[2]];
                            let dot = |a: Vec3| d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
                            Some((v.name().to_owned(), [dot(x), dot(y)]))
                        })
                        .collect()
                })
                .unwrap_or_default();
            out.push(Candidate {
                letter: letter(out.len()),
                reference: board.describe_ref(r),
                elements: set.names().iter().map(|n| n.as_str().to_owned()).collect(),
                picks: picked
                    .iter()
                    .filter(|(i, _)| *i == k)
                    .map(|(_, t)| t.clone())
                    .collect(),
                marks,
            });
        }
    }
    out
}
