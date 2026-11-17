//! Prints the Euler catalogue, V&S Appendix B, from the board's own delta
//! functions and kinds tables (the reason they are public): every entry is
//! computed as `postcondition(before, steps) − before` on the public API, and
//! an n-gon's entry is the linear form in n those computations fit (checked at
//! n = 3 to 8). Run by `scripts/euler-catalogue.py`, which splices the output
//! into the V&S between its markers (AGENTS rule 13). The conditions and the
//! kernel and receipt each entry was verified on are the catalogue's own
//! record, kept here beside the steps they describe.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::shadow_unrelated,
    clippy::as_conversions
)] // AGENTS rule 7: test code

use cad_board::api::{
    board::Facts,
    kinds::{FeatureKind, Number, Reaction},
    ledger::{Euler, Gap, KernelProfile, Operation, ProfileShape, Step, Turned, postcondition_on},
};

/// Nothing yet: what a first pad is made from.
const EMPTY: Facts = Facts {
    solids: 0,
    euler: Euler {
        vertices: 0,
        edges: 0,
        faces: 0,
        loops: 0,
        shells: 0,
        genus: 0,
    },
};

/// A box, the single solid a cut is made in.
const BOX: Facts = Facts {
    solids: 1,
    euler: Euler {
        vertices: 8,
        edges: 12,
        faces: 6,
        loops: 6,
        shells: 1,
        genus: 0,
    },
};

type Counts = [i64; 6];

fn counts(f: Facts) -> Counts {
    let e = f.euler;
    [e.vertices, e.edges, e.faces, e.loops, e.shells, e.genus].map(i64::from)
}

/// The change the steps predict from `before`, or the gap that stops them.
fn entry(before: Facts, steps: &[Step]) -> Result<Counts, Gap> {
    entry_on(before, steps, KernelProfile::Occt)
}

/// As `entry`, on a kernel of the given profile.
fn entry_on(before: Facts, steps: &[Step], profile: KernelProfile) -> Result<Counts, Gap> {
    let after = postcondition_on(before, steps, profile)?;
    let (a, b) = (counts(after), counts(before));
    Ok(std::array::from_fn(|i| a[i] - b[i]))
}

/// A count change as the catalogue writes it: `0`, `+2`, `−1`.
fn signed(v: i64) -> String {
    match v {
        0 => "0".to_owned(),
        v if v > 0 => format!("+{v}"),
        v => format!("−{}", -v),
    }
}

/// `a·n + b` as the catalogue writes it: `+2n`, `+n+2`, `0`.
fn linear(a: i64, b: i64) -> String {
    if a == 0 {
        return signed(b);
    }
    let n = match a {
        1 => "+n".to_owned(),
        -1 => "−n".to_owned(),
        a if a > 0 => format!("+{a}n"),
        a => format!("−{}n", -a),
    };
    match b {
        0 => n,
        b if b > 0 => format!("{n}+{b}"),
        b => format!("{n}−{}", -b),
    }
}

fn tuple(parts: &[String]) -> String {
    format!("({})", parts.join(","))
}

fn fixed(c: Counts) -> String {
    tuple(&c.map(signed))
}

/// What the steps for an n-gon predict, as a form in n: fitted at 3 and 4,
/// and checked at every n to 8, so a form that is not linear is refused.
fn in_n(before: Facts, steps: impl Fn(ProfileShape) -> Vec<Step>) -> Result<String, Gap> {
    let at = |n: u32| entry(before, &steps(ProfileShape::Polygon { sides: n }));
    let (three, four) = (at(3)?, at(4)?);
    let slope: Counts = std::array::from_fn(|i| four[i] - three[i]);
    let base: Counts = std::array::from_fn(|i| three[i] - 3 * slope[i]);
    for n in 5..=8 {
        let got = at(n)?;
        let want: Counts = std::array::from_fn(|i| slope[i] * i64::from(n) + base[i]);
        assert_eq!(got, want, "not linear in n at n = {n}");
    }
    Ok(tuple(&std::array::from_fn::<String, 6, _>(|i| {
        linear(slope[i], base[i])
    })))
}

fn gap(g: Gap) -> String {
    format!("gap: `{g:?}`")
}

fn or_gap(r: Result<String, Gap>) -> String {
    r.unwrap_or_else(gap)
}

/// A row computed on the kernel profile in use, which it names.
fn row(operation: &str, class: &str, entry: &str, conditions: &str, verified: &str) {
    let profile = KernelProfile::Occt.name();
    println!("| {operation} | {class} | {entry} | {profile} | {conditions} | {verified} |");
}

fn main() {
    use Operation::{Additive, SubtractiveBlind, SubtractiveThrough};
    let circle = ProfileShape::Circle;
    let sweep = |op: Operation| {
        move |s: ProfileShape| vec![Step::Sweep { shape: s, op }, Step::Boolean { shape: s, op }]
    };
    let pad = sweep(Additive);
    let through = sweep(SubtractiveThrough);
    let blind = sweep(SubtractiveBlind);

    println!(
        "| Operation | Shape class | Entry (V,E,F,L,S,G) | Kernel profile | Conditions | Verified |"
    );
    println!("| --- | --- | --- | --- | --- | --- |");
    row(
        "pad from nothing",
        "n-gon",
        &or_gap(in_n(EMPTY, pad)),
        "closed profile, no base",
        "kernel 1.1.4 (n = 4), cad-board-001-R2",
    );
    row(
        "pad from nothing",
        "circle",
        &or_gap(entry(EMPTY, &pad(circle)).map(fixed)),
        "closed profile, no base; the cylinder's seam counted",
        "1.1.4 (the tube's pad), cad-vocab-002",
    );
    row(
        "pad with holes in its profile",
        "circle inside the outline",
        &or_gap(entry(EMPTY, &[Step::InteriorThrough { shape: circle }]).map(fixed)),
        "added per hole to the outline's pad; each hole strictly inside the outline and apart",
        "1.1.4 (two-hole slab, tube), cad-vocab-002",
    );
    row(
        "pad with holes in its profile",
        "n-gon inside the outline",
        &or_gap(in_n(EMPTY, |s| vec![Step::InteriorThrough { shape: s }])),
        "as above",
        "1.1.4 (frame), cad-vocab-002",
    );
    row(
        "through cut",
        "circle",
        &or_gap(entry(BOX, &through(circle)).map(fixed)),
        "one solid; the profile strictly inside both end faces, judged against the one pad the history rests on (through more than one pad, or on a face the kernel has not framed yet, it is the kernel's: gen-33, cad-core-007 ruling 1, but a circle judged on the kernel's shape, below); seam counted",
        "1.1.4, cad-board-001-R2; cad-core-008",
    );
    row(
        "through cut",
        "n-gon",
        &or_gap(in_n(BOX, through)),
        "as above",
        "1.1.4, cad-ref-002",
    );
    // T5.1 (register v0.3 REG-A1/A4–A8, one row as ruled on cad-core-008):
    // judged on the kernel's shape, whatever came before
    let framed = "sketched on a framed plane face of the solid it goes into, its one circle strictly inside the face as the kernel shaped it (clear of every edge, an arc a fillet left cleared by its whole circle; inside by parity)";
    row(
        "through cut",
        "circle on a framed plane face, judged on the kernel's shape",
        &or_gap(entry(BOX, &through(circle)).map(fixed)),
        &format!(
            "{framed}; leaving by one plane face, the nearest behind it facing the other way, the circle strictly inside that too; no other face meeting the cylinder from the entry on, past the exit too; apart from every earlier cut (a dress-up's change to the faces is in the shape judged); the face's name is not a condition"
        ),
        "1.1.4 (each side of a chamfered and filleted block, and a bossed one: `cad-engine/tests/catalogue.rs`), register v0.3 REG-A1/A4–A8, cad-core-009",
    );
    // k disjoint cuts in one pocket: the steps of each, summed
    let one = entry(BOX, &through(circle));
    let k_cuts = |k: usize| entry(BOX, &through(circle).repeat(k));
    let composed = match (one, k_cuts(2), k_cuts(3)) {
        (Ok(one), Ok(two), Ok(three))
            if two == one.map(|v| 2 * v) && three == one.map(|v| 3 * v) =>
        {
            format!("k × {}", fixed(one))
        }
        (Err(g), _, _) | (_, Err(g), _) | (_, _, Err(g)) => gap(g),
        (Ok(_), Ok(_), Ok(_)) => "not k × the circle's entry".to_owned(),
    };
    row(
        "k disjoint through cuts, one pocket",
        "circles",
        &composed,
        "outlines apart",
        "1.1.4, cad-ref-002",
    );
    row(
        "blind cut",
        "circle",
        &or_gap(entry(BOX, &blind(circle)).map(fixed)),
        "one solid; depth short of the far face; inside the face it enters",
        "1.1.4, cad-ref-002",
    );
    row(
        "blind cut",
        "n-gon",
        &or_gap(in_n(BOX, blind)),
        "as above",
        "1.1.4, cad-ref-002",
    );
    let mut ring = blind(circle);
    ring.push(Step::Island { shape: circle });
    row(
        "blind cut by a ring (a groove)",
        "circle in a circle",
        &or_gap(entry(BOX, &ring).map(fixed)),
        "the blind cut of the outer plus the island the inner leaves standing (the island has the blind cut's numbers)",
        "1.1.4 (Ø40/Ø20, 20 deep), cad-ref-003",
    );
    // a counterbore: the blind circle, then a circle on through from its floor
    let recessed = postcondition_on(BOX, &blind(circle), KernelProfile::Occt);
    row(
        "through cut from a blind cut's floor (a counterbore's shank)",
        "circle on the floor of a blind circle",
        &or_gap(recessed.and_then(|r| entry(r, &through(circle))).map(fixed)),
        "a pocket or hole of one circle, through, sketched on the floor of the cut before it (`floor-of`), its outline strictly inside that floor; the floor's cut blind, of one circle, predicted, and apart from every cut before it; anything else the shank crosses is the kernel's",
        "1.1.4 (the fixture plate's 4 and the shop housing's 2 shanks), cad-core-004 REG-A1, cad-core-005",
    );
    for k in [1, 2] {
        row(
            "fillet / chamfer",
            &format!(
                "{k} isolated straight edge{}",
                if k == 1 { "" } else { "s" }
            ),
            &or_gap(entry(BOX, &[Step::LocalOp { edges: k }]).map(fixed)),
            "convex edges between planar faces, no two sharing a vertex; none ending on or lying on a face a cut or a dress-up made (gen-58, cad-core-007 ruling 1); apart from every earlier cut and dress-up",
            "1.1.4, cad-vocab-002, cad-ref-001; cad-core-008",
        );
    }
    // closed loops (T5.0, register v0.2 REG-A1 and REG-A3): a loop of n
    // edges round one face, each corner splitting in two
    let loops = |per: u32| {
        move |s: ProfileShape| match s {
            ProfileShape::Polygon { sides } => vec![Step::Loops { edges: per * sides }],
            ProfileShape::Circle => Vec::new(),
        }
    };
    let loop_conditions = "every edge a line, convex between two planes, the loop round one planar face; no edge touching a face a cut or a dress-up made; apart from every earlier cut and dress-up";
    row(
        "chamfer",
        "a loop of n straight edges round one planar face (a pad's top)",
        &or_gap(in_n(BOX, loops(1))),
        loop_conditions,
        "1.1.4 (n = 4, the flange's top), register v0.2 REG-A1, cad-core-008",
    );
    row(
        "fillet",
        "two such loops of n, both ends of a prism's sides",
        &or_gap(in_n(BOX, loops(2))),
        &format!(
            "{loop_conditions}; the two loops apart by more than the radius each way (2r < t, the pad t long): at r ≥ t/2 the roundings meet across the side, the kernel's"
        ),
        "1.1.4 (n = 4, the flange 8 long at r 3), register v0.2 REG-A3, cad-core-008",
    );
    row(
        "chamfer",
        "a hole's rim: one full circle between a plane and the hole's wall",
        &or_gap(entry(BOX, &[Step::Rim]).map(fixed)),
        "written round the cut (`around`); the circle strictly inside the face by more than the size (every other edge of the face beyond the bevel's reach), the wall longer than the size; touching no face a cut or a dress-up made but its own wall; apart from every other earlier cut and dress-up",
        "1.1.4 (the spindle housing's lead-in), register v0.2 REG-A2, cad-core-008",
    );
    // T5.1 (register v0.3 REG-A2): the sides after the top is chamfered round
    let on_bevels = |s: ProfileShape| match s {
        ProfileShape::Polygon { sides } => vec![Step::OnBevels { edges: sides }],
        ProfileShape::Circle => Vec::new(),
    };
    row(
        "fillet",
        "n straight edges of a prism's sides, each ending on a corner of a chamfer round its top",
        &or_gap(in_n(BOX, on_bevels)),
        "lines, no two meeting, each between two planes no cut or dress-up made, ending at one end on two bevels and at the other on planes no cut or dress-up made; every dress-up the round meets a chamfer of one loop, predicted; every earlier cut apart from the edges filleted (else the kernel's)",
        "1.1.4 (n = 4, r under and over the bevel's size), register v0.3 REG-A2, cad-core-009",
    );
    // a pattern of a through hole: copies of its delta, the original once
    let hole = Step::Boolean {
        shape: circle,
        op: SubtractiveThrough,
    };
    let transform = match hole.delta(BOX) {
        Ok(source) => {
            let at = |k: u32| {
                entry(
                    BOX,
                    &[Step::Transform {
                        source,
                        instances: k,
                    }],
                )
            };
            match (one, at(2), at(4)) {
                (Ok(one), Ok(two), Ok(four)) if two == one && four == one.map(|v| 3 * v) => {
                    format!(
                        "(copies − 1) × the source's entry: {} for 2 of a through hole",
                        fixed(two)
                    )
                }
                (Err(g), _, _) | (_, Err(g), _) | (_, _, Err(g)) => gap(g),
                (Ok(_), Ok(_), Ok(_)) => "not (copies − 1) × the source".to_owned(),
            }
        }
        Err(g) => gap(g),
    };
    row(
        "linear / polar pattern",
        "any pocket",
        &transform,
        "copies disjoint from each other and inside the face",
        "1.1.4, cad-vocab-002, cad-ref-002",
    );
    // a boss (T5.0, register v0.2 REG-A4): the blind cut turned out
    let boss = |s: ProfileShape| vec![Step::Boss { shape: s }];
    let boss_conditions = "one outline and no hole, sketched on a face of the one pad before it and facing out of it, strictly inside that face; apart from every cut and dress-up before it";
    row(
        "pad onto an existing solid (a boss)",
        "n-gon standing on a face",
        &or_gap(in_n(BOX, boss)),
        boss_conditions,
        "1.1.4 (n = 4, the choice example's block), register v0.2 REG-A4, cad-core-008",
    );
    row(
        "pad onto an existing solid (a boss)",
        "circle standing on a face",
        &or_gap(entry(BOX, &boss(circle)).map(fixed)),
        boss_conditions,
        "not verified (the blind circle's, cad-ref-002)",
    );
    row(
        "pad onto an existing solid (a boss)",
        "circle on a framed plane face, judged on the kernel's shape",
        &or_gap(entry(BOX, &boss(circle)).map(fixed)),
        &format!(
            "{framed}; no other face meeting the cylinder it stands in; apart from every earlier cut (a dress-up's change to the faces is in the shape judged)"
        ),
        "1.1.4 (on the front, a side and the bottom of a chamfered and filleted block: `cad-engine/tests/catalogue.rs`), register v0.3 REG-A3, cad-core-009",
    );
    row(
        "pad onto an existing solid",
        "any other",
        &or_gap(entry(BOX, &pad(circle)).map(fixed)),
        "contact decides; the kernel settles it",
        "cad-vocab-002",
    );
    row(
        "blind cut into an import's face",
        "circle",
        &or_gap(entry(BOX, &blind(circle)).map(fixed)),
        "the sketch on one planar face of a body an import begins; circles, no hole; each strictly inside the face (clear of its edges, inside by parity) and its cylinder, to the depth, clear of every other face of the kernel's shape",
        "1.1.4 (the spigot cap's dowel), register v0.2 REG-A5, cad-core-008",
    );
    // solid operations (cad-core-003 step 2): Part's, on two bodies' tips;
    // judged from how the two lie, the base A and the tool B
    let lie = "each the last made of its body; how they lie judged from their pads' prisms";
    for (operation, class, entry_text, conditions, verified) in [
        (
            "fuse",
            "A and B apart",
            "A + B, two solids (read back as two)".to_owned(),
            format!("their boxes strictly apart; {lie}"),
            "1.1.4 (the housing and a block apart), cad-core-003",
        ),
        (
            "fuse",
            "B strictly inside A, or A inside B",
            "the outer's own: 0, or B − A".to_owned(),
            format!(
                "the inner's box strictly inside the outer's first pad, apart from all it had added; {lie}"
            ),
            "not verified (the common's and the cut's, below)",
        ),
        (
            "common",
            "B strictly inside A",
            "B − A: B's own".to_owned(),
            format!("as above; {lie}"),
            "1.1.4 (a block inside the housing), cad-core-003",
        ),
        (
            "cut",
            "B strictly inside A (a void)",
            "B's counts added, a second shell".to_owned(),
            format!("as above; {lie}"),
            "1.1.4 (a block inside the housing), cad-core-003",
        ),
        (
            "cut",
            "A and B apart",
            "0".to_owned(),
            format!("their boxes strictly apart; {lie}"),
            "not verified",
        ),
        (
            "cut",
            "B a prism through A's first pad",
            format!(
                "the through cut of B's profile: {} for a circle",
                or_gap(entry(BOX, &through(circle)).map(fixed))
            ),
            format!(
                "along A's pad's axis, B's outline strictly inside A's, beyond both its faces, apart from all A had added; no earlier cut crossing B; {lie}"
            ),
            "1.1.4 (the dowel through the bossed housing), cad-core-003",
        ),
        (
            "cut",
            "B a prism into A's first pad from one face",
            format!(
                "the blind cut of B's profile: {} for a circle",
                or_gap(entry(BOX, &blind(circle)).map(fixed))
            ),
            format!("as above, beyond one face and ending short of the other; {lie}"),
            "not verified (the blind pocket's, cad-ref-002)",
        ),
    ] {
        row(operation, class, &entry_text, &conditions, verified);
    }
    // a revolve from nothing: each element of the profile sweeps one face
    // by its kind, so its entry is the profile's, element by element
    // (cad-core-002): the shaft of two journals and its body, and what each
    // element adds to a profile, with its corner off the axis
    let revolve = |t: Turned| vec![Step::Revolve(t)];
    let shaft = Turned::new(3, 2, 2, 6, true);
    row(
        "revolve from nothing",
        "a turned profile on the axis: 3 lines along it, 2 shoulders, 2 ends",
        &or_gap(entry(EMPTY, &revolve(shaft)).map(fixed)),
        "one profile, lines only, on one side of the axis, touching it; a full turn",
        "1.1.4 (the stepped shaft), cad-core-002",
    );
    let more = |with: Turned| match (entry(EMPTY, &revolve(shaft)), entry(EMPTY, &revolve(with))) {
        (Ok(a), Ok(b)) => fixed(std::array::from_fn(|i| b[i] - a[i])),
        (Err(g), _) | (_, Err(g)) => gap(g),
    };
    for (class, with, verified) in [
        (
            "each line along the axis off it (a cylinder), with its corner",
            Turned::new(4, 2, 2, 7, true),
            "1.1.4 (the stepped shaft, the collar), cad-core-002",
        ),
        (
            "each slanted line off it (a cone), with its corner",
            Turned::new(4, 2, 2, 7, true),
            "1.1.4 (the nose taper), cad-core-002",
        ),
        (
            "each line square to it off it (an annulus), with its corner",
            Turned::new(3, 3, 2, 7, true),
            "1.1.4 (the shoulders, the relief's wall), cad-core-002",
        ),
    ] {
        row(
            "revolve from nothing",
            class,
            &more(with),
            "added to the profile's entry; a line on the axis adds nothing, a line from it (an end) is a disc",
            verified,
        );
    }
    row(
        "revolve from nothing",
        "a ring clear of the axis (4 lines)",
        &or_gap(entry(EMPTY, &revolve(Turned::new(2, 2, 0, 4, false))).map(fixed)),
        "the profile touching the axis nowhere: a hole through the middle",
        "1.1.4 (the washer), cad-core-002",
    );
    // cuts into a solid of revolution, judged against its half-section
    // (cad-core-003 step 1, cad-core-002 ruling 5): a groove is the section
    // less its box turned; a prism the faces its band of radii meets
    let lathe =
        postcondition_on(EMPTY, &revolve(shaft), KernelProfile::Occt).expect("the shaft turns");
    let lathe_cut =
        "no earlier cut crossing (a through cut's footprint bounded at the face it leaves by)";
    for (class, to, verified) in [
        (
            "a box at a shoulder, its far wall running on into it",
            Turned::new(4, 3, 2, 8, true),
            "1.1.4 (the spindle's thread relief), cad-core-003",
        ),
        (
            "a box clear of both ends of a cylinder",
            Turned::new(5, 4, 2, 10, true),
            "1.1.4 (the test shaft's body, the collar), cad-core-003",
        ),
    ] {
        row(
            "groove into a revolve",
            class,
            &or_gap(entry(lathe, &[Step::Groove { from: shaft, to }]).map(fixed)),
            &format!(
                "the half-section less the groove's box, turned, less the half-section turned: four lines square to and along the axis, on the revolve's plane and side, about its axis; clear of the profile's ends and of the axis; open to the outside between its walls; what then runs on in one line is one face (refined); {lathe_cut}"
            ),
            verified,
        );
    }
    let square = "each outline's radii strictly inside the face square to the axis it enters (an annulus, or a disc for one about the axis), the material behind it";
    for (class, entry_text, conditions, verified) in [
        (
            "circle, blind",
            or_gap(entry(lathe, &blind(circle)).map(fixed)),
            format!("{square} to the floor; {lathe_cut}"),
            "1.1.4 (the test shaft's centre drill), cad-core-003",
        ),
        (
            "n-gon, blind",
            or_gap(in_n(lathe, blind)),
            "as above".to_owned(),
            "1.1.4 (n = 4, the spindle's drive slot), cad-core-003",
        ),
        (
            "circle, through",
            or_gap(entry(lathe, &through(circle)).map(fixed)),
            format!(
                "{square} up to a face square to the axis covering the radii it leaves by, nothing beyond; {lathe_cut}"
            ),
            "1.1.4 (the spindle's bolt circle, 8 holes), cad-core-003",
        ),
        (
            "n-gon, through",
            or_gap(in_n(lathe, through)),
            "as above".to_owned(),
            "not verified (the n-gon through a pad's, cad-ref-002)",
        ),
    ] {
        row(
            "cut into a revolve, square to its axis",
            class,
            &entry_text,
            &conditions,
            verified,
        );
    }
    let side = "a rectangle along the axis, into one cylinder strictly inside its span along the axis, its floor's corners inside the cylinder, the material under it to the floor, clear of the seam's half-plane (the revolve's own plane, the profile's side)";
    let rect = ProfileShape::Polygon { sides: 4 };
    row(
        "cut into a revolve from the side (a keyway)",
        "rectangle, its sketch clear of the cylinder",
        &or_gap(entry(lathe, &blind(rect)).map(fixed)),
        &format!("{side}; {lathe_cut}"),
        "1.1.4 (the test shaft's keyway; a keyway 1 above the drive, probed), cad-core-003",
    );
    let mut touching = blind(rect);
    touching.push(Step::Touch { arcs: 2 });
    row(
        "cut into a revolve from the side (a keyway)",
        "rectangle, its sketch on the plane touching the cylinder",
        &or_gap(entry(lathe, &touching).map(fixed)),
        &format!(
            "as above, the line of contact across the profile: the kernel leaves a vertex where it meets each end wall's arc; {lathe_cut}"
        ),
        "1.1.4 (the spindle's keyway), cad-core-003",
    );
    // register v0.5 (T6.6, cad-core-019): a keyway from a turned part's bore,
    // and a groove turned through a pad
    row(
        "cut into a revolve from its bore (a keyway in a hub)",
        "rectangle along the axis, from the bore into the hub",
        &or_gap(entry(lathe, &[Step::Keyway]).map(fixed)),
        &format!(
            "the solid's first feature a revolve and the bore a groove from its axis, on its plane, over the keyway's whole length; a rectangle along the axis cut from the bore outward, its floor across the bore's wall and short of the hub's outside; open at both ends of the bore; clear of the seam; apart from every other earlier cut; {lathe_cut}"
        ),
        "1.1.4 (the drive's and the motor's pulleys: `cad-engine/tests/catalogue.rs`), register v0.5 REG-A3 as ratified on cad-core-019, cad-core-019",
    );
    row(
        "groove into a pad (a bore turned end to end)",
        "a rectangle with one side on the axis: a cylinder",
        &or_gap(entry(BOX, &through(circle)).map(fixed)),
        "the body one pad of one rectangle with nothing after it but cuts; the axis a frame axis; the cylinder strictly inside the box's two end faces and spanning it; apart from every earlier cut, counted outline by outline (REG-A2): a through circle",
        "1.1.4 (the bearing blocks' and the half-nut's bores: `cad-engine/tests/catalogue.rs`), register v0.5 REG-A1, cad-core-019",
    );
    // decided before any delta is asked for, by the checker
    for (operation, class, decision, verified) in [
        (
            "fillet / chamfer",
            "edges meeting at a vertex",
            "gap: the kernel settles (observed (+3,+5,+2,+2,0,0) for two on the plate)",
            "1.1.4, cad-vocab-002",
        ),
        (
            "fillet / chamfer",
            "edges ending on, or lying on, a face an earlier cut or dress-up made",
            "gap: `NeedsRehearsal(LocalOperation)` until its delta is catalogued (cad-core-007 ruling 1: allow and verify, never allow and assume); a face's history says what made it",
            "1.1.4 (tier 3, seed 20261024: gen-4, gen-6, gen-58 contradicted at b109a22; a chamfer round a top after its corners are rounded), cad-core-008",
        ),
        (
            "chamfer / fillet",
            "circular edge, but a chamfer of a hole's rim (above)",
            "gap: the kernel settles (observed (+1,+2,+1,+1,0,0) on the housing)",
            "1.1.4, cad-ref-001",
        ),
        (
            "through cut",
            "a profile reaching the edge of the pad (a notch)",
            "gap: the kernel settles (observed (+4,+6,+2,+2,0,0) for a corner notch)",
            "1.1.4, cad-ref-005",
        ),
        (
            "a cut crossing an earlier cut or a dress-up",
            "any",
            "gap: `NeedsRehearsal`, the crossing named",
            "cad-ref-003, cad-ref-004",
        ),
        (
            "through cut by a ring",
            "ring",
            "refused at check (would split the solid, C0045)",
            "ruling on cad-ref-002",
        ),
        (
            "revolve",
            "an arc, a circle, or a slanted line from the axis (a cone to a point)",
            "gap: `NotModelled`, the kernel settles",
            "cad-core-002",
        ),
        (
            "revolve onto a solid; a groove or a cut into a revolve the half-section cannot place",
            "any other (a sketch cutting the cylinder it opens through, a groove at an end or closed inside, a cut over the seam or between faces)",
            "gap: `NeedsRehearsal(BooleanWithBase)`, the kernel settles (a groove's footprint is the box about the axis its profile turns through)",
            "1.1.4 (a keyway sketched below the body's top), cad-core-003",
        ),
        (
            "~~fuse / cut / common~~",
            "~~any other (A and B meeting: a boss on a face, a tool across a face)~~",
            "struck: the words are removed (T8.0, T8.1); returns with the word",
            "1.1.4 (the boss on the housing), cad-core-003",
        ),
        (
            "~~cut, B holding A; common, A and B apart~~",
            "~~nothing would be left~~",
            "struck: the words are removed (T8.0, T8.1); returns with the word (was C0081)",
            "cad-core-003",
        ),
        (
            "import",
            "any (a solid read from a STEP file, with no history)",
            "gap: `Imported`, the kernel reads the file's counts; a cut into it is the kernel's to count too (`NeedsRehearsal(BooleanWithBase)`: it has no pad whose outline holds the cut), but a blind circle into a planar face of it (above)",
            "1.1.4 (the turned cap, V6 E9 F6 L9 S1 G1), cad-core-003",
        ),
        (
            "pattern of a cut into a revolve",
            "copies turned off the world's axes",
            "gap: `NeedsRehearsal(Transform)`, the kernel settles: a footprint holds outlines along the world's axes only, so the copies are not judged",
            "1.1.4 (the spindle's 24 drive slots), cad-core-003",
        ),
        (
            "revolve",
            "a profile across the axis, or two lines run on along one line",
            "refused at check (no solid of revolution; one line drawn once, C0079)",
            "cad-core-002",
        ),
    ] {
        row(
            operation,
            class,
            decision,
            "decided by the checker before a delta is asked",
            verified,
        );
    }
    // the same circles under a profile with no seams: written out, a row verified when measured
    println!();
    println!(
        "The kernel profile (ruled 2026-10-22, receipt cad-core-001): the entries above assume {}; the board predicts on the profile its kernel reports (T5.4a box iii). Under a profile with {} the same features would count as below, an edge fewer and a loop more for each cylinder wall (a prism counts alike under both). Written out from the board's own delta functions (`postcondition_on`); verified only where the row says so, on the kernel's own B-rep. The STEP that kernel writes carries the seam all the same and counts as OCCT's does (Fusion 2706.1.17, cad-core-034-R3).",
        KernelProfile::Occt.name(),
        KernelProfile::Unseamed.name()
    );
    println!();
    println!("| Operation | Shape class | Entry (V,E,F,L,S,G) | Kernel profile | Verified |");
    println!("| --- | --- | --- | --- | --- |");
    let unseamed = KernelProfile::Unseamed;
    let mut ring = blind(circle);
    ring.push(Step::Island { shape: circle });
    for (operation, class, before, steps) in [
        ("pad from nothing (a boss)", "circle", EMPTY, pad(circle)),
        (
            "pad with holes in its profile",
            "circle inside the outline",
            EMPTY,
            vec![Step::InteriorThrough { shape: circle }],
        ),
        ("through cut (a bore)", "circle", BOX, through(circle)),
        ("blind cut", "circle", BOX, blind(circle)),
        (
            "blind cut by a ring (a groove)",
            "circle in a circle",
            BOX,
            ring,
        ),
        (
            "revolve from nothing (the stepped shaft)",
            "3 cylinders, 2 annuli, 2 discs",
            EMPTY,
            revolve(shaft),
        ),
    ] {
        println!(
            "| {operation} | {class} | {} | {} | {} |",
            or_gap(entry_on(before, &steps, unseamed).map(fixed)),
            unseamed.name(),
            if operation == "through cut (a bore)" {
                "verified: ShapeManager B-rep, Fusion 2706.1.17, the plate (cad-core-034-R3)"
            } else if operation == "blind cut" {
                "verified: ShapeManager B-rep, Fusion 2706.1.17, a plate's stopped bore (cad-core-034-R4)"
            } else if unseamed.verified() {
                "verified"
            } else {
                "unverified"
            }
        );
    }
    println!();
    println!(
        "The reactions, and the numbers each one's delta depends on (`Reaction::depends_on`, cad-ref-004 ruling 2): a number not listed changes no count of the reaction within the shape class its word sets out, so a `?` there is carried on the counts before it, within the bound the class sets (`holds_while`)."
    );
    println!();
    println!("| Reaction | Delta depends on | Within |");
    println!("| --- | --- | --- |");
    for r in Reaction::ALL {
        println!(
            "| {r:?} | {} | {} |",
            depends(|n| r.depends_on(n)),
            within(r)
        );
    }
    println!();
    println!("Feature kinds and the reactions they reduce to (the kinds table, layer 5):");
    println!();
    println!("| Feature | Reactions | Delta depends on |");
    println!("| --- | --- | --- |");
    for k in FeatureKind::ALL {
        let reactions: Vec<String> = k.reactions().iter().map(|r| format!("{r:?}")).collect();
        println!(
            "| {k:?} | {} | {} |",
            reactions.join(", "),
            depends(|n| k.depends_on(n))
        );
    }
}

/// The numbers a delta depends on, by name, or `nothing`.
fn depends(on: impl Fn(Number) -> bool) -> String {
    let names: Vec<&str> = Number::ALL
        .into_iter()
        .filter(|n| on(*n))
        .map(Number::name)
        .collect();
    if names.is_empty() {
        "nothing".to_owned()
    } else {
        names.join(", ")
    }
}

/// What holds the delta fixed, in the shape class the reaction's word sets out:
/// the record beside the reaction, as the conditions are beside the steps.
fn within(r: Reaction) -> &'static str {
    match r {
        Reaction::SweepProfile => {
            "a pad's length, a profile's diameter: the swept solid's counts are its profile's"
        }
        Reaction::BooleanWithBase => {
            "a cut's depth, a hole's diameter: while a through hole stays strictly inside the face it enters (Ø below twice the room to the edge), a blind cut short of the material behind its face, a pad's top at or below its sketch"
        }
        Reaction::LocalOperation => {
            "a fillet's radius, a chamfer's size: while the edges are apart and clear of every cut before"
        }
        Reaction::Transform => "the number of copies: each adds a copy of the source's delta",
    }
}
