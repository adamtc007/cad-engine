//! The checker: symbolic execution of the word stream against a cad-board Board.
//!
//! Every word has a declared signature, held in the lexicon or in a definition.
//! The checker verifies stack effects against it, and at each word asks the
//! board whether the word is legal here and, if not, reports the board's Why.
//! A definition's declared signature is checked against the effect inferred
//! from its body; a stack comment is checked against the word it follows.
//!
//! The Board returned is the *predicted* board (intent tier, Law 5): a sketch
//! whose DoF ledger balances is recorded as solved to zero, and a pad or
//! pocket as built with the facts the board predicts for it. Nothing here asks
//! the kernel or the solver; rehearsal replaces these predictions with facts.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Mutex;

use cad_board::api::{
    Board, ConstraintKind, Cursor, EdgeKind, FeatureKind, FeatureState, NodeId, ProfileShape,
    SketchDof, SketchGeometryKind, SketchState, Unsupported, Verdict,
};
use dsl_diagnostics::{DiagnosticBag, DiagnosticSeverity};

use crate::lexicon::{Entry, Lexicon, Op};
use crate::problem::{Missing, NamedWhy, Problem, ProblemKind};
use crate::reader::{self, StackComment, Token, TokenKind};
use crate::types::{Anchor, Literal, Loc, Param, Signature, Terminator, Ty};

/// Words about this long are factored (V&S: Vocabulary discipline).
const LONG_DEFINITION: usize = 7;
/// More than this many inputs take named values (V&S: Vocabulary discipline).
const MAX_INPUTS: usize = 2;

/// What `check` returns: the predicted board, the problems found, the types
/// left on the stack, and how many builds could not be predicted.
#[derive(Debug)]
pub struct Report {
    pub board: Board,
    pub problems: Vec<Problem>,
    pub stack: Vec<Ty>,
    /// Builds the board could not predict; the kernel's word will be needed.
    pub unpredicted: usize,
}

impl Report {
    pub fn has_errors(&self) -> bool {
        self.problems
            .iter()
            .any(|p| p.kind.severity() == DiagnosticSeverity::Error)
    }

    /// No problem of any severity.
    pub fn is_clean(&self) -> bool {
        self.problems.is_empty()
    }

    /// The problems as dsl-diagnostics, with line and column.
    pub fn diagnostics(&self, file: &str) -> DiagnosticBag {
        let mut bag = DiagnosticBag::new();
        for p in &self.problems {
            bag.push(p.diagnostic(file));
        }
        bag
    }
}

/// Read and check `src` against the lexicon.
pub fn check(src: &str, lexicon: &Lexicon) -> Report {
    let read = reader::read(src);
    let mut m = Machine::new(lexicon, Mode::Check, HashMap::new());
    m.problems = read.problems;
    m.run(&read.tokens);
    m.finish();
    let mut problems = m.problems;
    problems.sort_by_key(|p| (p.loc.line, p.loc.col));
    Report {
        board: m.board,
        problems,
        stack: m.stack.iter().map(|s| s.ty).collect(),
        unpredicted: m.unpredicted,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// Types, contexts, legality and the board.
    Check,
    /// Types and contexts only: the body of a definition, whose inputs are not yet known.
    Infer,
}

#[derive(Clone, Debug)]
enum Value {
    Num(f64),
    Anchor(Anchor),
    Terminator(Terminator),
    /// The handle `sketch` leaves for `end-sketch`.
    OpenSketch,
    Sketch(NodeId),
    Solid,
    /// A stand-in in a definition body, whose value is not known.
    Unknown,
    /// Follows an error already reported, so it is not reported again.
    Poison,
}

impl Value {
    fn num(&self) -> Option<f64> {
        if let Value::Num(v) = self {
            Some(*v)
        } else {
            None
        }
    }

    fn anchor(&self) -> Option<Anchor> {
        if let Value::Anchor(a) = self {
            Some(*a)
        } else {
            None
        }
    }

    fn terminator(&self) -> Option<Terminator> {
        if let Value::Terminator(t) = self {
            Some(*t)
        } else {
            None
        }
    }

    fn is_poison(&self) -> bool {
        matches!(self, Value::Poison)
    }
}

#[derive(Clone, Debug)]
struct Slot {
    ty: Ty,
    value: Value,
}

impl Slot {
    fn poison(ty: Ty) -> Slot {
        Slot {
            ty,
            value: Value::Poison,
        }
    }
}

struct Open {
    name: String,
    loc: Loc,
    dof: SketchDof,
    shape: Option<ProfileShape>,
    /// A problem was reported inside it; its close and its name stay quiet.
    broken: bool,
}

struct Named {
    key: String,
    /// `None` when its value was missing or bare; that was reported already.
    lit: Option<Literal>,
    loc: Loc,
}

struct Definition {
    name: String,
    signature: Signature,
    body: Vec<Token>,
}

struct Last {
    word: String,
    signature: Signature,
    line: u32,
}

struct Machine<'a> {
    lex: &'a Lexicon,
    mode: Mode,
    board: Board,
    stack: Vec<Slot>,
    /// Inputs a definition body reached for below its own values, deepest first.
    inferred: Vec<Ty>,
    defs: HashMap<String, Rc<Definition>>,
    names: HashMap<String, Slot>,
    frame: Option<Loc>,
    open: Option<Open>,
    last: Option<Last>,
    /// Depth of definition expansion; comments in a body were checked when it was defined.
    depth: usize,
    problems: Vec<Problem>,
    unpredicted: usize,
}

static INTERNED: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Board labels are `&'static str`; source names are interned once each.
fn intern(s: &str) -> &'static str {
    let mut seen = INTERNED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(found) = seen.iter().find(|x| **x == s) {
        return found;
    }
    let leaked: &'static str = Box::leak(s.to_owned().into_boxed_str());
    seen.push(leaked);
    leaked
}

/// A sketch's label on the board: its source name, first letter upper-cased.
fn label(name: &str) -> &'static str {
    let mut chars = name.chars();
    let titled: String = match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    };
    intern(&titled)
}

fn end(board: &Board) -> Cursor {
    board.cursors().last().unwrap_or_else(|| board.start())
}

fn rect_dof(d: SketchDof, anchor: Anchor) -> Result<SketchDof, Unsupported> {
    use ConstraintKind::{Coincident, DistanceX, DistanceY, Horizontal, Lock, Vertical};
    let d = d
        .geometry(SketchGeometryKind::Line, 4)?
        .constraint(Coincident, 4)
        .constraint(Horizontal, 2)
        .constraint(Vertical, 2)
        .constraint(DistanceX, 1)
        .constraint(DistanceY, 1);
    Ok(match anchor {
        Anchor::Origin => d.constraint(Lock, 1),
    })
}

fn circle_dof(d: SketchDof) -> Result<SketchDof, Unsupported> {
    use ConstraintKind::{Diameter, DistanceX, DistanceY};
    Ok(d.geometry(SketchGeometryKind::Circle, 1)?
        .constraint(DistanceX, 1)
        .constraint(DistanceY, 1)
        .constraint(Diameter, 1))
}

impl<'a> Machine<'a> {
    fn new(lex: &'a Lexicon, mode: Mode, defs: HashMap<String, Rc<Definition>>) -> Self {
        Machine {
            lex,
            mode,
            board: Board::new(),
            stack: Vec::new(),
            inferred: Vec::new(),
            defs,
            names: HashMap::new(),
            frame: None,
            open: None,
            last: None,
            depth: 0,
            problems: Vec::new(),
            unpredicted: 0,
        }
    }

    fn problem(&mut self, kind: ProblemKind, loc: Loc) {
        self.problems.push(Problem::new(kind, loc));
    }

    fn board_problem(&mut self, e: impl std::fmt::Debug, loc: Loc) {
        self.problem(ProblemKind::Board(format!("{e:?}")), loc);
    }

    fn finish(&mut self) {
        if let Some(open) = self.open.take()
            && !open.broken
        {
            self.problem(ProblemKind::UnclosedSketch(open.name), open.loc);
        }
        if let Some(loc) = self.frame.take() {
            self.problem(ProblemKind::UnusedFrame, loc);
        }
    }

    fn run(&mut self, toks: &[Token]) {
        let mut i = 0;
        while i < toks.len() {
            let t = &toks[i];
            match &t.kind {
                TokenKind::Comment(_) => i += 1,
                TokenKind::Literal(l) => {
                    self.stack.push(Slot {
                        ty: l.ty(),
                        value: Value::Num(l.value),
                    });
                    i += 1;
                }
                TokenKind::BareNumber => {
                    self.stack.push(Slot::poison(Ty::Length));
                    i += 1;
                }
                TokenKind::Named(key) => {
                    self.problem(
                        ProblemKind::NamedValue {
                            word: String::new(),
                            key: key.clone(),
                            why: NamedWhy::NoWord,
                        },
                        t.loc,
                    );
                    i += 1;
                }
                TokenKind::Stack(sc) => {
                    self.annotate(sc, t.loc);
                    i += 1;
                }
                TokenKind::DefStart => i = self.define(toks, i),
                TokenKind::DefEnd => {
                    self.problem(ProblemKind::StrayDefinitionEnd, t.loc);
                    i += 1;
                }
                TokenKind::Word(_) => i = self.word(toks, i),
            }
        }
    }

    // ---- stack ------------------------------------------------------------

    fn pop(&mut self, ty: Ty) -> Option<Slot> {
        if let Some(s) = self.stack.pop() {
            return Some(s);
        }
        match self.mode {
            Mode::Infer => {
                self.inferred.insert(0, ty);
                Some(Slot {
                    ty,
                    value: Value::Unknown,
                })
            }
            Mode::Check => None,
        }
    }

    /// Pop a word's inputs, top first, checking each against the signature.
    /// `None` after any problem; the inputs are consumed either way.
    fn pop_args(&mut self, word: &str, params: &[Param], loc: Loc) -> Option<Vec<Slot>> {
        if self.mode == Mode::Check && self.stack.len() < params.len() {
            self.problem(
                ProblemKind::StackUnderflow {
                    word: word.to_owned(),
                    wants: params.len(),
                    has: self.stack.len(),
                },
                loc,
            );
            self.stack.clear();
            return None;
        }
        let mut got = Vec::with_capacity(params.len());
        let mut ok = true;
        for p in params.iter().rev() {
            let slot = self.pop(p.ty)?;
            if !slot.value.is_poison() && slot.ty != p.ty {
                self.problem(
                    ProblemKind::TypeMismatch {
                        word: word.to_owned(),
                        expected: p.ty,
                        found: slot.ty,
                    },
                    loc,
                );
                ok = false;
            }
            got.push(slot);
        }
        got.reverse();
        ok.then_some(got)
    }

    fn push_outputs(&mut self, sig: &Signature, values: Option<Vec<Value>>) {
        match values {
            Some(vs) if vs.len() == sig.outputs.len() => {
                for (p, value) in sig.outputs.iter().zip(vs) {
                    self.stack.push(Slot { ty: p.ty, value });
                }
            }
            Some(_) | None => {
                for p in &sig.outputs {
                    self.stack.push(Slot::poison(p.ty));
                }
            }
        }
    }

    // ---- words ------------------------------------------------------------

    fn word(&mut self, toks: &[Token], i: usize) -> usize {
        let TokenKind::Word(w) = &toks[i].kind else {
            return i + 1;
        };
        let loc = toks[i].loc;
        let mut j = i + 1;
        let mut named = Vec::new();
        while let Some(Token {
            kind: TokenKind::Named(key),
            loc: key_loc,
        }) = toks.get(j)
        {
            match toks.get(j + 1) {
                Some(Token {
                    kind: TokenKind::Literal(l),
                    loc: lit_loc,
                }) => {
                    named.push(Named {
                        key: key.clone(),
                        lit: Some(*l),
                        loc: key_loc.through(*lit_loc),
                    });
                    j += 2;
                }
                Some(Token {
                    kind: TokenKind::BareNumber,
                    ..
                }) => {
                    named.push(Named {
                        key: key.clone(),
                        lit: None,
                        loc: *key_loc,
                    });
                    j += 2;
                }
                Some(_) | None => {
                    self.problem(
                        ProblemKind::NamedValue {
                            word: w.clone(),
                            key: key.clone(),
                            why: NamedWhy::NoValue,
                        },
                        *key_loc,
                    );
                    named.push(Named {
                        key: key.clone(),
                        lit: None,
                        loc: *key_loc,
                    });
                    j += 1;
                }
            }
        }
        let lex = self.lex;
        if let Some(entry) = lex.get(w) {
            let mut name = None;
            if entry.takes_name
                && let Some(Token {
                    kind: TokenKind::Word(n),
                    loc: name_loc,
                }) = toks.get(j)
            {
                name = Some((n.clone(), *name_loc));
                j += 1;
            }
            self.exec(entry, loc, &named, name);
        } else if let Some(def) = self.defs.get(w).cloned() {
            self.call(&def, loc, &named);
        } else if let Some(slot) = self.names.get(w).cloned() {
            self.validate_named(w, &[], &named, loc);
            self.stack.push(slot);
            self.last = None;
        } else {
            self.problem(ProblemKind::UnknownWord(w.clone()), loc);
        }
        j
    }

    fn validate_named(&mut self, word: &str, declared: &[Param], given: &[Named], loc: Loc) {
        let mut seen: Vec<&str> = Vec::new();
        for g in given {
            let problem = |why| ProblemKind::NamedValue {
                word: word.to_owned(),
                key: g.key.clone(),
                why,
            };
            if seen.contains(&g.key.as_str()) {
                self.problem(problem(NamedWhy::Duplicate), g.loc);
                continue;
            }
            seen.push(&g.key);
            match declared.iter().find(|p| p.label == g.key) {
                None => self.problem(problem(NamedWhy::Unknown), g.loc),
                Some(p) => {
                    if let Some(l) = g.lit
                        && l.ty() != p.ty
                    {
                        self.problem(
                            problem(NamedWhy::Wrong {
                                expected: p.ty,
                                found: l.ty(),
                            }),
                            g.loc,
                        );
                    }
                }
            }
        }
        for p in declared {
            if !seen.contains(&p.label.as_str()) {
                self.problem(
                    ProblemKind::NamedValue {
                        word: word.to_owned(),
                        key: p.label.clone(),
                        why: NamedWhy::Missing,
                    },
                    loc,
                );
            }
        }
    }

    fn exec(&mut self, e: &Entry, loc: Loc, named: &[Named], name: Option<(String, Loc)>) {
        self.validate_named(&e.name, &e.signature.named, named, loc);
        // `sketch` uses the chosen plane whether or not the rest of it succeeds.
        let framed = if matches!(e.op, Op::OpenSketch) {
            self.frame.take().is_some()
        } else {
            true
        };
        let mut ok = true;
        if self.mode == Mode::Check
            && let Some(w) = e.binds
            && let Verdict::Illegal(why) = self.board.verdict(w, end(&self.board))
        {
            self.problem(
                ProblemKind::Illegal {
                    word: e.name.clone(),
                    why,
                },
                loc,
            );
            ok = false;
        }
        let args = self.pop_args(&e.name, &e.signature.inputs, loc);
        let outputs = match (ok, args) {
            (true, Some(args)) => self.effect(e, &args, loc, name, framed),
            (false, Some(_)) | (true | false, None) => None,
        };
        if outputs.is_none()
            && matches!(e.op, Op::Rect | Op::Circle)
            && let Some(open) = self.open.as_mut()
        {
            open.broken = true;
        }
        self.push_outputs(&e.signature, outputs);
        self.last = Some(Last {
            word: e.name.clone(),
            signature: e.signature.clone(),
            line: loc.line,
        });
    }

    fn call(&mut self, def: &Rc<Definition>, loc: Loc, named: &[Named]) {
        self.validate_named(&def.name, &[], named, loc);
        match self.mode {
            Mode::Infer => {
                let args = self.pop_args(&def.name, &def.signature.inputs, loc);
                let outputs = args.map(|_| {
                    def.signature
                        .outputs
                        .iter()
                        .map(|_| Value::Unknown)
                        .collect()
                });
                self.push_outputs(&def.signature, outputs);
            }
            Mode::Check => {
                self.depth += 1;
                self.run(&def.body);
                self.depth -= 1;
            }
        }
        self.last = Some(Last {
            word: def.name.clone(),
            signature: def.signature.clone(),
            line: loc.line,
        });
    }

    fn annotate(&mut self, sc: &StackComment, loc: Loc) {
        if self.depth > 0 {
            return;
        }
        let verdict = match &self.last {
            Some(last) if last.line == loc.line => {
                if last.signature.matches_comment(&sc.inputs, &sc.outputs) {
                    None
                } else {
                    Some(ProblemKind::CommentMismatch {
                        word: last.word.clone(),
                        declared: crate::types::render_effect(
                            sc.inputs.iter().map(String::as_str),
                            sc.outputs.iter().map(String::as_str),
                        ),
                        actual: last.signature.render(),
                    })
                }
            }
            Some(_) | None => Some(ProblemKind::OrphanComment),
        };
        if let Some(kind) = verdict {
            self.problem(kind, loc);
        }
    }

    // ---- what the base words do ---------------------------------------------

    fn positive(&mut self, word: &str, slot: &Slot, loc: Loc) -> bool {
        match slot.value.num() {
            Some(v) if v <= 0.0 => {
                self.problem(
                    ProblemKind::NonPositive {
                        word: word.to_owned(),
                    },
                    loc,
                );
                false
            }
            Some(_) | None => true,
        }
    }

    /// The outputs of a base word, or `None` after a problem.
    fn effect(
        &mut self,
        e: &Entry,
        args: &[Slot],
        loc: Loc,
        name: Option<(String, Loc)>,
        framed: bool,
    ) -> Option<Vec<Value>> {
        match e.op {
            Op::Frame(plane) => {
                match plane {
                    crate::types::Plane::Xy => {}
                }
                if self.frame.is_some() {
                    self.problem(ProblemKind::FramePending, loc);
                    return None;
                }
                self.frame = Some(loc);
                Some(Vec::new())
            }
            Op::OpenSketch => {
                if let Some(open) = &self.open {
                    let n = open.name.clone();
                    self.problem(ProblemKind::SketchOpen(n), loc);
                    return None;
                }
                if !framed {
                    self.problem(ProblemKind::NoFrame, loc);
                }
                let Some((name, name_loc)) = name else {
                    self.problem(
                        ProblemKind::NameMissing {
                            word: e.name.clone(),
                        },
                        loc,
                    );
                    self.open_broken(String::new(), loc);
                    return None;
                };
                if self.lex.get(&name).is_some() || self.defs.contains_key(&name) {
                    self.open_broken(name.clone(), name_loc);
                    self.problem(ProblemKind::ReservedName(name), name_loc);
                    return None;
                }
                if self.names.contains_key(&name) {
                    self.open_broken(name.clone(), name_loc);
                    self.problem(ProblemKind::NameTaken(name), name_loc);
                    return None;
                }
                self.open = Some(Open {
                    name,
                    loc: name_loc,
                    dof: SketchDof::default(),
                    shape: None,
                    broken: false,
                });
                Some(vec![Value::OpenSketch])
            }
            Op::CloseSketch => {
                if self.open.is_none() {
                    self.problem(
                        ProblemKind::NoOpenSketch {
                            word: e.name.clone(),
                        },
                        loc,
                    );
                    return None;
                }
                if matches!(args[0].value, Value::Sketch(_)) {
                    self.problem(ProblemKind::SketchClosed, loc);
                    return None;
                }
                let open = self.open.take()?;
                if open.broken {
                    if !open.name.is_empty() && self.lex.get(&open.name).is_none() {
                        self.names
                            .entry(open.name)
                            .or_insert_with(|| Slot::poison(Ty::Sketch));
                    }
                    return Some(Vec::new());
                }
                let Some(shape) = open.shape else {
                    self.problem(ProblemKind::EmptySketch(open.name), loc);
                    return None;
                };
                let value = match self.mode {
                    Mode::Infer => Value::Unknown,
                    Mode::Check => Value::Sketch(self.put_sketch(&open, shape, loc)?),
                };
                self.names.insert(
                    open.name,
                    Slot {
                        ty: Ty::Sketch,
                        value,
                    },
                );
                Some(Vec::new())
            }
            Op::Rect => {
                self.positive(&e.name, &args[0], loc);
                self.positive(&e.name, &args[1], loc);
                let anchor = args[2].value.anchor().unwrap_or(Anchor::Origin);
                self.profile(e, loc, ProfileShape::Polygon { sides: 4 }, |d| {
                    rect_dof(d, anchor)
                })
            }
            Op::Circle => {
                self.positive(&e.name, &args[2], loc);
                self.profile(e, loc, ProfileShape::Circle, circle_dof)
            }
            Op::Pad => {
                self.positive(&e.name, &args[1], loc);
                self.feature(e, loc, FeatureKind::Pad, "Pad", &args[0])
            }
            Op::Pocket => {
                if let Some(t) = args[1].value.terminator() {
                    match t {
                        Terminator::Through => {}
                    }
                }
                self.feature(e, loc, FeatureKind::Pocket, "Pocket", &args[0])
            }
            Op::PushAnchor(a) => Some(vec![Value::Anchor(a)]),
            Op::PushTerminator(t) => Some(vec![Value::Terminator(t)]),
        }
    }

    /// Open a sketch that swallows what follows it, after its `sketch` was refused.
    fn open_broken(&mut self, name: String, loc: Loc) {
        self.open = Some(Open {
            name,
            loc,
            dof: SketchDof::default(),
            shape: None,
            broken: true,
        });
    }

    /// Add a profile to the open sketch: its geometry and constraints.
    fn profile(
        &mut self,
        e: &Entry,
        loc: Loc,
        shape: ProfileShape,
        dof: impl FnOnce(SketchDof) -> Result<SketchDof, Unsupported>,
    ) -> Option<Vec<Value>> {
        let Some(open) = self.open.as_ref() else {
            self.problem(
                ProblemKind::NoOpenSketch {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        if open.shape.is_some() {
            self.problem(ProblemKind::SecondProfile, loc);
            return None;
        }
        match dof(open.dof) {
            Ok(d) => {
                if let Some(open) = self.open.as_mut() {
                    open.dof = d;
                    open.shape = Some(shape);
                }
                Some(Vec::new())
            }
            Err(Unsupported(kind)) => {
                self.problem(ProblemKind::Unsupported(kind), loc);
                None
            }
        }
    }

    /// A closed sketch goes on the board, predicted solved by its DoF ledger.
    fn put_sketch(&mut self, open: &Open, shape: ProfileShape, loc: Loc) -> Option<NodeId> {
        let id = self.board.add_sketch(label(&open.name), open.dof);
        let done = self
            .board
            .set_shape(id, shape)
            .and_then(|()| self.board.record_solve(id, open.dof.remaining()));
        match done {
            Ok(()) => Some(id),
            Err(e) => {
                self.board_problem(e, loc);
                None
            }
        }
    }

    /// The sketch a pad or pocket was given, if it is free and fully constrained.
    fn free_sketch(&mut self, slot: &Slot, loc: Loc) -> Option<NodeId> {
        match &slot.value {
            Value::Sketch(id) => match self.board.sketch_state(*id, end(&self.board)) {
                Some(SketchState::FullyConstrained) => Some(*id),
                other @ (Some(
                    SketchState::Declared
                    | SketchState::Solved { .. }
                    | SketchState::RedundantOrDegenerate { .. }
                    | SketchState::Consumed,
                )
                | None) => {
                    self.problem(ProblemKind::SketchNotFree { state: other }, loc);
                    None
                }
            },
            Value::OpenSketch => {
                self.problem(ProblemKind::SketchStillOpen, loc);
                None
            }
            Value::Num(_)
            | Value::Anchor(_)
            | Value::Terminator(_)
            | Value::Solid
            | Value::Unknown
            | Value::Poison => None,
        }
    }

    /// Add a feature on the profile: based on the tip, built as the board predicts.
    fn feature(
        &mut self,
        e: &Entry,
        loc: Loc,
        kind: FeatureKind,
        label: &'static str,
        profile: &Slot,
    ) -> Option<Vec<Value>> {
        if self.mode == Mode::Infer {
            return Some(vec![Value::Unknown]);
        }
        let sketch = self.free_sketch(profile, loc)?;
        let tip = self.board.tip(end(&self.board));
        let id = self.board.add_feature(label, kind);
        let linked = tip
            .map_or(Ok(()), |t| self.board.link(EdgeKind::BaseOf, t, id))
            .and_then(|()| self.board.link(EdgeKind::ProfileOf, sketch, id));
        if let Err(err) = linked {
            self.board_problem(err, loc);
            return None;
        }
        match self.board.postcondition(id) {
            Ok(facts) => {
                if let Err(err) = self.board.record_build(id, FeatureState::Built(facts)) {
                    self.board_problem(err, loc);
                    return None;
                }
            }
            Err(gap) => {
                self.unpredicted += 1;
                self.problem(
                    ProblemKind::Unpredicted {
                        word: e.name.clone(),
                        gap,
                    },
                    loc,
                );
            }
        }
        Some(vec![Value::Solid])
    }

    // ---- definitions --------------------------------------------------------

    /// `: name ( sig ) \ gloss \ example: ... body ;` Returns the index after `;`.
    fn define(&mut self, toks: &[Token], i: usize) -> usize {
        let start = toks[i].loc;
        let Some(rel) = toks[i + 1..]
            .iter()
            .position(|t| matches!(t.kind, TokenKind::DefEnd))
        else {
            self.problem(ProblemKind::UnterminatedDefinition, start);
            return toks.len();
        };
        let end = i + 1 + rel;
        self.define_from(&toks[i + 1..end], start);
        end + 1
    }

    fn define_from(&mut self, header: &[Token], start: Loc) {
        let Some(Token {
            kind: TokenKind::Word(name),
            loc: name_loc,
        }) = header.first()
        else {
            self.problem(
                ProblemKind::IncompleteDefinition {
                    word: String::new(),
                    missing: Missing::Name,
                },
                start,
            );
            return;
        };
        let incomplete = |missing| ProblemKind::IncompleteDefinition {
            word: name.clone(),
            missing,
        };
        let Some(Token {
            kind: TokenKind::Stack(sc),
            loc: sig_loc,
        }) = header.get(1)
        else {
            self.problem(incomplete(Missing::Signature), *name_loc);
            return;
        };
        let gloss = match header.get(2) {
            Some(Token {
                kind: TokenKind::Comment(c),
                ..
            }) if !c.is_empty() && !c.starts_with("example:") => Some(c),
            Some(_) | None => None,
        };
        if gloss.is_none() {
            self.problem(incomplete(Missing::Gloss), *name_loc);
            return;
        }
        let example = match header.get(3) {
            Some(Token {
                kind: TokenKind::Comment(c),
                ..
            }) => c
                .strip_prefix("example:")
                .map(str::trim)
                .filter(|rest| !rest.is_empty()),
            Some(_) | None => None,
        };
        if example.is_none() {
            self.problem(incomplete(Missing::Example), *name_loc);
            return;
        }
        let types = |items: &[String]| -> Result<Vec<Ty>, String> {
            items
                .iter()
                .map(|s| Ty::parse(s).ok_or_else(|| s.clone()))
                .collect()
        };
        let (Ok(inputs), Ok(outputs)) = (types(&sc.inputs), types(&sc.outputs)) else {
            self.problem(
                ProblemKind::BadStackComment(
                    "a definition's signature names types: length, angle, diameter, anchor, terminator, sketch, solid"
                        .to_owned(),
                ),
                *sig_loc,
            );
            return;
        };
        if self.lex.get(name).is_some()
            || self.defs.contains_key(name)
            || self.names.contains_key(name)
        {
            self.problem(ProblemKind::ReservedName(name.clone()), *name_loc);
            return;
        }
        if inputs.len() > MAX_INPUTS {
            self.problem(
                ProblemKind::TooManyInputs {
                    word: name.clone(),
                    count: inputs.len(),
                },
                *sig_loc,
            );
            return;
        }
        let mut body = Vec::new();
        for t in &header[4..] {
            match &t.kind {
                TokenKind::Comment(_) => {}
                TokenKind::DefStart => self.problem(ProblemKind::NestedDefinition, t.loc),
                TokenKind::Word(_)
                | TokenKind::Literal(_)
                | TokenKind::BareNumber
                | TokenKind::Named(_)
                | TokenKind::Stack(_)
                | TokenKind::DefEnd => body.push(t.clone()),
            }
        }
        let words = body
            .iter()
            .filter(|t| matches!(t.kind, TokenKind::Word(_)))
            .count();
        if words > LONG_DEFINITION {
            self.problem(
                ProblemKind::LongDefinition {
                    word: name.clone(),
                    words,
                },
                *name_loc,
            );
        }
        let mut sub = Machine::new(self.lex, Mode::Infer, self.defs.clone());
        sub.run(&body);
        sub.finish();
        let sub_failed = sub
            .problems
            .iter()
            .any(|p| p.kind.severity() == DiagnosticSeverity::Error);
        let got_in = sub.inferred.clone();
        let got_out: Vec<Ty> = sub.stack.iter().map(|s| s.ty).collect();
        self.problems.append(&mut sub.problems);
        if sub_failed {
            return;
        }
        let inferred = Signature::of_types(&got_in, &got_out);
        let declared = Signature::of_types(&inputs, &outputs);
        if inferred != declared {
            self.problem(
                ProblemKind::SignatureMismatch {
                    word: name.clone(),
                    declared: declared.render(),
                    inferred: inferred.render(),
                },
                *sig_loc,
            );
            return;
        }
        self.defs.insert(
            name.clone(),
            Rc::new(Definition {
                name: name.clone(),
                signature: declared,
                body,
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_board::api::{Facts, Why};

    fn lex() -> Lexicon {
        match Lexicon::base() {
            Ok(l) => l,
            Err(e) => panic!("{e:?}"),
        }
    }

    fn run(src: &str) -> Report {
        check(src, &lex())
    }

    fn kinds(r: &Report) -> Vec<ProblemKind> {
        r.problems.iter().map(|p| p.kind.clone()).collect()
    }

    fn at(r: &Report) -> Vec<(u32, u32)> {
        r.problems.iter().map(|p| (p.loc.line, p.loc.col)).collect()
    }

    const OUTLINE: &str = "xy :at 0 mm sketch outline 40 mm 20 mm origin rect end-sketch\n";
    const BORE: &str = "xy :at 10 mm sketch bore 12 mm 10 mm Ø10 mm circle end-sketch\n";

    #[test]
    fn the_plate_checks_clean() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\n{BORE}bore through pocket\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Solid, Ty::Solid]);
        assert_eq!(r.unpredicted, 0);
    }

    /// Red: bare numbers fail with their own spans, and do not cascade.
    #[test]
    fn bare_numbers_fail_with_spans_and_no_cascade() {
        let r = run("xy :at 0 mm sketch s\n  40 20 origin rect\nend-sketch\n");
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::BareNumber, ProblemKind::BareNumber]
        );
        assert_eq!(at(&r), vec![(2, 3), (2, 6)]);
    }

    /// Red: pocket before pad is illegal, with the board's Why, at the word.
    #[test]
    fn pocket_before_pad_is_illegal_with_the_boards_why() {
        let r = run(&format!("{OUTLINE}{BORE}bore through pocket\n"));
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::Illegal {
                word: "pocket".into(),
                why: Why::NoSolid
            }]
        );
        assert_eq!(at(&r), vec![(3, 14)]);
        assert!(r.has_errors());
    }

    /// The literal form from the prompt: `bore pocket` is illegal and, with no
    /// terminator, also underflows.
    #[test]
    fn bore_pocket_without_a_terminator_is_illegal_and_underflows() {
        let r = run(&format!("{OUTLINE}{BORE}bore pocket\n"));
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::Illegal {
                    word: "pocket".into(),
                    why: Why::NoSolid
                },
                ProblemKind::StackUnderflow {
                    word: "pocket".into(),
                    wants: 2,
                    has: 1
                },
            ]
        );
    }

    #[test]
    fn pad_with_no_sketch_is_illegal_for_want_of_a_profile() {
        let r = run("outline 10 mm pad\n");
        assert!(kinds(&r).contains(&ProblemKind::Illegal {
            word: "pad".into(),
            why: Why::NoFreeProfile
        }));
    }

    #[test]
    fn diagnostics_carry_line_column_code_and_severity() {
        let r = run("xy :at 0 mm sketch s 40 20 origin rect end-sketch\n");
        let bag = r.diagnostics("t.cad");
        assert_eq!(bag.diagnostics.len(), 2);
        let d = &bag.diagnostics[0];
        assert_eq!(d.code.as_deref(), Some("C0001"));
        assert_eq!(d.severity, DiagnosticSeverity::Error);
        let span = d
            .span
            .as_ref()
            .map(|s| (s.file.as_str(), s.start_line, s.start_col));
        assert_eq!(span, Some(("t.cad", 1, 22)));
    }

    // ---- definitions -------------------------------------------------------

    const BLANK: &str = ": blank ( -- sketch )\n  \\ the 40 x 20 blank outline\n  \\ example: blank\n  xy :at 0 mm sketch b 40 mm 20 mm origin rect end-sketch b ;\n";

    #[test]
    fn a_definition_checks_and_is_usable() {
        let r = run(&format!("{BLANK}blank 10 mm pad\n"));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.stack, vec![Ty::Solid]);
        assert_eq!(r.board.names(), vec!["B", "Pad"]);
    }

    /// Red (rule 11): a definition with no example is refused, and not defined.
    #[test]
    fn a_definition_without_an_example_is_refused() {
        let r = run(
            ": blank ( -- sketch )\n  \\ the blank\n  xy :at 0 mm sketch b 40 mm 20 mm origin rect end-sketch b ;\nblank\n",
        );
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::IncompleteDefinition {
                    word: "blank".into(),
                    missing: Missing::Example
                },
                ProblemKind::UnknownWord("blank".into()),
            ]
        );
        assert_eq!(at(&r)[0], (1, 3));
    }

    #[test]
    fn a_definition_without_a_gloss_or_signature_is_refused() {
        let no_gloss = run(": w ( -- anchor )\n  \\ example: w\n  origin ;\n");
        assert_eq!(
            kinds(&no_gloss),
            vec![ProblemKind::IncompleteDefinition {
                word: "w".into(),
                missing: Missing::Gloss
            }]
        );
        let no_sig = run(": w\n  \\ a word\n  \\ example: w\n  origin ;\n");
        assert_eq!(
            kinds(&no_sig),
            vec![ProblemKind::IncompleteDefinition {
                word: "w".into(),
                missing: Missing::Signature
            }]
        );
        let empty_example = run(": w ( -- anchor )\n  \\ a word\n  \\ example:\n  origin ;\n");
        assert_eq!(
            kinds(&empty_example),
            vec![ProblemKind::IncompleteDefinition {
                word: "w".into(),
                missing: Missing::Example
            }]
        );
    }

    /// Red: a signature claiming ( -- solid ) on a body yielding a sketch is refused.
    #[test]
    fn a_signature_that_disagrees_with_its_body_is_refused() {
        let r = run(
            ": blank ( -- solid )\n  \\ the blank\n  \\ example: blank\n  xy :at 0 mm sketch b 40 mm 20 mm origin rect end-sketch b ;\nblank\n",
        );
        assert_eq!(
            kinds(&r),
            vec![
                ProblemKind::SignatureMismatch {
                    word: "blank".into(),
                    declared: "( -- solid )".into(),
                    inferred: "( -- sketch )".into()
                },
                ProblemKind::UnknownWord("blank".into()),
            ]
        );
        assert_eq!(at(&r)[0], (1, 9));
    }

    #[test]
    fn inputs_are_inferred_from_the_body() {
        let ok = run(
            ": thick ( sketch length -- solid )\n  \\ pad it\n  \\ example: outline 5 mm thick\n  pad ;\n",
        );
        assert!(ok.is_clean(), "{:?}", ok.problems);
        let wrong =
            run(": thick ( length -- solid )\n  \\ pad it\n  \\ example: 5 mm thick\n  pad ;\n");
        assert!(matches!(
            kinds(&wrong).as_slice(),
            [ProblemKind::SignatureMismatch { .. }]
        ));
    }

    /// Rule 11: more than two inputs take named values, so a definition may not have them.
    #[test]
    fn a_definition_with_three_inputs_is_refused() {
        let r = run(
            ": three ( length length length -- )\n  \\ eats three lengths\n  \\ example: 1 mm 2 mm 3 mm three\n  rect ;\n",
        );
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::TooManyInputs {
                word: "three".into(),
                count: 3
            }]
        );
    }

    #[test]
    fn a_definition_names_types_not_labels() {
        let r = run(": w ( -- thing )\n  \\ a word\n  \\ example: w\n  origin ;\n");
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::BadStackComment(_)]
        ));
    }

    /// Rule 11: a word of more than about seven words is factored; a warning, and still defined.
    #[test]
    fn a_long_definition_is_a_warning() {
        let r = run(
            ": eight ( -- anchor anchor anchor anchor anchor anchor anchor anchor )\n  \\ eight origins\n  \\ example: eight\n  origin origin origin origin origin origin origin origin ;\neight\n",
        );
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::LongDefinition {
                word: "eight".into(),
                words: 8
            }]
        );
        assert!(!r.has_errors());
        assert!(!r.is_clean());
        assert_eq!(r.stack.len(), 8);
    }

    #[test]
    fn definitions_cannot_nest_or_dangle() {
        let nested = run(": a ( -- anchor )\n  \\ g\n  \\ example: a\n  : b origin ; ;\n");
        assert!(
            kinds(&nested).contains(&ProblemKind::NestedDefinition) || !nested.problems.is_empty()
        );
        assert_eq!(kinds(&run(";\n")), vec![ProblemKind::StrayDefinitionEnd]);
        assert_eq!(
            kinds(&run(": a ( -- anchor )\n origin\n")),
            vec![ProblemKind::UnterminatedDefinition]
        );
    }

    #[test]
    fn a_definition_cannot_take_a_word_or_name_already_used() {
        let r = run(": pad ( -- anchor )\n  \\ g\n  \\ example: pad\n  origin ;\n");
        assert_eq!(kinds(&r), vec![ProblemKind::ReservedName("pad".into())]);
    }

    // ---- stack comments -------------------------------------------------------

    #[test]
    fn a_misdescribed_stack_comment_is_refused() {
        let r = run(&format!("{OUTLINE}outline 10 mm pad ( sketch -- solid )\n"));
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::CommentMismatch {
                word: "pad".into(),
                declared: "( sketch -- solid )".into(),
                actual: "( sketch length -- solid )".into()
            }]
        );
    }

    #[test]
    fn a_stack_comment_on_a_line_of_its_own_annotates_nothing() {
        let r = run("origin\n( -- anchor )\n");
        assert_eq!(kinds(&r), vec![ProblemKind::OrphanComment]);
    }

    // ---- types, names, contexts ----------------------------------------------

    #[test]
    fn a_wrong_type_is_reported() {
        let r = run("10 mm 10 mm pad\n");
        assert!(kinds(&r).contains(&ProblemKind::TypeMismatch {
            word: "pad".into(),
            expected: Ty::Sketch,
            found: Ty::Length
        }));
    }

    #[test]
    fn a_circle_takes_a_diameter_not_a_length() {
        let r = run("xy :at 0 mm sketch s 1 mm 2 mm 3 mm circle end-sketch\n");
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::TypeMismatch {
                word: "circle".into(),
                expected: Ty::Diameter,
                found: Ty::Length
            }]
        );
    }

    #[test]
    fn geometry_needs_an_open_sketch() {
        let r = run("40 mm 20 mm origin rect\n");
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::NoOpenSketch {
                word: "rect".into()
            }]
        );
    }

    #[test]
    fn a_sketch_needs_a_plane_and_a_name() {
        assert_eq!(
            kinds(&run("sketch s 40 mm 20 mm origin rect end-sketch\n")),
            vec![ProblemKind::NoFrame]
        );
        assert!(
            kinds(&run("xy :at 0 mm sketch\n")).contains(&ProblemKind::NameMissing {
                word: "sketch".into()
            })
        );
        assert!(
            kinds(&run("xy :at 0 mm sketch pad end-sketch\n"))
                .contains(&ProblemKind::ReservedName("pad".into()))
        );
    }

    #[test]
    fn open_and_unused_things_are_reported() {
        assert_eq!(
            kinds(&run("xy :at 0 mm sketch s 40 mm 20 mm origin rect\n")),
            vec![ProblemKind::UnclosedSketch("s".into())]
        );
        assert_eq!(kinds(&run("xy :at 0 mm\n")), vec![ProblemKind::UnusedFrame]);
        assert_eq!(
            kinds(&run("xy :at 0 mm xy :at 1 mm\n")),
            vec![ProblemKind::UnusedFrame, ProblemKind::FramePending]
        );
        assert!(
            kinds(&run("xy :at 0 mm sketch s xy :at 0 mm sketch t\n"))
                .contains(&ProblemKind::SketchOpen("s".into()))
        );
    }

    #[test]
    fn a_sketch_holds_one_profile_and_not_none() {
        assert_eq!(
            kinds(&run(
                "xy :at 0 mm sketch s 40 mm 20 mm origin rect 1 mm 1 mm Ø1 mm circle end-sketch\n"
            )),
            vec![ProblemKind::SecondProfile]
        );
        assert_eq!(
            kinds(&run("xy :at 0 mm sketch s end-sketch\n")),
            vec![ProblemKind::EmptySketch("s".into())]
        );
    }

    #[test]
    fn names_are_unique() {
        let r = run(&format!("{OUTLINE}{OUTLINE}"));
        assert_eq!(kinds(&r), vec![ProblemKind::NameTaken("outline".into())]);
    }

    #[test]
    fn dimensions_must_be_positive() {
        let r = run("xy :at 0 mm sketch s 0 mm 20 mm origin rect end-sketch\n");
        assert_eq!(
            kinds(&r),
            vec![ProblemKind::NonPositive {
                word: "rect".into()
            }]
        );
    }

    #[test]
    fn named_values_are_checked() {
        let named = |word: &str, key: &str, why| ProblemKind::NamedValue {
            word: word.into(),
            key: key.into(),
            why,
        };
        assert!(kinds(&run("xy sketch s\n")).contains(&named("xy", "at", NamedWhy::Missing)));
        assert!(kinds(&run("xy :at 0 deg\n")).contains(&named(
            "xy",
            "at",
            NamedWhy::Wrong {
                expected: Ty::Length,
                found: Ty::Angle
            }
        )));
        assert!(kinds(&run("origin :at 1 mm\n")).contains(&named(
            "origin",
            "at",
            NamedWhy::Unknown
        )));
        assert!(kinds(&run("xy :at 0 mm :at 1 mm\n")).contains(&named(
            "xy",
            "at",
            NamedWhy::Duplicate
        )));
        assert!(kinds(&run("xy :at\n")).contains(&named("xy", "at", NamedWhy::NoValue)));
        assert!(kinds(&run(":at 1 mm\n")).contains(&named("", "at", NamedWhy::NoWord)));
    }

    #[test]
    fn an_unknown_word_is_reported_at_its_span() {
        let r = run("origin chamfer\n");
        assert_eq!(kinds(&r), vec![ProblemKind::UnknownWord("chamfer".into())]);
        assert_eq!(at(&r), vec![(1, 8)]);
    }

    // ---- the board decides ---------------------------------------------------

    /// A sketch already consumed by a pad is not free, though the board
    /// finds another to make `pad` legal.
    #[test]
    fn a_consumed_sketch_cannot_be_padded_again() {
        let r = run(&format!(
            "{OUTLINE}{BORE}outline 10 mm pad\noutline 5 mm pad\n"
        ));
        assert!(kinds(&r).contains(&ProblemKind::SketchNotFree {
            state: Some(SketchState::Consumed)
        }));
    }

    #[test]
    fn a_still_open_sketch_cannot_be_padded() {
        let r = run(&format!(
            "{OUTLINE}xy :at 5 mm sketch t 10 mm 10 mm origin rect t 5 mm pad\n"
        ));
        assert!(kinds(&r).contains(&ProblemKind::SketchStillOpen));
    }

    /// Law 8: a pad onto an existing solid cannot be predicted from the counts.
    /// It is reported and counted, never silent.
    #[test]
    fn a_second_pad_is_unpredicted_and_counted() {
        let r = run(&format!(
            "{OUTLINE}{BORE}outline 10 mm pad\nbore 5 mm pad\n"
        ));
        assert_eq!(r.unpredicted, 1);
        assert!(matches!(
            kinds(&r).as_slice(),
            [ProblemKind::Unpredicted { word, .. }] if word == "pad"
        ));
        assert!(!r.has_errors());
    }

    #[test]
    fn the_board_is_built_in_history_order() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\n{BORE}bore through pocket\n"
        ));
        assert_eq!(r.board.names(), vec!["Outline", "Pad", "Bore", "Pocket"]);
    }

    #[test]
    fn a_polygon_through_pocket_is_predicted() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\nxy :at 10 mm sketch cut 10 mm 5 mm origin rect end-sketch\ncut through pocket\n"
        ));
        assert!(r.is_clean(), "{:?}", r.problems);
        assert_eq!(r.unpredicted, 0);
    }

    #[test]
    fn facts_are_the_boards_prediction() {
        let r = run(&format!(
            "{OUTLINE}outline 10 mm pad\n{BORE}bore through pocket\n"
        ));
        let facts = |name: &str| {
            let id = r.board.find(name)?;
            let at = r.board.cursor_after(name)?;
            match r.board.feature_state(id, at)? {
                FeatureState::Built(f) => Some(*f),
                FeatureState::Declared | FeatureState::Failed(_) | FeatureState::Suppressed => None,
            }
        };
        let want = |e| {
            Some(Facts {
                solids: 1,
                euler: e,
            })
        };
        assert_eq!(facts("Pad"), want(cad_board::api::PAD_EULER));
        assert_eq!(facts("Pocket"), want(cad_board::api::HOLE_EULER));
    }
}
