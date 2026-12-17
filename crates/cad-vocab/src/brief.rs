//! The brief (T8.10, cad-core-045; rulings on cad-core-044, 2026-12-02): a
//! design brief's statements, each a declaration — verb, subject, named
//! values — in a file of its own, brought into a design by `brief
//! "../../briefs/proa.cad"`, read relative to the design and within the
//! project (cad-core-058). The subject is a path, the product then its parts,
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
//!
//! The conceptual level (T8.8, cad-core-047; rulings on cad-core-046):
//! `define` also states the product's tree by full path — assemblies and
//! parts (`:off` how many, `:envelope` with `?` where not yet known),
//! alternatives under an assembly, and states of the product; `connect`
//! joins one assembly or part to another, directly, rigid unless it
//! `:allows` a movement, in every state or with `:when` as that state's
//! exception; `prefer` marks the working assumption and `choose` settles an
//! alternative with its reason. The check reports the tree, each connection
//! `fixed` or `considered`, the design `conceptual` or with its `outline`,
//! and each part with no envelope or a `?` in it as an open question
//! (`Concept`). Nothing is built, and no kernel is asked.
//!
//! Named connections (cad-core-048; the owner's ruling of 2026-12-02, "named
//! connection is the interface"): `connect A :to B :as <name>`, the name
//! required and the connection's path the product then the name; a line on
//! that path with `:when` says how it holds in that state. Where it lands is
//! said on it, `:on` a face of B, `:from` the face of A that meets it, `:at`
//! a place on that face from its centre; a connection not yet landed is an
//! open question. From the landings alone the check places each part's box,
//! state by state and alternative by alternative (`boxes`, plain arithmetic
//! on boxes, no kernel and no solver).
//!
//! A design that folds (cad-core-049): a line on a connection's path may
//! let it go in a state (`:released`) or stand it turned by quarter-turns
//! (`:turned 90 deg :about z`); a part several off is a row of boxes
//! (`:off 2 :spaced 3700 mm :along length`; `:handed` withdrawn, owner
//! 2026-12-02, cad-core-050);
//! two named connections may join one pair. For each state the report sets
//! each alternative's verdicts side by side against the same limits
//! (`Concept::side_by_side`).
//!
//! The connection is public, the rest of the assembly private (the owner's
//! ruling of 2026-12-03, cad-core-054-R1): a connection is made once, to an
//! assembly, and each alternative says on a line on its path which of its
//! parts carries it, where it lands and how it stands, state by state
//! (`:carried-by`); a connection not decided says so, and what is not
//! (`:considered`). A connection inside an alternative not chosen is
//! `private`. Where the design stands is read from its public side: its
//! `outline` when every connection is fixed, whatever alternatives are
//! unchosen behind them; `conceptual` while one is considered or an
//! assembly's alternatives do not all carry the same connections. The open
//! questions are the three kinds of gap: a `?`, a private choice not made,
//! an interface not decided.

use crate::check::{Machine, file_refusal};
use crate::lexicon::Lexicon;
use crate::problem::{Problem, ProblemKind};
use crate::reader;
use crate::reader::{Token, TokenKind};
use crate::types::{Count, Literal, Loc, Ty, Unit};
use cad_board::api::assembly::{InstanceId, InterfaceKind, PartSource};
use cad_board::api::board::PartId;
use cad_board::api::core::{Hash, Ops};
use std::fmt;

pub(crate) mod boxes;
pub(crate) mod domain;
mod movement;
mod nested;
pub(crate) mod print;
pub(crate) mod realise;
mod rewrite;
pub(crate) mod sheet;
mod sides;

// The check's door into the brief (cad-core-084), and the whole of it: the
// check reads the brief through these and nothing else. `as_brief` reads a
// brief's file into its statements and `Brought` is what it brings into
// the design; `copies_read` and `Written` are the `realise` lines read and
// held for the build; the Machine's words are `brief` and `resolve_brief`
// (here) and `realise` (realise.rs). The nouns the check's report carries
// (`Statement`, `Concept`, `Realisation`) are api::brief's own. Everything
// else of the brief is the brief's alone.
pub(crate) use realise::{Written, copies_read};

use boxes::{Arrangement, Closure, FromBoxes, Required};
use print::{Asking, printed};

/// The brief's verbs, each a statement's first word.
const VERBS: [&str; 6] = ["define", "limit", "require", "connect", "prefer", "choose"];

/// The most combinations of alternatives not chosen a brief weighs at once
/// (ruling 4 on cad-core-046).
const MAX_COMBINATIONS: u64 = 16;

/// The kinds a brief offers beyond a drawn interface's: the seven passed
/// provisionally (the owner, 2026-12-16 20:11; cad-core-100), as the board
/// names them.
const PASSED: [&str; 9] = [
    "hinge", "slideway", "spline", "clamp", "eye", "rope-end", "rope", "sheave", "cleat",
];

/// The envelope's sides, in the order `:envelope` gives them.
const SIDES: [&str; 3] = ["length", "width", "height"];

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
struct Draft {
    /// As written, its words one space apart, less what it rests on and
    /// what it holds chosen (cad-core-056): a limit's verdict names the
    /// limit, not its source.
    text: String,
    line: u32,
    verb: &'static str,
    subject: String,
    product: bool,
    /// The product's place holds a domain (`:kind domain`, cad-core-079):
    /// the template of a kind of product, its `?` each design's to give.
    domain: bool,
    /// The domain a design was made from, its file from the brief's
    /// (`:domain`, cad-core-079), on the product's line.
    made_from: Option<String>,
    from: Option<String>,
    to: Option<String>,
    bound: Option<(Bound, Option<f64>)>,
    when: Option<String>,
    /// A node of the product's tree, by kind (T8.8).
    node: Option<Kind>,
    /// How many off (`:off`); `Some(None)` where written `?`.
    off: Option<Option<Count>>,
    /// The box it takes, each side in mm or `None` for `?`.
    envelope: Option<[Option<f64>; 3]>,
    /// The node a connection joins the subject to (`:to`).
    target: Option<String>,
    /// The movement a connection allows, and about which axis.
    allows: Option<String>,
    about: Option<String>,
    /// Why an alternative is chosen.
    because: Option<String>,
    /// A connection's path, the product then its name (`:as`, cad-core-048).
    name: Option<String>,
    /// Where a connection lands: the face of the part it goes to (`:on`),
    /// the face of the part it comes from (`:from`), and the place on that
    /// face from its centre (`:at`), each figure `None` where written `?`.
    on: Option<Face>,
    from_face: Option<Face>,
    at: Option<[Option<f64>; 2]>,
    /// The quarter-turns the part a connection comes from stands turned by,
    /// in degrees (`:turned`, cad-core-049); `Some(None)` where written `?`.
    turned: Option<Option<f64>>,
    /// A connection let go in the state `:when` names (`:released`).
    released: bool,
    /// A landing inside the part it goes to (`:inside`, cad-core-097).
    inside: bool,
    /// The part the layout starts from, what the rest is measured from
    /// (`:datum`, cad-core-108; rulings on cad-core-105).
    datum: bool,
    /// A row's spacing in mm and the axis it is along (`:spaced`, `:along`);
    /// the spacing `Some(None)` where written `?`.
    spaced: Option<Option<f64>>,
    along: Option<usize>,
    /// The part of an alternative that carries the connection the line is
    /// on (`:carried-by`, cad-core-054-R1).
    carried_by: Option<String>,
    /// What is undecided of the connection the line is on (`:considered`,
    /// cad-core-054-R1).
    considered: Option<String>,
    /// The capability a module provides, prose the engine carries and does
    /// not read (`:provides`, cad-core-055).
    provides: Option<String>,
    /// The sections of the product's V&S the statement rests on, by number
    /// (`:rests-on`, cad-core-056); a module's are its capability's.
    rests_on: Vec<String>,
    /// What was chosen and why (`:chosen`, cad-core-056).
    chosen: Option<String>,
    /// The product's V&S, its path from the brief's file
    /// (`:vision-and-scope`, cad-core-056).
    vision: Option<String>,
    /// What a requirement needs before the engine can judge it, `loads` or
    /// `trials` (`:needs`, cad-core-066).
    needs: Option<&'static str>,
    /// What is required, in words (`:says`, cad-core-066).
    says: Option<String>,
    /// A requirement's condition, judged from the boxes (cad-core-066): the
    /// node the subject keeps clear of, `:by` at least a gap (`Some(None)`
    /// where written `?`); the node it bears on.
    clear_of: Option<String>,
    by: Option<Option<f64>>,
    bears_on: Option<String>,
    /// The node nothing between it and the subject is free to move from.
    locked_to: Option<String>,
    /// What an interface offers, one of the drawn level's interface kinds
    /// (`:offers`, cad-core-070); `None` where left unsaid, open on kind.
    offers: Option<&'static str>,
    /// What crosses an interface, in the order written (`:crosses load
    /// power`, cad-core-070): names, the domain's to say (ruled on
    /// cad-core-078, answer 9; cad-core-079).
    crosses: Vec<String>,
    /// The joints a means serves, by path, in the order written (`:serves`,
    /// cad-core-109; rulings on cad-core-102 and its R2): on an interface's
    /// `define` and on the line that makes a connection.
    serves: Vec<String>,
    /// How many freedoms a joint leaves (`:freedoms`, cad-core-100): `None`
    /// where not said, `Some(None)` where written `?`.
    freedoms: Option<Option<FreedomCount>>,
    /// A freedom's legs, each a direction and its distance, in the order
    /// written (cad-core-101; the owner, 2026-12-16 20:35 to 20:39); read on
    /// any `define` and refused but on a freedom where there are two or a
    /// distance is said.
    legs: Vec<Leg>,
    /// The angle a direction leans (`:tilted`) and the extent it leans
    /// toward (`:toward`), by its axis (cad-core-100).
    tilted: Option<f64>,
    toward: Option<usize>,
    /// A turn with no stop (`:all-round`); one that rests only where it is
    /// set (`:in-steps`) (cad-core-100).
    all_round: bool,
    in_steps: bool,
    /// Of a freedom (cad-core-100; the owner, 20:23): held in place
    /// (`:held`), where it stands (`:at`, `Some(None)` where `?`), driven
    /// (`:driven`, cad-core-109; was `:carried`).
    held: bool,
    figure: Option<Option<f64>>,
    driven: bool,
    /// Whether the figure of `:at` or of a limit's bound is an angle.
    angle: bool,
    /// A limit or a requirement whose subject is a freedom or a joint's
    /// measure (cad-core-100): the movement's, read by `movement`, never
    /// the boxes'.
    of_joint: bool,
}

/// One leg of a freedom (cad-core-101; the owner, 2026-12-16 20:35 to
/// 20:39: "direction and distance", "in 3d"): a turn `:about` or a slide
/// `:along` a direction of the part moved against (0 length, 1 width, 2
/// height), and how far it goes from where the part rests to its far stop,
/// an angle or a length; `None` where not said, `Some(None)` where `?`.
/// Positive is toward the part's right, back or top, and a turn is
/// right-handed about it: anticlockwise seen from that end.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leg {
    turn: bool,
    axis: usize,
    distance: Option<Option<f64>>,
}

/// How many freedoms a joint leaves, read from source (`:freedoms`,
/// cad-core-100): 0 to 6, refused at parse past that (AGENTS rule 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FreedomCount(u8);

impl FreedomCount {
    fn parse(n: f64) -> Option<FreedomCount> {
        (0..=6u8)
            .find(|k| (f64::from(*k) - n).abs() < f64::EPSILON)
            .map(FreedomCount)
    }

    fn get(self) -> usize {
        usize::from(self.0)
    }
}

impl Draft {
    /// A requirement's conditions as written, each by its key and the node
    /// it names (cad-core-066).
    fn conditions(&self) -> Vec<(&'static str, &str)> {
        [
            ("locked-to", &self.locked_to),
            ("clear-of", &self.clear_of),
            ("bears-on", &self.bears_on),
        ]
        .into_iter()
        .filter_map(|(k, n)| n.as_deref().map(|n| (k, n)))
        .collect()
    }

    /// Whether the line says anything of a row (`:spaced`, `:along`).
    fn row_said(&self) -> bool {
        self.spaced.is_some() || self.along.is_some()
    }
}

/// A face of a box, in the brief's frame: x along, y across, z up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Face {
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
}

impl Face {
    fn parse(name: &str) -> Option<Face> {
        match name {
            "top" => Some(Face::Top),
            "bottom" => Some(Face::Bottom),
            "front" => Some(Face::Front),
            "back" => Some(Face::Back),
            "left" => Some(Face::Left),
            "right" => Some(Face::Right),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Face::Top => "top",
            Face::Bottom => "bottom",
            Face::Front => "front",
            Face::Back => "back",
            Face::Left => "left",
            Face::Right => "right",
        }
    }

    /// The face's own two axes, in x, y, z order: what `:at`'s two figures
    /// are along.
    fn axes(self) -> [&'static str; 2] {
        match self {
            Face::Top | Face::Bottom => ["x", "y"],
            Face::Front | Face::Back => ["x", "z"],
            Face::Left | Face::Right => ["y", "z"],
        }
    }

    /// The axis the face is square to: 0 x, 1 y, 2 z.
    fn axis(self) -> usize {
        match self {
            Face::Right | Face::Left => 0,
            Face::Back | Face::Front => 1,
            Face::Top | Face::Bottom => 2,
        }
    }

    /// Whether it faces along its axis (+x, +y, +z) or against it.
    fn positive(self) -> bool {
        matches!(self, Face::Right | Face::Back | Face::Top)
    }

    /// The face across the box from this one.
    fn opposite(self) -> Face {
        match self {
            Face::Top => Face::Bottom,
            Face::Bottom => Face::Top,
            Face::Front => Face::Back,
            Face::Back => Face::Front,
            Face::Left => Face::Right,
            Face::Right => Face::Left,
        }
    }
}

/// Where a connection lands, as written: either face may be left to the
/// other, which it faces; the place is from the face's centre.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Landing {
    on: Option<Face>,
    from: Option<Face>,
    at: Option<[Option<f64>; 2]>,
    /// Inside the part it goes to, flush on its face `on` from within
    /// (`:inside`, cad-core-097).
    inside: bool,
}

impl Landing {
    /// The face of the part it goes to and the face of the part it comes
    /// from: a face not written is the one facing the face written; inside,
    /// the like face, flush on it from within (cad-core-097).
    fn sides(self) -> Option<(Face, Face)> {
        if self.inside {
            return self.on.map(|on| (on, on));
        }
        match (self.on, self.from) {
            (Some(on), Some(from)) => Some((on, from)),
            (Some(on), None) => Some((on, on.opposite())),
            (None, Some(from)) => Some((from.opposite(), from)),
            (None, None) => None,
        }
    }

    /// The two faces and the place: the place at the face's centre where
    /// `:at` is left out; `None` where no face is said, or a figure of the
    /// place is `?` (`open` says which).
    fn faces(self) -> Option<(Face, Face, [f64; 2])> {
        let (on, from) = self.sides()?;
        match self.at {
            None => Some((on, from, [0.0, 0.0])),
            Some([Some(u), Some(v)]) => Some((on, from, [u, v])),
            Some(_) => None,
        }
    }

    /// Where a figure of the place is `?`: where it lands, on which face,
    /// and along which of its axes (cad-core-056-R2).
    fn open(self) -> Option<String> {
        let (on, _) = self.sides()?;
        let at = self.at?;
        let open: Vec<&str> = on
            .axes()
            .iter()
            .zip(at)
            .filter(|(_, v)| v.is_none())
            .map(|(a, _)| *a)
            .collect();
        (!open.is_empty()).then(|| {
            format!(
                "where it lands on the {} face is `?` along {}",
                on.name(),
                open.join(" and ")
            )
        })
    }
}

impl fmt::Display for Landing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let figure = |v: Option<f64>| v.map_or_else(|| "?".to_owned(), |x| format!("{x} mm"));
        let Some((on, from)) = self.sides() else {
            // a click's position: the host side's place on its part
            // (cad-core-070)
            if let Some([u, v]) = self.at {
                write!(f, "at {} {}", figure(u), figure(v))?;
            }
            return Ok(());
        };
        let [u, v] = self.at.unwrap_or([Some(0.0), Some(0.0)]);
        if self.inside {
            return write!(
                f,
                "inside it, on its {} at {} {}",
                on.name(),
                figure(u),
                figure(v)
            );
        }
        write!(
            f,
            "on its {} from the {} at {} {}",
            on.name(),
            from.name(),
            figure(u),
            figure(v)
        )
    }
}

/// A node's kind in the product's tree, the product's own aside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Module,
    Assembly,
    Part,
    Alternative,
    State,
    /// An interface of a part, a node of it (cad-core-070).
    Interface,
    /// One of the freedoms a joint leaves, a node under the connection
    /// (cad-core-100).
    Freedom,
}

impl Kind {
    fn parse(name: &str) -> Option<Kind> {
        match name {
            "module" => Some(Kind::Module),
            "assembly" => Some(Kind::Assembly),
            "part" => Some(Kind::Part),
            "alternative" => Some(Kind::Alternative),
            "state" => Some(Kind::State),
            "interface" => Some(Kind::Interface),
            "freedom" => Some(Kind::Freedom),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Kind::Module => "module",
            Kind::Assembly => "assembly",
            Kind::Part => "part",
            Kind::Alternative => "alternative",
            Kind::State => "state",
            Kind::Interface => "interface",
            Kind::Freedom => "freedom",
        }
    }
}

/// How the board reads a statement's measure.
#[derive(Clone, Debug, PartialEq)]
enum Reading {
    /// The whole's extent along an axis, 0 x, 1 y, 2 z.
    Extent(usize),
    /// Square from a face of one instance's box to a face of another's,
    /// each instance the one realising the part the side names (`realise`,
    /// cad-core-058).
    Faces([(String, Face); 2]),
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
            Reading::Faces(_) => Err("read between two instances' faces, not along the whole"),
            Reading::Unread(why) => Err(why),
        }
    }

    /// The figure the statement's measure reads from the boxes of the
    /// instances drawn in one state, each by its name, its lower and upper
    /// corners in mm: the whole's extent along an axis, or square from one
    /// realised instance's face to another's (cad-core-058); or why it
    /// cannot be read (Law 12: never a guess).
    pub fn measure(&self, boxes: &[(&str, [f64; 3], [f64; 3])]) -> Result<f64, String> {
        match &self.reading {
            Reading::Unread(why) => Err(why.clone()),
            Reading::Extent(axis) => {
                if boxes.is_empty() {
                    return Err("no instance is drawn in this state".to_owned());
                }
                let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                for (_, min, max) in boxes {
                    let (Some(a), Some(b)) = (min.get(*axis), max.get(*axis)) else {
                        return Err(format!("the axis {axis} is no axis of a box"));
                    };
                    lo = lo.min(*a);
                    hi = hi.max(*b);
                }
                Ok(hi - lo)
            }
            Reading::Faces([(a, fa), (b, fb)]) => {
                let at = |name: &str, face: Face| -> Result<(usize, f64), String> {
                    let (_, min, max) = boxes
                        .iter()
                        .find(|(n, ..)| *n == name)
                        .ok_or_else(|| format!("`{name}` is not drawn in this state"))?;
                    let axis = face.axis();
                    let plane = if face.positive() {
                        max.get(axis)
                    } else {
                        min.get(axis)
                    };
                    plane
                        .map(|p| (axis, *p))
                        .ok_or_else(|| format!("`{name}` has no box"))
                };
                let (xa, pa) = at(a, *fa)?;
                let (xb, pb) = at(b, *fb)?;
                if xa != xb {
                    return Err(format!(
                        "`{a}`'s {} and `{b}`'s {} are not square to one axis",
                        fa.name(),
                        fb.name()
                    ));
                }
                Ok((pb - pa).abs())
            }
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

/// Whether a connection holds in the design as it stands (ruling 6 on
/// cad-core-046; the owner's ruling of 2026-12-03, cad-core-054-R1):
/// `fixed`; `private` where it lies inside an alternative not yet chosen
/// (the assembly's own business); `considered` where the brief says it is
/// not decided; inside an alternative another was chosen over, set aside
/// and kept in the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Holding {
    Fixed,
    Private,
    Considered,
    SetAside,
}

impl Holding {
    fn name(self) -> &'static str {
        match self {
            Holding::Fixed => "fixed",
            Holding::Private => "private",
            Holding::Considered => "considered",
            Holding::SetAside => "set aside",
        }
    }
}

/// Where the design stands, read from its public side (the owner's ruling of
/// 2026-12-03, cad-core-054-R1, correcting ruling 6 on cad-core-046):
/// `outline` when every connection is fixed, whatever alternatives are
/// unchosen behind them; `conceptual` while any connection is considered,
/// or an assembly's alternatives do not all carry the same connections.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Conceptual,
    Outline,
}

/// A movement a connection allows, and about which axis.
#[derive(Clone, Debug, PartialEq)]
struct Movement {
    allows: String,
    about: Option<String>,
}

impl fmt::Display for Movement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.about {
            Some(axis) => write!(f, "{} about {axis}", self.allows),
            None => f.write_str(&self.allows),
        }
    }
}

/// What one line says of a connection: rigid or the movement it allows,
/// or turned by quarter-turns, or let go; and where it lands, if said.
#[derive(Clone, Debug, PartialEq)]
struct Said {
    movement: Option<Movement>,
    landing: Option<Landing>,
    turn: Option<Turn>,
    released: bool,
    /// A line of the connection's own saying where it lands and nothing
    /// else: its position, apart from its specification (cad-core-068).
    position: bool,
}

/// A turn a connection stands at, in quarter-turns (cad-core-049): the
/// degrees as written and the axis, x, y or z.
#[derive(Clone, Debug, PartialEq)]
struct Turn {
    /// `None` where written `?` (cad-core-056-R2).
    degrees: Option<f64>,
    about: String,
}

impl Turn {
    /// Whether how far it is turned is `?`.
    fn open(&self) -> bool {
        self.degrees.is_none()
    }

    /// The axes the turned box's extents swap, as a permutation of x, y and
    /// z: an odd number of quarter-turns swaps the two axes other than the
    /// one it is about; an even number swaps nothing. A turn of `?` places
    /// nothing (`open`, read first by the boxes), so its axes are never
    /// read; they are given as none swapped.
    fn axes(&self) -> [usize; 3] {
        let Some(degrees) = self.degrees else {
            return [0, 1, 2];
        };
        let odd = (degrees / 90.0).round().rem_euclid(2.0) > 0.5;
        match (odd, self.about.as_str()) {
            (false, _) => [0, 1, 2],
            (true, "x") => [0, 2, 1],
            (true, "y") => [2, 1, 0],
            (true, _) => [1, 0, 2],
        }
    }
}

impl fmt::Display for Turn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.degrees {
            Some(d) => write!(f, "turned {d} deg about {}", self.about),
            None => write!(f, "turned ? deg about {}", self.about),
        }
    }
}

/// One named connection between two nodes (the owner's ruling of
/// 2026-12-02: the named connection is the interface), every line the brief
/// writes of it: how it holds in every state (rigid, a movement, or not
/// said), each state's own line, and where it lands.
#[derive(Clone, Debug, PartialEq)]
pub struct Connection {
    name: String,
    ends: (String, String),
    holding: Holding,
    /// In every state: `None` where its first line names a state.
    every: Option<Said>,
    exceptions: Vec<(String, Said)>,
    /// Each part that carries it, where it is made to an assembly or a
    /// capability (cad-core-054-R1; cad-core-093, answer 2), in the order
    /// written: an alternative's, or one with no alternative between it and
    /// its end.
    carriers: Vec<Carrier>,
    /// In an arrangement, the carriers taken, one an end (a click may be
    /// carried at both): where it lands and how it stands are theirs.
    by: Vec<Carrier>,
    /// What is undecided, where the brief says it is still considered.
    considered: Option<String>,
    /// Its own box, each side in mm or `None` for `?`, as the line that
    /// makes it says (`:envelope`, cad-core-060): public, one for every
    /// alternative that carries it; `None` where it has no size.
    envelope: Option<[Option<f64>; 3]>,
    /// Where it lands in every state, said on a line of its own and not on
    /// the line that makes it (cad-core-068): its position, apart from its
    /// specification.
    position: Option<Said>,
    /// A click's two sides, the interface it comes from and the one it
    /// goes to, by path (cad-core-070); its ends are their parts. `None`
    /// for a connection between two parts or assemblies.
    sides: Option<(String, String)>,
    /// How many freedoms it leaves, where it is a joint (`:freedoms`,
    /// cad-core-100): `Some(None)` where written `?`.
    freedoms: Option<Option<FreedomCount>>,
}

/// The part that carries a connection made to an assembly or a capability,
/// and its own lines: where it lands and how it stands, in every state and
/// in each state its own line names. Private to the end it carries.
#[derive(Clone, Debug, PartialEq)]
struct Carrier {
    part: String,
    /// The end it carries, an assembly or a capability, by path.
    assembly: String,
    /// The alternative of that end it lies in; `None` where none lies
    /// between it and the end, which carries it in every arrangement.
    alternative: Option<String>,
    every: Option<Said>,
    exceptions: Vec<(String, Said)>,
}

impl Carrier {
    /// The face it says the side it carries sits on: its line in every
    /// state's, else, where it has none, each state's own, all saying one
    /// (cad-core-097, finding 4 of cad-core-096); `None` where a line says
    /// none.
    fn face(&self) -> Option<Face> {
        if let Some(s) = &self.every {
            return s.landing.and_then(|l| l.on);
        }
        let mut faces = self
            .exceptions
            .iter()
            .map(|(_, s)| s.landing.and_then(|l| l.on));
        let first = faces.next().flatten()?;
        faces.all(|f| f.is_some()).then_some(first)
    }
}

impl Concept {
    /// Each part that carries the interface `side`, by path, in the order
    /// written, with the face it says the side sits on (cad-core-097,
    /// finding 4 of cad-core-096): the carriers of each click made to it.
    fn carrying(&self, side: &str) -> Vec<(&str, Option<Face>)> {
        self.connections
            .iter()
            .filter(|k| {
                k.sides
                    .as_ref()
                    .is_some_and(|(a, b)| a == side || b == side)
            })
            .flat_map(|k| k.carriers.iter())
            .filter(|x| x.assembly == parent_of(side))
            .map(|x| (x.part.as_str(), x.face()))
            .collect()
    }

    /// The face every carrier of `side` gives, the first's, where there is
    /// a carrier and each gives one: the side is then not asked its own
    /// (finding 4 of cad-core-096, as ruled).
    fn carried_face(&self, side: &str) -> Option<Face> {
        let carrying = self.carrying(side);
        if carrying.iter().any(|(_, f)| f.is_none()) {
            return None;
        }
        carrying.first().and_then(|(_, f)| *f)
    }
}

/// A line's own in `state`, else the one in every state.
fn said_in<'a>(
    every: Option<&'a Said>,
    exceptions: &'a [(String, Said)],
    state: Option<&str>,
) -> (Option<&'a Said>, Option<&'a Said>) {
    let own = state.and_then(|s| exceptions.iter().find(|(w, _)| w == s).map(|(_, x)| x));
    (own, every)
}

impl Connection {
    /// Its path, the product then its name.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether it holds in `state` (every state where `state` is `None`).
    fn holds_in(&self, state: Option<&str>) -> bool {
        self.every.is_some() || state.is_some_and(|s| self.exceptions.iter().any(|(w, _)| w == s))
    }

    /// Where it lands in `state`: the state's own line's landing, else the
    /// one it has in every state.
    fn landing_in(&self, state: Option<&str>) -> Option<Landing> {
        let (own, every) = match self.by.first() {
            Some(c) => said_in(c.every.as_ref(), &c.exceptions, state),
            None => said_in(self.every.as_ref(), &self.exceptions, state),
        };
        own.and_then(|said| said.landing)
            .or_else(|| every.and_then(|said| said.landing))
            .or_else(|| {
                self.by
                    .is_empty()
                    .then(|| self.position.as_ref().and_then(|said| said.landing))
                    .flatten()
            })
    }

    /// Where a click's host side sits on its part in `state`, said by the
    /// click's own lines, its position line included (cad-core-068,
    /// cad-core-070), never by a carrier's: a carrier says where the side
    /// of the assembly it carries sits on its own part (cad-core-071).
    fn host_at(&self, state: Option<&str>) -> Option<[Option<f64>; 2]> {
        let (own, every) = said_in(self.every.as_ref(), &self.exceptions, state);
        own.and_then(|said| said.landing)
            .or_else(|| every.and_then(|said| said.landing))
            .or_else(|| self.position.as_ref().and_then(|said| said.landing))
            .and_then(|l| l.at)
    }

    /// Whether it lands inside the part it goes to in `state`
    /// (cad-core-097).
    fn inside_in(&self, state: Option<&str>) -> bool {
        self.landing_in(state).is_some_and(|l| l.inside)
    }

    /// Whether it is let go in `state`.
    fn released_in(&self, state: Option<&str>) -> bool {
        state
            .and_then(|s| self.exceptions.iter().find(|(w, _)| w == s))
            .is_some_and(|(_, said)| said.released)
    }

    /// The turn it stands at in `state`: the state's own line's, else the
    /// one it has in every state.
    fn turn_in(&self, state: Option<&str>) -> Option<&Turn> {
        let (own, every) = match self.by.first() {
            Some(c) => said_in(c.every.as_ref(), &c.exceptions, state),
            None => said_in(self.every.as_ref(), &self.exceptions, state),
        };
        own.and_then(|said| said.turn.as_ref())
            .or_else(|| every.and_then(|said| said.turn.as_ref()))
    }

    /// The movement it allows in `state`, said as a drawing office says it
    /// (`turn about z`): the state's own line's, else the one in every
    /// state; its carrier's lines read the same way. `None` where it holds
    /// still (ruling 1 on cad-core-058).
    fn moves_in(&self, state: Option<&str>) -> Option<String> {
        let mine = said_in(self.every.as_ref(), &self.exceptions, state);
        let carried = self
            .by
            .iter()
            .map(|c| said_in(c.every.as_ref(), &c.exceptions, state));
        std::iter::once(mine)
            .chain(carried)
            .find_map(|(own, every)| {
                own.and_then(|said| said.movement.as_ref())
                    .or_else(|| every.and_then(|said| said.movement.as_ref()))
            })
            .map(ToString::to_string)
    }

    /// Whether the movement it allows is allowed in every one of the
    /// product's `states` (in the one unnamed state where it declares none):
    /// then it is no state's own movement, and what it carries is drawn at
    /// the station its landing says and judged there (the owner's ruling of
    /// 2026-12-05, cad-core-060).
    fn moves_in_every(&self, states: &[&str]) -> bool {
        if states.is_empty() {
            return self.moves_in(None).is_some();
        }
        states.iter().all(|s| self.moves_in(Some(s)).is_some())
    }

    /// The figure written `?` that keeps it from placing in `state`, as the
    /// closure says it (cad-core-056-R2): its landing's place, or its turn.
    fn open_in(&self, state: Option<&str>) -> Option<String> {
        if let Some(why) = self.landing_in(state).and_then(Landing::open) {
            return Some(why);
        }
        if let Some(open) = self.envelope.as_ref().and_then(open_sides) {
            return Some(format!("its envelope's {open} `?`"));
        }
        self.turn_in(state)
            .filter(|t| t.open())
            .map(|_| "how far it is turned is `?`".to_owned())
    }

    /// Its own box, along, across and up as the part that brings it stands,
    /// in mm (cad-core-060; cad-core-068): `None` where it has no size; `Some(None)` where a
    /// side is `?`.
    fn envelope(&self) -> Option<Option<[f64; 3]>> {
        self.envelope.map(|e| match e {
            [Some(l), Some(w), Some(h)] => Some([l, w, h]),
            _ => None,
        })
    }

    /// Each line, its carriers' included, with the state it names.
    fn lines(&self) -> Vec<(Option<&str>, &Said)> {
        let own = std::iter::once((self.every.as_ref(), self.exceptions.as_slice()));
        let position = self.position.iter().map(|s| (None, s));
        let carried = self
            .carriers
            .iter()
            .map(|c| (c.every.as_ref(), c.exceptions.as_slice()));
        own.chain(carried)
            .flat_map(|(every, exceptions)| {
                every
                    .map(|s| (None, s))
                    .into_iter()
                    .chain(exceptions.iter().map(|(w, s)| (Some(w.as_str()), s)))
            })
            .chain(position)
            .collect()
    }

    /// Whether any line says where it lands, its carriers' included.
    fn lands(&self) -> bool {
        // a click lands where its sides say (cad-core-070)
        self.sides.is_some()
            || self
                .every
                .iter()
                .chain(self.exceptions.iter().map(|(_, s)| s))
                .chain(self.position.iter())
                .chain(
                    self.carriers
                        .iter()
                        .flat_map(|c| c.every.iter().chain(c.exceptions.iter().map(|(_, s)| s))),
                )
                .any(|s| s.landing.is_some())
    }

    /// In an arrangement taking the alternatives `taking`, by path: the
    /// connection with its carried end put as the carrier taken, which lands
    /// it and stands it; itself where nothing carries it; or why it places
    /// nothing, the alternative taken not carrying it.
    fn carried(&self, taking: &[String]) -> Result<Connection, String> {
        let mut k = self.clone();
        // each end carried, in the order its first carrier is written
        let mut ends: Vec<&str> = Vec::new();
        for c in &self.carriers {
            if !ends.contains(&c.assembly.as_str()) {
                ends.push(&c.assembly);
            }
        }
        for end in ends {
            let taken = self.carriers.iter().find(|c| {
                c.assembly == end && c.alternative.as_ref().is_none_or(|a| taking.contains(a))
            });
            match taken {
                Some(c) => {
                    if k.ends.0 == end {
                        k.ends.0 = c.part.clone();
                    } else {
                        k.ends.1 = c.part.clone();
                    }
                    k.by.push(c.clone());
                }
                None => {
                    let named: Vec<String> = taking
                        .iter()
                        .filter(|t| parent_of(t) == end)
                        .map(|t| format!("`{t}`"))
                        .collect();
                    return Err(format!("{} does not carry it", named.join(" and ")));
                }
            }
        }
        Ok(k)
    }

    /// In an arrangement taking `taking`, the end it is carried at whose
    /// variations are each design's to choose and none of which is taken:
    /// the way runs through it, and nothing is said of how (rulings on
    /// cad-core-093, open question 4).
    fn untaken(&self, taking: &[String]) -> Option<&str> {
        self.carriers
            .iter()
            .map(|c| c.assembly.as_str())
            .find(|end| {
                !taking.iter().any(|t| parent_of(t) == *end)
                    && !self.carriers.iter().any(|c| {
                        c.assembly == *end
                            && c.alternative.as_ref().is_none_or(|a| taking.contains(a))
                    })
            })
    }

    /// The two nodes, by path, as the first line of the pair writes them.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn ends(&self) -> (&str, &str) {
        (&self.ends.0, &self.ends.1)
    }

    /// Whether it is fixed, considered or set aside.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn holding(&self) -> Holding {
        self.holding
    }
}

/// An alternative's place in the record.
#[derive(Clone, Debug, PartialEq)]
enum Mark {
    /// Still weighed; preferred or not.
    Open(bool),
    /// Chosen, and why.
    Chosen(String),
    /// Another under its assembly was chosen.
    SetAside,
}

/// A node of the tree as the report gives it.
#[derive(Clone, Debug, PartialEq)]
struct Node {
    path: String,
    kind: &'static str,
    depth: usize,
    /// How many off; `Some(None)` where written `?`.
    off: Option<Option<u32>>,
    envelope: Option<[Option<f64>; 3]>,
    mark: Option<Mark>,
    row: Option<Row>,
    /// What a module provides, as written (cad-core-055).
    provides: Option<String>,
    /// What an interface says of itself (cad-core-070).
    interface: Option<Spec>,
}

/// What an interface says of itself (cad-core-070): what it offers, where
/// it sits on its own part, the movement it permits and what crosses it.
/// The match holds each to its other side's (cad-core-071, `sides`).
#[derive(Clone, Debug, PartialEq)]
struct Spec {
    offers: Option<&'static str>,
    on: Option<Face>,
    at: Option<[Option<f64>; 2]>,
    movement: Option<Movement>,
    crosses: Vec<String>,
    /// Its axis as said (`:about`), and how it leans (`:tilted`, `:toward`)
    /// (cad-core-100): what the derivation reads a pairing about.
    axis: Option<String>,
    tilt: Option<(f64, usize)>,
}

impl Spec {
    fn of(d: &Draft) -> Spec {
        Spec {
            axis: d.about.clone(),
            tilt: d.tilted.zip(d.toward),
            offers: d.offers,
            on: d.on,
            at: d.at,
            movement: d.allows.as_ref().map(|a| Movement {
                allows: a.clone(),
                about: d.about.clone(),
            }),
            crosses: d.crosses.clone(),
        }
    }

    /// Where a figure of its place is `?`: on which face, along which of
    /// its axes.
    fn open(&self) -> Option<String> {
        let (on, at) = (self.on?, self.at?);
        let open: Vec<&str> = on
            .axes()
            .iter()
            .zip(at)
            .filter(|(_, v)| v.is_none())
            .map(|(a, _)| *a)
            .collect();
        (!open.is_empty()).then(|| {
            format!(
                "where it sits on its part's {} is `?` along {}",
                on.name(),
                open.join(" and ")
            )
        })
    }
}

/// What a statement of the brief rests on (cad-core-056): the sections of
/// the product's V&S, what was chosen, either, both or neither.
#[derive(Clone, Debug, PartialEq)]
struct Source {
    line: u32,
    /// As written, less what it rests on and what it holds chosen.
    said: String,
    subject: String,
    /// A module's line, with the capability it provides.
    module: Option<Option<String>>,
    /// The connection the line makes, by its path (`:as`, cad-core-048):
    /// what is drawn of it rests on the line (cad-core-058).
    connection: Option<String>,
    /// The connection whose position the line says, on a line of its own
    /// (cad-core-068).
    position_of: Option<String>,
    rests_on: Vec<String>,
    /// Where it names no section: what the nearest thing its path is under
    /// rests on, as written or inherited (rulings on cad-core-102, question
    /// 2; cad-core-109).
    inherited: Vec<String>,
    chosen: Option<String>,
    /// What it holds chosen as written (`:chosen`), apart from a choice's
    /// reason: what a new design's text carries (cad-core-081).
    held: Option<String>,
}

impl Concept {
    /// Whether a statement rests on the V&S: it names a section, or it is a
    /// design's that names its own part of the V&S, on which each of its
    /// statements naming no section rests, as what lies under a module rests
    /// on its capability (rulings on cad-core-080, open question 2).
    fn rests(&self, x: &Source) -> bool {
        !x.sections().is_empty() || !self.own.is_empty()
    }

    /// How many statements (modules included) rest on the section
    /// numbered, or on one under it (cad-core-062): of a design naming its
    /// own part of the V&S, each statement naming no section rests on that
    /// part, as `sources` counts it (cad-core-085; rulings on cad-core-081,
    /// open question 5).
    fn resting_on(&self, section: &str) -> usize {
        let own = self.own.iter().any(|o| o == section || under(o, section));
        self.sources
            .iter()
            .filter(|x| x.rests_on(section) || (own && x.sections().is_empty()))
            .count()
    }
}

impl Source {
    /// Whether it rests on the section numbered, or on one under it.
    fn rests_on(&self, section: &str) -> bool {
        self.sections()
            .iter()
            .any(|s| s == section || under(s, section))
    }

    /// The sections it rests on: those it names, else those it inherits by
    /// its path.
    fn sections(&self) -> &[String] {
        if self.rests_on.is_empty() {
            &self.inherited
        } else {
            &self.rests_on
        }
    }
}

/// What the check reports of a brief's conceptual level, with no kernel
/// (T8.8, cad-core-047): the product's tree, each connection and how it
/// holds, where the design stands, and its open questions.
#[derive(Clone, Debug, PartialEq)]
pub struct Concept {
    nodes: Vec<Node>,
    connections: Vec<Connection>,
    questions: Vec<String>,
    arrangements: Vec<Arrangement>,
    /// Each statement said only `:when` a position of a variation no
    /// arrangement takes, not judged, with the line saying why
    /// (cad-core-091).
    not_judged: Vec<String>,
    /// What each statement rests on, in the order written (cad-core-056).
    sources: Vec<Source>,
    /// The product's name, and its V&S's path from the brief's file.
    product: String,
    /// Whether the brief is a domain (`:kind domain`, cad-core-079): its
    /// tree, clicks and structural verdicts reported, no boxes.
    domain: bool,
    /// A domain's figures written `?`, each design's to give: what a
    /// design's would be open questions (cad-core-079).
    figures: Vec<String>,
    /// The domain the design was made from, its file as written, and the
    /// product's line (`:domain`, cad-core-079).
    made_from: Option<(String, u32)>,
    /// Each limit, as read, in the order written: compared with its
    /// domain's (cad-core-079).
    limits: Vec<Draft>,
    /// Each measure `define` names, as read, in the order written: a
    /// domain lists them with its limits (cad-core-080).
    measures: Vec<Draft>,
    /// Each statement by its verb, its path (a connection's line by the
    /// connection's) and its text, in the order written, the product's
    /// included: what a domain's delta compares (cad-core-080).
    lines: Vec<(&'static str, String, String)>,
    /// The sections of the V&S a design made from a domain names as its own
    /// on its product line (`:rests-on`, cad-core-080).
    own: Vec<String>,
    vision: Option<String>,
    /// Each requirement, as read, in the order written (cad-core-066).
    required: Vec<Draft>,
    /// Each joint, its freedoms, limits and requirements, in the order its
    /// connection is written (cad-core-100).
    joints: Vec<Joint>,
    /// The part the layout starts from, by path, where one is stated
    /// (`:datum`, cad-core-108).
    datum: Option<String>,
    /// The joints each means says it serves (`:serves`, cad-core-109): an
    /// interface by its path, a connection by its name, in the order
    /// written.
    serves: Vec<(String, Vec<String>)>,
}

/// A joint (cad-core-100; the designs of cad-core-098 and cad-core-099): a
/// connection that says how many freedoms it leaves, each freedom by its
/// own name, the limits on them and on the joint's two measures, and what
/// is required of them, state by state.
#[derive(Clone, Debug, PartialEq)]
struct Joint {
    /// Its connection's path.
    name: String,
    /// How many it leaves; `None` where written `?`.
    count: Option<FreedomCount>,
    freedoms: Vec<Freedom>,
    limits: Vec<Draft>,
    required: Vec<Draft>,
}

/// One freedom of a joint, as its line says it.
#[derive(Clone, Debug, PartialEq)]
struct Freedom {
    path: String,
    /// Its legs, each a direction and its distance (cad-core-101): one, or
    /// several where it has no single axis; never none.
    legs: Vec<Leg>,
    /// The angle its direction leans, in degrees, and the axis it leans
    /// toward.
    tilt: Option<(f64, usize)>,
    all_round: bool,
    in_steps: bool,
    /// Taken by the joint and passed on, in every state (`:driven`,
    /// cad-core-109; was `:carried`).
    driven: bool,
}

impl Freedom {
    fn name(&self) -> &str {
        last_name(&self.path)
    }

    /// Its one leg, where it has one, as a turn or not and its direction.
    fn single(&self) -> Option<(bool, usize)> {
        match self.legs.as_slice() {
            [one] => Some((one.turn, one.axis)),
            _ => None,
        }
    }

    /// How it goes, as a drawing office says it, in the words of the part
    /// the joint goes to (`about the pod's height, all round`), each leg a
    /// direction and its distance (cad-core-101), the part named once; and
    /// where `signed`, which way is positive beside each leg.
    fn said(&self, part: &str, signed: bool) -> String {
        let extent = |a: usize| {
            EXTENTS
                .iter()
                .find(|(_, x)| *x == a)
                .map_or("", |(e, _)| *e)
        };
        let tilt = self.tilt.map_or_else(String::new, |(deg, toward)| {
            format!(" tilted {deg} deg toward its {}", extent(toward))
        });
        let legs: Vec<String> = self
            .legs
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let whose = if i == 0 {
                    format!("the {part}'s")
                } else {
                    "its".to_owned()
                };
                let how = if l.turn { "about" } else { "along" };
                let far = match l.distance {
                    Some(Some(v)) => format!(" {v} {}", if l.turn { "deg" } else { "mm" }),
                    Some(None) => " ?".to_owned(),
                    None => String::new(),
                };
                let sign = if signed {
                    format!(" (+ {})", positive(l.turn, l.axis))
                } else {
                    String::new()
                };
                format!("{how} {whose} {}{tilt}{far}{sign}", extent(l.axis))
            })
            .collect();
        let mut out = legs.join(", ");
        if self.all_round {
            out.push_str(", all round");
        }
        if self.in_steps {
            out.push_str(", in steps");
        }
        out
    }
}

/// Which way is positive along or about a direction of a part
/// (cad-core-101; the owner, 20:35: "direction and distance"): toward its
/// right, back or top; a turn right-handed, anticlockwise seen from there.
fn positive(turn: bool, axis: usize) -> &'static str {
    match (turn, axis) {
        (false, 0) => "toward its right",
        (false, 1) => "toward its back",
        (false, _) => "up",
        (true, 0) => "anticlockwise seen from its right",
        (true, 1) => "anticlockwise seen from its back",
        (true, _) => "anticlockwise seen from above",
    }
}

/// A part's name as a sentence says it: its last name, its hyphens spaces
/// (`the pod beam's length`).
fn spoken(path: &str) -> String {
    last_name(path).replace('-', " ")
}

impl Concept {
    /// What a joint leaves, as its connection's line says it (cad-core-100;
    /// 099, answer 4): how many, each freedom by name and how it goes, in
    /// the words of the part it goes to, and what it carries.
    fn leaves(&self, j: &Joint, k: &Connection) -> String {
        let part = spoken(&k.ends.1);
        let left: Vec<&Freedom> = j.freedoms.iter().filter(|f| !f.driven).collect();
        let plural = |n: usize| if n == 1 { "freedom" } else { "freedoms" };
        let mut out = match j.count {
            Some(n) if n.get() == 0 => "leaves no freedom".to_owned(),
            Some(n) => format!("leaves {} {}", n.get(), plural(n.get())),
            None if self.domain => "leaves freedoms each design gives".to_owned(),
            None => format!("leaves at least {} {}", left.len(), plural(left.len())),
        };
        for (i, f) in left.iter().enumerate() {
            let sep = if i == 0 { ", " } else { "; " };
            // which way is positive, where a figure says how far
            // (cad-core-101)
            let signed = f.legs.iter().any(|l| l.distance.is_some())
                || j.limits.iter().any(|l| l.subject == f.path)
                || j.required
                    .iter()
                    .any(|r| r.subject == f.path && matches!(r.figure, Some(Some(_))));
            out.push_str(&format!("{sep}{}, {}", f.name(), f.said(&part, signed)));
        }
        if let Some(missing) = j
            .count
            .and_then(|n| n.get().checked_sub(left.len()))
            .filter(|m| *m > 0)
        {
            out.push_str(&format!("; the kind of {missing} is not said"));
        }
        let driven: Vec<&str> = j
            .freedoms
            .iter()
            .filter(|f| f.driven)
            .map(Freedom::name)
            .collect();
        if !driven.is_empty() {
            out.push_str(&format!("; driven: {}", driven.join(", ")));
        }
        out
    }

    /// A click's pairing as its two sides say what they offer (`spline in
    /// spline`, `bore on journal`): `None` where it is no click or a side
    /// does not say.
    fn pairing(&self, k: &Connection) -> Option<String> {
        let (a, b) = k.sides.as_ref()?;
        let offers = |p: &str| {
            self.nodes
                .iter()
                .find(|n| n.path == p)
                .and_then(|n| n.interface.as_ref())
                .and_then(|x| x.offers)
        };
        let (x, y) = (offers(a)?, offers(b)?);
        let between = match (x, y) {
            ("rope", "sheave") => "over",
            ("journal" | "spline" | "dog" | "taper" | "slideway", _) => "in",
            (_, _) => "on",
        };
        Some(format!("{x} {between} {y}"))
    }

    /// The path of the product's V&S from the brief's file, as
    /// `:vision-and-scope` names it (cad-core-056): what the caller reads
    /// for `printed`.
    pub fn vision_and_scope(&self) -> Option<&str> {
        self.vision.as_deref()
    }

    /// The path of the domain the design was made from, from the brief's
    /// file, as `:domain` names it (cad-core-079): what the caller reads and
    /// checks for `printed_beside`.
    pub fn domain(&self) -> Option<&str> {
        self.made_from.as_ref().map(|(f, _)| f.as_str())
    }

    /// The sections rested on that the V&S does not have, or why they are
    /// not checked (cad-core-056), as open questions: `vs` is the V&S's
    /// text where it was read.
    fn unfound(&self, vs: Option<&str>) -> Vec<String> {
        let mut named: Vec<(&str, Vec<u32>)> = Vec::new();
        // a design's own part of the V&S, on its product's line (cad-core-080)
        let product_line = self.made_from.as_ref().map_or(0, |(_, l)| *l);
        let own = self.own.iter().map(|s| (s, product_line));
        let rested = self
            .sources
            .iter()
            .flat_map(|x| x.rests_on.iter().map(|s| (s, x.line)));
        for (s, line) in own.chain(rested) {
            match named.iter_mut().find(|(n, _)| n == s) {
                Some((_, lines)) => {
                    if !lines.contains(&line) {
                        lines.push(line);
                    }
                }
                None => named.push((s, vec![line])),
            }
        }
        if named.is_empty() {
            return Vec::new();
        }
        let p = &self.product;
        let Some(path) = &self.vision else {
            return vec![format!(
                "`{p}` names no V&S (`:vision-and-scope`): the sections its statements rest on are not checked"
            )];
        };
        let Some(text) = vs else {
            return vec![format!(
                "`{path}`, the V&S `{p}` names, is not found: the sections its statements rest on are not checked"
            )];
        };
        let headings = headings(text);
        named
            .into_iter()
            .filter(|(s, _)| !headings.iter().any(|h| h == s))
            .map(|(s, lines)| {
                let at: Vec<String> = lines.iter().map(|l| format!("line {l}")).collect();
                format!(
                    "`{s}` is no numbered heading of `{path}` ({})",
                    at.join(", ")
                )
            })
            .collect()
    }

    /// The list asked for (cad-core-056): each statement by its line, as
    /// written less what it rests on.
    fn listed(&self, asking: &Asking) -> String {
        let mut out = String::new();
        let shown = |x: &Source| self.shown(x);
        let line = |to: &mut String, x: &Source, what: &str| {
            to.push_str(&format!("  line {}  {what}\n", x.line));
        };
        match asking {
            Asking::RestsOn(section) => {
                out.push_str(&format!("resting on {section}\n"));
                let statements: Vec<&Source> = self
                    .sources
                    .iter()
                    .filter(|x| x.module.is_none() && x.rests_on(section))
                    .collect();
                if statements.is_empty() {
                    out.push_str("  none\n");
                }
                for x in statements {
                    line(&mut out, x, &shown(x));
                }
                out.push_str(&format!("modules whose capability rests on {section}\n"));
                let modules: Vec<&Source> = self
                    .sources
                    .iter()
                    .filter(|x| x.module.is_some() && x.rests_on(section))
                    .collect();
                if modules.is_empty() {
                    out.push_str("  none\n");
                }
                for x in modules {
                    let provides = match &x.module {
                        Some(Some(p)) => format!("provides \"{p}\""),
                        Some(None) | None => "provides nothing said yet".to_owned(),
                    };
                    line(
                        &mut out,
                        x,
                        &format!(
                            "{} {provides}: what is under it rests on its capability",
                            x.subject
                        ),
                    );
                }
                // the design whose own part the section is (rulings on
                // cad-core-080, open question 4)
                if let Some(o) = self.own.iter().find(|o| section == *o || under(section, o)) {
                    let at = self.made_from.as_ref().map_or(0, |(_, l)| *l);
                    out.push_str(&format!(
                        "whose own part  {}: its product's line (line {at}) names {o} as its own (:rests-on); each statement naming no section rests on it\n",
                        self.product
                    ));
                }
            }
            Asking::Nothing => {
                out.push_str("resting on nothing\n");
                let none: Vec<&Source> = self
                    .sources
                    .iter()
                    .filter(|x| !self.rests(x) && x.chosen.is_none())
                    .collect();
                if none.is_empty() {
                    out.push_str("  none\n");
                }
                for x in none {
                    line(&mut out, x, &shown(x));
                }
            }
            Asking::Trail(path) => out.push_str(&self.trail(path)),
            Asking::Chosen => {
                out.push_str("chosen\n");
                let chosen: Vec<(&Source, &str)> = self
                    .sources
                    .iter()
                    .filter_map(|x| x.chosen.as_deref().map(|c| (x, c)))
                    .collect();
                if chosen.is_empty() {
                    out.push_str("  none\n");
                }
                for (x, c) in chosen {
                    line(&mut out, x, &format!("{}: {c}", x.subject));
                }
            }
        }
        out
    }

    /// A statement's trail (`--trail <path>`, cad-core-109; rulings on
    /// cad-core-102, question 7): the node or connection at the path, then
    /// each thing its path is under, up to the module whose capability's
    /// `:provides` ends it, or the product; each step with its line, its
    /// sections, said or inherited by its path, and, for the statement
    /// asked or a step that says it, what it serves.
    fn trail(&self, path: &str) -> String {
        let mut out = format!("trail  {path}\n");
        let known = self
            .nodes
            .iter()
            .any(|n| n.path == path && n.path != self.product)
            || self.connections.iter().any(|k| k.name == path);
        if !known {
            out.push_str(&format!(
                "  none: `{path}` is no node or connection of `{}`\n",
                self.product
            ));
            return out;
        }
        let made = |at: &str| {
            self.sources.iter().find(|x| {
                x.connection.as_deref() == Some(at)
                    || (x.connection.is_none() && x.subject == at && x.said.starts_with("define "))
            })
        };
        // the nearest thing above that names its own sections
        let named_above = |at: &str| {
            let mut up = parent_of(at);
            while !up.is_empty() && up != self.product {
                if made(up).is_some_and(|x| !x.rests_on.is_empty()) {
                    return up.to_owned();
                }
                up = parent_of(up);
            }
            String::new()
        };
        let mut at = path;
        let mut first = true;
        while !at.is_empty() && at != self.product {
            let node = self.nodes.iter().find(|n| n.path == at);
            let joining = self.connections.iter().find(|k| k.name == at);
            let kind = node.map_or("connection", |n| n.kind);
            let x = made(at);
            let mut said: Vec<String> = Vec::new();
            if let Some(Some(p)) = x.and_then(|x| x.module.as_ref()) {
                said.push(format!("provides \"{p}\""));
            }
            said.push(match x {
                Some(x) if !x.rests_on.is_empty() => format!("rests on {}", x.rests_on.join(", ")),
                Some(x) if !x.inherited.is_empty() => format!(
                    "rests on {}, by its path from `{}`",
                    x.inherited.join(", "),
                    named_above(at)
                ),
                _ if !self.own.is_empty() => {
                    format!("rests on {}, the design's own part", self.own.join(", "))
                }
                _ => "rests on nothing said".to_owned(),
            });
            let stated: Vec<String> = self
                .serves
                .iter()
                .filter(|(p, _)| p == at)
                .flat_map(|(_, js)| js.iter().map(|j| format!("`{j}`")))
                .collect();
            if !stated.is_empty() {
                said.push(format!("serves {}, as said", stated.join(", ")));
            } else if first {
                let mut found: Vec<String> = Vec::new();
                let mut joint = false;
                for k in self.connections.iter().filter(|k| {
                    k.name == at || k.sides.as_ref().is_some_and(|(a, b)| a == at || b == at)
                }) {
                    if k.freedoms.is_some() && k.name == at {
                        joint = true;
                        continue;
                    }
                    for j in movement::served(self, k) {
                        let j = format!("`{j}`");
                        if !found.contains(&j) {
                            found.push(j);
                        }
                    }
                }
                if joint {
                    said.push("a joint, intent: no one's means".to_owned());
                } else if !found.is_empty() {
                    said.push(format!("serves {}, found by its ends", found.join(", ")));
                } else if joining.is_some() {
                    said.push("serves no joint found".to_owned());
                }
            }
            let line = x.map_or(String::new(), |x| format!(", line {}", x.line));
            out.push_str(&format!("  {kind:<11}  {at}{line}: {}\n", said.join("; ")));
            if kind == "module" {
                return out;
            }
            first = false;
            at = if joining.is_some() {
                self.product.as_str()
            } else {
                parent_of(at)
            };
        }
        out.push_str(&format!("  {:<11}  {}\n", "product", self.product));
        out
    }

    /// A statement as a list shows it: as written, and where a connection's
    /// position is said on a line of its own (cad-core-068), each of its
    /// lines named for what it says, the interface or its position.
    fn shown(&self, x: &Source) -> String {
        if let Some(k) = &x.position_of {
            return format!("the position of `{k}`: {}", x.said);
        }
        match &x.connection {
            Some(k)
                if self
                    .sources
                    .iter()
                    .any(|y| y.position_of.as_ref() == Some(k)) =>
            {
                format!("the interface `{k}`: {}", x.said)
            }
            Some(_) | None => x.said.clone(),
        }
    }

    /// A domain's measures, each it limits or defines, in the order first
    /// written, with each limit on it: its bound, or "each design gives it"
    /// where the bound is `?` (rulings on cad-core-079, open question 1).
    fn measures_and_limits(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut named: Vec<&str> = Vec::new();
        for d in self.measures.iter().chain(&self.limits) {
            if !named.contains(&d.subject.as_str()) {
                named.push(&d.subject);
            }
        }
        if named.is_empty() {
            return Ok(());
        }
        // in the order written: a measure's line or its first limit's
        let first = |m: &str| {
            self.measures
                .iter()
                .chain(&self.limits)
                .filter(|d| d.subject == m)
                .map(|d| d.line)
                .min()
                .unwrap_or(0)
        };
        named.sort_by_key(|m| first(m));
        writeln!(f, "measures and limits")?;
        for m in named {
            let what = match (extent_of(m), self.measures.iter().find(|d| d.subject == m)) {
                (_, Some(d)) => format!(
                    "from {} to {}",
                    d.from.as_deref().unwrap_or("?"),
                    d.to.as_deref().unwrap_or("?")
                ),
                (Some(axis), None) => format!(
                    "the box round every instance, {}",
                    ["along x", "across y", "up z"]
                        .get(axis)
                        .copied()
                        .unwrap_or_default()
                ),
                (None, None) => String::new(),
            };
            writeln!(f, "  {m}  {what}")?;
            let limits: Vec<&Draft> = self.limits.iter().filter(|d| d.subject == m).collect();
            if limits.is_empty() {
                writeln!(f, "    no limit")?;
            }
            for d in limits {
                let open = matches!(d.bound, Some((_, None)));
                writeln!(
                    f,
                    "    {}{}",
                    limit_said(d),
                    if open { ": each design gives it" } else { "" }
                )?;
            }
        }
        Ok(())
    }

    /// The report's line of what the statements rest on (cad-core-056).
    fn sources_line(&self) -> String {
        let all = self.sources.len();
        let resting = self.sources.iter().filter(|x| self.rests(x)).count();
        let chosen = self.sources.iter().filter(|x| x.chosen.is_some()).count();
        let neither = self
            .sources
            .iter()
            .filter(|x| !self.rests(x) && x.chosen.is_none())
            .count();
        let (rest, hold, say) = (
            if resting == 1 { "rests" } else { "rest" },
            if chosen == 1 { "holds" } else { "hold" },
            if neither == 1 { "says" } else { "say" },
        );
        format!(
            "sources  of {all} {}, {resting} {rest} on the V&S, {chosen} {hold} something chosen, {neither} {say} neither",
            if all == 1 { "statement" } else { "statements" }
        )
    }

    /// Each node by path and kind, the product first, each node's children
    /// under it in the order written.
    pub fn nodes(&self) -> Vec<(&str, &str)> {
        self.nodes
            .iter()
            .map(|n| (n.path.as_str(), n.kind))
            .collect()
    }

    /// Each connection, in the order written.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn connections(&self) -> &[Connection] {
        &self.connections
    }

    /// The boxes placed from the brief alone, for each state and each
    /// combination of the alternatives taken (cad-core-048): empty where the
    /// brief defines no part or assembly.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn arrangements(&self) -> &[Arrangement] {
        &self.arrangements
    }

    /// For each state, each limit holding in it, and each combination of
    /// the alternatives taken with its verdict from the boxes: the
    /// alternatives side by side against the same limits (cad-core-049).
    pub fn side_by_side(&self) -> Vec<Compared<'_>> {
        let mut out: Vec<Compared<'_>> = Vec::new();
        for a in &self.arrangements {
            for (limit, verdict) in a.verdicts() {
                let row = match out
                    .iter()
                    .position(|(s, l, _)| *s == a.state() && *l == limit)
                {
                    Some(i) => out.get_mut(i),
                    None => {
                        out.push((a.state(), limit, Vec::new()));
                        out.last_mut()
                    }
                };
                if let Some((.., row)) = row {
                    row.push((a.taking(), verdict));
                }
            }
        }
        out
    }

    /// `conceptual` while any connection is considered, or an assembly's
    /// alternatives not chosen do not all carry the same connections; else
    /// `outline`.
    pub fn stage(&self) -> Stage {
        // a freedom no stated intent covers keeps it from standing fixed
        // (cad-core-101 S8; the owner, 20:11, answer 3)
        if self.considered().is_empty()
            && self.differing().is_empty()
            && movement::uncovered(self).is_empty()
        {
            Stage::Outline
        } else {
            Stage::Conceptual
        }
    }

    /// The connections said still considered, not set aside, by path.
    fn considered(&self) -> Vec<&str> {
        self.connections
            .iter()
            .filter(|k| k.holding == Holding::Considered)
            .map(|k| k.name.as_str())
            .collect()
    }

    /// The connections an alternative carries: those made to its assembly
    /// that it carries, and those from outside its assembly to a node inside
    /// it.
    ///
    /// A connection every line of which holds only in the alternative's own
    /// positions is the variation's own, and carried by no other
    /// (cad-core-091; receipt cad-core-090, answer 2 (e)).
    fn carries(&self, alternative: &str) -> Vec<&str> {
        let assembly = parent_of(alternative);
        let inside = |p: &str| p == alternative || under(p, alternative);
        let outside = |p: &str| p != assembly && !under(p, assembly);
        let positions: Vec<String> = self
            .states()
            .into_iter()
            .filter(|(_, a)| *a == Some(alternative))
            .map(|(s, _)| s)
            .collect();
        let own = |k: &Connection| {
            k.every.is_none()
                && k.position.is_none()
                && !k.exceptions.is_empty()
                && k.exceptions.iter().all(|(w, _)| positions.contains(w))
        };
        self.connections
            .iter()
            .filter(|k| !own(k))
            .filter(|k| {
                k.carriers
                    .iter()
                    .any(|c| c.alternative.as_deref() == Some(alternative))
                    || (inside(&k.ends.0) && outside(&k.ends.1))
                    || (inside(&k.ends.1) && outside(&k.ends.0))
            })
            .map(|k| k.name.as_str())
            .collect()
    }

    /// Each assembly whose alternatives not chosen do not all carry the same
    /// connections, and each such alternative with a connection another of
    /// them carries and it does not, in the tree's order.
    fn differing(&self) -> Vec<(&str, Vec<(&str, &str)>)> {
        let unchosen = self.unchosen();
        let mut out: Vec<(&str, Vec<(&str, &str)>)> = Vec::new();
        let mut seen: Vec<&str> = Vec::new();
        for a in &unchosen {
            let assembly = parent_of(a);
            if seen.contains(&assembly) {
                continue;
            }
            seen.push(assembly);
            let alts: Vec<&str> = unchosen
                .iter()
                .copied()
                .filter(|x| parent_of(x) == assembly)
                .collect();
            let carried: Vec<Vec<&str>> = alts.iter().map(|x| self.carries(x)).collect();
            let mut every: Vec<&str> = Vec::new();
            for k in carried.iter().flatten() {
                if !every.contains(k) {
                    every.push(k);
                }
            }
            let mut missing = Vec::new();
            for (x, has) in alts.iter().zip(&carried) {
                for k in every.iter().filter(|k| !has.contains(k)) {
                    missing.push((*x, *k));
                }
            }
            if !missing.is_empty() {
                out.push((assembly, missing));
            }
        }
        out
    }

    /// Each state by the name `:when` takes it by, in the order declared,
    /// with the alternative it is a position of, `None` for the product's
    /// (cad-core-091): its last name, or where another state shares that,
    /// a position's path under the root; the product's state keeps its bare
    /// name (rulings on cad-core-091, open question 1).
    pub(super) fn states(&self) -> Vec<(String, Option<&str>)> {
        let all: Vec<&Node> = self.nodes.iter().filter(|n| n.kind == "state").collect();
        all.iter()
            .map(|n| {
                let last = last_name(&n.path);
                let shared = all.iter().filter(|o| last_name(&o.path) == last).count() > 1;
                let parent = parent_of(&n.path);
                let position = self
                    .nodes
                    .iter()
                    .find(|p| p.path == parent && p.kind == "alternative")
                    .map(|p| p.path.as_str());
                let name = if shared && position.is_some() {
                    below_root(&n.path)
                } else {
                    last
                };
                (name.to_owned(), position)
            })
            .collect()
    }

    /// The alternatives still weighed, by path: neither chosen nor set aside,
    /// nor inside one set aside.
    pub fn unchosen(&self) -> Vec<&str> {
        self.nodes
            .iter()
            .filter(|n| matches!(n.mark, Some(Mark::Open(_))))
            .filter(|n| self.holding(&n.path) != Holding::SetAside)
            .map(|n| n.path.as_str())
            .collect()
    }

    /// Each alternative, not set aside, that does not carry a connection
    /// its assembly has (cad-core-054-R1), by path, with the connection's:
    /// a connection made to an assembly that some of its alternatives carry
    /// and this one does not.
    pub fn not_carried(&self) -> Vec<(&str, &str)> {
        let mut out = Vec::new();
        for k in &self.connections {
            let mut ends: Vec<&str> = Vec::new();
            for c in &k.carriers {
                if !ends.contains(&c.assembly.as_str()) {
                    ends.push(&c.assembly);
                }
            }
            for end in ends {
                for n in self.nodes.iter().filter(|n| {
                    n.kind == "alternative"
                        && parent_of(&n.path) == end
                        && self.holding(&n.path) != Holding::SetAside
                }) {
                    let carries = k.carriers.iter().any(|c| {
                        c.assembly == end && c.alternative.as_deref().is_none_or(|a| a == n.path)
                    });
                    if !carries {
                        out.push((n.path.as_str(), k.name.as_str()));
                    }
                }
            }
        }
        out
    }

    /// The alternatives `prefer` marks, by path.
    pub fn preferred(&self) -> Vec<&str> {
        self.nodes
            .iter()
            .filter(|n| matches!(n.mark, Some(Mark::Open(true))))
            .map(|n| n.path.as_str())
            .collect()
    }

    /// The open questions (Law 12): each part, not set aside, with no
    /// envelope or a `?` in it.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn questions(&self) -> &[String] {
        &self.questions
    }

    /// The modules, by path, with the capability each provides as written,
    /// in the tree's order (cad-core-055).
    fn modules(&self) -> Vec<(&str, Option<&str>)> {
        self.nodes
            .iter()
            .filter(|n| n.kind == "module")
            .map(|n| (n.path.as_str(), n.provides.as_deref()))
            .collect()
    }

    /// The module a node lies in, by path; `None` where it lies in none.
    fn module_of(&self, path: &str) -> Option<&str> {
        self.nodes
            .iter()
            .filter(|n| n.kind == "module")
            .find(|n| path == n.path || under(path, &n.path))
            .map(|n| n.path.as_str())
    }

    /// A module's connections, not set aside, in the order written: each
    /// with the module at its other end (`Some(None)` where that end lies
    /// in no module), or `None` where both ends lie inside it, private to
    /// it.
    fn sides_of(&self, module: &str) -> Vec<(&Connection, Option<Option<&str>>)> {
        let mut out = Vec::new();
        for k in self
            .connections
            .iter()
            .filter(|k| k.holding != Holding::SetAside)
        {
            let (a, b) = (self.module_of(&k.ends.0), self.module_of(&k.ends.1));
            match (a == Some(module), b == Some(module)) {
                (true, true) => out.push((k, None)),
                (true, false) => out.push((k, Some(b))),
                (false, true) => out.push((k, Some(a))),
                (false, false) => {}
            }
        }
        out
    }

    /// How a node holds: by the alternatives it lies in, itself included.
    fn holding(&self, path: &str) -> Holding {
        self.nodes
            .iter()
            .filter(|n| path == n.path || under(path, &n.path))
            .filter_map(|n| match n.mark {
                Some(Mark::Open(_)) => Some(Holding::Private),
                Some(Mark::SetAside) => Some(Holding::SetAside),
                Some(Mark::Chosen(_)) | None => None,
            })
            .max()
            .unwrap_or(Holding::Fixed)
    }
}

/// A limit as the report says it: its bound, its figure and its state
/// (`at most 2500 mm when folded`, `at least ? mm`).
fn limit_said(d: &Draft) -> String {
    let (how, figure) = match d.bound {
        Some((Bound::AtMost, v)) => ("at most", v),
        Some((Bound::AtLeast, v)) => ("at least", v),
        None => ("bounded", None),
    };
    let figure = figure.map_or_else(|| "?".to_owned(), |x| x.to_string());
    let when = d
        .when
        .as_ref()
        .map(|w| format!(" when {w}"))
        .unwrap_or_default();
    format!("{how} {figure} mm{when}")
}

/// The path a node's path lies under; the product's is empty.
/// The sides of an envelope written `?`, named, with the verb that follows
/// them (`height is`, `length and height are`); `None` where every side is
/// known.
fn open_sides(e: &[Option<f64>; 3]) -> Option<String> {
    let open: Vec<&str> = SIDES
        .iter()
        .zip(e)
        .filter(|(_, v)| v.is_none())
        .map(|(s, _)| *s)
        .collect();
    match open.as_slice() {
        [] => None,
        [one] => Some(format!("{one} is")),
        [init @ .., last] => Some(format!("{} and {last} are", init.join(", "))),
    }
}

/// What each statement naming no section rests on by its path (rulings on
/// cad-core-102, question 2; cad-core-109), in the order given: the
/// sections of the nearest thing its path is under, a `define` or a
/// joining connection, as that one names them or inherits them; the
/// product's own part aside. A maker looks from the thing above it, any
/// other statement from the thing its path is (a connection's own line from
/// the connection). Empty where it names its own.
fn inherited(drafts: &[&Draft], product: &str) -> Vec<Vec<String>> {
    let mut makers: std::collections::HashMap<&str, Vec<String>> = std::collections::HashMap::new();
    let mut out = Vec::with_capacity(drafts.len());
    for d in drafts {
        let makes = d.verb == "define" || (d.verb == "connect" && d.name.is_some());
        let path = match (d.verb, &d.name) {
            ("connect", Some(name)) => name.as_str(),
            _ => d.subject.as_str(),
        };
        let mut at = if makes { parent_of(path) } else { path };
        let mut found: Vec<String> = Vec::new();
        while !at.is_empty() && at != product {
            if let Some(s) = makers.get(at) {
                found.clone_from(s);
                break;
            }
            at = parent_of(at);
        }
        let inherited = if d.rests_on.is_empty() {
            found
        } else {
            Vec::new()
        };
        if makes {
            makers.entry(path).or_insert_with(|| {
                if d.rests_on.is_empty() {
                    inherited.clone()
                } else {
                    d.rests_on.clone()
                }
            });
        }
        out.push(inherited);
    }
    out
}

fn parent_of(path: &str) -> &str {
    path.rsplit_once('.').map_or("", |(above, _)| above)
}

/// Whether `path` lies under `above` in the tree: below it (`4.2.1` under
/// `4.2`) or its lettered section (`4.2a` under `4.2`, cad-core-062).
fn under(path: &str, above: &str) -> bool {
    path.strip_prefix(above).is_some_and(|rest| {
        rest.starts_with('.')
            || (rest.len() == 1 && rest.starts_with(|c: char| c.is_ascii_lowercase()))
    })
}

impl fmt::Display for Concept {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Shown {
            c: self,
            more: &[],
            domain: None,
        }
        .fmt(f)
    }
}

/// The report of a concept, with open questions the concept alone cannot
/// tell (the sections its V&S does not have, cad-core-056).
struct Shown<'a> {
    c: &'a Concept,
    more: &'a [String],
    /// The design beside the domain it was made from (cad-core-079).
    domain: Option<&'a domain::Section>,
}

impl fmt::Display for Shown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let more = self.more;
        let this = self.c;
        // the product by its modules, where it has any, and what crosses
        // between them (cad-core-055)
        let modules = this.modules();
        if !modules.is_empty() {
            writeln!(f, "modules")?;
        }
        let short = |p: &str| p.rsplit('.').next().unwrap_or_default().to_owned();
        for (m, provides) in modules {
            match provides {
                Some(p) => writeln!(f, "  {}  provides \"{p}\"", short(m))?,
                None => writeln!(f, "  {}  provides nothing said yet", short(m))?,
            }
            let sides = this.sides_of(m);
            if sides.iter().all(|(_, other)| other.is_none()) {
                writeln!(f, "    nothing crosses it: not connected")?;
            }
            // the public side first, then what is private to it
            let (public, private): (Vec<_>, Vec<_>) =
                sides.into_iter().partition(|(_, other)| other.is_some());
            for (k, other) in public.into_iter().chain(private) {
                match other {
                    Some(Some(o)) => writeln!(f, "    public   {}, to {}", k.name, short(o))?,
                    Some(None) => {
                        let (a, b) = (&k.ends.0, &k.ends.1);
                        let end = if this.module_of(a) == Some(m) { b } else { a };
                        writeln!(f, "    public   {}, to {end}, in no module", k.name)?;
                    }
                    None => writeln!(f, "    private  {}", k.name)?,
                }
            }
        }
        writeln!(f, "tree")?;
        for n in &this.nodes {
            let name = n.path.rsplit('.').next().unwrap_or_default();
            // a domain stands in the product's place (cad-core-079)
            let shown_kind = if n.depth == 0 && this.domain {
                "domain"
            } else {
                n.kind
            };
            write!(
                f,
                "  {:width$}{name}  {shown_kind}",
                "",
                width = n.depth.saturating_mul(2)
            )?;
            match n.off {
                Some(Some(off)) => write!(f, ", {off} off")?,
                Some(None) => write!(f, ", ? off")?,
                None => {}
            }
            // an interface is counted once for each copy of its part
            // (cad-core-070)
            if n.interface.is_some()
                && let Some(Some(off)) = n.off
            {
                let parts = this
                    .nodes
                    .iter()
                    .find(|p| p.path == parent_of(&n.path))
                    .and_then(|p| p.off);
                match parts {
                    Some(Some(m)) if m > 1 => match off.checked_mul(m) {
                        Some(all) => write!(f, " on each copy of its part, {all} in all")?,
                        None => write!(f, " on each copy of its part")?,
                    },
                    Some(None) => write!(f, " on each copy of its part")?,
                    Some(Some(_)) | None => {}
                }
            }
            let side = |axis: usize| {
                EXTENTS
                    .iter()
                    .find(|(_, a)| *a == axis)
                    .map_or("", |(s, _)| *s)
            };
            match n.row.map(|r| r.spacing) {
                Some(Spacing::Said(spaced, axis)) => {
                    write!(f, ", {spaced} mm apart along its {}", side(axis))?;
                }
                Some(Spacing::Open(Some(axis))) => {
                    write!(f, ", ? mm apart along its {}", side(axis))?;
                }
                Some(Spacing::Open(None)) => write!(f, ", ? mm apart")?,
                Some(Spacing::NotSaid) | None => {}
            }
            if let Some(spec) = &n.interface {
                if let Some(kind) = spec.offers {
                    write!(f, ", offers {kind}")?;
                }
                if let Some(on) = spec.on {
                    write!(f, ", on its {}", on.name())?;
                    if let Some(at) = spec.at {
                        let figure = |v: Option<f64>| {
                            v.map_or_else(|| "?".to_owned(), |x| format!("{x} mm"))
                        };
                        let [u, v] = at;
                        write!(f, " at {} {}", figure(u), figure(v))?;
                    }
                }
                if let Some(m) = &spec.movement {
                    write!(f, ", allows {m}")?;
                }
            }
            match &n.mark {
                Some(Mark::Open(true)) => write!(f, ", preferred")?,
                Some(Mark::Open(false)) | None => {}
                Some(Mark::Chosen(why)) => write!(f, ", chosen: \"{why}\"")?,
                Some(Mark::SetAside) => write!(f, ", set aside")?,
            }
            if let Some(e) = &n.envelope {
                let sides: Vec<String> = e
                    .iter()
                    .map(|v| v.map_or_else(|| "?".to_owned(), |x| format!("{x} mm")))
                    .collect();
                write!(f, ", envelope {}", sides.join(" "))?;
            }
            if let Some(x) = n.interface.as_ref().filter(|x| !x.crosses.is_empty()) {
                write!(f, ", crosses {}", x.crosses.join(" and "))?;
            }
            writeln!(f)?;
        }
        // a domain's measures and their limits (cad-core-080): its nouns
        if this.domain {
            this.measures_and_limits(f)?;
        }
        writeln!(f, "connections")?;
        if this.connections.is_empty() {
            writeln!(f, "  none")?;
        }
        // each carrier of a connection, privately: where it lands and how
        // it stands
        let carried_by = |c: &Connection| -> Vec<String> {
            let stands = |line: &Said, when: &str| {
                let mut stood = match &line.turn {
                    Some(t) => format!("{t}{when}"),
                    None => when.trim_start().to_owned(),
                };
                if let Some(l) = &line.landing {
                    stood.push_str(&format!(", {l}"));
                }
                stood
            };
            c.carriers
                .iter()
                .map(|x| {
                    let mut carried: Vec<String> = Vec::new();
                    if let Some(every) = &x.every {
                        carried.push(stands(every, " in every state"));
                    }
                    for (state, s) in &x.exceptions {
                        carried.push(stands(s, &format!(" when {state}")));
                    }
                    format!("carried by {}: {}", x.part, carried.join("; "))
                })
                .collect()
        };
        for c in &this.connections {
            let how = |said: &Said, when: &str| {
                let mut how = match (&said.movement, &said.turn, said.released) {
                    (_, _, true) => "released".to_owned(),
                    (Some(m), _, false) => m.to_string(),
                    (None, Some(t), false) => format!("rigid, {t}"),
                    (None, None, false) => "rigid".to_owned(),
                };
                how.push_str(when);
                if let Some(l) = &said.landing {
                    how.push_str(&format!(", {l}"));
                }
                how
            };
            let mut said: Vec<String> = Vec::new();
            if let Some(every) = &c.every {
                said.push(how(every, " in every state"));
            }
            for (state, s) in c.exceptions.iter().filter(|(_, s)| !s.position) {
                let when = if c.every.is_some() {
                    format!(" when {state}")
                } else {
                    format!(" only when {state}")
                };
                said.push(how(s, &when));
            }
            let size = c.envelope.map_or_else(String::new, |e| {
                let sides: Vec<String> = e
                    .iter()
                    .map(|v| v.map_or_else(|| "?".to_owned(), |x| format!("{x} mm")))
                    .collect();
                format!(", envelope {}", sides.join(" "))
            });
            let (from, to) = c.sides.as_ref().unwrap_or(&c.ends);
            // a joint: what it leaves, and its positions beneath it
            // (cad-core-100; 099, answer 4)
            if let Some(j) = this.joints.iter().find(|j| j.name == c.name) {
                // fixed or private, it is a joint; its privacy is the
                // module's list's to say
                let label = if matches!(c.holding, Holding::Fixed | Holding::Private) {
                    "joint"
                } else {
                    c.holding.name()
                };
                let pairing = this
                    .pairing(c)
                    .map(|p| format!(", {p}"))
                    .unwrap_or_default();
                writeln!(
                    f,
                    "  {label:10}  {}, {from} to {to}{pairing}: {}{size}",
                    c.name,
                    this.leaves(j, c)
                )?;
                if let Some(m) = sides::matched(this, c) {
                    writeln!(f, "  {:10}  {m}", "")?;
                }
                // where it rests, once, for every state; its place in a
                // state is its freedoms' values there (cad-core-101)
                let every = c
                    .every
                    .iter()
                    .chain(c.position.iter())
                    .map(|s| ("at rest".to_owned(), s));
                let each = c
                    .exceptions
                    .iter()
                    .map(|(w, s)| (format!("position when {w}"), s));
                for (when, s) in every.chain(each) {
                    let turn = s
                        .turn
                        .as_ref()
                        .map(|t| format!(", {t}"))
                        .unwrap_or_default();
                    let landing = s.landing.map(|l| format!(", {l}")).unwrap_or_default();
                    if s.released {
                        let w = when.trim_start_matches("position ");
                        writeln!(f, "  {:10}  released {w}", "")?;
                    } else if !turn.is_empty() || !landing.is_empty() {
                        writeln!(f, "  {:10}  {when}{turn}{landing}", "")?;
                    }
                }
                // its carriers (rulings on cad-core-100, deviation 7)
                for line in carried_by(c) {
                    writeln!(f, "  {:10}    {line}", "")?;
                }
                continue;
            }
            writeln!(
                f,
                "  {:10}  {}, {from} to {to}: {}{size}",
                c.holding.name(),
                c.name,
                said.join("; ")
            )?;
            // its two sides held to each other (cad-core-071)
            if let Some(m) = sides::matched(this, c) {
                writeln!(f, "  {:10}  {m}", "")?;
            }
            // its position, said on lines of its own (cad-core-068)
            let placed: Vec<String> = c
                .position
                .iter()
                .map(|s| (" in every state".to_owned(), s))
                .chain(
                    c.exceptions
                        .iter()
                        .filter(|(_, s)| s.position)
                        .map(|(w, s)| (format!(" when {w}"), s)),
                )
                .filter_map(|(when, s)| s.landing.map(|l| format!("{when}, {l}")))
                .collect();
            if !placed.is_empty() {
                writeln!(f, "  {:10}  position{}", "", placed.join(";"))?;
            }
            // each carrier, privately: where it lands and how it stands
            for line in carried_by(c) {
                writeln!(f, "  {:10}    {line}", "")?;
            }
        }
        for (alt, k) in this.not_carried() {
            writeln!(f, "  {:10}    `{alt}` does not carry `{k}`", "")?;
        }
        // an interface with no other side (cad-core-071): a report, not a gap
        for line in sides::unjoined(this) {
            writeln!(f, "  no other side  {line}")?;
        }
        let unchosen = this.unchosen();
        let marked: Vec<String> = unchosen
            .iter()
            .map(|a| {
                if this.preferred().contains(a) {
                    format!("{a}, preferred")
                } else {
                    (*a).to_owned()
                }
            })
            .collect();
        let plural = |n: usize, one: &str, many: &str| {
            if n == 1 {
                format!("{n} {one}")
            } else {
                format!("{n} {many}")
            }
        };
        let design = if this.domain { "domain" } else { "design" };
        match this.stage() {
            Stage::Outline if unchosen.is_empty() && this.domain => writeln!(
                f,
                "domain  outline: each design made from it gives its figures"
            )?,
            Stage::Outline if unchosen.is_empty() => writeln!(f, "design  outline")?,
            // a domain's variations are each design's to choose (rulings on
            // cad-core-093, open question 4)
            Stage::Outline if this.domain => writeln!(
                f,
                "domain  outline: every connection fixed; {}, each design's to choose ({})",
                plural(unchosen.len(), "variation", "variations"),
                marked.join("; ")
            )?,
            Stage::Outline => writeln!(
                f,
                "{design}  outline: every connection fixed; {} not chosen behind them, private ({})",
                plural(unchosen.len(), "alternative", "alternatives"),
                marked.join("; ")
            )?,
            Stage::Conceptual => {
                let mut why: Vec<String> = Vec::new();
                let considered = this.considered();
                if !considered.is_empty() {
                    why.push(format!(
                        "{} considered ({})",
                        plural(considered.len(), "connection", "connections"),
                        considered.join("; ")
                    ));
                }
                for (assembly, missing) in this.differing() {
                    let said: Vec<String> = missing
                        .iter()
                        .map(|(x, k)| format!("`{x}` does not carry `{k}`"))
                        .collect();
                    why.push(format!(
                        "`{assembly}`'s alternatives do not carry the same connections ({})",
                        said.join(", ")
                    ));
                }
                let uncovered = movement::uncovered(this);
                if !uncovered.is_empty() {
                    why.push(format!(
                        "{} no stated intent covers",
                        plural(uncovered.len(), "freedom", "freedoms")
                    ));
                }
                writeln!(f, "{design}  conceptual: {}", why.join("; "))?;
            }
        }
        writeln!(f, "{}", this.sources_line())?;
        // a design's own part of the V&S (cad-core-080)
        if !this.own.is_empty() {
            writeln!(
                f,
                "its own part of the V&S  {}: each statement naming no section rests on it",
                this.own.join(", ")
            )?;
        }
        // the design beside its domain (cad-core-079, answer 6)
        if let Some(d) = self.domain {
            write!(f, "{d}")?;
        }
        // a domain has no boxes (cad-core-079): its structural verdicts
        // alone, state by state, then each `?` each design gives
        if this.domain {
            for a in &this.arrangements {
                let required = a.requirements();
                if required.is_empty() {
                    continue;
                }
                let state = if a.state().is_empty() {
                    "every state"
                } else {
                    a.state()
                };
                write!(f, "requirements, {state}")?;
                if !a.taking().is_empty() {
                    write!(f, ", taking {}", a.taking().join(", "))?;
                }
                writeln!(f)?;
                for (t, v) in &required {
                    writeln!(f, "{}", boxes::RequiredLine(t, v))?;
                }
            }
        }
        // where the layout starts (cad-core-108; rulings on cad-core-105
        // and cad-core-108): the datum, the first sized part written where
        // none is stated, or why nothing is placed; once, each arrangement
        // named where they differ; every brief's alike
        if !this.domain {
            let said = |g: &Result<(String, bool), String>| match g {
                Ok((p, true)) => Some(format!("{p}, the datum (`:datum`)")),
                Ok((p, false)) => Some(format!(
                    "{p}, the first sized part written: no `:datum` is stated"
                )),
                Err(why) => Some(format!("nothing: {why}")),
            };
            let grounds: Vec<(String, &Arrangement)> = this
                .arrangements
                .iter()
                .filter_map(|a| a.ground().and_then(said).map(|g| (g, a)))
                .collect();
            let mut distinct: Vec<&str> = Vec::new();
            for (g, _) in &grounds {
                if !distinct.contains(&g.as_str()) {
                    distinct.push(g);
                }
            }
            match distinct.as_slice() {
                [] => {}
                [one] => writeln!(f, "laid out from  {one}")?,
                many => {
                    for g in many {
                        let mut taken: Vec<String> = Vec::new();
                        for (_, a) in grounds.iter().filter(|(x, _)| x == g) {
                            let state = if a.state().is_empty() {
                                "every state".to_owned()
                            } else {
                                a.state().to_owned()
                            };
                            let at = if a.taking().is_empty() {
                                state
                            } else {
                                format!("{state}, taking {}", a.taking().join(", "))
                            };
                            taken.push(at);
                        }
                        writeln!(f, "laid out from  {g}; in {}", taken.join("; "))?;
                    }
                }
            }
        }
        for a in this.arrangements.iter().filter(|_| !this.domain) {
            write!(f, "{a}")?;
            // how each joint moves in it (cad-core-100)
            write!(f, "{}", movement::movement(this, a))?;
        }
        // two parts inside, joined directly, overlapping: once for each
        // pair, by name, never a line for each state (ruling 4 on
        // cad-core-096)
        let mut joined: Vec<&(String, String, String)> = Vec::new();
        for pair in this.arrangements.iter().flat_map(Arrangement::joined) {
            if !joined.contains(&pair) {
                joined.push(pair);
            }
        }
        if !joined.is_empty() {
            writeln!(
                f,
                "inside one another, overlapping where joined, once for each pair"
            )?;
            for (a, b, k) in joined {
                writeln!(
                    f,
                    "  {:16}  {a} and {b}: both inside, joined directly by {k}",
                    "overlap"
                )?;
            }
        }
        // the alternatives side by side, where more than one is weighed
        let states: Vec<&str> = this.arrangements.iter().map(Arrangement::state).collect();
        let weighed = |s: &str| states.iter().filter(|x| **x == s).count() > 1;
        let mut shown: Vec<&str> = Vec::new();
        for a in this
            .arrangements
            .iter()
            .filter(|a| !this.domain && weighed(a.state()))
        {
            if shown.contains(&a.state()) {
                continue;
            }
            shown.push(a.state());
            let state = if a.state().is_empty() {
                "every state"
            } else {
                a.state()
            };
            writeln!(f, "side by side, {state}")?;
            let named = |t: &[String]| {
                if t.is_empty() {
                    "as defined".to_owned()
                } else {
                    t.join(", ")
                }
            };
            writeln!(f, "  connections")?;
            for b in this.arrangements.iter().filter(|b| b.state() == a.state()) {
                let (open, released) = b.every_one_closes();
                let mut said = if open == 0 {
                    "every one closes".to_owned()
                } else {
                    format!("{open} not closed")
                };
                if released > 0 {
                    said.push_str(&format!(", {released} released"));
                }
                writeln!(f, "    {:40}  {said}", named(b.taking()))?;
            }
            for (s, limit, row) in this.side_by_side() {
                if s != a.state() {
                    continue;
                }
                writeln!(f, "  {limit}")?;
                for (t, v) in row {
                    let said = match v {
                        FromBoxes::Met(x) => format!("met, {x} mm"),
                        FromBoxes::NotMet { figure, by } => {
                            format!("not met, {figure} mm, by {by} mm")
                        }
                        FromBoxes::NotYetTestable(why) => format!("not yet testable: {why}"),
                        FromBoxes::SetAside => "not met: set aside".to_owned(),
                        FromBoxes::MetSoFar { figure, not_yet_in } => format!(
                            "met so far, {figure} mm; not yet in: {}",
                            not_yet_in.join(", ")
                        ),
                    };
                    writeln!(f, "    {:40}  {said}", named(t))?;
                }
            }
            // each requirement, as the limits (cad-core-066)
            let mut asked: Vec<&str> = Vec::new();
            let same: Vec<&Arrangement> = this
                .arrangements
                .iter()
                .filter(|b| b.state() == a.state())
                .collect();
            for b in &same {
                for (t, _) in b.requirements() {
                    if !asked.contains(&t) {
                        asked.push(t);
                    }
                }
            }
            for t in asked {
                writeln!(f, "  {t}")?;
                for b in &same {
                    for (_, v) in b.requirements().into_iter().filter(|(u, _)| *u == t) {
                        let said = match v {
                            Required::Met(x) => format!("met, {x}"),
                            Required::NotMet(x) => format!("not met, {x}"),
                            Required::NotYetTestable(why) => format!("not yet testable: {why}"),
                            Required::EachDesigns(why) => format!("each design's: {why}"),
                        };
                        writeln!(f, "    {:40}  {said}", named(b.taking()))?;
                    }
                }
            }
        }
        // a statement held only with a variation not taken (cad-core-091)
        if !this.not_judged.is_empty() {
            writeln!(f, "not judged")?;
            for l in &this.not_judged {
                writeln!(f, "  {l}")?;
            }
        }
        // what is required, where there is no box to judge it on
        // (cad-core-066): recorded all the same
        if this.arrangements.is_empty() {
            let required: Vec<&Draft> = this.required.iter().collect();
            if !required.is_empty() {
                writeln!(f, "requirements")?;
            }
            for d in required {
                writeln!(
                    f,
                    "{}",
                    boxes::RequiredLine(&d.text, &boxes::required(d, None))
                )?;
            }
        }
        if this.domain {
            writeln!(f, "each design gives it")?;
            if this.figures.is_empty() {
                writeln!(f, "  none")?;
            }
            for q in &this.figures {
                writeln!(f, "  {q}")?;
            }
        }
        writeln!(f, "open questions")?;
        if this.questions.is_empty() && more.is_empty() {
            writeln!(f, "  none")?;
        }
        for q in this.questions.iter().chain(more) {
            writeln!(f, "  {q}")?;
        }
        Ok(())
    }
}

/// The concept a brief's statements, as read, state: `None` where the
/// product is not stated.
fn concept(drafts: &[Draft]) -> Option<Concept> {
    let product = drafts.iter().find(|d| d.product)?;
    // each node with its parent, in the order written
    let defined: Vec<&Draft> = drafts.iter().filter(|d| d.node.is_some()).collect();
    let chosen = |alt: &str| {
        drafts
            .iter()
            .find(|d| d.verb == "choose" && d.subject == alt)
            .and_then(|d| d.because.clone())
    };
    let mark = |d: &Draft| -> Option<Mark> {
        if d.node != Some(Kind::Alternative) {
            return None;
        }
        if let Some(why) = chosen(&d.subject) {
            return Some(Mark::Chosen(why));
        }
        let parent = parent_of(&d.subject);
        let other = drafts.iter().any(|c| {
            c.verb == "choose" && c.subject != d.subject && parent_of(&c.subject) == parent
        });
        if other {
            return Some(Mark::SetAside);
        }
        let preferred = drafts
            .iter()
            .any(|c| c.verb == "prefer" && c.subject == d.subject);
        Some(Mark::Open(preferred))
    };
    let mut nodes = vec![Node {
        path: product.subject.clone(),
        kind: "product",
        depth: 0,
        off: None,
        envelope: None,
        mark: None,
        row: None,
        provides: None,
        interface: None,
    }];
    // depth first, each node's children in the order written
    let mut stack: Vec<(String, usize)> = vec![(product.subject.clone(), 0)];
    while let Some((at, depth)) = stack.pop() {
        if at != product.subject
            && let Some(d) = defined.iter().find(|d| d.subject == at)
        {
            nodes.push(Node {
                path: at.clone(),
                kind: d.node.map_or("", Kind::name),
                depth,
                off: d.off.map(|o| o.map(Count::get)),
                envelope: d.envelope,
                mark: mark(d),
                row: row_of(d),
                provides: d.provides.clone(),
                interface: (d.node == Some(Kind::Interface)).then(|| Spec::of(d)),
            });
        }
        let children: Vec<&&Draft> = defined
            .iter()
            .filter(|d| parent_of(&d.subject) == at)
            .collect();
        for c in children.iter().rev() {
            stack.push((c.subject.clone(), depth.saturating_add(1)));
        }
    }
    let statements: Vec<&Draft> = drafts.iter().filter(|d| !d.product).collect();
    let inherited = inherited(&statements, &product.subject);
    let mut c = Concept {
        nodes,
        connections: Vec::new(),
        questions: Vec::new(),
        arrangements: Vec::new(),
        not_judged: Vec::new(),
        sources: statements
            .iter()
            .zip(inherited)
            .map(|(d, inherited)| Source {
                line: d.line,
                said: d.text.clone(),
                subject: d.subject.clone(),
                module: (d.node == Some(Kind::Module)).then(|| d.provides.clone()),
                connection: d.name.clone(),
                position_of: (d.verb == "connect" && position_only(d)).then(|| d.subject.clone()),
                rests_on: d.rests_on.clone(),
                inherited,
                // a choice's reason is what it holds chosen
                chosen: d.chosen.clone().or_else(|| d.because.clone()),
                held: d.chosen.clone(),
            })
            .collect(),
        product: product.subject.clone(),
        domain: product.domain,
        figures: Vec::new(),
        made_from: product.made_from.clone().map(|f| (f, product.line)),
        limits: drafts
            .iter()
            .filter(|d| d.verb == "limit" && !d.of_joint)
            .cloned()
            .collect(),
        measures: drafts
            .iter()
            .filter(|d| d.verb == "define" && !d.product && d.node.is_none())
            .cloned()
            .collect(),
        lines: drafts
            .iter()
            .map(|d| {
                let path = match (d.verb, &d.name) {
                    ("connect", Some(name)) => name.clone(),
                    _ => d.subject.clone(),
                };
                (d.verb, path, d.text.clone())
            })
            .collect(),
        own: product.rests_on.clone(),
        vision: product.vision.clone(),
        required: drafts
            .iter()
            .filter(|d| d.verb == "require" && !d.of_joint)
            .cloned()
            .collect(),
        joints: joints(drafts),
        datum: drafts.iter().find(|d| d.datum).map(|d| d.subject.clone()),
        serves: drafts
            .iter()
            .filter(|d| !d.serves.is_empty())
            .map(|d| {
                let path = match (d.verb, &d.name) {
                    ("connect", Some(name)) => name.clone(),
                    _ => d.subject.clone(),
                };
                (path, d.serves.clone())
            })
            .collect(),
    };
    for d in drafts.iter().filter(|d| d.verb == "connect") {
        let said = Said {
            movement: d.allows.as_ref().map(|a| Movement {
                allows: a.clone(),
                about: d.about.clone(),
            }),
            // a click's `:at` alone is the host side's place (cad-core-070)
            landing: (d.on.is_some() || d.from_face.is_some() || d.at.is_some()).then_some(
                Landing {
                    on: d.on,
                    from: d.from_face,
                    at: d.at,
                    inside: d.inside,
                },
            ),
            turn: d
                .turned
                .zip(d.about.clone())
                .map(|(degrees, about)| Turn { degrees, about }),
            released: d.released,
            position: position_only(d),
        };
        // a line on a node makes a connection; a line on its path is its state
        let at = match (&d.target, &d.name) {
            (Some(to), Some(name)) => {
                let holding = c.holding(&d.subject).max(c.holding(to));
                // a click's ends are its sides' parts (cad-core-070)
                let side = |p: &str| c.nodes.iter().any(|n| n.path == p && n.kind == "interface");
                let sides = (side(&d.subject) && side(to)).then(|| (d.subject.clone(), to.clone()));
                let ends = match &sides {
                    Some((a, b)) => (parent_of(a).to_owned(), parent_of(b).to_owned()),
                    None => (d.subject.clone(), to.clone()),
                };
                c.connections.push(Connection {
                    name: name.clone(),
                    ends,
                    holding,
                    every: None,
                    exceptions: Vec::new(),
                    carriers: Vec::new(),
                    by: Vec::new(),
                    considered: None,
                    envelope: d.envelope,
                    position: None,
                    sides,
                    freedoms: d.freedoms,
                });
                c.connections.len().checked_sub(1)
            }
            (_, _) => c.connections.iter().position(|k| k.name == d.subject),
        };
        // a line saying it is still considered, and what is undecided
        if let Some(what) = &d.considered {
            if let Some(k) = at.and_then(|i| c.connections.get_mut(i)) {
                k.considered = Some(what.clone());
                k.holding = k.holding.max(Holding::Considered);
            }
            continue;
        }
        // a line `:carried-by` a part: private to the end it lies inside,
        // through the alternative of it that holds the part, or directly
        // (cad-core-093, answer 2)
        if let Some(part) = &d.carried_by {
            let end = at.and_then(|i| c.connections.get(i)).and_then(|k| {
                [&k.ends.0, &k.ends.1]
                    .into_iter()
                    .find(|e| {
                        under(part, e)
                            && c.nodes.iter().any(|n| {
                                n.path == **e && (n.kind == "assembly" || n.kind == "module")
                            })
                    })
                    .cloned()
            });
            let alternative = end.as_ref().and_then(|e| {
                c.nodes
                    .iter()
                    .find(|n| {
                        n.kind == "alternative"
                            && parent_of(&n.path) == e.as_str()
                            && (*part == n.path || under(part, &n.path))
                    })
                    .map(|n| n.path.clone())
            });
            if let (Some(k), Some(end)) = (at.and_then(|i| c.connections.get_mut(i)), end) {
                let i = match k.carriers.iter().position(|x| x.part == *part) {
                    Some(i) => i,
                    None => {
                        k.carriers.push(Carrier {
                            part: part.clone(),
                            assembly: end,
                            alternative,
                            every: None,
                            exceptions: Vec::new(),
                        });
                        k.carriers.len().saturating_sub(1)
                    }
                };
                if let Some(x) = k.carriers.get_mut(i) {
                    match &d.when {
                        Some(state) => x.exceptions.push((state.clone(), said)),
                        None => x.every = Some(said),
                    }
                }
            }
            continue;
        }
        if let Some(k) = at.and_then(|i| c.connections.get_mut(i)) {
            match &d.when {
                Some(state) => k.exceptions.push((state.clone(), said)),
                // a line of its own in every state: its position
                None if said.position => k.position = Some(said),
                None => k.every = Some(said),
            }
        }
    }
    let mut questions = Vec::new();
    // which of them are a figure written `?`: in a domain, each design's to
    // give and not an open question (cad-core-079)
    let mut figured: Vec<usize> = Vec::new();
    for n in c.nodes.iter().filter(|n| n.kind == "part") {
        if c.holding(&n.path) == Holding::SetAside {
            continue;
        }
        match &n.envelope {
            None => questions.push(format!("`{}` has no envelope yet", n.path)),
            Some(e) => {
                if let Some(open) = open_sides(e) {
                    figured.push(questions.len());
                    questions.push(format!("`{}`: its envelope's {open} `?`", n.path));
                }
            }
        }
    }
    // an interface's own `?`s, and where it sits not said (cad-core-070)
    for n in c
        .nodes
        .iter()
        .filter(|n| n.kind == "interface" && c.holding(&n.path) != Holding::SetAside)
    {
        if let Some(open) = n.envelope.as_ref().and_then(open_sides) {
            figured.push(questions.len());
            questions.push(format!("`{}`: its envelope's {open} `?`", n.path));
        }
        match n.interface.as_ref() {
            // a carried side every carrier places is not asked its own
            // (finding 4 of cad-core-096, as ruled)
            Some(x) if x.on.is_none() && c.carried_face(&n.path).is_none() => {
                questions.push(format!(
                    "`{}`: where it sits on its part is not said yet (`:on`)",
                    n.path
                ))
            }
            Some(x) => {
                if let Some(why) = x.open() {
                    figured.push(questions.len());
                    questions.push(format!("`{}`: {why} (`:at`)", n.path));
                }
            }
            None => {}
        }
    }
    // a connection's envelope with a `?` in it (cad-core-060)
    for k in c
        .connections
        .iter()
        .filter(|k| k.holding != Holding::SetAside)
    {
        if let Some(open) = k.envelope.as_ref().and_then(open_sides) {
            figured.push(questions.len());
            questions.push(format!("`{}`: its envelope's {open} `?`", k.name));
        }
    }
    for n in c
        .nodes
        .iter()
        .filter(|n| matches!(n.kind, "part" | "interface"))
    {
        if let Some(Row {
            count: Some(count),
            spacing: Spacing::NotSaid,
        }) = n.row
            && c.holding(&n.path) != Holding::SetAside
        {
            questions.push(format!(
                "`{}` is {count} off: its spacing is not said yet (`:spaced`, `:along`)",
                n.path
            ));
        }
    }
    // a figure written `?` (cad-core-056-R2): a count, a spacing
    for n in c
        .nodes
        .iter()
        .filter(|n| matches!(n.kind, "part" | "assembly" | "interface"))
        .filter(|n| c.holding(&n.path) != Holding::SetAside)
    {
        let Some(row) = n.row else {
            continue;
        };
        if row.count.is_none() {
            figured.push(questions.len());
            questions.push(format!("`{}`: how many off is `?` (`:off`)", n.path));
        }
        if let Spacing::Open(_) = row.spacing {
            figured.push(questions.len());
            questions.push(match row.count {
                Some(count) => format!(
                    "`{}` is {count} off: its spacing is `?` (`:spaced`)",
                    n.path
                ),
                None => format!("`{}`: its spacing is `?` (`:spaced`)", n.path),
            });
        }
    }
    for k in &c.connections {
        // a plain joint is intent; its means place its parts (099, answer 3)
        let plain_joint = k.freedoms.is_some() && k.sides.is_none();
        if k.holding != Holding::SetAside && !k.lands() && !plain_joint {
            questions.push(format!(
                "`{}`: where it lands is not said yet (`:on`, `:from`, `:at`)",
                k.name
            ));
        }
    }
    // a landing's place or a turn written `?` (cad-core-056-R2), line by line
    for k in c
        .connections
        .iter()
        .filter(|k| k.holding != Holding::SetAside)
    {
        for (when, said) in k.lines() {
            let when = when.map(|w| format!(" when {w}")).unwrap_or_default();
            if let Some(why) = said.landing.and_then(Landing::open) {
                figured.push(questions.len());
                questions.push(format!("`{}`: {why}{when} (`:at`)", k.name));
            }
            // a click's: where its host side sits on its part (cad-core-070)
            if let (
                Some((_, host)),
                Some(Landing {
                    on: None,
                    from: None,
                    at: Some(at),
                    inside: false,
                }),
            ) = (&k.sides, said.landing)
            {
                let face = c
                    .nodes
                    .iter()
                    .find(|n| n.path == *host)
                    .and_then(|n| n.interface.as_ref())
                    .and_then(|x| x.on);
                if let Some(on) = face {
                    let open: Vec<&str> = on
                        .axes()
                        .iter()
                        .zip(at)
                        .filter(|(_, v)| v.is_none())
                        .map(|(a, _)| *a)
                        .collect();
                    if !open.is_empty() {
                        figured.push(questions.len());
                        questions.push(format!(
                            "`{}`: where `{host}` sits on its part's {} is `?` along {}{when} (`:at`)",
                            k.name,
                            on.name(),
                            open.join(" and ")
                        ));
                    }
                }
            }
            if said.turn.as_ref().is_some_and(Turn::open) {
                figured.push(questions.len());
                questions.push(format!(
                    "`{}`: how far it is turned is `?`{when} (`:turned`)",
                    k.name
                ));
            }
        }
    }
    // a limit's bound written `?` (receipt cad-core-078, answer 2, point 4;
    // rulings on it, open question 5): by its measure, state and bound
    for d in drafts.iter().filter(|d| d.verb == "limit") {
        if let Some((b, None)) = d.bound {
            let when = d
                .when
                .as_ref()
                .map(|w| format!(" when {w}"))
                .unwrap_or_default();
            let key = match b {
                Bound::AtMost => "at-most",
                Bound::AtLeast => "at-least",
            };
            figured.push(questions.len());
            questions.push(format!(
                "`{}`: its bound is `?`{when} (`:{key}`)",
                d.subject
            ));
        }
    }
    // a requirement's gap written `?` (rulings on cad-core-079, open
    // question 3): by its subject, what it keeps clear of and its state
    for d in drafts.iter().filter(|d| d.verb == "require") {
        if let (Some(other), Some(None)) = (&d.clear_of, d.by) {
            let when = d
                .when
                .as_ref()
                .map(|w| format!(" when {w}"))
                .unwrap_or_default();
            figured.push(questions.len());
            questions.push(format!(
                "`{}`: the gap it keeps clear of `{other}` by is `?`{when} (`:by`)",
                d.subject
            ));
        }
    }
    // a private choice not made: one line for each assembly
    let mut weighed: Vec<&str> = Vec::new();
    for a in c.unchosen() {
        let assembly = parent_of(a);
        if weighed.contains(&assembly) {
            continue;
        }
        weighed.push(assembly);
        let preferred = c.preferred();
        let named: Vec<String> = c
            .unchosen()
            .into_iter()
            .filter(|x| parent_of(x) == assembly)
            .map(|x| {
                if preferred.contains(&x) {
                    format!("{x}, preferred")
                } else {
                    x.to_owned()
                }
            })
            .collect();
        // in a domain, each design's to choose, as a `?` is each design's
        // to give (cad-core-092)
        if c.domain {
            figured.push(questions.len());
            questions.push(format!(
                "`{assembly}`: which variation, each design chooses it ({})",
                named.join("; ")
            ));
        } else {
            questions.push(format!(
                "`{assembly}`: which alternative is not chosen yet, a private choice ({})",
                named.join("; ")
            ));
        }
    }
    // a joint leaving more freedoms than are said under it (cad-core-100;
    // 099, answer 5): which they are is not said yet
    for j in &c.joints {
        let left = j.freedoms.iter().filter(|f| !f.driven).count();
        if let Some(n) = j.count
            && let Some(missing) = n.get().checked_sub(left).filter(|m| *m > 0)
        {
            questions.push(format!(
                "`{}` leaves {} {}: the kind of {missing} is not said",
                j.name,
                n.get(),
                if n.get() == 1 { "freedom" } else { "freedoms" }
            ));
        }
    }
    // a freedom found that no stated intent covers (cad-core-101 S8)
    questions.extend(movement::uncovered(&c));
    // an interface not decided
    for k in &c.connections {
        if let (Some(what), true) = (&k.considered, k.holding != Holding::SetAside) {
            questions.push(format!("`{}` is considered: {what}", k.name));
        }
    }
    // a connection made to an assembly with alternatives that none of them
    // carries (rulings on cad-core-054-R1, point 2)
    for k in c
        .connections
        .iter()
        .filter(|k| k.holding != Holding::SetAside && k.carriers.is_empty())
    {
        for end in [&k.ends.0, &k.ends.1] {
            let has_alternatives = c.nodes.iter().any(|n| {
                n.kind == "alternative"
                    && parent_of(&n.path) == end.as_str()
                    && c.holding(&n.path) != Holding::SetAside
            });
            if has_alternatives {
                questions.push(format!(
                    "`{}` is made to `{end}`, and no alternative of it carries it (`:carried-by`)",
                    k.name
                ));
            }
        }
    }
    // a capability's joint that no part inside it carries, where it has no
    // variations: incomplete, not wrong (rulings on cad-core-093, open
    // question 3)
    for k in c
        .connections
        .iter()
        .filter(|k| k.holding != Holding::SetAside)
    {
        for end in [&k.ends.0, &k.ends.1] {
            let module = c.nodes.iter().any(|n| n.path == *end && n.kind == "module");
            let varied = c.nodes.iter().any(|n| {
                n.kind == "alternative"
                    && parent_of(&n.path) == end.as_str()
                    && c.holding(&n.path) != Holding::SetAside
            });
            if module && !varied && !k.carriers.iter().any(|x| x.assembly == *end) {
                questions.push(format!(
                    "`{}`: no part inside `{end}` carries it yet",
                    k.name
                ));
            }
        }
    }
    // the modules (cad-core-055): each says the capability it provides and
    // is connected, or is not yet part of the product; once there is one,
    // every assembly and part lies in one
    let product_path = product.subject.as_str();
    for (m, provides) in c.modules() {
        if provides.is_none() {
            questions.push(format!(
                "`{m}` provides nothing said yet (`:provides \"<the capability>\"`)"
            ));
        }
        if c.sides_of(m).iter().all(|(_, other)| other.is_none()) {
            questions.push(format!(
                "`{m}` is not connected: not yet part of `{product_path}`"
            ));
        }
    }
    if !c.modules().is_empty() {
        for n in c
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, "assembly" | "part") && parent_of(&n.path) == product_path)
        {
            questions.push(format!(
                "`{}` is in no module: {} directly under `{product_path}` once it has modules",
                n.path,
                if n.kind == "part" {
                    "a part"
                } else {
                    "an assembly"
                }
            ));
        }
    }
    if c.domain {
        for (i, q) in questions.into_iter().enumerate() {
            if figured.contains(&i) {
                c.figures.push(q);
            } else {
                c.questions.push(q);
            }
        }
    } else {
        c.questions = questions;
    }
    c.arrangements = boxes::arrange(&c, drafts);
    c.not_judged = not_judged(&c, drafts);
    Some(c)
}

/// Each joint a brief's lines make (cad-core-100): a connection that says
/// `:freedoms`, with the freedoms defined under it, the limits on them and
/// on its two measures, and what is required of them.
fn joints(drafts: &[Draft]) -> Vec<Joint> {
    drafts
        .iter()
        .filter(|d| d.verb == "connect" && d.target.is_some())
        .filter_map(|d| Some((d.name.as_ref()?, d.freedoms?)))
        .map(|(name, count)| {
            let driven = |path: &str| {
                drafts
                    .iter()
                    .any(|r| r.verb == "require" && r.driven && r.subject == path)
            };
            let freedoms: Vec<Freedom> = drafts
                .iter()
                .filter(|f| f.node == Some(Kind::Freedom) && parent_of(&f.subject) == name)
                .map(|f| Freedom {
                    path: f.subject.clone(),
                    legs: f.legs.clone(),
                    tilt: f.tilted.zip(f.toward),
                    all_round: f.all_round,
                    in_steps: f.in_steps,
                    driven: driven(&f.subject),
                })
                .collect();
            let mine = |d: &Draft| {
                d.of_joint
                    && (parent_of(&d.subject) == name
                        || freedoms.iter().any(|f| f.path == d.subject))
            };
            Joint {
                name: name.clone(),
                count,
                limits: drafts
                    .iter()
                    .filter(|d| d.verb == "limit" && mine(d))
                    .cloned()
                    .collect(),
                required: drafts
                    .iter()
                    .filter(|d| d.verb == "require" && mine(d))
                    .cloned()
                    .collect(),
                freedoms,
            }
        })
        .collect()
}

/// Each statement said `:when` a position of a variation that no
/// arrangement takes (cad-core-091; receipt cad-core-090, answer 2 (d)):
/// not judged, and said so in one line, the variation it holds with and the
/// alternatives of that assembly the design takes. Not a gap, not a fault.
/// A statement wholly inside that variation (its subject there, or a
/// connection both of whose ends are) is left unsaid: the line is for
/// statements outside it (rulings on cad-core-091, open question 2).
fn not_judged(c: &Concept, drafts: &[Draft]) -> Vec<String> {
    if c.arrangements.is_empty() {
        return Vec::new();
    }
    let states = c.states();
    let mut taken: Vec<&str> = Vec::new();
    for t in c.arrangements.iter().flat_map(Arrangement::taking) {
        if !taken.contains(&t.as_str()) {
            taken.push(t);
        }
    }
    drafts
        .iter()
        .filter_map(|d| {
            let w = d.when.as_deref()?;
            let alt = states.iter().find(|(s, _)| s == w)?.1?;
            if taken.contains(&alt) {
                return None;
            }
            let inside = |p: &str| p == alt || under(p, alt);
            let wholly = inside(&d.subject)
                || c.connections
                    .iter()
                    .find(|k| k.name == d.subject)
                    .is_some_and(|k| inside(&k.ends.0) && inside(&k.ends.1));
            if wholly {
                return None;
            }
            let assembly = parent_of(alt);
            let mine: Vec<&str> = taken
                .iter()
                .copied()
                .filter(|t| parent_of(t) == assembly)
                .collect();
            let takes = if mine.is_empty() {
                format!("none of `{assembly}`'s alternatives")
            } else {
                mine.join(", ")
            };
            Some(format!(
                "{}: held only with {alt}; this design takes {takes}",
                d.text
            ))
        })
        .collect()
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
                "write the file it reads after it, in quotes: `brief \"../../briefs/proa.cad\"`"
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
                "it was not read: a brief is read relative to the file that names it, within the project, when the file is checked or built"
                    .to_owned(),
                at,
            );
            return;
        };
        let read = reader::read(source);
        let (drafts, refusals, bare) = statements(&read.tokens, source, self.lex);
        if let Some(p) = read.problems.iter().find(|p| !accepted(p, &bare)) {
            let why = format!("line {}: {}", p.loc.line, p.kind.message());
            refuse(self, &file, why, at);
            return;
        }
        for (line, why) in refusals {
            refuse(self, &file, format!("line {line}: {why}"), at);
        }
        let stated = concept(&drafts);
        // a drawn design realises a design, not a domain (rulings on
        // cad-core-079, open question 4)
        if let Some(c) = stated.as_ref().filter(|c| c.domain) {
            let why = format!(
                "`{}` is a domain: a drawn design realises a design made from it, not the domain (`define <name> :kind product :domain \"…\"`)",
                c.product
            );
            refuse(self, &file, why, at);
            return;
        }
        self.concept = stated;
        self.brief = Some(Brought { file, at, drafts });
    }

    /// The brief's paths against the design read whole: each part a side is
    /// named on is a part of the design with one instance, and the side one
    /// it offers. A path to nothing is refused; what cannot be told yet (a
    /// part with no instance, a side a placeholder does not yet expose, a
    /// placeholder's side, which has no place until T8.8) is the statement's
    /// reason, given at the build as its verdict.
    pub(crate) fn resolve_brief(&mut self) {
        self.resolve_realised();
        let Some(brought) = self.brief.clone() else {
            return;
        };
        let mut out: Vec<Statement> = Vec::new();
        let mut defined: Vec<(String, Reading)> = Vec::new();
        for d in &brought.drafts {
            // the tree, its connections and choices are the concept's; a
            // verdict is a limit's or a measure's (T8.8: mapping the tree onto
            // a drawn design is a later slice)
            if d.product || d.node.is_some() || d.of_joint || !matches!(d.verb, "define" | "limit")
            {
                continue;
            }
            let reading = match (&d.from, &d.to) {
                (Some(from), Some(to)) => {
                    let mut why = Vec::new();
                    let mut placeholders = Vec::new();
                    let mut made = Vec::new();
                    let mut faces: Vec<(String, Face)> = Vec::new();
                    for side in [from, to] {
                        match self.side_of(side) {
                            Ok(Side::Realised(instance, face)) => faces.push((instance, face)),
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
                    let reading = match faces.as_slice() {
                        [a, b] => Reading::Faces([a.clone(), b.clone()]),
                        _ if reasons.is_empty() => {
                            Reading::Unread("one side is realised and the other is not".to_owned())
                        }
                        _ => Reading::Unread(reasons.join("; ")),
                    };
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
        // a part of the brief, by its name, through what realises it
        // (cad-core-058): in a design that says what it realises, the brief's
        // names are the brief's own, whatever the design calls its parts
        if !self.realised.is_empty()
            && let Some(found) = self.realised_side(part, side)
        {
            return found;
        }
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
    /// A part of the brief, by the instance realising it, and its face.
    Realised(String, Face),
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
/// statements' form checked, each refusal a C0097 at its own place, and
/// the concept they state; `None` for any other file. A brief checked alone
/// has no design to hold its paths against: those are checked where a
/// design brings it in.
pub(crate) fn as_brief(
    tokens: &[Token],
    source: &str,
    lex: &Lexicon,
    problems: &mut Vec<Problem>,
) -> Option<(Vec<Token>, Option<Concept>)> {
    let first = tokens
        .iter()
        .find(|t| !matches!(t.kind, TokenKind::Comment(_)))?;
    if !matches!(&first.kind, TokenKind::Word(w) if VERBS.contains(&w.as_str())) {
        return None;
    }
    let (drafts, refusals, bare) = statements(tokens, source, lex);
    problems.retain(|p| !accepted(p, &bare));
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
    Some((
        tokens
            .iter()
            .filter(|t| matches!(t.kind, TokenKind::Comment(_)))
            .cloned()
            .collect(),
        concept(&drafts),
    ))
}

/// Whether a reader's problem is a number with no unit the brief read: a
/// count after `:off`, or a `?` in an envelope.
fn accepted(p: &Problem, bare: &[Loc]) -> bool {
    matches!(p.kind, ProblemKind::BareNumber) && bare.contains(&p.loc)
}

/// A brief's statements, read and their form checked: each as read, each
/// refusal by its line, and where a number with no unit was read as the
/// brief allows (`:off 2`, `:envelope … ?`). A brief written nested is
/// expanded first, line for line, into the flat statements it says
/// (cad-core-103), and read as a flat one is.
fn statements(
    tokens: &[Token],
    source: &str,
    lex: &Lexicon,
) -> (Vec<Draft>, Vec<(u32, String)>, Vec<Loc>) {
    let Some(x) = nested::expand(tokens, source, lex) else {
        return flat_statements(tokens, source, lex);
    };
    let read = reader::read(&x.source);
    let (drafts, mut refusals, bare) = flat_statements(&read.tokens, &x.source, lex);
    refusals.extend(x.refusals.iter().cloned());
    refusals.sort_by_key(|(line, _)| *line);
    let bare = bare.into_iter().map(|l| x.written_at(l)).collect();
    (drafts, refusals, bare)
}

/// A flat brief's statements, one to a line, read and their form checked.
fn flat_statements(
    tokens: &[Token],
    source: &str,
    lex: &Lexicon,
) -> (Vec<Draft>, Vec<(u32, String)>, Vec<Loc>) {
    let lines: Vec<&str> = source.lines().collect();
    let mut drafts: Vec<Draft> = Vec::new();
    let mut refusals: Vec<(u32, String)> = Vec::new();
    let mut bare: Vec<Loc> = Vec::new();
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
        if toks
            .iter()
            .any(|t| matches!(t.kind, TokenKind::Open(_) | TokenKind::Close))
        {
            refusals.push((
                line,
                "brackets are the nested form's, and this brief is written flat (its second statement begins with its verb): one form to a file".to_owned(),
            ));
            continue;
        }
        let mut read_bare = Vec::new();
        match read_statement(
            toks,
            &lines,
            lex,
            product.as_deref(),
            &drafts,
            &mut read_bare,
        ) {
            Ok(mut d) => {
                d.text = said(&lines, toks);
                if d.product {
                    product = Some(d.subject.clone());
                }
                drafts.push(d);
            }
            Err(why) => refusals.push((line, why)),
        }
        // a count read as the brief allows is not a number with no unit,
        // whether the line is refused for another reason or not
        bare.extend(read_bare);
    }
    if let Some(refusal) = too_many_combinations(&drafts) {
        refusals.push(refusal);
    }
    refusals.extend(counted(&drafts));
    (drafts, refusals, bare)
}

/// More than 16 combinations of the alternatives not chosen (ruling 4 on
/// cad-core-046): refused at the last alternative written of an assembly
/// not settled. Not of a domain, whose variations are judged each alone,
/// not crossed (cad-core-092).
fn too_many_combinations(drafts: &[Draft]) -> Option<(u32, String)> {
    if drafts.iter().any(|d| d.product && d.domain) {
        return None;
    }
    let alternatives: Vec<&Draft> = drafts
        .iter()
        .filter(|d| d.node == Some(Kind::Alternative))
        .collect();
    let mut assemblies: Vec<&str> = Vec::new();
    for d in &alternatives {
        let a = parent_of(&d.subject);
        if !assemblies.contains(&a) {
            assemblies.push(a);
        }
    }
    let mut combinations: u64 = 1;
    let mut last: Option<u32> = None;
    for a in &assemblies {
        let settled = drafts
            .iter()
            .any(|d| d.verb == "choose" && parent_of(&d.subject) == *a);
        if settled {
            continue;
        }
        let under: Vec<&&Draft> = alternatives
            .iter()
            .filter(|d| parent_of(&d.subject) == *a)
            .collect();
        let n = u64::try_from(under.len()).unwrap_or(u64::MAX);
        combinations = combinations.saturating_mul(n);
        last = under.iter().map(|d| d.line).max().max(last);
    }
    let product = drafts.iter().find(|d| d.product)?;
    (combinations > MAX_COMBINATIONS).then(|| {
        (
            last.unwrap_or(0),
            format!(
                "`{}` has {combinations} combinations of alternatives not chosen, and at most {MAX_COMBINATIONS} are weighed at once: choose an alternative of one assembly first",
                product.subject
            ),
        )
    })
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

/// A statement as written, its words one space apart, less its
/// `:rests-on` and `:chosen` and their values.
fn said(lines: &[&str], toks: &[&Token]) -> String {
    let mut kept: Vec<String> = Vec::new();
    let mut skip = false;
    for t in toks {
        if std::mem::take(&mut skip) {
            continue;
        }
        if matches!(&t.kind, TokenKind::Named(k) if k == "rests-on" || k == "chosen") {
            skip = true;
            continue;
        }
        kept.push(as_written(lines, t));
    }
    kept.join(" ")
}

/// Sections of a V&S by number (`"2, 4.1, 4.2a"`), each digits joined by
/// dots, the last of them possibly ending in one lowercase letter
/// (cad-core-062); `None` where there is none or one is not a number.
fn sections(what: &str) -> Option<Vec<String>> {
    let said: Vec<String> = what
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_end_matches('.').to_owned())
        .collect();
    let numbered = |s: &String| {
        let parts: Vec<&str> = s.split('.').collect();
        let last = parts.len().saturating_sub(1);
        parts.iter().enumerate().all(|(at, n)| {
            let digits = match n.strip_suffix(|c: char| c.is_ascii_lowercase()) {
                Some(d) if at == last => d,
                _ => n,
            };
            !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
        })
    };
    (!said.is_empty() && said.iter().all(numbered)).then_some(said)
}

/// The numbered headings of a V&S, by number: `## 4. …` is `4`, `### 4.1 …`
/// is `4.1`; a heading not numbered is not one.
fn headings(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| heading(l).map(|(n, _)| n))
        .collect()
}

/// A line that is a numbered heading: its number and its title.
fn heading(line: &str) -> Option<(String, String)> {
    let rest = line.trim_start().strip_prefix('#')?.trim_start_matches('#');
    if !rest.starts_with(' ') {
        return None;
    }
    let first = rest.split_whitespace().next()?;
    let number = sections(first).and_then(|s| s.into_iter().next())?;
    let title = rest.trim_start().strip_prefix(first).unwrap_or("").trim();
    Some((number, title.to_owned()))
}

/// A V&S's numbered sections, in the order written (cad-core-061): each by
/// number, its title, and its text — its heading and every line under it
/// down to the next numbered heading, or the next heading, numbered or
/// not, at its own level or above (cad-core-062); each line's trailing
/// space and the blank lines at either end left out. The text under an
/// unnumbered heading that ends a section belongs to none.
fn sections_of(text: &str) -> Vec<Section> {
    let mut out: Vec<Section> = Vec::new();
    let mut open = false;
    let mut level = 0usize;
    for l in text.lines() {
        if let Some((number, title)) = heading(l) {
            out.push(Section {
                number,
                title,
                text: Vec::new(),
            });
            open = true;
            level = hashes(l);
        } else if open && hashes(l) > 0 && hashes(l) <= level {
            open = false;
        }
        if open && let Some(s) = out.last_mut() {
            s.text.push(l.trim_end().to_owned());
        }
    }
    for s in &mut out {
        while s.text.last().is_some_and(String::is_empty) {
            s.text.pop();
        }
    }
    out
}

/// The level of a heading line (`##` is 2); 0 for any other line.
fn hashes(line: &str) -> usize {
    let t = line.trim_start();
    let n = t.chars().take_while(|c| *c == '#').count();
    if n > 0 && t[n..].starts_with(' ') {
        n
    } else {
        0
    }
}

/// A numbered section of a V&S (cad-core-061).
#[derive(Clone, Debug, PartialEq)]
struct Section {
    number: String,
    title: String,
    text: Vec<String>,
}

/// The distance said after a freedom's direction, where one is
/// (cad-core-101; the owner, 20:35: "direction and distance"): the token at
/// `at`, an angle for a turn, a length for a slide, or `?`; `None` where the
/// next token is no figure.
fn leg_distance(
    toks: &[&Token],
    at: usize,
    lines: &[&str],
    bare: &mut Vec<Loc>,
    (turn, name): (bool, &str),
) -> Result<Option<Option<f64>>, String> {
    let Some(t) = toks.get(at) else {
        return Ok(None);
    };
    match &t.kind {
        TokenKind::Literal(l) if l.ty() == Ty::Angle && turn => Ok(Some(l.value)),
        TokenKind::Literal(l) if l.ty() == Ty::Length && !turn => Ok(Some(l.value)),
        TokenKind::Literal(l) if l.ty() == Ty::Length => Err(format!(
            "a turn's distance is an angle, not a length: `:about {name} 30 deg`"
        )),
        TokenKind::Literal(l) if l.ty() == Ty::Angle => Err(format!(
            "a slide's distance is a length, not an angle: `:along {name} 300 mm`"
        )),
        TokenKind::BareNumber if as_written(lines, t) == "?" => {
            bare.push(t.loc);
            Ok(Some(None))
        }
        TokenKind::Literal(_)
        | TokenKind::Choice(_)
        | TokenKind::BareNumber
        | TokenKind::Word(_)
        | TokenKind::Named(_)
        | TokenKind::Text(_)
        | TokenKind::Comment(_)
        | TokenKind::Stack(_)
        | TokenKind::Open(_)
        | TokenKind::Close
        | TokenKind::DefStart
        | TokenKind::DefEnd => Ok(None),
    }
}

/// A token's text as written, for a number the reader found no unit after.
fn as_written(lines: &[&str], t: &Token) -> String {
    written(lines, &[t])
}

/// One statement's tokens read: its verb, its subject, its named values,
/// each checked against the verb's signature and the brief so far. A number
/// with no unit read as the brief allows is noted in `bare`.
fn read_statement(
    toks: &[&Token],
    lines: &[&str],
    lex: &Lexicon,
    product: Option<&str>,
    before: &[Draft],
    bare: &mut Vec<Loc>,
) -> Result<Draft, String> {
    let shape = "a brief holds statements, one to a line, each a verb (`define`, `limit`, `require`, `connect`, `prefer`, `choose`), its subject and its named values; and comments";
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
        domain: false,
        made_from: None,
        from: None,
        to: None,
        bound: None,
        when: None,
        node: None,
        off: None,
        envelope: None,
        target: None,
        allows: None,
        about: None,
        because: None,
        name: None,
        on: None,
        from_face: None,
        at: None,
        turned: None,
        released: false,
        inside: false,
        spaced: None,
        along: None,
        carried_by: None,
        considered: None,
        provides: None,
        rests_on: Vec::new(),
        chosen: None,
        vision: None,
        needs: None,
        says: None,
        clear_of: None,
        by: None,
        bears_on: None,
        locked_to: None,
        offers: None,
        crosses: Vec::new(),
        serves: Vec::new(),
        freedoms: None,
        legs: Vec::new(),
        tilted: None,
        toward: None,
        all_round: false,
        in_steps: false,
        datum: false,
        held: false,
        figure: None,
        driven: false,
        angle: false,
        of_joint: false,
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
        // a freedom's legs repeat `:about` and `:along` (cad-core-101);
        // anything else said twice of a freedom is refused below
        if seen.contains(key) && !(verb == "define" && matches!(key.as_str(), "about" | "along")) {
            return Err(format!("`:{key}` is given twice"));
        }
        seen.push(key.clone());
        let value_at = toks.get(k.saturating_add(1)).copied();
        let value = value_at.map(|v| &v.kind);
        k = k.saturating_add(2);
        match (param.ty, value) {
            // a named value said or not, with nothing after it
            // the flags: `:released` (`:handed` withdrawn, owner 2026-12-02)
            // and `:inside` (owner, 2026-12-16; cad-core-097)
            (Ty::Flag, _) => {
                match key.as_str() {
                    "inside" => d.inside = true,
                    // the layout's starting part (cad-core-108)
                    "datum" => d.datum = true,
                    // of a freedom (cad-core-100; the owner, 20:23)
                    "held" => d.held = true,
                    "driven" => d.driven = true,
                    "all-round" => d.all_round = true,
                    "in-steps" => d.in_steps = true,
                    _ => d.released = true,
                }
                k = k.saturating_sub(1);
            }
            // how many freedoms a joint leaves, 0 to 6 or `?` (cad-core-100)
            (Ty::Freedoms, value) => {
                let refusal = format!(
                    "`:{key}` is how many freedoms the joint leaves, 0 to 6, or `?` where not decided: `:{key} 1`"
                );
                let Some((TokenKind::BareNumber, at)) = value.zip(value_at) else {
                    return Err(refusal);
                };
                bare.push(at.loc);
                let written = as_written(lines, at);
                if written == "?" {
                    d.freedoms = Some(None);
                } else {
                    let Some(count) = written.parse::<f64>().ok().and_then(FreedomCount::parse)
                    else {
                        return Err(refusal);
                    };
                    d.freedoms = Some(Some(count));
                }
            }
            // a figure that is a length or an angle (cad-core-100): a
            // limit's bound, a freedom's setting (`:at`)
            (Ty::Figure, Some(TokenKind::BareNumber))
                if value_at.is_some_and(|v| as_written(lines, v) == "?") =>
            {
                if let Some(v) = value_at {
                    bare.push(v.loc);
                }
                if key == "at" {
                    d.figure = Some(None);
                } else {
                    bound(&mut d, key)?;
                }
            }
            (Ty::Figure, Some(TokenKind::Literal(l)))
                if matches!(l.ty(), Ty::Length | Ty::Angle) =>
            {
                d.angle = l.ty() == Ty::Angle;
                if key == "at" {
                    d.figure = Some(l.value);
                } else {
                    bound(&mut d, key)?;
                    if let Some((b, _)) = d.bound {
                        d.bound = Some((b, l.value));
                    }
                }
            }
            (Ty::Figure, Some(TokenKind::Literal(l))) if key != "at" => {
                return Err(format!(
                    "`:{key}` is a length, a figure in mm (`2550 mm`), not {}",
                    unit_of(*l)
                ));
            }
            (Ty::Figure, _) => {
                return Err(format!(
                    "`:{key}` is a figure with its unit, a length or an angle (`2550 mm`, `30 deg`)"
                ));
            }
            // the angle a direction leans (cad-core-100), any angle, not a
            // quarter-turn
            (Ty::Angle, Some(TokenKind::Literal(l)))
                if key == "tilted" && l.ty() == Ty::Angle && l.value.is_some() =>
            {
                d.tilted = l.value;
            }
            (Ty::Angle, _) if key == "tilted" => {
                return Err(format!(
                    "`:{key}` is the angle the direction leans, a figure in deg (`45 deg`)"
                ));
            }
            (Ty::Extent, Some(TokenKind::Word(n))) if key == "toward" => {
                let Some(axis) = EXTENTS.iter().find(|(e, _)| e == n).map(|(_, a)| *a) else {
                    return Err(format!(
                        "`:{key}` names another extent of the part: length, width or height"
                    ));
                };
                d.toward = Some(axis);
            }
            // a path is gone: several legs on the one freedom
            // (cad-core-101; the owner, 20:35: "'path' - too woolly")
            (Ty::Extent, Some(TokenKind::Word(n))) if key == "along" && n == "path" => {
                return Err(
                    "`:along path` is gone: a movement with no single axis is several legs on the one freedom, each a direction and its distance (`:about length 90 deg :along height 275 mm`)"
                        .to_owned(),
                );
            }
            // an interface's axis, or a freedom's direction, in its part's
            // own length, width and height (ruled on cad-core-098;
            // cad-core-100), with its distance (cad-core-101)
            (Ty::Axis, Some(TokenKind::Word(n)))
                if verb == "define" && EXTENTS.iter().any(|(e, _)| e == n) =>
            {
                if d.about.is_none() {
                    d.about = Some(n.clone());
                }
                let axis = EXTENTS.iter().find(|(e, _)| e == n).map_or(0, |(_, a)| *a);
                let distance = leg_distance(toks, k, lines, bare, (true, n))?;
                if distance.is_some() {
                    k = k.saturating_add(1);
                }
                d.legs.push(Leg {
                    turn: true,
                    axis,
                    distance,
                });
            }
            // a path's two ends, states (cad-core-100)
            // a figure not known is `?`, with its unit or without
            // (cad-core-056-R2): a row's spacing, a limit's bound, a turn
            (Ty::Length | Ty::Angle, Some(TokenKind::BareNumber))
                if value_at.is_some_and(|v| as_written(lines, v) == "?") =>
            {
                if let Some(v) = value_at {
                    bare.push(v.loc);
                }
                match (param.ty, key.as_str()) {
                    (Ty::Angle, _) => d.turned = Some(None),
                    (_, "spaced") => d.spaced = Some(None),
                    (_, "by") => d.by = Some(None),
                    (_, _) => bound(&mut d, key)?,
                }
            }
            (Ty::Length, Some(TokenKind::Literal(l)))
                if key == "spaced" && l.ty() == Ty::Length =>
            {
                if l.value.is_some_and(|s| s <= 0.0) {
                    return Err(format!(
                        "`:{key}` is the spacing of the row, a figure in mm more than 0 (`3700 mm`)"
                    ));
                }
                d.spaced = Some(l.value);
            }
            (Ty::Angle, Some(TokenKind::Literal(l))) if l.ty() == Ty::Angle => {
                let Some(deg) = l.value else {
                    d.turned = Some(None);
                    continue;
                };
                let quarters = (deg / 90.0).round();
                if (deg - quarters * 90.0).abs() > 1e-9 {
                    return Err(format!(
                        "a box stays a box: `:{key}` is a quarter-turn, a multiple of 90 deg, and {deg} deg is not"
                    ));
                }
                d.turned = Some(Some(deg));
            }
            (Ty::Angle, _) => {
                return Err(format!(
                    "`:{key}` is a quarter-turn, a figure in deg (`90 deg`)"
                ));
            }
            (Ty::Extent, Some(TokenKind::Word(n))) => {
                let Some(axis) = EXTENTS.iter().find(|(e, _)| e == n).map(|(_, a)| *a) else {
                    return Err(format!(
                        "`:{key}` names a side of the box: length, width or height"
                    ));
                };
                if d.along.is_none() {
                    d.along = Some(axis);
                }
                // a freedom's slide, with its distance (cad-core-101)
                if verb == "define" && key == "along" {
                    let distance = leg_distance(toks, k, lines, bare, (false, n))?;
                    if distance.is_some() {
                        k = k.saturating_add(1);
                    }
                    d.legs.push(Leg {
                        turn: false,
                        axis,
                        distance,
                    });
                }
            }
            (Ty::Length, Some(TokenKind::Literal(l))) if key == "by" && l.ty() == Ty::Length => {
                if l.value.is_some_and(|b| b < 0.0) {
                    return Err(format!(
                        "`:{key}` is the least gap, a figure in mm of at least 0 (`50 mm`)"
                    ));
                }
                d.by = Some(l.value);
            }
            (Ty::Length, Some(TokenKind::Literal(l))) if l.ty() == Ty::Length => {
                bound(&mut d, key)?;
                if let Some((b, _)) = d.bound {
                    d.bound = Some((b, l.value));
                }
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
            // a domain stands in the product's place (cad-core-079)
            (Ty::NounKind, Some(TokenKind::Word(n))) if n == "domain" => {
                d.product = true;
                d.domain = true;
            }
            (Ty::NounKind, Some(TokenKind::Word(n))) if Kind::parse(n).is_some() => {
                d.node = Kind::parse(n);
            }
            (Ty::Side, Some(TokenKind::Word(n))) if key == "from" => d.from = Some(n.clone()),
            (Ty::Side, Some(TokenKind::Word(n))) => d.to = Some(n.clone()),
            (Ty::State, Some(TokenKind::Word(n))) => d.when = Some(n.clone()),
            (Ty::Node, Some(TokenKind::Word(n))) if key == "carried-by" => {
                d.carried_by = Some(n.clone());
            }
            (Ty::Node, Some(TokenKind::Word(n))) if key == "clear-of" => {
                d.clear_of = Some(n.clone());
            }
            (Ty::Node, Some(TokenKind::Word(n))) if key == "locked-to" => {
                d.locked_to = Some(n.clone());
            }
            (Ty::Node, Some(TokenKind::Word(n))) if key == "bears-on" => {
                d.bears_on = Some(n.clone());
            }
            (Ty::Node, Some(TokenKind::Word(n))) => d.target = Some(n.clone()),
            (Ty::Face, Some(TokenKind::Word(n))) if Face::parse(n).is_some() => {
                if key == "on" {
                    d.on = Face::parse(n);
                } else {
                    d.from_face = Face::parse(n);
                }
            }
            (Ty::Connection, Some(TokenKind::Word(n))) => {
                let Some(p) = product else {
                    return Err(
                        "state the product first, once: `define proa :kind product`".to_owned()
                    );
                };
                if n.contains('.') || n.is_empty() {
                    return Err(format!(
                        "`:{key}` names the connection, one name: its path is the product then the name (`{p}.ama-clamp`)"
                    ));
                }
                d.name = Some(format!("{p}.{n}"));
            }
            // two lengths along the face, from its centre
            (Ty::Point2, _) => {
                let mut place: [Option<f64>; 2] = [None; 2];
                let mut at = k.saturating_sub(1);
                for v in &mut place {
                    match toks.get(at).copied().map(|tok| (&tok.kind, tok)) {
                        Some((TokenKind::Literal(l), _)) if l.ty() == Ty::Length => *v = l.value,
                        // a figure not known (cad-core-056-R2)
                        Some((TokenKind::BareNumber, tok)) if as_written(lines, tok) == "?" => {
                            bare.push(tok.loc);
                        }
                        Some(_) | None => {
                            return Err(format!(
                                "`:{key}` is a place on the face from its centre, two lengths along it: `:{key} 0 mm 425 mm`"
                            ));
                        }
                    }
                    at = at.saturating_add(1);
                }
                d.at = Some(place);
                k = at;
            }
            (Ty::Movement | Ty::Axis, Some(TokenKind::Word(n)))
                if param.ty.names().is_some_and(|ns| ns.contains(&n.as_str())) =>
            {
                if param.ty == Ty::Axis {
                    d.about = Some(n.clone());
                } else {
                    d.allows = Some(n.clone());
                }
            }
            (Ty::Text, Some(TokenKind::Text(what)))
                if key == "considered" && !what.trim().is_empty() =>
            {
                d.considered = Some(what.clone());
            }
            (Ty::Text, _) if key == "considered" => {
                return Err(format!(
                    "`:{key}` is what is undecided, in quotes: `connect proa.ama-clamp :considered \"a pin or a strap\"`"
                ));
            }
            (Ty::Text, Some(TokenKind::Text(what)))
                if key == "provides" && !what.trim().is_empty() =>
            {
                d.provides = Some(what.clone());
            }
            (Ty::Text, _) if key == "provides" => {
                return Err(format!(
                    "`:{key}` is the capability the module provides, in quotes: `define {}.rig :kind module :{key} \"drives the hull by wind\"`",
                    product.unwrap_or("proa")
                ));
            }
            (Ty::Text, value) if key == "rests-on" => {
                let Some(said) = (match value {
                    Some(TokenKind::Text(what)) => sections(what),
                    Some(_) | None => None,
                }) else {
                    return Err(format!(
                        "`:{key}` names sections of the product's V&S by number, in quotes: `:{key} \"2, 4.1\"`"
                    ));
                };
                d.rests_on = said;
            }
            (Ty::Text, Some(TokenKind::Text(what)))
                if key == "chosen" && !what.trim().is_empty() =>
            {
                d.chosen = Some(what.clone());
            }
            (Ty::Text, Some(TokenKind::Text(path)))
                if key == "vision-and-scope" && !path.trim().is_empty() =>
            {
                d.vision = Some(path.clone());
            }
            // the domain a design was made from (cad-core-079): a `.cad`
            // file, read as `:vision-and-scope` is, from the brief's file
            (Ty::Text, Some(TokenKind::Text(path))) if key == "domain" => {
                if let Some(why) = file_refusal(path, "domain") {
                    return Err(format!("`:{key}`: {why}"));
                }
                d.made_from = Some(path.clone());
            }
            (Ty::Text, _) if key == "domain" => {
                return Err(format!(
                    "`:{key}` is the path of the domain the design is made from, from the brief's file, in quotes: `define proa-39 :kind product :{key} \"../domains/proa_v1.cad\"`"
                ));
            }
            (Ty::Text, _) if key == "vision-and-scope" => {
                return Err(format!(
                    "`:{key}` is the path of the product's V&S from the brief's file, in quotes: `define proa :kind product :{key} \"../docs/proa-vs.md\"`"
                ));
            }
            (Ty::Text, _) if key == "chosen" => {
                return Err(format!(
                    "`:{key}` is what was chosen and why, in quotes: `:{key} \"1100 across, from the width budget\"`"
                ));
            }
            (Ty::Text, Some(TokenKind::Text(what))) if key == "says" && !what.trim().is_empty() => {
                d.says = Some(what.clone());
            }
            (Ty::Text, _) if key == "says" => {
                return Err(format!(
                    "`:{key}` is what is required, in quotes: `:{key} \"the bottom takes the ground\"`"
                ));
            }
            (Ty::Referee, Some(TokenKind::Word(n))) => {
                let Some(referee) = param
                    .ty
                    .names()
                    .and_then(|ns| ns.iter().copied().find(|r| r == n))
                else {
                    return Err(format!("`:{key}` names a referee: loads, trials"));
                };
                d.needs = Some(referee);
            }
            (Ty::Text, Some(TokenKind::Text(why))) if !why.trim().is_empty() => {
                d.because = Some(why.clone());
            }
            (Ty::Text, _) => {
                return Err(format!(
                    "`:{key}` is the reason, in quotes: `{}`",
                    entry.example
                ));
            }
            // `:off 2`: the key names the unit, as `2 off` does
            (Ty::Count, Some(value)) => {
                let n = match (value, value_at) {
                    // how many not known (cad-core-056-R2)
                    (TokenKind::Literal(l), _) if l.unit == Unit::Off && l.value.is_none() => {
                        d.off = Some(None);
                        continue;
                    }
                    (TokenKind::BareNumber, Some(at)) if as_written(lines, at) == "?" => {
                        bare.push(at.loc);
                        d.off = Some(None);
                        continue;
                    }
                    (TokenKind::Literal(l), _) if l.unit == Unit::Off => l.value,
                    (TokenKind::BareNumber, Some(at)) => {
                        let n = as_written(lines, at).parse::<f64>().ok();
                        if n.is_some() {
                            bare.push(at.loc);
                        }
                        n
                    }
                    (_, _) => None,
                };
                let Some(count) = n.and_then(Count::parse) else {
                    return Err(format!(
                        "`:{key}` is how many, a whole number of at least one: `:{key} 2`"
                    ));
                };
                d.off = Some(Some(count));
            }
            // three lengths, length width height, each in mm or `?` (Law 12)
            (Ty::Envelope, _) => {
                let mut sides = [None; 3];
                let mut at = k.saturating_sub(1);
                for side in &mut sides {
                    *side = match toks.get(at).copied().map(|v| (&v.kind, v)) {
                        Some((TokenKind::Literal(l), _)) if l.ty() == Ty::Length => l.value,
                        Some((TokenKind::BareNumber, v)) if as_written(lines, v) == "?" => {
                            bare.push(v.loc);
                            None
                        }
                        Some(_) | None => {
                            return Err(format!(
                                "`:{key}` is three lengths, along, across and up, each a figure in mm or `?`: `:{key} 8000 mm 4100 mm ?`"
                            ));
                        }
                    };
                    at = at.saturating_add(1);
                }
                d.envelope = Some(sides);
                k = at;
            }
            // a brief's kinds are the board's, the seven passed among them
            // (cad-core-100; the owner, 20:11): a drawn interface's are
            // fewer, `expose`'s own
            (Ty::InterfaceKind, Some(TokenKind::Word(n))) => {
                let Some(kind) = InterfaceKind::parse(n) else {
                    let all: Vec<&str> = param
                        .ty
                        .names()
                        .unwrap_or_default()
                        .iter()
                        .chain(PASSED.iter())
                        .copied()
                        .collect();
                    return Err(format!(
                        "`:{key}` names an interface-kind: {}",
                        all.join(", ")
                    ));
                };
                d.offers = Some(kind.name());
            }
            // what crosses: any names, as many as follow on the line, the
            // domain's to say (ruled on cad-core-078, answer 9; cad-core-079)
            // the joints a means serves, by path (cad-core-109)
            (Ty::Names, _) if key == "serves" => {
                let mut at = k.saturating_sub(1);
                while let Some(TokenKind::Word(n)) = toks.get(at).map(|tok| &tok.kind) {
                    if d.serves.contains(n) {
                        return Err(format!("`{n}` is said twice in `:{key}`"));
                    }
                    d.serves.push(n.clone());
                    at = at.saturating_add(1);
                }
                if d.serves.is_empty() {
                    return Err(format!(
                        "`:{key}` names the joints it serves, by their paths, one or more: `:{key} proa.beam-fold`"
                    ));
                }
                k = at;
            }
            (Ty::Names, _) if key == "crosses" => {
                let mut at = k.saturating_sub(1);
                while let Some(TokenKind::Word(n)) = toks.get(at).map(|tok| &tok.kind) {
                    if d.crosses.contains(n) {
                        return Err(format!("`{n}` is said twice in `:{key}`"));
                    }
                    d.crosses.push(n.clone());
                    at = at.saturating_add(1);
                }
                if d.crosses.is_empty() {
                    return Err(format!(
                        "`:{key}` names what crosses it, one name or more: `:{key} load power`"
                    ));
                }
                k = at;
            }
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
    if let Some(p) = entry
        .signature
        .named
        .iter()
        .find(|p| !seen.contains(&p.label))
    {
        return Err(format!(
            "`{verb}` names `:{}`: `{}`",
            p.label, entry.example
        ));
    }
    if d.made_from.is_some() && (!d.product || d.domain) {
        return Err(if d.domain {
            "a domain is made from nothing: `:domain` names the domain a design is made from, said on the design's product line".to_owned()
        } else {
            format!(
                "`:domain` names the domain the design is made from, said on the product (`define {} :kind product :domain \"…\"`)",
                product.unwrap_or("proa")
            )
        });
    }
    if d.vision.is_some() && !d.product {
        return Err(format!(
            "`:vision-and-scope` names the product's V&S, said on the product (`define {} :kind product :vision-and-scope \"…\"`)",
            product.unwrap_or("proa")
        ));
    }
    let unknown = |what: &str| format!("`{}` is no path of this brief: {what}", d.subject);
    let named = |p: &str| {
        format!(
            "the product's `{p}.{ENVELOPE}.length`, `.width` or `.height`, or a measure `define` names under `{p}`"
        )
    };
    let first = "state the product first, once: `define proa :kind product`";
    if verb == "define" && d.node != Some(Kind::Freedom) {
        // a freedom's legs (cad-core-101): one direction, and no distance,
        // on what is no freedom
        if let Some(leg) = d.legs.iter().find(|l| l.distance.is_some()) {
            return Err(format!(
                "a distance on `:{}` is a freedom's: say it on `define <joint>.<name> :kind freedom`",
                if leg.turn { "about" } else { "along" }
            ));
        }
        for (key, turn) in [("about", true), ("along", false)] {
            if d.legs.iter().filter(|l| l.turn == turn).count() > 1 {
                return Err(format!("`:{key}` is given twice"));
            }
        }
        for (key, said) in [("all-round", d.all_round), ("in-steps", d.in_steps)] {
            if said {
                return Err(format!(
                    "`:{key}` is said on `define` only of a freedom (`define {}.<joint>.<name> :kind freedom`)",
                    product.unwrap_or("proa")
                ));
            }
        }
        if (d.tilted.is_some() || d.toward.is_some()) && d.node != Some(Kind::Interface) {
            return Err(
                "`:tilted` and `:toward` are said on `define` only of a freedom or an interface"
                    .to_owned(),
            );
        }
    }
    if verb == "define"
        && !matches!(d.node, Some(Kind::Interface | Kind::Freedom))
        && let Some(key) = interface_said(&d)
    {
        return Err(format!(
            "`:{key}` is said on `define` only of an interface (`define {}.hull.seat :kind interface :offers face :on top`)",
            product.unwrap_or("proa")
        ));
    }
    // the joints a means serves (cad-core-109; rulings on cad-core-102
    // and its R2): on an interface's define, or on the line that makes a
    // connection that is not itself a joint; each a joint declared above
    if !d.serves.is_empty() {
        let interface = verb == "define" && d.node == Some(Kind::Interface);
        let making = verb == "connect" && d.target.is_some() && d.name.is_some();
        if !interface && !making {
            return Err(
                "`:serves` is said on an interface's `define` or on the line that makes a connection that is a means: the joints it serves, by their paths"
                    .to_owned(),
            );
        }
        if making && d.freedoms.is_some() {
            return Err(
                "a joint is intent, and no one's means: `:serves` is said on a means".to_owned(),
            );
        }
        for j in &d.serves {
            let joint = before
                .iter()
                .any(|b| b.verb == "connect" && b.name.as_ref() == Some(j) && b.freedoms.is_some());
            if !joint {
                return Err(format!(
                    "`:serves` names the joints it serves, each declared above it: `{j}` is no joint"
                ));
            }
        }
    }
    // the layout's starting part (cad-core-108; rulings on cad-core-105):
    // a part's, one in a design
    if d.datum {
        if verb != "define" || d.node != Some(Kind::Part) {
            return Err(
                "`:datum` is said on a part's `define`: the part the layout starts from".to_owned(),
            );
        }
        if let Some(stated) = before.iter().find(|b| b.datum) {
            return Err(format!(
                "`{}`: the datum is `{}` already (line {}): a design starts from one part",
                d.subject, stated.subject, stated.line
            ));
        }
    }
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
            if d.off.is_some() || d.envelope.is_some() || d.row_said() {
                return Err(
                    "the product is stated by its name: no `:off` or `:envelope`".to_owned(),
                );
            }
            if d.provides.is_some() {
                return Err(provides_refusal(
                    &d.subject,
                    &d.subject,
                    "the product: its intent is its V&S",
                ));
            }
            // a design made from a domain rests on its own part of the
            // V&S, read as a module's (cad-core-080); a product with no
            // domain, and a domain, rest on nothing
            let own = d.made_from.is_some() && !d.domain;
            if (!d.rests_on.is_empty() && !own) || d.chosen.is_some() {
                return Err(
                    "the product rests on nothing: it is its V&S; its statements say what they rest on"
                        .to_owned(),
                );
            }
        }
        // a freedom of a joint (cad-core-100)
        "define" if d.node == Some(Kind::Freedom) => {
            product.ok_or_else(|| first.to_owned())?;
            freedom(&d, before)?;
        }
        "define" if d.node.is_some() => {
            let p = product.ok_or_else(|| first.to_owned())?;
            node(&d, p, before)?;
        }
        "define" => {
            let Some(p) = product else {
                return Err(first.to_owned());
            };
            if d.provides.is_some() {
                return Err(provides_refusal(p, &d.subject, "a measure"));
            }
            if d.off.is_some() || d.envelope.is_some() || d.row_said() {
                return Err(
                    "a measure has no `:off` or `:envelope`; a node has its `:kind` (`:kind part`)"
                        .to_owned(),
                );
            }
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
        "connect" => {
            product.ok_or_else(|| first.to_owned())?;
            connection(&d, before)?;
        }
        "prefer" | "choose" => {
            product.ok_or_else(|| first.to_owned())?;
            choice(&d, before)?;
        }
        "require" => {
            let p = product.ok_or_else(|| first.to_owned())?;
            requirement(&d, p, before)?;
            d.of_joint = freedom_at(&d.subject, before).is_some();
        }
        _ => {
            let Some(p) = product else {
                return Err(first.to_owned());
            };
            // a joint's movement (cad-core-100): a freedom's stop or a
            // path's ends, or a joint's own measure
            if let Some(of) = joint_subject(&d.subject, before) {
                joint_limit(&d, of)?;
                if let Some(w) = &d.when {
                    state_declared(w, before)?;
                }
                d.of_joint = true;
                return Ok(d);
            }
            if let Some((b, Some(_))) = d.bound
                && d.angle
            {
                let key = match b {
                    Bound::AtMost => "at-most",
                    Bound::AtLeast => "at-least",
                };
                return Err(format!(
                    "`:{key}` is a length, a figure in mm (`2550 mm`), not an angle"
                ));
            }
            if d.bound.is_none() {
                return Err("a limit has a bound: `:at-most` or `:at-least` a length".to_owned());
            }
            let root = d.subject.split('.').next().unwrap_or_default();
            if root != p {
                return Err(unknown(&named(p)));
            }
            let measured = extent_of(&d.subject).is_some()
                || before.iter().any(|b| {
                    b.verb == "define" && !b.product && b.node.is_none() && b.subject == d.subject
                });
            if !measured {
                return Err(unknown(&named(p)));
            }
            // a state declared above it, as `require`'s (rulings on
            // cad-core-066, point 5)
            if let Some(w) = &d.when {
                state_declared(w, before)?;
            }
        }
    }
    Ok(d)
}

/// A limit's bound by its key, its figure not yet read: one bound to a
/// limit.
fn bound(d: &mut Draft, key: &str) -> Result<(), String> {
    let b = if key == "at-most" {
        Bound::AtMost
    } else {
        Bound::AtLeast
    };
    if d.bound.is_some() {
        return Err(
            "a limit has one bound, `:at-most` or `:at-least`; a range is two limits".to_owned(),
        );
    }
    d.bound = Some((b, None));
    Ok(())
}

/// The kind of the node at `path` the brief defines above, the product's
/// own as `None` inside `Some`.
fn kind_at(path: &str, before: &[Draft]) -> Option<Option<Kind>> {
    before
        .iter()
        .find(|b| b.subject == path && (b.product || b.node.is_some()))
        .map(|b| b.node)
}

/// `:provides` said on what is not a module: `what` is what `s` is.
fn provides_refusal(p: &str, s: &str, what: &str) -> String {
    format!(
        "`:provides` is the capability a module provides, said on the module (`define {p}.rig :kind module :provides \"…\"`): `{s}` is {what}"
    )
}

/// A kind as a refusal names it.
fn kind_name(kind: Option<Kind>) -> &'static str {
    kind.map_or("the product", |k| match k {
        Kind::Module => "a module",
        Kind::Assembly => "an assembly",
        Kind::Part => "a part",
        Kind::Alternative => "an alternative",
        Kind::State => "a state",
        Kind::Interface => "an interface",
        Kind::Freedom => "a freedom",
    })
}

/// A node's `define` against the tree above it: a full path from the
/// product, defined once, under a parent defined above it that can hold it.
fn node(d: &Draft, p: &str, before: &[Draft]) -> Result<(), String> {
    let s = &d.subject;
    let Some(kind) = d.node else {
        return Ok(());
    };
    if d.provides.is_some() && kind != Kind::Module {
        return Err(provides_refusal(p, s, kind_name(Some(kind))));
    }
    if d.from.is_some() || d.to.is_some() {
        return Err(
            "a node is not measured: no `:from` or `:to` (a measure has no `:kind`)".to_owned(),
        );
    }
    let well_formed = s
        .strip_prefix(p)
        .and_then(|r| r.strip_prefix('.'))
        .is_some_and(|r| r.split('.').all(|seg| !seg.is_empty()));
    if !well_formed {
        return Err(format!(
            "`{s}` is no path of `{p}`: a node is named by its full path from the product (`{p}.main-hull`)"
        ));
    }
    if before.iter().any(|b| b.subject == *s) {
        return Err(format!("`{s}` is defined twice"));
    }
    if before.iter().any(|b| b.name.as_ref() == Some(s)) {
        return Err(format!(
            "`{s}` is named twice: a connection above it has the name"
        ));
    }
    let parent = s.rsplit_once('.').map_or("", |(above, _)| above);
    let Some(holder) = kind_at(parent, before) else {
        return Err(format!(
            "`{s}`: its parent `{parent}` is not defined above it"
        ));
    };
    match (kind, holder) {
        (_, Some(Kind::Interface)) => Err(format!(
            "an interface holds nothing: `{parent}` is an interface"
        )),
        (_, Some(Kind::State)) => Err(format!("a state holds nothing: `{parent}` is a state")),
        // an assembly's is public: what the rest of the design sees of it,
        // each alternative carrying it on a part of its own (cad-core-071);
        // a capability's is its public side, carried by a part inside it
        // (cad-core-093, answer 2)
        (Kind::Interface, Some(Kind::Part | Kind::Assembly | Kind::Module)) => Ok(()),
        (Kind::Interface, other) => Err(format!(
            "an interface is a part's, an assembly's or a capability's: `{parent}` is {}",
            kind_name(other)
        )),
        // a variation directly under the capability's module (the owner,
        // 2026-12-16: "beam.folding or beam.fixed"), or an alternative of an
        // assembly, beside it (cad-core-093, answer 3)
        (Kind::Alternative, Some(Kind::Assembly | Kind::Module)) => Ok(()),
        (Kind::Alternative, other) => Err(format!(
            "an alternative is a capability's or an assembly's: `{parent}` is {}",
            kind_name(other)
        )),
        // a variation's position (cad-core-091; receipt cad-core-090,
        // answer 2): a state under an alternative
        (Kind::State, None | Some(Kind::Alternative)) => position_named_above(s, before),
        (Kind::State, Some(other)) => Err(format!(
            "a state is the product's, one name under it (`{p}.folded`), or a variation's, one name under an alternative (`{p}.beam.folding.folded`), and `{parent}` is {}",
            kind_name(Some(other))
        )),
        (Kind::Module, None) => Ok(()),
        (Kind::Module, Some(_)) => Err(format!(
            "a module is the product's, one name under it (`{p}.rig`), and `{parent}` is not the product"
        )),
        (Kind::Assembly | Kind::Part, _) => Ok(()),
        // a freedom is read by `freedom`, under a joint (cad-core-100)
        (Kind::Freedom, _) => Err(format!(
            "a freedom is a joint's, defined under the connection that says `:freedoms`: `{parent}` is no connection"
        )),
    }?;
    if kind == Kind::Interface {
        if d.at.is_some() && d.on.is_none() {
            return Err(
                "`:at` is a place on the face `:on` names, on the interface's own part: write `:on` with it"
                    .to_owned(),
            );
        }
        // `:about x`, `y` or `z` is the axis of a movement allowed; in the
        // part's own length, width or height it is the interface's axis
        // (ruled on cad-core-098; cad-core-100)
        let extent = d
            .about
            .as_deref()
            .is_some_and(|a| EXTENTS.iter().any(|(e, _)| *e == a));
        if d.about.is_some() && !extent && d.allows.is_none() {
            return Err(
                "`:about` is the axis of the movement `:allows` names: `:allows turn :about z`"
                    .to_owned(),
            );
        }
        tilt_refusal(d)?;
    }
    if matches!(kind, Kind::Alternative | Kind::State | Kind::Module)
        && (d.off.is_some() || d.envelope.is_some() || d.row_said())
    {
        return Err(format!(
            "{} is not a box: no `:off` or `:envelope`",
            kind_name(Some(kind))
        ));
    }
    row_refusal(d)
}

/// The first of the slots said only of an interface (cad-core-070) that a
/// line says.
fn interface_said(d: &Draft) -> Option<&'static str> {
    [
        ("offers", d.offers.is_some()),
        ("on", d.on.is_some()),
        ("at", d.at.is_some()),
        ("allows", d.allows.is_some()),
        ("about", d.about.is_some()),
        ("crosses", !d.crosses.is_empty()),
    ]
    .into_iter()
    .find_map(|(key, said)| said.then_some(key))
}

/// A row's form (cad-core-049): `:spaced` with a part several off and the
/// side it is along; `:along` with `:spaced`.
fn row_refusal(d: &Draft) -> Result<(), String> {
    // how many off not known may be several (cad-core-056-R2)
    let several = match d.off {
        None => false,
        Some(None) => true,
        Some(Some(c)) => c.get() > 1,
    };
    if d.spaced.is_some() && !several {
        return Err("`:spaced` is the spacing of a part several off (`:off 2`)".to_owned());
    }
    // a spacing of `?` may leave its side unsaid
    if matches!(d.spaced, Some(Some(_))) && d.along.is_none() {
        return Err(
            "`:spaced` says the side it is along: `:along length`, `width` or `height`".to_owned(),
        );
    }
    if d.spaced.is_none() && d.along.is_some() {
        return Err(
            "`:along` goes with a row's spacing: `:off 2 :spaced 3700 mm :along length`".to_owned(),
        );
    }
    Ok(())
}

/// One row of the alternatives side by side: the state, the limit as
/// written, and each combination of alternatives taken with its verdict.
type Compared<'a> = (&'a str, &'a str, Vec<(&'a [String], FromBoxes)>);

/// A row as a node's line says it; `None` for a node one off.
fn row_of(d: &Draft) -> Option<Row> {
    let count = match d.off? {
        Some(c) if c.get() > 1 => Some(c.get()),
        Some(_) => return None,
        None => None,
    };
    let spacing = match (d.spaced, d.along) {
        (Some(Some(s)), Some(axis)) => Spacing::Said(s, axis),
        (Some(None), axis) => Spacing::Open(axis),
        (Some(Some(_)) | None, _) => Spacing::NotSaid,
    };
    Some(Row { count, spacing })
}

/// A part or assembly several off (cad-core-049): that many boxes, `:spaced`
/// apart along an axis of the brief's frame (0 x, 1 y, 2 z), or no spacing
/// said yet; how many `None` where written `?`, which may be several
/// (cad-core-056-R2).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    count: Option<u32>,
    spacing: Spacing,
}

/// A row's spacing: not said, written `?` (its side, where said), or a
/// figure in mm along an axis.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spacing {
    NotSaid,
    Open(Option<usize>),
    Said(f64, usize),
}

/// A `connect` against the tree above it. A line on a node joins it `:to`
/// another, two assemblies or parts defined above, not one, as a connection
/// named once (`:as`); a line on a connection's path says how that
/// connection holds in a state (`:when`, declared above). `:about` goes with
/// a movement; a landing's two faces face each other.
fn connection(d: &Draft, before: &[Draft]) -> Result<(), String> {
    let s = &d.subject;
    joint_refusal(d, before)?;
    if d.allows.is_some() && d.turned.is_some() {
        return Err(
            "a line says a movement or a turn, not both: `:about` is the axis of one".to_owned(),
        );
    }
    if d.turned.is_some() && d.about.is_none() {
        return Err("`:turned` says the axis it turns about, `:about x`, `y` or `z`".to_owned());
    }
    if d.about.is_some() && d.allows.is_none() && d.turned.is_none() {
        return Err(
            "`:about` is the axis of the movement `:allows` names, or of the turn `:turned` says"
                .to_owned(),
        );
    }
    if d.released
        && (d.allows.is_some()
            || d.turned.is_some()
            || d.inside
            || d.on.is_some()
            || d.from_face.is_some()
            || d.at.is_some())
    {
        return Err(
            "a released connection holds nothing in that state: no landing, movement or turn"
                .to_owned(),
        );
    }
    let making = before
        .iter()
        .find(|b| b.verb == "connect" && b.name.as_ref() == Some(s) && b.target.is_some());
    let click = is_interface(s, before)
        || d.target.as_deref().is_some_and(|t| is_interface(t, before))
        || making.is_some_and(|b| is_interface(&b.subject, before));
    // a carrier of a click says where on its own part the side sits, `:on`
    // and `:at`, as an interface does (cad-core-071)
    if click && (d.from_face.is_some() || (d.on.is_some() && d.carried_by.is_none())) {
        return Err(
            "each side says its own face: no `:on` or `:from` on a click (`define <part>.<side> :kind interface :on <face>`)"
                .to_owned(),
        );
    }
    if click && d.inside {
        return Err(
            "a click has no landing: each side says its own face, and nothing lands inside"
                .to_owned(),
        );
    }
    if d.inside {
        inside_refusal(d, making, before)?;
    }
    if !click {
        landing_refusal(d)?;
    }
    if let Some(w) = &d.when {
        state_declared(w, before)?;
    }
    // a click has no box of its own (answer 2 of cad-core-069)
    if click && d.envelope.is_some() {
        return Err(
            "a click has no box of its own: each side has its box (`:envelope` on its `define … :kind interface`)"
                .to_owned(),
        );
    }
    // a connection's envelope is public, said once, on the line that makes
    // it (cad-core-060)
    if d.envelope.is_some() && (d.target.is_none() || d.name.is_none()) {
        let made = before
            .iter()
            .find(|b| b.verb == "connect" && b.name.as_ref() == Some(s));
        let line = made.map_or_else(
            || "`connect <node> :to <node> :as <name> … :envelope l w h`".to_owned(),
            |b| {
                format!(
                    "`connect {} :to {} :as {} … :envelope l w h`",
                    b.subject,
                    b.target.as_deref().unwrap_or_default(),
                    s.rsplit('.').next().unwrap_or_default()
                )
            },
        );
        return Err(format!(
            "a connection's envelope is public, said once, on the line that makes it: {line}"
        ));
    }
    if d.considered.is_some() {
        return considered(d, before);
    }
    if let Some(part) = &d.carried_by {
        return carrier(d, part, before);
    }
    // a line written against a connection's name: it in another state
    if before
        .iter()
        .any(|b| b.verb == "connect" && b.name.as_ref() == Some(s))
    {
        if d.target.is_some() || d.name.is_some() {
            return Err(format!(
                "`{s}` is a connection: a line on it says how it holds in a state, or which part carries it, with no `:to` or `:as`"
            ));
        }
        let carried = before
            .iter()
            .any(|b| b.carried_by.is_some() && b.subject == *s);
        if carried && lands_or_turns(d) {
            return Err(private(s));
        }
        let Some(w) = &d.when else {
            if !position_only(d) {
                return Err(format!(
                    "a line on the connection `{s}` says the state it holds in: `connect {s} :allows turn :about z :when folding`"
                ));
            }
            // its position, apart from its specification (cad-core-068):
            // said once in every state
            if click && d.at.is_some() {
                host_places_itself(making, before)?;
            }
            let made_lands = before.iter().any(|b| {
                b.verb == "connect"
                    && b.name.as_ref() == Some(s)
                    && b.when.is_none()
                    && (b.on.is_some() || b.from_face.is_some() || (click && b.at.is_some()))
            });
            if made_lands {
                return Err(format!(
                    "where `{s}` lands is said on the line that makes it: its position is said once, there or on a line of its own"
                ));
            }
            if before.iter().any(|b| {
                b.verb == "connect" && b.subject == *s && b.when.is_none() && position_only(b)
            }) {
                return Err(format!("`{s}`'s position in every state is said once"));
            }
            return Ok(());
        };
        if click && d.at.is_some() {
            host_places_itself(making, before)?;
        }
        let twice = before.iter().any(|b| {
            b.verb == "connect"
                && b.when.as_ref() == Some(w)
                && (b.subject == *s || b.name.as_ref() == Some(s))
        });
        if twice {
            return Err(format!("`{s}` is said twice when {w}"));
        }
        return Ok(());
    }
    if d.released {
        let name = d.name.as_deref().unwrap_or("<name>");
        return Err(format!(
            "a connection is released in a state, on a line on its path: `connect {name} :released :when <state>`"
        ));
    }
    let Some(to) = &d.target else {
        return Err(match kind_at(s, before) {
            None => format!(
                "`{s}` is not defined above it: `connect` joins two nodes the brief defines, or says how a connection named above it holds"
            ),
            Some(_) => format!(
                "`connect` joins `{s}` to another node, `:to <node>`, as a named connection: `connect {s} :to <node> :as <name>`"
            ),
        });
    };
    if click {
        return clicked(d, s, to, before);
    }
    for end in [s, to] {
        match kind_at(end, before) {
            None => {
                return Err(format!(
                    "`{end}` is not defined above it: `connect` joins two nodes the brief defines"
                ));
            }
            // a capability's joint, written once on it (cad-core-093, answer 2)
            Some(Some(Kind::Assembly | Kind::Part | Kind::Module)) => {}
            Some(other) => {
                return Err(format!(
                    "`connect` joins an assembly or a part, and `{end}` is {}",
                    kind_name(other)
                ));
            }
        }
    }
    if s == to {
        return Err(format!("`{to}` is not connected to itself"));
    }
    crosses(s, to, before)?;
    let Some(name) = &d.name else {
        return Err(format!(
            "`connect` names the connection it makes, `:as <name>` (the named connection is the interface): `connect {s} :to {to} :as <name>`"
        ));
    };
    if before
        .iter()
        .any(|b| b.subject == *name || b.name.as_ref() == Some(name))
    {
        return Err(format!(
            "`{name}` is named twice: a name is used once in a brief"
        ));
    }
    // two named connections between one pair are allowed: the name tells
    // them apart (ruling 3 on cad-core-048)
    let row = |path: &str| {
        before
            .iter()
            .find(|b| b.subject == path && b.node.is_some())
            .and_then(row_of)
    };
    if let (Some(a), Some(b)) = (row(s), row(to))
        && a != b
    {
        return Err(format!(
            "`{s}` and `{to}` are joined copy to copy: rows of the same count, spacing and side"
        ));
    }
    Ok(())
}

/// A connection made to a module joins it to what lies outside it: a
/// capability's public side is what crosses it (cad-core-055; cad-core-093,
/// answer 2). `a` and `b` are the two ends, or a click's two sides.
fn crosses(a: &str, b: &str, before: &[Draft]) -> Result<(), String> {
    for (end, other) in [(a, b), (b, a)] {
        let module = if is_interface(end, before) {
            parent_of(end)
        } else {
            end
        };
        if kind_at(module, before) == Some(Some(Kind::Module)) && under(other, module) {
            return Err(format!(
                "`connect` joins a capability to what lies outside it, and `{other}` lies inside `{module}`: a capability's public side is what crosses it"
            ));
        }
    }
    Ok(())
}

/// Whether the brief defines `path` above as an interface (cad-core-070).
fn is_interface(path: &str, before: &[Draft]) -> bool {
    kind_at(path, before) == Some(Some(Kind::Interface))
}

/// The line defining the interface at `path`, above.
fn interface_at<'a>(path: &str, before: &'a [Draft]) -> Option<&'a Draft> {
    before
        .iter()
        .find(|b| b.subject == path && b.node == Some(Kind::Interface))
}

/// A click's `:at`, on its line or its position line, where the host's
/// side fixes its own place on its part: said twice (answer 2 of
/// cad-core-069).
fn host_places_itself(made: Option<&Draft>, before: &[Draft]) -> Result<(), String> {
    let host = made.and_then(|b| b.target.as_deref()).unwrap_or_default();
    if interface_at(host, before).is_some_and(|x| x.at.is_some()) {
        return Err(format!(
            "`{host}` fixes its own place on its part (`:at`): the click says none"
        ));
    }
    Ok(())
}

/// The line that makes a click, `connect <interface> :to <interface> :as
/// <name>` (cad-core-070; answer 2 of cad-core-069): two interfaces defined
/// above, on two parts; named once; where the host's side fixes no place
/// of its own, the click's `:at` may say it; each side takes one other side
/// in any one state and arrangement, a second only in another state or
/// brought by another alternative of one assembly.
fn clicked(d: &Draft, s: &str, to: &str, before: &[Draft]) -> Result<(), String> {
    for end in [s, to] {
        match kind_at(end, before) {
            None => {
                return Err(format!(
                    "`{end}` is not defined above it: `connect` joins two nodes the brief defines"
                ));
            }
            Some(Some(Kind::Interface)) => {}
            Some(other) => {
                return Err(format!(
                    "`connect` joins a part to a part, or an interface to its other side: `{end}` is {} and the other an interface",
                    kind_name(other)
                ));
            }
        }
    }
    let part = parent_of(s);
    if part == parent_of(to) {
        return Err(format!("`{part}` is not connected to itself"));
    }
    crosses(s, to, before)?;
    let Some(name) = &d.name else {
        return Err(format!(
            "`connect` names the connection it makes, `:as <name>` (the named connection is the interface): `connect {s} :to {to} :as <name>`"
        ));
    };
    if before
        .iter()
        .any(|b| b.subject == *name || b.name.as_ref() == Some(name))
    {
        return Err(format!(
            "`{name}` is named twice: a name is used once in a brief"
        ));
    }
    if d.at.is_some() {
        host_places_itself(Some(d), before)?;
    }
    // one other side in any one state and arrangement
    for b in before
        .iter()
        .filter(|b| b.verb == "connect" && b.name.is_some() && is_interface(&b.subject, before))
    {
        let Some(bt) = b.target.as_deref() else {
            continue;
        };
        for (side, other) in [(s, to), (to, s)] {
            let theirs = if b.subject == side {
                bt
            } else if bt == side {
                b.subject.as_str()
            } else {
                continue;
            };
            let states_apart = matches!((&b.when, &d.when), (Some(x), Some(y)) if x != y);
            if states_apart || in_two_alternatives(theirs, other, before) {
                continue;
            }
            let when = b
                .when
                .as_ref()
                .map_or_else(|| "in every state".to_owned(), |w| format!("when {w}"));
            return Err(format!(
                "`{side}` takes one other side in a state and arrangement: `{theirs}` joins it {when} (`{}`); a second is said in another state (`:when`) or brought by another alternative",
                b.name.as_deref().unwrap_or_default()
            ));
        }
    }
    Ok(())
}

/// Whether `a` and `b` lie under two different alternatives of one
/// assembly: never in one arrangement together.
fn in_two_alternatives(a: &str, b: &str, before: &[Draft]) -> bool {
    let alternatives = |p: &str| -> Vec<&str> {
        before
            .iter()
            .filter(|x| x.node == Some(Kind::Alternative) && under(p, &x.subject))
            .map(|x| x.subject.as_str())
            .collect()
    };
    let (xs, ys) = (alternatives(a), alternatives(b));
    xs.iter()
        .any(|x| ys.iter().any(|y| x != y && parent_of(x) == parent_of(y)))
}

/// Whether a line on a connection's own path says where it lands and
/// nothing else: its position (cad-core-068). The line that makes it, a
/// carrier's line and a considered line are none.
fn position_only(d: &Draft) -> bool {
    d.target.is_none()
        && d.name.is_none()
        && d.carried_by.is_none()
        && d.considered.is_none()
        && (d.on.is_some() || d.from_face.is_some() || d.at.is_some())
        && d.allows.is_none()
        && d.about.is_none()
        && d.turned.is_none()
        && !d.released
        && d.envelope.is_none()
}

/// Whether a line says where a connection lands or how it stands.
fn lands_or_turns(d: &Draft) -> bool {
    d.on.is_some() || d.from_face.is_some() || d.at.is_some() || d.turned.is_some() || d.inside
}

/// The refusals of a landing inside (cad-core-096, B1 and B6; cad-core-097):
/// said with `:on`, the face it lies flush on within, never with `:from`
/// (that same face) or `:turned` (it stands as the part it lies in); never
/// on a carrier's line, which lands on its part's face from outside; and
/// only between two parts, for a connection to an assembly or a capability
/// is carried by a part inside it. `making` is the line that makes the
/// connection, where `d` is a line on its path.
fn inside_refusal(d: &Draft, making: Option<&Draft>, before: &[Draft]) -> Result<(), String> {
    if d.carried_by.is_some() {
        return Err(
            "a carrier's line says where the connection lands on the face of its part, outside it: no `:inside`"
                .to_owned(),
        );
    }
    if d.from_face.is_some() {
        return Err(
            "`:inside` lands the part within, its own face flush on the face `:on` names: no `:from`"
                .to_owned(),
        );
    }
    if d.turned.is_some() {
        return Err(
            "a part inside another stands as that part does: no `:turned` with `:inside`"
                .to_owned(),
        );
    }
    if d.on.is_none() {
        return Err("`:inside` says the face it lies flush on within, `:on <face>`".to_owned());
    }
    let ends = match (making, &d.target) {
        (Some(m), _) => m.target.as_deref().map(|t| [m.subject.as_str(), t]),
        (None, Some(t)) => Some([d.subject.as_str(), t.as_str()]),
        (None, None) => None,
    };
    for end in ends.into_iter().flatten() {
        if let Some(Some(kind @ (Kind::Assembly | Kind::Module))) = kind_at(end, before) {
            return Err(format!(
                "`:inside` lands a part inside a part's box, and `{end}` is {}: a connection to it is carried by a part inside it (`:carried-by`)",
                kind_name(Some(kind))
            ));
        }
    }
    Ok(())
}

/// The refusal of a landing or a turn on a carried connection's own line.
fn private(s: &str) -> String {
    format!(
        "where it lands and how it stands are said by each carrier, privately: `{s}`'s own lines say which two it joins, what it allows and whether it is released"
    )
}

/// A line saying a connection is still considered (cad-core-054-R1): on the
/// path of a connection named above it, in every state, once, and saying
/// nothing else.
fn considered(d: &Draft, before: &[Draft]) -> Result<(), String> {
    let s = &d.subject;
    if d.target.is_some() || d.name.is_some() {
        return Err(format!(
            "a connection is said considered on a line on its own path: `connect <name> :considered \"what is undecided\"`, not on `{s}`'s"
        ));
    }
    if d.when.is_some() {
        return Err(
            "a connection is considered in every state: no `:when` (it is undecided, not undecided in a state)"
                .to_owned(),
        );
    }
    if lands_or_turns(d)
        || d.allows.is_some()
        || d.about.is_some()
        || d.released
        || d.carried_by.is_some()
    {
        return Err(
            "a line that says a connection is considered says only what is undecided: its other lines say the rest"
                .to_owned(),
        );
    }
    if !before
        .iter()
        .any(|b| b.verb == "connect" && b.name.as_ref() == Some(s))
    {
        return Err(format!(
            "`{s}` is no connection named above it: `:considered` is said on a connection's path"
        ));
    }
    if before
        .iter()
        .any(|b| b.subject == *s && b.considered.is_some())
    {
        return Err(format!("`{s}` is said considered once"));
    }
    Ok(())
}

/// The end of a connection a carrier lies inside (0 or 1), an assembly or
/// a capability, and what holds the carrier there: the alternative directly
/// under that end that holds the part, or the end itself where no
/// alternative lies between them (cad-core-093, answer 2).
fn holder_of(part: &str, ends: [&str; 2], before: &[Draft]) -> Option<(usize, String)> {
    ends.iter()
        .enumerate()
        .filter(|(_, e)| {
            matches!(
                kind_at(e, before),
                Some(Some(Kind::Assembly | Kind::Module))
            )
        })
        .find_map(|(i, e)| {
            let rest = part.strip_prefix(*e)?.strip_prefix('.')?;
            let alt = format!("{e}.{}", rest.split('.').next()?);
            let holder = if kind_at(&alt, before) == Some(Some(Kind::Alternative)) && alt != part {
                alt
            } else {
                (*e).to_owned()
            };
            Some((i, holder))
        })
}

/// A line `:carried-by` a part, on a connection's path (cad-core-054-R1):
/// the connection named above it, made to an assembly; the part one of an
/// alternative of that assembly, defined above; the line says where it
/// lands and how it stands, not what it allows or that it is released (those
/// are public); one part of an alternative carries it, once in a state, and
/// at one end; its own lines say no landing and no turn.
fn carrier(d: &Draft, part: &str, before: &[Draft]) -> Result<(), String> {
    let s = &d.subject;
    let Some(made) = before
        .iter()
        .find(|b| b.verb == "connect" && b.name.as_ref() == Some(s))
    else {
        return Err(format!(
            "`:carried-by` is said on a connection's path, named above it, and `{s}` is none: `connect <name> :carried-by <part> :on <face> :from <face> :at x y`"
        ));
    };
    if d.target.is_some() || d.name.is_some() {
        return Err(format!(
            "`{s}` is a connection: a line on it says how it holds in a state, or which part carries it, with no `:to` or `:as`"
        ));
    }
    if d.allows.is_some() || d.released {
        return Err(
            "what a connection allows and whether it is released are public, said on its own lines; a carrier's line says where it lands and how it stands"
                .to_owned(),
        );
    }
    match kind_at(part, before) {
        None => {
            return Err(format!(
                "`{part}` is not defined above it: a connection is carried by a part of an alternative"
            ));
        }
        Some(Some(Kind::Assembly | Kind::Part)) => {}
        Some(other) => {
            return Err(format!(
                "a connection is carried by a part or an assembly, and `{part}` is {}",
                kind_name(other)
            ));
        }
    }
    // a click's ends are its sides' parts or assemblies (cad-core-071)
    let end = |p: &'_ str| -> String {
        if is_interface(p, before) {
            parent_of(p).to_owned()
        } else {
            p.to_owned()
        }
    };
    let (e0, e1) = (
        end(&made.subject),
        end(made.target.as_deref().unwrap_or_default()),
    );
    let ends = [e0.as_str(), e1.as_str()];
    let Some((at, holder)) = holder_of(part, ends, before) else {
        return Err(format!(
            "`{part}` lies inside neither end of `{s}` that is an assembly or a capability: a connection is carried by a part inside the assembly or capability it is made to"
        ));
    };
    let own = before
        .iter()
        .filter(|b| b.verb == "connect" && b.carried_by.is_none())
        .filter(|b| b.name.as_ref() == Some(s) || b.subject == *s);
    if own.into_iter().any(lands_or_turns) {
        return Err(private(s));
    }
    // a click may be carried at both ends, each side by a part inside its
    // end; a plain connection's landing is one line (rulings on
    // cad-core-093, open question 1)
    let click = is_interface(&made.subject, before);
    let alternative = |h: &str| kind_at(h, before) == Some(Some(Kind::Alternative));
    for b in before
        .iter()
        .filter(|b| b.verb == "connect" && b.subject == *s)
    {
        let Some(other) = &b.carried_by else {
            continue;
        };
        let Some((other_at, other_holder)) = holder_of(other, ends, before) else {
            continue;
        };
        if other_at != at {
            if click {
                continue;
            }
            return Err(format!(
                "`{s}` is carried at one end, and `{other}` carries it at the other"
            ));
        }
        // an end is carried once in an arrangement: two variations of it
        // are never taken together
        if other_holder != holder {
            if alternative(&holder) && alternative(&other_holder) {
                continue;
            }
            return Err(format!(
                "`{holder}` carries `{s}` on `{other}`: an end carries a connection on one part in an arrangement"
            ));
        }
        if other != part {
            return Err(if alternative(&holder) {
                format!(
                    "`{holder}` carries `{s}` on `{other}`: an alternative carries a connection on one part"
                )
            } else {
                format!(
                    "`{holder}` carries `{s}` on `{other}`: an end carries a connection on one part in an arrangement"
                )
            });
        }
        if b.when == d.when {
            return Err(match &d.when {
                Some(w) => format!("`{holder}` carries `{s}` once when {w}"),
                None => format!("`{holder}` carries `{s}` once in every state"),
            });
        }
    }
    Ok(())
}

/// A state's path under the root (`beam.beam.folding.folded`).
fn below_root(path: &str) -> &str {
    path.split_once('.').map_or(path, |(_, rest)| rest)
}

/// A path's last name (`folded`).
fn last_name(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or(path)
}

/// A state declared after a line above has named its last name with
/// `:when`, where another state already has that last name, would change
/// what that line names: refused (cad-core-091). Not where the one above is
/// the product's, which keeps its bare name (cad-core-092).
fn position_named_above(s: &str, before: &[Draft]) -> Result<(), String> {
    let last = last_name(s);
    let Some(other) = before
        .iter()
        .find(|b| b.node == Some(Kind::State) && last_name(&b.subject) == last)
    else {
        return Ok(());
    };
    if !below_root(&other.subject).contains('.') {
        return Ok(());
    }
    if before.iter().any(|b| b.when.as_deref() == Some(last)) {
        return Err(format!(
            "`{s}` shares its last name with `{}`, and a line above names it `:when {last}`: declare both before any line names either",
            other.subject
        ));
    }
    Ok(())
}

/// `:when <state>` against the states declared above it, the product's and
/// the variations' (cad-core-091): by its last name, refused where two
/// states share it, naming both, unless one is the product's, which keeps
/// its bare name (cad-core-092); then by its path under the root, which is
/// taken only there.
fn state_declared(w: &str, before: &[Draft]) -> Result<(), String> {
    let states: Vec<&str> = before
        .iter()
        .filter(|b| b.node == Some(Kind::State))
        .map(|b| b.subject.as_str())
        .collect();
    let sharing = |last: &str| -> Vec<&str> {
        states
            .iter()
            .copied()
            .filter(|s| last_name(s) == last)
            .collect()
    };
    if w.contains('.') {
        return match states.iter().find(|s| below_root(s) == w) {
            Some(s) if sharing(last_name(s)).len() > 1 => Ok(()),
            Some(s) => Err(format!(
                "`:when {w}`: no other state is `{last}`, so it is named by its last name (`:when {last}`)",
                last = last_name(s)
            )),
            None => Err(format!("`:when {w}` names no state declared above it")),
        };
    }
    match sharing(w).as_slice() {
        [_] => return Ok(()),
        all if all.iter().any(|s| below_root(s) == w) => return Ok(()),
        [a, b, ..] => {
            let path = [a, b]
                .into_iter()
                .map(|s| below_root(s))
                .find(|p| p.contains('.'))
                .unwrap_or(w);
            return Err(format!(
                "`:when {w}` is the last name of two states, `{a}` and `{b}`: name the one meant by its path under the root (`:when {path}`)"
            ));
        }
        [] => {}
    }
    if let Some(alt) = before
        .iter()
        .find(|b| b.node == Some(Kind::Alternative) && last_name(&b.subject) == w)
    {
        return Err(format!(
            "`:when` takes a state, and `{w}` is an alternative (`{}`)",
            alt.subject
        ));
    }
    Err(format!("`:when {w}` names no state declared above it"))
}

/// A landing's faces: a box is not turned, so the face it comes from faces
/// the face it goes to; a place is on a face named.
fn landing_refusal(d: &Draft) -> Result<(), String> {
    match (d.on, d.from_face) {
        (Some(on), Some(from)) if from != on.opposite() => Err(format!(
            "a box is not turned: the face it comes from faces the face it goes to, so `:on {}` takes `:from {}`, not `:from {}`",
            on.name(),
            on.opposite().name(),
            from.name()
        )),
        (None, None) if d.at.is_some() => Err(
            "`:at` is a place on the face `:on` names: write `:on` (or `:from`) with it".to_owned(),
        ),
        (_, _) => Ok(()),
    }
}

/// A `require` against the tree above it (cad-core-066): its subject the
/// product, or a node or connection defined above it, not a state; what it
/// needs to be judged, `:needs loads` or `trials` with what is required in
/// words (`:says`), or a condition, with or without `:says` beside it;
/// `:when` a state declared above it.
fn requirement(d: &Draft, p: &str, before: &[Draft]) -> Result<(), String> {
    let s = &d.subject;
    // of a freedom: held, set or carried (cad-core-100; the owner, 20:23)
    if let Some(f) = freedom_at(s, before) {
        return freedom_required(d, f, before);
    }
    if d.held || d.driven || d.figure.is_some() {
        let what = kind_at(s, before).map_or("a connection", kind_name);
        return Err(format!(
            "{what} is not held: hold a freedom of its joint (`require <joint>.<freedom> :held`)"
        ));
    }
    let connection = before.iter().any(|b| b.name.as_ref() == Some(s));
    match kind_at(s, before) {
        Some(Some(Kind::State)) => {
            return Err(format!(
                "`{s}` is a state: a state is said with `:when` (`require {p} … :when {}`)",
                s.rsplit('.').next().unwrap_or_default()
            ));
        }
        Some(_) => {}
        None if connection => {}
        None => {
            return Err(format!(
                "`{s}` is not defined above it: a requirement is on the product or a node or connection of it"
            ));
        }
    }
    if let Some(w) = &d.when {
        state_declared(w, before)?;
    }
    let conditions = d.conditions();
    if d.by.is_some() && d.clear_of.is_none() {
        return Err(
            "`:by` is the least gap `:clear-of` keeps: `:clear-of <path> :by 50 mm`".to_owned(),
        );
    }
    match (conditions.as_slice(), d.needs, &d.says) {
        ([_, _, ..], _, _) => Err(
            "a requirement states one condition, `:locked-to`, `:clear-of` or `:bears-on`: two are two requirements, a line each"
                .to_owned(),
        ),
        ([_], Some(_), _) => Err(
            "`:needs` is said of what cannot be judged yet, and a condition is judged: a requirement says one or the other"
                .to_owned(),
        ),
        // `:says` beside a condition is the designer's own words, carried
        // on the line and not read into (rulings on cad-core-066, point 1)
        ([(key, other)], None, _) => condition_refusal(s, key, other, before),
        ([], Some(_), Some(_)) => Ok(()),
        ([], Some(_), None) => {
            Err("`:needs` goes with what is required, in words: `:says \"…\"`".to_owned())
        }
        ([], None, _) => Err(
            "a requirement says what is required: a condition judged from the boxes (`:locked-to`, `:clear-of`, `:bears-on`), or what it needs to be judged (`:needs loads` or `:needs trials`, with `:says \"…\"`)"
                .to_owned(),
        ),
    }
}

/// The freedom defined at `path` above, its line (cad-core-100).
fn freedom_at<'a>(path: &str, before: &'a [Draft]) -> Option<&'a Draft> {
    before
        .iter()
        .find(|b| b.node == Some(Kind::Freedom) && b.subject == path)
}

/// The line that makes the joint named `name`: a connection that says
/// `:freedoms` (cad-core-100).
fn joint_at<'a>(name: &str, before: &'a [Draft]) -> Option<&'a Draft> {
    before.iter().find(|b| {
        b.verb == "connect"
            && b.target.is_some()
            && b.freedoms.is_some()
            && b.name.as_deref() == Some(name)
    })
}

/// What a limit on a joint's movement bounds (cad-core-100).
enum JointSubject<'a> {
    /// A freedom, its line.
    Freedom(&'a Draft),
    /// One of the joint's two measures, `distance` or `angle`.
    Measure(&'a str),
}

/// A limit's subject where it is a joint's: a freedom, or `<joint>.distance`
/// or `<joint>.angle`.
fn joint_subject<'a>(path: &'a str, before: &'a [Draft]) -> Option<JointSubject<'a>> {
    if let Some(f) = freedom_at(path, before) {
        return Some(JointSubject::Freedom(f));
    }
    let (joint, measure) = path.rsplit_once('.')?;
    (matches!(measure, "distance" | "angle") && joint_at(joint, before).is_some())
        .then_some(JointSubject::Measure(measure))
}

/// A limit on a joint's movement (cad-core-100; 099, answers 1 and 3): a
/// stop in the freedom's own unit, an angle about, a length along; a path's
/// two ends, states; the joint's distance a length, its angle an angle.
fn joint_limit(d: &Draft, of: JointSubject<'_>) -> Result<(), String> {
    let s = &d.subject;
    let figure = matches!(d.bound, Some((_, Some(_))));
    match of {
        JointSubject::Freedom(f) => {
            if d.bound.is_none() {
                return Err("a limit has a bound: `:at-most` or `:at-least`".to_owned());
            }
            if f.all_round {
                return Err(format!("`{s}` goes all round: it has no stop to limit"));
            }
            // travel from rest to one stop is the direction's distance
            // (cad-core-101; the owner, 20:35 to 20:39)
            if let Some(leg) = f.legs.iter().find(|l| l.distance.is_some()) {
                let far = leg.distance.flatten().map_or_else(
                    || "?".to_owned(),
                    |v| format!("{v} {}", if leg.turn { "deg" } else { "mm" }),
                );
                return Err(format!(
                    "`{s}` carries its distance, {far} from rest: a `limit` is for travel either side of rest, or a stop where no distance is said"
                ));
            }
            let turn = f.legs.first().is_some_and(|l| l.turn);
            if turn && figure && !d.angle {
                return Err(format!(
                    "`{s}` is a turn: its limit is an angle, not a length"
                ));
            }
            if !turn && d.angle {
                return Err(format!(
                    "`{s}` is a slide: its limit is a length, not an angle"
                ));
            }
        }
        JointSubject::Measure(m) => {
            if d.bound.is_none() {
                return Err("a limit has a bound: `:at-most` or `:at-least`".to_owned());
            }
            if m == "angle" && figure && !d.angle {
                return Err(format!("`{s}` is an angle: its limit is in deg"));
            }
            if m == "distance" && d.angle {
                return Err(format!("`{s}` is a distance: its limit is in mm"));
            }
        }
    }
    Ok(())
}

/// A requirement on a freedom (cad-core-100; the owner, 20:23): held in
/// place, where it stands, or driven; one line, set and held together.
fn freedom_required(d: &Draft, f: &Draft, before: &[Draft]) -> Result<(), String> {
    let s = &d.subject;
    if let Some((key, _)) = d.conditions().first() {
        return Err(format!(
            "a freedom is held, set or driven: `:{key}` is between parts"
        ));
    }
    if d.needs.is_some() {
        return Err(
            "a freedom is held, set or driven: `:needs` is said of a part or the product"
                .to_owned(),
        );
    }
    if d.driven {
        if d.when.is_some() {
            return Err("a freedom driven is driven in every state: no `:when`".to_owned());
        }
        if d.held || d.figure.is_some() {
            return Err(
                "a freedom driven is not held: the joint takes the movement and passes it on"
                    .to_owned(),
            );
        }
        return Ok(());
    }
    if !d.held && d.figure.is_none() {
        return Err(format!(
            "a requirement on a freedom says it is held (`require {s} :held`), where it stands (`:at`), or that it is driven, the joint taking it and passing it on (`:driven`)"
        ));
    }
    // several legs are said in the unit of the first (cad-core-101)
    if let Some(Some(_)) = d.figure {
        let turn = f.legs.first().is_some_and(|l| l.turn);
        let of = if f.legs.len() > 1 {
            format!("`{s}` is said in the unit of its first leg, a ")
        } else {
            format!("`{s}` is a ")
        };
        if turn && !d.angle {
            return Err(format!(
                "{of}turn: where it stands is an angle, not a length"
            ));
        }
        if !turn && d.angle {
            return Err(format!(
                "{of}slide: where it stands is a length, not an angle"
            ));
        }
    }
    if let Some(w) = &d.when {
        state_declared(w, before)?;
    }
    Ok(())
}

/// A freedom of a joint (cad-core-100; 099, answers 1 and 3): under the
/// connection that says `:freedoms`, by its own name, going about a
/// direction of the part the joint goes to, along one, or along a path.
fn freedom(d: &Draft, before: &[Draft]) -> Result<(), String> {
    let s = &d.subject;
    let (joint, name) = s.rsplit_once('.').unwrap_or(("", s));
    if before.iter().any(|b| b.subject == *s && b.node.is_some()) {
        return Err(format!("`{s}` is defined twice"));
    }
    let making = before
        .iter()
        .find(|b| b.verb == "connect" && b.target.is_some() && b.name.as_deref() == Some(joint));
    let Some(making) = making else {
        return Err(match kind_at(joint, before) {
            Some(k) => format!(
                "a freedom is a joint's, defined under the connection that says `:freedoms`: `{joint}` is {}",
                kind_name(k)
            ),
            None => format!(
                "`{s}`: its parent `{joint}` is no connection above it: a freedom is a joint's (`connect … :as <name> :freedoms 1`)"
            ),
        });
    };
    if making.freedoms.is_none() {
        return Err(format!(
            "`{joint}` says no freedoms: say how many it leaves (`:freedoms 1`)"
        ));
    }
    if let Some(other) = match name {
        "distance" => Some("angle"),
        "angle" => Some("distance"),
        _ => None,
    } {
        return Err(format!(
            "`{name}` is the joint's own measure, as `{other}` is: name the freedom otherwise"
        ));
    }
    if d.off.is_some()
        || d.spaced.is_some()
        || d.envelope.is_some()
        || d.offers.is_some()
        || d.on.is_some()
        || d.at.is_some()
        || d.provides.is_some()
        || d.allows.is_some()
        || !d.crosses.is_empty()
        || d.from.is_some()
        || d.to.is_some()
    {
        return Err(
            "a freedom is one of the joint's: no `:off`, `:spaced`, `:envelope`, `:offers`, `:on` or `:at`"
                .to_owned(),
        );
    }
    // a direction in the part's own words, each leg with its distance
    // (cad-core-101; the owner, 20:35 to 20:39)
    if d.about
        .as_deref()
        .is_some_and(|a| !EXTENTS.iter().any(|(e, _)| *e == a))
    {
        return Err(
            "a freedom's direction is the part's own, `length`, `width` or `height`: `:about height`"
                .to_owned(),
        );
    }
    let Some(first) = d.legs.first() else {
        return Err(
            "a freedom says how it goes: `:about` a direction (a turn) or `:along` one (a slide), with its distance where it has one (`:along height 5800 mm`)"
                .to_owned(),
        );
    };
    if d.legs.len() > 1 {
        if d.legs.iter().any(|l| l.distance.is_none()) {
            return Err(
                "a freedom of several legs gives each its distance, where the part ends from where it starts (`:about length 90 deg :along height 275 mm`): a leg with none is a freedom of its own"
                    .to_owned(),
            );
        }
        if d.all_round {
            return Err(
                "a freedom of several legs ends where its legs put it: no `:all-round`".to_owned(),
            );
        }
        if d.tilted.is_some() || d.toward.is_some() {
            return Err(
                "a freedom of several legs leans no leg: say a leaning leg by its components, or `:tilted` on a freedom of one leg"
                    .to_owned(),
            );
        }
        return Ok(());
    }
    if d.all_round && !first.turn {
        return Err("`:all-round` is a turn's: a slide has two ends".to_owned());
    }
    if d.all_round && first.distance.is_some() {
        return Err("`:all-round` goes all round: it has no distance".to_owned());
    }
    tilt_refusal(d)
}

/// `:tilted` with `:toward` (cad-core-100): the direction `:about` or
/// `:along` names leans by the angle toward another extent of the part.
fn tilt_refusal(d: &Draft) -> Result<(), String> {
    match (d.tilted, d.toward) {
        (None, None) => return Ok(()),
        (Some(_), None) => {
            return Err(
                "`:tilted` leans the direction toward another extent of the part: say it, `:toward length`"
                    .to_owned(),
            );
        }
        (None, Some(_)) => {
            return Err(
                "`:toward` goes with `:tilted`, the angle the direction leans by: `:tilted 45 deg :toward length`"
                    .to_owned(),
            );
        }
        (Some(_), Some(_)) => {}
    }
    let from = d
        .about
        .as_deref()
        .and_then(|a| EXTENTS.iter().find(|(e, _)| *e == a).map(|(_, x)| *x))
        .or(d.along);
    let Some(from) = from else {
        return Err(
            "`:tilted` leans the direction `:about` names, the part's `length`, `width` or `height`"
                .to_owned(),
        );
    };
    if Some(from) == d.toward {
        return Err("`:toward` names another extent than the one it leans from".to_owned());
    }
    Ok(())
}

/// `:freedoms` on `connect` (cad-core-100; 099, answer 3): on the line that
/// makes the connection, never with `:allows`, one joint to a pair.
fn joint_refusal(d: &Draft, before: &[Draft]) -> Result<(), String> {
    let s = &d.subject;
    let said_on_path = d.target.is_none() && joint_at(s, before).is_some();
    // a joint's place in a state is its freedoms' values there
    // (cad-core-101): where it rests is said once, for every state
    let lands =
        d.on.is_some() || d.from_face.is_some() || d.at.is_some() || d.turned.is_some() || d.inside;
    if said_on_path && lands && d.when.is_some() {
        return Err(format!(
            "a joint's place in a state comes from its freedoms' values there (`require {s}.<freedom> :at <figure> :when <state>`): where it rests is said once, for every state"
        ));
    }
    if said_on_path && d.allows.is_some() {
        return Err(
            "say it once: `:freedoms`, and a freedom under it (`define <joint>.<name> :kind freedom :about height`), not `:allows`"
                .to_owned(),
        );
    }
    if d.freedoms.is_none() {
        return Ok(());
    }
    let (Some(to), Some(name)) = (&d.target, &d.name) else {
        return Err(
            "`:freedoms` is said on the line that makes the connection: `connect <a> :to <b> :as <name> :freedoms 1`"
                .to_owned(),
        );
    };
    if d.allows.is_some() {
        return Err(
            "say it once: `:freedoms`, and a freedom under it (`define <joint>.<name> :kind freedom :about height`), not `:allows`"
                .to_owned(),
        );
    }
    let part = |p: &str| {
        if is_interface(p, before) {
            parent_of(p).to_owned()
        } else {
            p.to_owned()
        }
    };
    let pair = [part(s), part(to)];
    let other = before.iter().find(|b| {
        b.verb == "connect"
            && b.freedoms.is_some()
            && b.target.as_deref().is_some_and(|t| {
                let theirs = [part(&b.subject), part(t)];
                theirs == pair || theirs == [pair[1].clone(), pair[0].clone()]
            })
    });
    if let Some(b) = other {
        return Err(format!(
            "`{name}` joins the parts `{}` already joins as a joint: a pair has one joint; say its freedoms there",
            b.name.as_deref().unwrap_or_default()
        ));
    }
    Ok(())
}

/// The count of each joint, checked once the brief is read (cad-core-100;
/// 099, answer 5; `:carried` for "taken", the owner, 20:23, `:driven` since cad-core-109): more freedoms
/// defined under a joint, not carried, than it leaves is refused at the
/// first past the count; a freedom in steps says where each step stands.
fn counted(drafts: &[Draft]) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    for j in drafts
        .iter()
        .filter(|b| b.verb == "connect" && b.target.is_some())
    {
        let (Some(Some(n)), Some(name)) = (j.freedoms, &j.name) else {
            continue;
        };
        let carried = |f: &Draft| {
            drafts
                .iter()
                .any(|r| r.verb == "require" && r.driven && r.subject == f.subject)
        };
        let left: Vec<&Draft> = drafts
            .iter()
            .filter(|b| b.node == Some(Kind::Freedom) && parent_of(&b.subject) == name)
            .filter(|f| !carried(f))
            .collect();
        let Some(over) = left.get(n.get()) else {
            continue;
        };
        let names: Vec<String> = left
            .iter()
            .map(|f| format!("`{}`", last_name(&f.subject)))
            .collect();
        let why = if n.get() == 0 {
            format!(
                "`{name}` leaves no freedom: `{}` is one, not driven",
                last_name(&over.subject)
            )
        } else {
            format!(
                "`{name}` leaves {} {}, and {} are defined under it, not driven: {}; say one is driven (`require … :driven`) or say `:freedoms {}`",
                n.get(),
                if n.get() == 1 { "freedom" } else { "freedoms" },
                left.len(),
                names.join(", "),
                left.len()
            )
        };
        out.push((over.line, why));
    }
    for f in drafts
        .iter()
        .filter(|b| b.node == Some(Kind::Freedom) && b.in_steps)
    {
        let set = drafts
            .iter()
            .any(|r| r.verb == "require" && r.subject == f.subject && r.figure.is_some());
        if !set {
            out.push((
                f.line,
                format!(
                    "`{s}` goes in steps: say where each step stands, `require {s} :at <figure> :when <state>`",
                    s = f.subject
                ),
            ));
        }
    }
    out
}

/// A condition's two ends (cad-core-066): each a part or assembly (or an
/// alternative, what lies under it) defined above, not the same, neither
/// under the other.
fn condition_refusal(s: &str, key: &str, other: &str, before: &[Draft]) -> Result<(), String> {
    for end in [s, other] {
        match kind_at(end, before) {
            None => {
                return Err(format!(
                    "`{end}` is not defined above it: `:{key}` is between two parts or assemblies of the brief"
                ));
            }
            Some(Some(Kind::Part | Kind::Assembly | Kind::Alternative)) => {}
            Some(k) => {
                return Err(format!(
                    "`:{key}` is between two parts or assemblies, and `{end}` is {}",
                    kind_name(k)
                ));
            }
        }
    }
    if s == other {
        return Err(format!(
            "`{s}` is required of itself: `:{key}` names another node"
        ));
    }
    for (a, b) in [(s, other), (other, s)] {
        if under(a, b) {
            return Err(format!(
                "`{a}` lies under `{b}`: `:{key}` judges one box against another, not against what holds it"
            ));
        }
    }
    Ok(())
}

/// A `prefer` or `choose` against the tree above it: an alternative defined
/// above; one preferred and one chosen under an assembly.
fn choice(d: &Draft, before: &[Draft]) -> Result<(), String> {
    let s = &d.subject;
    match kind_at(s, before) {
        None => return Err(format!("`{s}` is not defined above it")),
        Some(Some(Kind::Alternative)) => {}
        Some(other) => {
            return Err(format!(
                "`{}` takes an alternative, and `{s}` is {}",
                d.verb,
                kind_name(other)
            ));
        }
    }
    let parent = s.rsplit_once('.').map_or("", |(above, _)| above);
    // worded by what the alternative is under (cad-core-093, answer 1)
    let capability = kind_at(parent, before) == Some(Some(Kind::Module));
    let (done, rule) = match (d.verb == "choose", capability) {
        (true, false) => ("chosen", "one alternative is chosen under an assembly"),
        (true, true) => ("chosen", "one variation is chosen under a capability"),
        (false, false) => ("preferred", "one working assumption under an assembly"),
        (false, true) => ("preferred", "one working assumption under a capability"),
    };
    if let Some(other) = before
        .iter()
        .find(|b| b.verb == d.verb && b.subject.rsplit_once('.').map(|(a, _)| a) == Some(parent))
    {
        return Err(format!(
            "`{parent}` has `{}` {done} already: {rule}",
            other.subject
        ));
    }
    Ok(())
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
