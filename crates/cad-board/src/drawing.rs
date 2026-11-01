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

use crate::assembly::InstanceId;
use crate::board::{Board, BoardError, NodeId};
use crate::frame::cross;
use crate::kinds::EdgeKind;
use crate::table::{Fact, Key, no_facts};
use crate::topology::{TOL, Vec3, dot};
use board_core::api::{Handle, Ops};

pub(crate) mod dimension;
pub(crate) mod in_view;
pub(crate) mod sheet;

pub(crate) use self::dimension::*;
pub(crate) use self::in_view::*;
pub(crate) use self::sheet::*;

/// A view on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ViewId(pub(crate) usize);

/// A projection group on the board: several views of one solid, laid out
/// together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GroupId(pub(crate) usize);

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
        // a section is drawn square on to its cut, centred where it stands:
        // the box seen along its direction bounds what it draws (cad-core-021)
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
    /// ruling 7; refused from cad-core-021, the frame-fit row): the title
    /// block, if it overlaps it, and the frame, if it runs out of the drawing
    /// space, each with by how much in mm. Empty where it fits, or where the
    /// board predicts no extent. A view of an assembly is held against the
    /// instances' predicted box; a view of a part's solid against `solid`,
    /// the part's box once the kernel has reported it.
    pub fn off_sheet(
        &self,
        view: ViewId,
        solid: Option<&crate::assembly::BoundingBox>,
    ) -> Vec<(OffSheet, f64)> {
        let Some((lo, hi)) = self.view_extent(view, solid) else {
            return Vec::new();
        };
        self.get(view)
            .and_then(|v| self.get(v.sheet()))
            .map_or_else(Vec::new, |s| overruns(s.size(), lo, hi))
    }

    /// How wide and high a bill of materials table is drawn, in mm, as the
    /// board predicts it (`Bom::drawn_size`): what the kernel's drawn table
    /// is held to (cad-core-021 ruling 2).
    pub fn table_extent(&self, table: crate::balloon::BomTableId) -> Option<[f64; 2]> {
        let t = self.get(table)?;
        self.get(t.bom()).map(crate::bom::Bom::drawn_size)
    }

    /// What a bill of materials table runs over on its sheet, as `off_sheet`
    /// says it of a view: the table is drawn centred where it stands, at the
    /// size its rows and columns give it (`Bom::drawn_size`).
    pub fn table_off_sheet(&self, table: crate::balloon::BomTableId) -> Vec<(OffSheet, f64)> {
        let Some(t) = self.get(table) else {
            return Vec::new();
        };
        let (Some(bom), Some(sheet)) = (self.get(t.bom()), self.get(t.sheet())) else {
            return Vec::new();
        };
        let [w, h] = bom.drawn_size();
        let [x, y] = t.at();
        overruns(
            sheet.size(),
            [x - w / 2.0, y - h / 2.0],
            [x + w / 2.0, y + h / 2.0],
        )
    }
}

/// What a box drawn from `lo` to `hi` on a sheet of `size` runs over: the
/// title block by the least move that clears it, the frame by the most it
/// runs out of the drawing space, in mm.
fn overruns(size: SheetSize, lo: [f64; 2], hi: [f64; 2]) -> Vec<(OffSheet, f64)> {
    let mut out = Vec::new();
    let (tl, th) = size.title_block();
    if lo[0] < th[0] && hi[0] > tl[0] && lo[1] < th[1] && hi[1] > tl[1] {
        let across = (hi[0] - tl[0]).min(th[0] - lo[0]);
        let up = (hi[1] - tl[1]).min(th[1] - lo[1]);
        out.push((OffSheet::TitleBlock, across.min(up)));
    }
    let (dl, dh) = size.drawing_space();
    let by = [dl[0] - lo[0], dl[1] - lo[1], hi[0] - dh[0], hi[1] - dh[1]]
        .into_iter()
        .fold(0.0_f64, f64::max);
    if by > 0.0 {
        out.push((OffSheet::Frame, by));
    }
    out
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::InterfaceGeometry;
    use crate::frame::sub;
    use crate::reference::{LostReason, Resolution};
    use crate::select::ElementSet;
    use crate::topology::{Curve, EdgeInfo, ElementName, Shape, Surface};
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
            carved: false,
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
            ends: [from, to],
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
            geometry_only: false,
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
            own: Vec::new(),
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
            carved: false,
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
            ends: [[80.0, 40.0, z]; 2],
        };
        let seam = EdgeInfo {
            name: name("Edge3"),
            curve: Curve::Line {
                from: [80.0, 40.0, 0.0],
                to: [80.0, 40.0, 60.0],
            },
            faces: vec![name("Face7")],
            origin: Origin::Other,
            ends: [[80.0, 40.0, 0.0], [80.0, 40.0, 60.0]],
        };
        Shape {
            faces: vec![face],
            edges: vec![rim(1, 0.0), rim(2, 60.0), seam],
            vertices: vec![],
            tool: Vec::new(),
            geometry_only: false,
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
            own: Vec::new(),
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
            carved: false,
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
            ends: [[x, r, 0.0]; 2],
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
            geometry_only: false,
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
            own: Vec::new(),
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
            own: Vec::new(),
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
            ends: [[x + 4.0, y, z]; 2],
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
                carved: false,
            });
        }
        let shape = Shape {
            faces: faces.clone(),
            edges,
            vertices: vec![],
            tool: Vec::new(),
            geometry_only: false,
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
            own: Vec::new(),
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
    /// The angle between two instances' faces seen edge-on (T6.6): a
    /// dovetail's floor and its flank rising 8 over 4, in the front view,
    /// 63.43° where they meet, drawn on the view's edge along each; two
    /// parallel faces make no angle; a face the view draws no edge along is
    /// Lost.
    #[test]
    fn an_angle_between_two_faces_seen_edge_on_is_resolved_in_the_view() {
        use crate::assembly::PlaneSite;
        let face = |from: [f64; 3], to: [f64; 3], normal: [f64; 3]| {
            InterfaceGeometry::Plane(PlaneSite {
                origin: from,
                normal,
                outline: vec![
                    Curve::Line { from, to },
                    Curve::Line {
                        from: [from[0], 100.0, from[2]],
                        to: [to[0], 100.0, to[2]],
                    },
                ],
            })
        };
        let s = 5f64.sqrt();
        let floor = face([48.0, 0.0, 23.0], [72.0, 0.0, 23.0], [0.0, 0.0, 1.0]);
        let flank = face(
            [48.0, 0.0, 23.0],
            [52.0, 0.0, 31.0],
            [2.0 / s, 0.0, -1.0 / s],
        );
        let view = View::of_assembly("front", SheetId(0), Projection::Front, 0.5, [90.0, 140.0]);
        let edge = |n: &str, from: [f64; 2], to: [f64; 2]| {
            ViewEdge::new(ElementName::new(n), Curve2::Line { from, to })
        };
        let g = ViewGeometry::new(
            [0.0; 3],
            vec![
                edge("Edge0", [48.0, 23.0], [72.0, 23.0]),
                edge("Edge1", [52.0, 31.0], [48.0, 23.0]),
                edge("Edge2", [0.0, 0.0], [120.0, 0.0]),
                // another instance's edge drawn over the floor's: one line
                edge("Edge3", [72.0, 23.0], [48.0, 23.0]),
            ],
            Vec::new(),
        );
        let r = resolve_between(&view, &g, DimensionKind::Angle, [&floor, &flank]).unwrap();
        let Resolution::Resolved(in_view) = r else {
            panic!("{r:?}");
        };
        let names: Vec<&str> = in_view
            .view_refs()
            .iter()
            .map(ElementName::as_str)
            .collect();
        assert_eq!(names, ["Edge0", "Edge1"]);
        assert!((in_view.value() - 8f64.atan2(4.0).to_degrees()).abs() <= 1e-9);
        assert_eq!(in_view.drawn_as(), DimensionKind::Angle);
        assert_eq!(
            resolve_between(&view, &g, DimensionKind::Angle, [&floor, &floor]),
            Err(Unmeasurable::NoAngle)
        );
        let bare = ViewGeometry::new([0.0; 3], g.edges[..1].to_vec(), Vec::new());
        assert!(matches!(
            resolve_between(&view, &bare, DimensionKind::Angle, [&floor, &flank]),
            Ok(Resolution::Lost(_))
        ));
        // the flank drawn on past the face, where another instance's flank
        // runs on in line with it: the same line
        let mut further = g.clone();
        further.edges[1] = edge("Edge1", [54.0, 35.0], [48.0, 23.0]);
        assert!(matches!(
            resolve_between(&view, &further, DimensionKind::Angle, [&floor, &flank]),
            Ok(Resolution::Resolved(_))
        ));
        // a piece of the floor's line drawn apart from it: two readings
        let mut pieces = g.clone();
        pieces.edges.push(edge("Edge4", [60.0, 23.0], [72.0, 23.0]));
        assert!(matches!(
            resolve_between(&view, &pieces, DimensionKind::Angle, [&floor, &flank]),
            Ok(Resolution::Ambiguous(_))
        ));
        // drawn where the lines meet, on no side
        assert!(!DimensionSide::Below.suits(DimensionKind::Angle));
    }

    /// A thread's callout (T6.6): the feed's screw, Tr16x4 over 480 along x
    /// on z 126, in the front view about its centre (z 125), drawn across
    /// its outline lines at the thread's start, each end the view's one
    /// vertex there (as the kernel drew it, 1.1.4); its number the major
    /// diameter, its text the designation. Seen end-on it has no outline
    /// lines: refused; a vertex not drawn is Lost.
    #[test]
    fn a_threads_callout_is_resolved_across_its_outline_lines() {
        use crate::assembly::CylinderSite;
        use crate::interface::Thread;
        let screw = InterfaceGeometry::Cylinder(CylinderSite {
            point: [60.0, 120.0, 126.0],
            direction: [1.0, 0.0, 0.0],
            diameter: 16.0,
            length: 480.0,
        });
        let thread = Thread::parse("Tr16x4").unwrap();
        let view = View::of_assembly("front", SheetId(0), Projection::Front, 0.2, [70.0, 230.0]);
        let vertex = |n: &str, at: [f64; 2]| ViewVertex::new(ElementName::new(n), at);
        let g = ViewGeometry::new(
            [315.0, 120.0, 125.0],
            Vec::new(),
            vec![
                vertex("Vertex22", [-255.0, -7.0]),
                vertex("Vertex26", [-255.0, 9.0]),
                vertex("Vertex25", [225.0, -7.0]),
            ],
        );
        let r = resolve_callout(&view, &g, None, &screw, thread).unwrap();
        let Resolution::Resolved(in_view) = r else {
            panic!("{r:?}");
        };
        let names: Vec<&str> = in_view
            .view_refs()
            .iter()
            .map(ElementName::as_str)
            .collect();
        assert_eq!(names, ["Vertex22", "Vertex26"]);
        assert_eq!(in_view.value(), 16.0);
        assert_eq!(in_view.callout(), Some("Tr16x4"));
        assert_eq!(in_view.drawn_as(), DimensionKind::DistanceY);
        // at the thread's end: one of the two is not drawn there
        assert!(matches!(
            resolve_callout(&view, &g, Some(DimensionSide::Right), &screw, thread),
            Ok(Resolution::Lost(_))
        ));
        let end_on = View::of_assembly("right", SheetId(0), Projection::Right, 0.2, [70.0, 230.0]);
        assert_eq!(
            resolve_callout(&end_on, &g, None, &screw, thread),
            Err(Unmeasurable::NoCallout)
        );
    }
}
