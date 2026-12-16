//! The lexicon: words held as atoms of a `dsl-ast` AtomBag.
//!
//! Each word is an atom of kind `word` in the `cad-lexicon` catalogue, parsed
//! from s-expression source by the pinned dsl core. The bag keeps every slot
//! verbatim; this module reads them into [`Entry`] values and refuses a word
//! with no signature, gloss or example (AGENTS rule 11).

use std::collections::{BTreeMap, HashMap};

use cad_board::api::{
    board::Word,
    select::{Orientation, Side},
};
#[cfg(test)]
use dsl_ast::AtomBag;
use dsl_ast::AtomParser;
use dsl_atoms::{KindCatalogue, KindRole};
use dsl_diagnostics::DiagnosticBag;
use dsl_parser::{RawAtom, RawValue};

use crate::pack::Pack;
use crate::types::{Param, Plane, Signature, Ty};

const CATALOGUE: &str = "cad-lexicon-v0.1";
const WORD_KIND: &str = "word";

/// What a base word does to the checker's context and the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    /// Push a plane for `sketch` to draw on.
    PushPlane(Plane),
    OpenSketch,
    CloseSketch,
    Rect,
    Circle,
    /// `line`: a line of a chain in the open sketch (T4.2).
    Line,
    /// `arc`: an arc of a ring in the open sketch, its ends where a repeat
    /// meets it with its neighbours (T4.2).
    Arc,
    Pad,
    Pocket,
    /// `centre-of`: the centre of a face, as a point in the sketch.
    CentreOf,
    /// Round or bevel the edges a reference names.
    Fillet,
    Chamfer,
    /// `origin`: the point 0, 0.
    PushOrigin,
    /// `at`: two lengths make a point.
    MakePoint,
    /// Repeat a feature in a row or in a circle.
    Linear,
    Polar,
    /// `through`: cut all the way through.
    Through,
    /// `to-depth`: a length makes a terminator.
    ToDepth,
    /// `plane-at`: a datum plane offset from a face along its normal.
    PlaneAt,
    /// `mid-plane`: a datum plane midway between two parallel planar faces.
    MidPlane,
    /// `expose`: a mating site the part offers, resolving to its topology.
    Expose,
    /// `tbd`: a placeholder part, interfaces and nothing else (Law 12).
    Tbd,
    /// `part`: a part made in a file of its own, its recorded facts brought
    /// onto the board, never its history.
    Part,
    /// `library`: a file of definitions brought into scope by their names.
    Library,
    /// `let`: a named value of a library, read where its name is written
    /// (T7.0; its pack entry the owner's, PROPOSED-let.dsl).
    Let,
    /// `variant`: a named alternative of a design, its lines built alone
    /// (T7.2; its pack entry at T7.3, cad-core-026 OQ5).
    Variant,
    /// `brief`: a brief's statements brought into a design (T8.10).
    Brief,
    /// `define`: a brief's product, or a measure of it (T8.10).
    Define,
    /// `limit`: a brief's bound on a measure, in a state (T8.10).
    Limit,
    /// `require`: what a brief requires of a node, judged where the engine
    /// can and recorded where it cannot (cad-core-066).
    Require,
    /// `connect`: a brief's connection of one node to another (T8.8).
    Connect,
    /// `prefer`: a brief's working assumption among alternatives (T8.8).
    Prefer,
    /// `choose`: a brief's alternative settled, with its reason (T8.8).
    Choose,
    /// `realise`: a drawn design's instances or mates realising a path of
    /// its brief (cad-core-058).
    Realise,
    /// `frame-at`: a named frame on the assembly, a point and two directions
    /// from an axis and a face of the instances (T7.3).
    FrameAt,
    /// `density`: the part's material density, its nominal (T7.3).
    Density,
    /// `import`: a solid read from a file, a body of its own (T4.3).
    Import,
    /// `adopt`: a name for faces of an import (T4.3).
    Adopt,
    /// `instance`: an instance of a part on the assembly (layer 8).
    Instance,
    /// `place`: where an instance is.
    Place,
    /// `interface`: an interface of an instance's part, by name.
    InterfaceOf,
    /// `mate`: two instances joined at an interface of each.
    Mate,
    /// `pressed`: a journal in a bore, fixed (cad-core-005 OQ2).
    Pressed,
    /// `ground`: an instance fixed where it is.
    Ground,
    /// `bom`: the bill of materials, the instances made so far by part.
    Bom,
    /// `assembly`: the assembly the file makes, to draw.
    Assembly,
    /// `balloon`: an instance's item in the bill, in a view of the assembly.
    Balloon,
    /// `bom-table`: the bill of materials drawn on a sheet.
    BomTable,
    /// `finish`: a surface finish on a face in a view (ISO 1302; T7.5).
    Finish,
    /// `datum-mark`: a datum feature on a face in a view (ISO 5459; T7.5).
    DatumMark,
    /// `note`: a note of text on a sheet (T7.5).
    Note,
    OptionsTable,
    /// `sheet`: a drawing sheet (layer 9).
    Sheet,
    /// `views`: a projection group of a solid on a sheet.
    Views,
    /// `section-view`: a view cut from another on a plane.
    SectionView,
    /// `dimension`: a dimension in a view, on what a reference names.
    Dimension,
    /// `export`: a sheet written to a file.
    Export,
    /// `revolve`: a profile turned a full turn about the sketch's x or y axis.
    Revolve,
    /// `groove`: a profile turned about an axis and cut away.
    Groove,
    /// `shoulder`: a line square to the turning axis, from the pen to a diameter.
    Shoulder,
    /// `journal`: a line along the turning axis, from the pen, so long.
    Journal,
    /// `taper`: a line slanted from the pen to a diameter over a length.
    Taper,
    /// `relief`: an undercut from the pen, so deep and so wide.
    Relief,
    /// A semantic reference to the realised topology of a feature.
    Select(Select),
}

/// The reference words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Select {
    TopOf,
    BottomOf,
    SidesOf,
    EdgesOf,
    Filter(Orientation),
    Around,
    /// One side of a pad: front, back, left or right.
    Facing(Side),
    /// The walls a pocket cuts round its profile.
    WallsOf,
    /// The faces a feature swept from an element of its sketch, or a set of
    /// them: exactly one (`face-of`) or all (`faces-of`).
    Swept(bool),
    /// The edges where two sets of faces meet.
    Between,
    /// Of a set, the face nearest a face or a datum.
    Nearest,
    /// Of a set, the face of the largest (`true`) or smallest area.
    Extreme(bool),
    /// Of a set, the `:nth` face counting out from a face.
    Nth,
    /// The floor of a blind cut.
    FloorOf,
    /// Two sets of faces as one.
    Union,
    /// Of a set, the faces of a kind of surface (T4.3).
    Kind(cad_board::api::select::FaceKind),
    /// Of a set, the cylinders of a diameter (T4.3).
    OfDiameter,
}

impl Op {
    fn parse(name: &str) -> Option<Op> {
        match name {
            "plane-xy" => Some(Op::PushPlane(Plane::Xy)),
            "open-sketch" => Some(Op::OpenSketch),
            "close-sketch" => Some(Op::CloseSketch),
            "rect" => Some(Op::Rect),
            "circle" => Some(Op::Circle),
            "line" => Some(Op::Line),
            "arc" => Some(Op::Arc),
            "pad" => Some(Op::Pad),
            "pocket" => Some(Op::Pocket),
            "centre-of" => Some(Op::CentreOf),
            "fillet" => Some(Op::Fillet),
            "chamfer" => Some(Op::Chamfer),
            "point-origin" => Some(Op::PushOrigin),
            "point-at" => Some(Op::MakePoint),
            "pattern-linear" => Some(Op::Linear),
            "pattern-polar" => Some(Op::Polar),
            "terminator-depth" => Some(Op::ToDepth),
            "terminator-through" => Some(Op::Through),
            "datum-plane" => Some(Op::PlaneAt),
            "datum-mid-plane" => Some(Op::MidPlane),
            "select-top" => Some(Op::Select(Select::TopOf)),
            "select-bottom" => Some(Op::Select(Select::BottomOf)),
            "select-sides" => Some(Op::Select(Select::SidesOf)),
            "select-edges" => Some(Op::Select(Select::EdgesOf)),
            "select-vertical" => Some(Op::Select(Select::Filter(Orientation::Vertical))),
            "select-horizontal" => Some(Op::Select(Select::Filter(Orientation::Horizontal))),
            "select-around" => Some(Op::Select(Select::Around)),
            "select-front" => Some(Op::Select(Select::Facing(Side::Front))),
            "select-back" => Some(Op::Select(Select::Facing(Side::Back))),
            "select-left" => Some(Op::Select(Select::Facing(Side::Left))),
            "select-right" => Some(Op::Select(Select::Facing(Side::Right))),
            "select-walls" => Some(Op::Select(Select::WallsOf)),
            "select-face-of" => Some(Op::Select(Select::Swept(true))),
            "select-faces-of" => Some(Op::Select(Select::Swept(false))),
            "select-between" => Some(Op::Select(Select::Between)),
            "select-nearest" => Some(Op::Select(Select::Nearest)),
            "select-largest" => Some(Op::Select(Select::Extreme(true))),
            "select-smallest" => Some(Op::Select(Select::Extreme(false))),
            "select-nth" => Some(Op::Select(Select::Nth)),
            "select-floor" => Some(Op::Select(Select::FloorOf)),
            "select-union" => Some(Op::Select(Select::Union)),
            "select-cylinders" => Some(Op::Select(Select::Kind(
                cad_board::api::select::FaceKind::Cylinder,
            ))),
            "select-planes" => Some(Op::Select(Select::Kind(
                cad_board::api::select::FaceKind::Plane,
            ))),
            "select-of-diameter" => Some(Op::Select(Select::OfDiameter)),
            "adopt" => Some(Op::Adopt),
            "import" => Some(Op::Import),
            "revolve" => Some(Op::Revolve),
            "groove" => Some(Op::Groove),
            "turn-shoulder" => Some(Op::Shoulder),
            "turn-journal" => Some(Op::Journal),
            "turn-taper" => Some(Op::Taper),
            "turn-relief" => Some(Op::Relief),
            "expose" => Some(Op::Expose),
            "tbd" => Some(Op::Tbd),
            "part" => Some(Op::Part),
            "library" => Some(Op::Library),
            "let" => Some(Op::Let),
            "variant" => Some(Op::Variant),
            "brief" => Some(Op::Brief),
            "define" => Some(Op::Define),
            "limit" => Some(Op::Limit),
            "require" => Some(Op::Require),
            "connect" => Some(Op::Connect),
            "prefer" => Some(Op::Prefer),
            "choose" => Some(Op::Choose),
            "realise" => Some(Op::Realise),
            "frame-at" => Some(Op::FrameAt),
            "density" => Some(Op::Density),
            "instance" => Some(Op::Instance),
            "place" => Some(Op::Place),
            "interface" => Some(Op::InterfaceOf),
            "mate" => Some(Op::Mate),
            "pressed" => Some(Op::Pressed),
            "ground" => Some(Op::Ground),
            "bom" => Some(Op::Bom),
            "assembly" => Some(Op::Assembly),
            "drawing-balloon" => Some(Op::Balloon),
            "drawing-bom-table" => Some(Op::BomTable),
            "drawing-finish" => Some(Op::Finish),
            "drawing-datum-mark" => Some(Op::DatumMark),
            "drawing-note" => Some(Op::Note),
            "drawing-options-table" => Some(Op::OptionsTable),
            "drawing-sheet" => Some(Op::Sheet),
            "drawing-views" => Some(Op::Views),
            "drawing-section" => Some(Op::SectionView),
            "drawing-dimension" => Some(Op::Dimension),
            "drawing-export" => Some(Op::Export),
            _ => None,
        }
    }
}

fn binding(name: &str) -> Option<Word> {
    use cad_board::api::{board::Board, core::Moves};
    Board::WORDS.iter().copied().find(|w| w.name() == name)
}

/// A word of the lexicon, read from its atom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) name: String,
    pub(crate) signature: Signature,
    pub(crate) gloss: String,
    pub(crate) example: String,
    /// The cad-board word whose contract decides this word's legality, if any.
    pub(crate) binds: Option<Word>,
    pub(crate) op: Op,
    /// The word takes the next token as a name (`sketch outline`).
    pub(crate) takes_name: bool,
    /// The word takes the next token, a `"text"`, as the file it reads
    /// (`part "housing.cad"`).
    pub(crate) takes_file: bool,
    /// The word takes an optional `:as <name>` to label what it makes.
    pub(crate) labels: bool,
    /// The part of the language the word belongs to (`sketch`, `feature`, ...).
    pub(crate) domain: String,
    /// Other sets of inputs the word also takes, each chosen by the type on top
    /// of the stack (`sketch` takes a plane, or a face to draw on).
    pub(crate) also: Vec<Vec<Param>>,
    /// What each other set of inputs gives, where it is not what the word's
    /// signature gives (`front-of` a solid is a face, of a group a view);
    /// empty, or one for each set.
    pub(crate) also_outputs: Vec<Vec<Param>>,
    /// Named values the word takes if they are given, and does without if not.
    pub(crate) optional: Vec<Param>,
    /// A brief's value groups (cad-core-103): each named value that heads a
    /// group in a nested brief, and the companions it takes.
    pub(crate) groups: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The source did not parse as a lexicon.
    Syntax(String),
    MissingSignature,
    MissingGloss,
    MissingExample,
    MissingOp,
    BadSlot(String),
    UnknownType(String),
    UnknownOp(String),
    UnknownBinding(String),
    Duplicate,
    /// Two packs both hold the word: the first that holds it, and the second.
    Collision {
        first: &'static str,
        second: &'static str,
    },
    /// `:also-outputs` is given, and not one for each set of `:also-inputs`.
    AlsoOutputs,
}

/// The lexicon refused to be built; `word` names the offending word where there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexiconError {
    pub(crate) word: Option<String>,
    pub(crate) reason: Refusal,
}

fn refuse(word: &str, reason: Refusal) -> LexiconError {
    LexiconError {
        word: Some(word.to_owned()),
        reason,
    }
}

/// A word as `vocabulary` serves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vocab {
    pub name: String,
    pub signature: String,
    pub gloss: String,
    pub example: String,
    pub binds: Option<Word>,
    pub domain: String,
}

#[derive(Debug)]
pub struct Lexicon {
    #[cfg(test)]
    bag: AtomBag,
    entries: Vec<Entry>,
    index: HashMap<String, usize>,
    /// The library files read for a design, by the file as written: their
    /// source, for `library` to bring their definitions into scope.
    libraries: BTreeMap<String, String>,
    /// The files a design imports, by the file as written: where each was
    /// read from and the content hash of what was read (T4.3).
    imports: BTreeMap<String, (String, cad_board::api::core::Hash)>,
    /// The bodies an imported file holds, by name in the file's order, where
    /// it holds several (T6.6, cad-core-016 ruling 1).
    import_bodies: BTreeMap<String, Vec<String>>,
    /// Each imported file's bodies with cad-inspect's content hash of each,
    /// in the file's order (T7.5, `import :hash`); none where it could not
    /// be inspected.
    import_hashes: BTreeMap<String, Vec<(String, String)>>,
}

fn slot<'a>(atom: &'a RawAtom, key: &str) -> Option<&'a RawValue> {
    atom.slots.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn text(atom: &RawAtom, key: &str) -> Option<String> {
    match slot(atom, key)? {
        RawValue::StringLit(s) if !s.trim().is_empty() => Some(s.trim().to_owned()),
        RawValue::StringLit(_)
        | RawValue::Atom(_)
        | RawValue::List(_)
        | RawValue::Map(_)
        | RawValue::Symbol(_)
        | RawValue::QualifiedName { .. }
        | RawValue::IntLit(_)
        | RawValue::FloatLit(_)
        | RawValue::BoolLit(_)
        | RawValue::SlotRef(_)
        | RawValue::TemplateSubst(_)
        | RawValue::TemplateSplice(_)
        | RawValue::InsertionMarker(_)
        | RawValue::ForEach { .. } => None,
    }
}

fn symbol(atom: &RawAtom, key: &str) -> Option<String> {
    match slot(atom, key)? {
        RawValue::Symbol(s) => Some(s.clone()),
        RawValue::Atom(_)
        | RawValue::List(_)
        | RawValue::Map(_)
        | RawValue::QualifiedName { .. }
        | RawValue::StringLit(_)
        | RawValue::IntLit(_)
        | RawValue::FloatLit(_)
        | RawValue::BoolLit(_)
        | RawValue::SlotRef(_)
        | RawValue::TemplateSubst(_)
        | RawValue::TemplateSplice(_)
        | RawValue::InsertionMarker(_)
        | RawValue::ForEach { .. } => None,
    }
}

/// `[(label type) ...]`: each parameter is a nested atom, its kind the label and its name the type.
fn params(atom: &RawAtom, key: &str) -> Option<Result<Vec<Param>, Refusal>> {
    Some(param_list(slot(atom, key)?, key))
}

fn param_list(value: &RawValue, key: &str) -> Result<Vec<Param>, Refusal> {
    let RawValue::List(items) = value else {
        return Err(Refusal::BadSlot(format!(":{key} is not a list")));
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let RawValue::Atom(p) = item else {
            return Err(Refusal::BadSlot(format!(
                ":{key} holds something that is not `(label type)`"
            )));
        };
        let Some(ty_name) = p.name.as_deref() else {
            return Err(Refusal::BadSlot(format!(
                "`({})` in :{key} has no type",
                p.kind
            )));
        };
        match Ty::parse(ty_name) {
            Some(ty) => out.push(Param {
                label: p.kind.clone(),
                ty,
            }),
            None => return Err(Refusal::UnknownType(ty_name.to_owned())),
        }
    }
    Ok(out)
}

fn entry(atom: &RawAtom) -> Result<Entry, LexiconError> {
    let Some(name) = atom.name.clone() else {
        return Err(LexiconError {
            word: None,
            reason: Refusal::BadSlot("a word atom has no name".to_owned()),
        });
    };
    let inputs = params(atom, "inputs");
    let outputs = params(atom, "outputs");
    let (Some(inputs), Some(outputs)) = (inputs, outputs) else {
        return Err(refuse(&name, Refusal::MissingSignature));
    };
    let signature = Signature {
        inputs: inputs.map_err(|r| refuse(&name, r))?,
        outputs: outputs.map_err(|r| refuse(&name, r))?,
        named: match params(atom, "named") {
            Some(p) => p.map_err(|r| refuse(&name, r))?,
            None => Vec::new(),
        },
    };
    let gloss = text(atom, "gloss").ok_or_else(|| refuse(&name, Refusal::MissingGloss))?;
    let example = text(atom, "example").ok_or_else(|| refuse(&name, Refusal::MissingExample))?;
    let op_name = symbol(atom, "op").ok_or_else(|| refuse(&name, Refusal::MissingOp))?;
    let op = Op::parse(&op_name).ok_or_else(|| refuse(&name, Refusal::UnknownOp(op_name)))?;
    let binds = match symbol(atom, "binds") {
        Some(b) => Some(binding(&b).ok_or_else(|| refuse(&name, Refusal::UnknownBinding(b)))?),
        None => None,
    };
    let takes_name = matches!(slot(atom, "names"), Some(RawValue::BoolLit(true)));
    let takes_file = matches!(slot(atom, "file"), Some(RawValue::BoolLit(true)));
    let labels = matches!(slot(atom, "labels"), Some(RawValue::BoolLit(true)));
    let domain = symbol(atom, "domain").unwrap_or_else(|| "general".to_owned());
    // one other set of inputs, `[(face faces)]`, or several, `[[(site edges)] [(site part)]]`
    let also = match slot(atom, "also-inputs") {
        Some(RawValue::List(sets)) if sets.iter().all(|s| matches!(s, RawValue::List(_))) => sets
            .iter()
            .map(|s| param_list(s, "also-inputs").map_err(|r| refuse(&name, r)))
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => match params(atom, "also-inputs") {
            Some(p) => vec![p.map_err(|r| refuse(&name, r))?],
            None => Vec::new(),
        },
        None => Vec::new(),
    };
    let also_outputs = match slot(atom, "also-outputs") {
        Some(RawValue::List(sets)) => sets
            .iter()
            .map(|s| param_list(s, "also-outputs").map_err(|r| refuse(&name, r)))
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => {
            return Err(refuse(
                &name,
                Refusal::BadSlot(":also-outputs is not a list of lists".to_owned()),
            ));
        }
        None => Vec::new(),
    };
    if !also_outputs.is_empty() && also_outputs.len() != also.len() {
        return Err(refuse(&name, Refusal::AlsoOutputs));
    }
    let optional = match params(atom, "optional") {
        Some(p) => p.map_err(|r| refuse(&name, r))?,
        None => Vec::new(),
    };
    let groups = match slot(atom, "groups") {
        Some(v) => groups(v).map_err(|r| refuse(&name, r))?,
        None => Vec::new(),
    };
    Ok(Entry {
        name,
        signature,
        gloss,
        example,
        binds,
        op,
        takes_name,
        takes_file,
        labels,
        domain,
        also,
        also_outputs,
        optional,
        groups,
    })
}

/// A brief verb's value groups as its signature shows them (cad-core-103):
/// ` groups (about :tilted :toward) (held :at)`; nothing where it has none.
fn groups_said(groups: &[(String, Vec<String>)]) -> String {
    let said: Vec<String> = groups
        .iter()
        .map(|(head, takes)| {
            let takes: String = takes.iter().map(|t| format!(" :{t}")).collect();
            format!("({head}{takes})")
        })
        .collect();
    if said.is_empty() {
        String::new()
    } else {
        format!(" groups {}", said.join(" "))
    }
}

/// `:groups [(about :takes [tilted toward]) …]`: each group's head and the
/// companions it takes, all of them named values of the word.
fn groups(value: &RawValue) -> Result<Vec<(String, Vec<String>)>, Refusal> {
    let bad = || Refusal::BadSlot(":groups is a list of `(head :takes [companion …])`".to_owned());
    let RawValue::List(items) = value else {
        return Err(bad());
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let RawValue::Atom(g) = item else {
            return Err(bad());
        };
        let Some(RawValue::List(takes)) =
            g.slots.iter().find(|(k, _)| k == "takes").map(|(_, v)| v)
        else {
            return Err(bad());
        };
        let mut companions = Vec::with_capacity(takes.len());
        for t in takes {
            let RawValue::Symbol(c) = t else {
                return Err(bad());
            };
            companions.push(c.clone());
        }
        out.push((g.kind.clone(), companions));
    }
    Ok(out)
}

impl Lexicon {
    /// Build a lexicon from s-expression source. A word with no signature,
    /// gloss or example is refused (rule 11).
    pub(crate) fn from_source(src: &str) -> Result<Lexicon, LexiconError> {
        let syntax = |m: String| LexiconError {
            word: None,
            reason: Refusal::Syntax(m),
        };
        let catalogue = KindCatalogue::new(CATALOGUE)
            .and_then(|c| c.with(WORD_KIND, KindRole::Structural))
            .map_err(|e| syntax(e.to_string()))?;
        let mut diagnostics = DiagnosticBag::new();
        let bag = AtomParser::new(catalogue)
            .parse(src, &mut diagnostics)
            .map_err(|e| syntax(e.to_string()))?;
        if let Some(d) = diagnostics.errors().next() {
            return Err(syntax(d.message.clone()));
        }
        let mut entries = Vec::new();
        let mut index = HashMap::new();
        for atom in bag.atoms_of_structural_kind(WORD_KIND) {
            let e = entry(&atom.raw)?;
            if index.insert(e.name.clone(), entries.len()).is_some() {
                return Err(refuse(&e.name, Refusal::Duplicate));
            }
            entries.push(e);
        }
        Ok(Lexicon {
            #[cfg(test)]
            bag,
            entries,
            index,
            libraries: BTreeMap::new(),
            imports: BTreeMap::new(),
            import_bodies: BTreeMap::new(),
            import_hashes: BTreeMap::new(),
        })
    }

    /// The union of packs, each given by its name and its source: each
    /// word's domain is its pack, and a word two packs both hold is refused,
    /// naming both (AGENTS rule 16).
    pub(crate) fn from_packs(packs: &[(&'static str, &str)]) -> Result<Lexicon, LexiconError> {
        let mut entries: Vec<Entry> = Vec::new();
        let mut index = HashMap::new();
        let mut held_by: Vec<&'static str> = Vec::new();
        for &(pack, src) in packs {
            for mut e in Lexicon::from_source(src)?.entries {
                if let Some(first) = index.get(&e.name).and_then(|i: &usize| held_by.get(*i)) {
                    return Err(refuse(
                        &e.name,
                        Refusal::Collision {
                            first,
                            second: pack,
                        },
                    ));
                }
                pack.clone_into(&mut e.domain);
                index.insert(e.name.clone(), entries.len());
                entries.push(e);
                held_by.push(pack);
            }
        }
        Ok(Lexicon {
            #[cfg(test)]
            bag: Lexicon::from_source(
                &packs.iter().map(|(_, s)| *s).collect::<Vec<_>>().join("\n"),
            )?
            .bag,
            entries,
            index,
            libraries: BTreeMap::new(),
            imports: BTreeMap::new(),
            import_bodies: BTreeMap::new(),
            import_hashes: BTreeMap::new(),
        })
    }

    /// The base lexicon: every pack's words.
    pub fn base() -> Result<Lexicon, LexiconError> {
        let packs = Pack::ALL.map(|p| (p.name(), p.source()));
        Lexicon::from_packs(&packs)
    }

    /// The atoms the words are held as.
    #[cfg(test)]
    pub(crate) fn bag(&self) -> &AtomBag {
        &self.bag
    }

    /// The library in `file` (as a design names it) read, its `source` for
    /// `library "<file>"` to bring into scope: the base words with a
    /// design's libraries beside them, never in a pack of the base.
    pub fn add_library(&mut self, file: impl Into<String>, source: impl Into<String>) {
        self.libraries.insert(file.into(), source.into());
    }

    /// The file `file` (as a design names it) read from `path`, its content
    /// hashed, for `import "<file>"` to bring in (T4.3).
    pub fn add_import(
        &mut self,
        file: impl Into<String>,
        path: impl Into<String>,
        hash: cad_board::api::core::Hash,
    ) {
        self.imports.insert(file.into(), (path.into(), hash));
    }

    /// The bodies the import `file` holds, by name in the file's order, as
    /// its reader found them, where it holds several: `import … :as` brings
    /// in the one named so (T6.6, cad-core-016 ruling 1).
    pub fn add_import_bodies(&mut self, file: impl Into<String>, names: Vec<String>) {
        self.import_bodies.insert(file.into(), names);
    }

    /// The bodies the import `file` holds, each by its name with its
    /// content hash as cad-inspect reads it, in the file's order: what an
    /// `import … :hash` pin is held against (T7.5).
    pub fn add_import_hashes(&mut self, file: impl Into<String>, bodies: Vec<(String, String)>) {
        self.import_hashes.insert(file.into(), bodies);
    }

    /// The bodies of the import `file` with their hashes; empty where it
    /// was not inspected.
    pub(crate) fn import_hashes(&self, file: &str) -> &[(String, String)] {
        self.import_hashes.get(file).map_or(&[], Vec::as_slice)
    }

    /// The bodies the import `file` holds where it holds several; empty
    /// where it holds one, or none was said.
    pub(crate) fn import_bodies(&self, file: &str) -> &[String] {
        self.import_bodies.get(file).map_or(&[], Vec::as_slice)
    }

    /// Where the import `file` was read from and the hash of what was read.
    pub(crate) fn import(&self, file: &str) -> Option<(&str, cad_board::api::core::Hash)> {
        self.imports.get(file).map(|(p, h)| (p.as_str(), *h))
    }

    /// The source of the library read from `file`, if it was.
    pub(crate) fn library(&self, file: &str) -> Option<&str> {
        self.libraries.get(file).map(String::as_str)
    }

    pub(crate) fn get(&self, name: &str) -> Option<&Entry> {
        self.index.get(name).and_then(|i| self.entries.get(*i))
    }

    /// The words, in the order written.
    pub(crate) fn entries_iter(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter()
    }

    #[cfg(test)]
    pub(crate) fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Every word of one pack, or of all of them, with its signature, gloss
    /// and example.
    pub fn vocabulary(&self, pack: Option<&str>) -> Vec<Vocab> {
        self.entries
            .iter()
            .filter(|e| pack.is_none_or(|p| e.domain == p))
            .map(|e| Vocab {
                name: e.name.clone(),
                signature: std::iter::once(e.signature.render())
                    .chain(e.also.iter().enumerate().map(|(i, also)| {
                        Signature {
                            inputs: also.clone(),
                            outputs: e
                                .also_outputs
                                .get(i)
                                .cloned()
                                .unwrap_or_else(|| e.signature.outputs.clone()),
                            ..e.signature.clone()
                        }
                        .render()
                    }))
                    .collect::<Vec<_>>()
                    .join(" or ")
                    + &groups_said(&e.groups),
                gloss: e.gloss.clone(),
                example: e.example.clone(),
                binds: e.binds,
                domain: e.domain.clone(),
            })
            .collect()
    }
}

/// The base lexicon, served.
#[cfg(test)]
pub(crate) fn vocabulary() -> Result<Vec<Vocab>, LexiconError> {
    Lexicon::base().map(|l| l.vocabulary(None))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Lexicon {
        match Lexicon::base() {
            Ok(l) => l,
            Err(e) => panic!("{e:?}"),
        }
    }

    /// The base words: `let` in since cad-core-024, `variant` since T7.3
    /// (cad-core-026 OQ5).
    fn base_words() -> Vec<&'static str> {
        BASE.to_vec()
    }

    const BASE: [&str; 87] = [
        "sketch",
        "end-sketch",
        "rect",
        "circle",
        "line",
        "arc",
        "pad",
        "pocket",
        "through",
        "to-depth",
        "linear",
        "polar",
        "origin",
        "at",
        "xy",
        "top-of",
        "bottom-of",
        "sides-of",
        "front-of",
        "back-of",
        "left-of",
        "right-of",
        "edges-of",
        "vertical",
        "horizontal",
        "around",
        "fillet",
        "chamfer",
        "centre-of",
        "plane-at",
        "mid-plane",
        "walls-of",
        "expose",
        "tbd",
        "sheet",
        "views",
        "section-view",
        "dimension",
        "export",
        "part",
        "instance",
        "place",
        "variant",
        "frame-at",
        "density",
        "interface",
        "mate",
        "pressed",
        "ground",
        "bom",
        "assembly",
        "balloon",
        "bom-table",
        "finish",
        "datum-mark",
        "note",
        "options-table",
        "shoulder",
        "journal",
        "taper",
        "relief",
        "revolve",
        "groove",
        "face-of",
        "faces-of",
        "between",
        "nearest",
        "largest",
        "smallest",
        "from",
        "floor-of",
        "union",
        "library",
        "let",
        "import",
        "cylinders",
        "planes",
        "of-diameter",
        "adopt",
        "brief",
        "define",
        "limit",
        "require",
        "connect",
        "prefer",
        "choose",
        "realise",
    ];

    #[test]
    fn base_lexicon_holds_the_base_words_as_atoms() {
        let l = base();
        assert_eq!(l.bag().len(), base_words().len());
        let mut names: Vec<&str> = l.entries().iter().map(|e| e.name.as_str()).collect();
        names.sort_unstable();
        let mut want = base_words();
        want.sort_unstable();
        assert_eq!(names, want);
        for n in base_words() {
            assert!(l.bag().find(n).is_some(), "{n} is not in the bag");
        }
    }

    /// Rule 11 holds of every base word: signature, gloss and example.
    #[test]
    fn every_base_word_has_signature_gloss_and_example() {
        for e in base().entries() {
            assert!(!e.gloss.is_empty(), "{}", e.name);
            assert!(!e.example.is_empty(), "{}", e.name);
            assert!(
                e.example.split_whitespace().any(|w| w == e.name),
                "the example of `{}` does not use it: {}",
                e.name,
                e.example
            );
        }
    }

    #[test]
    fn signatures_are_the_ones_the_plate_is_written_in() {
        let l = base();
        let sig = |w: &str| l.get(w).map(|e| e.signature.render());
        assert_eq!(sig("xy").as_deref(), Some("( -- plane )"));
        assert_eq!(sig("sketch").as_deref(), Some("( plane -- sketch )"));
        assert_eq!(sig("rect").as_deref(), Some("( corner w h -- )"));
        assert_eq!(sig("circle").as_deref(), Some("( centre d -- )"));
        assert_eq!(sig("pad").as_deref(), Some("( sketch length -- solid )"));
        assert_eq!(
            sig("pocket").as_deref(),
            Some("( sketch terminator -- solid )")
        );
        assert_eq!(sig("through").as_deref(), Some("( -- terminator )"));
        assert_eq!(sig("origin").as_deref(), Some("( -- point2 )"));
        assert_eq!(sig("at").as_deref(), Some("( x y -- point2 )"));
        assert_eq!(sig("end-sketch").as_deref(), Some("( sketch -- )"));
        assert_eq!(
            l.get("sketch").map(|e| e.signature.named.clone()),
            Some(vec![Param {
                label: "at".into(),
                ty: Ty::Length
            }])
        );
        assert_eq!(l.get("xy").map(|e| e.signature.named.len()), Some(0));
    }

    /// Ruling 4: no hidden context. No word is a context word: every base
    /// word that makes something puts it on the stack.
    #[test]
    fn xy_pushes_a_plane_and_no_word_is_a_context_word() {
        let l = base();
        assert_eq!(
            l.get("xy").map(|e| e.signature.output_types()),
            Some(vec![Ty::Plane])
        );
        assert_eq!(
            l.get("sketch").map(|e| e.signature.input_types()),
            Some(vec![Ty::Plane])
        );
        assert_eq!(l.get("xy").map(|e| e.op), Some(Op::PushPlane(Plane::Xy)));
    }

    /// Ruling 3: features take an optional `:as <name>`, and so do datums, which are
    /// board nodes used by name (`polar :about spindle`), interfaces, parts
    /// made in files of their own, placeholder parts, instances, mates and the drawing's sheets, views and dimensions;
    /// and the sketch's elements, named in their sketch (T4.2: `:as journal-2`), and a design's
    /// alternative its variant (T7.3), and a frame on the assembly (T7.3); the other words do not.
    #[test]
    fn only_features_and_datums_take_a_label() {
        let l = base();
        let mut labelled: Vec<&str> = l
            .entries()
            .iter()
            .filter(|e| e.labels)
            .map(|e| e.name.as_str())
            .collect();
        labelled.sort_unstable();
        assert_eq!(
            labelled,
            vec![
                "adopt",
                "arc",
                "balloon",
                "bom-table",
                "chamfer",
                "circle",
                "datum-mark",
                "dimension",
                "expose",
                "fillet",
                "finish",
                "frame-at",
                "groove",
                "import",
                "instance",
                "journal",
                "line",
                "linear",
                "mate",
                "mid-plane",
                "note",
                "options-table",
                "pad",
                "part",
                "plane-at",
                "pocket",
                "polar",
                "pressed",
                "relief",
                "revolve",
                "section-view",
                "sheet",
                "shoulder",
                "taper",
                "tbd",
                "variant",
                "views"
            ]
        );
    }

    #[test]
    fn words_bind_to_the_board_where_one_exists() {
        let l = base();
        let binds = |w: &str| l.get(w).and_then(|e| e.binds);
        assert_eq!(binds("sketch"), Some(Word::Sketch));
        assert_eq!(binds("pad"), Some(Word::Pad));
        assert_eq!(binds("pocket"), Some(Word::Pocket));
        // the words that only make a value the stack holds are ruled by their
        // signature alone; every other word is the board's to rule on, by its
        // own name (cad-core-000 ruling 4)
        let stack = [
            "end-sketch",
            "rect",
            "circle",
            "line",
            "arc",
            "shoulder",
            "journal",
            "taper",
            "relief",
            "through",
            "to-depth",
            "origin",
            "at",
            "xy",
            // the lexicon's own: it brings words and named values into scope,
            // and makes nothing
            "library",
            "let",
            // a design's alternatives: it chooses which lines are built
            "variant",
            // a named frame on the assembly: a point and two directions
            "frame-at",
            // a part's material: a nominal on the report
            "density",
            // a drawing's marks: placed where the source says, nothing to rule
            "finish",
            "datum-mark",
            "note",
            // the configurations' facts as a table: filled at render
            "options-table",
            // a design's brief and its statements (T8.10): verdicts read from
            // the build's facts, nothing on the board to rule
            "brief",
            "define",
            "limit",
            // what a brief requires (cad-core-066): judged from boxes or
            // recorded, nothing on the board to rule
            "require",
            // the brief's conceptual level (T8.8): a tree and its
            // connections, reported, nothing on the board to rule
            "connect",
            "prefer",
            "choose",
            // a drawn design's instances mapped onto its brief's paths
            // (cad-core-058): judged from the build's facts
            "realise",
        ];
        for e in l.entries() {
            let name = e.name.as_str();
            match binds(name) {
                None => assert!(stack.contains(&name), "{name} binds nothing"),
                Some(w) => {
                    assert!(!stack.contains(&name), "{name}");
                    // a pattern's two words, and a pressed journal a mate
                    let own = match name {
                        "linear" | "polar" => "pattern",
                        "pressed" => "mate",
                        other => other,
                    };
                    assert_eq!(w.name(), own);
                }
            }
        }
    }

    /// Rule 11 as amended (2026-10-19): like-unit groups (w h; x y) may stay
    /// positional; more than two *heterogeneous* inputs take named values.
    /// `rect` has three positional inputs (a point and a like-unit pair), two kinds.
    #[test]
    fn no_base_word_has_more_than_two_kinds_of_input() {
        let l = base();
        for e in l.entries() {
            let mut kinds = e.signature.input_types();
            kinds.sort_by_key(|t| t.name());
            kinds.dedup();
            assert!(kinds.len() <= 2, "{} takes {:?}", e.name, kinds);
        }
        let mut three: Vec<&str> = l
            .entries()
            .iter()
            .filter(|e| e.signature.inputs.len() > 2)
            .map(|e| e.name.as_str())
            .collect();
        three.sort_unstable();
        assert_eq!(three, vec!["rect"]);
    }

    #[test]
    fn vocabulary_serves_every_word() {
        let v = match vocabulary() {
            Ok(v) => v,
            Err(e) => panic!("{e:?}"),
        };
        assert_eq!(v.len(), base_words().len());
        let pad = v.iter().find(|w| w.name == "pad");
        assert_eq!(
            pad.map(|w| (w.signature.as_str(), w.binds)),
            Some(("( sketch length -- solid )", Some(Word::Pad)))
        );
        assert!(
            v.iter()
                .all(|w| !w.gloss.is_empty() && !w.example.is_empty())
        );
        // every set of inputs is served: faces, edges, a tbd part, in an
        // assembly an instance's interface (T3.4), or a datum plane
        // (cad-core-017 ruling OQ1)
        let expose = v.iter().find(|w| w.name == "expose");
        assert_eq!(expose.map(|w| w.signature.split(" or ").count()), Some(5));
    }

    fn word(slots: &str) -> String {
        format!("(word w :op rect {slots})")
    }

    const SIG: &str = ":inputs [] :outputs []";
    const GLOSS: &str = ":gloss \"does a thing\"";
    const EXAMPLE: &str = ":example \"w\"";

    fn refused(src: &str) -> Option<Refusal> {
        Lexicon::from_source(src).err().map(|e| e.reason)
    }

    #[test]
    fn a_complete_word_is_accepted() {
        assert!(Lexicon::from_source(&word(&format!("{SIG} {GLOSS} {EXAMPLE}"))).is_ok());
    }

    /// Red (rule 11): a word missing its signature, gloss or example is refused.
    #[test]
    fn a_word_without_a_signature_gloss_or_example_is_refused() {
        assert_eq!(
            refused(&word(&format!("{GLOSS} {EXAMPLE}"))),
            Some(Refusal::MissingSignature)
        );
        assert_eq!(
            refused(&word(&format!(":inputs [] {GLOSS} {EXAMPLE}"))),
            Some(Refusal::MissingSignature)
        );
        assert_eq!(
            refused(&word(&format!("{SIG} {EXAMPLE}"))),
            Some(Refusal::MissingGloss)
        );
        assert_eq!(
            refused(&word(&format!("{SIG} {GLOSS}"))),
            Some(Refusal::MissingExample)
        );
        assert_eq!(
            refused(&word(&format!("{SIG} :gloss \"  \" {EXAMPLE}"))),
            Some(Refusal::MissingGloss)
        );
    }

    #[test]
    fn bad_words_are_refused_with_a_reason() {
        let ok = format!("{SIG} {GLOSS} {EXAMPLE}");
        assert_eq!(refused(&format!("(word w {ok})")), Some(Refusal::MissingOp));
        assert_eq!(
            refused(&format!("(word w :op nonsense {ok})")),
            Some(Refusal::UnknownOp("nonsense".into()))
        );
        assert_eq!(
            refused(&format!("(word w :op rect :binds nonsense {ok})")),
            Some(Refusal::UnknownBinding("nonsense".into()))
        );
        assert_eq!(
            refused(&format!(
                "(word w :op rect :inputs [(x mass)] :outputs [] {GLOSS} {EXAMPLE})"
            )),
            Some(Refusal::UnknownType("mass".into()))
        );
        let dup = format!("{} {}", word(&ok), word(&ok));
        assert_eq!(refused(&dup), Some(Refusal::Duplicate));
    }

    #[test]
    fn a_non_word_atom_or_bad_syntax_is_refused() {
        assert!(matches!(
            refused("(verb v :gloss \"x\")"),
            Some(Refusal::Syntax(_))
        ));
        assert!(matches!(refused("(word w"), Some(Refusal::Syntax(_))));
    }

    #[test]
    fn sketch_serves_both_of_its_signatures() {
        let v = vocabulary().unwrap();
        let sketch = v.iter().find(|w| w.name == "sketch").unwrap();
        assert_eq!(
            sketch.signature,
            "( plane -- sketch ) or ( face -- sketch )"
        );
        let centre = v.iter().find(|w| w.name == "centre-of").unwrap();
        assert_eq!(centre.signature, "( face -- centre )");
        assert_eq!(centre.domain, "reference");
    }
}
