//! The assembly pack (layer 8): `tbd`, `part`, `instance` and `place`
//! (`assembly.dsl`), and what each does: parts as units, made or `tbd`, and
//! their instances placed.

use cad_board::api::{Instance, Part, Query};

use crate::lexicon::Entry;
use crate::problem::ProblemKind;
use crate::types::{Loc, Ty};

use crate::check::*;

impl Machine<'_> {
    pub(crate) fn tbd(
        &mut self,
        e: &Entry,
        name: Option<(String, Loc)>,
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        match name {
            Some((n, _)) if n == "part" => {}
            Some((given, at)) => {
                self.problem(
                    ProblemKind::NotAPlaceholder {
                        word: e.name.clone(),
                        given,
                    },
                    at,
                );
                return None;
            }
            None => {
                self.problem(
                    ProblemKind::NameMissing {
                        word: e.name.clone(),
                    },
                    loc,
                );
                return None;
            }
        }
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let path = self.path(&label);
        if let Some(clash) = self.clash(&path) {
            self.problem(clash, loc);
            return None;
        }
        let value = match self.mode {
            Mode::Infer => Value::Unknown,
            Mode::Check => {
                let id = match self
                    .board
                    .add(Part::tbd(path.clone(), named_envelope(named, "envelope")))
                {
                    Ok(id) => id,
                    Err(err) => {
                        self.board_problem(err, loc);
                        return None;
                    }
                };
                self.extra_queries.push((
                    Query {
                        node: path.clone(),
                        missing: format!("the part itself: `{path}` is tbd"),
                        kind: Ty::Part.name(),
                    },
                    loc,
                ));
                Value::Part(id)
            }
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Part,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `part "<file>" :as <name>`: a part made in a file of its own (ruling 7
    /// on cad-asm-000), on the board with the facts its own build recorded, if
    /// they are given (a check builds nothing), and never its history.
    pub(crate) fn part(
        &mut self,
        e: &Entry,
        file: Option<(String, Loc)>,
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        let Some((file, at)) = file else {
            self.problem(
                ProblemKind::PartFile {
                    file: String::new(),
                    why: "write the file it is made in after it, in quotes: `part \"housing.cad\" :as housing`".to_owned(),
                },
                loc,
            );
            return None;
        };
        if let Some(why) = part_file_refusal(&file) {
            self.problem(ProblemKind::PartFile { file, why }, at);
            return None;
        }
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let path = self.path(&label);
        if let Some(clash) = self.clash(&path) {
            self.problem(clash, loc);
            return None;
        }
        let value = match self.mode {
            Mode::Infer => Value::Unknown,
            Mode::Check => {
                let id = match self.board.add(Part::made(
                    path.clone(),
                    file.clone(),
                    self.parts.get(&file).cloned(),
                )) {
                    Ok(id) => id,
                    Err(err) => {
                        self.board_problem(err, loc);
                        return None;
                    }
                };
                match PartFile::new(file, path.clone(), loc) {
                    Ok(pf) => self.part_files.push(pf),
                    // refused above, before anything was put on the board
                    Err(why) => {
                        self.problem(
                            ProblemKind::PartFile {
                                file: String::new(),
                                why,
                            },
                            loc,
                        );
                        return None;
                    }
                }
                Value::Part(id)
            }
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Part,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `instance :as <name>`: an instance of the part on the assembly
    /// (layer 8), where the part's own frame is until it is placed.
    pub(crate) fn instance(
        &mut self,
        e: &Entry,
        args: &[Slot],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let value = match (self.mode, args.first()?.value.part()) {
            (Mode::Check, Some(part)) => match self.board.add(Instance::new(path.clone(), part)) {
                Ok(id) => Value::Instance(id),
                Err(err) => {
                    self.board_problem(err, loc);
                    return None;
                }
            },
            (Mode::Check | Mode::Infer, _) => Value::Unknown,
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Instance,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `place :at x y z :rotate axis angle`: where the instance is, set
    /// explicitly (mates place instances from T3.2).
    pub(crate) fn place(&mut self, args: &[Slot], named: &[Named], loc: Loc) -> Option<Vec<Value>> {
        let instance = args.first()?;
        let Some(id) = instance.value.instance() else {
            return Some(vec![instance.value.clone()]);
        };

        // a placement not well formed was reported with the named values
        let at = named_placement(named)?;
        if let Err(err) = self.board.record_fact(id, at) {
            self.board_problem(err, loc);
            return None;
        }
        Some(vec![Value::Instance(id)])
    }
}
