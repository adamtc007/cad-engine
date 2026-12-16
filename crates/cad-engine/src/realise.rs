//! The engine's oracle (cad-core-001 ruling 1): a round's call to the kernel
//! is `Oracle::realise` on the board, its domain input the round's lowered
//! body and the board label each of its features was lowered from. What it
//! returns is a fact per feature the kernel built, typed by the board's own
//! constructor (`Board::built_fact`); the kernel's report it read them from
//! is kept for the rest of the round (the shapes, the views, the validity it
//! asks again where the tip is not valid).

use std::path::Path;

use cad_board::api::{
    board::{Board, Cad, Facts, NodeKind},
    core::{Cursor, Key, Oracle, Order, Realised, Schema, Validity},
    ledger::Euler,
};
use cad_document::api::kernel::{Report as KernelReport, RunError, counts};
use cad_document::api::part::Body;

use cad_document::api::kernel::Kernel;

/// What a round hands the oracle beside the board: the body lowered from
/// the board's history up to the round's cut, and the label of each of its
/// features in order.
pub(crate) struct Round<'a> {
    pub(crate) body: &'a Body,
    pub(crate) labels: &'a [&'a str],
}

/// The kernel as the board's oracle: each realise one run of the body into
/// `out_dir`, through the build's counted kernel.
pub(crate) struct Kernelled<'a> {
    kernel: &'a dyn Kernel,
    out_dir: &'a Path,
    report: Option<KernelReport>,
}

impl<'a> Kernelled<'a> {
    pub(crate) fn new(kernel: &'a dyn Kernel, out_dir: &'a Path) -> Kernelled<'a> {
        Kernelled {
            kernel,
            out_dir,
            report: None,
        }
    }

    /// The report the last realise read its facts from.
    pub(crate) fn take_report(&mut self) -> Option<KernelReport> {
        self.report.take()
    }
}

/// The STEP the kernel exported as the board's oracle, the realised tier's
/// second source (V&S "Snapshot and intent"; T5.2 step 4): each realise is
/// the same run as `Kernelled`'s, but its facts are read by cad-inspect
/// from the STEP file the run wrote, never from the report: one solid a
/// step, each named by its feature (cad-core-010 ruling 1). What is not in a
/// STEP file is not taken from it: validity stays the kernel's, and the
/// shapes references resolve on and the views are the report's still.
pub(crate) struct Stepped<'r, 'a> {
    inner: &'r mut Kernelled<'a>,
}

impl<'r, 'a> Stepped<'r, 'a> {
    pub(crate) fn new(inner: &'r mut Kernelled<'a>) -> Stepped<'r, 'a> {
        Stepped { inner }
    }
}

/// A STEP file's counts of one solid as the board's facts, where they balance.
fn solid_facts(i: &cad_inspect::api::InspectFacts) -> Result<Facts, String> {
    let c = i.counts;
    Ok(Facts {
        solids: c.solids,
        euler: Euler {
            vertices: c.vertices,
            edges: c.edges,
            faces: c.faces,
            loops: c.loops,
            shells: c.shells,
            genus: c.genus.ok_or("its counts do not balance to a genus")?,
        },
    })
}

/// A STEP file's solids, each by its name, as the board's facts: a solid
/// whose counts do not balance has none.
pub(crate) fn stepped(text: &str) -> Result<Vec<(String, Option<Facts>)>, String> {
    let each = cad_inspect::api::inspect_solids(text).map_err(|e| e.to_string())?;
    Ok(each
        .iter()
        .map(|(name, i)| (name.clone(), solid_facts(i).ok()))
        .collect())
}

impl<'a> Oracle<Cad, Board> for Stepped<'_, 'a> {
    type Input = Round<'a>;
    type Error = RunError;

    /// A STEP file says nothing of validity: only whether the run failed.
    fn validity(&self) -> Validity {
        Validity::RegenerationOnly
    }

    /// The body run, and a fact for each feature on the board up to `upto`
    /// read from the solid the STEP the run wrote (`<body>.step`) names by
    /// its feature; one it holds no solid of, or whose counts do not
    /// balance, is the round's to report.
    fn realise(
        &mut self,
        board: &Board,
        input: &Round<'a>,
        upto: Cursor,
    ) -> Result<Realised<Cad>, RunError> {
        self.inner.realise(board, input, upto)?;
        let path = self.inner.out_dir.join(format!("{}.step", input.body.name));
        let text = std::fs::read_to_string(&path).map_err(RunError::Io)?;
        let solids = stepped(&text).map_err(|why| {
            RunError::Incomplete(format!("the STEP it exported, {}: {why}", path.display()))
        })?;
        Ok(input
            .labels
            .iter()
            .zip(&input.body.features)
            .filter_map(|(label, f)| {
                let id = board.find(label).filter(|id| board.visible(*id, upto))?;
                let facts = solids
                    .iter()
                    .find(|(name, _)| name == f.name())
                    .and_then(|(_, facts)| *facts)?;
                board.built_fact(id, facts).ok()
            })
            .collect())
    }

    fn resolve(&self, _: &Board, _: Key<NodeKind>, _: Cursor) -> Option<<Cad as Schema>::Resolved> {
        None
    }
}

/// A feature's counts as the kernel reported them for its object `name`,
/// where they balance into a genus.
pub(crate) fn reported(report: &KernelReport, name: &str) -> Option<Facts> {
    let c = counts(report, name)?;
    Some(Facts {
        solids: c.solids,
        euler: Euler {
            vertices: c.vertices,
            edges: c.edges,
            faces: c.faces,
            loops: c.wires,
            shells: c.shells,
            genus: c.genus()?,
        },
    })
}

impl<'a> Oracle<Cad, Board> for Kernelled<'a> {
    type Input = Round<'a>;
    type Error = RunError;

    /// OCCT's analyser, behind FreeCAD's `isValid`: the tip's every round, a
    /// step's once per content hash.
    fn validity(&self) -> Validity {
        Validity::Analyzer
    }

    /// The body run, and a fact for each feature on the board up to `upto`
    /// whose counts the kernel reported and that balance; one that does not
    /// is the round's to report (no counts, unbalanced), not a fact.
    fn realise(
        &mut self,
        board: &Board,
        input: &Round<'a>,
        upto: Cursor,
    ) -> Result<Realised<Cad>, RunError> {
        let report = self.kernel.run(input.body, self.out_dir)?;
        let facts = input
            .labels
            .iter()
            .zip(&input.body.features)
            .filter_map(|(label, f)| {
                let id = board.find(label).filter(|id| board.visible(*id, upto))?;
                board.built_fact(id, reported(&report, f.name())?).ok()
            })
            .collect();
        self.report = Some(report);
        Ok(facts)
    }

    /// The kernel resolves nothing by itself: a reference is resolved on the
    /// shapes its report carries, in the round's check.
    fn resolve(&self, _: &Board, _: Key<NodeKind>, _: Cursor) -> Option<<Cad as Schema>::Resolved> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kernel that reports a box's counts for every feature it is given.
    struct Boxes;

    impl Kernel for Boxes {
        fn profile(&self) -> cad_board::api::ledger::KernelProfile {
            cad_board::api::ledger::KernelProfile::Occt
        }

        fn run(&self, body: &Body, _: &Path) -> Result<KernelReport, RunError> {
            let mut r = KernelReport::new();
            for f in &body.features {
                for (k, v) in [
                    ("vertices", 8),
                    ("edges", 12),
                    ("faces", 6),
                    ("wires", 6),
                    ("shells", 1),
                    ("solids", 1),
                ] {
                    r.insert(format!("feature.{}.{k}", f.name()), v.to_string());
                }
            }
            Ok(r)
        }
    }

    /// cad-core-001 ruling 1: the round's kernel call is the board's oracle
    /// realising the lowered body; each feature the kernel built is a fact on
    /// its node, typed by the board's constructor; the report kept.
    #[test]
    fn a_round_realises_its_body_as_a_fact_on_each_feature() {
        let lexicon = cad_vocab::api::lexicon::Lexicon::base().unwrap();
        let r = cad_vocab::api::check::check(
            "xy sketch s :at 0 mm\n  origin 10 mm 10 mm rect\nend-sketch\ns 5 mm pad :as p\n",
            &lexicon,
        );
        let body = cad_lower::api::lower::lower(r.board(), r.program()).unwrap();
        let labels = ["p"];
        let mut oracle = Kernelled::new(&Boxes, Path::new("/tmp"));
        let upto = r.board().cursors().last().unwrap();
        let facts = oracle
            .realise(
                r.board(),
                &Round {
                    body: &body,
                    labels: &labels,
                },
                upto,
            )
            .unwrap();
        let p = r.board().find("p").unwrap();
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].0, cad_board::api::core::Handle::key(p));
        let built = Board::built_counts(&facts[0].1).unwrap();
        assert_eq!(
            (built.euler.vertices, built.euler.faces, built.solids),
            (8, 6, 1)
        );
        assert!(oracle.take_report().is_some());
    }
}
