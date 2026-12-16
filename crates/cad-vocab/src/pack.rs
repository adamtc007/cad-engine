//! The lexicon's packs (AGENTS rule 16): one namespace in one crate, split by
//! board layer. Each pack is a module holding its words (`pack/<name>.dsl`)
//! and the handlers that make them act on the machine and the board. A word
//! is in exactly one pack; the registry unions the packs at `Lexicon::base()`
//! and refuses a word that two packs both hold, naming both.
//!
//! Every word carries a signature (:inputs and :outputs, bottom of the stack
//! first, each parameter written `(label type)`), a one-line :gloss and one
//! :example; the lexicon refuses a word without them (AGENTS rule 11).
//! :named lists named values, :optional the named values a word does without
//! when they are not given, :names marks a word that takes the next token as
//! a name, :file one that takes it as the file it reads, :binds links the word
//! to the cad-board word whose contract decides its legality, :labels marks a
//! word that takes an optional `:as <name>`, :op says what it does. A word's
//! pack is its domain, the one `vocabulary` serves it under.

mod assembly;
mod boolean;
mod brief;
mod datum;
mod drawing;
mod feature;
mod import;
mod interface;
mod library;
mod reference;
mod sketch;

pub use brief::{
    Arrangement, Asking, Bound, Closure, Concept, Connection, Delta, FromBoxes, Holding, Judged,
    Realised, Required, Standing, Statement, delta, designs_of, domain_delta, drawn_under, judged,
    later_version, listed, nouns, printed, printed_beside, printed_beside_later, sheets, started,
};
pub(crate) use brief::{Brought, Written, as_brief, copies_read};
pub(crate) use library::with_lets;
pub(crate) use sketch::Turn;

/// A pack of the lexicon, by the board layer its words act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pack {
    /// Layer 4: the sketch and what it is drawn with.
    Sketch,
    /// Layer 5: the features, and how far a cut goes.
    Feature,
    /// Layer 3: datum axes and planes.
    Datum,
    /// The reference type, from intent to realised topology (Law 10).
    Reference,
    /// Layer 7: the named mating sites a part exposes.
    Interface,
    /// Layer 8: parts, made and `tbd`, and their instances.
    Assembly,
    /// Layer 9: sheets, views, sections, dimensions and exports.
    Drawing,
    /// The lexicon's own: words defined in files of their own, brought in.
    Library,
    /// The brief's statements, made of the design that brings them in (T8.10).
    Brief,
}

impl Pack {
    /// Every pack, in the order the lexicon serves its words.
    pub(crate) const ALL: [Pack; 9] = [
        Pack::Sketch,
        Pack::Feature,
        Pack::Datum,
        Pack::Reference,
        Pack::Interface,
        Pack::Assembly,
        Pack::Drawing,
        Pack::Library,
        Pack::Brief,
    ];

    /// Its name, and the domain its words are served under.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Pack::Sketch => "sketch",
            Pack::Feature => "feature",
            Pack::Datum => "datum",
            Pack::Reference => "reference",
            Pack::Interface => "interface",
            Pack::Assembly => "assembly",
            Pack::Drawing => "drawing",
            Pack::Library => "library",
            Pack::Brief => "brief",
        }
    }

    /// Its words, as written.
    pub(crate) fn source(self) -> &'static str {
        match self {
            Pack::Sketch => include_str!("pack/sketch.dsl"),
            Pack::Feature => include_str!("pack/feature.dsl"),
            Pack::Datum => include_str!("pack/datum.dsl"),
            Pack::Reference => include_str!("pack/reference.dsl"),
            Pack::Interface => include_str!("pack/interface.dsl"),
            Pack::Assembly => include_str!("pack/assembly.dsl"),
            Pack::Drawing => include_str!("pack/drawing.dsl"),
            Pack::Library => include_str!("pack/library.dsl"),
            Pack::Brief => include_str!("pack/brief.dsl"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexicon::{Lexicon, LexiconError, Refusal};

    const W: &str = r#"(word w :op rect :inputs [] :outputs [] :gloss "a word" :example "w")"#;

    /// The registry refuses a word two packs both hold, and names both.
    #[test]
    fn a_word_in_two_packs_is_refused_naming_both() {
        let r = Lexicon::from_packs(&[("sketch", W), ("feature", W)]);
        assert_eq!(
            r.err(),
            Some(LexiconError {
                word: Some("w".to_owned()),
                reason: Refusal::Collision {
                    first: "sketch",
                    second: "feature",
                },
            })
        );
        assert!(Lexicon::from_packs(&[("sketch", W)]).is_ok());
    }

    /// Every base word is in exactly one pack, served under it.
    #[test]
    fn every_word_is_in_exactly_one_pack() {
        let lexicon = Lexicon::base().unwrap();
        let mut all: Vec<String> = Vec::new();
        for pack in Pack::ALL {
            let one = Lexicon::from_packs(&[(pack.name(), pack.source())]).unwrap();
            for w in one.vocabulary(None) {
                assert!(!all.contains(&w.name), "{} is in two packs", w.name);
                assert_eq!(w.domain, pack.name());
                all.push(w.name);
            }
        }
        let base: Vec<String> = lexicon
            .vocabulary(None)
            .into_iter()
            .map(|w| w.name)
            .collect();
        assert_eq!(all, base);
        // 80, `let` (cad-core-024) and `variant` (T7.3, cad-core-026 OQ5) and `frame-at` and `density` (T7.3);
        // `finish`, `datum-mark` and `note` (T7.5); less nine of the eleven zero-use words removed at T8.0 (cad-core-032; `smallest` and `from` kept, OQ1)
        // `brief`, `define` and `limit` (T8.10, cad-core-045); `realise` (cad-core-058); `require` (cad-core-066)
        assert_eq!(base.len(), 87);
    }

    /// `vocabulary` serves one pack, or all of them.
    #[test]
    fn vocabulary_serves_one_pack_or_all() {
        let lexicon = Lexicon::base().unwrap();
        let assembly: Vec<String> = lexicon
            .vocabulary(Some("assembly"))
            .into_iter()
            .map(|w| w.name)
            .collect();
        assert_eq!(
            assembly,
            [
                "tbd",
                "part",
                "instance",
                "place",
                "variant",
                "frame-at",
                "interface",
                "mate",
                "pressed",
                "ground",
                "bom",
                "assembly"
            ]
        );
        assert!(lexicon.vocabulary(Some("nonesuch")).is_empty());
        assert_eq!(lexicon.vocabulary(None).len(), 87);
    }
}
