//! Layer 9, drawing: sheets, the views projected on them and the dimensions
//! that annotate the views (V&S: The board, layer 9; Appendix A, View-side
//! references).
//!
//! A view `projects` a solid; a dimension `annotates` a view. A dimension's
//! reference is resolved twice: to the solid's 3D elements (layer 2, as every
//! reference is), and then to the view's own 2D edges, by projecting each 3D
//! edge with the view's direction and matching what the kernel reported of the
//! view by geometric coincidence, never by an index. Resolved / Ambiguous /
//! Lost as everywhere else: an edge hidden in the view, or seen end-on, is
//! Lost-in-view, not an error of the model. The value a dimension shows is a
//! realised fact; the board's own number is what the projection gives, and the
//! two are asserted equal (Law 6).

use std::convert::Infallible;

use crate::assembly::{InstanceId, InterfaceGeometry};
use crate::board::{Board, BoardError, NodeId};
use crate::frame::{cross, sub};
use crate::kinds::EdgeKind;
use crate::reference::{LostReason, Resolution};
use crate::select::ElementSet;
use crate::table::{Fact, Key, no_facts};
use crate::topology::{Curve, EdgeInfo, ElementName, Shape, Surface, TOL, Vec3, dot};
use board_core::api::{Handle, Ops};

/// A sheet on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SheetId(pub(crate) usize);

/// A view on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ViewId(pub(crate) usize);

/// A dimension on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DimensionId(pub(crate) usize);

/// A projection group on the board: several views of one solid, laid out
/// together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GroupId(pub(crate) usize);

/// A sheet or solid to be written out, on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExportId(pub(crate) usize);

/// The sizes of sheet the language draws on: ISO 216, landscape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SheetSize {
    A4,
    /// For an assembly drawing at 1:2 (T3.4).
    A3,
}

impl SheetSize {
    pub const ALL: [SheetSize; 2] = [SheetSize::A4, SheetSize::A3];

    pub fn name(self) -> &'static str {
        match self {
            SheetSize::A4 => "A4",
            SheetSize::A3 => "A3",
        }
    }

    pub fn parse(s: &str) -> Option<SheetSize> {
        SheetSize::ALL.into_iter().find(|k| k.name() == s)
    }

    /// The paper, landscape: its width and height, mm.
    fn paper(self) -> [f64; 2] {
        match self {
            SheetSize::A4 => [297.0, 210.0],
            SheetSize::A3 => [420.0, 297.0],
        }
    }

    /// The drawing space inside the frame (ISO 5457: 20 mm to the filing
    /// edge on the left, 10 mm elsewhere), least and greatest corners on the
    /// sheet from its lower left, mm.
    fn drawing_space(self) -> ([f64; 2], [f64; 2]) {
        let [w, h] = self.paper();
        ([20.0, 10.0], [w - 10.0, h - 10.0])
    }

    /// The title block in the frame's lower right corner: 180 mm wide (ISO
    /// 7200), 48 mm high with the row of material, tolerances and scale the
    /// sheet's template sets above it (read from the A4 and A3 templates).
    fn title_block(self) -> ([f64; 2], [f64; 2]) {
        let [w, _] = self.paper();
        ([w - 190.0, 10.0], [w - 10.0, 58.0])
    }
}

/// What a view's predicted extent runs over on its sheet: the title block,
/// or the frame (out of the drawing space).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffSheet {
    TitleBlock,
    Frame,
}

/// How far apart a projection group sets its items, mm on the sheet (the
/// kernel's default spacing, read back on 1.1.4: the headstock's right view
/// stands 101.25 mm from its front at 1:2, half of each and 15 between).
const GROUP_SPACING: f64 = 15.0;

impl Board {
    /// The box all the assembly's instances fill, as the board predicts
    /// them: what a view of the assembly draws. `None` with no instance
    /// predicted.
    fn assembly_box(&self) -> Option<crate::assembly::BoundingBox> {
        self.iter::<InstanceId>()
            .into_iter()
            .filter_map(|i| self.predict_instance(i).map(|p| p.bbox()))
            .reduce(|a, b| crate::assembly::BoundingBox {
                min: crate::topology::zip3(a.min, b.min, f64::min),
                max: crate::topology::zip3(a.max, b.max, f64::max),
            })
    }

    /// How wide and high a box is drawn looking along `x` across and `y` up,
    /// at true size.
    fn drawn_size(b: &crate::assembly::BoundingBox, x: Vec3, y: Vec3) -> [f64; 2] {
        let span = |axis: Vec3| {
            let mut lo = f64::INFINITY;
            let mut hi = f64::NEG_INFINITY;
            for k in 0..8u8 {
                let corner: Vec3 = std::array::from_fn(|i| {
                    let bit = 1u8 << i;
                    let (l, h) = (
                        b.min.get(i).copied().unwrap_or(0.0),
                        b.max.get(i).copied().unwrap_or(0.0),
                    );
                    if k & bit == 0 { l } else { h }
                });
                let v = dot(corner, axis);
                lo = lo.min(v);
                hi = hi.max(v);
            }
            hi - lo
        };
        [span(x), span(y)]
    }

    /// Where a view of the assembly stands on its sheet, as predicted before
    /// the kernel draws it: its least and greatest corners, mm from the
    /// sheet's lower left. A view is drawn centred on where it stands; an
    /// item of a projection group stands beside the group's anchor by half of
    /// each and the group's spacing (third angle: above, below, left, right;
    /// one behind beyond the right). A view of a part's solid draws `solid`,
    /// the box the kernel reported once it has built it (cad-asm-005 ruling
    /// 3): `None` before then, the board not predicting it.
    fn view_extent(
        &self,
        view: ViewId,
        solid: Option<&crate::assembly::BoundingBox>,
    ) -> Option<([f64; 2], [f64; 2])> {
        let v = self.get(view)?;
        if v.section().is_some() {
            return None;
        }
        let b = match (v.projects(), solid) {
            (Some(_), Some(b)) => *b,
            (Some(_), None) => return None,
            (None, _) => self.assembly_box()?,
        };
        let s = v.scale();
        let size = Board::drawn_size(&b, v.x_direction(), v.y_direction()).map(|d| d * s);
        let centre = match v.group() {
            None => v.at(),
            Some((g, slot)) => {
                let group = self.get(g)?;
                let anchor = group
                    .items()
                    .iter()
                    .filter_map(|i| self.get(*i))
                    .find(|i| matches!(i.group(), Some((_, GroupSlot::Anchor))))?;
                let a = Board::drawn_size(&b, anchor.x_direction(), anchor.y_direction())
                    .map(|d| d * s);
                let across = a[0] / 2.0 + GROUP_SPACING + size[0] / 2.0;
                let up = a[1] / 2.0 + GROUP_SPACING + size[1] / 2.0;
                let [gx, gy] = group.at();
                match slot {
                    GroupSlot::Anchor => [gx, gy],
                    GroupSlot::Above => [gx, gy + up],
                    GroupSlot::Below => [gx, gy - up],
                    GroupSlot::Left => [gx - across, gy],
                    GroupSlot::Right => [gx + across, gy],
                    GroupSlot::Behind => [gx + 2.0 * across, gy],
                }
            }
        };
        let half = size.map(|d| d / 2.0);
        Some((
            [centre[0] - half[0], centre[1] - half[1]],
            [centre[0] + half[0], centre[1] + half[1]],
        ))
    }

    /// What a view's predicted extent runs over on its sheet (cad-asm-004
    /// ruling 7): the title block, if it overlaps it; the frame, if it runs
    /// out of the drawing space. Empty where it fits, or where the board
    /// predicts no extent. A view of an assembly is held against the
    /// instances' predicted box; a view of a part's solid against `solid`,
    /// the part's box once the kernel has reported it.
    pub fn off_sheet(
        &self,
        view: ViewId,
        solid: Option<&crate::assembly::BoundingBox>,
    ) -> Vec<OffSheet> {
        let Some((lo, hi)) = self.view_extent(view, solid) else {
            return Vec::new();
        };
        let Some(size) = self
            .get(view)
            .and_then(|v| self.get(v.sheet()))
            .map(Sheet::size)
        else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let (tl, th) = size.title_block();
        if lo[0] < th[0] && hi[0] > tl[0] && lo[1] < th[1] && hi[1] > tl[1] {
            out.push(OffSheet::TitleBlock);
        }
        let (dl, dh) = size.drawing_space();
        if lo[0] < dl[0] || lo[1] < dl[1] || hi[0] > dh[0] || hi[1] > dh[1] {
            out.push(OffSheet::Frame);
        }
        out
    }
}

/// Which way a view looks at the solid: the drawing office's names for the
/// three principal views (third angle; the build axis is up).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Projection {
    /// Looking at the front (-y side), the x axis to the right, z up.
    Front,
    /// Looking down on the top (+z side), x to the right, y up the sheet.
    Top,
    /// Looking at the right (+x side), y to the right, z up.
    Right,
}

impl Projection {
    pub const ALL: [Projection; 3] = [Projection::Front, Projection::Top, Projection::Right];

    pub fn name(self) -> &'static str {
        match self {
            Projection::Front => "front",
            Projection::Top => "top",
            Projection::Right => "right",
        }
    }

    pub fn parse(s: &str) -> Option<Projection> {
        Projection::ALL.into_iter().find(|p| p.name() == s)
    }

    /// From the solid towards the viewer.
    pub fn direction(self) -> Vec3 {
        match self {
            Projection::Front => [0.0, -1.0, 0.0],
            Projection::Top => [0.0, 0.0, 1.0],
            Projection::Right => [1.0, 0.0, 0.0],
        }
    }

    /// The direction that runs to the right across the view.
    pub fn x_direction(self) -> Vec3 {
        match self {
            Projection::Front | Projection::Top => [1.0, 0.0, 0.0],
            Projection::Right => [0.0, 1.0, 0.0],
        }
    }

    /// The direction that runs up the view: direction × x direction.
    pub fn y_direction(self) -> Vec3 {
        cross(self.direction(), self.x_direction())
    }
}

/// Where a view stands in a third-angle projection group, about the view
/// the group is anchored on: each neighbour looks at the solid from the side
/// it stands on (the view above looks down from above the anchor, the view to
/// the right from its right), and the view behind is set out beyond the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupSlot {
    Anchor,
    Above,
    Below,
    Left,
    Right,
    Behind,
}

impl GroupSlot {
    pub const ALL: [GroupSlot; 6] = [
        GroupSlot::Anchor,
        GroupSlot::Above,
        GroupSlot::Below,
        GroupSlot::Left,
        GroupSlot::Right,
        GroupSlot::Behind,
    ];

    /// How the view in this place looks, given how the anchor does: its
    /// direction (from the solid towards the viewer) and its x direction.
    /// With the anchor's direction d, x direction x and up y = d × x: above
    /// looks from y with x across, below from −y; right looks from x with −d
    /// across, left from −x with d; behind from −d with −x.
    pub fn frame(self, anchor: Projection) -> (Vec3, Vec3) {
        let (d, x) = (anchor.direction(), anchor.x_direction());
        let y = anchor.y_direction();
        let neg = |v: Vec3| [-v[0], -v[1], -v[2]];
        match self {
            GroupSlot::Anchor => (d, x),
            GroupSlot::Above => (y, x),
            GroupSlot::Below => (neg(y), x),
            GroupSlot::Right => (x, neg(d)),
            GroupSlot::Left => (neg(x), d),
            GroupSlot::Behind => (neg(d), neg(x)),
        }
    }

    /// The place in a third-angle group anchored on `anchor` where the group
    /// draws `p` as `p` looks: the same direction and the same x direction.
    /// None if no place does (the group would draw it turned).
    pub fn of(anchor: Projection, p: Projection) -> Option<GroupSlot> {
        let same = |a: Vec3, b: Vec3| a.iter().zip(b).all(|(u, v)| (u - v).abs() <= TOL);
        GroupSlot::ALL.into_iter().find(|s| {
            let (d, x) = s.frame(anchor);
            same(d, p.direction()) && same(x, p.x_direction())
        })
    }
}

/// Which side of its base view a section is seen from: the viewer stands
/// there and looks across the cut (the drawing office's arrows on the section
/// line point away from it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SectionSide {
    Left,
    Right,
    Above,
    Below,
}

impl SectionSide {
    pub const ALL: [SectionSide; 4] = [
        SectionSide::Left,
        SectionSide::Right,
        SectionSide::Above,
        SectionSide::Below,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SectionSide::Left => "left",
            SectionSide::Right => "right",
            SectionSide::Above => "above",
            SectionSide::Below => "below",
        }
    }

    pub fn parse(s: &str) -> Option<SectionSide> {
        SectionSide::ALL.into_iter().find(|k| k.name() == s)
    }

    /// How the section looks, given how its base view does (direction d, x
    /// direction x, up y = d × x): seen from below it looks from −y with x
    /// across, from above from y; from the left it looks from −x with d
    /// across, from the right from x with −d (as FreeCAD's section from a base
    /// view does, `DrawViewSection::getCSFromBase`).
    pub fn frame(self, base: &View) -> (Vec3, Vec3) {
        let (d, x, y) = (base.direction(), base.x_direction(), base.y_direction());
        let neg = |v: Vec3| [-v[0], -v[1], -v[2]];
        match self {
            SectionSide::Below => (neg(y), x),
            SectionSide::Above => (y, x),
            SectionSide::Left => (neg(x), d),
            SectionSide::Right => (x, neg(d)),
        }
    }
}

/// A section: the view it is cut from, the plane it is cut on (a point of it
/// and its normal, towards the viewer), the side it is seen from, and how it
/// looks (its direction, the plane's normal, and its x direction).
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub(crate) base: ViewId,
    /// A point of the cut plane, once it is known (a plane made from a face
    /// is placed once the kernel has shaped the face).
    pub(crate) origin: Option<Vec3>,
    pub(crate) normal: Vec3,
    pub(crate) side: SectionSide,
    pub(crate) x_direction: Vec3,
}

impl Section {
    /// The view it is cut from (the `sections-of` edge).
    pub fn base(&self) -> ViewId {
        self.base
    }

    /// A point of the cut plane, once it is known.
    pub fn origin(&self) -> Option<Vec3> {
        self.origin
    }

    /// The plane's normal, towards the viewer: the section's direction.
    pub fn normal(&self) -> Vec3 {
        self.normal
    }

    pub fn side(&self) -> SectionSide {
        self.side
    }
}

/// What a dimension measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DimensionKind {
    /// The true length of one edge, or the distance between two parallel ones.
    Distance,
    /// Across the view, along its x direction.
    DistanceX,
    /// Up the view, along its y direction.
    DistanceY,
    Diameter,
    Radius,
}

impl DimensionKind {
    pub const ALL: [DimensionKind; 5] = [
        DimensionKind::Distance,
        DimensionKind::DistanceX,
        DimensionKind::DistanceY,
        DimensionKind::Diameter,
        DimensionKind::Radius,
    ];

    pub fn name(self) -> &'static str {
        match self {
            DimensionKind::Distance => "distance",
            DimensionKind::DistanceX => "distance-x",
            DimensionKind::DistanceY => "distance-y",
            DimensionKind::Diameter => "diameter",
            DimensionKind::Radius => "radius",
        }
    }

    pub fn parse(s: &str) -> Option<DimensionKind> {
        DimensionKind::ALL.into_iter().find(|k| k.name() == s)
    }
}

/// Where a dimension between two lines is drawn: at the ends of the lines on
/// that side of the view (ruling 2 on cad-ref-005). Below or above for lines
/// that run up the view, left or right for lines that run across it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DimensionSide {
    Below,
    Above,
    Left,
    Right,
}

impl DimensionSide {
    pub const ALL: [DimensionSide; 4] = [
        DimensionSide::Below,
        DimensionSide::Above,
        DimensionSide::Left,
        DimensionSide::Right,
    ];

    pub fn name(self) -> &'static str {
        match self {
            DimensionSide::Below => "below",
            DimensionSide::Above => "above",
            DimensionSide::Left => "left",
            DimensionSide::Right => "right",
        }
    }

    pub fn parse(s: &str) -> Option<DimensionSide> {
        DimensionSide::ALL.into_iter().find(|k| k.name() == s)
    }

    /// The view axis the side is an end of (0 across, 1 up), and whether it
    /// is that axis's high end.
    fn end(self) -> (usize, bool) {
        match self {
            DimensionSide::Below => (1, false),
            DimensionSide::Above => (1, true),
            DimensionSide::Left => (0, false),
            DimensionSide::Right => (0, true),
        }
    }

    /// Whether a dimension of `kind` can be drawn on this side: one across
    /// is between lines that run up the view, one up between lines across
    /// it; a true distance, a diameter or a radius depends on the lines.
    pub fn suits(self, kind: DimensionKind) -> bool {
        let (axis, _) = self.end();
        match kind {
            DimensionKind::DistanceX => axis == 1,
            DimensionKind::DistanceY => axis == 0,
            DimensionKind::Distance | DimensionKind::Diameter | DimensionKind::Radius => true,
        }
    }
}

/// How a dimension measures: its kind, and the side it is drawn on if the
/// source names one (default: the lines' ends lowest across the axis they
/// run along, below for lines up the view, left for lines across it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measure {
    pub(crate) kind: DimensionKind,
    pub(crate) side: Option<DimensionSide>,
}

impl Measure {
    pub fn new(kind: DimensionKind, side: Option<DimensionSide>) -> Measure {
        Measure { kind, side }
    }
}

impl From<DimensionKind> for Measure {
    fn from(kind: DimensionKind) -> Measure {
        Measure { kind, side: None }
    }
}

/// What a sheet or a solid is written out as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExportFormat {
    Dxf,
    Svg,
    Pdf,
    Step,
    Stl,
    Fcstd,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 6] = [
        ExportFormat::Dxf,
        ExportFormat::Svg,
        ExportFormat::Pdf,
        ExportFormat::Step,
        ExportFormat::Stl,
        ExportFormat::Fcstd,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ExportFormat::Dxf => "dxf",
            ExportFormat::Svg => "svg",
            ExportFormat::Pdf => "pdf",
            ExportFormat::Step => "step",
            ExportFormat::Stl => "stl",
            ExportFormat::Fcstd => "fcstd",
        }
    }

    pub fn parse(s: &str) -> Option<ExportFormat> {
        ExportFormat::ALL.into_iter().find(|f| f.name() == s)
    }

    /// A page as SVG or PDF (template, views, dimensions) is drawn only by
    /// the GUI's renderer (V&S Appendix A); everything else is written headless.
    pub fn needs_gui(self) -> bool {
        match self {
            ExportFormat::Svg | ExportFormat::Pdf => true,
            ExportFormat::Dxf | ExportFormat::Step | ExportFormat::Stl | ExportFormat::Fcstd => {
                false
            }
        }
    }

    /// A solid is written as STEP, STL or the kernel's own document; a sheet
    /// as DXF, SVG or PDF.
    pub fn of_a_solid(self) -> bool {
        match self {
            ExportFormat::Step | ExportFormat::Stl | ExportFormat::Fcstd => true,
            ExportFormat::Dxf | ExportFormat::Svg | ExportFormat::Pdf => false,
        }
    }
}

/// What is written out: a sheet, or the solid a feature made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exported {
    Sheet(SheetId),
    Solid(NodeId),
}

/// A sheet or a solid to be written out: as what, and where, relative to the
/// build's output directory.
#[derive(Clone, Debug, PartialEq)]
pub struct Export {
    pub(crate) of: Exported,
    pub(crate) format: ExportFormat,
    pub(crate) path: String,
}

impl Export {
    /// `of` written out as `format` to `path`, relative to the build's output
    /// directory: a sheet as DXF, SVG or PDF, a solid as STEP, STL or the
    /// kernel's document.
    pub fn new(of: Exported, format: ExportFormat, path: impl Into<String>) -> Export {
        Export {
            of,
            format,
            path: path.into(),
        }
    }

    pub fn of(&self) -> Exported {
        self.of
    }

    pub fn format(&self) -> ExportFormat {
        self.format
    }

    /// Relative to the build's output directory, and inside it.
    pub fn path(&self) -> &str {
        &self.path
    }
}

/// What a sheet's title block says of the drawing, as the source wrote it; a
/// field not given is `None` and is drawn blank. (The scale is not here: it is
/// read from the sheet's views.) The date is the source's text, never the
/// clock's (cad-asm-000 ruling 2: a clock date would break byte stability).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleBlock {
    pub title: Option<String>,
    pub number: Option<String>,
    pub drawn_by: Option<String>,
    pub revision: Option<String>,
    pub date: Option<String>,
    pub material: Option<String>,
}

/// A sheet: a name, a size and its title block.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub(crate) name: String,
    pub(crate) size: SheetSize,
    pub(crate) title_block: TitleBlock,
}

impl Sheet {
    /// A sheet to draw on, its title block blank until it is written.
    pub fn new(name: impl Into<String>, size: SheetSize) -> Sheet {
        Sheet {
            name: name.into(),
            size,
            title_block: TitleBlock::default(),
        }
    }

    pub fn title_block(&self) -> &TitleBlock {
        &self.title_block
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn size(&self) -> SheetSize {
        self.size
    }
}

/// A view: the solid it projects (or, `None`, the assembly the file makes:
/// its instances where they are placed, as one shape), the sheet it is on,
/// which way it looks, at what scale and where on the sheet (its centre, mm
/// from the lower left).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub(crate) name: String,
    pub(crate) sheet: SheetId,
    pub(crate) projects: Option<NodeId>,
    pub(crate) projection: Projection,
    pub(crate) scale: f64,
    pub(crate) at: [f64; 2],
    /// The projection group the view is an item of, and its place there.
    pub(crate) group: Option<(GroupId, GroupSlot)>,
    /// The section the view is, if it is one.
    pub(crate) section: Option<Section>,
}

impl View {
    pub fn new(
        name: impl Into<String>,
        sheet: SheetId,
        projects: NodeId,
        projection: Projection,
        scale: f64,
        at: [f64; 2],
    ) -> View {
        View {
            name: name.into(),
            sheet,
            projects: Some(projects),
            projection,
            scale,
            at,
            group: None,
            section: None,
        }
    }

    /// A view of the assembly the file makes (T3.4): its instances where they
    /// are placed, projected as one shape.
    pub fn of_assembly(
        name: impl Into<String>,
        sheet: SheetId,
        projection: Projection,
        scale: f64,
        at: [f64; 2],
    ) -> View {
        View {
            name: name.into(),
            sheet,
            projects: None,
            projection,
            scale,
            at,
            group: None,
            section: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn sheet(&self) -> SheetId {
        self.sheet
    }

    /// The solid the view projects (the `projects` edge); `None` for a view
    /// of the assembly.
    pub fn projects(&self) -> Option<NodeId> {
        self.projects
    }

    pub fn projection(&self) -> Projection {
        self.projection
    }

    /// Drawn size over true size: 1:2 is 0.5.
    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// Its centre on the sheet; for an item of a projection group, the
    /// group's (the group sets its items out about it).
    pub fn at(&self) -> [f64; 2] {
        self.at
    }

    /// The projection group it is an item of, and its place there.
    pub fn group(&self) -> Option<(GroupId, GroupSlot)> {
        self.group
    }

    /// The section it is, if it is one: cut from another view on a plane.
    pub fn section(&self) -> Option<&Section> {
        self.section.as_ref()
    }

    /// From the solid towards the viewer: its projection's, or for a section
    /// the cut plane's normal.
    pub fn direction(&self) -> Vec3 {
        self.section
            .as_ref()
            .map_or_else(|| self.projection.direction(), |s| s.normal)
    }

    /// The direction that runs to the right across the view.
    pub fn x_direction(&self) -> Vec3 {
        self.section
            .as_ref()
            .map_or_else(|| self.projection.x_direction(), |s| s.x_direction)
    }

    /// The direction that runs up the view: direction × x direction.
    pub fn y_direction(&self) -> Vec3 {
        cross(self.direction(), self.x_direction())
    }

    /// Two points of a view coincide within OCCT's tolerance on the sheet:
    /// 1e-7 mm drawn, so 1e-7 / scale in the solid's own millimetres.
    fn tolerance(&self) -> f64 {
        TOL / self.scale
    }
}

/// A projection group: one solid drawn from several sides on a sheet, third
/// angle, at one scale, set out about one place, anchored on the first side
/// named; each side an item, a view of its own on the board.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewGroup {
    pub(crate) name: String,
    pub(crate) sheet: SheetId,
    pub(crate) projects: Option<NodeId>,
    pub(crate) scale: f64,
    pub(crate) at: [f64; 2],
    pub(crate) items: Vec<ViewId>,
}

impl ViewGroup {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn sheet(&self) -> SheetId {
        self.sheet
    }

    /// The solid its items project (each item's `projects` edge); `None`
    /// for a group of the assembly.
    pub fn projects(&self) -> Option<NodeId> {
        self.projects
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// Where the anchor stands on the sheet.
    pub fn at(&self) -> [f64; 2] {
        self.at
    }

    /// Its items, the anchor first, in the order the sides were named.
    pub fn items(&self) -> &[ViewId] {
        &self.items
    }
}

/// A dimension: the view it annotates, what it measures, and the reference
/// to the solid's elements it is drawn on.
#[derive(Clone, Debug, PartialEq)]
pub struct Dimension {
    pub(crate) name: String,
    pub(crate) view: ViewId,
    pub(crate) kind: DimensionKind,
    pub(crate) side: Option<DimensionSide>,
    pub(crate) offset: Option<(f64, f64)>,
    /// What it is drawn on: a reference to a solid's elements, or in an
    /// assembly's view, an interface of each of two instances.
    pub(crate) on: DimensionOn,
}

/// What a dimension is drawn on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DimensionOn {
    Reference(crate::select::RefId),
    Interfaces([(InstanceId, String); 2]),
}

impl Dimension {
    /// A dimension that `annotates` a view, drawn on what a reference names.
    pub fn new(
        name: impl Into<String>,
        view: ViewId,
        measure: impl Into<Measure>,
        offset: Option<(f64, f64)>,
        reference: crate::select::RefId,
    ) -> Dimension {
        let Measure { kind, side } = measure.into();
        Dimension {
            name: name.into(),
            view,
            kind,
            side,
            offset,
            on: DimensionOn::Reference(reference),
        }
    }

    /// A dimension in a view of the assembly between an interface of each of
    /// two instances (T3.4): the centre distance of two caps' seats.
    pub fn between(
        name: impl Into<String>,
        view: ViewId,
        measure: impl Into<Measure>,
        offset: Option<(f64, f64)>,
        interfaces: [(InstanceId, String); 2],
    ) -> Dimension {
        let Measure { kind, side } = measure.into();
        Dimension {
            name: name.into(),
            view,
            kind,
            side,
            offset,
            on: DimensionOn::Interfaces(interfaces),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The view the dimension is drawn in (the `annotates` edge).
    pub fn annotates(&self) -> ViewId {
        self.view
    }

    pub fn kind(&self) -> DimensionKind {
        self.kind
    }

    /// The side the source places it on, if it names one.
    pub fn side(&self) -> Option<DimensionSide> {
        self.side
    }

    /// Where the source places its label, if it does: millimetres on the
    /// sheet from the view's centre, x across and y up (default: the kernel's).
    pub fn offset(&self) -> Option<(f64, f64)> {
        self.offset
    }

    pub fn measure(&self) -> Measure {
        Measure {
            kind: self.kind,
            side: self.side,
        }
    }

    /// The reference to a solid's elements it is drawn on; `None` for one
    /// between two instances' interfaces.
    pub fn reference(&self) -> Option<crate::select::RefId> {
        match self.on {
            DimensionOn::Reference(r) => Some(r),
            DimensionOn::Interfaces(_) => None,
        }
    }

    /// The two instances' interfaces it is drawn between, in an assembly's
    /// view; `None` for one on a reference.
    pub fn interfaces(&self) -> Option<[(InstanceId, &str); 2]> {
        match &self.on {
            DimensionOn::Interfaces([(a, x), (b, y)]) => Some([(*a, x.as_str()), (*b, y.as_str())]),
            DimensionOn::Reference(_) => None,
        }
    }
}

/// A curve as a view draws it, in the view's own coordinates: millimetres of
/// the solid (unscaled), x across the view and y up it, about its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve2 {
    Line { from: [f64; 2], to: [f64; 2] },
    Circle { centre: [f64; 2], radius: f64 },
    Other,
}

impl Curve2 {
    fn same(&self, other: &Curve2, tol: f64) -> bool {
        let near =
            |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() <= tol && (a[1] - b[1]).abs() <= tol;
        match (self, other) {
            (Curve2::Line { from: a, to: b }, Curve2::Line { from: c, to: d }) => {
                (near(*a, *c) && near(*b, *d)) || (near(*a, *d) && near(*b, *c))
            }
            (
                Curve2::Circle {
                    centre: a,
                    radius: r,
                },
                Curve2::Circle {
                    centre: b,
                    radius: s,
                },
            ) => near(*a, *b) && (r - s).abs() <= tol,
            (Curve2::Line { .. }, Curve2::Circle { .. } | Curve2::Other)
            | (Curve2::Circle { .. }, Curve2::Line { .. } | Curve2::Other)
            | (Curve2::Other, Curve2::Line { .. } | Curve2::Circle { .. } | Curve2::Other) => false,
        }
    }
}

/// One edge of a view, as the kernel reported it: its name in the view's own
/// geometry (`Edge3`) and the curve it draws.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewEdge {
    pub(crate) name: ElementName,
    pub(crate) curve: Curve2,
}

/// One vertex of a view, as the kernel reported it: its name in the view's own
/// geometry (`Vertex2`) and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewVertex {
    pub(crate) name: ElementName,
    pub(crate) at: [f64; 2],
}

/// What the kernel reported of a view once it was computed: the point of the
/// solid its edges are drawn about, its edges and its vertices.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewGeometry {
    pub(crate) centre: Vec3,
    pub(crate) edges: Vec<ViewEdge>,
    pub(crate) vertices: Vec<ViewVertex>,
}

impl ViewEdge {
    /// An edge a view draws, by the kernel's name for it.
    pub fn new(name: ElementName, curve: Curve2) -> ViewEdge {
        ViewEdge { name, curve }
    }
}

impl ViewVertex {
    /// A vertex a view draws, by the kernel's name for it, where it is in the view.
    pub fn new(name: ElementName, at: [f64; 2]) -> ViewVertex {
        ViewVertex { name, at }
    }
}

impl ViewGeometry {
    /// What the kernel reports of a view: its centre in the solid's frame,
    /// the edges it draws and the vertices it draws.
    pub fn new(centre: Vec3, edges: Vec<ViewEdge>, vertices: Vec<ViewVertex>) -> ViewGeometry {
        ViewGeometry {
            centre,
            edges,
            vertices,
        }
    }

    /// The view's centre, in the solid's frame.
    pub fn centre(&self) -> Vec3 {
        self.centre
    }
}

/// A dimension resolved in its view: what it is drawn on in the view (one of
/// the view's edges, or two of its vertices: its 2D references), what each
/// depicts on the solid (the edge or vertices of the shape of `base` that a
/// true measurement reads: its 3D references), and the board's own number.
#[derive(Clone, Debug, PartialEq)]
pub struct InView {
    pub(crate) view_refs: Vec<ElementName>,
    pub(crate) base: Option<NodeId>,
    pub(crate) refs: Vec<ElementName>,
    pub(crate) value: f64,
    pub(crate) drawn_as: DimensionKind,
}

impl InView {
    /// The view's own edge or vertices, as the dimension's 2D references.
    pub fn view_refs(&self) -> &[ElementName] {
        &self.view_refs
    }

    /// The feature whose shape `refs` belong to; `None` for one measured in
    /// an assembly's view, which reads no solid's elements.
    pub fn base(&self) -> Option<NodeId> {
        self.base
    }

    /// The solid's edge or vertices the view's depict, as the 3D references.
    pub fn refs(&self) -> &[ElementName] {
        &self.refs
    }

    /// The board's own number for the dimension, in mm.
    pub fn value(&self) -> f64 {
        self.value
    }

    /// What the kernel draws it as: its own kind, but for a diameter across
    /// the two lines a section cuts through a bore, the distance across them.
    pub fn drawn_as(&self) -> DimensionKind {
        self.drawn_as
    }

    /// Measured in the view, on its 2D references alone: what a section's
    /// cut shows is not an element of the solid, so it has no 3D references.
    pub fn projected(&self) -> bool {
        self.refs.is_empty()
    }
}

/// Where a dimension that waits on a value (Law 12) is drawn: two points of
/// its view, on the axis of what it waits on, as far as the solid runs along
/// it; and once the kernel has drawn those points, the view's vertices there,
/// one each, matched by coincidence. It is drawn there with the text `?`.
#[derive(Clone, Debug, PartialEq)]
pub struct Stub {
    pub(crate) at: [[f64; 2]; 2],
    pub(crate) view_refs: Vec<ElementName>,
}

impl Stub {
    /// The two points, in the view's coordinates.
    pub fn at(&self) -> [[f64; 2]; 2] {
        self.at
    }

    /// The view's vertex at each point, once the kernel has drawn them; empty
    /// until then.
    pub fn view_refs(&self) -> &[ElementName] {
        &self.view_refs
    }

    /// What the kernel draws it as: across the view if its points lie one
    /// above the other (the axis runs up the view), else up it.
    pub fn drawn_as(&self) -> DimensionKind {
        let [a, b] = self.at;
        if (a[0] - b[0]).abs() <= (a[1] - b[1]).abs() {
            DimensionKind::DistanceX
        } else {
            DimensionKind::DistanceY
        }
    }
}

/// Why a dimension of a kind cannot be drawn on what its reference resolved
/// to in the view: a defect of the source, not of the kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmeasurable {
    /// A distance is drawn on one edge or between two; the view shows this
    /// many.
    EdgeCount(usize),
    /// A distance across or up the view between two edges that do not both
    /// run square to it.
    NotSquare,
    /// A diameter or radius is drawn on one circle seen face-on.
    NotACircle,
    /// A distance across a face seen face-on is along the view's x or y.
    FaceOnNeedsAnAxis,
    /// A true distance between two edges is between parallel lines.
    NotParallel,
    /// A true distance between two parallel lines is drawn between their ends
    /// on the side it is placed, and those ends are not opposite each other.
    FeetNotOpposite,
    /// The side named is not an end of the lines the dimension is drawn
    /// between: below or above for lines up the view, left or right across.
    SideNotAlongTheLines,
    /// A side places a dimension drawn between two lines; this one is drawn
    /// on one element.
    SideOnOneElement,
    /// In a section a dimension is drawn on the cut of a bore: a cylinder
    /// whose axis lies square to the section's normal.
    NotCut,
    /// In an assembly's view an interface is dimensioned where the view
    /// draws it as one thing: a face seen edge-on (a line), a bore or journal
    /// seen end-on (its circle's centre).
    NotDrawnAsOne,
    /// Between two instances' interfaces a dimension is a distance across
    /// or up the view.
    BetweenNeedsAnAxis,
}

/// A 3D edge as the view would draw it, how near the viewer it lies, and for
/// a line each end in the solid and in the view.
struct Projected {
    edge: ElementName,
    curve: Curve2,
    depth: f64,
    ends: Option<[(Vec3, [f64; 2]); 2]>,
    length: f64,
    /// A line the board computed, not one of the solid's edges: a turned
    /// face seen edge-on, its circles projected (cad-core-005 ruling 7). Its
    /// ends are no vertices of the solid, so it is measured in the view.
    computed: bool,
}

fn project(e: &EdgeInfo, view: &View, centre: Vec3, tol: f64) -> Option<Projected> {
    let (d, x, y) = (view.direction(), view.x_direction(), view.y_direction());
    let at = |q: Vec3| [dot(sub(q, centre), x), dot(sub(q, centre), y)];
    match e.curve {
        Curve::Line { from, to } => {
            let (a, b) = (at(from), at(to));
            // an edge running along the direction of view is a point: not drawn
            if (a[0] - b[0]).abs() <= tol && (a[1] - b[1]).abs() <= tol {
                return None;
            }
            let mid = [
                (from[0] + to[0]) / 2.0,
                (from[1] + to[1]) / 2.0,
                (from[2] + to[2]) / 2.0,
            ];
            let span = sub(to, from);
            Some(Projected {
                edge: e.name.clone(),
                curve: Curve2::Line { from: a, to: b },
                depth: dot(mid, d),
                ends: Some([(from, a), (to, b)]),
                length: dot(span, span).sqrt(),
                computed: false,
            })
        }
        // a circle is drawn as a circle only seen square on; edge-on it is a line
        // whose ends the report does not carry: not drawn, so Lost if asked for
        Curve::Circle {
            centre: c,
            axis,
            radius,
        } if (dot(axis, d).abs() - 1.0).abs() <= TOL => Some(Projected {
            edge: e.name.clone(),
            curve: Curve2::Circle {
                centre: at(c),
                radius,
            },
            depth: dot(c, d),
            ends: None,
            length: 0.0,
            computed: false,
        }),
        Curve::Circle { .. } | Curve::Other => None,
    }
}

/// A turned face (a shoulder, an end) seen edge-on in a general view, as the
/// view draws it: a line across the axis, as far either way as its circles
/// reach (each circle's centre as far either way as its radius, square to the
/// axis in the plane of the view), its ends computed (cad-core-005 ruling 7,
/// as sections have it since T4.5). A slot or a bolt hole in the face lies
/// within its outer circle and draws nothing further. `None` for any other
/// face: one not plane, not seen edge-on, with no circle about its normal,
/// with straight edges reaching past its circles, or with a boundary the
/// report draws no curve of.
fn turned_edge_on(
    shape: &Shape,
    face: &crate::topology::FaceInfo,
    view: &View,
    centre: Vec3,
) -> Option<Projected> {
    let Surface::Plane { normal, .. } = face.surface else {
        return None;
    };
    let d = view.direction();
    if dot(normal, d).abs() > TOL {
        return None;
    }
    let across = cross(normal, d);
    let k = dot(across, across).sqrt();
    if k <= TOL {
        return None;
    }
    let u = [across[0] / k, across[1] / k, across[2] / k];
    // each edge's reach along the line across, from a point on the face: a
    // circle's and a line's apart, for the face is turned only if its circles
    // reach as far as anything in its boundary
    let mut origin: Option<Vec3> = None;
    let mut circles: Vec<(f64, f64)> = Vec::new();
    let mut lines: Vec<(f64, f64)> = Vec::new();
    for e in boundary(shape, &face.name) {
        let at = *origin.get_or_insert(match e.curve {
            Curve::Circle { centre: c, .. } => c,
            Curve::Line { from, .. } => from,
            Curve::Other => return None,
        });
        match e.curve {
            Curve::Circle {
                centre: c,
                axis,
                radius,
            } if (dot(axis, normal).abs() - 1.0).abs() <= TOL => {
                let s = dot(sub(c, at), u);
                circles.push((s - radius, s + radius));
            }
            Curve::Line { from, to } => {
                let (s, t) = (dot(sub(from, at), u), dot(sub(to, at), u));
                lines.push((s.min(t), s.max(t)));
            }
            Curve::Circle { .. } | Curve::Other => return None,
        }
    }
    let origin = origin?;
    let extent = |reach: &[(f64, f64)]| {
        reach
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &(a, b)| {
                (lo.min(a), hi.max(b))
            })
    };
    let ((low, high), (line_low, line_high)) = (extent(&circles), extent(&lines));
    // a face whose straight edges reach its ends (a block's top with holes in
    // it) is drawn by those edges, which are the solid's
    if circles.is_empty() || line_low < low - TOL || line_high > high + TOL {
        return None;
    }
    let (x, y) = (view.x_direction(), view.y_direction());
    let at = |q: Vec3| [dot(sub(q, centre), x), dot(sub(q, centre), y)];
    let end = |s: f64| {
        let q = [
            origin[0] + u[0] * s,
            origin[1] + u[1] * s,
            origin[2] + u[2] * s,
        ];
        (q, at(q))
    };
    let (a, b) = (end(low), end(high));
    Some(Projected {
        edge: face.name.clone(),
        curve: Curve2::Line { from: a.1, to: b.1 },
        depth: dot(origin, d),
        ends: Some([a, b]),
        length: high - low,
        computed: true,
    })
}

/// The edges of `shape` that bound the face named.
fn boundary<'a>(shape: &'a Shape, face: &ElementName) -> impl Iterator<Item = &'a EdgeInfo> {
    shape.edges.iter().filter(move |e| e.faces.contains(face))
}

/// One reference of a dimension: what in the view, and what on the solid,
/// lies there. One of each is Resolved; none is Lost; more is Ambiguous.
struct Pick {
    view: Vec<ElementName>,
    solid: Vec<ElementName>,
}

/// What lies at a line's foot: the view's vertices there, and the solid's
/// vertices at that end of each edge the view shows there.
/// A point of a view along one of its axes: 0 across, 1 up (the only two a
/// view has).
fn coord(p: [f64; 2], axis: usize) -> f64 {
    if axis == 0 { p[0] } else { p[1] }
}

/// The view's other axis.
fn other_axis(axis: usize) -> usize {
    usize::from(axis == 0)
}

fn foot_pick(
    front: &[&Projected],
    foot: [f64; 2],
    geometry: &ViewGeometry,
    shape: &Shape,
    tol: f64,
) -> Pick {
    let at = |p: [f64; 2]| (p[0] - foot[0]).abs() <= tol && (p[1] - foot[1]).abs() <= tol;
    let solid = front
        .iter()
        .filter_map(|q| q.ends)
        .flat_map(|ends| ends.into_iter())
        .filter(|(_, p)| at(*p))
        .flat_map(|(point, _)| {
            shape
                .vertices
                .iter()
                .filter(move |v| crate::topology::near3(v.point, point))
                .map(|v| v.name.clone())
        })
        .fold(Vec::new(), |mut acc: Vec<ElementName>, n| {
            if !acc.contains(&n) {
                acc.push(n);
            }
            acc
        });
    let view = geometry
        .vertices
        .iter()
        .filter(|v| at(v.at))
        .map(|v| v.name.clone())
        .collect();
    Pick { view, solid }
}

/// Resolve a dimension's reference, already Resolved to `set` on the solid
/// whose shape is `shape`, in a view the kernel has computed.
///
/// A face seen face-on is dimensioned across: by its two boundary edges
/// furthest apart along the view axis the kind names, each running square to
/// it. Anything else (edges, a face seen edge-on) is what its elements project
/// onto; where several of the solid's edges project onto one place in the
/// view, the one nearest the viewer is the one the view shows. A dimension on
/// one line is drawn on that edge; one between two is drawn between their
/// feet, each line's end on the side it is placed (by default lowest across
/// the axis the lines run along: below the view for lines up it, to its left
/// for lines across it), which a true measurement reads as the solid's
/// vertices there. A true distance between two lines is between parallel
/// ones, the board's number their distance apart, and their feet must be
/// opposite each other so that the vertices measure it. Each must match
/// exactly one of the view's edges or vertices, and one of the solid's: none
/// is Lost-in-view (hidden, or not drawn), several is Ambiguous.
pub fn resolve_in_view(
    view: &View,
    geometry: &ViewGeometry,
    measure: impl Into<Measure>,
    set: &ElementSet,
    shape: &Shape,
) -> Result<Resolution<InView>, Unmeasurable> {
    let Measure { kind, side } = measure.into();
    if let Some(section) = &view.section {
        return resolve_in_section(view, section, geometry, kind, side, set, shape);
    }
    let tol = view.tolerance();
    let centre = geometry.centre;
    let project = |e: &EdgeInfo| project(e, view, centre, tol);
    // the solid's edges the dimension is drawn on, as the view would draw them
    let face_on = match set.faces() {
        [only] => match only.surface {
            Surface::Plane { normal, .. } => {
                (dot(normal, view.direction()).abs() - 1.0).abs() <= TOL
            }
            Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Other => false,
        },
        _ => false,
    };
    let drawn: Vec<Projected> = if let (true, [face]) = (face_on, set.faces()) {
        let across = match kind {
            DimensionKind::DistanceX => 0,
            DimensionKind::DistanceY => 1,
            DimensionKind::Distance | DimensionKind::Diameter | DimensionKind::Radius => {
                return Err(Unmeasurable::FaceOnNeedsAnAxis);
            }
        };
        // edges square to the axis measured along, each at one place on it
        let square: Vec<(f64, Projected)> = boundary(shape, &face.name)
            .filter_map(project)
            .filter_map(|q| match q.curve {
                Curve2::Line { from, to }
                    if (coord(from, across) - coord(to, across)).abs() <= tol =>
                {
                    Some((coord(from, across), q))
                }
                Curve2::Line { .. } | Curve2::Circle { .. } | Curve2::Other => None,
            })
            .collect();
        let low = square.iter().map(|(a, _)| *a).fold(f64::INFINITY, f64::min);
        let high = square
            .iter()
            .map(|(a, _)| *a)
            .fold(f64::NEG_INFINITY, f64::max);
        if square.is_empty() || (high - low).abs() <= tol {
            return Err(Unmeasurable::NotSquare);
        }
        square
            .into_iter()
            .filter(|(a, _)| (a - low).abs() <= tol || (a - high).abs() <= tol)
            .map(|(_, q)| q)
            .collect()
    } else {
        match set.faces() {
            [] => set.edges().iter().filter_map(project).collect(),
            faces => faces
                .iter()
                .flat_map(|f| match turned_edge_on(shape, f, view, centre) {
                    Some(line) => vec![line],
                    None => boundary(shape, &f.name).filter_map(project).collect(),
                })
                .collect(),
        }
    };
    // what projects onto one place is one line of the view: the nearest is shown
    let mut groups: Vec<Vec<Projected>> = Vec::new();
    for q in drawn {
        match groups
            .iter_mut()
            .find(|g| g.first().is_some_and(|f| f.curve.same(&q.curve, tol)))
        {
            Some(g) => {
                if !g.iter().any(|o| o.edge == q.edge) {
                    g.push(q);
                }
            }
            None => groups.push(vec![q]),
        }
    }
    // the view shows what is nearest of everything in the solid that projects
    // there: an edge of the reference behind another is hidden, Lost-in-view
    let everything: Vec<Projected> = shape.edges.iter().filter_map(project).collect();
    let mut shown: Vec<Vec<&Projected>> = Vec::with_capacity(groups.len());
    for g in &groups {
        // each group is made with its first projection
        let Some(first) = g.first() else {
            continue;
        };
        let nearest = everything
            .iter()
            .filter(|q| q.curve.same(&first.curve, tol))
            .map(|q| q.depth)
            .chain(g.iter().map(|q| q.depth))
            .fold(f64::NEG_INFINITY, f64::max);
        let front: Vec<&Projected> = g
            .iter()
            .filter(|q| (q.depth - nearest).abs() <= tol)
            .collect();
        if front.is_empty() {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
        shown.push(front);
    }
    let on_edge = |front: &[&Projected]| Pick {
        view: geometry
            .edges
            .iter()
            .filter(|v| front.first().is_some_and(|f| v.curve.same(&f.curve, tol)))
            .map(|v| v.name.clone())
            .collect(),
        solid: front.iter().map(|q| q.edge.clone()).collect(),
    };
    if side.is_some() && shown.len() == 1 {
        return Err(Unmeasurable::SideOnOneElement);
    }
    // across or up a set of circles (a bolt pattern seen square on): between
    // the centres furthest apart along the axis measured
    let circles: Option<Vec<[f64; 2]>> = shown
        .iter()
        .map(|front| match front.first()?.curve {
            Curve2::Circle { centre: c, .. } => Some(c),
            Curve2::Line { .. } | Curve2::Other => None,
        })
        .collect();
    if let (Some(centres), DimensionKind::DistanceX | DimensionKind::DistanceY) = (circles, kind)
        && centres.len() >= 2
    {
        return between_centres(view, geometry, kind, side, &centres, set.base());
    }
    let (picks, value) = match (kind, shown.as_slice()) {
        (DimensionKind::Diameter | DimensionKind::Radius, [front]) => {
            match front.first().map(|f| f.curve) {
                Some(Curve2::Circle { radius, .. }) => (
                    vec![on_edge(front)],
                    if kind == DimensionKind::Diameter {
                        2.0 * radius
                    } else {
                        radius
                    },
                ),
                Some(Curve2::Line { .. } | Curve2::Other) | None => {
                    return Err(Unmeasurable::NotACircle);
                }
            }
        }
        (DimensionKind::Diameter | DimensionKind::Radius, _) => {
            return Err(Unmeasurable::NotACircle);
        }
        (
            DimensionKind::Distance | DimensionKind::DistanceX | DimensionKind::DistanceY,
            [front],
        ) => {
            let Some(&line) = front.first() else {
                return Err(Unmeasurable::EdgeCount(0));
            };
            let Curve2::Line { from, to } = line.curve else {
                return Err(Unmeasurable::EdgeCount(1));
            };
            let value = match kind {
                // a true length is the solid's, whatever the view foreshortens
                DimensionKind::Distance => line.length,
                DimensionKind::DistanceX => (to[0] - from[0]).abs(),
                DimensionKind::DistanceY | DimensionKind::Diameter | DimensionKind::Radius => {
                    (to[1] - from[1]).abs()
                }
            };
            (vec![on_edge(front)], value)
        }
        (
            DimensionKind::Distance | DimensionKind::DistanceX | DimensionKind::DistanceY,
            [one, two],
        ) => {
            let ends = |front: &[&Projected]| match front.first().and_then(|q| q.ends) {
                Some(ends) => Ok(ends),
                None if kind == DimensionKind::Distance => Err(Unmeasurable::NotParallel),
                None => Err(Unmeasurable::NotSquare),
            };
            let lines = [ends(one)?, ends(two)?];
            // the axis of the view the lines run along
            let along = match kind {
                DimensionKind::DistanceX | DimensionKind::DistanceY => {
                    let k = usize::from(kind == DimensionKind::DistanceY);
                    // each line runs square to the axis it measures along
                    if lines
                        .iter()
                        .any(|[(_, a), (_, b)]| (coord(*a, k) - coord(*b, k)).abs() > tol)
                    {
                        return Err(Unmeasurable::NotSquare);
                    }
                    other_axis(k)
                }
                DimensionKind::Distance | DimensionKind::Diameter | DimensionKind::Radius => {
                    let unit = |[(a, _), (b, _)]: [(Vec3, [f64; 2]); 2]| {
                        let d = sub(b, a);
                        let n = dot(d, d).sqrt();
                        [d[0] / n, d[1] / n, d[2] / n]
                    };
                    let [first, second] = lines;
                    let c = cross(unit(first), unit(second));
                    if dot(c, c).sqrt() > TOL {
                        return Err(Unmeasurable::NotParallel);
                    }
                    let [(_, a), (_, b)] = first;
                    usize::from((b[1] - a[1]).abs() >= (b[0] - a[0]).abs())
                }
            };
            let (axis, high) = side.map_or((along, false), DimensionSide::end);
            if axis != along {
                return Err(Unmeasurable::SideNotAlongTheLines);
            }
            let foot = |[a, b]: [(Vec3, [f64; 2]); 2]| {
                if (coord(a.1, axis) <= coord(b.1, axis)) != high {
                    a
                } else {
                    b
                }
            };
            let [first, second] = lines;
            let (f, g) = (foot(first), foot(second));
            let feet = [
                (f, foot_pick(one, f.1, geometry, shape, tol)),
                (g, foot_pick(two, g.1, geometry, shape, tol)),
            ];
            let value = match kind {
                DimensionKind::DistanceX => (f.1[0] - g.1[0]).abs(),
                DimensionKind::DistanceY => (f.1[1] - g.1[1]).abs(),
                DimensionKind::Distance | DimensionKind::Diameter | DimensionKind::Radius => {
                    // parallel lines: the feet measure their distance apart
                    // only if the one is square across from the other
                    let [(a, _), (b, _)] = first;
                    let span = sub(b, a);
                    let u = {
                        let n = dot(span, span).sqrt();
                        [span[0] / n, span[1] / n, span[2] / n]
                    };
                    let w = sub(g.0, f.0);
                    if dot(w, u).abs() > tol {
                        return Err(Unmeasurable::FeetNotOpposite);
                    }
                    dot(w, w).sqrt()
                }
            };
            (feet.into_iter().map(|(_, p)| p).collect(), value)
        }
        (_, many) => return Err(Unmeasurable::EdgeCount(many.len())),
    };
    let base = set.base();
    // a line the board computed has no vertex of the solid at its feet: the
    // dimension is measured in the view, on the view's vertices alone
    if shown.iter().flatten().any(|q| q.computed) {
        if picks.iter().any(|p| p.view.is_empty()) {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
        let mut candidates = vec![Vec::new()];
        for p in &picks {
            candidates = candidates
                .into_iter()
                .flat_map(|c: Vec<ElementName>| {
                    p.view.iter().map(move |v| {
                        let mut c = c.clone();
                        c.push(v.clone());
                        c
                    })
                })
                .collect();
        }
        let mut found: Vec<InView> = candidates
            .into_iter()
            .map(|view_refs| InView {
                view_refs,
                base: Some(base),
                refs: Vec::new(),
                value,
                drawn_as: kind,
            })
            .collect();
        return Ok(if found.len() == 1 {
            match found.pop() {
                Some(one) => Resolution::Resolved(one),
                None => Resolution::Lost(LostReason::NoMatch),
            }
        } else {
            Resolution::from_matches(found)
        });
    }
    if picks
        .iter()
        .any(|p| p.view.is_empty() || p.solid.is_empty())
    {
        return Ok(Resolution::Lost(LostReason::NoMatch));
    }
    // every pick has a view element and a solid one (just above)
    let first = |p: &Pick| Some((p.view.first()?.clone(), p.solid.first()?.clone()));
    let Some((view_refs, refs)): Option<(Vec<ElementName>, Vec<ElementName>)> = picks
        .iter()
        .map(first)
        .collect::<Option<Vec<_>>>()
        .map(|v| v.into_iter().unzip())
    else {
        return Ok(Resolution::Lost(LostReason::NoMatch));
    };
    if let Some((i, pick)) = picks
        .iter()
        .enumerate()
        .find(|(_, p)| p.view.len() > 1 || p.solid.len() > 1)
    {
        // each way of reading the one place that is not one element
        let mut candidates = Vec::new();
        for v in &pick.view {
            for s in &pick.solid {
                let (mut vr, mut sr) = (view_refs.clone(), refs.clone());
                if let (Some(vi), Some(si)) = (vr.get_mut(i), sr.get_mut(i)) {
                    vi.clone_from(v);
                    si.clone_from(s);
                }
                candidates.push(InView {
                    view_refs: vr,
                    base: Some(base),
                    refs: sr,
                    value,
                    drawn_as: kind,
                });
            }
        }
        return Ok(Resolution::from_matches(candidates));
    }
    Ok(Resolution::Resolved(InView {
        view_refs,
        base: Some(base),
        refs,
        value,
        drawn_as: kind,
    }))
}

/// A distance across or up a set of circles, centre to centre: between the
/// two furthest apart along the axis measured; of the centres at either
/// extreme, the one on the side the dimension is placed (by default the
/// lowest across the axis: below for a distance across, left for one up).
/// The view draws a vertex at each circle's centre, and each centre must be
/// exactly one of them, by coincidence. A centre is no element of the solid,
/// so the dimension is measured in the view.
fn between_centres(
    view: &View,
    geometry: &ViewGeometry,
    kind: DimensionKind,
    side: Option<DimensionSide>,
    centres: &[[f64; 2]],
    base: NodeId,
) -> Result<Resolution<InView>, Unmeasurable> {
    let tol = view.tolerance();
    let k = usize::from(kind == DimensionKind::DistanceY);
    let (axis, high) = side.map_or((other_axis(k), false), DimensionSide::end);
    if axis == k {
        return Err(Unmeasurable::SideNotAlongTheLines);
    }
    let extreme = |pick_max: bool| {
        let along = centres.iter().map(|c| coord(*c, k)).fold(
            if pick_max {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            },
            |m, v| {
                if pick_max { m.max(v) } else { m.min(v) }
            },
        );
        centres
            .iter()
            .filter(|c| (coord(**c, k) - along).abs() <= tol)
            .copied()
            .fold(None, |best: Option<[f64; 2]>, c| match best {
                Some(b) if (coord(b, axis) <= coord(c, axis)) != high => Some(b),
                Some(_) | None => Some(c),
            })
    };
    let (Some(a), Some(b)) = (extreme(false), extreme(true)) else {
        return Err(Unmeasurable::EdgeCount(centres.len()));
    };
    if (coord(a, k) - coord(b, k)).abs() <= tol {
        return Err(Unmeasurable::NotSquare);
    }
    let mut view_refs = Vec::with_capacity(2);
    for c in [a, b] {
        let there: Vec<&ViewVertex> = geometry
            .vertices
            .iter()
            .filter(|v| (v.at[0] - c[0]).abs() <= tol && (v.at[1] - c[1]).abs() <= tol)
            .collect();
        match there.as_slice() {
            [] => return Ok(Resolution::Lost(LostReason::NoMatch)),
            [v] => view_refs.push(v.name.clone()),
            many => {
                return Ok(Resolution::from_matches(
                    many.iter()
                        .map(|v| InView {
                            view_refs: vec![v.name.clone()],
                            base: Some(base),
                            refs: Vec::new(),
                            value: 0.0,
                            drawn_as: kind,
                        })
                        .collect(),
                ));
            }
        }
    }
    Ok(Resolution::Resolved(InView {
        view_refs,
        base: Some(base),
        refs: Vec::new(),
        value: (coord(a, k) - coord(b, k)).abs(),
        drawn_as: kind,
    }))
}

/// A dimension resolved in a section: on what the cut shows of the faces it
/// names. A bore (a cylinder whose axis lies square to the section's normal)
/// is cut in two lines, parallel to its axis, either side of it, as far apart
/// as the chord the plane cuts (its diameter where the plane holds the axis),
/// as long as the face runs along its axis. A dimension is drawn on one line
/// or between the two, at their feet on its side, as anywhere else; a
/// diameter across the two is the distance across them (drawn as one, across
/// or up the view). Every line must be one of the view's edges and every foot
/// one of its vertices, matched by coincidence; what the cut shows is not an
/// element of the solid, so the dimension is measured in the view.
/// What an interface draws in a view, its geometry placed in the
/// assembly's frame: a face seen edge-on, a line (its ends in the view); a
/// cylinder seen end-on, its circle's centre.
enum Drawn {
    Line([f64; 2], [f64; 2]),
    Centre([f64; 2]),
}

fn drawn(view: &View, centre: Vec3, g: &InterfaceGeometry, tol: f64) -> Option<Drawn> {
    let (d, x, y) = (view.direction(), view.x_direction(), view.y_direction());
    let at = |q: Vec3| [dot(sub(q, centre), x), dot(sub(q, centre), y)];
    match g {
        InterfaceGeometry::Plane(p) => {
            // seen edge-on: its normal square to the direction of view
            if dot(p.normal, d).abs() > TOL {
                return None;
            }
            let points: Vec<[f64; 2]> = p
                .outline
                .iter()
                .flat_map(|c| match *c {
                    Curve::Line { from, to } => vec![at(from), at(to)],
                    Curve::Circle {
                        centre: c,
                        axis,
                        radius,
                    } => {
                        // a round edge of an edge-on face reaches its radius
                        // either way along the face, across the view
                        let u = cross(axis, d);
                        let n = dot(u, u).sqrt();
                        if n <= TOL {
                            return Vec::new();
                        }
                        let u = u.map(|v| v / n * radius);
                        vec![at(crate::topology::zip3(c, u, |a, b| a + b)), at(sub(c, u))]
                    }
                    Curve::Other => Vec::new(),
                })
                .collect();
            let first = *points.first()?;
            // the axis the line runs along: the one its points spread over
            let spread = |k: usize| {
                let (lo, hi) = points
                    .iter()
                    .map(|q| coord(*q, k))
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| {
                        (l.min(v), h.max(v))
                    });
                hi - lo
            };
            let along = usize::from(spread(1) > spread(0));
            let end = |high: bool| {
                points.iter().copied().fold(first, |best, q| {
                    let further = if high {
                        coord(q, along) > coord(best, along)
                    } else {
                        coord(q, along) < coord(best, along)
                    };
                    if further { q } else { best }
                })
            };
            let (a, b) = (end(false), end(true));
            if (coord(a, along) - coord(b, along)).abs() <= tol {
                return None;
            }
            Some(Drawn::Line(a, b))
        }
        InterfaceGeometry::Cylinder(c) => {
            ((dot(c.direction, d).abs() - 1.0).abs() <= TOL).then(|| Drawn::Centre(at(c.point)))
        }
        InterfaceGeometry::Holes(_) => None,
    }
}

/// Resolve a dimension in a view of the assembly between an interface of
/// each of two instances, their geometry placed where the instances are
/// (T3.4: the centre distance of two caps' seats). Each must be drawn as
/// one thing: a face seen edge-on is a line, which a distance across or up
/// measures square to (the line runs the other way), from its end on the
/// side the dimension is placed (by default the lowest along it, as between
/// two of a part's lines); a bore seen end-on is its centre. Each end is
/// one of the view's vertices, matched by coincidence: none is Lost-in-view,
/// several Ambiguous. Measured in the view: an assembly's view reads no
/// solid's elements, so the dimension has only 2D references.
pub fn resolve_between(
    view: &View,
    geometry: &ViewGeometry,
    measure: impl Into<Measure>,
    ends: [&InterfaceGeometry; 2],
) -> Result<Resolution<InView>, Unmeasurable> {
    let Measure { kind, side } = measure.into();
    let k = match kind {
        DimensionKind::DistanceX => 0,
        DimensionKind::DistanceY => 1,
        DimensionKind::Distance | DimensionKind::Diameter | DimensionKind::Radius => {
            return Err(Unmeasurable::BetweenNeedsAnAxis);
        }
    };
    // the report's precision, at the least: placed geometry is a sum of turns
    let tol = view.tolerance().max(1e-6);
    let along = other_axis(k);
    let (axis, high) = side.map_or((along, false), DimensionSide::end);
    if axis != along {
        return Err(Unmeasurable::SideNotAlongTheLines);
    }
    let [a, b] = ends;
    let mut points = Vec::with_capacity(2);
    for g in [a, b] {
        let point = match drawn(view, geometry.centre, g, tol) {
            Some(Drawn::Centre(c)) => c,
            Some(Drawn::Line(p, q)) => {
                // square to the axis measured along
                if (coord(p, k) - coord(q, k)).abs() > tol {
                    return Err(Unmeasurable::NotSquare);
                }
                if (coord(p, axis) <= coord(q, axis)) != high {
                    p
                } else {
                    q
                }
            }
            None => return Err(Unmeasurable::NotDrawnAsOne),
        };
        points.push(point);
    }
    let picks: Vec<Vec<ElementName>> = points
        .iter()
        .map(|p| {
            geometry
                .vertices
                .iter()
                .filter(|v| (v.at[0] - p[0]).abs() <= tol && (v.at[1] - p[1]).abs() <= tol)
                .map(|v| v.name.clone())
                .collect()
        })
        .collect();
    let value = match points.as_slice() {
        [p, q] => (coord(*p, k) - coord(*q, k)).abs(),
        _ => return Err(Unmeasurable::NotDrawnAsOne),
    };
    if picks.iter().any(Vec::is_empty) {
        return Ok(Resolution::Lost(LostReason::NoMatch));
    }
    let reading = |view_refs: Vec<ElementName>| InView {
        view_refs,
        base: None,
        refs: Vec::new(),
        value,
        drawn_as: kind,
    };
    match picks.as_slice() {
        [one, two] if one.len() == 1 && two.len() == 1 => Ok(Resolution::Resolved(reading(
            one.iter().chain(two).cloned().collect(),
        ))),
        [one, two] => Ok(Resolution::from_matches(
            one.iter()
                .flat_map(|v| two.iter().map(move |w| reading(vec![v.clone(), w.clone()])))
                .collect(),
        )),
        _ => Err(Unmeasurable::NotDrawnAsOne),
    }
}

/// A line of a view: each end in the solid and in the view.
type Cut = [(Vec3, [f64; 2]); 2];

/// Whether a view's edge is a line lying along the segment `ab`, within it.
fn lies_in(curve: &Curve2, [a, b]: [[f64; 2]; 2], tol: f64) -> bool {
    let Curve2::Line { from, to } = *curve else {
        return false;
    };
    let d = [b[0] - a[0], b[1] - a[1]];
    let len = d[0].hypot(d[1]);
    if len <= tol {
        return false;
    }
    let on = |p: [f64; 2]| {
        let w = [p[0] - a[0], p[1] - a[1]];
        let t = (w[0] * d[0] + w[1] * d[1]) / len;
        let off = (w[0] * d[1] - w[1] * d[0]).abs() / len;
        off <= tol && t >= -tol && t <= len + tol
    };
    on(from) && on(to)
}

/// The line a face seen edge-on in a section, on the plane through `origin`
/// with normal `n`, is cut along (T4.5, cad-core-002
/// ruling 4): a turned shoulder or end, square to the cut, bounded by circles
/// about its own normal. Each circle seen edge-on projects as a line whose
/// ends are computed: its centre brought onto the plane, and as far either
/// way across the axis as the circle reaches there. The face is cut between
/// its outer circle's ends and its inner's, on each side of the axis: the
/// half the dimension is placed on (`side`, by default the lower end along
/// the line), or for a disc the whole of it. `None` where its circles do not
/// reach the plane; refused where it has no circle about its normal.
fn edge_on_cut(
    shape: &Shape,
    face: &ElementName,
    normal: Vec3,
    (n, origin): (Vec3, Vec3),
    side: Option<DimensionSide>,
    at: &dyn Fn(Vec3) -> [f64; 2],
    tol: f64,
) -> Result<Option<Cut>, Unmeasurable> {
    let circles: Vec<(Vec3, f64)> = boundary(shape, face)
        .filter_map(|e| match e.curve {
            Curve::Circle {
                centre,
                axis,
                radius,
            } if (dot(axis, normal).abs() - 1.0).abs() <= TOL => Some((centre, radius)),
            Curve::Circle { .. } | Curve::Line { .. } | Curve::Other => None,
        })
        .collect();
    let Some(&(c, outer)) = circles.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
        return Err(Unmeasurable::NotCut);
    };
    let inner = circles
        .iter()
        .filter(|(o, _)| crate::topology::near3(*o, c))
        .map(|(_, r)| *r)
        .fold(outer, f64::min);
    let off = dot(sub(c, origin), n);
    if off.abs() >= outer - tol {
        return Ok(None);
    }
    let reach = |r: f64| {
        if off.abs() < r - tol {
            (r * r - off * off).sqrt()
        } else {
            0.0
        }
    };
    let (big, small) = (reach(outer), reach(inner));
    let foot = sub(c, [n[0] * off, n[1] * off, n[2] * off]);
    let across = cross(n, normal);
    let point = |k: f64| {
        let q = [
            foot[0] + across[0] * k,
            foot[1] + across[1] * k,
            foot[2] + across[2] * k,
        ];
        (q, at(q))
    };
    if small <= tol || (inner - outer).abs() <= tol {
        return Ok(Some([point(-big), point(big)]));
    }
    // the half on the side placed: along the line, the lower end by default
    let [(_, a), (_, b)] = [point(-big), point(big)];
    let run = usize::from((b[1] - a[1]).abs() >= (b[0] - a[0]).abs());
    let (axis, high) = side.map_or((run, false), DimensionSide::end);
    if axis != run {
        return Err(Unmeasurable::SideNotAlongTheLines);
    }
    let lower_first = coord(a, run) <= coord(b, run);
    Ok(Some(if lower_first != high {
        [point(-big), point(-small)]
    } else {
        [point(small), point(big)]
    }))
}

fn resolve_in_section(
    view: &View,
    section: &Section,
    geometry: &ViewGeometry,
    kind: DimensionKind,
    side: Option<DimensionSide>,
    set: &ElementSet,
    shape: &Shape,
) -> Result<Resolution<InView>, Unmeasurable> {
    let tol = view.tolerance();
    let (x, y) = (view.x_direction(), view.y_direction());
    let centre = geometry.centre;
    let at = |q: Vec3| [dot(sub(q, centre), x), dot(sub(q, centre), y)];
    let n = section.normal;
    let scaled = |v: Vec3, k: f64| [v[0] * k, v[1] * k, v[2] * k];
    let add = |a: Vec3, b: Vec3| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
    if set.faces().is_empty() {
        return Err(Unmeasurable::NotCut);
    }
    let mut lines: Vec<[(Vec3, [f64; 2]); 2]> = Vec::new();
    // which of the lines are faces seen edge-on, whose cut the view may draw
    // in pieces (a slot let into an end face)
    let mut edge_on: Vec<bool> = Vec::new();
    for f in set.faces() {
        // a face square to the cut (a turned shoulder or end): seen edge-on
        if let Surface::Plane { normal, .. } = f.surface
            && dot(normal, n).abs() <= TOL
        {
            let Some(origin) = section.origin else {
                return Ok(Resolution::Lost(LostReason::NoMatch));
            };
            let Some(line) = edge_on_cut(shape, &f.name, normal, (n, origin), side, &at, tol)?
            else {
                return Ok(Resolution::Lost(LostReason::NoMatch));
            };
            lines.push(line);
            edge_on.push(true);
            continue;
        }
        let Surface::Cylinder {
            axis,
            radius,
            point,
        } = f.surface
        else {
            return Err(Unmeasurable::NotCut);
        };
        if dot(axis, n).abs() > TOL {
            return Err(Unmeasurable::NotCut);
        }
        // how far the axis lies from the plane: the plane misses or grazes it
        let Some(origin) = section.origin else {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        };
        let off = dot(sub(point, origin), n);
        if off.abs() >= radius - tol {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
        let half = (radius * radius - off * off).sqrt();
        let foot = sub(point, scaled(n, off));
        let across = cross(n, axis);
        // the face's run along its axis, from what bounds it
        let along = |q: Vec3| dot(sub(q, point), axis);
        let ts: Vec<f64> = boundary(shape, &f.name)
            .flat_map(|e| match e.curve {
                Curve::Line { from, to } => vec![along(from), along(to)],
                Curve::Circle { centre: c, .. } => vec![along(c)],
                Curve::Other => vec![],
            })
            .collect();
        let (t0, t1) = (
            ts.iter().copied().fold(f64::INFINITY, f64::min),
            ts.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        );
        if ts.is_empty() || t1 - t0 <= tol {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
        for k in [-half, half] {
            let a = add(add(foot, scaled(across, k)), scaled(axis, t0));
            let b = add(add(foot, scaled(across, k)), scaled(axis, t1));
            lines.push([(a, at(a)), (b, at(b))]);
            edge_on.push(false);
        }
    }
    // each line the cut shows is drawn: one of the view's edges lies on it,
    // or for a face seen edge-on, in it (the feet, not the lines, are what
    // the dimension is drawn on)
    for ([(_, a), (_, b)], whole) in lines.iter().zip(edge_on.iter().map(|e| !e)) {
        let line = Curve2::Line { from: *a, to: *b };
        let drawn = geometry.edges.iter().any(|e| {
            if whole {
                e.curve.same(&line, tol)
            } else {
                lies_in(&e.curve, [*a, *b], tol)
            }
        });
        if !drawn {
            return Ok(Resolution::Lost(LostReason::NoMatch));
        }
    }
    if side.is_some() && lines.len() == 1 {
        return Err(Unmeasurable::SideOnOneElement);
    }
    let [one, two] = lines.as_slice() else {
        return Err(Unmeasurable::EdgeCount(lines.len()));
    };
    let run = |l: &[(Vec3, [f64; 2]); 2]| {
        let [(_, a), (_, b)] = l;
        usize::from((b[1] - a[1]).abs() >= (b[0] - a[0]).abs())
    };
    let along = run(one);
    let (drawn_as, k) = match kind {
        DimensionKind::DistanceX => (kind, 0),
        DimensionKind::DistanceY => (kind, 1),
        DimensionKind::Diameter | DimensionKind::Distance => (
            if along == 1 {
                DimensionKind::DistanceX
            } else {
                DimensionKind::DistanceY
            },
            other_axis(along),
        ),
        DimensionKind::Radius => return Err(Unmeasurable::NotACircle),
    };
    if k == along || run(two) != along {
        return Err(Unmeasurable::NotSquare);
    }
    let (axis, high) = side.map_or((along, false), DimensionSide::end);
    if axis != along {
        return Err(Unmeasurable::SideNotAlongTheLines);
    }
    let mut view_refs = Vec::with_capacity(2);
    let mut feet = Vec::with_capacity(2);
    for [a, b] in [one, two] {
        let foot = if (coord(a.1, axis) <= coord(b.1, axis)) != high {
            a.1
        } else {
            b.1
        };
        let there: Vec<&ViewVertex> = geometry
            .vertices
            .iter()
            .filter(|v| (v.at[0] - foot[0]).abs() <= tol && (v.at[1] - foot[1]).abs() <= tol)
            .collect();
        match there.as_slice() {
            [] => return Ok(Resolution::Lost(LostReason::NoMatch)),
            [v] => view_refs.push(v.name.clone()),
            many => {
                return Ok(Resolution::from_matches(
                    many.iter()
                        .map(|v| InView {
                            view_refs: vec![v.name.clone()],
                            base: Some(set.base()),
                            refs: Vec::new(),
                            value: 0.0,
                            drawn_as,
                        })
                        .collect(),
                ));
            }
        }
        feet.push(foot);
    }
    // a foot for each of the two lines (the loop above)
    let [f, g] = feet.as_slice() else {
        return Err(Unmeasurable::EdgeCount(feet.len()));
    };
    let value = match kind {
        DimensionKind::Distance => {
            // parallel lines in the plane, which the view sees square on
            let w = [g[0] - f[0], g[1] - f[1]];
            if coord(w, along).abs() > tol {
                return Err(Unmeasurable::FeetNotOpposite);
            }
            coord(w, k).abs()
        }
        DimensionKind::DistanceX
        | DimensionKind::DistanceY
        | DimensionKind::Diameter
        | DimensionKind::Radius => (coord(*f, k) - coord(*g, k)).abs(),
    };
    Ok(Resolution::Resolved(InView {
        view_refs,
        base: Some(set.base()),
        refs: Vec::new(),
        value,
        drawn_as,
    }))
}

/// The drawing on a board: what each view and dimension is, and what the
/// kernel made of them.
/// What is recorded on a dimension after it is made: where it is drawn while
/// it waits on a value (two points of its view), or the value the kernel
/// shows for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DimensionFact {
    Stub([[f64; 2]; 2]),
    Value(f64),
}

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for SheetId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::NoSuchSheet(self)
    }
    /// The sheet's title block (`sheet :title :number :drawn-by`).
    fn fact(_: &Board, _: Self, title_block: TitleBlock) -> Result<Fact, BoardError> {
        Ok(Fact::TitleBlock(title_block))
    }
}

impl board_core::api::Handle<crate::table::Cad> for SheetId {
    type Record = Sheet;
    type Fact = TitleBlock;
    type Resolved = Infallible;
    crate::table::handle_common!(SheetId, Sheet, Sheet);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Sheet {
    type Id = SheetId;
}

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for GroupId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::NoSuchGroup(self)
    }
    no_facts!();
}

/// A group is made with its items by `Board::add_view_group`.
impl board_core::api::Handle<crate::table::Cad> for GroupId {
    type Record = ViewGroup;
    type Fact = Infallible;
    type Resolved = Infallible;
    crate::table::handle_common!(GroupId, ViewGroup, ViewGroup);
    crate::table::unresolved!();
}

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for ViewId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::NoSuchView(self)
    }
    /// A view projects a feature of the history onto a sheet already made.
    fn admit(board: &Board, view: &View) -> Result<(), BoardError> {
        if let Some(p) = view.projects {
            board.feature_kind(p)?;
        }
        if board.get(view.sheet).is_none() {
            return Err(BoardError::NoSuchSheet(view.sheet));
        }
        Ok(())
    }
    fn edges(_: &crate::board::Board, view: &View) -> Vec<(EdgeKind, Key)> {
        let mut edges: Vec<(EdgeKind, Key)> = view
            .projects
            .map(|p| (EdgeKind::Projects, p.key()))
            .into_iter()
            .collect();
        if let Some(s) = &view.section {
            edges.push((EdgeKind::SectionOf, s.base.key()));
        }
        edges
    }
    /// A view laid out by a projection group is one the group `contains`.
    fn incoming(_: &crate::board::Board, view: &View) -> Vec<(EdgeKind, Key)> {
        view.group
            .map(|(g, _)| (EdgeKind::Contains, g.key()))
            .into_iter()
            .collect()
    }
    /// What the kernel reported of the view once it computed it.
    fn fact(_: &Board, _: Self, geometry: ViewGeometry) -> Result<Fact, BoardError> {
        Ok(Fact::Geometry(geometry))
    }
}

impl board_core::api::Handle<crate::table::Cad> for ViewId {
    type Record = View;
    type Fact = ViewGeometry;
    type Resolved = Infallible;
    crate::table::handle_common!(ViewId, View, View);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for View {
    type Id = ViewId;
}

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for DimensionId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::NoSuchDimension(self)
    }
    fn admit(board: &Board, d: &Dimension) -> Result<(), BoardError> {
        if board.get(d.view).is_none() {
            return Err(BoardError::NoSuchView(d.view));
        }
        match &d.on {
            DimensionOn::Reference(r) => {
                board.get(*r).ok_or(BoardError::UnknownReference(*r))?;
            }
            DimensionOn::Interfaces(ends) => {
                for (i, _) in ends {
                    board.get(*i).ok_or(BoardError::UnknownInstance(*i))?;
                }
            }
        }
        Ok(())
    }
    fn edges(_: &crate::board::Board, d: &Dimension) -> Vec<(EdgeKind, Key)> {
        vec![(EdgeKind::Annotates, d.view.key())]
    }
    fn fact(board: &Board, id: Self, fact: DimensionFact) -> Result<Fact, BoardError> {
        board.dimension_fact(id, fact)
    }
    /// What the reference resolved to in the view: the second resolution
    /// step, view-side. Resolving again elsewhere forgets a value read back.
    fn resolve(
        board: &Board,
        id: Self,
        resolution: &Resolution<InView>,
    ) -> Result<Vec<Fact>, BoardError> {
        Ok(if board.resolution(id) == Some(resolution) {
            Vec::new()
        } else {
            vec![Fact::Measured(None)]
        })
    }
}

impl board_core::api::Handle<crate::table::Cad> for DimensionId {
    type Record = Dimension;
    type Fact = DimensionFact;
    type Resolved = InView;
    crate::table::handle_common!(DimensionId, Dimension, Dimension);
    crate::table::resolves!(InView, InView);
}

impl board_core::api::Node<crate::table::Cad> for Dimension {
    type Id = DimensionId;
}

impl board_core::api::Stored<crate::table::Cad, crate::board::Board> for ExportId {
    fn unknown(self) -> crate::board::BoardError {
        BoardError::UnknownExport(self)
    }
    fn admit(board: &Board, e: &Export) -> Result<(), BoardError> {
        board.admit_export(e)
    }
    no_facts!();
}

impl board_core::api::Handle<crate::table::Cad> for ExportId {
    type Record = Export;
    type Fact = Infallible;
    type Resolved = Infallible;
    crate::table::handle_common!(ExportId, Export, Export);
    crate::table::unresolved!();
}

impl board_core::api::Node<crate::table::Cad> for Export {
    type Id = ExportId;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::select::ElementSet;
    use crate::topology::{FaceInfo, Origin, VertexInfo};
    use board_core::api::Order;

    fn name(s: &str) -> ElementName {
        ElementName::new(s)
    }

    /// The 50 mm cube from the origin, as the kernel names it after a pad:
    /// Face1 front (-y), Face2 right (+x), Face3 back, Face4 left, Face5
    /// bottom, Face6 top; its twelve edges with the faces they bound; its
    /// vertices round the bottom from the origin, then round the top.
    fn cube() -> Shape {
        let n = 50.0;
        let face = |i: usize, normal: Vec3, centre: Vec3| FaceInfo {
            name: name(&format!("Face{i}")),
            surface: Surface::Plane {
                normal,
                offset: dot(normal, centre),
            },
            centre,
            boundary: centre,
            area: n * n,
            origin: Origin::Other,
            inward: false,
            bounds: None,
            source: None,
            from: None,
        };
        let faces = vec![
            face(1, [0.0, -1.0, 0.0], [25.0, 0.0, 25.0]),
            face(2, [1.0, 0.0, 0.0], [50.0, 25.0, 25.0]),
            face(3, [0.0, 1.0, 0.0], [25.0, 50.0, 25.0]),
            face(4, [-1.0, 0.0, 0.0], [0.0, 25.0, 25.0]),
            face(5, [0.0, 0.0, -1.0], [25.0, 25.0, 0.0]),
            face(6, [0.0, 0.0, 1.0], [25.0, 25.0, 50.0]),
        ];
        let edge = |i: usize, from: Vec3, to: Vec3, f: [usize; 2]| EdgeInfo {
            name: name(&format!("Edge{i}")),
            curve: Curve::Line { from, to },
            faces: f.iter().map(|k| name(&format!("Face{k}"))).collect(),
            origin: Origin::Other,
        };
        let edges = vec![
            edge(1, [0.0, 0.0, 0.0], [0.0, 0.0, n], [1, 4]),
            edge(2, [n, 0.0, 0.0], [n, 0.0, n], [1, 2]),
            edge(3, [0.0, 0.0, 0.0], [n, 0.0, 0.0], [1, 5]),
            edge(4, [0.0, 0.0, n], [n, 0.0, n], [1, 6]),
            edge(5, [n, n, 0.0], [n, n, n], [2, 3]),
            edge(6, [n, 0.0, 0.0], [n, n, 0.0], [2, 5]),
            edge(7, [n, 0.0, n], [n, n, n], [2, 6]),
            edge(8, [0.0, n, 0.0], [0.0, n, n], [3, 4]),
            edge(9, [n, n, 0.0], [0.0, n, 0.0], [3, 5]),
            edge(10, [n, n, n], [0.0, n, n], [3, 6]),
            edge(11, [0.0, n, 0.0], [0.0, 0.0, 0.0], [4, 5]),
            edge(12, [0.0, n, n], [0.0, 0.0, n], [4, 6]),
        ];
        let corners = [[0.0, 0.0], [n, 0.0], [n, n], [0.0, n]];
        let vertices = [0.0, n]
            .iter()
            .flat_map(|z| corners.iter().map(move |c| [c[0], c[1], *z]))
            .enumerate()
            .map(|(i, point)| VertexInfo {
                name: name(&format!("Vertex{}", i + 1)),
                point,
            })
            .collect();
        Shape {
            faces,
            edges,
            vertices,
            tool: Vec::new(),
        }
    }

    /// A view of the cube as the kernel draws it: its outline square about the
    /// cube's centre, edges and vertices in the order the kernel numbered them.
    fn view_of_cube(p: Projection, scale: f64) -> (View, ViewGeometry) {
        let line = |i: usize, from: [f64; 2], to: [f64; 2]| ViewEdge {
            name: name(&format!("Edge{i}")),
            curve: Curve2::Line { from, to },
        };
        let h = 25.0;
        let vertex = |i: usize, at: [f64; 2]| ViewVertex {
            name: name(&format!("Vertex{i}")),
            at,
        };
        let geometry = ViewGeometry {
            centre: [25.0, 25.0, 25.0],
            edges: vec![
                line(0, [-h, -h], [-h, h]),
                line(1, [h, -h], [h, h]),
                line(2, [-h, -h], [h, -h]),
                line(3, [-h, h], [h, h]),
            ],
            vertices: vec![
                vertex(0, [-h, -h]),
                vertex(1, [-h, h]),
                vertex(2, [h, -h]),
                vertex(3, [h, h]),
            ],
        };
        (
            View::new("v", SheetId(0), NodeId(1), p, scale, [100.0, 100.0]),
            geometry,
        )
    }

    fn faces(shape: &Shape, names: &[&str]) -> ElementSet {
        ElementSet::of_faces(
            NodeId(1),
            shape
                .faces
                .iter()
                .filter(|f| names.contains(&f.name.as_str()))
                .cloned()
                .collect(),
        )
    }

    fn edges(shape: &Shape, names: &[&str]) -> ElementSet {
        ElementSet::of_edges(
            NodeId(1),
            shape
                .edges
                .iter()
                .filter(|e| names.contains(&e.name.as_str()))
                .cloned()
                .collect(),
        )
    }

    fn resolved(r: Result<Resolution<InView>, Unmeasurable>) -> InView {
        match r {
            Ok(Resolution::Resolved(v)) => v,
            other => panic!("{other:?}"),
        }
    }

    fn names(v: &[ElementName]) -> Vec<&str> {
        v.iter().map(ElementName::as_str).collect()
    }

    /// Across the front face in the front view: between its left and right
    /// edges, at their feet, the view's lower corners and the cube's front
    /// bottom corners, 50 apart.
    #[test]
    fn across_a_face_seen_face_on_is_between_the_feet_of_its_two_extreme_edges() {
        let shape = cube();
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &faces(&shape, &["Face1"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex0", "Vertex2"]);
        assert_eq!(names(v.refs()), ["Vertex1", "Vertex2"]);
        assert!((v.value() - 50.0).abs() < 1e-9);
        // up the right face in the right view: its bottom and top edges, at their left ends
        let (view, geometry) = view_of_cube(Projection::Right, 0.5);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceY,
            &faces(&shape, &["Face2"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex0", "Vertex1"]);
        assert_eq!(names(v.refs()), ["Vertex2", "Vertex6"]);
        assert!((v.value() - 50.0).abs() < 1e-9);
    }

    /// The top seen edge-on in the front view is the view's top line; of the
    /// two cube edges that project onto it, the view shows the front one.
    #[test]
    fn what_projects_onto_one_line_is_the_edge_nearest_the_viewer() {
        let shape = cube();
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &faces(&shape, &["Face6"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Edge3"]);
        assert_eq!(names(v.refs()), ["Edge4"]);
        assert!((v.value() - 50.0).abs() < 1e-9);
        // the right face's edges: its vertical ones are one line, its others points
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceY,
            &edges(&shape, &["Edge2", "Edge5", "Edge6", "Edge7"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Edge1"]);
        assert_eq!(names(v.refs()), ["Edge2"]);
        // between two edges: at their feet
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &edges(&shape, &["Edge1", "Edge2"]),
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex0", "Vertex2"]);
        assert_eq!(names(v.refs()), ["Vertex1", "Vertex2"]);
    }

    /// An edge the view does not draw is Lost-in-view; a view drawn twice over
    /// is Ambiguous; and no index stands in for either.
    #[test]
    fn not_drawn_is_lost_and_drawn_twice_is_ambiguous() {
        let shape = cube();
        // the back of the cube, behind its front in the front view: hidden
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        for back in [faces(&shape, &["Face3"]), edges(&shape, &["Edge10"])] {
            assert_eq!(
                resolve_in_view(&view, &geometry, DimensionKind::DistanceX, &back, &shape),
                Ok(Resolution::Lost(LostReason::NoMatch)),
                "{back:?}"
            );
        }
        let (view, mut geometry) = view_of_cube(Projection::Front, 1.0);
        let lost = geometry.edges.remove(3);
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::DistanceX,
                &faces(&shape, &["Face6"]),
                &shape
            ),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
        geometry.edges.push(ViewEdge {
            name: name("Edge7"),
            ..lost.clone()
        });
        geometry.edges.push(ViewEdge {
            name: name("Edge8"),
            ..lost
        });
        match resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &faces(&shape, &["Face6"]),
            &shape,
        ) {
            Ok(Resolution::Ambiguous(c)) => assert_eq!(c.as_slice().len(), 2),
            other => panic!("{other:?}"),
        }
        // a foot the view has no vertex at is lost too
        let (view, mut geometry) = view_of_cube(Projection::Front, 1.0);
        geometry.vertices.remove(0);
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::DistanceX,
                &faces(&shape, &["Face1"]),
                &shape
            ),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
    }

    /// The coincidence tolerance is OCCT's on the sheet: at 1:2 a drawn
    /// 1e-7 is 2e-7 of the solid, and more than that is not the same place.
    #[test]
    fn coincidence_is_within_the_tolerance_scaled_by_the_view_scale() {
        let shape = cube();
        let (view, mut geometry) = view_of_cube(Projection::Front, 0.5);
        let shift = |g: &mut ViewGeometry, by: f64| {
            if let Curve2::Line { from, to } = &mut g.edges[3].curve {
                from[1] += by;
                to[1] += by;
            }
        };
        shift(&mut geometry, 1.5e-7);
        let top = faces(&shape, &["Face6"]);
        assert!(matches!(
            resolve_in_view(&view, &geometry, DimensionKind::DistanceX, &top, &shape),
            Ok(Resolution::Resolved(_))
        ));
        shift(&mut geometry, 1e-6);
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::DistanceX, &top, &shape),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
    }

    #[test]
    fn a_kind_is_drawn_only_on_what_it_measures() {
        let shape = cube();
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        let front = faces(&shape, &["Face1"]);
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::Diameter, &front, &shape),
            Err(Unmeasurable::FaceOnNeedsAnAxis)
        );
        // the front face's four edges are four lines: no distance on four
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::DistanceX,
                &edges(&shape, &["Edge1", "Edge2", "Edge3", "Edge4"]),
                &shape
            ),
            Err(Unmeasurable::EdgeCount(4))
        );
        // two lines, one across and one up: not square to x together
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::DistanceX,
                &edges(&shape, &["Edge1", "Edge3"]),
                &shape
            ),
            Err(Unmeasurable::NotSquare)
        );
        // a true distance between two edges is between parallel ones
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::Distance,
                &edges(&shape, &["Edge1", "Edge3"]),
                &shape
            ),
            Err(Unmeasurable::NotParallel)
        );
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::Distance,
            &edges(&shape, &["Edge3"]),
            &shape,
        ));
        assert!((v.value() - 50.0).abs() < 1e-9);
    }

    /// The board takes the value the kernel shows for a dimension only if it
    /// is the board's own number; and none for one not Resolved in its view.
    #[test]
    fn a_value_read_back_is_asserted_against_the_boards_own_number() {
        use crate::board::{Board, BoardError};
        use crate::kinds::FeatureKind;
        use crate::select::{RefExpr, Side};
        let mut b = Board::new();
        let cube = b.add_feature("cube", FeatureKind::Pad);
        let sheet = b.add_sheet("drawing", SheetSize::A4);
        let view = b
            .add_view(View::new(
                "front",
                sheet,
                cube,
                Projection::Front,
                1.0,
                [80.0, 150.0],
            ))
            .expect("a view");
        let face = b
            .add_ref(
                RefExpr::Facing(cube, Side::Front),
                b.cursors().last().expect("a cursor"),
            )
            .expect("a reference");
        let d = b
            .add_dimension("width", view, DimensionKind::DistanceX, None, face)
            .expect("a dimension");
        assert_eq!(
            b.record_dimension_value(d, 50.0),
            Err(BoardError::DimensionNotResolved(d))
        );
        let shape = cube_shape();
        let (_, geometry) = view_of_cube(Projection::Front, 1.0);
        let r = resolve_in_view(
            b.view(view).expect("the view"),
            &geometry,
            DimensionKind::DistanceX,
            &faces(&shape, &["Face1"]),
            &shape,
        )
        .expect("measurable");
        b.record_dimension_resolution(d, r).expect("recorded");
        assert_eq!(
            b.record_dimension_value(d, 49.0),
            Err(BoardError::DimensionMismatch {
                dimension: d,
                predicted: 50.0,
                measured: 49.0
            })
        );
        assert_eq!(b.dimension_value(d), None);
        assert_eq!(b.record_dimension_value(d, 50.0), Ok(()));
        assert_eq!(b.dimension_value(d), Some(50.0));
    }

    /// A true distance between two parallel edges (ruling 3 on cad-ref-005):
    /// the board's number is their distance apart, drawn between their feet,
    /// which must be opposite each other for the vertices to measure it.
    #[test]
    fn a_true_distance_between_parallel_edges_is_drawn_at_opposite_feet() {
        let shape = cube();
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        let sides = edges(&shape, &["Edge1", "Edge2"]);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::Distance,
            &sides,
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex0", "Vertex2"]);
        assert_eq!(names(v.refs()), ["Vertex1", "Vertex2"]);
        assert!((v.value() - 50.0).abs() < 1e-9);
        // placed above: at the lines' top ends
        let above = Measure {
            kind: DimensionKind::Distance,
            side: Some(DimensionSide::Above),
        };
        let v = resolved(resolve_in_view(&view, &geometry, above, &sides, &shape));
        assert_eq!(names(v.view_refs()), ["Vertex1", "Vertex3"]);
        assert_eq!(names(v.refs()), ["Vertex5", "Vertex6"]);
        assert!((v.value() - 50.0).abs() < 1e-9);
        // a right edge that starts 10 up: its foot is not opposite the left's,
        // and the two vertices would not measure the lines' distance apart
        let mut short = cube();
        short.edges[1].curve = Curve::Line {
            from: [50.0, 0.0, 10.0],
            to: [50.0, 0.0, 50.0],
        };
        let sides = edges(&short, &["Edge1", "Edge2"]);
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::Distance, &sides, &short),
            Err(Unmeasurable::FeetNotOpposite)
        );
        // their tops are opposite
        let v = resolved(resolve_in_view(&view, &geometry, above, &sides, &short));
        assert!((v.value() - 50.0).abs() < 1e-9);
    }

    /// `:on` names the side (ruling 2 on cad-ref-005): an end of the lines the
    /// dimension is drawn between, below or above for lines up the view, left
    /// or right for lines across it; and only between two lines.
    #[test]
    fn a_side_places_the_feet_and_must_be_an_end_of_the_lines() {
        let shape = cube();
        let (view, geometry) = view_of_cube(Projection::Front, 1.0);
        let on = |kind, side| Measure {
            kind,
            side: Some(side),
        };
        let front = faces(&shape, &["Face1"]);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            on(DimensionKind::DistanceX, DimensionSide::Above),
            &front,
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex1", "Vertex3"]);
        assert_eq!(names(v.refs()), ["Vertex5", "Vertex6"]);
        // below is the default
        let below = resolved(resolve_in_view(
            &view,
            &geometry,
            on(DimensionKind::DistanceX, DimensionSide::Below),
            &front,
            &shape,
        ));
        let default = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &front,
            &shape,
        ));
        assert_eq!(below, default);
        // up the face: to its right
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            on(DimensionKind::DistanceY, DimensionSide::Right),
            &front,
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex2", "Vertex3"]);
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                on(DimensionKind::DistanceX, DimensionSide::Left),
                &front,
                &shape,
            ),
            Err(Unmeasurable::SideNotAlongTheLines)
        );
        assert!(!DimensionSide::Left.suits(DimensionKind::DistanceX));
        assert!(DimensionSide::Left.suits(DimensionKind::DistanceY));
        // one edge: nothing to place
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                on(DimensionKind::Distance, DimensionSide::Below),
                &edges(&shape, &["Edge3"]),
                &shape,
            ),
            Err(Unmeasurable::SideOnOneElement)
        );
        for side in DimensionSide::ALL {
            assert_eq!(DimensionSide::parse(side.name()), Some(side));
        }
    }

    fn cube_shape() -> Shape {
        cube()
    }

    /// The third-angle places, as FreeCAD 1.1.4 draws them (probed, cad-ref-006):
    /// anchored on the front, the top stands above and the right to the right;
    /// anchored on the top, the front stands below, and the right view cannot
    /// be drawn as itself (the place to the right looks from +x with −z across).
    #[test]
    fn a_third_angle_group_places_each_side_about_its_anchor() {
        use GroupSlot::{Above, Anchor, Below, Left, Right};
        let of = GroupSlot::of;
        assert_eq!(of(Projection::Front, Projection::Front), Some(Anchor));
        assert_eq!(of(Projection::Front, Projection::Top), Some(Above));
        assert_eq!(of(Projection::Front, Projection::Right), Some(Right));
        assert_eq!(of(Projection::Top, Projection::Front), Some(Below));
        assert_eq!(of(Projection::Top, Projection::Right), None);
        assert_eq!(
            Right.frame(Projection::Top),
            ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0])
        );
        assert_eq!(of(Projection::Right, Projection::Front), Some(Left));
        assert_eq!(of(Projection::Right, Projection::Top), None);
        assert_eq!(
            GroupSlot::Behind.frame(Projection::Top),
            ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0])
        );
    }

    /// A group on the board: an item per side, each a view in its place,
    /// found by the side it draws; a side twice, or one the anchor would turn,
    /// is refused.
    #[test]
    fn a_group_is_its_items_each_a_view_in_its_place() {
        use crate::board::{Board, BoardError};
        use crate::kinds::FeatureKind;
        let mut b = Board::new();
        let cube = b.add_feature("cube", FeatureKind::Pad);
        let sheet = b.add_sheet("drawing", SheetSize::A4);
        let sides = [Projection::Front, Projection::Top, Projection::Right];
        let g = b
            .add_view_group("views", sheet, cube, &sides, 0.5, [100.0, 120.0])
            .expect("a group");
        let group = b.view_group(g).expect("the group");
        assert_eq!(
            (group.name(), group.scale(), group.items().len()),
            ("views", 0.5, 3)
        );
        let right = b.group_item(g, Projection::Right).expect("the right item");
        let view = b.view(right).expect("a view");
        assert_eq!(view.name(), "views.right");
        assert_eq!(view.group(), Some((g, GroupSlot::Right)));
        assert_eq!((view.projects(), view.scale()), (Some(cube), 0.5));
        assert_eq!(b.views().len(), 3);
        assert_eq!(
            b.add_view_group(
                "twice",
                sheet,
                cube,
                &[Projection::Top, Projection::Top],
                1.0,
                [0.0, 0.0]
            ),
            Err(BoardError::GroupSides(vec![
                Projection::Top,
                Projection::Top
            ]))
        );
        assert_eq!(
            b.add_view_group("none", sheet, cube, &[], 1.0, [0.0, 0.0]),
            Err(BoardError::GroupSides(vec![]))
        );
        assert_eq!(
            b.add_view_group(
                "turned",
                sheet,
                cube,
                &[Projection::Top, Projection::Right],
                1.0,
                [0.0, 0.0]
            ),
            Err(BoardError::NotInGroup {
                anchor: Projection::Top,
                side: Projection::Right
            })
        );
        // nothing was added by a refusal
        assert_eq!((b.views().len(), b.view_groups().len()), (3, 1));
    }

    /// The housing's bore, as the kernel names it after the pocket: one
    /// cylinder face round the axis x = 60, y = 40, bounded by its rims at
    /// z = 0 and z = 60 and its seam.
    fn bore() -> Shape {
        let face = FaceInfo {
            name: name("Face7"),
            surface: Surface::Cylinder {
                axis: [0.0, 0.0, 1.0],
                radius: 20.0,
                point: [60.0, 40.0, 0.0],
            },
            centre: [60.0, 40.0, 30.0],
            boundary: [60.0, 40.0, 30.0],
            area: 0.0,
            origin: Origin::Other,
            inward: true,
            bounds: None,
            source: None,
            from: None,
        };
        let rim = |i: usize, z: f64| EdgeInfo {
            name: name(&format!("Edge{i}")),
            curve: Curve::Circle {
                centre: [60.0, 40.0, z],
                axis: [0.0, 0.0, 1.0],
                radius: 20.0,
            },
            faces: vec![name("Face7")],
            origin: Origin::Other,
        };
        let seam = EdgeInfo {
            name: name("Edge3"),
            curve: Curve::Line {
                from: [80.0, 40.0, 0.0],
                to: [80.0, 40.0, 60.0],
            },
            faces: vec![name("Face7")],
            origin: Origin::Other,
        };
        Shape {
            faces: vec![face],
            edges: vec![rim(1, 0.0), rim(2, 60.0), seam],
            vertices: vec![],
            tool: Vec::new(),
        }
    }

    /// A section of the housing cut on the plane y = `y`, seen from below its
    /// top view (so looking at the cut from the front), as the kernel draws it:
    /// the cut's lines `half` either side of the bore's axis, and their ends.
    fn section_of_bore(y: f64, half: f64) -> (View, ViewGeometry) {
        let base = View::new(
            "plan",
            SheetId(0),
            NodeId(1),
            Projection::Top,
            0.5,
            [70.0, 150.0],
        );
        let (direction, x_direction) = SectionSide::Below.frame(&base);
        let mut view = View::new(
            "cut",
            SheetId(0),
            NodeId(1),
            Projection::Top,
            0.5,
            [200.0, 150.0],
        );
        view.section = Some(Section {
            base: ViewId(0),
            origin: Some([60.0, y, 30.0]),
            normal: direction,
            side: SectionSide::Below,
            x_direction,
        });
        let line = |i: usize, x: f64| ViewEdge {
            name: name(&format!("Edge{i}")),
            curve: Curve2::Line {
                from: [x, -30.0],
                to: [x, 30.0],
            },
        };
        let vertex = |i: usize, at: [f64; 2]| ViewVertex {
            name: name(&format!("Vertex{i}")),
            at,
        };
        let geometry = ViewGeometry {
            centre: [60.0, 40.0, 30.0],
            edges: vec![line(7, -half), line(9, half)],
            vertices: vec![
                vertex(5, [half, -30.0]),
                vertex(7, [-half, -30.0]),
                vertex(2, [half, 30.0]),
                vertex(4, [-half, 30.0]),
            ],
        };
        (view, geometry)
    }

    /// A stepped shaft along x, Ø40 to x = 60 and Ø50 on to x = 120: its step
    /// (an annulus between r 20 and 25) and its far end (a disc of r 25), each
    /// a plane face square to the axis bounded by circles about it.
    fn stepped() -> Shape {
        let plane = |n: &str, x: f64| FaceInfo {
            name: name(n),
            surface: Surface::Plane {
                normal: [1.0, 0.0, 0.0],
                offset: x,
            },
            centre: [x, 0.0, 0.0],
            boundary: [x, 0.0, 0.0],
            area: 0.0,
            origin: Origin::Other,
            inward: false,
            bounds: None,
            source: None,
            from: None,
        };
        let circle = |i: usize, x: f64, r: f64, face: &str| EdgeInfo {
            name: name(&format!("Edge{i}")),
            curve: Curve::Circle {
                centre: [x, 0.0, 0.0],
                axis: [1.0, 0.0, 0.0],
                radius: r,
            },
            faces: vec![name(face)],
            origin: Origin::Other,
        };
        Shape {
            faces: vec![plane("Face3", 60.0), plane("Face5", 120.0)],
            edges: vec![
                circle(1, 60.0, 20.0, "Face3"),
                circle(2, 60.0, 25.0, "Face3"),
                circle(3, 120.0, 25.0, "Face5"),
            ],
            vertices: vec![],
            tool: Vec::new(),
        }
    }

    /// The shaft cut on y = 0 (through its axis), seen from below its top
    /// view, as the kernel draws the cut: the step's two halves and the end
    /// whole, each line's ends a vertex.
    fn section_of_shaft() -> (View, ViewGeometry) {
        let base = View::new(
            "plan",
            SheetId(0),
            NodeId(1),
            Projection::Top,
            1.0,
            [70.0, 150.0],
        );
        let (direction, x_direction) = SectionSide::Below.frame(&base);
        let mut view = View::new(
            "cut",
            SheetId(0),
            NodeId(1),
            Projection::Top,
            1.0,
            [200.0, 150.0],
        );
        view.section = Some(Section {
            base: ViewId(0),
            origin: Some([0.0, 0.0, 0.0]),
            normal: direction,
            side: SectionSide::Below,
            x_direction,
        });
        let centre = [60.0, 0.0, 0.0];
        let at = |q: Vec3| {
            [
                dot(sub(q, centre), view.x_direction()),
                dot(sub(q, centre), view.y_direction()),
            ]
        };
        let line = |i: usize, a: Vec3, b: Vec3| ViewEdge {
            name: name(&format!("Edge{i}")),
            curve: Curve2::Line {
                from: at(a),
                to: at(b),
            },
        };
        let vertex = |i: usize, q: Vec3| ViewVertex {
            name: name(&format!("Vertex{i}")),
            at: at(q),
        };
        let geometry = ViewGeometry {
            centre,
            edges: vec![
                line(1, [60.0, 0.0, 20.0], [60.0, 0.0, 25.0]),
                line(2, [60.0, 0.0, -25.0], [60.0, 0.0, -20.0]),
                line(3, [120.0, 0.0, -25.0], [120.0, 0.0, 25.0]),
            ],
            vertices: vec![
                vertex(1, [60.0, 0.0, 25.0]),
                vertex(2, [60.0, 0.0, -25.0]),
                vertex(3, [120.0, 0.0, 25.0]),
                vertex(4, [120.0, 0.0, -25.0]),
                vertex(5, [60.0, 0.0, 20.0]),
                vertex(6, [60.0, 0.0, -20.0]),
            ],
        };
        (view, geometry)
    }

    /// A shoulder and an end seen edge-on in a section through the axis (T4.5,
    /// cad-core-002 ruling 4): each circle projects as a line whose ends are
    /// computed, the face cut between them; the length between the step and
    /// the end is 60, drawn at the feet below the axis by default and above it
    /// when placed there; a face whose circles miss the plane is Lost.
    #[test]
    fn a_shoulder_seen_edge_on_in_a_section_is_cut_where_its_circles_reach() {
        let shape = stepped();
        let both = ElementSet::of_faces(NodeId(1), shape.faces.clone());
        let (view, geometry) = section_of_shaft();
        let below = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &both,
            &shape,
        ));
        assert!((below.value() - 60.0).abs() < 1e-9, "{}", below.value());
        let above = Measure {
            kind: DimensionKind::DistanceX,
            side: Some(DimensionSide::Above),
        };
        let above = resolved(resolve_in_view(&view, &geometry, above, &both, &shape));
        assert!((above.value() - 60.0).abs() < 1e-9);
        let (b, a) = (names(below.view_refs()), names(above.view_refs()));
        assert_ne!(b, a);
        assert_eq!(b.len(), 2);
        assert_eq!(a.len(), 2);
        // the view does not draw the step's half where the board says: Lost
        let (view, mut geometry) = section_of_shaft();
        geometry.edges.retain(|e| e.name.as_str() != "Edge2");
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::DistanceX, &both, &shape),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
        // cut on y = 30, past the shaft's radius: nothing to cut
        let (mut view, geometry) = section_of_shaft();
        if let Some(s) = view.section.as_mut() {
            s.origin = Some([0.0, 30.0, 0.0]);
        }
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::DistanceX, &both, &shape),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
    }

    /// A section through the bore's axis cuts it in two lines Ø40 apart, a
    /// dimension across them drawn at their feet and measured in the view (no
    /// 3D references: the cut is not an element of the solid); a plane 10 off
    /// the axis cuts a chord; a plane past the bore cuts nothing.
    #[test]
    fn a_section_cuts_a_bore_in_two_lines_its_chord_apart() {
        let shape = bore();
        let walls = ElementSet::of_faces(NodeId(1), shape.faces.clone());
        let (view, geometry) = section_of_bore(40.0, 20.0);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::Diameter,
            &walls,
            &shape,
        ));
        assert_eq!(names(v.view_refs()), ["Vertex5", "Vertex7"]);
        assert!(v.refs().is_empty() && v.projected());
        assert_eq!(v.drawn_as(), DimensionKind::DistanceX);
        assert!((v.value() - 40.0).abs() < 1e-9);
        // above: at the lines' top ends
        let above = Measure {
            kind: DimensionKind::Diameter,
            side: Some(DimensionSide::Above),
        };
        let v = resolved(resolve_in_view(&view, &geometry, above, &walls, &shape));
        assert_eq!(names(v.view_refs()), ["Vertex2", "Vertex4"]);
        // 10 off the axis: the chord, 2 √(20² − 10²)
        let chord = 2.0 * 300.0_f64.sqrt();
        let (view, geometry) = section_of_bore(50.0, chord / 2.0);
        let v = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &walls,
            &shape,
        ));
        assert!((v.value() - chord).abs() < 1e-9, "{}", v.value());
        // a cut the view does not draw where the board says is Lost, not guessed
        let (view, geometry) = section_of_bore(40.0, 19.0);
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::Diameter, &walls, &shape),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
        // past the bore: nothing to cut
        let (view, geometry) = section_of_bore(70.0, 20.0);
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::Diameter, &walls, &shape),
            Ok(Resolution::Lost(LostReason::NoMatch))
        );
        // a radius is drawn on a circle; a face that is not a bore is not cut here
        let (view, geometry) = section_of_bore(40.0, 20.0);
        assert_eq!(
            resolve_in_view(&view, &geometry, DimensionKind::Radius, &walls, &shape),
            Err(Unmeasurable::NotACircle)
        );
        let cube = cube();
        assert_eq!(
            resolve_in_view(
                &view,
                &geometry,
                DimensionKind::DistanceX,
                &faces(&cube, &["Face1"]),
                &cube
            ),
            Err(Unmeasurable::NotCut)
        );
    }

    /// The side a section is seen from, about its base view (as FreeCAD's
    /// section from a base view): below the top view looks at the front; to
    /// the right of the front view looks from +x; and on the board the section
    /// knows the view it is cut from (`sections-of`), and is refused if it
    /// would not be seen square on.
    #[test]
    fn a_section_is_seen_square_on_from_a_side_of_its_view() {
        use crate::board::{Board, BoardError};
        use crate::kinds::FeatureKind;
        let top = View::new(
            "plan",
            SheetId(0),
            NodeId(1),
            Projection::Top,
            1.0,
            [0.0, 0.0],
        );
        assert_eq!(
            SectionSide::Below.frame(&top),
            ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0])
        );
        assert_eq!(
            SectionSide::Above.frame(&top),
            ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0])
        );
        let front = View::new(
            "f",
            SheetId(0),
            NodeId(1),
            Projection::Front,
            1.0,
            [0.0, 0.0],
        );
        assert_eq!(
            SectionSide::Right.frame(&front),
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
        );
        assert_eq!(
            SectionSide::Left.frame(&front),
            ([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0])
        );
        let mut b = Board::new();
        let housing = b.add_feature("housing", FeatureKind::Pad);
        let sheet = b.add_sheet("drawing", SheetSize::A4);
        let plan = b
            .add_view(View::new(
                "plan",
                sheet,
                housing,
                Projection::Top,
                0.5,
                [70.0, 150.0],
            ))
            .expect("a view");
        // the plane y = 40, its normal either way
        let plane = Some(([60.0, 40.0, 30.0], [0.0, 1.0, 0.0]));
        let cut = b
            .add_section_view("cut", plan, plane, SectionSide::Below, 0.5, [200.0, 150.0])
            .expect("a section");
        let section = b.view(cut).and_then(View::section).expect("a section");
        assert_eq!(section.base(), plan);
        assert_eq!(section.normal(), [0.0, -1.0, 0.0]);
        assert_eq!(b.view(cut).map(View::direction), Some([0.0, -1.0, 0.0]));
        assert_eq!(
            b.add_section_view("side", plan, plane, SectionSide::Left, 0.5, [0.0, 0.0]),
            Err(BoardError::SectionNotSquare {
                normal: [0.0, 1.0, 0.0],
                direction: [-1.0, 0.0, 0.0]
            })
        );
        // until its plane is placed it is on the board without one
        let later = b
            .add_section_view("later", plan, None, SectionSide::Left, 0.5, [0.0, 0.0])
            .expect("a section");
        assert_eq!(
            b.view(later)
                .and_then(View::section)
                .and_then(Section::origin),
            None
        );
        for side in SectionSide::ALL {
            assert_eq!(SectionSide::parse(side.name()), Some(side));
        }
    }

    /// A dimension waiting on a value is drawn at its stub: two points of
    /// its view, each matched to exactly one vertex the kernel drew there;
    /// until then, or where two vertices lie at a point, it has no references.
    /// Only a pending dimension has a stub.
    #[test]
    fn a_stub_is_matched_to_the_vertices_the_kernel_drew_there() {
        use crate::board::{Board, BoardError};
        use crate::kinds::FeatureKind;
        use crate::reference::Query;
        use crate::select::RefExpr;
        let mut b = Board::new();
        let block = b.add_feature("block", FeatureKind::Pad);
        let sheet = b.add_sheet("drawing", SheetSize::A4);
        let view = b
            .add_view(View::new(
                "cut",
                sheet,
                block,
                Projection::Front,
                0.5,
                [0.0, 0.0],
            ))
            .expect("a view");
        let walls = b
            .add_ref(RefExpr::TopOf(block), b.cursors().last().expect("a cursor"))
            .expect("a reference");
        let d = b
            .add_dimension("bore", view, DimensionKind::Diameter, None, walls)
            .expect("a dimension");
        let axis = [[0.0, -30.0], [0.0, 30.0]];
        assert_eq!(
            b.record_dimension_stub(d, axis),
            Err(BoardError::DimensionNotPending(d))
        );
        let q = Query {
            node: "centre".into(),
            missing: "the diameter".into(),
            kind: "diameter",
        };
        b.record_dimension_resolution(d, Resolution::Pending(q))
            .expect("pending");
        // the view not drawn yet: no references
        b.record_dimension_stub(d, axis).expect("a stub");
        assert!(
            b.dimension_stub(d)
                .is_some_and(|s| s.view_refs().is_empty())
        );
        let vertex = |i: usize, at: [f64; 2]| ViewVertex {
            name: name(&format!("Vertex{i}")),
            at,
        };
        let mut geometry = ViewGeometry {
            centre: [60.0, 40.0, 30.0],
            edges: vec![],
            vertices: vec![
                vertex(0, [-60.0, -30.0]),
                vertex(4, [0.0, -30.0]),
                vertex(5, [0.0, 30.0]),
            ],
        };
        b.record_view_geometry(view, geometry.clone())
            .expect("drawn");
        b.record_dimension_stub(d, axis).expect("a stub");
        let stub = b.dimension_stub(d).expect("a stub");
        assert_eq!(names(stub.view_refs()), ["Vertex4", "Vertex5"]);
        assert_eq!(stub.drawn_as(), DimensionKind::DistanceX);
        // two vertices at one point: not one, so not drawn
        geometry.vertices.push(vertex(6, [0.0, 30.0]));
        b.record_view_geometry(view, geometry).expect("drawn");
        b.record_dimension_stub(d, axis).expect("a stub");
        assert!(
            b.dimension_stub(d)
                .is_some_and(|s| s.view_refs().is_empty())
        );
    }

    /// A bolt pattern seen square on, dimensioned across and up centre to
    /// centre: the four Ø8 holes of the housing on 80 × 50, as the kernel
    /// draws them in the top view (a vertex at each circle's centre, and the
    /// two where each circle's seam meets it).
    #[test]
    fn a_bolt_pattern_is_dimensioned_between_its_extreme_centres() {
        let rim = |i: usize, x: f64, y: f64, z: f64| EdgeInfo {
            name: name(&format!("Edge{i}")),
            curve: Curve::Circle {
                centre: [x, y, z],
                axis: [0.0, 0.0, 1.0],
                radius: 4.0,
            },
            faces: vec![name(&format!("Face{}", 10 + i / 2))],
            origin: Origin::Other,
        };
        let holes = [(20.0, 15.0), (100.0, 15.0), (20.0, 65.0), (100.0, 65.0)];
        let mut edges = Vec::new();
        let mut faces = Vec::new();
        for (h, (x, y)) in holes.iter().enumerate() {
            edges.push(rim(2 * h, *x, *y, 0.0));
            edges.push(rim(2 * h + 1, *x, *y, 60.0));
            faces.push(FaceInfo {
                name: name(&format!("Face{}", 10 + h)),
                surface: Surface::Cylinder {
                    axis: [0.0, 0.0, 1.0],
                    radius: 4.0,
                    point: [*x, *y, 0.0],
                },
                centre: [*x, *y, 30.0],
                boundary: [*x, *y, 30.0],
                area: 0.0,
                origin: Origin::Other,
                inward: true,
                bounds: None,
                source: None,
                from: None,
            });
        }
        let shape = Shape {
            faces: faces.clone(),
            edges,
            vertices: vec![],
            tool: Vec::new(),
        };
        let walls = ElementSet::of_faces(NodeId(1), faces);
        let view = View::new(
            "plan",
            SheetId(0),
            NodeId(1),
            Projection::Top,
            0.5,
            [0.0, 0.0],
        );
        let centre = |i: usize, at: [f64; 2]| ViewVertex {
            name: name(&format!("Vertex{i}")),
            at,
        };
        let circle = |i: usize, c: [f64; 2]| ViewEdge {
            name: name(&format!("Edge{i}")),
            curve: Curve2::Circle {
                centre: c,
                radius: 4.0,
            },
        };
        let at = [[-40.0, -25.0], [40.0, -25.0], [-40.0, 25.0], [40.0, 25.0]];
        let geometry = ViewGeometry {
            centre: [60.0, 40.0, 30.0],
            edges: at
                .iter()
                .enumerate()
                .map(|(i, c)| circle(4 + i, *c))
                .collect(),
            vertices: at
                .iter()
                .enumerate()
                .flat_map(|(i, c)| {
                    [
                        centre(6 + 3 * i, *c),
                        centre(4 + 3 * i, [c[0] + 4.0, c[1]]),
                        centre(5 + 3 * i, [c[0] + 4.0, c[1]]),
                    ]
                })
                .collect(),
        };
        let across = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceX,
            &walls,
            &shape,
        ));
        assert!((across.value() - 80.0).abs() < 1e-9);
        // the lower pair, the default side, and measured in the view
        assert_eq!(names(across.view_refs()), ["Vertex6", "Vertex9"]);
        assert!(across.projected());
        let up = resolved(resolve_in_view(
            &view,
            &geometry,
            DimensionKind::DistanceY,
            &walls,
            &shape,
        ));
        assert!((up.value() - 50.0).abs() < 1e-9);
        assert_eq!(names(up.view_refs()), ["Vertex6", "Vertex12"]);
        // placed above: the upper pair
        let above = Measure {
            kind: DimensionKind::DistanceX,
            side: Some(DimensionSide::Above),
        };
        let v = resolved(resolve_in_view(&view, &geometry, above, &walls, &shape));
        assert_eq!(names(v.view_refs()), ["Vertex12", "Vertex15"]);
    }

    #[test]
    fn projections_are_right_handed_and_name_round_trip() {
        for p in Projection::ALL {
            assert_eq!(Projection::parse(p.name()), Some(p));
            assert_eq!(dot(p.y_direction(), p.direction()), 0.0);
        }
        assert_eq!(Projection::Front.y_direction(), [0.0, 0.0, 1.0]);
        assert_eq!(Projection::Top.y_direction(), [0.0, 1.0, 0.0]);
        assert_eq!(Projection::Right.y_direction(), [0.0, 0.0, 1.0]);
        for k in DimensionKind::ALL {
            assert_eq!(DimensionKind::parse(k.name()), Some(k));
        }
        assert_eq!(SheetSize::parse("A4"), Some(SheetSize::A4));
    }

    /// Between two instances' interfaces in a view of the assembly (T3.4):
    /// the headstock's two caps' seats, seen edge-on in its front view as
    /// lines across it, a distance up between their left-hand ends, each the
    /// view's one vertex there (as the kernel drew the view, probed on
    /// 1.1.4). A seat seen face-on is no line: refused, and so is a
    /// distance along neither axis; a vertex not drawn there is Lost.
    #[test]
    fn a_dimension_between_two_instances_seats_is_resolved_in_the_view() {
        use crate::assembly::PlaneSite;
        let seat = |z: f64, normal: f64| {
            InterfaceGeometry::Plane(PlaneSite {
                origin: [60.0, 40.0, z],
                normal: [0.0, 0.0, normal],
                outline: vec![
                    Curve::Line {
                        from: [0.0, 0.0, z],
                        to: [120.0, 0.0, z],
                    },
                    Curve::Line {
                        from: [120.0, 0.0, z],
                        to: [120.0, 80.0, z],
                    },
                    Curve::Circle {
                        centre: [20.0, 15.0, z],
                        axis: [0.0, 0.0, 1.0],
                        radius: 4.0,
                    },
                ],
            })
        };
        let (upper, lower) = (seat(60.0, -1.0), seat(0.0, 1.0));
        let view = View::of_assembly("front", SheetId(0), Projection::Front, 0.5, [90.0, 140.0]);
        let vertex = |n: &str, at: [f64; 2]| ViewVertex::new(ElementName::new(n), at);
        let g = ViewGeometry::new(
            [60.0, 112.5, 142.5],
            Vec::new(),
            vec![
                vertex("Vertex0", [-60.0, -142.5]),
                vertex("Vertex1", [-60.0, -82.5]),
                vertex("Vertex2", [60.0, -142.5]),
            ],
        );
        let r = resolve_between(&view, &g, DimensionKind::DistanceY, [&upper, &lower]).unwrap();
        let Resolution::Resolved(in_view) = r else {
            panic!("{r:?}");
        };
        let names: Vec<&str> = in_view
            .view_refs()
            .iter()
            .map(ElementName::as_str)
            .collect();
        assert_eq!(names, ["Vertex1", "Vertex0"]);
        assert_eq!(in_view.value(), 60.0);
        assert!(in_view.projected() && in_view.base().is_none());
        // drawn on the right-hand ends: Vertex3 is not drawn there
        let right = Measure::new(DimensionKind::DistanceY, Some(DimensionSide::Right));
        assert!(matches!(
            resolve_between(&view, &g, right, [&upper, &lower]),
            Ok(Resolution::Lost(_))
        ));
        // seen from above, a seat is face-on: no line
        let top = View::of_assembly("top", SheetId(0), Projection::Top, 0.5, [90.0, 140.0]);
        assert_eq!(
            resolve_between(&top, &g, DimensionKind::DistanceY, [&upper, &lower]),
            Err(Unmeasurable::NotDrawnAsOne)
        );
        assert_eq!(
            resolve_between(&view, &g, DimensionKind::Distance, [&upper, &lower]),
            Err(Unmeasurable::BetweenNeedsAnAxis)
        );
        // the seats run across the view: not square to a distance across
        assert_eq!(
            resolve_between(&view, &g, DimensionKind::DistanceX, [&upper, &lower]),
            Err(Unmeasurable::NotSquare)
        );
    }
}
