//! `realise <path> :by <instances or mates>` (cad-core-058; rulings on
//! cad-core-057, option A): the drawn part says which box of the brief it
//! realises. Written in the drawn design, after its `brief`; the subject is
//! a path of the brief, a part, an assembly or a connection, and `:by` names
//! the design's instances, or for a connection its instances or mates. A
//! part several off takes its instances in copy order, or one with
//! `:copy n`; a connection between rows names its copy (Law 10: the order is
//! said, never matched by nearest).
//!
//! Refused at check, with no kernel: a path that is no part, assembly or
//! connection of the brief; a name that is no instance or mate of the
//! design; an instance that realises two paths; a count that is not the
//! part's `:off`; two alternatives of one assembly drawn; a connection's
//! foot that lands on what does not realise one of its ends, or crosses
//! into a third. Judged on every build (`judged`).

use super::{Concept, under};
use crate::check::Machine;
use crate::problem::{Problem, ProblemKind};
use crate::reader::{Token, TokenKind};
use crate::types::{Count, Literal, Loc, Unit};
use cad_board::api::assembly::{InstanceId, Mate, MateId};
use cad_board::api::core::Ops;

/// A `realise` line as written: the path, the copy it names, the names
/// after `:by`, and where.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Written {
    path: String,
    copy: Option<Option<Count>>,
    by: Vec<String>,
    loc: Loc,
}

/// What a path of the brief is, as `realise` takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Realisable {
    Part,
    Assembly,
    Connection,
}

impl Realisable {
    fn name(self) -> &'static str {
        match self {
            Realisable::Part => "part",
            Realisable::Assembly => "assembly",
            Realisable::Connection => "connection",
        }
    }
}

/// A `realise` line checked against the brief and the design: the path it
/// realises, what that path is, the box each instance stands in (the path,
/// or `path[n]` for copy n of several, as the brief's boxes are labelled),
/// and the mates it names.
#[derive(Clone, Debug, PartialEq)]
pub struct Realised {
    text: String,
    path: String,
    kind: Realisable,
    copy: Option<u32>,
    instances: Vec<(String, String)>,
    mates: Vec<String>,
    loc: Loc,
}

impl Realised {
    /// The line as written, its words one space apart: what its verdict
    /// names.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The brief's path it realises.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Each instance it names, with the label of the brief's box it stands
    /// in.
    pub fn instances(&self) -> &[(String, String)] {
        &self.instances
    }

    /// Whether it realises a connection: its instances are the connection's
    /// fittings, which have no box of their own in the brief.
    pub(crate) fn is_connection(&self) -> bool {
        self.kind == Realisable::Connection
    }
}

/// How many off a node of the brief is: `Some(1)` where not said, `None`
/// where written `?`.
fn off_of(c: &Concept, path: &str) -> Option<u32> {
    c.nodes
        .iter()
        .find(|n| n.path == path)
        .map_or(Some(1), |n| match n.off {
            None => Some(1),
            Some(off) => off,
        })
}

/// How many copies a connection has: the most of the rows it joins or is
/// carried by, one where it joins none.
fn copies_of(c: &Concept, path: &str) -> Option<u32> {
    let k = c.connections.iter().find(|k| k.name == path)?;
    let parts = [k.ends.0.as_str(), k.ends.1.as_str()]
        .into_iter()
        .chain(k.carriers.iter().map(|x| x.part.as_str()));
    Some(parts.filter_map(|p| off_of(c, p)).max().unwrap_or(1).max(1))
}

/// The paths a connection's foot may land on: its two ends, what lies under
/// an end that is an assembly, and its carriers; a part under a part end (a
/// pod of the hull) is a third.
fn lands_on(c: &Concept, path: &str, other: &str) -> bool {
    let Some(k) = c.connections.iter().find(|k| k.name == path) else {
        return false;
    };
    let assembly = |e: &str| c.nodes.iter().any(|n| n.path == e && n.kind == "assembly");
    let end = |e: &str| other == e || (assembly(e) && under(other, e));
    end(&k.ends.0) || end(&k.ends.1) || k.carriers.iter().any(|x| x.part == other)
}

impl Machine<'_> {
    /// `realise <path> :by <names>` (`:copy n`): recorded as written, and
    /// checked once the design is read whole (`resolve_realised`).
    pub(crate) fn realise(
        &mut self,
        name: Option<(String, Loc)>,
        named: &[crate::check::Named],
        loc: Loc,
    ) {
        let refuse = |m: &mut Self, why: String| {
            m.problem(
                ProblemKind::Brief {
                    file: String::new(),
                    why: format!("realise: {why}"),
                },
                loc,
            );
        };
        let Some((path, _)) = name else {
            refuse(
                self,
                "write the brief's path after it: `realise proa.hulls.main-hull :by hull-1`"
                    .to_owned(),
            );
            return;
        };
        if self.depth > 0 {
            refuse(
                self,
                "a design says what it realises, not a definition's body".to_owned(),
            );
            return;
        }
        let Some(by) = crate::check::named_names(named, "by") else {
            refuse(
                self,
                format!("`{path}`: say what realises it, `:by` its instances or mates"),
            );
            return;
        };
        let copy = named
            .iter()
            .any(|n| n.key == "copy")
            .then(|| crate::check::named_num(named, "copy").and_then(Count::parse));
        self.realises.push(Written {
            path,
            copy,
            by: by.to_vec(),
            loc,
        });
    }

    /// Each `realise` line against the brief and the design read whole:
    /// what it realises, the box each of its instances stands in, or the
    /// refusal, at its line.
    pub(crate) fn resolve_realised(&mut self) {
        let written = std::mem::take(&mut self.realises);
        if written.is_empty() {
            return;
        }
        let refuse = |m: &mut Self, at: Loc, why: String| {
            m.problem(
                ProblemKind::Brief {
                    file: String::new(),
                    why: format!("realise: {why}"),
                },
                at,
            );
        };
        let Some(concept) = self.concept.clone() else {
            // a brief named and refused, or not read, is said once, at its
            // own line: what realises its paths waits on it
            let named = self
                .problems
                .iter()
                .any(|p| matches!(&p.kind, ProblemKind::Brief { file, .. } if !file.is_empty()));
            if named {
                return;
            }
            for w in &written {
                let why = if self.brief.is_some() {
                    format!("`{}`: the brief states no product, so no path", w.path)
                } else {
                    format!(
                        "`{}`: a design realises a path of its brief, and brings none in (`brief \"…\"`)",
                        w.path
                    )
                };
                refuse(self, w.loc, why);
            }
            return;
        };
        let board = &self.board;
        let instances: Vec<(InstanceId, String)> = board
            .iter::<InstanceId>()
            .into_iter()
            .filter_map(|i| board.get(i).map(|x| (i, x.name().to_owned())))
            .collect();
        let mates: Vec<Mate> = board
            .iter::<MateId>()
            .into_iter()
            .filter_map(|m| board.get(m).cloned())
            .collect();
        let name_of = |i: InstanceId| {
            instances
                .iter()
                .find(|(x, _)| *x == i)
                .map(|(_, n)| n.clone())
        };
        let mut out: Vec<Realised> = Vec::new();
        // each instance's path and copy, and the line that said it
        let mut taken: Vec<(String, String, Option<u32>, u32)> = Vec::new();
        // each assembly's alternative drawn, and the line that drew it
        let mut drawn: Vec<(String, String, u32)> = Vec::new();
        // the names on a line refused: a foot on one of them is not refused
        // again for it
        let mut unread: Vec<String> = Vec::new();
        'lines: for w in &written {
            unread.extend(w.by.iter().cloned());
            let kind = if let Some(n) = concept.nodes.iter().find(|n| n.path == w.path) {
                match n.kind {
                    "part" => Realisable::Part,
                    "assembly" => Realisable::Assembly,
                    other => {
                        refuse(
                            self,
                            w.loc,
                            format!(
                                "`{}` is {} {other}: a design realises a part, an assembly or a connection",
                                w.path,
                                if other.starts_with(['a', 'e', 'i', 'o', 'u']) {
                                    "an"
                                } else {
                                    "a"
                                }
                            ),
                        );
                        continue;
                    }
                }
            } else if concept.connections.iter().any(|k| k.name == w.path) {
                Realisable::Connection
            } else {
                refuse(self, w.loc, format!("`{}` is no path of the brief", w.path));
                continue;
            };
            // the names: instances, or for a connection mates too
            let mut named_instances: Vec<String> = Vec::new();
            let mut named_mates: Vec<String> = Vec::new();
            for n in &w.by {
                if named_instances.contains(n) || named_mates.contains(n) {
                    refuse(self, w.loc, format!("`{n}` is named twice"));
                    continue 'lines;
                }
                if instances.iter().any(|(_, x)| x == n) {
                    named_instances.push(n.clone());
                } else if mates.iter().any(|m| m.name() == n) {
                    if kind != Realisable::Connection {
                        refuse(
                            self,
                            w.loc,
                            format!(
                                "`{n}` is a mate, and a {} is realised by instances",
                                kind.name()
                            ),
                        );
                        continue 'lines;
                    }
                    named_mates.push(n.clone());
                } else {
                    refuse(
                        self,
                        w.loc,
                        format!("`{n}` is no instance or mate of this design"),
                    );
                    continue 'lines;
                }
            }
            // how many off, and the copy said
            let off = match kind {
                Realisable::Connection => copies_of(&concept, &w.path),
                Realisable::Part | Realisable::Assembly => off_of(&concept, &w.path),
            };
            let copy = match (w.copy, off) {
                (None, _) => None,
                (Some(None), _) => {
                    refuse(
                        self,
                        w.loc,
                        format!(
                            "`{}`: `:copy` names one of several by its number, 1 or more",
                            w.path
                        ),
                    );
                    continue;
                }
                (Some(Some(_)), Some(1)) => {
                    refuse(
                        self,
                        w.loc,
                        format!("`{}` is one off: `:copy` names one of several", w.path),
                    );
                    continue;
                }
                (Some(Some(k)), Some(n)) if k.get() > n => {
                    refuse(
                        self,
                        w.loc,
                        format!(
                            "`{}` is {n} off: `:copy {}` is none of them",
                            w.path,
                            k.get()
                        ),
                    );
                    continue;
                }
                (Some(Some(k)), Some(_) | None) => Some(k.get()),
            };
            let label = |c: u32| match off {
                Some(1) => w.path.clone(),
                Some(_) | None => format!("{}[{c}]", w.path),
            };
            let boxed: Vec<(String, String)> = match (kind, copy, off) {
                (Realisable::Connection, None, Some(n)) if n > 1 => {
                    refuse(
                        self,
                        w.loc,
                        format!(
                            "`{}` joins rows of {n}: say which copy it is, `:copy 1` to `:copy {n}`",
                            w.path
                        ),
                    );
                    continue;
                }
                (Realisable::Connection, _, _) => named_instances
                    .iter()
                    .map(|i| (i.clone(), label(copy.unwrap_or(1))))
                    .collect(),
                (Realisable::Part | Realisable::Assembly, Some(c), _) => {
                    if kind == Realisable::Part && named_instances.len() != 1 {
                        refuse(
                            self,
                            w.loc,
                            format!(
                                "`{}` copy {c} is one instance, and `:by` names {}",
                                w.path,
                                named_instances.len()
                            ),
                        );
                        continue;
                    }
                    named_instances
                        .iter()
                        .map(|i| (i.clone(), label(c)))
                        .collect()
                }
                (Realisable::Part, None, Some(n)) => {
                    let given = u32::try_from(named_instances.len()).unwrap_or(u32::MAX);
                    if given != n {
                        refuse(
                            self,
                            w.loc,
                            format!(
                                "`{}` is {n} off, and `:by` names {given}: a part several off takes its instances in copy order, or one with `:copy n`",
                                w.path
                            ),
                        );
                        continue;
                    }
                    named_instances
                        .iter()
                        .zip(1_u32..)
                        .map(|(i, c)| (i.clone(), label(c)))
                        .collect()
                }
                (Realisable::Assembly, None, Some(n)) if n > 1 => {
                    refuse(
                        self,
                        w.loc,
                        format!(
                            "`{}` is {n} off: say which copy its instances are, `:copy 1` to `:copy {n}`",
                            w.path
                        ),
                    );
                    continue;
                }
                (Realisable::Part | Realisable::Assembly, None, _) => named_instances
                    .iter()
                    .map(|i| (i.clone(), w.path.clone()))
                    .collect(),
            };
            // an instance realises one path, once
            for (i, l) in &boxed {
                if let Some((_, p, c, line)) = taken.iter().find(|(x, ..)| x == i) {
                    let what = match c {
                        Some(c) if *p == w.path => format!("copy {c} of `{p}`"),
                        Some(_) | None => format!("`{p}`"),
                    };
                    refuse(
                        self,
                        w.loc,
                        format!(
                            "`{i}` realises {what} already (line {line}): an instance realises one path"
                        ),
                    );
                    continue 'lines;
                }
                if kind == Realisable::Part
                    && let Some((x, _)) = out
                        .iter()
                        .filter(|r| r.path == w.path)
                        .flat_map(|r| r.instances.iter())
                        .find(|(_, other)| other == l)
                {
                    refuse(self, w.loc, format!("`{l}` is realised already, by `{x}`"));
                    continue 'lines;
                }
            }
            // one alternative of an assembly drawn
            for alt in concept
                .nodes
                .iter()
                .filter(|n| n.kind == "alternative" && under(&w.path, &n.path))
            {
                let assembly = super::parent_of(&alt.path);
                match drawn.iter().find(|(a, ..)| a == assembly) {
                    Some((_, other, line)) if *other != alt.path => {
                        refuse(
                            self,
                            w.loc,
                            format!(
                                "`{}` and `{other}` (line {line}) are alternatives of `{assembly}`: a design draws one",
                                alt.path
                            ),
                        );
                        continue 'lines;
                    }
                    Some(_) => {}
                    None => drawn.push((assembly.to_owned(), alt.path.clone(), w.loc.line)),
                }
            }
            for (i, _) in &boxed {
                taken.push((i.clone(), w.path.clone(), copy, w.loc.line));
            }
            unread.retain(|n| !w.by.contains(n));
            let mut text = format!("realise {}", w.path);
            if let Some(c) = copy {
                text.push_str(&format!(" :copy {c}"));
            }
            text.push_str(" :by ");
            text.push_str(&w.by.join(" "));
            out.push(Realised {
                text,
                path: w.path.clone(),
                kind,
                copy,
                instances: boxed,
                mates: named_mates,
                loc: w.loc,
            });
        }
        // a connection's feet: each mate from one of its fittings to an
        // instance not its own, and each mate it names, lands on what
        // realises one of its ends, of its own copy where that is a row
        let realising = |i: &str| -> Option<(&str, Option<u32>, &str)> {
            out.iter().find_map(|r| {
                r.instances
                    .iter()
                    .find(|(x, _)| x == i)
                    .map(|(_, label)| (r.path.as_str(), r.copy, label.as_str()))
            })
        };
        let mut refusals: Vec<(Loc, String)> = Vec::new();
        for r in out.iter().filter(|r| r.is_connection()) {
            let own: Vec<&str> = out
                .iter()
                .filter(|x| x.path == r.path && x.copy == r.copy)
                .flat_map(|x| x.instances.iter().map(|(i, _)| i.as_str()))
                .collect();
            for m in &mates {
                let [a, b] = m.ends().clone().map(|e| name_of(e.instance()));
                let (Some(a), Some(b)) = (a, b) else {
                    continue;
                };
                let named = r.mates.iter().any(|x| x == m.name());
                let feet: Vec<&str> = match (own.contains(&a.as_str()), own.contains(&b.as_str())) {
                    (true, false) => vec![b.as_str()],
                    (false, true) => vec![a.as_str()],
                    (false, false) if named => vec![a.as_str(), b.as_str()],
                    (true, true) | (false, false) => Vec::new(),
                };
                for foot in feet {
                    let why = match realising(foot) {
                        None if unread.iter().any(|n| n == foot) => None,
                        None => Some(format!(
                            "its foot `{}` lands on `{foot}`, which realises no path of the brief",
                            m.name()
                        )),
                        Some((p, _, _)) if !lands_on(&concept, &r.path, p) => Some(format!(
                            "it crosses into `{p}`: its foot `{}` lands on `{foot}`",
                            m.name()
                        )),
                        Some((p, _, label)) => match r.copy {
                            Some(k) if label.ends_with(']') && *label != format!("{p}[{k}]") => {
                                Some(format!(
                                    "copy {k}'s foot `{}` lands on `{foot}`, which is `{label}`",
                                    m.name()
                                ))
                            }
                            Some(_) | None => None,
                        },
                    };
                    if let Some(why) = why {
                        refusals.push((r.loc, format!("`{}`: {why}", r.path)));
                    }
                }
            }
        }
        for (at, why) in refusals {
            refuse(self, at, why);
        }
        self.realised = out;
    }
}

/// A `realise` line's `:copy n` read as written: n is which copy, an
/// ordinal and not a quantity, so it is written bare, as a brief's `:off 2`
/// is (ruling 4 on cad-core-057). The reader's "needs its unit" at it is
/// taken back and the number read as a count; anywhere else a bare number
/// stays refused.
pub(crate) fn copies_read(
    tokens: Vec<Token>,
    src: &str,
    problems: &mut Vec<Problem>,
) -> Vec<Token> {
    let lines: Vec<&str> = src.lines().collect();
    let mut realise_line: Option<u32> = None;
    let mut after_copy = false;
    let mut out = Vec::with_capacity(tokens.len());
    for t in tokens {
        if matches!(&t.kind, TokenKind::Word(w) if w == "realise") {
            realise_line = Some(t.loc.line);
        }
        let on_line = realise_line == Some(t.loc.line);
        let was_copy = std::mem::take(&mut after_copy);
        if on_line && matches!(&t.kind, TokenKind::Named(k) if k == "copy") {
            after_copy = true;
        } else if on_line && was_copy && matches!(t.kind, TokenKind::BareNumber) {
            {
                let written = t
                    .loc
                    .line
                    .checked_sub(1)
                    .and_then(|l| usize::try_from(l).ok())
                    .and_then(|l| lines.get(l))
                    .map(|text| {
                        let from = usize::try_from(t.loc.col.saturating_sub(1)).unwrap_or(0);
                        let to = usize::try_from(t.loc.end_col.saturating_sub(1)).unwrap_or(0);
                        text.chars()
                            .skip(from)
                            .take(to.saturating_sub(from))
                            .collect::<String>()
                    });
                if let Some(value) = written.and_then(|w| w.trim().parse::<f64>().ok()) {
                    problems
                        .retain(|p| !(matches!(p.kind, ProblemKind::BareNumber) && p.loc == t.loc));
                    out.push(Token {
                        kind: TokenKind::Literal(Literal {
                            value: Some(value),
                            unit: Unit::Off,
                            diameter: false,
                        }),
                        loc: t.loc,
                    });
                    continue;
                }
            }
        }
        out.push(t);
    }
    out
}

impl Machine<'_> {
    /// A side a brief's measure names, `part.face`, where `part` is no part
    /// of the design: the brief's part of that name (its last name, or its
    /// path after the product), through the one instance realising it
    /// (cad-core-058); `None` where the brief has no part of that name, or
    /// the side is no face of a box (then the design's part's interface).
    pub(super) fn realised_side(
        &self,
        part: &str,
        face: &str,
    ) -> Option<Result<super::Side, String>> {
        let concept = self.concept.as_ref()?;
        let named: Vec<&str> = concept
            .nodes
            .iter()
            .filter(|n| n.kind == "part")
            .map(|n| n.path.as_str())
            .filter(|p| {
                p.rsplit('.').next() == Some(part)
                    || p.split_once('.').is_some_and(|(_, rest)| rest == part)
            })
            .collect();
        let path = match named.as_slice() {
            [] => return None,
            [one] => *one,
            many => {
                return Some(Err(format!(
                    "`{part}.{face}`: `{part}` names {} parts of the brief ({}): write its path",
                    many.len(),
                    many.join(", ")
                )));
            }
        };
        // a side that is no face of a box is an interface of the design's
        // part of that name, read as before
        let f = super::Face::parse(face)?;
        let instances: Vec<&str> = self
            .realised
            .iter()
            .filter(|r| r.path == path)
            .flat_map(|r| r.instances.iter().map(|(i, _)| i.as_str()))
            .collect();
        Some(Ok(match instances.as_slice() {
            [] => super::Side::Waits(format!("`{path}` is not drawn: nothing realises it")),
            [one] => super::Side::Realised((*one).to_owned(), f),
            many => super::Side::Waits(format!(
                "`{path}` is {} off ({}): a measure is from one",
                many.len(),
                many.join(", ")
            )),
        }))
    }
}
