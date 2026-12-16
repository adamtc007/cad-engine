//! The library (T4.3 step 4; V&S Lexicon model, derived words: "defined once
//! and reused"): `library "shop.cad"` brings the definitions of a file of
//! its own into the design's scope by their names, from where it is
//! written. The file is read beside the design and handed in with the
//! lexicon; it holds definitions and nothing else, each refused as one of
//! the design's own would be. Its content is hashed as a part's is, and a
//! word it defines changes the steps it expands to, so what depends on a
//! changed definition changes its content hash and nothing else does.
//!
//! A library also holds named values (T7.0; the V&S gaps row "design-level
//! named values shared across files"): `let centre-height 150 mm`, a name
//! and one literal. Wherever the name is written after the `library` line,
//! in any file that brings the library in, it stands as that literal, by
//! the use's place — positional or a named value's — so a figure is
//! written once, and a changed `let` changes every step that read it.

use std::collections::HashMap;

use crate::check::{Machine, Mode, file_refusal};
use crate::problem::ProblemKind;
use crate::reader;
use crate::reader::{Token, TokenKind};
use crate::types::{Literal, Loc};
use cad_board::api::core::Hash;

impl Machine<'_> {
    /// `library "<file>"`: its definitions in scope by their names, served
    /// under the file's name; refused with why where the file is not a
    /// relative `.cad` path, was not read, holds anything but definitions,
    /// or defines a word already in scope here.
    pub(crate) fn library(&mut self, file: Option<(String, Loc)>, loc: Loc) {
        let refuse = |m: &mut Self, written: &str, why: String, place: Loc| {
            m.problem(
                ProblemKind::Library {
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
                "write the file it reads after it, in quotes: `library \"shop.cad\"`".to_owned(),
                loc,
            );
            return;
        };
        if let Some(why) = file_refusal(&file, "library") {
            refuse(self, &file, why, at);
            return;
        }
        if self.depth > 0 {
            refuse(
                self,
                &file,
                "a design brings a library in, not a definition's body".to_owned(),
                loc,
            );
            return;
        }
        if self.libraries.iter().any(|(f, _)| *f == file) {
            refuse(self, &file, "it is in scope already".to_owned(), at);
            return;
        }
        let source = self.lex.library(&file);
        self.libraries
            .push((file.clone(), source.map(|s| Hash::of(s.as_bytes()))));
        let Some(source) = source else {
            refuse(
                self,
                &file,
                "it was not read: a library is read beside the file that names it, when the file is checked or built"
                    .to_owned(),
                at,
            );
            return;
        };
        let read = reader::read(source);
        if let Some(p) = read.problems.first() {
            refuse(
                self,
                &file,
                format!("line {}: {}", p.loc.line, p.kind.message()),
                at,
            );
            return;
        }
        // its definitions, each checked as the design's own would be
        let mut sub = Machine::new(self.lex, Mode::Infer, HashMap::new());
        let lets = match lets_of(&read.tokens) {
            Ok(lets) => lets,
            Err((line, why)) => {
                refuse(self, &file, format!("line {line}: {why}"), at);
                return;
            }
        };
        let mut i = 0;
        while let Some(t) = read.tokens.get(i) {
            match &t.kind {
                TokenKind::Comment(_) => i = i.saturating_add(1),
                TokenKind::DefStart => i = sub.define(&read.tokens, i),
                // a named value: its name, its literal (read by `lets_of`)
                TokenKind::Word(w) if w == LET => i = i.saturating_add(3),
                TokenKind::Word(_)
                | TokenKind::Literal(_)
                | TokenKind::BareNumber
                | TokenKind::Named(_)
                | TokenKind::Text(_)
                | TokenKind::Stack(_)
                | TokenKind::Open(_)
                | TokenKind::Close
                | TokenKind::Choice(_)
                | TokenKind::DefEnd => {
                    refuse(
                        self,
                        &file,
                        format!(
                            "line {}: a library holds definitions and nothing else, but for named values (`let`)",
                            t.loc.line
                        ),
                        at,
                    );
                    return;
                }
            }
        }
        if let Some(p) = sub.problems.iter().find(|p| p.is_error()) {
            refuse(
                self,
                &file,
                format!("line {}: {}", p.loc.line, p.kind.message()),
                at,
            );
            return;
        }
        // its own warnings, once here: how many of each code, the detail in
        // the library's own check (cad-core-003 ruling 4)
        let mut codes: Vec<(&'static str, usize)> = Vec::new();
        for p in sub.problems.iter().filter(|p| !p.is_error()) {
            let code = p.kind.code();
            match codes.iter_mut().find(|(c, _)| *c == code) {
                Some((_, n)) => *n = n.saturating_add(1),
                None => codes.push((code, 1)),
            }
        }
        if !codes.is_empty() {
            self.problem(
                ProblemKind::LibraryWarnings {
                    file: file.clone(),
                    codes,
                },
                at,
            );
        }
        let pack = file
            .rsplit('/')
            .next()
            .and_then(|n| n.strip_suffix(".cad"))
            .unwrap_or(&file)
            .to_owned();
        for name in &sub.defined {
            let Some(def) = sub.defs.get(name) else {
                continue;
            };
            if self.lex.get(name).is_some()
                || self.defs.contains_key(name)
                || self.names.contains_key(name)
            {
                refuse(self, &file, format!("`{name}` is a word here already"), at);
                continue;
            }
            let mut def = (**def).clone();
            def.library = Some(pack.clone());
            self.defs.insert(name.clone(), std::rc::Rc::new(def));
            self.brought.push(name.clone());
        }
        for (name, _, line) in &lets {
            if self.lex.get(name).is_some()
                || self.defs.contains_key(name)
                || self.names.contains_key(name)
            {
                refuse(
                    self,
                    &file,
                    format!("line {line}: `{name}` is a word here already"),
                    at,
                );
            }
        }
    }
}

/// The word a library's named value is written with.
pub(crate) const LET: &str = "let";

/// A library's named value: its name, its literal and the line it is on.
pub(crate) type Let = (String, Literal, u32);

/// A library's named values, in written order; or the line and why one is
/// refused (a name and one literal each, a name given once).
pub(crate) fn lets_of(tokens: &[Token]) -> Result<Vec<Let>, (u32, String)> {
    let mut lets: Vec<Let> = Vec::new();
    let mut i = 0;
    while let Some(t) = tokens.get(i) {
        i = i.saturating_add(1);
        match &t.kind {
            TokenKind::Word(w) if w == LET => {}
            TokenKind::Word(_)
            | TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Text(_)
            | TokenKind::Comment(_)
            | TokenKind::Stack(_)
            | TokenKind::Open(_)
            | TokenKind::Close
            | TokenKind::DefStart
            | TokenKind::DefEnd => continue,
        }
        let line = t.loc.line;
        let named = match tokens.get(i).map(|n| &n.kind) {
            Some(TokenKind::Word(n)) if !n.contains('.') => n.clone(),
            _ => {
                return Err((
                    line,
                    "a `let` is a name and a literal: `let centre-height 150 mm`".to_owned(),
                ));
            }
        };
        let literal = match tokens.get(i.saturating_add(1)) {
            Some(Token {
                kind: TokenKind::Literal(l),
                loc,
            }) if loc.line == line => *l,
            _ => {
                return Err((
                    line,
                    format!(
                        "`let {named}` names a literal, a number with its unit, on its line: `let {named} 150 mm`"
                    ),
                ));
            }
        };
        if lets.iter().any(|(n, _, _)| *n == named) {
            return Err((line, format!("`{named}` is given twice")));
        }
        lets.push((named, literal, line));
        i = i.saturating_add(2);
    }
    Ok(lets)
}

/// The design's tokens with each library's named values in place: after a
/// `library "<file>"` line, a word that is one of the file's `let`s stands
/// as its literal, where the word is written. A library not read, or whose
/// `let`s are refused, brings none in (`library` says why); a name that is
/// a word of the lexicon stays that word; a name the design labels (`:as`,
/// a sketch's name) is refused where it is labelled and read as nothing
/// else (Law 10: never a silent re-bind).
pub(crate) fn with_lets(
    tokens: Vec<Token>,
    lex: &crate::lexicon::Lexicon,
    problems: &mut Vec<crate::problem::Problem>,
) -> Vec<Token> {
    // a library checked as a file of its own: its lets checked as `library`
    // checks them, standing for nothing in it
    if let Some(rest) = as_library(&tokens, problems) {
        return rest;
    }
    // the names the design labels, and where
    let mut labelled: HashMap<String, Loc> = HashMap::new();
    for pair in tokens.windows(2) {
        if let [a, b] = pair
            && let TokenKind::Word(name) = &b.kind
            && matches!(&a.kind, TokenKind::Named(k) if k == "as")
                | matches!(&a.kind, TokenKind::Word(w) if w == "sketch")
        {
            labelled.entry(name.clone()).or_insert(b.loc);
        }
    }
    let mut lets: HashMap<String, Literal> = HashMap::new();
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len());
    let mut after_library = false;
    for t in tokens {
        match &t.kind {
            TokenKind::Text(file) if after_library => {
                if let Some(source) = lex.library(file)
                    && let Ok(found) = lets_of(&reader::read(source).tokens)
                {
                    for (name, literal, _) in found {
                        if lex.get(&name).is_some() {
                            continue;
                        }
                        if let Some(at) = labelled.get(&name) {
                            problems.push(crate::problem::Problem::new(
                                ProblemKind::NameTaken(name),
                                *at,
                            ));
                            continue;
                        }
                        lets.entry(name).or_insert(literal);
                    }
                }
            }
            TokenKind::Word(w) if !matches!(out.last().map(|p| &p.kind), Some(TokenKind::Named(k)) if k == "as") => {
                if let Some(l) = lets.get(w) {
                    after_library = false;
                    out.push(Token {
                        kind: TokenKind::Literal(*l),
                        loc: t.loc,
                    });
                    continue;
                }
            }
            TokenKind::Word(_)
            | TokenKind::Text(_)
            | TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Comment(_)
            | TokenKind::Stack(_)
            | TokenKind::Open(_)
            | TokenKind::Close
            | TokenKind::DefStart
            | TokenKind::DefEnd => {}
        }
        after_library = matches!(&t.kind, TokenKind::Word(w) if w == "library");
        out.push(t);
    }
    out
}

/// Whether the tokens are a library's (comments, definitions and `let`s,
/// with one `let` at least): its tokens without the `let` lines, those
/// checked (a refusal is a C0082 at the line); `None` for a design.
fn as_library(tokens: &[Token], problems: &mut Vec<crate::problem::Problem>) -> Option<Vec<Token>> {
    let mut depth = 0_u32;
    let mut lets = false;
    let mut i = 0;
    let mut rest = Vec::with_capacity(tokens.len());
    while let Some(t) = tokens.get(i) {
        match &t.kind {
            TokenKind::DefStart => depth = depth.saturating_add(1),
            TokenKind::DefEnd => depth = depth.saturating_sub(1),
            TokenKind::Word(w) if w == LET && depth == 0 => {
                lets = true;
                i = i.saturating_add(3);
                continue;
            }
            TokenKind::Comment(_) => {}
            TokenKind::Word(_)
            | TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Text(_)
            | TokenKind::Stack(_)
            | TokenKind::Open(_)
            | TokenKind::Close
                if depth > 0 => {}
            TokenKind::Word(_)
            | TokenKind::Literal(_)
            | TokenKind::Choice(_)
            | TokenKind::BareNumber
            | TokenKind::Named(_)
            | TokenKind::Text(_)
            | TokenKind::Stack(_)
            | TokenKind::Open(_)
            | TokenKind::Close => return None,
        }
        rest.push(t.clone());
        i = i.saturating_add(1);
    }
    if !lets {
        return None;
    }
    if let Err((line, why)) = lets_of(tokens) {
        let Some(at) = tokens
            .iter()
            .find(|t| t.loc.line == line)
            .or(tokens.first())
            .map(|t| t.loc)
        else {
            return Some(rest);
        };
        problems.push(crate::problem::Problem::new(
            ProblemKind::Library {
                file: String::new(),
                why: format!("line {line}: {why}"),
            },
            at,
        ));
    }
    Some(rest)
}
