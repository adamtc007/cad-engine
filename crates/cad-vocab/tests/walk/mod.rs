//! The legal-move generator (V&S "Fuzzing is designed in", tier 2): from an
//! empty design it asks the board for the legal moves at the cursor, picks
//! one by seed, fills its operands with typed literals in sensible ranges
//! (lengths 1–200 mm, a cut smaller than the face it is drawn on, counts
//! 1–8, fresh names, units always), appends it and checks; a move the checker
//! refuses is taken back and the next tried. It stops at a depth or when
//! nothing is legal. Deterministic by seed.
//!
//! The board's `legal_moves` rules on every word that acts on the board
//! (cad-core-000 ruling 4): the feature layer's, the datums', the
//! interfaces', the drawing's; what it offers is what the walk tries, and the
//! checker asks the board the same verdict. The board also says which faces
//! each sweep has (a face word's verdict rests on the sweeps that have it): the
//! walk draws on those, sized from what it drew.
//!
//! One file, test support only (AGENTS rule 14: never in `api`): the
//! property tests include it, and so does `cad-engine/examples/generate.rs`.

#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: test code

use cad_board::api::core::{Moves, Order};
use cad_board::api::{
    assembly::{BoundingBox, CylinderSite, FIT_CLASSES, InterfaceGeometry, PartFacts, PlaneSite},
    board::{Verdict, Word},
    shape::FrameOrigin,
};
use cad_vocab::api::{
    check::{Offers, Parts, Report, check, check_assembly},
    lexicon::Lexicon,
};
use std::collections::BTreeMap;

/// A seeded generator (splitmix64): the same seed, the same programs.
#[derive(Clone, Debug)]
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A whole number in `lo..=hi` (`lo` where the range is empty).
    pub(crate) fn int(&mut self, lo: i64, hi: i64) -> i64 {
        if hi <= lo {
            lo
        } else {
            lo + (self.next() % ((hi - lo + 1) as u64)) as i64
        }
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }

    pub(crate) fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }

    pub(crate) fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    pub(crate) fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            let j = self.below(i + 1);
            xs.swap(i, j);
        }
    }
}

/// One move taken: the word it is named by and the lines it appended.
#[derive(Clone, Debug)]
pub(crate) struct Step {
    pub(crate) word: &'static str,
    pub(crate) text: String,
}

/// A generated program: its moves in order, the moves the checker refused on
/// the way (each with the code it gave), and why the walk stopped.
#[derive(Clone, Debug, Default)]
pub(crate) struct Walk {
    pub(crate) steps: Vec<Step>,
    pub(crate) refused: Vec<(&'static str, &'static str)>,
    pub(crate) nothing_legal: bool,
    /// Where it stopped with nothing legal: each board word the board
    /// refused there, with why (cad-asm-007 ruling 7's stopping cases).
    pub(crate) stopped: Vec<String>,
}

impl Walk {
    pub(crate) fn source(&self) -> String {
        self.prefix(self.steps.len())
    }

    /// The program as far as its first `k` moves.
    pub(crate) fn prefix(&self, k: usize) -> String {
        self.steps[..k].iter().map(|s| s.text.as_str()).collect()
    }
}

/// The base lexicon's words, all fifty, by name.
pub(crate) fn words(lexicon: &Lexicon) -> Vec<String> {
    lexicon
        .vocabulary(None)
        .into_iter()
        .map(|v| v.name)
        .collect()
}

/// The lexicon's words a program uses, by name.
pub(crate) fn used(source: &str, lexicon: &Lexicon) -> Vec<String> {
    let all = words(lexicon);
    let mut seen: Vec<String> = source
        .lines()
        .filter(|l| !l.trim_start().starts_with('\\'))
        .flat_map(str::split_whitespace)
        .filter(|t| all.iter().any(|w| w == t))
        .map(str::to_owned)
        .collect();
    seen.sort();
    seen.dedup();
    seen
}

/// A cut drawn on a face, in the face's own frame (from its lower-left).
#[derive(Clone, Copy, Debug)]
enum Cut {
    Circle {
        x: i64,
        y: i64,
        d: i64,
    },
    Rect {
        x: i64,
        y: i64,
        w: i64,
        h: i64,
    },
    /// Four holes of diameter `d` at the corners of `across` by `by`, the first at `x`, `y`.
    Bolts {
        x: i64,
        y: i64,
        across: i64,
        by: i64,
        d: i64,
    },
    /// One circle about the face's centre of mass, by `centre-of`.
    Centre {
        d: i64,
    },
}

/// A box in a face's frame: x0, y0, x1, y1.
type Area = (i64, i64, i64, i64);

fn apart(a: Area, b: Area, gap: i64) -> bool {
    a.2 + gap <= b.0 || b.2 + gap <= a.0 || a.3 + gap <= b.1 || b.3 + gap <= a.1
}

/// A face the walk may draw on: the feature it is of and the side it is,
/// its size in its own frame, how much material is behind it, the room
/// already taken on it, and where its frame's origin is in the part's (for
/// faces square to z, the top of a pad).
#[derive(Clone, Debug)]
struct Face {
    of: String,
    side: &'static str,
    w: i64,
    h: i64,
    depth: i64,
    margin: i64,
    used: Vec<Area>,
    /// For a face whose frame lies along x and y: its origin's x, y and its height.
    flat: Option<(i64, i64, i64)>,
    /// Whether the board states the face's frame from its lower-left corner
    /// (cad-core-007 ruling 2): only then is a sketch drawn on it.
    framed: bool,
}

impl Face {
    fn area(&self, c: Cut) -> Area {
        match c {
            Cut::Circle { x, y, d } => (x - d / 2 - 1, y - d / 2 - 1, x + d / 2 + 1, y + d / 2 + 1),
            Cut::Rect { x, y, w, h } => (x, y, x + w, y + h),
            Cut::Bolts {
                x,
                y,
                across,
                by,
                d,
            } => (
                x - d / 2 - 1,
                y - d / 2 - 1,
                x + across + d / 2 + 1,
                y + by + d / 2 + 1,
            ),
            Cut::Centre { d } => (
                self.w / 2 - d / 2 - 1,
                self.h / 2 - d / 2 - 1,
                self.w / 2 + d / 2 + 1,
                self.h / 2 + d / 2 + 1,
            ),
        }
    }

    /// Whether the area lies on the face inside its margin, clear of what is there.
    fn room(&self, a: Area) -> bool {
        a.0 >= self.margin
            && a.1 >= self.margin
            && a.2 <= self.w - self.margin
            && a.3 <= self.h - self.margin
            && self.used.iter().all(|u| apart(*u, a, 2))
    }
}

/// What a sketch waiting to be used was drawn as.
#[derive(Clone, Debug)]
enum Drawn {
    Outline { w: i64, d: i64 },
    On { face: usize, cut: Cut, xy: bool },
}

/// A cut made: its feature, the face it entered, the areas it took there
/// (one per copy once patterned), what it was drawn as, and whether it goes
/// through.
#[derive(Clone, Debug)]
struct Made {
    name: String,
    face: usize,
    areas: Vec<Area>,
    cut: Cut,
    through: bool,
    /// For a pattern, the cut it repeats; a pattern of a pattern is one too.
    pattern: bool,
}

/// The base pad: its name and its size.
#[derive(Clone, Debug)]
struct Base {
    name: String,
    w: i64,
    d: i64,
    h: i64,
}

/// A pad drawn: its name, across, deep, high, and its top's origin and height.
type PadDrawn = (String, i64, i64, i64, Option<(i64, i64, i64)>);

/// What the walk knows of the part it is drawing, beside the board.
#[derive(Clone, Debug, Default)]
struct Part {
    n: usize,
    base: Option<Base>,
    faces: Vec<Face>,
    free: Option<(String, Drawn)>,
    cuts: Vec<Made>,
    tip: Option<String>,
    /// The tip, if it is a cut (or a pattern of one) the walk may repeat.
    tip_cut: Option<usize>,
    axes: Vec<(String, i64, i64)>,
    /// Mid-planes: the name, and whether it is square to y (front and back).
    mids: Vec<(String, bool)>,
    planes: Vec<String>,
    exposed: Vec<String>,
    /// Interfaces offered, by name: kind and what the geometry is, for the
    /// part's facts in an assembly.
    offered: Vec<(String, Offer)>,
    filleted: bool,
    top_chamfered: bool,
    chamfered: Vec<usize>,
    sheet: Option<String>,
    /// Projection groups, each with the views it has.
    groups: Vec<(String, Vec<&'static str>)>,
    views: Vec<(String, &'static str)>,
    sections: Vec<String>,
    dims: usize,
    files: usize,
    /// Every sketch on the xy plane, and no dress-up: what lowers with no
    /// kernel, which a face's frame and an edge's name need.
    xy_only: bool,
    /// Each pad drawn: its name, its size (across, deep, high) and, for one
    /// whose frame lies along x and y, its top's origin and height.
    pads: Vec<PadDrawn>,
}

/// An interface the part offers, as the walk drew it.
#[derive(Clone, Copy, Debug)]
enum Offer {
    Top,
    Bottom,
    Bore { x: i64, y: i64, d: i64 },
    Bolts { cut: Cut },
}

impl Part {
    fn fresh(&mut self, stem: &str) -> String {
        self.n += 1;
        format!("{stem}{}", self.n)
    }
}

/// A move of the part walk, by the word it is named for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Sketch,
    Pad,
    Pocket,
    Pattern,
    Fillet,
    Chamfer,
    PlaneAt,
    MidPlane,
    AxisThrough,
    Expose,
    Sheet,
    Views,
    View,
    Section,
    Dimension,
    Export,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::Sketch => "sketch",
            Kind::Pad => "pad",
            Kind::Pocket => "pocket",
            Kind::Pattern => "pattern",
            Kind::Fillet => "fillet",
            Kind::Chamfer => "chamfer",
            Kind::PlaneAt => "plane-at",
            Kind::MidPlane => "mid-plane",
            Kind::AxisThrough => "axis-through",
            Kind::Expose => "expose",
            Kind::Sheet => "sheet",
            Kind::Views => "views",
            Kind::View => "view",
            Kind::Section => "section-view",
            Kind::Dimension => "dimension",
            Kind::Export => "export",
        }
    }

    /// How often the walk reaches for it, against the others offered: the
    /// feature layer most, a datum or a drawing now and then; a move the
    /// board cannot predict without the kernel (a dress-up, a boss: Law 14)
    /// seldom, so that most of a walk stays decided.
    fn weight(self, p: &Part) -> u64 {
        match self {
            Kind::Pocket => 8,
            Kind::Sketch => 6,
            Kind::Pattern => 4,
            Kind::Pad if p.base.is_none() => 6,
            Kind::Expose | Kind::Dimension => 2,
            Kind::Pad | Kind::Fillet | Kind::Chamfer => 1,
            Kind::PlaneAt
            | Kind::MidPlane
            | Kind::AxisThrough
            | Kind::Sheet
            | Kind::Views
            | Kind::View
            | Kind::Section
            | Kind::Export => 1,
        }
    }

    /// The walk's move for a board word, where it makes one.
    fn of(w: Word) -> Option<Kind> {
        Some(match w {
            Word::Sketch => Kind::Sketch,
            Word::Pad => Kind::Pad,
            Word::Pocket => Kind::Pocket,
            Word::Pattern => Kind::Pattern,
            Word::Fillet => Kind::Fillet,
            Word::Chamfer => Kind::Chamfer,
            Word::PlaneAt => Kind::PlaneAt,
            Word::MidPlane => Kind::MidPlane,
            Word::Expose => Kind::Expose,
            Word::Sheet => Kind::Sheet,
            Word::Views => Kind::Views,
            Word::SectionView => Kind::Section,
            Word::Dimension => Kind::Dimension,
            Word::Export => Kind::Export,
            Word::TopOf
            | Word::BottomOf
            | Word::SidesOf
            | Word::FrontOf
            | Word::BackOf
            | Word::LeftOf
            | Word::RightOf
            | Word::WallsOf
            | Word::Around
            | Word::EdgesOf
            | Word::Vertical
            | Word::Horizontal
            | Word::CentreOf
            | Word::Tbd
            | Word::Part
            | Word::Instance
            | Word::Place
            | Word::Interface
            | Word::Mate
            | Word::Ground
            | Word::Bom
            | Word::Assembly
            | Word::Balloon
            | Word::BomTable
            | Word::Revolve
            | Word::Groove
            | Word::FaceOf
            | Word::FacesOf
            | Word::Between
            | Word::Union
            | Word::Nearest
            | Word::Largest
            | Word::Smallest
            | Word::From
            | Word::FloorOf
            | Word::Import
            | Word::Cylinders
            | Word::Planes
            | Word::OfDiameter
            | Word::Adopt => return None,
        })
    }
}

/// The moves the board allows at the end of the program, as the walk's kinds.
fn offered(rep: &Report) -> Vec<Kind> {
    let b = rep.board();
    let end = b.cursors().last().unwrap_or_else(|| b.start());
    let mut ks: Vec<Kind> = Vec::new();
    for (w, _) in b.legal_moves(end) {
        if let Some(k) = Kind::of(w)
            && !ks.contains(&k)
        {
            ks.push(k);
        }
    }
    ks
}

/// The faces the board says each sweep has at the end of `rep`, by the
/// feature's name and the word that names the face.
fn faces_offered(rep: &Report) -> Vec<(String, &'static str)> {
    let b = rep.board();
    let end = b.cursors().last().unwrap_or_else(|| b.start());
    let mut faces = Vec::new();
    for (w, on) in b.legal_moves(end) {
        if !matches!(
            w,
            Word::TopOf
                | Word::BottomOf
                | Word::FrontOf
                | Word::BackOf
                | Word::LeftOf
                | Word::RightOf
        ) {
            continue;
        }
        for f in on {
            if let Some(name) = b.label(f) {
                faces.push((name.to_owned(), w.name()));
            }
        }
    }
    faces
}

/// The walk's words the board refuses at the end of `rep`, with why.
fn refused_by_the_board(rep: &Report) -> Vec<String> {
    let b = rep.board();
    let end = b.cursors().last().unwrap_or_else(|| b.start());
    b.moves(end)
        .into_iter()
        .filter_map(|(w, v)| match (Kind::of(w), v) {
            (Some(k), Verdict::Illegal(why)) => Some(format!("{} {why:?}", k.word())),
            (Some(_) | None, Verdict::Illegal(_) | Verdict::Legal { .. }) => None,
        })
        .collect()
}

impl Part {
    /// The faces the board says exist that the walk has not drawn on yet,
    /// each sized from the pad it is of: a pad's start face as its top, its
    /// back as its front, its left as its right (each face's frame along its
    /// longest edge, as the board makes it).
    fn take_faces(&mut self, offered: &[(String, &'static str)]) {
        for (of, side) in offered {
            if self.faces.iter().any(|f| f.of == *of && f.side == *side) {
                continue;
            }
            let Some((_, w, d, h, _)) = self.pads.iter().find(|p| p.0 == *of).cloned() else {
                continue;
            };
            let (fw, fh, depth) = match *side {
                "bottom-of" => (w, d, h),
                "front-of" | "back-of" => (w, h, d),
                "left-of" | "right-of" => (d, h, w),
                _ => continue,
            };
            let margin = if self.base.as_ref().is_some_and(|b| b.name == *of) {
                3
            } else {
                2
            };
            self.faces.push(Face {
                of: of.clone(),
                side,
                w: fw,
                h: fh,
                depth,
                margin,
                used: Vec::new(),
                flat: None,
                framed: false,
            });
        }
    }

    /// Each face the walk may draw on, framed as the board states it from
    /// source (cad-core-007 ruling 2): sized in the board's frame (along the
    /// face's longer edge, as the kernel's face will be), flat where that
    /// frame runs along x and y; a face the board cannot frame is not drawn
    /// on, being the kernel's to frame (`NeedsRehearsal`), never a move the
    /// kernel then refuses.
    fn frame_faces(&mut self, rep: &Report) {
        let b = rep.board();
        let end = b.cursors().last().unwrap_or_else(|| b.start());
        for f in &mut self.faces {
            let word = match f.side {
                "top-of" => Word::TopOf,
                "bottom-of" => Word::BottomOf,
                "front-of" => Word::FrontOf,
                "back-of" => Word::BackOf,
                "left-of" => Word::LeftOf,
                "right-of" => Word::RightOf,
                _ => {
                    f.framed = false;
                    continue;
                }
            };
            let stated = b
                .find(&f.of)
                .and_then(|id| b.sketch_frame(id, word, FrameOrigin::LowerLeft, end));
            let Some((frame, [w, h])) = stated else {
                f.framed = false;
                f.flat = None;
                continue;
            };
            let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9);
            let o = frame.origin();
            f.framed = true;
            f.w = w.round() as i64;
            f.h = h.round() as i64;
            f.flat =
                (near(frame.u(), [1.0, 0.0, 0.0]) && near(frame.v(), [0.0, 1.0, 0.0])).then(|| {
                    (
                        o[0].round() as i64,
                        o[1].round() as i64,
                        o[2].round() as i64,
                    )
                });
        }
    }
}

/// The kinds offered, in the order the walk tries them: drawn one by one
/// by weight, without putting back.
fn weighted(mut kinds: Vec<Kind>, p: &Part, rng: &mut Rng) -> Vec<Kind> {
    // a move of weight 0 comes last, in the order offered
    let mut order = Vec::new();
    let last: Vec<Kind> = kinds.iter().copied().filter(|k| k.weight(p) == 0).collect();
    kinds.retain(|k| k.weight(p) > 0);
    while !kinds.is_empty() {
        let total: u64 = kinds.iter().map(|k| k.weight(p)).sum();
        let mut at = rng.next() % total;
        let i = kinds
            .iter()
            .position(|k| {
                let w = k.weight(p);
                if at < w {
                    true
                } else {
                    at -= w;
                    false
                }
            })
            .unwrap_or(0);
        order.push(kinds.swap_remove(i));
    }
    order.extend(last);
    order
}

/// A part from an empty design, `depth` moves deep at most.
pub(crate) fn part(seed: u64, depth: usize, lexicon: &Lexicon) -> Walk {
    let mut rng = Rng::new(seed);
    walk_part(
        &mut rng,
        depth,
        lexicon,
        &mut Part::default(),
        Walk::default(),
    )
    .0
}

/// As `part`, every sketch drawn on the xy plane and no dress-up: a part
/// that lowers with no kernel (a sketch on a face needs the face's frame, a
/// fillet its edges' names, both the kernel's).
pub(crate) fn part_on_xy(seed: u64, depth: usize, lexicon: &Lexicon) -> Walk {
    let mut rng = Rng::new(seed);
    let mut p = Part {
        xy_only: true,
        ..Part::default()
    };
    walk_part(&mut rng, depth, lexicon, &mut p, Walk::default()).0
}

fn walk_part(
    rng: &mut Rng,
    depth: usize,
    lexicon: &Lexicon,
    state: &mut Part,
    mut walk: Walk,
) -> (Walk, Report) {
    let mut rep = check(&walk.source(), lexicon);
    while walk.steps.len() < depth {
        if !state.xy_only {
            state.take_faces(&faces_offered(&rep));
            state.frame_faces(&rep);
        }
        let mut kinds = offered(&rep);
        if state.xy_only {
            kinds.retain(|k| !matches!(k, Kind::Fillet | Kind::Chamfer));
        }
        let kinds = weighted(kinds, state, rng);
        let mut taken = false;
        for k in kinds {
            let mut next = state.clone();
            let Some(text) = propose(k, &mut next, rng) else {
                continue;
            };
            let src = format!("{}{text}", walk.source());
            let r = check(&src, lexicon);
            if let Some(p) = r.problems().iter().find(|p| p.is_error()) {
                walk.refused.push((k.word(), p.kind.code()));
                continue;
            }
            walk.steps.push(Step {
                word: k.word(),
                text,
            });
            *state = next;
            rep = r;
            taken = true;
            break;
        }
        if !taken {
            walk.nothing_legal = true;
            walk.stopped = refused_by_the_board(&rep);
            break;
        }
    }
    (walk, rep)
}

/// The phrase for a move of kind `k`, its operands filled, and the walk's
/// state as it would be after it; `None` where the part offers nothing it
/// could act on.
fn propose(k: Kind, p: &mut Part, rng: &mut Rng) -> Option<String> {
    match k {
        Kind::Sketch => sketch(p, rng),
        Kind::Pad => pad(p, rng),
        Kind::Pocket => pocket(p, rng),
        Kind::Pattern => pattern(p, rng),
        Kind::Fillet => fillet(p, rng),
        Kind::Chamfer => chamfer(p, rng),
        Kind::PlaneAt => plane_at(p, rng),
        Kind::MidPlane => mid_plane(p, rng),
        Kind::AxisThrough => axis_through(p, rng),
        Kind::Expose => expose(p, rng),
        Kind::Sheet => sheet(p, rng),
        Kind::Views => views(p, rng),
        Kind::View => view(p, rng),
        Kind::Section => section(p, rng),
        Kind::Dimension => dimension(p, rng),
        Kind::Export => export(p, rng),
    }
}

fn sketch(p: &mut Part, rng: &mut Rng) -> Option<String> {
    if p.free.is_some() {
        return None;
    }
    let name = p.fresh("sk");
    let Some(base) = p.base.clone() else {
        let (w, d) = (rng.int(40, 200), rng.int(30, 200));
        let corner = if rng.chance(50) {
            "origin".to_owned()
        } else {
            "0 mm 0 mm at".to_owned()
        };
        p.free = Some((name.clone(), Drawn::Outline { w, d }));
        return Some(format!(
            "xy sketch {name} :at 0 mm\n  {corner} {w} mm {d} mm rect\nend-sketch\n"
        ));
    };
    // a face to draw on, the flat ones (the tops of pads) most often; one
    // full, the next, through every face the board says the part has
    let flat: Vec<usize> = (0..p.faces.len())
        .filter(|i| p.faces[*i].flat.is_some() && p.faces[*i].framed)
        .collect();
    let mut order: Vec<usize> = if p.xy_only {
        vec![0]
    } else {
        let mut first = flat.clone();
        let mut rest: Vec<usize> = (0..p.faces.len()).filter(|i| !flat.contains(i)).collect();
        rng.shuffle(&mut first);
        rng.shuffle(&mut rest);
        if rng.chance(95) {
            first.extend(rest);
            first
        } else {
            rest.extend(first);
            rest
        }
    };
    order.truncate(p.faces.len());
    let mut found = None;
    for i in order {
        let face = p.faces[i].clone();
        // a face the board cannot frame takes only what needs no frame: a
        // circle at its centre, the kernel's to place (NeedsRehearsal)
        let cut = if face.framed || p.xy_only {
            place_cut(&face, &base, p, rng)
        } else {
            centre_cut(&face, rng)
        };
        if let Some(c) = cut {
            found = Some((i, face, c));
            break;
        }
    }
    let (i, face, cut) = found?;
    // on the base's top, now and then drawn on the xy plane at its height
    let xy = face.flat == Some((0, 0, base.h))
        && face.of == base.name
        && !matches!(cut, Cut::Centre { .. })
        && (p.xy_only || rng.chance(10));
    let mut s = if xy {
        format!("xy sketch {name} :at {} mm\n", base.h)
    } else if face.framed || p.xy_only {
        format!(
            "{} {} sketch {name} :from lower-left :at 0 mm\n",
            face.of, face.side
        )
    } else {
        format!("{} {} sketch {name} :at 0 mm\n", face.of, face.side)
    };
    match cut {
        Cut::Circle { x, y, d } => s.push_str(&format!("  {x} mm {y} mm at Ø{d} mm circle\n")),
        Cut::Rect { x, y, w, h } => {
            s.push_str(&format!("  {x} mm {y} mm at {w} mm {h} mm rect\n"));
        }
        Cut::Bolts {
            x,
            y,
            across,
            by,
            d,
        } => {
            for (dx, dy) in [(0, 0), (across, 0), (0, by), (across, by)] {
                s.push_str(&format!(
                    "  {} mm {} mm at Ø{d} mm circle\n",
                    x + dx,
                    y + dy
                ));
            }
        }
        Cut::Centre { d } => s.push_str(&format!(
            "  {} {} centre-of Ø{d} mm circle\n",
            face.of, face.side
        )),
    }
    s.push_str("end-sketch\n");
    p.free = Some((name, Drawn::On { face: i, cut, xy }));
    Some(s)
}

/// On a face the board cannot frame (cad-core-007 ruling 2): one small
/// circle about its centre of mass, which the kernel places, where nothing
/// is drawn on the face yet; none otherwise.
fn centre_cut(face: &Face, rng: &mut Rng) -> Option<Cut> {
    let room = (face.w.min(face.h) - 2 * face.margin).max(0);
    if !face.used.is_empty() || room < 6 {
        return None;
    }
    Some(Cut::Centre {
        d: rng.int(2, (room * 3 / 10).max(2)),
    })
}

/// A cut that fits on the face clear of what is there, tried a dozen times;
/// none where the face has no room.
fn place_cut(face: &Face, base: &Base, p: &Part, rng: &mut Rng) -> Option<Cut> {
    let room = (face.w.min(face.h) - 2 * face.margin).max(0);
    if room < 6 {
        return None;
    }
    let mut cut = None;
    for _ in 0..12 {
        let c = match rng.below(if face.flat.is_some() { 4 } else { 2 }) {
            // a hole at a radius from an axis on the base's top, for a ring about it
            0 if face.flat == Some((0, 0, base.h)) && !p.axes.is_empty() && rng.chance(50) => {
                let (_, ax, ay) = p.axes[rng.below(p.axes.len())].clone();
                let reach = (ax.min(ay).min(face.w - ax).min(face.h - ay) - face.margin).max(0);
                let d = rng.int(2, (reach / 3).max(2));
                Cut::Circle {
                    x: ax + rng.int(d + 2, (reach - d / 2 - 2).max(d + 2)),
                    y: ay,
                    d,
                }
            }
            0 => {
                let d = rng.int(2, (room * 6 / 10).max(2));
                Cut::Circle {
                    x: rng.int(face.margin + d / 2 + 1, face.w - face.margin - d / 2 - 1),
                    y: rng.int(face.margin + d / 2 + 1, face.h - face.margin - d / 2 - 1),
                    d,
                }
            }
            1 => {
                let w = rng.int(2, (face.w - 2 * face.margin) * 6 / 10);
                let h = rng.int(2, (face.h - 2 * face.margin) * 6 / 10);
                Cut::Rect {
                    x: rng.int(face.margin, face.w - face.margin - w),
                    y: rng.int(face.margin, face.h - face.margin - h),
                    w,
                    h,
                }
            }
            2 => {
                let d = rng.int(3, 12);
                let across = rng.int(d + 4, face.w - 2 * face.margin - d - 2);
                let by = rng.int(d + 4, face.h - 2 * face.margin - d - 2);
                Cut::Bolts {
                    x: rng.int(
                        face.margin + d / 2 + 1,
                        face.w - face.margin - across - d / 2 - 1,
                    ),
                    y: rng.int(
                        face.margin + d / 2 + 1,
                        face.h - face.margin - by - d / 2 - 1,
                    ),
                    across,
                    by,
                    d,
                }
            }
            _ => Cut::Centre {
                d: rng.int(2, (room * 6 / 10).max(2)),
            },
        };
        // the centre of mass is where the walk knows it only on an untouched face
        if matches!(c, Cut::Centre { .. }) && (!face.used.is_empty() || p.xy_only) {
            continue;
        }
        if face.room(face.area(c)) {
            cut = Some(c);
            break;
        }
    }
    cut
}

fn pad(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let (sk, drawn) = p.free.take()?;
    let name = p.fresh("ft");
    match drawn {
        Drawn::Outline { w, d } => {
            let h = rng.int(10, 80);
            p.faces = vec![
                Face {
                    of: name.clone(),
                    side: "top-of",
                    w,
                    h: d,
                    depth: h,
                    margin: 3,
                    used: Vec::new(),
                    flat: Some((0, 0, h)),
                    framed: false,
                },
                Face {
                    of: name.clone(),
                    side: "front-of",
                    w,
                    h,
                    depth: d,
                    margin: 3,
                    used: Vec::new(),
                    flat: None,
                    framed: false,
                },
                Face {
                    of: name.clone(),
                    side: "right-of",
                    w: d,
                    h,
                    depth: w,
                    margin: 3,
                    used: Vec::new(),
                    flat: None,
                    framed: false,
                },
            ];
            p.base = Some(Base {
                name: name.clone(),
                w,
                d,
                h,
            });
            p.pads.push((name.clone(), w, d, h, Some((0, 0, h))));
            p.tip = Some(name.clone());
            p.tip_cut = None;
            Some(format!("{sk} {h} mm pad :as {name}\n"))
        }
        Drawn::On { face, cut, .. } => {
            let f = p.faces.get(face)?.clone();
            let l = rng.int(1, 60);
            let a = f.area(cut);
            p.faces[face].used.push(a);
            if let (Cut::Rect { x, y, w, h }, Some((ox, oy, z))) = (cut, f.flat) {
                p.faces.push(Face {
                    of: name.clone(),
                    side: "top-of",
                    w,
                    h,
                    depth: f.depth + l,
                    margin: 2,
                    used: Vec::new(),
                    flat: Some((ox + x, oy + y, z + l)),
                    framed: false,
                });
                p.pads
                    .push((name.clone(), w, h, l, Some((ox + x, oy + y, z + l))));
            }
            p.tip = Some(name.clone());
            p.tip_cut = None;
            Some(format!("{sk} {l} mm pad :as {name}\n"))
        }
    }
}

fn pocket(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let base = p.base.clone()?;
    let (sk, Drawn::On { face, cut, xy }) = p.free.clone()? else {
        return None;
    };
    let f = p.faces.get(face)?.clone();
    let name = p.fresh("ft");
    let up_to = f.flat.is_some();
    // blind, or up to a face, the board most often cannot predict without
    // the kernel (Law 14): now and then
    let roll = rng.below(20);
    let (term, through) = if roll == 0 && up_to {
        (format!("{} bottom-of up-to", base.name), true)
    } else if roll < 4 && f.depth >= 3 {
        (format!("{} mm to-depth", rng.int(1, f.depth - 1)), false)
    } else {
        ("through".to_owned(), true)
    };
    let _ = xy;
    p.free = None;
    let a = f.area(cut);
    p.faces[face].used.push(a);
    p.cuts.push(Made {
        name: name.clone(),
        face,
        areas: vec![a],
        cut,
        through,
        pattern: false,
    });
    p.tip = Some(name.clone());
    p.tip_cut = Some(p.cuts.len() - 1);
    Some(format!("{sk} {term} pocket :as {name}\n"))
}

fn pattern(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let c = p.cuts.get(p.tip_cut?)?.clone();
    let f = p.faces.get(c.face)?.clone();
    let (ox, oy, _) = f.flat?;
    let others: Vec<Area> = f
        .used
        .iter()
        .copied()
        .filter(|u| !c.areas.contains(u))
        .collect();
    let fits = |copies: &[Area]| {
        copies.iter().all(|a| {
            a.0 >= f.margin
                && a.1 >= f.margin
                && a.2 <= f.w - f.margin
                && a.3 <= f.h - f.margin
                && others.iter().all(|u| apart(*u, *a, 2))
        }) && copies.iter().enumerate().all(|(i, a)| {
            copies
                .iter()
                .skip(i + 1)
                .all(|b| apart(*a, *b, 1) || c.areas.contains(b) && c.areas.contains(a))
        })
    };
    let name = p.fresh("ft");
    // round an axis, where there is one on the face's ground and the cut is one circle
    let circle = match c.cut {
        Cut::Circle { x, y, d } if !c.pattern => Some((x, y, d)),
        Cut::Circle { .. } | Cut::Rect { .. } | Cut::Bolts { .. } | Cut::Centre { .. } => None,
    };
    if let (Some((x, y, d)), false) = (circle, p.axes.is_empty())
        && rng.chance(70)
    {
        let (ax, axx, axy) = rng.pick(&p.axes).clone();
        let (cx, cy) = ((ox + x - axx) as f64, (oy + y - axy) as f64);
        let n = rng.int(2, 8);
        let copies: Vec<Area> = (0..n)
            .map(|k| {
                let t = std::f64::consts::TAU * k as f64 / n as f64;
                let (s, co) = t.sin_cos();
                let px = (cx * co - cy * s) as i64 + axx - ox;
                let py = (cx * s + cy * co) as i64 + axy - oy;
                (
                    px - d / 2 - 2,
                    py - d / 2 - 2,
                    px + d / 2 + 2,
                    py + d / 2 + 2,
                )
            })
            .collect();
        if fits(&copies) {
            p.faces[c.face].used.extend(copies.iter().copied());
            p.cuts.push(Made {
                name: name.clone(),
                areas: copies,
                pattern: true,
                ..c.clone()
            });
            p.tip = Some(name.clone());
            p.tip_cut = Some(p.cuts.len() - 1);
            return Some(format!(
                "{} polar :count {n} off :about {ax} :as {name}\n",
                c.name
            ));
        }
    }
    // in a row along x or y
    let span = c
        .areas
        .iter()
        .fold((i64::MAX, i64::MAX, i64::MIN, i64::MIN), |m, a| {
            (m.0.min(a.0), m.1.min(a.1), m.2.max(a.2), m.3.max(a.3))
        });
    for _ in 0..6 {
        let along_x = rng.chance(50);
        let n = rng.int(2, 8);
        let size = if along_x {
            span.2 - span.0
        } else {
            span.3 - span.1
        };
        let slack = rng.int(0, 30);
        let s = rng.int(size + 2, size + 2 + slack);
        let copies: Vec<Area> = (0..n)
            .flat_map(|k| {
                c.areas.iter().map(move |a| {
                    let (dx, dy) = if along_x { (k * s, 0) } else { (0, k * s) };
                    (a.0 + dx, a.1 + dy, a.2 + dx, a.3 + dy)
                })
            })
            .collect();
        if fits(&copies) {
            p.faces[c.face].used.extend(copies.iter().copied());
            p.cuts.push(Made {
                name: name.clone(),
                areas: copies,
                pattern: true,
                ..c.clone()
            });
            p.tip = Some(name.clone());
            p.tip_cut = Some(p.cuts.len() - 1);
            return Some(format!(
                "{} linear :count {n} off :spacing {s} mm :along {} :as {name}\n",
                c.name,
                if along_x { "x" } else { "y" }
            ));
        }
    }
    None
}

fn fillet(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let base = p.base.clone()?;
    if p.filleted || p.free.is_some() {
        return None;
    }
    let r = rng.int(1, (base.w.min(base.d) / 10).max(1));
    // the corners it rounds keep their room
    if p.faces.iter().any(|f| {
        f.of == base.name
            && f.used
                .iter()
                .any(|a| a.0 < r + 3 || a.1 < r + 3 || a.2 > f.w - r - 3 || a.3 > f.h - r - 3)
    }) {
        return None;
    }
    let name = p.fresh("ft");
    p.filleted = true;
    for f in p.faces.iter_mut().filter(|f| f.of == base.name) {
        f.margin = f.margin.max(r + 3);
    }
    p.tip = Some(name.clone());
    p.tip_cut = None;
    Some(format!(
        "{} sides-of edges-of vertical {r} mm fillet :as {name}\n",
        base.name
    ))
}

fn chamfer(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let base = p.base.clone()?;
    if p.free.is_some() {
        return None;
    }
    let rims: Vec<usize> = (0..p.cuts.len())
        .filter(|i| {
            !p.chamfered.contains(i)
                && !p.cuts[*i].pattern
                && matches!(p.cuts[*i].cut, Cut::Circle { d, .. } | Cut::Centre { d } if d >= 6)
        })
        .collect();
    let name = p.fresh("ft");
    if !rims.is_empty() && (p.top_chamfered || rng.chance(70)) {
        let i = *rng.pick(&rims);
        let d = match p.cuts[i].cut {
            Cut::Circle { d, .. } | Cut::Centre { d } => d,
            Cut::Rect { .. } | Cut::Bolts { .. } => return None,
        };
        let c = rng.int(1, (d / 6).max(1));
        p.chamfered.push(i);
        let cut = p.cuts[i].name.clone();
        p.tip = Some(name.clone());
        p.tip_cut = None;
        return Some(format!("{cut} around {c} mm chamfer :as {name}\n"));
    }
    if p.top_chamfered {
        return None;
    }
    p.top_chamfered = true;
    let c = rng.int(1, 3);
    for f in p.faces.iter_mut().filter(|f| f.of == base.name) {
        f.margin = f.margin.max(c + 3);
    }
    p.tip = Some(name.clone());
    p.tip_cut = None;
    Some(format!(
        "{} top-of edges-of horizontal {c} mm chamfer :as {name}\n",
        base.name
    ))
}

const SIDES: [&str; 6] = [
    "top-of",
    "bottom-of",
    "front-of",
    "back-of",
    "left-of",
    "right-of",
];

fn plane_at(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let base = p.base.clone()?;
    if p.planes.len() >= 3 {
        return None;
    }
    let name = p.fresh("dp");
    let side = rng.pick(&SIDES);
    let l = rng.int(1, 200);
    p.planes.push(name.clone());
    Some(format!("{} {side} {l} mm plane-at :as {name}\n", base.name))
}

fn mid_plane(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let base = p.base.clone()?;
    if p.mids.len() >= 2 {
        return None;
    }
    let name = p.fresh("dp");
    let across_y = rng.chance(50);
    let (a, b) = if across_y {
        ("front-of", "back-of")
    } else {
        ("left-of", "right-of")
    };
    p.mids.push((name.clone(), across_y));
    Some(format!("{0} {a} {0} {b} mid-plane :as {name}\n", base.name))
}

fn axis_through(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let base = p.base.clone()?;
    if p.axes.len() >= 2 {
        return None;
    }
    let name = p.fresh("ax");
    // near the middle of the top, where a ring of holes about it has room
    let (x, y) = (
        rng.int(base.w * 2 / 5, base.w * 3 / 5),
        rng.int(base.d * 2 / 5, base.d * 3 / 5),
    );
    p.axes.push((name.clone(), x, y));
    Some(format!("{x} mm {y} mm at axis-through :as {name}\n"))
}

fn expose(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let base = p.base.clone()?;
    let mut options: Vec<(String, String, Offer)> = Vec::new();
    for (side, offer) in [("top-of", Offer::Top), ("bottom-of", Offer::Bottom)] {
        let site = format!("{} {side}", base.name);
        if !p.exposed.contains(&site) {
            options.push((site, "face".to_owned(), offer));
        }
    }
    for (i, c) in p.cuts.iter().enumerate() {
        if p.exposed.contains(&c.name) || c.pattern || !c.through {
            continue;
        }
        let f = &p.faces[c.face];
        let Some((ox, oy, _)) = f.flat else {
            continue;
        };
        match c.cut {
            Cut::Circle { x, y, d } => options.push((
                c.name.clone(),
                format!("bore :nominal Ø{d} mm :fit {}", rng.pick(&hole_fits())),
                Offer::Bore {
                    x: ox + x,
                    y: oy + y,
                    d,
                },
            )),
            Cut::Bolts { across, by, d, .. } => options.push((
                c.name.clone(),
                format!(
                    "bolt-pattern :nominal Ø{d} mm :count 4 off :across {across} mm :by {by} mm"
                ),
                Offer::Bolts { cut: c.cut },
            )),
            Cut::Rect { .. } | Cut::Centre { .. } => {}
        }
        let _ = i;
    }
    if options.is_empty() {
        return None;
    }
    let (site, kind, offer) = options.swap_remove(rng.below(options.len()));
    let name = p.fresh("if");
    p.exposed.push(site.clone());
    p.offered.push((name.clone(), offer));
    let selector = if site.contains(' ') {
        site
    } else {
        format!("{site} walls-of")
    };
    Some(format!("{selector} expose :kind {kind} :as {name}\n"))
}

fn hole_fits() -> Vec<&'static str> {
    FIT_CLASSES
        .iter()
        .copied()
        .filter(|c| c.starts_with(|ch: char| ch.is_ascii_uppercase()))
        .collect()
}

fn sheet(p: &mut Part, rng: &mut Rng) -> Option<String> {
    if p.sheet.is_some() || p.base.is_none() {
        return None;
    }
    let name = p.fresh("sh");
    let size = if rng.chance(50) { "A4" } else { "A3" };
    let title = if rng.chance(50) {
        format!(
            " :title \"Part {}\" :number \"GEN-{:03}\"",
            p.n,
            rng.int(1, 999)
        )
    } else {
        String::new()
    };
    p.sheet = Some(name.clone());
    Some(format!("sheet :size {size}{title} :as {name}\n"))
}

fn scale(p: &Part) -> &'static str {
    let big = p.base.as_ref().map_or(0, |b| b.w.max(b.d).max(b.h));
    if big > 120 {
        "1:5"
    } else if big > 60 {
        "1:2"
    } else {
        "1:1"
    }
}

fn views(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let (sheet, tip) = (p.sheet.clone()?, p.tip.clone()?);
    if p.free.is_some() || p.groups.len() >= 2 {
        return None;
    }
    let from: &[&'static str] = rng.pick(&[
        &["front", "top", "right"][..],
        &["front", "top"][..],
        &["front", "right"][..],
    ]);
    let name = p.fresh("vg");
    let (x, y) = (rng.int(60, 120), rng.int(60, 120));
    let s = scale(p);
    p.groups.push((name.clone(), from.to_vec()));
    Some(format!(
        "{tip} {sheet} views :from {} :scale {s} :at {x} mm {y} mm :as {name}\n",
        from.join(" ")
    ))
}

fn view(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let (sheet, tip) = (p.sheet.clone()?, p.tip.clone()?);
    if p.free.is_some() || p.views.len() >= 2 {
        return None;
    }
    let from = *rng.pick(&["front", "top", "right"]);
    let name = p.fresh("vw");
    let (x, y) = (rng.int(60, 250), rng.int(60, 160));
    let s = scale(p);
    p.views.push((name.clone(), from));
    Some(format!(
        "{tip} {sheet} view :from {from} :scale {s} :at {x} mm {y} mm :as {name}\n"
    ))
}

fn section(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let groups: Vec<String> = p
        .groups
        .iter()
        .filter(|(_, from)| from.contains(&"top"))
        .map(|(g, _)| g.clone())
        .collect();
    if groups.is_empty() || p.mids.is_empty() || p.sections.len() >= 2 {
        return None;
    }
    let g = rng.pick(&groups).clone();
    let (plane, across_y) = rng.pick(&p.mids).clone();
    let from = if across_y {
        *rng.pick(&["below", "above"])
    } else {
        *rng.pick(&["left", "right"])
    };
    let name = p.fresh("sv");
    let (x, y) = (rng.int(150, 250), rng.int(60, 160));
    let s = scale(p);
    p.sections.push(name.clone());
    Some(format!(
        "{g} top-of section-view :through {plane} :from {from} :scale {s} :at {x} mm {y} mm :as {name}\n"
    ))
}

fn dimension(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let base = p.base.clone()?;
    let mut options: Vec<String> = Vec::new();
    for (g, from) in &p.groups {
        if from.contains(&"top") {
            options.push(format!(
                "{} top-of {g} top-of dimension :kind distance-x",
                base.name
            ));
            options.push(format!(
                "{} top-of {g} top-of dimension :kind distance-y",
                base.name
            ));
        }
        options.push(format!(
            "{} front-of {g} front-of dimension :kind distance-y",
            base.name
        ));
        options.push(format!(
            "{} front-of {g} front-of dimension :kind distance-x",
            base.name
        ));
    }
    for (v, from) in &p.views {
        let side = format!("{from}-of");
        options.push(format!(
            "{} {side} {v} dimension :kind distance-x",
            base.name
        ));
    }
    if options.is_empty() {
        return None;
    }
    let mut s = rng.pick(&options).clone();
    if rng.chance(40) {
        s.push_str(&format!(
            " :offset {} mm {} mm",
            rng.int(-40, 40),
            rng.int(-40, 40)
        ));
    }
    if p.dims >= 4 {
        return None;
    }
    p.dims += 1;
    let name = p.fresh("dm");
    Some(format!("{s} :as {name}\n"))
}

fn export(p: &mut Part, rng: &mut Rng) -> Option<String> {
    let tip = p.tip.clone()?;
    if p.files >= 3 {
        return None;
    }
    p.files += 1;
    let n = p.files;
    match (&p.sheet, rng.chance(50)) {
        (Some(sheet), true) => {
            let fmt = *rng.pick(&["dxf", "svg", "pdf"]);
            Some(format!("{sheet} export :as {fmt} :to page-{n}.{fmt}\n"))
        }
        (Some(_) | None, _) => {
            if p.free.is_some() {
                return None;
            }
            let fmt = *rng.pick(&["step", "stl", "native"]);
            Some(format!("{tip} export :as {fmt} :to solid-{n}.{fmt}\n"))
        }
    }
}

/// A made part for an assembly: its file, its walk, and the facts its own
/// build would give the solver, from what the walk drew (the planes of its
/// base's top and bottom, its bore, its holes).
#[derive(Clone, Debug)]
pub(crate) struct MadePart {
    pub(crate) file: String,
    pub(crate) walk: Walk,
    pub(crate) facts: PartFacts,
}

/// The bolt layout the parts of one assembly share, so that their holes mate.
#[derive(Clone, Copy, Debug)]
struct Layout {
    across: i64,
    by: i64,
    d: i64,
}

fn made_part(
    rng: &mut Rng,
    file: String,
    depth: usize,
    lexicon: &Lexicon,
    layout: Option<Layout>,
) -> MadePart {
    let mut p = Part::default();
    let mut walk = Walk::default();
    let mut forced: Vec<(&'static str, String)> = Vec::new();
    // the base, large enough for the shared holes and a bore
    let (w, d) = (rng.int(80, 200), rng.int(60, 200));
    let h = rng.int(10, 60);
    forced.push((
        "sketch",
        format!("xy sketch sk1 :at 0 mm\n  origin {w} mm {d} mm rect\nend-sketch\n"),
    ));
    forced.push(("pad", format!("sk1 {h} mm pad :as base\n")));
    p.n = 1;
    p.base = Some(Base {
        name: "base".to_owned(),
        w,
        d,
        h,
    });
    let top = Face {
        of: "base".to_owned(),
        side: "top-of",
        w,
        h: d,
        depth: h,
        margin: 3,
        used: Vec::new(),
        flat: Some((0, 0, h)),
        framed: false,
    };
    p.faces = vec![
        top,
        Face {
            of: "base".to_owned(),
            side: "front-of",
            w,
            h,
            depth: d,
            margin: 3,
            used: Vec::new(),
            flat: None,
            framed: false,
        },
        Face {
            of: "base".to_owned(),
            side: "right-of",
            w: d,
            h,
            depth: w,
            margin: 3,
            used: Vec::new(),
            flat: None,
            framed: false,
        },
    ];
    p.tip = Some("base".to_owned());
    if let Some(l) = layout {
        let cut = Cut::Bolts {
            x: 6 + l.d / 2,
            y: 6 + l.d / 2,
            across: l.across,
            by: l.by,
            d: l.d,
        };
        let mut s = "base top-of sketch holes :from lower-left :at 0 mm\n".to_owned();
        if let Cut::Bolts { x, y, .. } = cut {
            for (dx, dy) in [(0, 0), (l.across, 0), (0, l.by), (l.across, l.by)] {
                s.push_str(&format!(
                    "  {} mm {} mm at Ø{} mm circle\n",
                    x + dx,
                    y + dy,
                    l.d
                ));
            }
        }
        s.push_str("end-sketch\n");
        forced.push(("sketch", s));
        forced.push(("pocket", "holes through pocket :as bolted\n".to_owned()));
        let a = p.faces[0].area(cut);
        p.faces[0].used.push(a);
        p.cuts.push(Made {
            name: "bolted".to_owned(),
            face: 0,
            areas: vec![a],
            cut,
            through: true,
            pattern: false,
        });
    }
    for (word, text) in forced {
        walk.steps.push(Step { word, text });
    }
    let more = walk.steps.len() + depth;
    let (mut walk, _) = walk_part(rng, more, lexicon, &mut p, walk);
    // what it offers for mating: its top and bottom, its holes, a bore
    let mut exposes: Vec<(String, Offer)> = Vec::new();
    let has = |p: &Part, site: &str| p.exposed.iter().any(|e| e == site);
    for (side, name, offer) in [
        ("top-of", "top", Offer::Top),
        ("bottom-of", "bottom", Offer::Bottom),
    ] {
        if !has(&p, &format!("base {side}")) {
            walk.steps.push(Step {
                word: "expose",
                text: format!("base {side} expose :kind face :as {name}\n"),
            });
            exposes.push((name.to_owned(), offer));
        }
    }
    if let (Some(l), false) = (layout, has(&p, "bolted")) {
        walk.steps.push(Step {
            word: "expose",
            text: format!(
                "bolted walls-of expose :kind bolt-pattern :nominal Ø{} mm :count 4 off :across {} mm :by {} mm :as bolts\n",
                l.d, l.across, l.by
            ),
        });
        exposes.push(("bolts".to_owned(), Offer::Bolts { cut: p.cuts[0].cut }));
    }
    exposes.extend(p.offered.iter().cloned());
    let rep = check(&walk.source(), lexicon);
    let geometry: BTreeMap<String, InterfaceGeometry> = exposes
        .iter()
        .map(|(n, o)| (n.clone(), site(*o, w, d, h)))
        .collect();
    let interfaces = rep
        .offers()
        .into_iter()
        .map(|mut i| {
            i.geometry = geometry.get(&i.name).cloned();
            i
        })
        .collect();
    MadePart {
        file,
        walk,
        facts: PartFacts {
            hash: String::new(),
            complete: true,
            envelope: BoundingBox {
                min: [0.0; 3],
                max: [w as f64, d as f64, h as f64],
            },
            volume: (w * d * h) as f64,
            mass: None,
            interfaces,
            assembly: None,
        },
    }
}

/// Where an offered interface is in its part, for the part's facts.
fn site(o: Offer, w: i64, d: i64, h: i64) -> InterfaceGeometry {
    let (w, d, h) = (w as f64, d as f64, h as f64);
    match o {
        Offer::Top => InterfaceGeometry::Plane(PlaneSite {
            origin: [w / 2.0, d / 2.0, h],
            normal: [0.0, 0.0, 1.0],
            outline: Vec::new(),
        }),
        Offer::Bottom => InterfaceGeometry::Plane(PlaneSite {
            origin: [w / 2.0, d / 2.0, 0.0],
            normal: [0.0, 0.0, -1.0],
            outline: Vec::new(),
        }),
        Offer::Bore { x, y, d: dia } => InterfaceGeometry::Cylinder(CylinderSite {
            point: [x as f64, y as f64, 0.0],
            direction: [0.0, 0.0, 1.0],
            diameter: dia as f64,
            length: h,
        }),
        Offer::Bolts { cut } => {
            let (x, y, across, by, dia) = match cut {
                Cut::Bolts {
                    x,
                    y,
                    across,
                    by,
                    d,
                } => (x, y, across, by, d),
                Cut::Circle { .. } | Cut::Rect { .. } | Cut::Centre { .. } => (0, 0, 0, 0, 0),
            };
            InterfaceGeometry::Holes(
                [(0, 0), (across, 0), (0, by), (across, by)]
                    .iter()
                    .map(|(dx, dy)| CylinderSite {
                        point: [(x + dx) as f64, (y + dy) as f64, 0.0],
                        direction: [0.0, 0.0, 1.0],
                        diameter: dia as f64,
                        length: h,
                    })
                    .collect(),
            )
        }
    }
}

/// A generated assembly: its made parts, its own walk, and what the checker
/// is given of the parts (their facts, by file; their offers, by file).
#[derive(Clone, Debug)]
pub(crate) struct Assembly {
    pub(crate) parts: Vec<MadePart>,
    pub(crate) walk: Walk,
    pub(crate) facts: Parts,
    pub(crate) offers: Offers,
}

impl Assembly {
    pub(crate) fn check(&self, k: usize, lexicon: &Lexicon) -> Report {
        check_assembly(&self.walk.prefix(k), lexicon, &self.facts, &self.offers)
    }
}

/// An interface an instance offers, for choosing mates.
#[derive(Clone, Debug)]
struct Site {
    name: String,
    kind: &'static str,
    nominal: Option<i64>,
    layout: Option<(i64, i64)>,
}

#[derive(Clone, Debug, Default)]
struct Asm {
    n: usize,
    /// Each part named in the assembly: its name and what it offers.
    parts: Vec<(String, Vec<Site>)>,
    instances: Vec<(String, usize)>,
    grounded: bool,
    placed: Vec<String>,
    mated: Vec<(usize, usize, &'static str)>,
    /// The group each instance is joined into by its mates.
    group: Vec<usize>,
    bom: bool,
    /// How many instances the bill holds: those made before it.
    billed: usize,
    sheet: Option<String>,
    views: Option<String>,
    balloons: Vec<usize>,
    table: bool,
    files: usize,
}

impl Asm {
    fn fresh(&mut self, stem: &str) -> String {
        self.n += 1;
        format!("{stem}{}", self.n)
    }
}

/// An assembly of 2–4 generated parts with interfaces: instances, a ground,
/// mates by matching kind pairs, the bill, a drawing; `depth` moves deep at
/// most past the parts' declarations.
pub(crate) fn assembly(seed: u64, depth: usize, lexicon: &Lexicon) -> Assembly {
    let mut rng = Rng::new(seed);
    let count = rng.int(2, 4) as usize;
    let layout = rng.chance(70).then(|| Layout {
        across: rng.int(20, 50),
        by: rng.int(20, 40),
        d: rng.int(4, 10),
    });
    let mut parts: Vec<MadePart> = (1..=count)
        .map(|k| {
            let shares = layout.filter(|_| rng.chance(75));
            made_part(
                &mut rng,
                format!("part-{k}.cad"),
                depth / 2,
                lexicon,
                shares,
            )
        })
        .collect();
    parts.sort_by(|a, b| a.file.cmp(&b.file));
    let mut facts = Parts::new();
    let mut offers = Offers::new();
    for m in &parts {
        facts.insert(m.file.clone(), m.facts.clone());
        offers.insert(m.file.clone(), m.facts.interfaces.clone());
    }
    let mut a = Asm::default();
    let mut walk = Walk::default();
    for (k, m) in parts.iter().enumerate() {
        let name = format!("p{}", k + 1);
        let sites = m
            .facts
            .interfaces
            .iter()
            .map(|i| Site {
                name: i.name.clone(),
                kind: kind_name(i.kind),
                nominal: i.nominal.map(|n| n.round() as i64),
                layout: i.layout.as_ref().and_then(|l| match l {
                    cad_board::api::assembly::Layout::Pattern { across, by, .. } => {
                        Some((across.round() as i64, by.round() as i64))
                    }
                    cad_board::api::assembly::Layout::Circle { .. }
                    | cad_board::api::assembly::Layout::Row { .. }
                    | cad_board::api::assembly::Layout::Pitch { .. }
                    | cad_board::api::assembly::Layout::Cone { .. }
                    | cad_board::api::assembly::Layout::Gear { .. } => None,
                }),
            })
            .collect();
        walk.steps.push(Step {
            word: "part",
            text: format!("part \"{}\" :as {name}\n", m.file),
        });
        a.parts.push((name, sites));
    }
    // a tbd shaft for a bore, where a part offers one
    let bore = a
        .parts
        .iter()
        .flat_map(|(_, s)| s.iter())
        .find(|s| s.kind == "bore")
        .and_then(|s| s.nominal);
    if let (Some(d), true) = (bore, rng.chance(60)) {
        let l = rng.int(50, 200);
        walk.steps.push(Step {
            word: "tbd",
            text: format!("tbd part :as shaft :envelope Ø{d} mm {l} mm\n"),
        });
        walk.steps.push(Step {
            word: "expose",
            text: format!("shaft expose :kind journal :nominal Ø{d} mm :as journal\n"),
        });
        a.parts.push((
            "shaft".to_owned(),
            vec![Site {
                name: "journal".to_owned(),
                kind: "journal",
                nominal: Some(d),
                layout: None,
            }],
        ));
    }
    let start = walk.steps.len();
    let mut rep = check_assembly(&walk.source(), lexicon, &facts, &offers);
    while walk.steps.len() < start + depth {
        let mut kinds: Vec<u8> = (0..10).collect();
        rng.shuffle(&mut kinds);
        let mut taken = false;
        for k in kinds {
            let mut next = a.clone();
            let Some((word, text)) = assembly_move(k, &mut next, &mut rng) else {
                continue;
            };
            let src = format!("{}{text}", walk.source());
            let r = check_assembly(&src, lexicon, &facts, &offers);
            if let Some(p) = r.problems().iter().find(|p| p.is_error()) {
                walk.refused.push((word, p.kind.code()));
                continue;
            }
            walk.steps.push(Step { word, text });
            a = next;
            rep = r;
            taken = true;
            break;
        }
        if !taken {
            walk.nothing_legal = true;
            break;
        }
    }
    let _ = rep;
    Assembly {
        parts,
        walk,
        facts,
        offers,
    }
}

fn kind_name(k: cad_board::api::assembly::InterfaceKind) -> &'static str {
    use cad_board::api::assembly::InterfaceKind::*;
    match k {
        Journal => "journal",
        Bore => "bore",
        Shoulder => "shoulder",
        BoltCircle => "bolt-circle",
        BoltPattern => "bolt-pattern",
        Face => "face",
        Axis => "axis",
        Taper => "taper",
        Gear => "gear",
        Dog => "dog",
        // the seven kinds a brief says (cad-core-100): no drawn part offers
        // one, so the walk never meets them
        Hinge => "hinge",
        Slideway => "slideway",
        Spline => "spline",
        Clamp => "clamp",
        Eye => "eye",
        RopeEnd => "rope-end",
        Rope => "rope",
        Sheave => "sheave",
        Cleat => "cleat",
    }
}

/// The two sites of instances `x` and `y` a mate may join, by matching kind pair.
fn pairs(a: &Asm, x: usize, y: usize) -> Vec<(String, String, &'static str)> {
    let (px, py) = (a.instances[x].1, a.instances[y].1);
    let mut out = Vec::new();
    for s in &a.parts[px].1 {
        for t in &a.parts[py].1 {
            let ok = match (s.kind, t.kind) {
                ("face", "face") => true,
                ("bolt-pattern", "bolt-pattern") => s.nominal == t.nominal && s.layout == t.layout,
                ("journal", "bore") | ("bore", "journal") => s.nominal == t.nominal,
                _ => false,
            };
            if ok {
                out.push((s.name.clone(), t.name.clone(), s.kind));
            }
        }
    }
    out
}

fn assembly_move(k: u8, a: &mut Asm, rng: &mut Rng) -> Option<(&'static str, String)> {
    match k {
        // an instance of a part
        0 | 1 => {
            if a.instances.len() >= 8 {
                return None;
            }
            let p = rng.below(a.parts.len());
            let name = format!("{}-{}", a.parts[p].0, a.instances.len() + 1);
            a.instances.push((name.clone(), p));
            a.group.push(a.group.len());
            Some((
                "instance",
                format!("{} instance :as {name}\n", a.parts[p].0),
            ))
        }
        // the ground, once
        2 => {
            if a.grounded || a.instances.is_empty() {
                return None;
            }
            let i = rng.below(a.instances.len());
            // fixed already through its mates if its group is grounded: none is yet
            a.grounded = true;
            Some(("ground", format!("{} ground\n", a.instances[i].0)))
        }
        // where an instance no mate holds is
        3 => {
            let free: Vec<usize> = (0..a.instances.len())
                .filter(|i| {
                    !a.placed.contains(&a.instances[*i].0)
                        && !a.mated.iter().any(|(x, y, _)| x == i || y == i)
                })
                .collect();
            if free.is_empty() {
                return None;
            }
            let i = *rng.pick(&free);
            a.placed.push(a.instances[i].0.clone());
            let turn = if rng.chance(30) {
                format!(
                    " :rotate {} {} deg",
                    rng.pick(&["x", "y", "z"]),
                    rng.pick(&[90, 180, 270])
                )
            } else {
                String::new()
            };
            Some((
                "place",
                format!(
                    "{} place :at {} mm {} mm {} mm{turn}\n",
                    a.instances[i].0,
                    rng.int(-200, 200),
                    rng.int(-200, 200),
                    rng.int(0, 200)
                ),
            ))
        }
        // a mate by matching kind pair, between instances not yet joined
        // (or a second, of another kind, between a pair already mated)
        4 | 5 => {
            let n = a.instances.len();
            let mut options = Vec::new();
            for x in 0..n {
                for y in 0..n {
                    // an instance set out by hand is not placed by a mate too
                    let by_hand = |i: usize| a.placed.contains(&a.instances[i].0);
                    if x == y || by_hand(x) || by_hand(y) {
                        continue;
                    }
                    let joined = a.group[x] == a.group[y];
                    let between: Vec<&'static str> = a
                        .mated
                        .iter()
                        .filter(|(p, q, _)| (*p == x && *q == y) || (*p == y && *q == x))
                        .map(|(_, _, k)| *k)
                        .collect();
                    if joined && between.is_empty() {
                        continue;
                    }
                    for (s, t, kind) in pairs(a, x, y) {
                        // a second mate only adds the holes to a face
                        let again = !between.is_empty();
                        if again && !(between == ["face"] && kind == "bolt-pattern") {
                            continue;
                        }
                        options.push((x, y, s, t, kind));
                    }
                }
            }
            if options.is_empty() {
                return None;
            }
            let (x, y, s, t, kind) = options.swap_remove(rng.below(options.len()));
            let name = a.fresh("mate");
            let (gx, gy) = (a.group[x], a.group[y]);
            for g in &mut a.group {
                if *g == gy {
                    *g = gx;
                }
            }
            a.mated.push((x, y, kind));
            Some((
                "mate",
                format!(
                    "{} interface {s} {} interface {t} mate :as {name}\n",
                    a.instances[x].0, a.instances[y].0
                ),
            ))
        }
        6 => {
            if a.bom || a.instances.is_empty() {
                return None;
            }
            a.bom = true;
            a.billed = a.instances.len();
            Some(("bom", "bom\n".to_owned()))
        }
        7 => {
            if a.sheet.is_none() {
                let name = a.fresh("sh");
                a.sheet = Some(name.clone());
                return Some(("sheet", format!("sheet :size A3 :as {name}\n")));
            }
            if a.views.is_some() || a.instances.is_empty() {
                return None;
            }
            let name = a.fresh("av");
            let sheet = a.sheet.clone()?;
            a.views = Some(name.clone());
            Some((
                "assembly",
                format!(
                    "assembly {sheet} views :from front right :scale 1:5 :at {} mm {} mm :as {name}\n",
                    rng.int(100, 200),
                    rng.int(120, 200)
                ),
            ))
        }
        8 => {
            let views = a.views.clone()?;
            if !a.bom {
                return None;
            }
            if !a.table && rng.chance(30) {
                a.table = true;
                let name = a.fresh("bt");
                return Some((
                    "bom-table",
                    format!(
                        "{} bom-table :at {} mm {} mm :as {name}\n",
                        a.sheet.clone()?,
                        rng.int(60, 200),
                        rng.int(30, 80)
                    ),
                ));
            }
            // a balloon shows its instance's item in the bill
            let open: Vec<usize> = (0..a.billed).filter(|i| !a.balloons.contains(i)).collect();
            if open.is_empty() {
                return None;
            }
            let i = *rng.pick(&open);
            a.balloons.push(i);
            let name = a.fresh("bn");
            Some((
                "balloon",
                format!(
                    "{} {views} front-of balloon :item auto :as {name}\n",
                    a.instances[i].0
                ),
            ))
        }
        _ => {
            let sheet = a.sheet.clone()?;
            a.files += 1;
            Some((
                "export",
                format!("{sheet} export :as dxf :to assembly-{}.dxf\n", a.files),
            ))
        }
    }
}
