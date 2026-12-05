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
    /// fittings, which have a box of their own in the brief only where the
    /// connection says its envelope (cad-core-060).
    pub(crate) fn is_connection(&self) -> bool {
        self.kind == Realisable::Connection
    }
}

/// Whether a `realise` line is judged against a box: a part's or an
/// assembly's always; a connection's where the connection says its
/// envelope and the line names its fittings (cad-core-060). A connection
/// with no size has no box, and its line no verdict, as before.
fn boxed(c: &Concept, r: &Realised) -> bool {
    !r.is_connection()
        || (!r.instances.is_empty()
            && c.connections
                .iter()
                .any(|k| k.name == r.path && k.envelope().is_some()))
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

/// Figures are held against a box at 1e-3 mm, the board's length
/// tolerance, as a limit's are: an instance at its box's face is inside.
const BOX_TOL: f64 = 1e-3;

/// What one state's build gives the `realise` lines (cad-core-058; rulings
/// 1, 2 and 6 on cad-core-057): each realised instance held inside its box
/// at its place, in the brief's frame taken from the instance realising the
/// brief's first box; the alternative the realised paths lie under; the
/// paths nothing realises, and the instances realising no path, neither a
/// fault.
#[derive(Clone, Debug, PartialEq)]
pub struct Judged {
    frame: Result<[f64; 3], String>,
    root: String,
    verdicts: Vec<(String, super::FromBoxes, Option<String>)>,
    draws: Vec<String>,
    not_drawn: Vec<String>,
    unanswered: Vec<String>,
}

impl Judged {
    /// The brief's frame as the drawing's moved: brief = drawn + this, in
    /// mm; or why it is not taken.
    pub fn frame(&self) -> Result<[f64; 3], &str> {
        self.frame.as_ref().copied().map_err(String::as_str)
    }

    /// The brief's first box, and the instance realising it, as said.
    pub fn root(&self) -> &str {
        &self.root
    }

    /// Each realised instance's verdict, by its statement (`realise
    /// <box> :by <instance>`): met; not met, how far outside, and where
    /// (the reason); or not yet testable, why.
    pub fn verdicts(&self) -> &[(String, super::FromBoxes, Option<String>)] {
        &self.verdicts
    }

    /// The alternatives the realised paths lie under, each with how the
    /// brief holds it: what the design draws.
    pub fn draws(&self) -> &[String] {
        &self.draws
    }

    /// The paths of the brief nothing realises, a connection's copy by its
    /// number: not drawn, not a fault (Law 12).
    pub fn not_drawn(&self) -> &[String] {
        &self.not_drawn
    }

    /// The instances drawn in the state that realise no path: they answer
    /// to no path, not a fault.
    pub fn unanswered(&self) -> &[String] {
        &self.unanswered
    }
}

/// An axis's name as a drawing office says the size along it.
fn along(axis: usize) -> &'static str {
    match axis {
        0 => "along x",
        1 => "across y",
        _ => "up z",
    }
}

fn axis_name(axis: usize) -> &'static str {
    match axis {
        0 => "x",
        1 => "y",
        _ => "z",
    }
}

fn span(lo: [f64; 3], hi: [f64; 3], axes: &[usize]) -> String {
    axes.iter()
        .map(|a| {
            let l = lo.get(*a).copied().unwrap_or_default();
            let h = hi.get(*a).copied().unwrap_or_default();
            format!("{} {l:.0}..{h:.0}", axis_name(*a))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The `realise` lines of a design judged in one state (`None` where the
/// design draws none), against the brief's boxes for that state and the
/// alternative drawn, from the boxes of the instances drawn in it, each by
/// its name, its lower and upper corners in the drawing's frame, in mm.
pub fn judged(
    report: &crate::check::Report,
    state: Option<&str>,
    drawn: &[(&str, [f64; 3], [f64; 3])],
) -> Option<Judged> {
    let concept = report.concept()?;
    let realised = report.realised();
    if realised.is_empty() {
        return None;
    }
    // the alternatives drawn: those the realised paths lie under
    let alternatives: Vec<&super::Node> = concept
        .nodes
        .iter()
        .filter(|n| n.kind == "alternative")
        .collect();
    let mut taken: Vec<String> = Vec::new();
    for r in realised {
        for a in alternatives.iter().filter(|a| under(&r.path, &a.path)) {
            if !taken.contains(&a.path) {
                taken.push(a.path.clone());
            }
        }
    }
    let mut verdicts: Vec<(String, super::FromBoxes, Option<String>)> = Vec::new();
    let draws: Vec<String> = taken
        .iter()
        .map(|a| {
            let others: Vec<&str> = alternatives
                .iter()
                .filter(|o| super::parent_of(&o.path) == super::parent_of(a) && o.path != *a)
                .map(|o| o.path.rsplit('.').next().unwrap_or_default())
                .collect();
            let held = match concept
                .nodes
                .iter()
                .find(|n| n.path == *a)
                .and_then(|n| n.mark.clone())
            {
                Some(super::Mark::Chosen(_)) => " (chosen)".to_owned(),
                Some(super::Mark::Open(true)) => " (preferred)".to_owned(),
                Some(super::Mark::SetAside) => {
                    let chosen = alternatives
                        .iter()
                        .filter(|o| super::parent_of(&o.path) == super::parent_of(a))
                        .find_map(|o| match &o.mark {
                            Some(super::Mark::Chosen(why)) => Some(format!("{}: {why}", o.path)),
                            Some(super::Mark::Open(_) | super::Mark::SetAside) | None => None,
                        })
                        .unwrap_or_default();
                    format!(" (set aside: chosen {chosen})")
                }
                Some(super::Mark::Open(false)) | None => String::new(),
            };
            if others.is_empty() {
                format!("{a}{held}")
            } else {
                format!("{a}{held}; {} not drawn", others.join(", "))
            }
        })
        .collect();
    // what nothing realises: a node with nothing realised at or under it; a
    // connection's copy with nothing realising it
    let drawn_paths: Vec<&str> = realised.iter().map(|r| r.path.as_str()).collect();
    let mut not_drawn: Vec<String> = Vec::new();
    for n in concept
        .nodes
        .iter()
        .filter(|n| matches!(n.kind, "module" | "assembly" | "part" | "alternative"))
    {
        if !drawn_paths
            .iter()
            .any(|p| *p == n.path || under(p, &n.path))
        {
            not_drawn.push(n.path.clone());
        }
    }
    for k in &concept.connections {
        let copies = copies_of(concept, &k.name).unwrap_or(1);
        let lines: Vec<&Realised> = realised.iter().filter(|r| r.path == k.name).collect();
        if copies <= 1 {
            if lines.is_empty() {
                not_drawn.push(k.name.clone());
            }
        } else {
            for c in 1..=copies {
                if !lines.iter().any(|r| r.copy == Some(c)) {
                    not_drawn.push(format!("{}[{c}]", k.name));
                }
            }
        }
    }
    // what answers to no path
    let unanswered: Vec<String> = drawn
        .iter()
        .map(|(n, ..)| *n)
        .filter(|n| {
            !realised
                .iter()
                .any(|r| r.instances.iter().any(|(i, _)| i == n))
        })
        .map(str::to_owned)
        .collect();
    // an alternative drawn that the brief has set aside by `choose`: what
    // realises a path under it is not met, with the choice's reason (ruling
    // 3 on cad-core-058); `prefer` alone sets nothing aside
    let set_aside: Vec<(String, String)> = taken
        .iter()
        .filter_map(|a| {
            let node = concept.nodes.iter().find(|n| n.path == *a)?;
            if node.mark != Some(super::Mark::SetAside) {
                return None;
            }
            let (chosen, why) = alternatives
                .iter()
                .filter(|o| super::parent_of(&o.path) == super::parent_of(a))
                .find_map(|o| match &o.mark {
                    Some(super::Mark::Chosen(why)) => Some((o.path.as_str(), why.as_str())),
                    Some(super::Mark::Open(_) | super::Mark::SetAside) | None => None,
                })?;
            Some((
                a.clone(),
                format!("the brief set `{a}` aside: it chose `{chosen}`, because {why}"),
            ))
        })
        .collect();
    let aside_of = |path: &str| {
        set_aside
            .iter()
            .find(|(a, _)| under(path, a))
            .map(|(_, why)| why.clone())
    };
    // the brief's boxes in this state, with the alternatives drawn that it
    // has not set aside (in their place, the ones it chose)
    let want = state.unwrap_or("");
    let arrangement = concept
        .arrangements
        .iter()
        .filter(|a| a.state() == want)
        .find(|a| {
            taken
                .iter()
                .filter(|t| !set_aside.iter().any(|(s, _)| s == *t))
                .all(|t| a.taking().contains(t))
        });
    let states: Vec<&str> = concept
        .nodes
        .iter()
        .filter(|n| n.kind == "state")
        .map(|n| n.path.rsplit('.').next().unwrap_or_default())
        .collect();
    let Some(arrangement) = arrangement else {
        let why = match state {
            Some(s) if !states.contains(&s) => format!(
                "the brief has no state `{s}` (its states: {})",
                states.join(", ")
            ),
            Some(_) | None if !states.is_empty() => format!(
                "the design draws no state, and the brief's boxes stand in its states ({})",
                states.join(", ")
            ),
            Some(_) | None => "the brief places no box".to_owned(),
        };
        for r in realised.iter().filter(|r| boxed(concept, r)) {
            for (i, label) in &r.instances {
                let statement = format!("realise {label} :by {i}");
                verdicts.push(match aside_of(&r.path) {
                    Some(aside) => (statement, super::FromBoxes::SetAside, Some(aside)),
                    None => (
                        statement,
                        super::FromBoxes::NotYetTestable(why.clone()),
                        None,
                    ),
                });
            }
        }
        return Some(Judged {
            frame: Err(why),
            root: String::new(),
            verdicts,
            draws,
            not_drawn,
            unanswered,
        });
    };
    let boxes = arrangement.boxes();
    let box_of = |label: &str| {
        boxes
            .iter()
            .find(|(p, ..)| *p == label)
            .map(|(_, lo, hi)| (*lo, *hi))
    };
    let drawn_box = |name: &str| {
        drawn
            .iter()
            .find(|(n, ..)| *n == name)
            .map(|(_, lo, hi)| (*lo, *hi))
    };
    // the frame: from the instance realising the brief's first box
    let root_label = boxes.first().map_or("", |(p, ..)| *p);
    let root_instance = realised
        .iter()
        .flat_map(|r| r.instances.iter())
        .find(|(_, l)| l == root_label)
        .map(|(i, _)| i.as_str());
    let (frame, root) = match (root_instance, box_of(root_label)) {
        (Some(i), Some((blo, _))) => match drawn_box(i) {
            Some((dlo, _)) => (
                Ok([0, 1, 2].map(|a| {
                    blo.get(a).copied().unwrap_or_default()
                        - dlo.get(a).copied().unwrap_or_default()
                })),
                format!("`{i}`, realising `{root_label}`"),
            ),
            None => (
                Err(format!(
                    "`{i}`, realising `{root_label}`, has no box in this state"
                )),
                format!("`{i}`, realising `{root_label}`"),
            ),
        },
        (None, _) => (
            Err(format!(
                "nothing realises `{root_label}`, the brief's first box, which the frame is taken from"
            )),
            root_label.to_owned(),
        ),
        (Some(i), None) => (
            Err(format!("`{root_label}` has no box in this state")),
            format!("`{i}`, realising `{root_label}`"),
        ),
    };
    // a part carrying a connection made of fittings stands on them, whose
    // height the brief does not carry yet (ruling 7 on cad-core-057), where
    // the connection says no envelope (cad-core-060)
    let stands_on = |path: &str| -> Option<String> {
        concept
            .connections
            .iter()
            .filter(|k| k.envelope().is_none())
            .filter(|k| k.carriers.iter().any(|c| c.part == path))
            .find(|k| {
                realised
                    .iter()
                    .any(|r| r.path == k.name && !r.instances.is_empty())
            })
            .map(|k| format!(
                "it stands on `{}`'s fittings, whose height the brief does not carry yet (a connection's envelope follows)",
                k.name
            ))
    };
    for r in realised.iter().filter(|r| boxed(concept, r)) {
        // an assembly's instances are one box; a connection's fittings of
        // one copy are one box, its own (cad-core-060)
        let groups: Vec<(String, Vec<&str>)> =
            if r.kind == Realisable::Assembly || r.is_connection() {
                let label = r
                    .instances
                    .first()
                    .map(|(_, l)| l.clone())
                    .unwrap_or_default();
                vec![(label, r.instances.iter().map(|(i, _)| i.as_str()).collect())]
            } else {
                r.instances
                    .iter()
                    .map(|(i, l)| (l.clone(), vec![i.as_str()]))
                    .collect()
            };
        for (label, names) in groups {
            let statement = format!("realise {label} :by {}", names.join(" "));
            let not_yet = |why: String| {
                (
                    statement.clone(),
                    super::FromBoxes::NotYetTestable(why),
                    None,
                )
            };
            if let Some(aside) = aside_of(&r.path) {
                verdicts.push((statement, super::FromBoxes::SetAside, Some(aside)));
                continue;
            }
            let t = match &frame {
                Ok(t) => *t,
                Err(why) => {
                    verdicts.push(not_yet(why.clone()));
                    continue;
                }
            };
            let Some((blo, bhi)) = box_of(&label) else {
                // a connection's box not drawn says why by its closure
                let closed = arrangement
                    .closures()
                    .into_iter()
                    .find(|(k, _)| r.is_connection() && *k == r.path)
                    .and_then(|(_, c)| match c {
                        super::Closure::NotPlaced(why) => Some(why),
                        super::Closure::Released => Some("released in this state".to_owned()),
                        super::Closure::Places(_)
                        | super::Closure::Closes
                        | super::Closure::Gap(_)
                        | super::Closure::Misaligned(_) => None,
                    });
                let why = arrangement
                    .unplaced()
                    .iter()
                    .find(|(p, _)| *p == label || *p == r.path)
                    .map(|(_, why)| why.clone())
                    .or(closed)
                    .map_or_else(
                        || format!("`{label}` has no box in this state"),
                        |why| format!("`{label}` has no place: {why}"),
                    );
                verdicts.push(not_yet(why));
                continue;
            };
            // carried across a connection that allows a movement here: its
            // box cannot say where it stands (ruling 1 on cad-core-058)
            if let Some(why) = arrangement.free_to_move(&label) {
                verdicts.push(not_yet(why.to_owned()));
                continue;
            }
            let mut dlo = [f64::INFINITY; 3];
            let mut dhi = [f64::NEG_INFINITY; 3];
            let mut missing = None;
            for n in &names {
                match drawn_box(n) {
                    Some((lo, hi)) => {
                        for a in 0..3 {
                            if let (Some(l), Some(h), Some(x), Some(y)) =
                                (dlo.get_mut(a), dhi.get_mut(a), lo.get(a), hi.get(a))
                            {
                                *l = l.min(*x + t.get(a).copied().unwrap_or_default());
                                *h = h.max(*y + t.get(a).copied().unwrap_or_default());
                            }
                        }
                    }
                    None => missing = Some(*n),
                }
            }
            if let Some(n) = missing {
                verdicts.push(not_yet(format!(
                    "`{n}` has no box in this state (Law 12: never a guess)"
                )));
                continue;
            }
            // how far outside, axis by axis: the further of its two ends
            let out: Vec<(usize, f64)> = (0..3)
                .filter_map(|a| {
                    let below = blo.get(a)? - dlo.get(a)?;
                    let above = dhi.get(a)? - bhi.get(a)?;
                    let by = below.max(above);
                    (by > BOX_TOL).then_some((a, by))
                })
                .collect();
            if out.is_empty() {
                verdicts.push((statement, super::FromBoxes::Met(0.0), None));
                continue;
            }
            let worst = out.iter().map(|(_, b)| *b).fold(0.0, f64::max);
            let axes: Vec<usize> = out.iter().map(|(a, _)| *a).collect();
            let said = out
                .iter()
                .map(|(a, b)| format!("{b:.0} mm {}", along(*a)))
                .collect::<Vec<_>>()
                .join(" and ");
            let mut why = format!(
                "outside its box by {said} (drawn {}; box {})",
                span(dlo, dhi, &axes),
                span(blo, bhi, &axes)
            );
            if let Some(note) = stands_on(&r.path) {
                why.push_str("; ");
                why.push_str(&note);
            }
            verdicts.push((
                statement,
                super::FromBoxes::NotMet {
                    figure: worst,
                    by: worst,
                },
                Some(why),
            ));
        }
    }
    Some(Judged {
        frame,
        root,
        verdicts,
        draws,
        not_drawn,
        unanswered,
    })
}

/// What is drawn under a section of the product's V&S (cad-core-058; ruling
/// 6 on cad-core-057): each `realise` line of the design whose path rests on
/// a statement resting on the section (or on a section under it), or on a
/// module whose capability does, its own line or any line above it, a
/// connection's by the line that makes it; by its line in the design, as
/// written, with the part files its instances are made from (a placeholder
/// has none). Empty where the design realises nothing or nothing rests on
/// the section.
pub fn drawn_under(
    report: &crate::check::Report,
    section: &str,
) -> Vec<(u32, String, Vec<String>)> {
    use cad_board::api::assembly::PartSource;
    let Some(concept) = report.concept() else {
        return Vec::new();
    };
    let resting: Vec<&str> = concept
        .sources
        .iter()
        .filter(|x| x.rests_on(section))
        // a line that makes a connection is the connection's, not its
        // first end's
        .map(|x| x.connection.as_deref().unwrap_or(x.subject.as_str()))
        .collect();
    let board = report.board();
    let file_of = |instance: &str| -> Option<String> {
        let id = board
            .iter::<InstanceId>()
            .into_iter()
            .find(|i| board.get(*i).is_some_and(|x| x.name() == instance))?;
        let part = board.part_of(id)?;
        match board.get(part)?.source() {
            PartSource::Made { file, .. } => Some(file.clone()),
            PartSource::Tbd { .. } => None,
        }
    };
    report
        .realised()
        .iter()
        .filter(|r| resting.iter().any(|s| r.path == *s || under(&r.path, s)))
        .map(|r| {
            let mut files: Vec<String> =
                r.instances.iter().filter_map(|(i, _)| file_of(i)).collect();
            files.sort();
            files.dedup();
            (r.loc.line, r.text.clone(), files)
        })
        .collect()
}
