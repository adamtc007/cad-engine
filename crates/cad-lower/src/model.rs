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
    Line {
        a: (f64, f64),
        b: (f64, f64),
    },
    Circle {
        c: (f64, f64),
        r: Mm,
    },
    /// An arc of the circle about `c` of radius `r`, counter-clockwise from
    /// the angle `from` to `to`, in radians from the sketch's x axis: where
    /// the solver starts it, its ends then held by the constraints.
    Arc {
        c: (f64, f64),
        r: Mm,
        from: f64,
        to: f64,
    },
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
    /// Vertex on the sketch's horizontal axis (y = 0), or on its vertical axis (x = 0).
    OnAxisX(usize, Pos),
    OnAxisY(usize, Pos),
    Radius(usize, Mm),
    /// The diameter as written; no halving between the source and the kernel.
    Diameter(usize, Mm),
}

/// Where a sketch lies in the world: the origin of its frame and its axes,
/// `z = x × y`. The numbers are the board's frame: `:at` and the kernel's facts
/// about the face the sketch is drawn on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub origin: [f64; 3],
    pub x: [f64; 3],
    pub y: [f64; 3],
    pub z: [f64; 3],
}

impl Placement {
    /// The XY plane lifted by `z`.
    pub fn xy(z: Mm) -> Placement {
        Placement {
            origin: [0.0, 0.0, z.0],
            x: [1.0, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            z: [0.0, 0.0, 1.0],
        }
    }
}

/// A sketch, placed in the world by its frame. What the kernel reports of the
/// sketch's placement is checked against the same frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Sketch {
    pub name: String,
    pub frame: Placement,
    pub geom: Vec<Geom>,
    pub cons: Vec<Cons>,
    /// How many features come before it in the history. It is made after them
    /// and before the next, so the feature tree reads in the order written.
    pub after: usize,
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
    /// over `angle` degrees about the normal of sketch `direction` through its
    /// origin, or about the datum axis `about`.
    PolarPattern {
        name: String,
        original: String,
        direction: usize,
        about: Option<String>,
        angle: f64,
        occurrences: u32,
    },
    /// Turn the sketch a full turn about its horizontal (`X`) or vertical
    /// (`Y`) axis into a solid.
    Revolution {
        name: String,
        sketch: usize,
        about: Along,
    },
    /// Turn the sketch a full turn about its horizontal or vertical axis and
    /// cut it away.
    Groove {
        name: String,
        sketch: usize,
        about: Along,
    },
    /// Repeat the named feature by each row in turn: a grid when there are two.
    GridPattern {
        name: String,
        original: String,
        direction: usize,
        rows: Vec<Row>,
    },
    /// Two solids made one by a solid operation, outside any body: the
    /// named features, each its body's tip (T4.3).
    Boolean {
        name: String,
        op: BooleanOp,
        base: String,
        tool: String,
    },
    /// A solid read from a file, outside any body, with no history (T4.3):
    /// the file at `path`, read as it was hashed (`hash`, in hex, so a
    /// changed file is a changed document).
    Import {
        name: String,
        path: String,
        hash: String,
        /// In a file of several bodies, the one it brings in, by its place
        /// in the file's order (T6.6); `None` for the file's one solid.
        solid: Option<usize>,
    },
}

/// A solid operation's kind (T4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanOp {
    Fuse,
    Cut,
    Common,
}

/// A body the history starts, after the first: at the feature index `at`,
/// named `name`, on the feature `base` where it goes on from a boolean
/// or an import (T4.3); a blank's starts on nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyStart {
    pub at: usize,
    pub name: String,
    pub base: Option<String>,
}

impl Feature {
    /// The feature's object name in the document.
    pub fn name(&self) -> &str {
        match self {
            Feature::Pad { name, .. }
            | Feature::PocketThrough { name, .. }
            | Feature::PocketBlind { name, .. }
            | Feature::PocketUpTo { name, .. }
            | Feature::Fillet { name, .. }
            | Feature::Chamfer { name, .. }
            | Feature::LinearPattern { name, .. }
            | Feature::PolarPattern { name, .. }
            | Feature::GridPattern { name, .. }
            | Feature::Revolution { name, .. }
            | Feature::Groove { name, .. }
            | Feature::Boolean { name, .. }
            | Feature::Import { name, .. } => name,
        }
    }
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

/// What a datum is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatumShape {
    /// A line along its placement's z axis.
    Line,
    /// A plane square to its placement's z axis.
    Plane,
}

/// A datum object, placed where the board says it lies.
#[derive(Clone, Debug, PartialEq)]
pub struct Datum {
    pub name: String,
    pub shape: DatumShape,
    pub placement: Placement,
    /// How many features come before it in the history.
    pub after: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub name: String,
    pub sketches: Vec<Sketch>,
    pub features: Vec<Feature>,
    pub datums: Vec<Datum>,
    /// The bodies the history starts after the first, in order (T4.3): a
    /// blank's, and the one a boolean's history goes on in.
    pub bodies: Vec<BodyStart>,
    /// The drawing of the body: made after the history, of the finished part.
    pub drawing: Drawing,
    /// The features whose topology the run reports in full (faces, edges and
    /// vertices with their geometry), by object name; the rest are reported
    /// by counts (cad-asm-007 ruling 5). Lowering names every feature; a
    /// build narrows it to the tip and what the board's references read.
    pub in_full: Vec<String>,
    /// The features whose own shape's validity the run reads, by object name
    /// (cad-core-000 ruling 1, Law 14 as amended): the body's shape, the tip,
    /// is read every round. Lowering names every feature; a build asks none
    /// while the tip is valid, and, where it is not, each whose content it
    /// has not seen valid.
    pub valid_of: Vec<String>,
}

/// A sheet size; the template of that size is the executor's to find.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageSize {
    /// A4 landscape.
    A4,
    /// A3 landscape.
    A3,
}

/// A drawing page on the template of its size.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub name: String,
    pub size: PageSize,
    /// What the title block says; blank where the source said nothing.
    pub title: String,
    pub number: String,
    pub drawn_by: String,
    pub revision: String,
    /// The date as the source wrote it.
    pub date: String,
    pub material: String,
    /// Which sheet of the drawing this is, as written ("1 of 2").
    pub page: String,
    /// `1:2`, or `AS SHOWN` where the views are not all at one scale; blank
    /// for a sheet with no view.
    pub scale: String,
}

/// A view of the finished body on a page: looking along `-direction` (the
/// direction points from the part to the viewer), `x_direction` running to the
/// right, drawn at `scale` with its centre at `x`, `y` mm on the page.
///
/// An item of a projection group is a view too: it is added to its group by
/// the kind of projection it is (`Front` the anchor, `Top`, `Right`, ...), the
/// group sets it out and scales it, and only the anchor's direction is set.
#[derive(Clone, Debug, PartialEq)]
pub struct PartView {
    pub name: String,
    pub page: String,
    pub direction: [f64; 3],
    pub x_direction: [f64; 3],
    pub scale: f64,
    pub x: f64,
    pub y: f64,
    pub in_group: Option<GroupItem>,
    pub section: Option<SectionCut>,
    /// Points the view marks (in its own coordinates, about its centre), where
    /// a dimension waiting on a value is drawn.
    pub marks: Vec<[f64; 2]>,
}

/// A section view: cut from the view `base` on the plane through `origin`
/// square to `normal` (towards the viewer, the section's direction), the
/// arrows on the base view pointing the way it looks.
#[derive(Clone, Debug, PartialEq)]
pub struct SectionCut {
    pub base: String,
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub looking: Looking,
}

/// Which way a section looks across its base view, as the kernel names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Looking {
    Up,
    Down,
    Left,
    Right,
}

/// How a dimension is measured: true, from the solid's elements its 3D
/// references name, or in the view from its 2D references alone (what a
/// section's cut shows is not an element of the solid).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measured {
    True,
    Projected,
}

/// What a dimension's text shows: its value; its value as a diameter (a
/// distance across the two lines a section cuts through a bore); or `?`, a
/// value not yet given (Law 12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DimText {
    Value,
    Diameter,
    Unknown,
    /// A thread's callout: its designation (`Tr16x4`), in place of its value.
    Callout(String),
}

/// Where a view stands in its projection group: the group, and the kind of
/// projection the kernel names its place by.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupItem {
    pub group: String,
    pub kind: ItemKind,
}

/// A place in a projection group, as the kernel names it: `Front` is the
/// anchor, the others stand about it (third angle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Front,
    Top,
    Bottom,
    Left,
    Right,
    Rear,
}

/// A third-angle projection group on a page: one source, one scale, the
/// anchor at `x`, `y`; its items are views (`PartView::in_group`).
#[derive(Clone, Debug, PartialEq)]
pub struct ProjGroup {
    pub name: String,
    pub page: String,
    pub scale: f64,
    pub x: f64,
    pub y: f64,
}

/// What a dimension measures, as the kernel's dimension types name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimKind {
    Distance,
    DistanceX,
    DistanceY,
    Diameter,
    Radius,
    Angle,
}

/// A dimension in a view, measured true: on the view's edge or vertices
/// `view_refs` (its 2D references) and the solid's edge or vertices `refs` of
/// the feature `base` that they depict (its 3D references). Every name comes
/// from a Resolved reference, on the solid and then in the view; none is an
/// index guessed.
#[derive(Clone, Debug, PartialEq)]
pub struct Dim {
    pub name: String,
    pub page: String,
    pub view: String,
    pub kind: DimKind,
    pub measured: Measured,
    pub text: DimText,
    /// Where its label is placed: millimetres on the sheet from the view's
    /// centre, x across and y up; `None` leaves the kernel's default.
    pub label: Option<[f64; 2]>,
    pub view_refs: Vec<String>,
    pub base: String,
    pub refs: Vec<String>,
}

/// A balloon on a view of the assembly: the view it is drawn in, its
/// leader's tip and its bubble in the view's own coordinates (unscaled,
/// about its centre), as the board placed them, the item it shows, and
/// whether that item is a tbd part's (its bubble square, not round).
#[derive(Clone, Debug, PartialEq)]
pub struct PageBalloon {
    pub name: String,
    pub page: String,
    pub view: String,
    pub tip: [f64; 2],
    pub bubble: [f64; 2],
    pub text: String,
    pub tbd: bool,
}

/// What a drawing's mark draws (T7.5): the ISO 1302 finish symbol with its
/// text over it, the ISO 5459 datum frame with its letter and the filled
/// triangle on the face, or a note's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkShape {
    Finish,
    Datum,
    Note,
}

/// A mark on a page: in a view (`view` its object; `at` in the view's own
/// coordinates about its centre, unscaled), or on the page (`at` in mm from
/// its lower left), what it draws and its text.
#[derive(Clone, Debug, PartialEq)]
pub struct PageMark {
    pub name: String,
    pub page: String,
    pub view: Option<String>,
    pub shape: MarkShape,
    pub text: String,
    pub at: [f64; 2],
}

/// An instance drawn alone, as the view `view` of the assembly draws it
/// (its direction, scale and section the view's): `instance` its label,
/// `link` the object it is in the document. What the kernel draws of it is
/// the edges a balloon on it may be on (cad-core-007 ruling 4).
#[derive(Clone, Debug, PartialEq)]
pub struct OwnDrawing {
    pub view: String,
    pub instance: String,
    pub link: String,
}

/// The bill of materials as a table on a page: the cells of its sheet of
/// cells (`A1` and its content as the sheet reads it: text, quoted), the
/// last cell the table shows, each column's width (in the sheet's pixels),
/// where its centre stands on the page, and the scale it is drawn at (of the
/// sheet of cells' own size).
#[derive(Clone, Debug, PartialEq)]
pub struct PageTable {
    pub name: String,
    pub page: String,
    pub cells: Vec<(String, String)>,
    pub last: String,
    pub widths: Vec<(String, u32)>,
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

/// An options table on a page: its name, the page, its centre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PageOptions {
    pub name: String,
    pub page: String,
    pub x: f64,
    pub y: f64,
}

/// What a page is written out as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Dxf,
    Svg,
    Pdf,
}

/// A page written out as `kind` to `path`, relative to the output directory.
#[derive(Clone, Debug, PartialEq)]
pub struct PageExport {
    pub page: String,
    pub kind: ExportKind,
    pub path: String,
}

/// What the finished part is written out as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolidFormat {
    Step,
    Stl,
    /// The kernel's own document.
    Fcstd,
}

/// A solid written out as `kind` to `path`, relative to the output directory:
/// the shape of the feature object `object` (for `Fcstd`, the whole document).
#[derive(Clone, Debug, PartialEq)]
pub struct SolidExport {
    pub object: String,
    pub kind: SolidFormat,
    pub path: String,
}

/// The drawing: pages, the views on them, the dimensions in the views, and
/// the pages to be written out; and the solids to be written out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing {
    pub pages: Vec<Page>,
    pub groups: Vec<ProjGroup>,
    pub views: Vec<PartView>,
    pub dims: Vec<Dim>,
    /// An assembly drawing's balloons, placed, and its bill of materials tables.
    pub balloons: Vec<PageBalloon>,
    /// Each instance drawn alone as each view a balloon is in draws it, so
    /// a balloon's edge is the kernel's of its instance (cad-core-007 ruling
    /// 4).
    pub own: Vec<OwnDrawing>,
    pub tables: Vec<PageTable>,
    /// Its finishes, datums and notes (T7.5).
    pub marks: Vec<PageMark>,
    /// Its options tables (T7.5, cad-core-029-R5): where each stands; its
    /// rows are the engine's, each configuration's facts (`options_table`).
    pub options: Vec<PageOptions>,
    pub exports: Vec<PageExport>,
    pub solid_exports: Vec<SolidExport>,
}

impl Sketch {
    /// Fully constrained w x h rectangle with its lower-left corner on the origin.
    /// A fixture: the lowering makes sketches from a program.
    #[cfg(any(test, feature = "test-fixtures"))]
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
            frame: Placement::xy(z),
            geom,
            cons,
            after: 0,
        }
    }

    /// Fully constrained circle centred at (cx, cy). A fixture, as `rectangle`.
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn circle(name: impl Into<String>, z: Mm, cx: Mm, cy: Mm, r: Mm) -> Self {
        use Cons::*;
        Sketch {
            name: name.into(),
            frame: Placement::xy(z),
            geom: vec![Geom::Circle { c: (cx.0, cy.0), r }],
            cons: vec![
                Radius(0, r),
                OffsetX(0, Pos::Centre, cx),
                OffsetY(0, Pos::Centre, cy),
            ],
            after: 0,
        }
    }
}
