//! Design intent lives here, in typed Rust. The kernel never owns it.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mm(pub f64);

/// Sketch point positions of a piece of geometry: start 1, end 2, centre 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pos {
    Start = 1,
    End = 2,
    Centre = 3,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Geom {
    Line { a: (f64, f64), b: (f64, f64) },
    Circle { c: (f64, f64), r: Mm },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cons {
    Coincident(usize, Pos, usize, Pos),
    Horizontal(usize),
    Vertical(usize),
    /// Pin a vertex to the sketch origin.
    AtOrigin(usize, Pos),
    /// Horizontal / vertical length of a line.
    LengthX(usize, Mm),
    LengthY(usize, Mm),
    /// Vertex offset from the sketch origin.
    OffsetX(usize, Pos, Mm),
    OffsetY(usize, Pos, Mm),
    Radius(usize, Mm),
    /// The diameter as written; no halving between the source and the kernel.
    Diameter(usize, Mm),
}

/// What a sketch is drawn on.
#[derive(Clone, Debug, PartialEq)]
pub enum Support {
    /// The body's XY plane.
    Plane,
    /// One face of a feature's shape, by the name a Resolved reference gave it.
    Face { base: String, face: String },
}

/// A sketch on its support, lifted by `z` along the support's normal.
#[derive(Clone, Debug, PartialEq)]
pub struct Sketch {
    pub name: String,
    pub z: Mm,
    pub geom: Vec<Geom>,
    pub cons: Vec<Cons>,
    pub support: Support,
    /// How many features come before it in the history. It is made after them
    /// and before the next: a sketch on a face needs the feature that owns the face.
    pub after: usize,
    /// Where the origin of its frame should be, on the vertical axis: what the
    /// kernel's report of the sketch's placement is checked against.
    pub frame_z: Mm,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Feature {
    Pad {
        name: String,
        sketch: usize,
        length: Mm,
    },
    PocketThrough {
        name: String,
        sketch: usize,
    },
    /// Cut to a depth from the sketch plane, into the solid, and stop.
    PocketBlind {
        name: String,
        sketch: usize,
        depth: Mm,
    },
    /// Cut until the named face of the named feature's shape. The face name
    /// comes only from a Resolved reference.
    PocketUpTo {
        name: String,
        sketch: usize,
        base: String,
        face: String,
    },
    /// Rehearsal only, not lowered from the board: round the named edges of
    /// the named feature's shape. The edge names are the kernel's, given
    /// explicitly by whoever rehearses.
    Fillet {
        name: String,
        base: String,
        edges: Vec<String>,
        radius: Mm,
    },
    /// Bevel the named edges of the base feature's shape by `size`. Edge names
    /// come only from a Resolved reference.
    Chamfer {
        name: String,
        base: String,
        edges: Vec<String>,
        size: Mm,
    },
    /// Repeat the named feature `occurrences` times in all, `spacing` apart,
    /// along the horizontal or vertical axis of sketch `direction`.
    LinearPattern {
        name: String,
        original: String,
        direction: usize,
        along: Along,
        spacing: Mm,
        occurrences: u32,
    },
    /// Repeat the named feature `occurrences` times in all, equally spaced
    /// over `angle` degrees about the normal of sketch `direction` through its origin.
    PolarPattern {
        name: String,
        original: String,
        direction: usize,
        angle: f64,
        occurrences: u32,
    },
    /// Repeat the named feature by each row in turn: a grid when there are two.
    GridPattern {
        name: String,
        original: String,
        direction: usize,
        rows: Vec<Row>,
    },
}

/// Which way a row of copies runs in the plane of a sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
    X,
    Y,
}

/// A row of copies: `occurrences` in all, `spacing` apart, `along` the sketch's axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub along: Along,
    pub spacing: Mm,
    pub occurrences: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub name: String,
    pub sketches: Vec<Sketch>,
    pub features: Vec<Feature>,
}

impl Sketch {
    /// Fully constrained w x h rectangle with its lower-left corner on the origin.
    pub fn rectangle(name: impl Into<String>, z: Mm, w: Mm, h: Mm) -> Self {
        let (x, y) = (w.0, h.0);
        let geom = vec![
            Geom::Line {
                a: (0.0, 0.0),
                b: (x, 0.0),
            }, // 0 bottom
            Geom::Line {
                a: (x, 0.0),
                b: (x, y),
            }, // 1 right
            Geom::Line {
                a: (x, y),
                b: (0.0, y),
            }, // 2 top
            Geom::Line {
                a: (0.0, y),
                b: (0.0, 0.0),
            }, // 3 left
        ];
        use Cons::*;
        use Pos::*;
        let cons = vec![
            Coincident(0, End, 1, Start),
            Coincident(1, End, 2, Start),
            Coincident(2, End, 3, Start),
            Coincident(3, End, 0, Start),
            Horizontal(0),
            Horizontal(2),
            Vertical(1),
            Vertical(3),
            AtOrigin(0, Start),
            LengthX(0, w),
            LengthY(1, h),
        ];
        Sketch {
            name: name.into(),
            z,
            geom,
            cons,
            support: Support::Plane,
            after: 0,
            frame_z: z,
        }
    }

    /// Fully constrained circle centred at (cx, cy).
    pub fn circle(name: impl Into<String>, z: Mm, cx: Mm, cy: Mm, r: Mm) -> Self {
        use Cons::*;
        Sketch {
            name: name.into(),
            z,
            geom: vec![Geom::Circle { c: (cx.0, cy.0), r }],
            cons: vec![
                Radius(0, r),
                OffsetX(0, Pos::Centre, cx),
                OffsetY(0, Pos::Centre, cy),
            ],
            support: Support::Plane,
            after: 0,
            frame_z: z,
        }
    }
}
