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
pub(super) fn as_written(line: &str, t: &Token) -> String {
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

/// One statement of a flat brief, as the printer holds it.
struct Line {
    verb: String,
    subject: String,
    /// Each named value: its key, and its values as written.
    items: Vec<(String, Vec<String>)>,
    /// The path a statement inside it is named from.
    path: String,
    /// What it sits inside, by index; `None` at the product's level.
    encloser: Option<usize>,
    /// The name it is written by inside its encloser; `None` where it is
    /// about its encloser itself, or a joining connection's end in full.
    name: Option<String>,
    /// The comment written on its own line after it.
    trailing: Option<String>,
    /// The blank and comment lines written before it, as written.
    before: Vec<String>,
}

/// A brief printed in the other form: the text, and each statement the
/// nested print moved from its written place, by its flat line.
pub(crate) struct Printed {
    pub(crate) text: String,
    pub(crate) moved: Vec<String>,
    /// Each use of `:allows` left as written, its line and why
    /// (cad-core-110).
    pub(crate) left: Vec<String>,
}

/// The statements and the lines between them of a flat source: each
/// statement's line, and the blank and comment lines after the last.
fn lines_of(source: &str) -> (Vec<Line>, Vec<String>) {
    let read = crate::reader::read(source);
    let text: Vec<&str> = source.lines().collect();
    let mut out: Vec<Line> = Vec::new();
    let mut between: Vec<String> = Vec::new();
    let mut by: std::collections::BTreeMap<u32, Vec<&Token>> = std::collections::BTreeMap::new();
    for t in read.tokens() {
        by.entry(t.loc.line).or_default().push(t);
    }
    for (i, written) in text.iter().enumerate() {
        let line = u32::try_from(i).unwrap_or(u32::MAX).saturating_add(1);
        let toks: Vec<&Token> = by.get(&line).cloned().unwrap_or_default();
        let words: Vec<&&Token> = toks
            .iter()
            .filter(|t| !matches!(t.kind, TokenKind::Comment(_)))
            .collect();
        let comment = toks.iter().find_map(|t| match &t.kind {
            TokenKind::Comment(c) => Some(c.clone()),
            TokenKind::Word(_)
            | TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Text(_)
            | TokenKind::Stack(_)
            | TokenKind::Open(_)
            | TokenKind::Close
            | TokenKind::DefStart
            | TokenKind::DefEnd => None,
        });
        let (Some(verb), Some(subject)) = (words.first(), words.get(1)) else {
            between.push(written.trim().to_owned());
            continue;
        };
        let mut items: Vec<(String, Vec<String>)> = Vec::new();
        for t in words.iter().skip(2) {
            match (&t.kind, items.last_mut()) {
                (TokenKind::Named(k), _) => items.push((k.clone(), Vec::new())),
                (_, Some((_, values))) => values.push(as_written(written, t)),
                (_, None) => items.push((String::new(), vec![as_written(written, t)])),
            }
        }
        out.push(Line {
            verb: as_written(written, verb),
            subject: as_written(written, subject),
            items,
            path: String::new(),
            encloser: None,
            name: None,
            trailing: comment,
            before: std::mem::take(&mut between),
        });
    }
    (out, between)
}

/// Each statement's place: its own path, what it sits inside and the name
/// it is written by there (the design of cad-core-102, answers 2 and 3).
fn place(lines: &mut [Line]) {
    let product = lines.first().map(|l| l.subject.clone()).unwrap_or_default();
    let mut makers: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for i in 0..lines.len() {
        let Some(l) = lines.get(i) else { continue };
        let value = |k: &str| {
            l.items
                .iter()
                .find(|(key, _)| key == k)
                .and_then(|(_, v)| v.first().cloned())
        };
        let joins = l.verb == "connect" && value("to").is_some();
        let (path, encloser, name) = if i == 0 {
            (l.subject.clone(), None, None)
        } else if joins {
            let path = value("as").map_or_else(|| l.subject.clone(), |a| format!("{product}.{a}"));
            (path, None, None)
        } else if let Some(m) = makers.get(&l.subject).filter(|_| l.verb != "define") {
            (l.subject.clone(), Some(*m), None)
        } else {
            let mut found = None;
            let mut prefix = l.subject.as_str();
            while let Some((p, _)) = prefix.rsplit_once('.') {
                if let Some(m) = makers.get(p).filter(|_| p != product) {
                    found = Some((*m, p.len()));
                    break;
                }
                prefix = p;
            }
            match found {
                Some((m, n)) => {
                    let name = l.subject.get(n.saturating_add(1)..).unwrap_or_default();
                    (l.subject.clone(), Some(m), Some(name.to_owned()))
                }
                None => {
                    let name = l
                        .subject
                        .strip_prefix(&format!("{product}."))
                        .map(str::to_owned);
                    (l.subject.clone(), None, name)
                }
            }
        };
        // at most five deep: below that, named from the fifth's encloser
        let (encloser, name) = shallow(lines, encloser, name, &l.subject);
        if l.verb == "define" || joins {
            makers.entry(path.clone()).or_insert(i);
        }
        if let Some(placed) = lines.get_mut(i) {
            placed.path = path;
            placed.encloser = encloser;
            placed.name = name;
        }
    }
}

/// A place no deeper than five: where the encloser sits at the fifth level
/// already, the statement sits in the encloser's encloser, named from it.
fn shallow(
    lines: &[Line],
    encloser: Option<usize>,
    name: Option<String>,
    subject: &str,
) -> (Option<usize>, Option<String>) {
    let depth = |mut at: Option<usize>| {
        let mut n = 0usize;
        while let Some(i) = at {
            n = n.saturating_add(1);
            at = lines.get(i).and_then(|l| l.encloser);
        }
        n
    };
    let mut at = encloser;
    while depth(at) >= DEPTH {
        at = at.and_then(|i| lines.get(i)).and_then(|l| l.encloser);
    }
    if at == encloser {
        return (encloser, name);
    }
    let from = at.and_then(|i| lines.get(i)).map(|l| l.path.as_str());
    let named = match from {
        Some(p) => subject.get(p.len().saturating_add(1)..).map(str::to_owned),
        None => subject.split_once('.').map(|(_, n)| n.to_owned()),
    };
    (at, named)
}

/// A statement's named values, each group bracketed: a head whose
/// companions follow it, or whose value is a direction and its distance
/// (`(about length 90 deg)`), is one group with its companions.
fn values(items: &[(String, Vec<String>)], groups: &[(String, Vec<String>)]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while let Some((key, vals)) = items.get(i) {
        let item = |(k, v): &(String, Vec<String>)| {
            let mut s = if k.is_empty() {
                String::new()
            } else {
                format!(":{k}")
            };
            for x in v {
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(x);
            }
            s
        };
        let takes = groups.iter().find(|(h, _)| h == key).map(|(_, t)| t);
        let mut j = i.saturating_add(1);
        if let Some(takes) = takes {
            let mut used: Vec<&str> = Vec::new();
            while let Some((k, _)) = items.get(j) {
                if !takes.contains(k) || used.contains(&k.as_str()) {
                    break;
                }
                used.push(k);
                j = j.saturating_add(1);
            }
        }
        let grouped = takes.is_some() && (j > i.saturating_add(1) || vals.len() > 1);
        if grouped {
            let mut g = format!("({key}");
            for v in vals {
                g.push(' ');
                g.push_str(v);
            }
            for it in items.get(i.saturating_add(1)..j).unwrap_or_default() {
                g.push(' ');
                g.push_str(&item(it));
            }
            g.push(')');
            out.push(g);
        } else {
            j = i.saturating_add(1);
            out.push(item(&(key.clone(), vals.clone())));
        }
        i = j;
    }
    out.join(" ")
}

/// The indices of the longest run of `seq` in increasing order: the
/// statements that keep their written place.
fn kept(seq: &[usize]) -> Vec<usize> {
    let mut tails: Vec<usize> = Vec::new();
    let mut prev: Vec<Option<usize>> = vec![None; seq.len()];
    for (i, v) in seq.iter().enumerate() {
        let at = tails.partition_point(|&t| seq.get(t).is_some_and(|x| x < v));
        if at > 0
            && let Some(p) = prev.get_mut(i)
        {
            *p = tails.get(at.saturating_sub(1)).copied();
        }
        if at == tails.len() {
            tails.push(i);
        } else if let Some(t) = tails.get_mut(at) {
            *t = i;
        }
    }
    let mut out = Vec::new();
    let mut at = tails.last().copied();
    while let Some(i) = at {
        if let Some(v) = seq.get(i) {
            out.push(*v);
        }
        at = prev.get(i).copied().flatten();
    }
    out.reverse();
    out
}

/// A `:rests-on`'s sections as written: `"27.2, 28.3"`.
fn sections_of(values: &[String]) -> Vec<String> {
    values
        .iter()
        .flat_map(|v| v.trim_matches('"').split(','))
        .map(|x| x.trim().to_owned())
        .filter(|x| !x.is_empty())
        .collect()
}

/// What each statement inherits by its path (rulings on cad-core-102,
/// question 2; cad-core-109), as the reader finds it: the sections of the
/// nearest maker its path is under, as that one names or inherits them;
/// what a statement naming its own would inherit, so the printer can leave
/// out a `:rests-on` that says no more.
fn inherited(lines: &[Line], product: &str) -> Vec<Vec<String>> {
    let mut makers: std::collections::HashMap<&str, Vec<String>> = std::collections::HashMap::new();
    let mut out = Vec::with_capacity(lines.len());
    for (i, l) in lines.iter().enumerate() {
        if i == 0 {
            out.push(Vec::new());
            continue;
        }
        let makes =
            l.verb == "define" || (l.verb == "connect" && l.items.iter().any(|(k, _)| k == "to"));
        let path = l.path.as_str();
        let mut at = if makes {
            path.rsplit_once('.').map_or("", |(p, _)| p)
        } else {
            path
        };
        let mut found: Vec<String> = Vec::new();
        while !at.is_empty() && at != product {
            if let Some(s) = makers.get(at) {
                found.clone_from(s);
                break;
            }
            at = at.rsplit_once('.').map_or("", |(p, _)| p);
        }
        let own: Vec<String> = l
            .items
            .iter()
            .filter(|(k, _)| k == "rests-on")
            .flat_map(|(_, v)| sections_of(v))
            .collect();
        if makes {
            makers
                .entry(path)
                .or_insert_with(|| if own.is_empty() { found.clone() } else { own });
        }
        out.push(found);
    }
    out
}

/// The makers each statement names, by index (rulings on cad-core-103):
/// a value that is a maker's path, and the state a `:when` names, by its
/// last name or its path under the root, as the reader finds it.
fn references(lines: &[Line]) -> Vec<Vec<usize>> {
    let product = lines
        .first()
        .map(|l| l.subject.as_str())
        .unwrap_or_default();
    let mut makers: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut states: Vec<(usize, &str)> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let joins = l.verb == "connect" && l.items.iter().any(|(k, _)| k == "to");
        if l.verb == "define" || joins {
            makers.entry(l.path.as_str()).or_insert(i);
        }
        let kind = l
            .items
            .iter()
            .find(|(k, _)| k == "kind")
            .and_then(|(_, v)| v.first());
        if l.verb == "define" && kind.is_some_and(|k| k == "state") {
            states.push((i, l.path.as_str()));
        }
    }
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let mut out: Vec<usize> = Vec::new();
            // a joining connection's first end is its subject, a maker
            // named as its `:to` is (cad-core-109: an interface serving a
            // joint of its own part puts the joint before that part)
            if let Some(m) = makers.get(l.subject.as_str()) {
                out.push(*m);
            }
            for (k, vals) in &l.items {
                for v in vals {
                    if k == "when" {
                        let by_name: Vec<usize> = states
                            .iter()
                            .filter(|(_, p)| p.rsplit('.').next() == Some(v.as_str()))
                            .map(|(s, _)| *s)
                            .collect();
                        let full = format!("{product}.{v}");
                        out.extend(if by_name.is_empty() {
                            states
                                .iter()
                                .filter(|(_, p)| *p == full)
                                .map(|(s, _)| *s)
                                .collect()
                        } else {
                            by_name
                        });
                    } else if let Some(m) = makers.get(v.as_str()) {
                        out.push(*m);
                    }
                }
            }
            out.retain(|m| *m != i);
            out.sort_unstable();
            out.dedup();
            out
        })
        .collect()
}

/// One sibling to come before another (rulings on cad-core-103): under
/// `parent` (`None` the product's level), `first` holds a maker that a
/// statement in `then` names; `by` names `maker`.
struct Before {
    parent: Option<usize>,
    first: usize,
    then: usize,
    by: usize,
    maker: usize,
}

/// Each reference as the order of two siblings: the maker's and the
/// namer's, under the encloser they share. A maker that encloses what names
/// it comes first anyway.
fn precedence(lines: &[Line], named: &[Vec<usize>]) -> Vec<Before> {
    let chain = |mut i: usize| {
        let mut c = vec![i];
        while let Some(e) = lines.get(i).and_then(|l| l.encloser) {
            c.push(e);
            i = e;
        }
        c
    };
    let mut out = Vec::new();
    for (r, makers) in named.iter().enumerate() {
        let cr = chain(r);
        for m in makers {
            let cm = chain(*m);
            if cr.contains(m) || cm.contains(&r) {
                continue;
            }
            let common = cm.iter().find(|x| cr.contains(x)).copied();
            let below = |c: &[usize]| match common {
                Some(p) => c
                    .iter()
                    .position(|x| *x == p)
                    .and_then(|at| at.checked_sub(1).and_then(|k| c.get(k)).copied()),
                None => c.last().copied(),
            };
            if let (Some(first), Some(then)) = (below(&cm), below(&cr)) {
                out.push(Before {
                    parent: common,
                    first,
                    then,
                    by: r,
                    maker: *m,
                });
            }
        }
    }
    out
}

/// Why a line is printed after, at the margin, outside its parent.
enum Lift {
    /// A ring: no order of these siblings puts each maker before what names
    /// it.
    Ring(Vec<usize>),
    /// Following its maker would move the layout's start, this part's line,
    /// from first among the sized parts (rulings on cad-core-108).
    Start(usize),
}

/// The layout's start where no `:datum` is stated (rulings on
/// cad-core-108): the starting part's line and each line it sits inside,
/// and its own line; and for each line, whether it is or holds a sized
/// part.
struct Pin {
    chain: Vec<usize>,
    start: usize,
}

/// Siblings in an order where each maker comes before what names it, the
/// earliest written first wherever there is a choice, and no sibling that
/// is or holds a sized part before the one that holds the layout's start
/// (`pins`; rulings on cad-core-108); else the line to print after,
/// outside its parent, the maker it names, and why.
fn arrange(
    set: &[usize],
    parent: Option<usize>,
    edges: &[Before],
    pins: &[Pin],
    holds_sized: &[bool],
) -> Result<Vec<usize>, (usize, usize, Lift)> {
    let here: Vec<&Before> = edges
        .iter()
        .filter(|e| e.parent == parent && set.contains(&e.first) && set.contains(&e.then))
        .collect();
    if here.is_empty() {
        return Ok(set.to_vec());
    }
    // the sibling holding each start, and that start's line
    let anchors: Vec<(usize, usize)> = pins
        .iter()
        .filter_map(|p| {
            set.iter()
                .copied()
                .find(|x| p.chain.contains(x))
                .map(|a| (a, p.start))
        })
        .collect();
    let mut left: Vec<usize> = set.to_vec();
    let mut out: Vec<usize> = Vec::new();
    while !left.is_empty() {
        let blocked = |x: usize| {
            here.iter()
                .any(|e| e.then == x && e.first != x && left.contains(&e.first))
        };
        let held = |x: usize| {
            holds_sized.get(x).copied().unwrap_or(false)
                && anchors.iter().any(|(a, _)| *a != x && left.contains(a))
        };
        let free = left.iter().copied().find(|x| !blocked(*x) && !held(*x));
        // a start held back by a sibling still to come: the latest written
        // line inside it that names that sibling's maker goes to the margin
        let lift = || {
            anchors
                .iter()
                .filter(|(a, _)| left.contains(a))
                .find_map(|(a, start)| {
                    here.iter()
                        .filter(|e| e.then == *a && e.by != e.then && left.contains(&e.first))
                        .max_by_key(|e| e.by)
                        .map(|e| (e.by, e.maker, Lift::Start(*start)))
                })
        };
        let unheld = left.iter().copied().find(|x| !blocked(*x));
        match (free, unheld) {
            (Some(x), _) => {
                out.push(x);
                left.retain(|y| *y != x);
            }
            (None, Some(x)) => {
                if let Some(l) = lift() {
                    return Err(l);
                }
                // nothing to lift: the written order, each maker first
                out.push(x);
                left.retain(|y| *y != x);
            }
            (None, None) => {
                let ring: Vec<&&Before> = here
                    .iter()
                    .filter(|e| left.contains(&e.first) && left.contains(&e.then))
                    .collect();
                // the latest written of the ring's namers that sits inside
                // a sibling, so lifting it out takes its reference away
                let chosen = ring
                    .iter()
                    .filter(|e| e.by != e.then)
                    .max_by_key(|e| e.by)
                    .or_else(|| ring.iter().max_by_key(|e| e.by));
                let Some(e) = chosen else {
                    out.append(&mut left);
                    break;
                };
                let mut members: Vec<usize> = left
                    .iter()
                    .copied()
                    .filter(|x| {
                        ring.iter().any(|r| r.first == *x) && ring.iter().any(|r| r.then == *x)
                    })
                    .collect();
                members.sort_unstable();
                return Err((e.by, e.maker, Lift::Ring(members)));
            }
        }
    }
    Ok(out)
}

/// A flat brief printed nested (`--print nested`): every statement and path
/// as written, each statement inside the thing its path is under, in the
/// order of the tree, each node's own in the order written but that each
/// maker comes before what names it (rulings on cad-core-103; cad-core-105);
/// a line no order can place so, in a ring, printed after, at the margin
/// with its path from the product, the print saying which and why; the comments
/// each before the statement it preceded, or where that statement moved,
/// before the next that keeps its place. A nested brief is expanded first,
/// so it prints as the printer writes it.
pub(crate) fn nested(source: &str, lex: &Lexicon) -> Printed {
    let read = crate::reader::read(source);
    let expanded =
        expand(read.tokens(), source, lex).map_or_else(|| source.to_owned(), |x| x.source);
    // `:allows` in the form that replaces it (cad-core-110)
    let rewritten = super::rewrite::rewrite(&expanded, lex);
    let flat = rewritten.source;
    let (mut lines, after) = lines_of(&flat);
    place(&mut lines);
    let named = references(&lines);
    let product = lines.first().map(|l| l.subject.clone()).unwrap_or_default();
    // where no `:datum` is stated, each part the layout starts from and the
    // sized parts it is kept first among (rulings on cad-core-108)
    let checked = crate::check::check(&flat, lex);
    let (starts, sized): (Vec<String>, Vec<String>) = checked
        .concept()
        .filter(|c| c.datum.is_none())
        .map(|c| {
            let mut starts: Vec<String> = Vec::new();
            for a in &c.arrangements {
                if let Some(Ok((p, false))) = a.ground()
                    && !starts.contains(p)
                {
                    starts.push(p.clone());
                }
            }
            let sized = super::boxes::sized(c)
                .into_iter()
                .map(str::to_owned)
                .collect();
            (starts, sized)
        })
        .unwrap_or_default();
    let defined = |p: &str, ls: &[Line]| ls.iter().position(|l| l.verb == "define" && l.path == p);
    // each maker before what names it (the owner, 2026-12-16 22:52; rulings
    // on cad-core-103): siblings ordered so, keeping the written order
    // wherever they can; a line in a ring printed after, at the margin
    let mut lifted: Vec<String> = Vec::new();
    let (children, top) = loop {
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); lines.len()];
        let mut top: Vec<usize> = Vec::new();
        for (i, l) in lines.iter().enumerate().skip(1) {
            match l.encloser.and_then(|e| children.get_mut(e)) {
                Some(c) => c.push(i),
                None => top.push(i),
            }
        }
        let edges = precedence(&lines, &named);
        let chain = |mut i: usize| {
            let mut c = vec![i];
            while let Some(e) = lines.get(i).and_then(|l| l.encloser) {
                c.push(e);
                i = e;
            }
            c
        };
        let pins: Vec<Pin> = starts
            .iter()
            .filter_map(|p| defined(p, &lines))
            .map(|start| Pin {
                chain: chain(start),
                start,
            })
            .collect();
        let mut holds_sized = vec![false; lines.len()];
        for i in sized.iter().filter_map(|p| defined(p, &lines)) {
            for x in chain(i) {
                if let Some(h) = holds_sized.get_mut(x) {
                    *h = true;
                }
            }
        }
        let mut ring = None;
        let top = match arrange(&top, None, &edges, &pins, &holds_sized) {
            Ok(t) => t,
            Err(r) => {
                ring = Some(r);
                top
            }
        };
        for (p, c) in children.iter_mut().enumerate() {
            if ring.is_some() {
                break;
            }
            match arrange(c, Some(p), &edges, &pins, &holds_sized) {
                Ok(sorted) => *c = sorted,
                Err(r) => ring = Some(r),
            }
        }
        let Some((r, m, why)) = ring else {
            break (children, top);
        };
        // a line already at the margin cannot be taken further out
        let Some(l) = lines.get_mut(r).filter(|l| l.encloser.is_some()) else {
            break (children, top);
        };
        let path_of = |i: usize, ls: &[Line]| ls.get(i).map(|x| x.path.clone()).unwrap_or_default();
        let outside = l.encloser;
        l.encloser = None;
        l.name = l
            .subject
            .strip_prefix(&format!("{product}."))
            .map(str::to_owned);
        let (verb, subject) = (l.verb.clone(), l.subject.clone());
        let because = match why {
            Lift::Ring(members) => {
                let siblings: Vec<String> = members
                    .iter()
                    .map(|x| format!("`{}`", path_of(*x, &lines)))
                    .collect();
                format!(
                    "no order of {} puts each maker before what names it (a ring)",
                    siblings.join(" and ")
                )
            }
            Lift::Start(start) => format!(
                "it cannot follow its maker without moving `{}`, where the layout starts, from first among the sized parts (no `:datum` is stated)",
                path_of(start, &lines)
            ),
        };
        lifted.push(format!(
            "{verb} {subject}: printed after, at the margin outside `{}`, with its path from the product: it names `{}`, and {because}",
            outside.map_or_else(String::new, |o| path_of(o, &lines)),
            path_of(m, &lines),
        ));
    };
    let mut order: Vec<(usize, usize)> = vec![(0, 0)];
    fn walk(i: usize, depth: usize, children: &[Vec<usize>], order: &mut Vec<(usize, usize)>) {
        order.push((i, depth));
        for c in children.get(i).cloned().unwrap_or_default() {
            walk(c, depth.saturating_add(1), children, order);
        }
    }
    for t in &top {
        walk(*t, 0, &children, &mut order);
    }
    let seq: Vec<usize> = order.iter().map(|(i, _)| *i).collect();
    let keep = kept(&seq);
    // each statement's comments go before the first statement from it on that keeps its place
    let mut comments: Vec<Vec<String>> = vec![Vec::new(); lines.len()];
    let mut pending: Vec<String> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        pending.extend(l.before.iter().cloned());
        if keep.contains(&i)
            && let Some(c) = comments.get_mut(i)
        {
            c.append(&mut pending);
        }
    }
    pending.extend(after);
    let groups_of = |verb: &str| lex.get(verb).map(|e| e.groups.clone()).unwrap_or_default();
    let inherits = inherited(&lines, &product);
    let mut out: Vec<String> = Vec::new();
    let mut last: Option<usize> = None;
    let mut open: Vec<usize> = Vec::new();
    for (i, depth) in &order {
        let Some(l) = lines.get(*i) else { continue };
        // close what this statement is not inside
        while open.len() > *depth {
            open.pop();
            if let Some(s) = last.and_then(|n| out.get_mut(n)) {
                s.push(')');
            }
        }
        let indent = "  ".repeat(*depth);
        for c in comments.get(*i).into_iter().flatten() {
            out.push(if c.is_empty() {
                String::new()
            } else {
                format!("{indent}{c}")
            });
        }
        // what it inherits by its path is left out (rulings on cad-core-102,
        // question 2; cad-core-109)
        let items: Vec<(String, Vec<String>)> = l
            .items
            .iter()
            .filter(|(k, v)| {
                k != "rests-on"
                    || inherits
                        .get(*i)
                        .is_none_or(|h| h.is_empty() || *h != sections_of(v))
            })
            .cloned()
            .collect();
        let said = values(&items, &groups_of(&l.verb));
        let mut s = if *i == 0 {
            format!("{} {}", l.verb, l.subject)
        } else {
            let mut s = format!("{indent}({}", l.verb);
            let joins = l.encloser.is_none() && l.name.is_none() && l.verb == "connect";
            if joins {
                s.push(' ');
                s.push_str(&l.subject);
            } else if let Some(n) = &l.name {
                s.push(' ');
                s.push_str(n);
            }
            s
        };
        if !said.is_empty() {
            s.push(' ');
            s.push_str(&said);
        }
        out.push(s);
        last = Some(out.len().saturating_sub(1));
        if let Some(t) = &l.trailing
            && let Some(written) = last.and_then(|n| out.get_mut(n))
        {
            written.push_str(&format!(" \\ {t}"));
        }
        if *i != 0 {
            open.push(*i);
        }
    }
    while open.pop().is_some() {
        if let Some(s) = last.and_then(|n| out.get_mut(n)) {
            s.push(')');
        }
    }
    out.extend(pending);
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    let mut moved: Vec<String> = seq
        .iter()
        .filter(|i| !keep.contains(i))
        .filter_map(|i| lines.get(*i))
        .map(|l| format!("{} {}", l.verb, l.subject))
        .collect();
    moved.extend(lifted);
    Printed {
        text: format!("{}\n", out.join("\n")),
        moved,
        left: rewritten.left,
    }
}

/// A brief printed flat (`--print flat`): a nested brief's statements as it
/// expands them, one to a line in the order written, its comments in place
/// at the margin; a flat brief as it is; in either, `:allows` in the form
/// that replaces it, each use left as written listed (cad-core-110).
pub(crate) fn flat(source: &str, lex: &Lexicon) -> Printed {
    let read = crate::reader::read(source);
    let Some(x) = expand(read.tokens(), source, lex) else {
        let r = super::rewrite::rewrite(source, lex);
        return Printed {
            text: r.source,
            moved: Vec::new(),
            left: r.left,
        };
    };
    let mut out: Vec<String> = x.source.lines().map(|l| l.trim().to_owned()).collect();
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    let r = super::rewrite::rewrite(&format!("{}\n", out.join("\n")), lex);
    Printed {
        text: r.source,
        moved: Vec::new(),
        left: r.left,
    }
}
