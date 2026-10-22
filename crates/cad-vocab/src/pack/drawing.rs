//! The drawing pack (layer 9): `sheet`, `view`, `views`, `section-view`,
//! `dimension` and `export` (`drawing.dsl`), and what each does: sheets, the
//! views that project solids onto them and the dimensions that annotate them.

use cad_board::api::{
    BoardError, Datum, Dimension, DimensionFact, DimensionId, DimensionKind, DimensionSide, Export,
    ExportFormat, Exported, Measure, Projection, Query, Resolution, Sheet, SheetSize, TitleBlock,
    Unmeasurable, Vec3, View, resolve_in_view,
};

use crate::lexicon::{Entry, Select};
use crate::problem::ProblemKind;
use crate::types::{Loc, Ty};

use crate::check::*;

impl Machine<'_> {
    /// `tbd part :as <name>`: a placeholder part (Law 12) on the board, a name
    /// and nothing else; it may expose interfaces by kind and nominal, and is
    /// pending wherever a reference into it would resolve.
    /// A label a drawing word requires (`:as`), as a path, or the problem
    /// reported for want of one or for a clash.
    pub(crate) fn drawing_label(
        &mut self,
        e: &Entry,
        label: Option<String>,
        loc: Loc,
    ) -> Option<String> {
        self.labelled = true;
        let Some(label) = label else {
            self.problem(
                ProblemKind::NameRequired {
                    word: e.name.clone(),
                },
                loc,
            );
            return None;
        };
        let path = self.path(&label);
        if let Some(clash) = self.clash(&path) {
            self.problem(clash, loc);
            return None;
        }
        Some(path)
    }

    /// `sheet`: a drawing sheet of a size, named.
    pub(crate) fn sheet(
        &mut self,
        e: &Entry,
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let value = match (
            self.mode,
            named_name(named, "size").and_then(SheetSize::parse),
        ) {
            (Mode::Infer, _) | (Mode::Check, None) => Value::Unknown,
            (Mode::Check, Some(size)) => {
                let title_block = TitleBlock {
                    title: named_text(named, "title"),
                    number: named_text(named, "number"),
                    drawn_by: named_text(named, "drawn-by"),
                    revision: named_text(named, "revision"),
                    date: named_text(named, "date"),
                    material: named_text(named, "material"),
                };
                let made = self.board.add(Sheet::new(path.clone(), size));
                match made.and_then(|id| self.board.record_fact(id, title_block).map(|()| id)) {
                    Ok(id) => Value::Sheet(id),
                    Err(err) => {
                        self.board_problem(err, loc);
                        return None;
                    }
                }
            }
        };
        self.names.insert(
            path,
            Slot {
                ty: Ty::Sheet,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `view`: the finished part, as seen from one side, on a sheet.
    pub(crate) fn view(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let made = match self.mode {
            Mode::Infer => None,
            Mode::Check => {
                let solid = args.first()?.value.solid();
                let sheet = args.get(1)?.value.sheet();
                let from = named_name(named, "from").and_then(Projection::parse);
                let scale = named_num(named, "scale");
                let at = named_pair(named, "at");
                match (solid, sheet, from, scale, at) {
                    (Some(solid), Some(sheet), Some(from), Some(scale), Some((x, y))) => {
                        let view = View::new(path.clone(), sheet, solid, from, scale, [x, y]);
                        match self.board.add(view) {
                            Ok(id) => Some(id),
                            Err(err) => {
                                self.board_problem(err, loc);
                                return None;
                            }
                        }
                    }
                    _ => None,
                }
            }
        };
        let value = made.map_or(Value::Unknown, Value::View);
        self.names.insert(
            path,
            Slot {
                ty: Ty::View,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `views`: the finished part on a sheet as a third-angle projection
    /// group, an item for each side named, the first the anchor.
    pub(crate) fn views(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let made = match self.mode {
            Mode::Infer => None,
            Mode::Check => {
                let solid = args.first()?.value.solid();
                let sheet = args.get(1)?.value.sheet();
                let from: Option<Vec<Projection>> = named_names(named, "from")
                    .map(|ns| ns.iter().filter_map(|n| Projection::parse(n)).collect());
                let scale = named_num(named, "scale");
                let at = named_pair(named, "at");
                match (solid, sheet, from, scale, at) {
                    (Some(solid), Some(sheet), Some(from), Some(scale), Some((x, y))) => {
                        if let Some(detail) = group_refusal(&from) {
                            self.problem(
                                ProblemKind::ViewGroup {
                                    group: path,
                                    detail,
                                },
                                loc,
                            );
                            return None;
                        }
                        match self.board.add_view_group(
                            path.clone(),
                            sheet,
                            solid,
                            &from,
                            scale,
                            [x, y],
                        ) {
                            Ok(id) => Some(id),
                            Err(err) => {
                                self.board_problem(err, loc);
                                return None;
                            }
                        }
                    }
                    _ => None,
                }
            }
        };
        let value = made.map_or(Value::Unknown, Value::Views);
        self.names.insert(
            path,
            Slot {
                ty: Ty::Views,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `front-of`, `top-of`, `right-of` a projection group: the item that
    /// draws that side, or the problem that it has none.
    pub(crate) fn group_item(&mut self, sel: Select, group: &Value, loc: Loc) -> Value {
        let Value::Views(id) = group else {
            return Value::Unknown;
        };
        let side = match sel {
            Select::Facing(cad_board::api::Side::Front) => Projection::Front,
            Select::TopOf => Projection::Top,
            Select::Facing(cad_board::api::Side::Right) => Projection::Right,
            Select::BottomOf
            | Select::SidesOf
            | Select::EdgesOf
            | Select::Filter(_)
            | Select::Around
            | Select::Facing(cad_board::api::Side::Back | cad_board::api::Side::Left)
            | Select::WallsOf => return Value::Poison,
        };
        match self.board.group_item(*id, side) {
            Some(v) => Value::View(v),
            None => {
                let group_name = self
                    .board
                    .get(*id)
                    .map(|g| g.name().to_owned())
                    .unwrap_or_default();
                self.problem(
                    ProblemKind::ViewGroup {
                        detail: format!("it draws no {} view", side.name()),
                        group: group_name,
                    },
                    loc,
                );
                Value::Poison
            }
        }
    }

    /// `section-view`: the view cut on a datum plane, seen from a side of it,
    /// square on. The plane is placed once its face is: until then the
    /// section is on the board without it, and is drawn once it is known.
    pub(crate) fn section_view(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        let made = match self.mode {
            Mode::Infer => None,
            Mode::Check => {
                let base = args.first()?.value.view();
                let through = named_name(named, "through").and_then(|n| self.datum_plane(n));
                let side = named_name(named, "from").and_then(cad_board::api::SectionSide::parse);
                let scale = named_num(named, "scale");
                let at = named_pair(named, "at");
                match (base, through, side, scale, at) {
                    (Some(base), Some(plane), Some(side), Some(scale), Some((x, y))) => {
                        let placed = match self.board.resolution(plane) {
                            Some(Resolution::Resolved(f)) => Some((f.origin(), f.n())),
                            Some(Resolution::Ambiguous(_) | Resolution::Lost(_)) => {
                                let detail =
                                    self.board.get(plane).and_then(Datum::from).map_or_else(
                                        || "its plane did not resolve".to_owned(),
                                        |f| self.board.describe_resolution(f),
                                    );
                                self.problem(
                                    ProblemKind::SectionPlane {
                                        section: path,
                                        detail: format!("its plane is not placed: {detail}"),
                                    },
                                    loc,
                                );
                                return None;
                            }
                            Some(Resolution::Pending(_)) | None => None,
                        };
                        match self.board.add_section_view(
                            path.clone(),
                            base,
                            placed,
                            side,
                            scale,
                            [x, y],
                        ) {
                            Ok(id) => Some(id),
                            Err(BoardError::SectionNotSquare { .. }) => {
                                self.problem(
                                    ProblemKind::SectionPlane {
                                        section: path,
                                        detail: format!(
                                            "seen from the {} of its view it is not seen square on: the plane's normal does not run the way it looks",
                                            side.name()
                                        ),
                                    },
                                    loc,
                                );
                                return None;
                            }
                            Err(err) => {
                                self.board_problem(err, loc);
                                return None;
                            }
                        }
                    }
                    _ => None,
                }
            }
        };
        let value = made.map_or(Value::Unknown, Value::View);
        self.names.insert(
            path,
            Slot {
                ty: Ty::View,
                value: value.clone(),
            },
        );
        Some(vec![value])
    }

    /// `dimension`: what a reference names, as a view shows it. The reference
    /// is resolved on the solid as any is; once the kernel has drawn the view
    /// it is resolved again, in the view, and a dimension that is Ambiguous or
    /// Lost there, or that its kind cannot be drawn on, is refused.
    pub(crate) fn dimension(
        &mut self,
        e: &Entry,
        args: &[Slot],
        named: &[Named],
        label: Option<String>,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let path = self.drawing_label(e, label, loc)?;
        if self.mode == Mode::Infer || args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![]);
        }
        let (reference, shown) = (args.first()?, args.get(1)?);
        let (Some(reference), Some(view)) = (
            reference.value.faces().or_else(|| reference.value.edges()),
            shown.value.view(),
        ) else {
            return Some(vec![]);
        };
        if let Some(why) = self.board.ref_refusal(reference) {
            self.problem(
                ProblemKind::ReferenceRefused {
                    word: e.name.clone(),
                    reference: self.board.describe_ref(reference),
                    why,
                    detail: self.board.describe_resolution(reference),
                },
                loc,
            );
            return None;
        }
        let kind = named_name(named, "kind").and_then(DimensionKind::parse)?;
        let side = named_name(named, "on").and_then(DimensionSide::parse);
        // a side is an end of the lines a dimension across or up is drawn between
        if let Some(side) = side
            && !side.suits(kind)
        {
            self.problem(
                ProblemKind::Unmeasurable {
                    dimension: path,
                    kind: kind.name(),
                    why: Unmeasurable::SideNotAlongTheLines,
                },
                loc,
            );
            return None;
        }
        let measure = Measure::new(kind, side);
        let offset = named_pair(named, "offset");
        let id = match self
            .board
            .add(Dimension::new(path, view, measure, offset, reference))
        {
            Ok(id) => id,
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        };
        self.resolve_dimension(id, loc);
        Some(vec![])
    }

    /// `export`: the sheet written out, as what and where. The file's name
    /// says what it is, as the format does.
    pub(crate) fn export(
        &mut self,
        args: &[Slot],
        named: &[Named],
        loc: Loc,
    ) -> Option<Vec<Value>> {
        if self.mode == Mode::Infer || args.iter().any(|a| a.value.is_poison()) {
            return Some(vec![]);
        }
        let what = args.first()?;
        let of = match (what.value.sheet(), what.value.solid()) {
            (Some(sheet), _) => Exported::Sheet(sheet),
            (None, Some(solid)) => Exported::Solid(solid),
            (None, None) => return Some(vec![]),
        };
        let (Some(format), Some(path)) = (
            named_name(named, "as").and_then(ExportFormat::parse),
            named_name(named, "to"),
        ) else {
            return Some(vec![]);
        };
        if path_refusal(path).is_some() {
            return None;
        }
        // a sheet is a drawing, a solid a model: each written as its kind is
        if format.of_a_solid() != matches!(of, Exported::Solid(_)) {
            self.problem(
                ProblemKind::ExportPath {
                    path: path.to_owned(),
                    why: format!(
                        "a sheet is written as dxf, svg or pdf, a solid as step, stl or fcstd, and this is a {} written as {}",
                        if matches!(of, Exported::Solid(_)) { "solid" } else { "sheet" },
                        format.name()
                    ),
                },
                loc,
            );
            return None;
        }
        // named for its format, as the format is spelt in any case (`.FCStd`)
        if !path
            .to_lowercase()
            .ends_with(&format!(".{}", format.name()))
        {
            self.problem(
                ProblemKind::ExportPath {
                    path: path.to_owned(),
                    why: format!(
                        "a file written as {} is named `.{}`",
                        format.name(),
                        format.name()
                    ),
                },
                loc,
            );
            return None;
        }
        if let Err(err) = self.board.add(Export::new(of, format, path)) {
            self.board_problem(err, loc);
            return None;
        }
        Some(vec![])
    }

    /// Resolve a dimension in its view, once the kernel has drawn the view and
    /// the reference has resolved on the solid.
    pub(crate) fn resolve_dimension(&mut self, id: DimensionId, loc: Loc) {
        let Some(d) = self.board.get(id).cloned() else {
            return;
        };
        // a dimension on what waits on a value waits on it too (Law 12): it is
        // listed under the query, and drawn with `?` where the board knows
        if let Some(Resolution::Pending(q)) = self.board.resolution(d.reference()).cloned() {
            let stub = self.stub(&d, &q);
            let done = self
                .board
                .set_resolution(id, Resolution::Pending(q))
                .and_then(|()| {
                    stub.map_or(Ok(()), |at| {
                        self.board.record_fact(id, DimensionFact::Stub(at))
                    })
                });
            if let Err(err) = done {
                self.board_problem(err, loc);
            }
            return;
        }
        let Some(oracle) = self.oracle else {
            return;
        };
        let Some(view) = self.board.get(d.annotates()).cloned() else {
            return;
        };
        let Some(geometry) = oracle.views.get(view.name()) else {
            return;
        };
        if let Err(err) = self.board.record_fact(d.annotates(), geometry.clone()) {
            self.board_problem(err, loc);
            return;
        }
        let Some(Resolution::Resolved(set)) = self.board.resolution(d.reference()) else {
            return;
        };
        let Some(shape) = self
            .board
            .label(set.base())
            .and_then(|l| oracle.topology.shape(l))
        else {
            return;
        };
        let resolution = match resolve_in_view(&view, geometry, d.measure(), set, shape) {
            Ok(r) => r,
            Err(why) => {
                self.problem(
                    ProblemKind::Unmeasurable {
                        dimension: d.name().to_owned(),
                        kind: d.kind().name(),
                        why,
                    },
                    loc,
                );
                return;
            }
        };
        let detail = match &resolution {
            Resolution::Resolved(_) | Resolution::Pending(_) => None,
            Resolution::Ambiguous(c) => Some(format!(
                "it can be read {} ways in view `{}`: several of the view's edges, or several of the solid's at one depth, lie where it projects",
                c.as_slice().len(),
                view.name()
            )),
            Resolution::Lost(_) => Some(format!(
                "it is lost in view `{}`: it projects onto no edge the view draws (hidden, or seen end-on)",
                view.name()
            )),
        };
        if let Err(err) = self.board.set_resolution(id, resolution) {
            self.board_problem(err, loc);
            return;
        }
        if let Some(detail) = detail {
            self.problem(
                ProblemKind::DimensionNotInView {
                    dimension: d.name().to_owned(),
                    reference: self.board.describe_ref(d.reference()),
                    detail,
                },
                loc,
            );
        }
    }

    /// Where a dimension waiting on `q` is drawn in its view, once the
    /// kernel has drawn the view: on the axis of the circle whose diameter is
    /// the value waited on, from where the solid as built begins along it to
    /// where it ends, in the view's coordinates. None where the board does not
    /// know the axis, or the view sees it end-on (both points one place).
    pub(crate) fn stub(
        &mut self,
        d: &cad_board::api::Dimension,
        q: &Query,
    ) -> Option<[[f64; 2]; 2]> {
        let oracle = self.oracle?;
        let view = self.board.get(d.annotates())?.clone();
        let geometry = oracle.views.get(view.name())?;
        self.board
            .record_fact(d.annotates(), geometry.clone())
            .ok()?;
        let &(_, point, axis) = self.hole_axes.iter().find(|(n, _, _)| *n == q.node)?;
        // the solid as built so far: the last shape the kernel reported
        let shape = self
            .board
            .names()
            .into_iter()
            .rev()
            .find_map(|l| oracle.topology.shape(l))?;
        let dot = |a: Vec3, b: Vec3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let sub = |a: Vec3, b: Vec3| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let ts = shape
            .vertices
            .iter()
            .map(|v| dot(sub(v.point, point), axis));
        let (t0, t1) = ts.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), t| {
            (lo.min(t), hi.max(t))
        });
        if t0 > t1 {
            return None;
        }
        let (x, y, c) = (view.x_direction(), view.y_direction(), geometry.centre());
        let at = |t: f64| {
            let on_axis = [
                point[0] + axis[0] * t,
                point[1] + axis[1] * t,
                point[2] + axis[2] * t,
            ];
            [dot(sub(on_axis, c), x), dot(sub(on_axis, c), y)]
        };
        let (a, b) = (at(t0), at(t1));
        let tol = 1e-7 / view.scale();
        ((a[0] - b[0]).abs() > tol || (a[1] - b[1]).abs() > tol).then_some([a, b])
    }
}
