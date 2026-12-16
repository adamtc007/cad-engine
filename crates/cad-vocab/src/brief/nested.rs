//! The brief written nested (row T9.7; the design of receipt cad-core-102,
//! answers 2 to 5; the rulings on cad-core-102 and its R2; build
//! cad-core-103). A front end to the flat reader, and its one seam: a nested
//! brief is expanded, line for line, into the flat statements the engine
//! reads today, each on the line its head is on, so every statement, path,
//! line and `said` text is as the flat form's.
//!
//! - The product's line stays flat and first; the file is the product.
//!   Every other statement opens with `(` and its verb, on its own line,
//!   indented two spaces for each statement it sits inside, at most five
//!   deep.
//! - A statement sits inside the thing its path is under. It names its
//!   subject from its encloser: by its own name (`(define sockets …)`
//!   inside `proa.beam.folding.pod-beam`), or by none where it is about the
//!   encloser itself (`(require :held …)` inside a freedom).
//! - A connection that joins two things (`:to`) sits at the product's
//!   level: its path is the product's and its `:as` name, and its ends are
//!   references written in full. Its own lines sit inside it.
//! - Every other name a statement holds is a reference, written in full.
//! - A value and its companions are one group, `(about height :tilted 45
//!   deg)`: the head's colon put back and the brackets dropped.
//!
//! The encloser is resolved here, before the engine: every statement
//! reaches it with its full path, and no state passes from one statement to
//! the next (Law 11; rulings on cad-core-102, question 3). The bracket and
//! the indent each say where a statement sits, and a file where they
//! disagree is refused: a misplaced `)` would otherwise re-parent what
//! follows under a new path, a silent re-bind (Law 10).

use super::VERBS;
use crate::lexicon::Lexicon;
use crate::reader::{Token, TokenKind};
use crate::types::Loc;

/// The deepest a statement sits inside the product's line (ruled on
/// cad-core-102, question 4): an interface of a part in an alternative of
/// an assembly in a module.
const DEPTH: usize = 5;

/// A nested brief expanded: the flat source, line for line, what is
/// refused by its line, and where each run of the flat source was written.
pub(super) struct Expanded {
    pub(super) source: String,
    pub(super) refusals: Vec<(u32, String)>,
    /// Each token written into the flat source: its line and column there,
    /// and where it is in the nested file.
    written: Vec<((u32, u32), Loc)>,
}

impl Expanded {
    /// Where a place in the flat source was written in the nested file.
    pub(super) fn written_at(&self, loc: Loc) -> Loc {
        self.written
            .iter()
            .find(|(at, _)| *at == (loc.line, loc.col))
            .map_or(loc, |(_, nested)| *nested)
    }
}

/// What a bracket opened.
enum Frame {
    /// A statement, its path: what a statement inside it is named from.
    Statement(String),
    /// A value and its companions.
    Group,
}

/// The statements' words, each line's, comments aside: (line, tokens).
fn by_line(tokens: &[Token]) -> Vec<(u32, Vec<&Token>)> {
    let mut out: Vec<(u32, Vec<&Token>)> = Vec::new();
    for t in tokens
        .iter()
        .filter(|t| !matches!(t.kind, TokenKind::Comment(_)))
    {
        match out.last_mut() {
            Some((line, toks)) if *line == t.loc.line => toks.push(t),
            Some(_) | None => out.push((t.loc.line, vec![t])),
        }
    }
    out
}

/// Whether a token is a bracket.
fn bracket(t: &Token) -> bool {
    matches!(t.kind, TokenKind::Open(_) | TokenKind::Close)
}

/// A brief's form: `None` where it is written flat, its statements one to
/// a line, each beginning with its verb; else the nested brief expanded.
/// A brief is nested where its second statement opens with a bracket.
pub(super) fn expand(tokens: &[Token], source: &str, lex: &Lexicon) -> Option<Expanded> {
    let lines = by_line(tokens);
    let second = lines.get(1)?;
    if !second.1.first().is_some_and(|t| bracket(t)) {
        return None;
    }
    let text: Vec<&str> = source.lines().collect();
    let mut out: Vec<String> = text.iter().map(|l| (*l).to_owned()).collect();
    let mut x = Expanded {
        source: String::new(),
        refusals: Vec::new(),
        written: Vec::new(),
    };
    let product = lines
        .first()
        .and_then(|(_, toks)| toks.get(1))
        .and_then(|t| match &t.kind {
            TokenKind::Word(w) => Some(w.clone()),
            TokenKind::Open(_)
            | TokenKind::Close
            | TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Text(_)
            | TokenKind::Comment(_)
            | TokenKind::Stack(_)
            | TokenKind::DefStart
            | TokenKind::DefEnd => None,
        })
        .unwrap_or_default();
    let mut stack: Vec<(Frame, u32)> = Vec::new();
    for (i, (line, toks)) in lines.iter().enumerate() {
        let at = usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX);
        let written = text.get(at).copied().unwrap_or_default();
        if i == 0 {
            if toks.iter().any(|t| bracket(t)) {
                x.refusals.push((
                    *line,
                    "the product's line stays flat and first, and the file is the product: `define proa :kind product`".to_owned(),
                ));
            }
            continue;
        }
        match statement(toks, written, &product, lex, &mut stack) {
            Ok(flat) => {
                let mut col: u32 = 1;
                let mut parts: Vec<String> = Vec::new();
                for (run, nested) in flat {
                    x.written.push(((*line, col), nested));
                    let n = u32::try_from(run.chars().count()).unwrap_or(u32::MAX);
                    col = col.saturating_add(n).saturating_add(1);
                    parts.push(run);
                }
                if let Some(l) = out.get_mut(at) {
                    *l = parts.join(" ");
                }
            }
            Err(why) => {
                x.refusals.push((*line, why));
                if let Some(l) = out.get_mut(at) {
                    l.clear();
                }
            }
        }
    }
    for (frame, line) in stack {
        if matches!(frame, Frame::Statement(_)) {
            x.refusals.push((
                line,
                "this statement's `(` is not closed: a statement closes after the last line inside it, `)` for each".to_owned(),
            ));
        }
    }
    x.source = out.join("\n");
    Some(x)
}

/// A token's text as written on its line.
fn as_written(line: &str, t: &Token) -> String {
    let from = usize::try_from(t.loc.col.saturating_sub(1)).unwrap_or(0);
    let to = usize::try_from(t.loc.end_col.saturating_sub(1)).unwrap_or(0);
    line.chars()
        .skip(from)
        .take(to.saturating_sub(from))
        .collect()
}

/// The path a statement inside the stack is named from: the innermost
/// statement's, else the product's.
fn encloser<'a>(stack: &'a [(Frame, u32)], product: &'a str) -> &'a str {
    stack
        .iter()
        .rev()
        .find_map(|(f, _)| match f {
            Frame::Statement(p) => Some(p.as_str()),
            Frame::Group => None,
        })
        .unwrap_or(product)
}

/// One nested line read: its flat statement as runs, each with where it is
/// written, or why it is refused. The stack is left as the line leaves it,
/// refused or not, so what follows is read in its place.
fn statement(
    toks: &[&Token],
    written: &str,
    product: &str,
    lex: &Lexicon,
    stack: &mut Vec<(Frame, u32)>,
) -> Result<Vec<(String, Loc)>, String> {
    let Some(head) = toks.first() else {
        return Err("an empty line".to_owned());
    };
    let line = head.loc.line;
    let depth = stack
        .iter()
        .filter(|(f, _)| matches!(f, Frame::Statement(_)))
        .count();
    let verb = match &head.kind {
        TokenKind::Open(v) if VERBS.contains(&v.as_str()) => v.clone(),
        TokenKind::Open(v) => {
            close_all(toks, stack, line);
            return Err(format!(
                "`({v}` opens a value inside a statement; a statement of a nested brief opens with `(` and its verb, on a line of its own: `(define …`"
            ));
        }
        TokenKind::Close => {
            close_all(toks, stack, line);
            return Err("a `)` closes on the line of the last statement it closes, never on a line of its own".to_owned());
        }
        TokenKind::Word(_)
        | TokenKind::Literal(_)
        | TokenKind::Choice(_)
        | TokenKind::BareNumber
        | TokenKind::Named(_)
        | TokenKind::Text(_)
        | TokenKind::Comment(_)
        | TokenKind::Stack(_)
        | TokenKind::DefStart
        | TokenKind::DefEnd => {
            return Err("a nested brief is nested throughout: each statement after the product's line opens with `(` and its verb (`(define …`), and a flat line is refused; one form to a file".to_owned());
        }
    };
    let mut refused: Option<String> = None;
    let indent = written.chars().take_while(|c| *c == ' ').count();
    if indent != depth.saturating_mul(2) {
        refused = Some(format!(
            "the line is indented {indent} spaces and sits inside {depth} statement{}: two spaces for each, so the indent and the brackets say one place",
            if depth == 1 { "" } else { "s" }
        ));
    }
    if depth >= DEPTH {
        refused.get_or_insert_with(|| format!(
            "a statement sits at most {DEPTH} deep; below that, name it with more than one name at the fifth (`(define <assembly>.<part> …)`)"
        ));
    }
    let outer = encloser(stack, product).to_owned();
    let mut k = 1;
    let joins = toks
        .iter()
        .any(|t| matches!(&t.kind, TokenKind::Named(n) if n == "to"));
    let (subject, path) = match toks.get(1).map(|t| &t.kind) {
        Some(TokenKind::Word(w)) if verb == "connect" && joins => {
            k = 2;
            if depth > 0 {
                refused.get_or_insert_with(|| format!(
                    "a connection that joins two things sits at the product's level: its path is the product's and its `:as` name (`{product}.<name>`), whatever it serves; write it at the margin"
                ));
            }
            if !w.starts_with(&format!("{product}.")) {
                refused.get_or_insert_with(|| format!(
                    "a connection's ends are references, written in full from the product: `{product}.…`"
                ));
            }
            let named = toks
                .windows(2)
                .find_map(|p| match (&p.first()?.kind, &p.get(1)?.kind) {
                    (TokenKind::Named(a), TokenKind::Word(n)) if a == "as" => Some(n.clone()),
                    _ => None,
                });
            let path = named.map_or_else(|| w.clone(), |n| format!("{product}.{n}"));
            (w.clone(), path)
        }
        Some(TokenKind::Word(w)) => {
            k = 2;
            if w == product || w.starts_with(&format!("{product}.")) {
                refused.get_or_insert_with(|| format!(
                    "`{w}` is written in full inside `{outer}`: a statement inside another names its subject from it (`({verb} {} …`); only references are written in full",
                    w.rsplit('.').next().unwrap_or(w)
                ));
            }
            let s = format!("{outer}.{w}");
            (s.clone(), s)
        }
        Some(_) | None => (outer.clone(), outer.clone()),
    };
    let named_at = if k == 2 {
        toks.get(1).map_or(head.loc, |t| t.loc)
    } else {
        head.loc
    };
    let mut runs: Vec<(String, Loc)> = vec![(verb.clone(), head.loc), (subject, named_at)];
    let groups = lex.get(&verb).map(|e| e.groups.clone()).unwrap_or_default();
    // the group open on this line: its head and the companions it takes
    let mut group: Option<&(String, Vec<String>)> = None;
    stack.push((Frame::Statement(path), line));
    let mut closed = false;
    for t in toks.iter().skip(k) {
        if closed && !matches!(t.kind, TokenKind::Close) {
            refused.get_or_insert_with(|| {
                "after a statement closes, its line holds only the `)`s of the statements it closes; a statement begins on its own line".to_owned()
            });
        }
        match &t.kind {
            TokenKind::Open(h) if VERBS.contains(&h.as_str()) => {
                refused.get_or_insert_with(|| {
                    format!("`({h}` opens a statement, and a statement begins on its own line")
                });
                stack.push((Frame::Statement(String::new()), line));
            }
            TokenKind::Open(h) => {
                if matches!(stack.last(), Some((Frame::Group, _))) {
                    refused.get_or_insert_with(|| {
                        format!("`({h}` is inside another value's group; a group holds a value and its companions, no other group")
                    });
                }
                group = groups.iter().find(|(g, _)| g == h);
                if group.is_none() {
                    refused.get_or_insert_with(|| {
                        let heads: Vec<String> =
                            groups.iter().map(|(g, _)| format!("`({g}`")).collect();
                        format!(
                            "`({h}` heads no group of `{verb}`{}: a value with no companion is written plain, `:{h} …`",
                            if heads.is_empty() {
                                ", which has none".to_owned()
                            } else {
                                format!(", whose groups are {}", heads.join(", "))
                            }
                        )
                    });
                }
                stack.push((Frame::Group, line));
                runs.push((format!(":{h}"), t.loc));
            }
            TokenKind::Named(c)
                if group.is_some_and(|(_, takes)| !takes.contains(c))
                    && matches!(stack.last(), Some((Frame::Group, _))) =>
            {
                if let Some((g, takes)) = group {
                    refused.get_or_insert_with(|| {
                        let said: Vec<String> = takes.iter().map(|one| format!("`:{one}`")).collect();
                        format!(
                            "`:{c}` is no companion of `({g}`, which takes {}: write it after the group closes",
                            if said.is_empty() { "none".to_owned() } else { said.join(", ") }
                        )
                    });
                }
                runs.push((as_written(written, t), t.loc));
            }
            TokenKind::Close => match stack.pop() {
                Some((Frame::Group, _)) => group = None,
                Some((Frame::Statement(_), _)) => closed = true,
                None => {
                    refused.get_or_insert_with(|| "a `)` here closes nothing".to_owned());
                }
            },
            TokenKind::Word(_)
            | TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Text(_)
            | TokenKind::Comment(_)
            | TokenKind::Stack(_)
            | TokenKind::DefStart
            | TokenKind::DefEnd => runs.push((as_written(written, t), t.loc)),
        }
    }
    while matches!(stack.last(), Some((Frame::Group, _))) {
        stack.pop();
        refused.get_or_insert_with(|| "a value's group closes on its own line".to_owned());
    }
    match refused {
        Some(why) => Err(why),
        None => Ok(runs),
    }
}

/// A refused line's brackets, kept so what follows is read in its place.
fn close_all(toks: &[&Token], stack: &mut Vec<(Frame, u32)>, line: u32) {
    for t in toks {
        match &t.kind {
            TokenKind::Open(h) if VERBS.contains(&h.as_str()) => {
                stack.push((Frame::Statement(String::new()), line));
            }
            TokenKind::Open(_) => stack.push((Frame::Group, line)),
            TokenKind::Close => {
                stack.pop();
            }
            TokenKind::Word(_)
            | TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Text(_)
            | TokenKind::Comment(_)
            | TokenKind::Stack(_)
            | TokenKind::DefStart
            | TokenKind::DefEnd => {}
        }
    }
    while matches!(stack.last(), Some((Frame::Group, _))) {
        stack.pop();
    }
}
