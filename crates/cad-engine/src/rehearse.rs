//! Rehearsal over choice points (V&S: Planning and rehearsal, "Limits on
//! rehearsal"). The runtime is a verifier, not a planner: it branches only at
//! a choice point the author wrote (`5 mm :or 3 mm fillet`), never one it
//! invents. The build forks the board there and plays each alternative
//! forward over the steps that rest on it, the intent tier first (the
//! checker: ledgers, footprints, references) and then the kernel for the
//! realised tier, through the existing rounds; it settles the choice by the
//! first alternative, in written order, whose steps all verify (predicted ==
//! facts, no failure). Settlement is a staircase (cad-asm-003 ruling 2): a
//! choice point is live from its step through the last step that depends on
//! it (the board's dependency edges), and a fork refuted at a step is laid
//! to the choice points live there; those live only before it have verified
//! and are settled, and those after it are not yet judged. With two live at
//! the refuted step the earlier is the outer: each of its alternatives is
//! played with the later one's in turn.
//!
//! A fork shares the prefix before its choice point with the forks before
//! it: a round whose body is one already run is served from that run, not
//! recomputed, so only the steps that depend on the choice re-run. Every
//! kernel call is counted against the build's budget (`CAD_REHEARSAL_BUDGET`,
//! default 50), reported as `rehearsal_budget: used/limit`; past it the build
//! fails naming the choice point it was at. Every fork is kept in the outcome
//! with its facts, the chosen one marked (the proof-carrying runbook).

use std::cell::{Cell, RefCell};
use std::path::Path;

use cad_board::api::{Board, ChoiceFact, ChoiceId, NodeId};
use cad_freecad::api::{Report as KernelReport, RunError};
use cad_lower::api::{Assembly, Body};
use cad_vocab::api::{Choose, Report};

use crate::build::{is_gap_refusal, rounds};
use crate::kernel::Kernel;
use crate::outcome::{ChoiceFacts, Failure, ForkFacts, Outcome, RehearsalFacts, Status};

/// Kernel calls per build while rehearsing, unless `CAD_REHEARSAL_BUDGET`
/// says otherwise.
pub(crate) const DEFAULT_BUDGET: u32 = 50;

/// The build's kernel-call budget: the calls made, the most allowed, and the
/// bodies already run, by the directory they were run into, with what the
/// kernel reported of each (a fork's shared prefix).
pub(crate) struct Budget {
    used: Cell<u32>,
    limit: u32,
    exceeded: Cell<bool>,
    runs: RefCell<Vec<Run>>,
}

impl Budget {
    pub(crate) fn new(limit: u32) -> Budget {
        Budget {
            used: Cell::new(0),
            limit,
            exceeded: Cell::new(false),
            runs: RefCell::new(Vec::new()),
        }
    }

    /// The default, or what `CAD_REHEARSAL_BUDGET` says (a whole number).
    pub(crate) fn from_env() -> Budget {
        let limit = std::env::var("CAD_REHEARSAL_BUDGET")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(DEFAULT_BUDGET);
        Budget::new(limit)
    }

    pub(crate) fn used(&self) -> (u32, u32) {
        (self.used.get(), self.limit)
    }
}

/// A body run into a directory by a fork, and what the kernel reported.
struct Run {
    dir: std::path::PathBuf,
    body: Body,
    report: KernelReport,
    fork: usize,
}

/// The kernel as one fork sees it: each call counted against the budget, a
/// body already run served from that run.
struct Counted<'a> {
    kernel: &'a dyn Kernel,
    budget: &'a Budget,
    /// Which fork it is, in the order played.
    fork: usize,
    calls: Cell<u32>,
    shared: Cell<u32>,
    repeated: Cell<u32>,
}

impl Kernel for Counted<'_> {
    fn run(&self, body: &Body, out_dir: &Path) -> Result<KernelReport, RunError> {
        // a body already run into this directory: what the kernel said of it
        // holds (one source, one kernel, one result); the next round run
        // writes the document
        if let Some(run) = self
            .budget
            .runs
            .borrow()
            .iter()
            .find(|r| r.dir == out_dir && r.body == *body)
        {
            // a fork before it ran the prefix; or its own round before ran
            // this body, and the round after a fact was learned asks again
            let served = if run.fork < self.fork {
                &self.shared
            } else {
                &self.repeated
            };
            served.set(served.get().saturating_add(1));
            return Ok(run.report.clone());
        }
        if self.budget.used.get() >= self.budget.limit {
            self.budget.exceeded.set(true);
            return Err(RunError::Incomplete(
                "the rehearsal budget is spent".to_owned(),
            ));
        }
        self.budget
            .used
            .set(self.budget.used.get().saturating_add(1));
        self.calls.set(self.calls.get().saturating_add(1));
        let report = self.kernel.run(body, out_dir)?;
        self.budget.runs.borrow_mut().push(Run {
            dir: out_dir.to_path_buf(),
            body: body.clone(),
            report: report.clone(),
            fork: self.fork,
        });
        Ok(report)
    }

    fn render(&self, body: &Body, out_dir: &Path) -> Result<KernelReport, RunError> {
        self.kernel.render(body, out_dir)
    }

    fn run_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<KernelReport, RunError> {
        self.kernel.run_assembly(a, out_dir)
    }

    fn render_assembly(&self, a: &Assembly, out_dir: &Path) -> Result<KernelReport, RunError> {
        self.kernel.render_assembly(a, out_dir)
    }
}

/// A choice point as rehearsal plays it: its node, name, step, the last
/// step it is live through, and the alternatives as written.
struct Point {
    id: ChoiceId,
    name: String,
    step: NodeId,
    through: NodeId,
    step_name: String,
    alternatives: Vec<String>,
}

/// An alternative as the source writes it: `5 mm`, `Ø40 mm`, `30 deg`, `4 off`.
fn written(unit: &str, v: f64) -> String {
    match unit {
        "diameter" => format!("Ø{v} mm"),
        "angle" => format!("{v} deg"),
        "count" => format!("{v} off"),
        _ => format!("{v} mm"),
    }
}

fn points(board: &Board) -> Vec<Point> {
    let mut ps: Vec<Point> = board
        .iter::<ChoiceId>()
        .into_iter()
        .filter_map(|id| {
            let c = board.get(id)?;
            Some(Point {
                id,
                name: c.name().to_owned(),
                step: c.step(),
                through: board.live_through(c.step()),
                step_name: board.label(c.step()).unwrap_or("?").to_owned(),
                alternatives: c
                    .alternatives()
                    .iter()
                    .map(|v| written(c.unit(), *v))
                    .collect(),
            })
        })
        .collect();
    // in the order of their steps: the earlier is the outer
    ps.sort_by_key(|p| p.step);
    ps
}

/// What refuted a fork, as a reader says it.
fn refutation(f: &Failure) -> String {
    match f {
        Failure::Body {
            valid,
            solids,
            at: None,
        } => {
            format!("the kernel's body is not one valid solid (valid {valid}, solids {solids})")
        }
        Failure::Body {
            valid,
            solids,
            at: Some(at),
        } => format!(
            "the kernel's body is not one valid solid from `{at}` on (valid {valid}, solids {solids})"
        ),
        Failure::Feature { label, state } => format!("`{label}` did not build ({state})"),
        Failure::Mismatch {
            feature,
            predicted,
            reported,
        } => format!("`{feature}` predicted {predicted:?}, the kernel reported {reported:?}"),
        Failure::Check(problems) => format!(
            "refused at check: {}",
            problems
                .first()
                .map(|p| p.kind.message())
                .unwrap_or_default()
        ),
        Failure::Sketch {
            label,
            solve,
            fully_constrained,
        } => format!(
            "sketch `{label}` did not solve (solve {solve}, fully constrained {fully_constrained})"
        ),
        Failure::Lexicon(_)
        | Failure::Lower(_)
        | Failure::Kernel(_)
        | Failure::SubstrateDrift(_)
        | Failure::Frame { .. }
        | Failure::NoCounts { .. }
        | Failure::Unbalanced { .. }
        | Failure::Unsettled(_)
        | Failure::Drawing { .. }
        | Failure::Export { .. }
        | Failure::Instance { .. }
        | Failure::Read { .. }
        | Failure::Part { .. }
        | Failure::DimensionMismatch { .. }
        | Failure::NoSurvivor { .. }
        | Failure::RehearsalBudget { .. } => format!("{f:?}"),
    }
}

/// The step a failure names, where it names one.
fn failed_at(board: &Board, f: &Failure) -> Option<NodeId> {
    let label = match f {
        Failure::Feature { label, .. }
        | Failure::Sketch { label, .. }
        | Failure::Frame { label, .. }
        | Failure::NoCounts { label }
        | Failure::Unbalanced { label, .. } => label,
        Failure::Mismatch { feature, .. }
        | Failure::Body {
            at: Some(feature), ..
        } => feature,
        Failure::Lexicon(_)
        | Failure::Check(_)
        | Failure::Lower(_)
        | Failure::Kernel(_)
        | Failure::SubstrateDrift(_)
        | Failure::Body { at: None, .. }
        | Failure::Unsettled(_)
        | Failure::Drawing { .. }
        | Failure::Export { .. }
        | Failure::Instance { .. }
        | Failure::Read { .. }
        | Failure::Part { .. }
        | Failure::DimensionMismatch { .. }
        | Failure::NoSurvivor { .. }
        | Failure::RehearsalBudget { .. } => return None,
    };
    board.find(label)
}

/// The next fork after `at`: the choice points `moving` (in written order)
/// step on as an odometer, the last the fastest; those `reset` start again
/// from their first alternative; the rest keep theirs. `None` when the
/// odometer has gone round: the moving ones have no alternative left.
fn next(at: &[usize], counts: &[usize], moving: &[usize], reset: &[usize]) -> Option<Vec<usize>> {
    let mut n = at.to_vec();
    for r in reset {
        if let Some(slot) = n.get_mut(*r) {
            *slot = 0;
        }
    }
    for k in moving.iter().rev() {
        let (slot, count) = (n.get_mut(*k)?, counts.get(*k)?);
        *slot = slot.saturating_add(1);
        if *slot < *count {
            return Some(n);
        }
        *slot = 0;
    }
    None
}

/// Build a part's design, rehearsing it at its choice points: `first` is
/// its plain check, `part` its file where an assembly names it. A design
/// with no choice point is built as it always was, with nothing added.
pub(crate) fn rehearse(
    source: &str,
    first: &Report,
    part: Option<&str>,
    kernel: &dyn Kernel,
    out_dir: &Path,
    budget: &Budget,
) -> Outcome {
    let ps = points(first.board());
    // nothing to rehearse, or refused at check before any fork (a third
    // choice point in flight among them): built, or refused, as it stands
    let refused = first
        .problems()
        .iter()
        .any(|p| p.is_error() && !is_gap_refusal(p));
    if ps.is_empty() || refused {
        return rounds(source, &Choose::new(), kernel, out_dir);
    }
    let counts: Vec<usize> = ps.iter().map(|p| p.alternatives.len()).collect();
    let mut forks: Vec<ForkFacts> = Vec::new();
    // what refuted each alternative of each choice point, first seen
    let mut refuted: Vec<Vec<Option<String>>> = counts.iter().map(|n| vec![None; *n]).collect();
    let mut at: Vec<usize> = vec![0; ps.len()];
    let mut previous: Option<Vec<usize>> = None;
    // the choice points settled on the staircase, verified past their last
    // dependent step by a fork that went on and was refuted later
    let mut settled: Vec<bool> = vec![false; ps.len()];
    let (mut o, exhausted) = loop {
        // the choice point this fork moves on: the first that differs from the fork before
        let moving = previous
            .as_ref()
            .and_then(|p| p.iter().zip(&at).position(|(a, b)| a != b))
            .unwrap_or(0);
        let counted = Counted {
            kernel,
            budget,
            fork: forks.len(),
            calls: Cell::new(0),
            shared: Cell::new(0),
            repeated: Cell::new(0),
        };
        let mut o = rounds(source, &at, &counted, out_dir);
        let taken: Vec<String> = ps
            .iter()
            .zip(&at)
            .map(|(p, n)| p.alternatives.get(*n).cloned().unwrap_or_default())
            .collect();
        if budget.exceeded.get() {
            let (used, limit) = budget.used();
            let choice = ps.get(moving).map(|p| p.name.clone()).unwrap_or_default();
            o.status = Status::Failed;
            o.failures = vec![Failure::RehearsalBudget {
                choice,
                used,
                limit,
            }];
            forks.push(fork(&o, taken, false, &counted));
            o.rehearsal = Some(facts(&ps, part, None, &refuted, forks, budget));
            return o;
        }
        let verified = o.status != Status::Failed;
        forks.push(fork(&o, taken, verified, &counted));
        if verified {
            for (p, n) in ps.iter().zip(&at) {
                // the board's own choice point, settled by the one that verified
                let _ = o.board.record_fact(p.id, ChoiceFact::Settled(*n));
            }
            if let Some(f) = forks.last_mut() {
                f.chosen = true;
            }
            o.rehearsal = Some(facts(&ps, part, Some(&at), &refuted, forks, budget));
            return o;
        }
        let why = o.failures.first().map(refutation).unwrap_or_default();
        // the step the refutation is placed at: the choice points live there
        // answer for it; those live only before it verified and are settled;
        // those after it are not judged. With no step named, every unsettled
        // choice point answers for it.
        let step = o.failures.first().and_then(|f| failed_at(&o.board, f));
        let open: Vec<usize> = (0..ps.len())
            .filter(|k| !settled.get(*k).copied().unwrap_or(true))
            .collect();
        let answering: Vec<usize> = match step {
            Some(s) => {
                for k in &open {
                    if let (Some(p), Some(done)) = (ps.get(*k), settled.get_mut(*k))
                        && p.through < s
                    {
                        *done = true;
                    }
                }
                let live: Vec<usize> = open
                    .iter()
                    .copied()
                    .filter(|k| ps.get(*k).is_some_and(|p| p.step <= s && p.through >= s))
                    .collect();
                // a step that rests on none of them by the board's edges:
                // what came before it answers, as it would without the staircase
                if live.is_empty() {
                    open.iter()
                        .copied()
                        .filter(|k| ps.get(*k).is_some_and(|p| p.step <= s))
                        .filter(|k| !settled.get(*k).copied().unwrap_or(true))
                        .collect()
                } else {
                    live
                }
            }
            None => open.clone(),
        };
        for k in &answering {
            if let Some(slot) = at
                .get(*k)
                .and_then(|n| refuted.get_mut(*k).and_then(|r| r.get_mut(*n)))
                && slot.is_none()
            {
                *slot = Some(why.clone());
            }
        }
        let reset: Vec<usize> = open
            .iter()
            .copied()
            .filter(|k| !answering.contains(k) && !settled.get(*k).copied().unwrap_or(true))
            .collect();
        previous = Some(at.clone());
        match next(&at, &counts, &answering, &reset) {
            Some(n) => at = n,
            // the choice point that ran out of alternatives
            None => break (o, answering.first().copied().unwrap_or(0)),
        }
    };
    // no fork verified: the choice point refuted last has no survivor
    let p = ps.get(exhausted);
    o.status = Status::Failed;
    o.failures = vec![Failure::NoSurvivor {
        choice: p.map(|p| p.name.clone()).unwrap_or_default(),
        refutations: p
            .map(|p| {
                p.alternatives
                    .iter()
                    .zip(refuted.get(exhausted).into_iter().flatten())
                    .map(|(a, why)| format!("{a}: {}", why.clone().unwrap_or_default()))
                    .collect()
            })
            .unwrap_or_default(),
    }];
    o.rehearsal = Some(facts(&ps, part, None, &refuted, forks, budget));
    o
}

fn fork(o: &Outcome, alternatives: Vec<String>, verified: bool, k: &Counted<'_>) -> ForkFacts {
    let refutation = (!verified)
        .then(|| o.failures.first().map(refutation))
        .flatten();
    let intent = o.failures.iter().all(|f| matches!(f, Failure::Check(_)));
    ForkFacts {
        alternatives,
        verified,
        chosen: false,
        tier: if !verified && intent && k.calls.get() == 0 {
            "intent"
        } else {
            "realised"
        },
        refutation,
        features: o.features.clone(),
        volume: o.kernel.as_ref().map(|facts| facts.volume),
        kernel_calls: k.calls.get(),
        shared: k.shared.get(),
        repeated: k.repeated.get(),
    }
}

fn facts(
    ps: &[Point],
    part: Option<&str>,
    chosen: Option<&[usize]>,
    refuted: &[Vec<Option<String>>],
    forks: Vec<ForkFacts>,
    budget: &Budget,
) -> RehearsalFacts {
    RehearsalFacts {
        choices: ps
            .iter()
            .enumerate()
            .map(|(k, p)| ChoiceFacts {
                name: p.name.clone(),
                step: p.step_name.clone(),
                part: part.map(str::to_owned),
                alternatives: p.alternatives.clone(),
                chosen: chosen.and_then(|c| c.get(k).copied()),
                refutations: p
                    .alternatives
                    .iter()
                    .zip(refuted.get(k).into_iter().flatten())
                    .filter_map(|(a, why)| Some((a.clone(), why.clone()?)))
                    .collect(),
            })
            .collect(),
        forks,
        budget: budget.used(),
    }
}

/// An assembly's rehearsal: its parts' choice points and forks, each part's
/// settled in its own build, against the one budget of the build.
pub(crate) fn merged(parts: Vec<RehearsalFacts>, budget: &Budget) -> Option<RehearsalFacts> {
    if parts.is_empty() {
        return None;
    }
    let mut all = RehearsalFacts {
        choices: Vec::new(),
        forks: Vec::new(),
        budget: budget.used(),
    };
    for p in parts {
        all.choices.extend(p.choices);
        all.forks.extend(p.forks);
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Forks in written order, the later choice point fastest; a fork
    /// refuted where only the earlier is live moves the earlier one on and
    /// starts the later again; a settled one keeps its alternative.
    #[test]
    fn forks_go_in_written_order_and_skip_what_cannot_change_a_refutation() {
        let counts = [2, 3];
        let mut at = vec![0, 0];
        let mut seen = vec![at.clone()];
        while let Some(n) = next(&at, &counts, &[0, 1], &[]) {
            seen.push(n.clone());
            at = n;
        }
        assert_eq!(
            seen,
            [[0, 0], [0, 1], [0, 2], [1, 0], [1, 1], [1, 2]].map(|a| a.to_vec())
        );
        assert_eq!(next(&[0, 1], &counts, &[0], &[1]), Some(vec![1, 0]));
        assert_eq!(next(&[1, 1], &counts, &[0], &[1]), None);
        assert_eq!(next(&[1], &[2], &[0], &[]), None);
        assert_eq!(next(&[0], &[2], &[0], &[]), Some(vec![1]));
        // the first settled at its second alternative; the second moves on
        assert_eq!(next(&[1, 0], &counts, &[1], &[]), Some(vec![1, 1]));
    }

    #[test]
    fn an_alternative_reads_as_the_source_writes_it() {
        assert_eq!(written("length", 5.0), "5 mm");
        assert_eq!(written("diameter", 40.0), "Ø40 mm");
        assert_eq!(written("angle", 30.0), "30 deg");
        assert_eq!(written("count", 4.0), "4 off");
        assert_eq!(written("length", 2.5), "2.5 mm");
    }
}
