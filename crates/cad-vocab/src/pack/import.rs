//! Import and adoption (T4.3 step 5; V&S Selection, adoption): `import
//! "cap.step" :as cap` brings in a solid read from a file, a body of its own
//! with no history, read beside the design and handed in with the lexicon,
//! its content hashed so a changed file is a changed step. Its faces have no
//! names until the design adopts them: the geometric selectors find them
//! (`cap faces-of Ø40 mm of-diameter`), and `adopt :as od` names what they
//! found in the import's scope (`cap.od`), found again by them whenever the
//! file changes, Resolved or Lost by name (Law 10).

use crate::check::{Machine, Mode, Named, Slot, Value, file_refusal, named_num};
use crate::lexicon::Entry;
use crate::problem::ProblemKind;
use crate::program::{FeatureItem, Item};
use crate::types::{Loc, Ty};
use cad_board::api::{board::NodeFact, core::Ops, kinds::FeatureKind, select::Adopted};

impl Machine<'_> {
    fn import_refused(&mut self, file: &str, why: String, at: Loc) {
        self.problem(
            ProblemKind::Import {
                file: file.to_owned(),
                why,
            },
            at,
        );
    }

    /// `import "<file>" :as <name>`: the solid the file holds, a body of its
    /// own, its counts the kernel's to say; refused with why where the file
    /// is not a relative STEP path or was not read, or where `:hash` pins a
    /// body the file's is not (T7.5).
    pub(crate) fn import(
        &mut self,
        e: &Entry,
        file: Option<(String, Loc)>,
        label: Option<String>,
        pin: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        self.labelled = true;
        let Some((file, at)) = file else {
            self.import_refused(
                "",
                "write the file it reads after it, in quotes: `import \"cap.step\" :as cap`"
                    .to_owned(),
                loc,
            );
            return None;
        };
        // a STEP file, relative to the file that names it
        let as_cad = file
            .strip_suffix(".step")
            .or_else(|| file.strip_suffix(".stp"))
            .map(|stem| format!("{stem}.cad"));
        let Some(as_cad) = as_cad else {
            self.import_refused(
                &file,
                "an import is read from a `.step` file".to_owned(),
                at,
            );
            return None;
        };
        if let Some(why) = file_refusal(&as_cad, "import") {
            self.import_refused(&file, why, at);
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
        let name = self.path(&label);
        if let Some(clash) = self.clash(&name) {
            self.problem(clash, loc);
            return None;
        }
        if self.mode == Mode::Infer {
            return Some(vec![Value::Unknown]);
        }
        if !self.imports.contains(&file) {
            self.imports.push(file.clone());
        }
        let Some((path, hash)) = self.lex.import(&file) else {
            self.import_refused(
                &file,
                "it was not read: an import is read beside the file that names it, when the file is checked or built"
                    .to_owned(),
                at,
            );
            return None;
        };
        let path = path.to_owned();
        // a file of several bodies: the one `:as` names (cad-core-016 ruling 1)
        let bodies = self.lex.import_bodies(&file);
        let body = if bodies.is_empty() {
            None
        } else if let Some(k) = bodies.iter().position(|b| *b == label) {
            Some(k)
        } else {
            let names: Vec<String> = bodies.iter().map(|b| format!("`{b}`")).collect();
            self.import_refused(
                &file,
                format!(
                    "it holds {} bodies, {}, and `:as` names the one it brings in: `{label}` is none of them",
                    bodies.len(),
                    names.join(", ")
                ),
                loc,
            );
            return None;
        };
        if let Some(pin) = pin
            && let Some(why) = self.pin_refusal(&file, &label, body, &pin)
        {
            self.import_refused(&file, why, loc);
            return None;
        }
        let id = self.board.add_feature(name.clone(), FeatureKind::Import);
        if let Err(err) = self.board.record_fact(id, NodeFact::Imported(hash)) {
            self.board_problem(err, loc);
            return None;
        }
        self.settle(id, &name, e, loc)?;
        self.names.insert(
            name.clone(),
            Slot {
                ty: Ty::Solid,
                value: Value::Solid(id),
            },
        );
        self.program.items.push(Item::Feature(FeatureItem {
            label: name,
            kind: FeatureKind::Import,
            profile: String::new(),
            length: None,
            edges: None,
            up_to: None,
            pattern: None,
            turn: None,
            blank: false,
            operands: None,
            import: Some((path, hash.hex(), body)),
        }));
        Some(vec![Value::Solid(id)])
    }

    /// Why a `:hash` pin does not hold of the body `label` (the `body`-th of
    /// the file's, or its one): not a BLAKE3 hash, the body not inspected,
    /// or its hash another; `None` where it holds.
    fn pin_refusal(
        &self,
        file: &str,
        label: &str,
        body: Option<usize>,
        pin: &str,
    ) -> Option<String> {
        if pin.len() != 64 || !pin.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(format!(
                "`:hash` is cad-inspect's BLAKE3 hash of the body, 64 hex digits (`cad-mcp inspect {file}`): \"{pin}\" is not one"
            ));
        }
        let bodies = self.lex.import_hashes(file);
        let found = match body {
            Some(k) => bodies.get(k),
            None => bodies.first().filter(|_| bodies.len() == 1),
        };
        let Some((_, hash)) = found else {
            return Some(
                "`:hash` pins the body, and cad-inspect could not read one from the file to hold it against"
                    .to_owned(),
            );
        };
        (!hash.eq_ignore_ascii_case(pin)).then(|| {
            format!(
                "the body `{label}` is {hash}, and `:hash` pins {pin}: a bought part does not change under its filename; restore the file, or pin the body it now holds (`cad-mcp inspect {file}`)"
            )
        })
    }

    /// `adopt :as <name>`: the faces the selectors before it found of an
    /// import, named in its scope; refused where they are not an import's.
    pub(crate) fn adopt(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let [faces] = args else {
            return None;
        };
        if self.mode == Mode::Infer {
            return Some(vec![Value::Unknown]);
        }
        if faces.value.is_poison() {
            return Some(vec![Value::Poison]);
        }
        let Some(r) = faces.value.faces() else {
            return Some(vec![Value::Unknown]);
        };
        let Some(import) = self.board.import_of(r) else {
            self.import_refused(
                &e.name,
                "it names faces of an import: a solid designed here has its faces named by the words that made it"
                    .to_owned(),
                loc,
            );
            return None;
        };
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        // an imported body has no history to state its material: it takes its density here
        if let Some(rho) = named_num(named, "density") {
            self.density = Some(rho);
        }
        let path = format!("{}.{label}", self.board.label(import).unwrap_or("?"));
        if let Some(clash) = self.clash(&path) {
            self.problem(clash, loc);
            return None;
        }
        if let Err(err) = self.board.add(Adopted::new(path.clone(), import, r)) {
            self.board_problem(err, loc);
            return None;
        }
        self.names.insert(
            path,
            Slot {
                ty: Ty::Faces,
                value: Value::Faces(r),
            },
        );
        Some(vec![Value::Faces(r)])
    }
}
