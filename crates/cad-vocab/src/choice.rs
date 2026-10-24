//! Choice points (V&S: Planning and rehearsal, "Limits on rehearsal"): a
//! quantity written as the author's alternatives (`5 mm :or 3 mm fillet`).
//! The checker takes the alternative it is told to (the first, unless a
//! rehearsal names another), and records each choice point on the board with
//! the step it belongs to: the sketch open where it is written, or else the
//! next step made. A choice point is in flight from its step through the
//! last step that depends on it (by reference, footprint crossing or the
//! value carried on: the board's dependency edges), and settled past it
//! (the staircase, cad-asm-003 ruling 2): a part may hold any number in
//! sequence, but two at most live at once, and a third live is refused
//! naming them. A part file's choice points are settled in that part's own
//! build, never across the sub-assembly boundary.

use cad_board::api::board::{ChoicePoint, IN_FLIGHT};
use cad_board::api::core::{Ops, Order};

use crate::check::{Machine, Mode, ReadChoice, Slot, Value};
use crate::problem::ProblemKind;
use crate::types::{Literal, Loc};

impl Machine<'_> {
    /// A choice point read: the alternative chosen goes on the stack as its
    /// literal would, and the choice waits for its step.
    pub(crate) fn choice(&mut self, alternatives: &[Literal], loc: Loc) {
        let n = self.choices_read.len();
        let pick = self.choose.get(n).copied().unwrap_or(0);
        let Some(chosen) = alternatives.get(pick).or_else(|| alternatives.first()) else {
            return;
        };
        self.stack.push(Slot {
            ty: chosen.ty(),
            value: chosen.value.map_or(Value::Pending(loc), Value::Num),
        });
        self.choices_read.push(ReadChoice {
            alternatives: alternatives.to_vec(),
            loc,
            slot: self.stack.len().checked_sub(1),
            step: None,
            name: None,
            named: false,
        });
    }

    /// A choice point written as a named value (an interface's `:nominal`,
    /// cad-asm-003 ruling 3): the alternative chosen is the value, and the
    /// word that takes it says its step.
    pub(crate) fn named_choice(&mut self, alternatives: &[Literal], loc: Loc) -> Option<Literal> {
        let n = self.choices_read.len();
        let pick = self.choose.get(n).copied().unwrap_or(0);
        let chosen = *alternatives.get(pick).or_else(|| alternatives.first())?;
        self.choices_read.push(ReadChoice {
            alternatives: alternatives.to_vec(),
            loc,
            slot: None,
            step: None,
            name: None,
            named: true,
        });
        Some(chosen)
    }

    /// The choice point the word running took as a named value, now that it
    /// knows its step: the feature the interface's faces are of, the choice
    /// named for the interface. One with no step of the history (a tbd
    /// part's, an assembly's) stays without, and is refused as such.
    pub(crate) fn place_named_choice(&mut self, step: Option<String>, name: &str) {
        if let Some(c) = self
            .choices_read
            .iter_mut()
            .rev()
            .find(|c| c.named && c.step.is_none() && c.name.is_none())
        {
            c.step = step;
            c.name = Some(name.to_owned());
        }
    }

    /// After a word has run (the history `made` long before it): a choice
    /// point whose value it took belongs to the step it made, or to the
    /// sketch it was drawn in, or to the step it is named for (`:as`) where
    /// it made none yet; a word that only passes the value on (`at` making a
    /// point) hands the choice point to what it gave.
    pub(crate) fn follow_choices(&mut self, made: usize, label: Option<String>) {
        let (low, depth) = (self.low, self.stack.len());
        let new_step = self.board.names().get(made).map(|n| (*n).to_owned());
        let owner = new_step
            .or_else(|| {
                self.open
                    .as_ref()
                    .map(|o| o.name.clone())
                    .filter(|n| !n.is_empty())
            })
            .or_else(|| label.map(|l| self.path(&l)));
        for c in &mut self.choices_read {
            if !c.slot.is_some_and(|at| at >= low) {
                continue;
            }
            match &owner {
                Some(step) => {
                    c.step = Some(step.clone());
                    c.slot = None;
                }
                // passed on in what the word gave, or taken by nothing
                None => c.slot = depth.checked_sub(1).filter(|top| *top >= low),
            }
        }
    }

    /// Once every word has run: each choice point on the board at its step,
    /// named by it (`corners`; a second on one step `corners.2`); one with
    /// no step of the history is refused, and so is a third live at once:
    /// one whose step comes while two before it are still in flight, their
    /// dependents reaching it. A step not on the board yet (it waits on the
    /// kernel) keeps what is before it live, and is live itself throughout.
    pub(crate) fn record_choices(&mut self) {
        if self.mode != Mode::Check {
            return;
        }
        // each recorded: its name and the last step it is live through
        let mut recorded: Vec<(String, Option<cad_board::api::board::NodeId>)> = Vec::new();
        for read in std::mem::take(&mut self.choices_read) {
            let Some(owner) = read.step.clone() else {
                self.problem(
                    ProblemKind::BadChoice(
                        "a choice point belongs to a step of the history: a sketch or a feature"
                            .to_owned(),
                    ),
                    read.loc,
                );
                continue;
            };
            let step = self.board.find(&owner);
            let on_step = self
                .board
                .iter::<cad_board::api::board::ChoiceId>()
                .into_iter()
                .filter(|c| self.board.get(*c).is_some_and(|c| Some(c.step()) == step))
                .count();
            let name = match (read.name.clone(), on_step) {
                (Some(name), _) => name,
                (None, 0) => owner,
                (None, n) => format!("{owner}.{}", n.saturating_add(1)),
            };
            let in_flight: Vec<String> = recorded
                .iter()
                .filter(|(_, through)| match (through, step) {
                    (Some(through), Some(step)) => *through >= step,
                    (None, _) | (_, None) => true,
                })
                .map(|(n, _)| n.clone())
                .collect();
            if in_flight.len() >= IN_FLIGHT {
                self.problem(
                    ProblemKind::ChoicesInFlight {
                        third: name,
                        in_flight: in_flight.clone(),
                    },
                    read.loc,
                );
                continue;
            }
            let unit = read
                .alternatives
                .first()
                .map_or("length", |l| l.ty().name());
            let values: Vec<f64> = read.alternatives.iter().filter_map(|l| l.value).collect();
            // a step that waits on the kernel is not on the board yet: the
            // choice point is in flight all the same
            let Some(point) =
                step.and_then(|step| ChoicePoint::new(name.clone(), step, unit, values))
            else {
                recorded.push((name, None));
                continue;
            };
            match self.board.add(point) {
                Ok(_) => recorded.push((name, step.map(|s| self.board.live_through(s)))),
                Err(err) => self.board_problem(err, read.loc),
            }
        }
    }
}
