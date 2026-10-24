//! The library (T4.3 step 4; V&S Lexicon model, derived words: "defined once
//! and reused"): `library "shop.cad"` brings the definitions of a file of
//! its own into the design's scope by their names, from where it is
//! written. The file is read beside the design and handed in with the
//! lexicon; it holds definitions and nothing else, each refused as one of
//! the design's own would be. Its content is hashed as a part's is, and a
//! word it defines changes the steps it expands to, so what depends on a
//! changed definition changes its content hash and nothing else does.

use std::collections::HashMap;

use crate::check::{Machine, Mode, file_refusal};
use crate::problem::ProblemKind;
use crate::reader;
use crate::reader::TokenKind;
use crate::types::Loc;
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
        let mut i = 0;
        while let Some(t) = read.tokens.get(i) {
            match &t.kind {
                TokenKind::Comment(_) => i = i.saturating_add(1),
                TokenKind::DefStart => i = sub.define(&read.tokens, i),
                TokenKind::Word(_)
                | TokenKind::Literal(_)
                | TokenKind::BareNumber
                | TokenKind::Named(_)
                | TokenKind::Text(_)
                | TokenKind::Stack(_)
                | TokenKind::Choice(_)
                | TokenKind::DefEnd => {
                    refuse(
                        self,
                        &file,
                        format!(
                            "line {}: a library holds definitions and nothing else",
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
    }
}
