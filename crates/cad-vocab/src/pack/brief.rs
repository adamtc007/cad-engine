//! The brief (T8.10, cad-core-045; rulings on cad-core-044, 2026-12-02): a
//! design brief's statements, each a declaration — verb, subject, named
//! values — in a file of its own, brought into a design by `brief
//! "proa-brief.cad"`. The subject is a path, the product then its parts,
//! read after the verb as a word's name operand is (ruled 2026-10-19).
//!
//! The first slice holds two verbs. `define` states the product once
//! (`define proa :kind product`) or names a measure of it from a side of
//! one part to a side of another; `limit` bounds a measure at most or at
//! least a length, in the state `:when` names, else in every state the
//! design draws. The measures are the box round every instance
//! (`proa.external-envelope.length`, `.width`, `.height`: along x, across y,
//! up z in the design's frame) and what the brief defines.
//!
//! What is refused is refused at check: a path that is no path of the brief
//! or of the design, a bound that is not a length, a limit with no bound or
//! two. What cannot be told yet is not refused (Law 12): a part with no
//! instance, a placeholder's side not yet exposed or with no place (until
//! T8.8), a state the design does not draw. Those are the statement's
//! verdict, "not yet testable", with the reason; the build gives it.

use crate::check::{Machine, file_refusal};
use crate::lexicon::Lexicon;
use crate::problem::{Problem, ProblemKind};
use crate::reader;
use crate::reader::{Token, TokenKind};
use crate::types::{Literal, Loc, Ty, Unit};
use cad_board::api::assembly::{InstanceId, PartSource};
use cad_board::api::board::PartId;
use cad_board::api::core::{Hash, Ops};

/// The verbs of the first slice, each a statement's first word.
const VERBS: [&str; 2] = ["define", "limit"];

/// The product's measure every design has: the box round every instance.
const ENVELOPE: &str = "external-envelope";

/// The box's sides, by the axis each is along: length x, width y, height z.
const EXTENTS: [(&str, usize); 3] = [("length", 0), ("width", 1), ("height", 2)];

/// Which way a limit bounds its measure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    AtMost,
    AtLeast,
}

/// A statement as read from its line: the brief's own form checked, the
/// design not yet.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Draft {
    /// As written, its words one space apart.
    text: String,
    line: u32,
    verb: &'static str,
    subject: String,
    product: bool,
    from: Option<String>,
    to: Option<String>,
    bound: Option<(Bound, Option<f64>)>,
    when: Option<String>,
}

/// How the board reads a statement's measure.
#[derive(Clone, Debug, PartialEq)]
enum Reading {
    /// The whole's extent along an axis, 0 x, 1 y, 2 z.
    Extent(usize),
    /// Not yet: why.
    Unread(String),
}

/// A statement of the brief a design brings in, checked against the
/// design: what it says, the state it holds in, its bound, and how the
/// board reads its measure. The build gives it a verdict in each state.
#[derive(Clone, Debug, PartialEq)]
pub struct Statement {
    text: String,
    loc: Loc,
    when: Option<String>,
    bound: Option<(Bound, Option<f64>)>,
    reading: Reading,
}

impl Statement {
    /// The statement as written in the brief, its words one space apart.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Where the design brings the brief in (`brief "…"`).
    pub fn loc(&self) -> Loc {
        self.loc
    }

    /// The state `:when` names; `None` for every state the design draws.
    pub fn when(&self) -> Option<&str> {
        self.when.as_deref()
    }

    /// A limit's bound and its figure in mm (`None` where written `? mm`);
    /// `None` for a definition.
    pub fn bound(&self) -> Option<(Bound, Option<f64>)> {
        self.bound
    }

    /// The axis of the whole's extent the statement measures (0 x, 1 y,
    /// 2 z), or why the board cannot read its measure yet.
    pub fn reading(&self) -> Result<usize, &str> {
        match &self.reading {
            Reading::Extent(axis) => Ok(*axis),
            Reading::Unread(why) => Err(why),
        }
    }
}

/// The brief a design brings in: its file, where `brief` names it, and its
/// statements as read.
#[derive(Clone, Debug)]
pub(crate) struct Brought {
    file: String,
    at: Loc,
    drafts: Vec<Draft>,
}

impl Machine<'_> {
    /// `brief "<file>"`: the file's statements read and their form checked
    /// here; their paths are checked against the design once it is read
    /// whole (`resolve_brief`). Refused with why where the file is not a
    /// relative `.cad` path, was not read, or is not a brief, or where the
    /// design brings a second brief in.
    pub(crate) fn brief(&mut self, file: Option<(String, Loc)>, loc: Loc) {
        let refuse = |m: &mut Self, written: &str, why: String, place: Loc| {
            m.problem(
                ProblemKind::Brief {
                    file: written.to_owned(),
                    why,
                },
                place,
            );
        };
        let Some((file, at)) = file else {
            refuse(
                self,
                "",
                "write the file it reads after it, in quotes: `brief \"proa-brief.cad\"`"
                    .to_owned(),
                loc,
            );
            return;
        };
        if let Some(why) = file_refusal(&file, "brief") {
            refuse(self, &file, why, at);
            return;
        }
        if self.depth > 0 {
            refuse(
                self,
                &file,
                "a design brings its brief in, not a definition's body".to_owned(),
                loc,
            );
            return;
        }
        if let Some(first) = &self.brief {
            let why = format!("a design brings one brief in, and `{}` is in", first.file);
            refuse(self, &file, why, at);
            return;
        }
        let source = self.lex.library(&file);
        // read beside the design, as a library is, and hashed with it
        self.libraries
            .push((file.clone(), source.map(|s| Hash::of(s.as_bytes()))));
        let Some(source) = source else {
            refuse(
                self,
                &file,
                "it was not read: a brief is read beside the file that names it, when the file is checked or built"
                    .to_owned(),
                at,
            );
            return;
        };
        let read = reader::read(source);
        if let Some(p) = read.problems.first() {
            let why = format!("line {}: {}", p.loc.line, p.kind.message());
            refuse(self, &file, why, at);
            return;
        }
        let (drafts, refusals) = statements(&read.tokens, source, self.lex);
        for (line, why) in refusals {
            refuse(self, &file, format!("line {line}: {why}"), at);
        }
        self.brief = Some(Brought { file, at, drafts });
    }

    /// The brief's paths against the design read whole: each part a side is
    /// named on is a part of the design with one instance, and the side one
    /// it offers. A path to nothing is refused; what cannot be told yet (a
    /// part with no instance, a side a placeholder does not yet expose, a
    /// placeholder's side, which has no place until T8.8) is the statement's
    /// reason, given at the build as its verdict.
    pub(crate) fn resolve_brief(&mut self) {
        let Some(brought) = self.brief.clone() else {
            return;
        };
        let mut out: Vec<Statement> = Vec::new();
        let mut defined: Vec<(String, Reading)> = Vec::new();
        for d in &brought.drafts {
            if d.product {
                continue;
            }
            let reading = match (&d.from, &d.to) {
                (Some(from), Some(to)) => {
                    let mut why = Vec::new();
                    let mut placeholders = Vec::new();
                    let mut made = Vec::new();
                    for side in [from, to] {
                        match self.side_of(side) {
                            Ok(Side::Placeholder) => placeholders.push(format!("`{side}`")),
                            Ok(Side::Made) => made.push(format!("`{side}`")),
                            Ok(Side::Waits(reason)) => why.push(reason),
                            Err(refused) => self.problem(
                                ProblemKind::Brief {
                                    file: brought.file.clone(),
                                    why: format!("line {}: {refused}", d.line),
                                },
                                brought.at,
                            ),
                        }
                    }
                    let mut reasons = Vec::new();
                    match placeholders.as_slice() {
                        [] => {}
                        [one] => reasons.push(format!(
                            "{one} is a side of a placeholder, which has no place until T8.8"
                        )),
                        many => reasons.push(format!(
                            "{} are sides of placeholders, which have no place until T8.8",
                            many.join(" and ")
                        )),
                    }
                    if !made.is_empty() {
                        reasons.push(format!(
                            "{}: an instance's side has no place among the build's facts",
                            made.join(" and ")
                        ));
                    }
                    reasons.extend(why);
                    let reading = Reading::Unread(reasons.join("; "));
                    defined.push((d.subject.clone(), reading.clone()));
                    reading
                }
                (None, None) | (Some(_), None) | (None, Some(_)) => match extent_of(&d.subject) {
                    Some(axis) => Reading::Extent(axis),
                    None => defined.iter().find(|(n, _)| *n == d.subject).map_or_else(
                        || Reading::Unread(format!("`{}` is not read", d.subject)),
                        |(_, r)| r.clone(),
                    ),
                },
            };
            out.push(Statement {
                text: d.text.clone(),
                loc: brought.at,
                when: d.when.clone(),
                bound: d.bound,
                reading,
            });
        }
        self.statements = out;
    }

    /// A part's side as a brief names it, `part.side`: a placeholder's, a
    /// made part's, or one that waits (why); refused (why) where the design
    /// has no such part, the part more than one instance, or a made part no
    /// such side.
    fn side_of(&self, path: &str) -> Result<Side, String> {
        let Some((part, side)) = path.split_once('.') else {
            return Err(format!("`{path}` is no side: a side is `part.side`"));
        };
        let board = &self.board;
        let Some(id) = board
            .iter::<PartId>()
            .into_iter()
            .find(|p| board.get(*p).is_some_and(|x| x.name() == part))
        else {
            return Err(format!(
                "`{path}`: `{part}` is no part of this design (a path names a part, then its side)"
            ));
        };
        let instances: Vec<String> = board
            .iter::<InstanceId>()
            .into_iter()
            .filter(|i| board.part_of(*i) == Some(id))
            .filter_map(|i| board.get(i).map(|x| x.name().to_owned()))
            .collect();
        match instances.as_slice() {
            [] => {
                return Ok(Side::Waits(format!(
                    "`{part}` has no instance in this design"
                )));
            }
            [_] => {}
            many => {
                return Err(format!(
                    "`{path}`: `{part}` has {} instances ({}), and a brief names a part of one (Law 10: never a guess)",
                    many.len(),
                    many.join(", ")
                ));
            }
        }
        let Some(p) = board.get(id) else {
            return Err(format!("`{path}`: `{part}` is no part of this design"));
        };
        match p.source() {
            PartSource::Tbd { .. } => {
                let exposes = board
                    .exposed(id)
                    .into_iter()
                    .filter_map(|i| board.get(i).map(|x| x.offer().name))
                    .any(|n| n == side);
                if exposes {
                    Ok(Side::Placeholder)
                } else {
                    Ok(Side::Waits(format!(
                        "`{part}` does not expose `{side}` yet"
                    )))
                }
            }
            PartSource::Made { facts, file } => {
                let offers = facts
                    .as_ref()
                    .map(|f| f.interfaces.clone())
                    .or_else(|| self.offers.get(file.as_str()).cloned());
                match offers {
                    Some(o) if !o.iter().any(|x| x.name == side) => {
                        Err(format!("`{path}`: `{part}` offers no `{side}`"))
                    }
                    Some(_) | None => Ok(Side::Made),
                }
            }
        }
    }
}

/// A side a brief names, as the design holds it.
enum Side {
    Placeholder,
    Made,
    Waits(String),
}

/// The axis of `<product>.external-envelope.<side>`, if the path is one.
fn extent_of(path: &str) -> Option<usize> {
    let mut parts = path.split('.');
    let (_product, envelope, side) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || envelope != ENVELOPE {
        return None;
    }
    EXTENTS.iter().find(|(n, _)| *n == side).map(|(_, a)| *a)
}

/// Whether the tokens are a brief's (comments, and statements each opened
/// by one of its verbs): its tokens with the statements taken out, the
/// statements' form checked, each refusal a C0097 at its own place; `None`
/// for any other file. A brief checked alone has no design to hold its
/// paths against: those are checked where a design brings it in.
pub(crate) fn as_brief(
    tokens: &[Token],
    source: &str,
    lex: &Lexicon,
    problems: &mut Vec<Problem>,
) -> Option<Vec<Token>> {
    let first = tokens
        .iter()
        .find(|t| !matches!(t.kind, TokenKind::Comment(_)))?;
    if !matches!(&first.kind, TokenKind::Word(w) if VERBS.contains(&w.as_str())) {
        return None;
    }
    let (_, refusals) = statements(tokens, source, lex);
    for (line, why) in refusals {
        let at = tokens
            .iter()
            .find(|t| t.loc.line == line)
            .map_or(first.loc, |t| t.loc);
        problems.push(Problem::new(
            ProblemKind::Brief {
                file: String::new(),
                why: format!("line {line}: {why}"),
            },
            at,
        ));
    }
    Some(
        tokens
            .iter()
            .filter(|t| matches!(t.kind, TokenKind::Comment(_)))
            .cloned()
            .collect(),
    )
}

/// A brief's statements, one to a line, read and their form checked:
/// each as read, and each refusal by its line.
fn statements(tokens: &[Token], source: &str, lex: &Lexicon) -> (Vec<Draft>, Vec<(u32, String)>) {
    let lines: Vec<&str> = source.lines().collect();
    let mut drafts: Vec<Draft> = Vec::new();
    let mut refusals: Vec<(u32, String)> = Vec::new();
    let mut product: Option<String> = None;
    let words: Vec<&Token> = tokens
        .iter()
        .filter(|t| !matches!(t.kind, TokenKind::Comment(_)))
        .collect();
    let mut i = 0;
    while let Some(head) = words.get(i) {
        let line = head.loc.line;
        // the statement: every token on its line
        let mut end = i;
        while words.get(end).is_some_and(|t| t.loc.line == line) {
            end = end.saturating_add(1);
        }
        let toks = words.get(i..end).unwrap_or_default();
        i = end.max(i.saturating_add(1));
        match read_statement(toks, lex, product.as_deref(), &drafts) {
            Ok(mut d) => {
                d.text = written(&lines, toks);
                if d.product {
                    product = Some(d.subject.clone());
                }
                drafts.push(d);
            }
            Err(why) => refusals.push((line, why)),
        }
    }
    (drafts, refusals)
}

/// A statement's words as written, one space apart.
fn written(lines: &[&str], toks: &[&Token]) -> String {
    let (Some(first), Some(last)) = (toks.first(), toks.last()) else {
        return String::new();
    };
    let Some(text) = first
        .loc
        .line
        .checked_sub(1)
        .and_then(|l| usize::try_from(l).ok())
        .and_then(|l| lines.get(l))
    else {
        return String::new();
    };
    let from = usize::try_from(first.loc.col.saturating_sub(1)).unwrap_or(0);
    let to = usize::try_from(last.loc.end_col.saturating_sub(1)).unwrap_or(0);
    let span: String = text
        .chars()
        .skip(from)
        .take(to.saturating_sub(from))
        .collect();
    span.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One statement's tokens read: its verb, its subject, its named values,
/// each checked against the verb's signature and the brief so far.
fn read_statement(
    toks: &[&Token],
    lex: &Lexicon,
    product: Option<&str>,
    before: &[Draft],
) -> Result<Draft, String> {
    let shape = "a brief holds statements, one to a line, each a verb (`define`, `limit`), its subject and its named values; and comments";
    let Some(TokenKind::Word(verb)) = toks.first().map(|t| &t.kind) else {
        return Err(shape.to_owned());
    };
    let Some(verb) = VERBS.iter().copied().find(|v| v == verb) else {
        return Err(format!("`{verb}` is no verb of a brief: {shape}"));
    };
    let Some(entry) = lex.get(verb) else {
        return Err(format!("`{verb}` is not in the lexicon"));
    };
    let Some(TokenKind::Word(subject)) = toks.get(1).map(|t| &t.kind) else {
        return Err(format!(
            "`{verb}` names its subject after it, a path, the product then its parts: `{}`",
            entry.example
        ));
    };
    let mut d = Draft {
        text: String::new(),
        line: toks.first().map_or(0, |t| t.loc.line),
        verb,
        subject: subject.clone(),
        product: false,
        from: None,
        to: None,
        bound: None,
        when: None,
    };
    let mut seen: Vec<String> = Vec::new();
    let mut k = 2;
    while let Some(t) = toks.get(k) {
        let TokenKind::Named(key) = &t.kind else {
            return Err(format!(
                "`{verb}` takes its subject, then named values: `{}`",
                entry.example
            ));
        };
        let keys: Vec<String> = entry
            .signature
            .named
            .iter()
            .chain(&entry.optional)
            .map(|p| format!(":{}", p.label))
            .collect();
        let Some(param) = entry
            .signature
            .named
            .iter()
            .chain(&entry.optional)
            .find(|p| p.label == *key)
        else {
            return Err(format!(
                "`{verb}` takes no `:{key}`; it takes {}",
                keys.join(", ")
            ));
        };
        if seen.contains(key) {
            return Err(format!("`:{key}` is given twice"));
        }
        seen.push(key.clone());
        let value = toks.get(k.saturating_add(1)).map(|v| &v.kind);
        k = k.saturating_add(2);
        match (param.ty, value) {
            (Ty::Length, Some(TokenKind::Literal(l))) if l.ty() == Ty::Length => {
                let b = if key == "at-most" {
                    Bound::AtMost
                } else {
                    Bound::AtLeast
                };
                if d.bound.is_some() {
                    return Err(
                        "a limit has one bound, `:at-most` or `:at-least`; a range is two limits"
                            .to_owned(),
                    );
                }
                d.bound = Some((b, l.value));
            }
            (Ty::Length, Some(TokenKind::Literal(l))) => {
                return Err(format!(
                    "`:{key}` is a length, a figure in mm (`2550 mm`), not {}",
                    unit_of(*l)
                ));
            }
            (Ty::Length, _) => {
                return Err(format!(
                    "`:{key}` is a length, a figure with its unit (`2550 mm`)"
                ));
            }
            (Ty::NounKind, Some(TokenKind::Word(n))) if n == "product" => d.product = true,
            (Ty::Side, Some(TokenKind::Word(n))) if key == "from" => d.from = Some(n.clone()),
            (Ty::Side, Some(TokenKind::Word(n))) => d.to = Some(n.clone()),
            (Ty::State, Some(TokenKind::Word(n))) => d.when = Some(n.clone()),
            (ty, _) => {
                return Err(format!(
                    "`:{key}` names a {}{}",
                    ty.name(),
                    ty.names()
                        .map(|ns| format!(": {}", ns.join(", ")))
                        .unwrap_or_default()
                ));
            }
        }
    }
    let unknown = |what: &str| format!("`{}` is no path of this brief: {what}", d.subject);
    let named = |p: &str| {
        format!(
            "the product's `{p}.{ENVELOPE}.length`, `.width` or `.height`, or a measure `define` names under `{p}`"
        )
    };
    match verb {
        "define" if d.product => {
            if d.subject.contains('.') {
                return Err(format!(
                    "the product is one name, not a path: `define {} :kind product`",
                    d.subject.split('.').next().unwrap_or_default()
                ));
            }
            if let Some(p) = product {
                return Err(format!("the product is stated once, and it is `{p}`"));
            }
            if d.from.is_some() || d.to.is_some() {
                return Err("the product is named, not measured: no `:from` or `:to`".to_owned());
            }
        }
        "define" => {
            let Some(p) = product else {
                return Err("state the product first, once: `define proa :kind product`".to_owned());
            };
            let (Some(from), Some(to)) = (&d.from, &d.to) else {
                return Err(
                    "a measure is defined from a side of one part to a side of another: `:from hull-body.lee-side :to ama.outer-side`"
                        .to_owned(),
                );
            };
            let name = d
                .subject
                .strip_prefix(p)
                .and_then(|r| r.strip_prefix('.'))
                .filter(|n| !n.is_empty() && !n.contains('.'));
            match name {
                None => {
                    return Err(format!(
                        "a measure is the product's, one name under it: `{p}.sailing-beam`"
                    ));
                }
                Some(ENVELOPE) => {
                    return Err(format!(
                        "`{ENVELOPE}` is the box round every instance, not defined"
                    ));
                }
                Some(_) => {}
            }
            if before.iter().any(|b| b.subject == d.subject) {
                return Err(format!("`{}` is defined twice", d.subject));
            }
            for side in [from, to] {
                let parts: Vec<&str> = side.split('.').collect();
                if parts.len() != 2 || parts.iter().any(|s| s.is_empty()) {
                    return Err(format!(
                        "`{side}` is no side: a side is a part, then the side it exposes (`hull-body.lee-side`)"
                    ));
                }
            }
        }
        _ => {
            let Some(p) = product else {
                return Err("state the product first, once: `define proa :kind product`".to_owned());
            };
            if d.bound.is_none() {
                return Err("a limit has a bound: `:at-most` or `:at-least` a length".to_owned());
            }
            let root = d.subject.split('.').next().unwrap_or_default();
            if root != p {
                return Err(unknown(&named(p)));
            }
            let measured = extent_of(&d.subject).is_some()
                || before
                    .iter()
                    .any(|b| b.verb == "define" && !b.product && b.subject == d.subject);
            if !measured {
                return Err(unknown(&named(p)));
            }
        }
    }
    Ok(d)
}

/// A literal's kind, as a refusal names it.
fn unit_of(l: Literal) -> &'static str {
    match l.unit {
        Unit::Mm => "a diameter",
        Unit::Deg => "an angle",
        Unit::Off => "a count",
        Unit::Ratio => "a scale",
        Unit::Density => "a density",
    }
}
