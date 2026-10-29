//! The drawing pack (layer 9): `sheet`, `view`, `views`, `section-view`,
//! `dimension` and `export` (`drawing.dsl`), and what each does: sheets, the
//! views that project solids onto them and the dimensions that annotate them.

use cad_board::api::core::Ops;
use cad_board::api::{
    assembly::{BomId, InstanceId, InterfaceGeometry},
    board::BoardError,
    drawing::{
        Balloon, BalloonFact, BomTable, Dimension, DimensionFact, DimensionId, DimensionKind,
        DimensionSide, Export, ExportFormat, Exported, Mark, MarkId, MarkKind, Measure, Projection,
        Sheet, SheetSize, TitleBlock, Unmeasurable, View, resolve_between, resolve_callout,
        resolve_in_view,
    },
    select::{Datum, Query, Resolution},
    shape::Vec3,
};

use crate::lexicon::{Entry, Op, Select};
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
                    page: named_text(named, "page"),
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
                let what = &args.first()?.value;
                let solid = what.solid();
                let assembly = matches!(what, Value::Assembly);
                let sheet = args.get(1)?.value.sheet();
                let from = named_name(named, "from").and_then(Projection::parse);
                let scale = named_num(named, "scale");
                let at = named_pair(named, "at");
                match (
                    solid.map(Some).or(assembly.then_some(None)),
                    sheet,
                    from,
                    scale,
                    at,
                ) {
                    (Some(solid), Some(sheet), Some(from), Some(scale), Some((x, y))) => {
                        let view = match solid {
                            Some(solid) => {
                                View::new(path.clone(), sheet, solid, from, scale, [x, y])
                            }
                            None => View::of_assembly(path.clone(), sheet, from, scale, [x, y]),
                        };
                        match self.board.add(view) {
                            Ok(id) => {
                                self.sheet_views.push((id, loc));
                                Some(id)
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
                let what = &args.first()?.value;
                let solid = what
                    .solid()
                    .map(Some)
                    .or(matches!(what, Value::Assembly).then_some(None));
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
                        let made = match solid {
                            Some(solid) => self.board.add_view_group(
                                path.clone(),
                                sheet,
                                solid,
                                &from,
                                scale,
                                [x, y],
                            ),
                            None => self.board.add_assembly_view_group(
                                path.clone(),
                                sheet,
                                &from,
                                scale,
                                [x, y],
                            ),
                        };
                        match made {
                            Ok(id) => {
                                let items = self
                                    .board
                                    .get(id)
                                    .map(|g| g.items().to_vec())
                                    .unwrap_or_default();
                                self.sheet_views.extend(items.into_iter().map(|v| (v, loc)));
                                Some(id)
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
            Select::Facing(cad_board::api::select::Side::Front) => Projection::Front,
            Select::TopOf => Projection::Top,
            Select::Facing(cad_board::api::select::Side::Right) => Projection::Right,
            Select::BottomOf
            | Select::SidesOf
            | Select::EdgesOf
            | Select::Filter(_)
            | Select::Around
            | Select::Facing(
                cad_board::api::select::Side::Back | cad_board::api::select::Side::Left,
            )
            | Select::WallsOf
            | Select::Swept(_)
            | Select::RidgesOf
            | Select::Between
            | Select::Union
            | Select::Kind(_)
            | Select::OfDiameter
            | Select::Nearest
            | Select::Extreme(_)
            | Select::Nth
            | Select::DressedBy
            | Select::FloorOf => return Value::Poison,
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
            Mode::Check => 'made: {
                let base = args.first()?.value.view();
                let through_name = named_name(named, "through");
                let through = through_name.and_then(|n| self.datum_plane(n));
                // or a datum plane from an instance's interface, in a view of
                // the assembly (cad-core-007 ruling 3): `:through shell-1
                // interface bearing`, read as `shell-1.bearing`
                let interface = through_name
                    .filter(|_| through.is_none())
                    .and_then(|n| n.split_once('.'))
                    .and_then(|(instance, name)| {
                        let id =
                            self.board.iter::<InstanceId>().into_iter().find(|i| {
                                self.board.get(*i).is_some_and(|x| x.name() == instance)
                            })?;
                        Some((id, name.to_owned()))
                    });
                let side =
                    named_name(named, "from").and_then(cad_board::api::drawing::SectionSide::parse);
                let scale = named_num(named, "scale");
                let at = named_pair(named, "at");
                let (Some(base), Some(side), Some(scale), Some((x, y))) = (base, side, scale, at)
                else {
                    break 'made None;
                };
                let placed = match (through, &interface) {
                    (Some(plane), _) => match self.board.resolution(plane) {
                        Some(Resolution::Resolved(f)) => Some((f.origin(), f.n())),
                        Some(Resolution::Ambiguous(_) | Resolution::Lost(_)) => {
                            let detail = self.board.get(plane).and_then(Datum::from).map_or_else(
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
                    },
                    // placed once the mates have placed the instance
                    (None, Some(_)) => None,
                    (None, None) => break 'made None,
                };
                match self
                    .board
                    .add_section_view(path.clone(), base, placed, side, scale, [x, y])
                {
                    Ok(id) => {
                        self.section_views.push((id, loc));
                        if let Some((instance, interface)) = interface {
                            self.sections_through.push(SectionThrough {
                                section: id,
                                base,
                                side,
                                instance,
                                interface,
                                loc,
                            });
                        }
                        Some(id)
                    }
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

    /// Each section cut on an instance's interface, its plane placed now the
    /// mates have placed the instance (cad-core-007 ruling 3); one whose
    /// interface gives no plane is refused, and one whose part is not built
    /// yet stays unplaced, drawn once it is.
    pub(crate) fn place_sections(&mut self) {
        if self.mode != Mode::Check {
            return;
        }
        for s in std::mem::take(&mut self.sections_through) {
            let built = self
                .board
                .part_of(s.instance)
                .and_then(|p| self.board.get(p))
                .is_some_and(|p| {
                    matches!(
                        p.source(),
                        cad_board::api::assembly::PartSource::Made { facts: Some(_), .. }
                    )
                });
            if !built {
                continue;
            }
            let name = self
                .board
                .get(s.section)
                .map(|v| v.name().to_owned())
                .unwrap_or_default();
            let placed = self
                .interface_plane(s.base, s.side, s.instance, &s.interface)
                .and_then(|(origin, normal)| {
                    self.board
                        .place_section(s.section, origin, normal)
                        .map_err(|_| {
                            format!(
                                "seen from the {} of its view it is not seen square on: the interface's plane does not run the way it looks",
                                s.side.name()
                            )
                        })
                });
            if let Err(detail) = placed {
                self.problem(
                    ProblemKind::SectionPlane {
                        section: name,
                        detail,
                    },
                    s.loc,
                );
            }
        }
    }

    /// The plane a section of a view of the assembly is cut on, from an
    /// instance's interface where the mates have placed it (cad-core-007
    /// ruling 3): a bore's or a journal's, the plane through its axis square
    /// to the way the section looks; a face's, its own plane. Why not, in
    /// words, where it has none.
    fn interface_plane(
        &self,
        base: cad_board::api::drawing::ViewId,
        side: cad_board::api::drawing::SectionSide,
        instance: InstanceId,
        name: &str,
    ) -> Result<(Vec3, Vec3), String> {
        let view = self
            .board
            .get(base)
            .ok_or_else(|| "its view is not drawn".to_owned())?;
        let (looks, _) = side.frame(view);
        let who = self.board.get(instance).map_or("?", |i| i.name());
        match self.board.interface_at(instance, name) {
            Some(InterfaceGeometry::Cylinder(c) | InterfaceGeometry::Cone(c)) => {
                let along = c.direction[0] * looks[0]
                    + c.direction[1] * looks[1]
                    + c.direction[2] * looks[2];
                if along.abs() > 1e-9 {
                    return Err(format!(
                        "`{who} interface {name}` is a cylinder whose axis is not square to the way the section looks from the {}: no plane through its axis is seen square on",
                        side.name()
                    ));
                }
                Ok((c.point, looks))
            }
            Some(InterfaceGeometry::Plane(p)) => Ok((p.origin, p.normal)),
            Some(InterfaceGeometry::Holes(_)) => Err(format!(
                "`{who} interface {name}` is a pattern of holes, which gives no one plane"
            )),
            None => Err(format!(
                "`{who} interface {name}` has no geometry yet (a tbd part's, or one its part's build left unresolved, or no such interface)"
            )),
        }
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
        if let [first, second, shown] = args {
            return self.dimension_between(e, [first, second], shown, named, path, loc);
        }
        let (reference, shown) = (args.first()?, args.get(1)?);
        if let Value::Site(i, n) = &reference.value {
            return self.dimension_on_interface(e, (*i, n.clone()), shown, named, path, loc);
        }
        // a part's own interface in its own view: a callout is an assembly
        // view's, on an instance's (cad-core-017 F5: refused, not dropped)
        if matches!(reference.value, Value::Interface(_)) {
            let kind = named_name(named, "kind").and_then(DimensionKind::parse)?;
            self.problem(
                ProblemKind::Unmeasurable {
                    dimension: path,
                    kind: kind.name(),
                    why: Unmeasurable::NoCallout,
                },
                loc,
            );
            return None;
        }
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
        // a part's faces carry no designation: refused here, not at the kernel
        if kind == DimensionKind::Thread {
            self.problem(
                ProblemKind::Unmeasurable {
                    dimension: path,
                    kind: kind.name(),
                    why: Unmeasurable::NoCallout,
                },
                loc,
            );
            return None;
        }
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

    /// `dimension` between an interface of each of two instances, in a view
    /// of the assembly (T3.4): resolved in the view once the mates have
    /// placed the instances and the kernel has drawn the view.
    fn dimension_between(
        &mut self,
        e: &Entry,
        ends: [&Slot; 2],
        shown: &Slot,
        named: &[Named],
        path: String,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let ([Some(a), Some(b)], Some(view)) = (
            ends.map(|s| {
                if let Value::Site(i, n) = &s.value {
                    Some((*i, n.clone()))
                } else {
                    None
                }
            }),
            shown.value.view(),
        ) else {
            return Some(vec![]);
        };
        if !self.of_the_assembly(e, view, loc) {
            return None;
        }
        let kind = named_name(named, "kind").and_then(DimensionKind::parse)?;
        let side = named_name(named, "on").and_then(DimensionSide::parse);
        let measure = Measure::new(kind, side);
        let offset = named_pair(named, "offset");
        match self
            .board
            .add(Dimension::between(path, view, measure, offset, [a, b]))
        {
            Ok(id) => self.assembly_drawn.push((AssemblyDrawn::Between(id), loc)),
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        }
        Some(vec![])
    }

    /// `dimension` on one instance's interface, in a view of the assembly
    /// (T6.6): a thread's callout, the only kind drawn on one interface;
    /// resolved in the view once the mates have placed the instance and the
    /// kernel has drawn the view.
    fn dimension_on_interface(
        &mut self,
        e: &Entry,
        on: (cad_board::api::assembly::InstanceId, String),
        shown: &Slot,
        named: &[Named],
        path: String,
        loc: Loc,
    ) -> Option<Vec<Value>> {
        let view = shown.value.view()?;
        if !self.of_the_assembly(e, view, loc) {
            return None;
        }
        let kind = named_name(named, "kind").and_then(DimensionKind::parse)?;
        let side = named_name(named, "on").and_then(DimensionSide::parse);
        // whether the interface is threaded is a fact of its part's build,
        // known once the view is resolved
        if kind != DimensionKind::Thread {
            self.problem(
                ProblemKind::Unmeasurable {
                    dimension: path,
                    kind: kind.name(),
                    why: Unmeasurable::NoCallout,
                },
                loc,
            );
            return None;
        }
        let measure = Measure::new(kind, side);
        let offset = named_pair(named, "offset");
        match self
            .board
            .add(Dimension::on_interface(path, view, measure, offset, on))
        {
            Ok(id) => self.assembly_drawn.push((AssemblyDrawn::Between(id), loc)),
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        }
        Some(vec![])
    }

    /// Whether a view is of the assembly; a word that draws on one says so
    /// where it is not.
    fn of_the_assembly(
        &mut self,
        e: &Entry,
        view: cad_board::api::drawing::ViewId,
        loc: Loc,
    ) -> bool {
        if self.board.get(view).is_some_and(|v| v.projects().is_none()) {
            return true;
        }
        self.problem(
            ProblemKind::AssemblyDrawing {
                word: e.name.clone(),
                why: "it is drawn in a view of the assembly (`assembly <sheet> views`), and this view is of a part".to_owned(),
            },
            loc,
        );
        false
    }

    /// `balloon`: an instance's item in the bill of materials, in a view of
    /// the assembly (T3.4). `:item auto` is the bill's item; a count is
    /// held to the bill's where there is one. It is placed once the mates
    /// have placed the instance and the kernel has drawn the view.
    pub(crate) fn balloon(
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
        let (Some(instance), Some(view)) =
            (args.first()?.value.instance(), args.get(1)?.value.view())
        else {
            return Some(vec![]);
        };
        if !self.of_the_assembly(e, view, loc) {
            return None;
        }
        let in_bill = self.board.bom_item(instance);
        let refuse = |m: &mut Self, why: String| {
            m.problem(
                ProblemKind::AssemblyDrawing {
                    word: e.name.clone(),
                    why,
                },
                loc,
            );
        };
        let item = match (named_name(named, "item"), named_num(named, "item")) {
            (Some("auto"), _) => match in_bill {
                Some(n) => n,
                None => {
                    refuse(
                        self,
                        "`:item auto` is the instance's item in the bill of materials, and no bill lists it: write `bom` before".to_owned(),
                    );
                    return None;
                }
            },
            (_, Some(n)) => {
                let Some(n) = crate::types::Count::parse(n).map(|c| c.get()) else {
                    refuse(self, "an item is a whole number, one or more".to_owned());
                    return None;
                };
                if let Some(b) = in_bill.filter(|b| *b != n) {
                    refuse(
                        self,
                        format!("the bill of materials lists the instance as item {b}, not {n}"),
                    );
                    return None;
                }
                n
            }
            (Some(_) | None, None) => return None,
        };
        match self.board.add(Balloon::new(path, view, instance, item)) {
            Ok(id) => self.assembly_drawn.push((AssemblyDrawn::Balloon(id), loc)),
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        }
        Some(vec![])
    }

    /// `finish`, `datum-mark` and `note` (T7.5 step 4): a drawing's marks,
    /// each standing where the source places it. A finish says a process
    /// or an ISO 1302 preferred roughness; a datum one capital (not I, O or
    /// Q, ISO 5459), once on a drawing; what either is on is checked where
    /// it is said, a face as a dimension's is and an instance's interface in
    /// a view of the assembly.
    pub(crate) fn mark(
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
        let refuse = |m: &mut Self, why: String| {
            m.problem(
                ProblemKind::Mark {
                    word: e.name.clone(),
                    name: path.clone(),
                    why,
                },
                loc,
            );
        };
        let at = named_pair(named, "at")?;
        // the configurations' table: on a design of alternatives only, its
        // rows the engine's (each configuration's facts, filled at render)
        if e.op == Op::OptionsTable {
            let sheet = args.first()?.value.sheet()?;
            if self.variant.is_none() {
                refuse(
                    self,
                    "a design with no `variant` has no configurations to table".to_owned(),
                );
                return None;
            }
            return self.add_mark(
                Mark::new(path, sheet, None, MarkKind::Options, [at.0, at.1], None),
                loc,
            );
        }
        if e.op == Op::Note {
            let sheet = args.first()?.value.sheet()?;
            let text = named_text(named, "text")?;
            if text.trim().is_empty() {
                refuse(self, "a note says something: its text is empty".to_owned());
                return None;
            }
            return self.add_mark(
                Mark::new(path, sheet, None, MarkKind::Note(text), [at.0, at.1], None),
                loc,
            );
        }
        let (on, shown) = (args.first()?, args.get(1)?);
        let view = shown.value.view()?;
        let sheet = self.board.get(view)?.sheet();
        let on = if let Value::Site(i, n) = &on.value {
            {
                if !self.of_the_assembly(e, view, loc) {
                    return None;
                }
                let instance = self
                    .board
                    .get(*i)
                    .map(|i| i.name().to_owned())
                    .unwrap_or_default();
                format!("{instance}.{n}")
            }
        } else {
            {
                let Some(reference) = on.value.faces() else {
                    refuse(self, "a mark is on faces as a view shows them, or on an instance's interface in a view of the assembly".to_owned());
                    return None;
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
                self.board.describe_ref(reference)
            }
        };
        let kind = if e.op == Op::Finish {
            let surface = named_text(named, "surface")?;
            if let Err(why) = finish_surface(&surface) {
                refuse(self, why);
                return None;
            }
            MarkKind::Finish(surface)
        } else {
            let letter = named_text(named, "letter")?;
            if let Err(why) = datum_letter(&letter) {
                refuse(self, why);
                return None;
            }
            let taken = self.board.iter::<MarkId>().into_iter().any(|m| {
                self.board
                    .get(m)
                    .is_some_and(|m| *m.kind() == MarkKind::Datum(letter.clone()))
            });
            if taken {
                refuse(
                    self,
                    format!(
                        "datum {letter} is marked already: a letter names one datum feature on a drawing (ISO 5459)"
                    ),
                );
                return None;
            }
            MarkKind::Datum(letter)
        };
        self.add_mark(
            Mark::new(path, sheet, Some(view), kind, [at.0, at.1], Some(on)),
            loc,
        )
    }

    fn add_mark(&mut self, mark: Mark, loc: Loc) -> Option<Vec<Value>> {
        match self.board.add(mark) {
            Ok(_) => Some(vec![]),
            Err(err) => {
                self.board_problem(err, loc);
                None
            }
        }
    }

    /// `bom-table`: the bill of materials drawn on the sheet as a table,
    /// its centre where the source places it.
    pub(crate) fn bom_table(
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
        let (Some(sheet), Some((x, y))) = (args.first()?.value.sheet(), named_pair(named, "at"))
        else {
            return Some(vec![]);
        };
        // with none before it, the board refused it (`Word::BomTable`)
        let &bom = self.board.iter::<BomId>().first()?;
        match self.board.add(BomTable::new(path, sheet, bom, [x, y])) {
            Ok(id) => self.sheet_tables.push((id, loc)),
            Err(err) => {
                self.board_problem(err, loc);
                return None;
            }
        }
        Some(vec![])
    }

    /// Once the mates have placed the instances (Law 7), and once the kernel
    /// has drawn the views: each balloon placed on its instance's centroid,
    /// each dimension between two instances' interfaces resolved in its view.
    pub(crate) fn resolve_assembly_drawing(&mut self) {
        if self.mode != Mode::Check {
            return;
        }
        let Some(oracle) = self.oracle else {
            return;
        };
        // the bubbles placed so far, by view, in the view's coordinates
        let mut placed: Vec<(cad_board::api::drawing::ViewId, [f64; 2])> = Vec::new();
        for (drawn, loc) in std::mem::take(&mut self.assembly_drawn) {
            let view = match drawn {
                AssemblyDrawn::Balloon(id) => self.board.get(id).map(Balloon::view),
                AssemblyDrawn::Between(id) => self.board.get(id).map(Dimension::annotates),
            };
            let Some(view) = view else {
                continue;
            };
            let Some(v) = self.board.get(view).cloned() else {
                continue;
            };
            let Some(geometry) = oracle.views.get(v.name()) else {
                continue;
            };
            if let Err(err) = self.board.record_fact(view, geometry.clone()) {
                self.board_problem(err, loc);
                continue;
            }
            match drawn {
                AssemblyDrawn::Balloon(id) => {
                    let Some(b) = self.board.get(id).cloned() else {
                        continue;
                    };
                    let Some((tip, bubble, edge)) =
                        self.board.balloon_place(view, geometry, b.instance())
                    else {
                        let name = self
                            .board
                            .get(b.instance())
                            .map(|i| i.name().to_owned())
                            .unwrap_or_default();
                        self.problem(
                            ProblemKind::AssemblyDrawing {
                                word: "balloon".to_owned(),
                                why: format!("`{name}` is drawn as nothing (a tbd part with no envelope): there is nothing to point at"),
                            },
                            loc,
                        );
                        continue;
                    };
                    // a tip names the edge it is on, never a predicted
                    // centre; a section that cuts the instance draws its edges
                    // (cad-core-006 ruling 3)
                    if edge.is_none() {
                        let name = self
                            .board
                            .get(b.instance())
                            .map(|i| i.name().to_owned())
                            .unwrap_or_default();
                        self.problem(
                            ProblemKind::AssemblyDrawing {
                                word: "balloon".to_owned(),
                                why: format!(
                                    "`{name}` has no visible edge in `{}`: it is inside or behind what the view draws, so its tip has nothing of it to touch (a section that cuts it draws it)",
                                    v.name()
                                ),
                            },
                            loc,
                        );
                        continue;
                    }
                    let bubble = clear_of(
                        bubble,
                        BUBBLE_CLEAR / v.scale(),
                        placed.iter().filter(|(w, _)| *w == view).map(|(_, p)| *p),
                    );
                    placed.push((view, bubble));
                    if let Err(err) = self
                        .board
                        .record_fact(id, BalloonFact::Placed { tip, bubble, edge })
                    {
                        self.board_problem(err, loc);
                    }
                }
                AssemblyDrawn::Between(id) => self.resolve_between_dimension(id, &v, geometry, loc),
            }
        }
    }

    fn resolve_between_dimension(
        &mut self,
        id: DimensionId,
        view: &View,
        geometry: &cad_board::api::drawing::ViewGeometry,
        loc: Loc,
    ) {
        let Some(d) = self.board.get(id).cloned() else {
            return;
        };
        if let Some(on) = d.interface() {
            self.resolve_callout_dimension(&d, id, on, view, geometry, loc);
            return;
        }
        let Some(ends) = d.interfaces() else {
            return;
        };
        let name_of = |m: &Self, (i, n): (cad_board::api::assembly::InstanceId, &str)| {
            format!("{} interface {n}", m.board.get(i).map_or("?", |i| i.name()))
        };
        let described = format!("{} and {}", name_of(self, ends[0]), name_of(self, ends[1]));
        let [a, b] = ends.map(|(i, n)| self.board.interface_at(i, n));
        let (Some(a), Some(b)) = (a, b) else {
            self.problem(
                ProblemKind::AssemblyDrawing {
                    word: "dimension".to_owned(),
                    why: format!("`{}` is between {described}, and one has no geometry yet (a tbd part's, or one its part's build left unresolved)", d.name()),
                },
                loc,
            );
            return;
        };
        let resolution = resolve_between(view, geometry, d.measure(), [&a, &b]);
        self.record_in_view(&d, id, resolution, described, view, loc);
    }

    /// A thread's callout on one instance's interface, resolved in its view.
    fn resolve_callout_dimension(
        &mut self,
        d: &Dimension,
        id: DimensionId,
        (i, n): (cad_board::api::assembly::InstanceId, &str),
        view: &View,
        geometry: &cad_board::api::drawing::ViewGeometry,
        loc: Loc,
    ) {
        let described = format!(
            "{} interface {n}",
            self.board.get(i).map_or("?", |i| i.name())
        );
        let Some(at) = self.board.interface_at(i, n) else {
            self.problem(
                ProblemKind::AssemblyDrawing {
                    word: "dimension".to_owned(),
                    why: format!("`{}` is on {described}, which has no geometry yet (a tbd part's, or one its part's build left unresolved)", d.name()),
                },
                loc,
            );
            return;
        };
        let resolution = match self.board.thread_at(i, n) {
            Some(thread) => resolve_callout(view, geometry, d.side(), &at, thread),
            None => Err(Unmeasurable::NoCallout),
        };
        self.record_in_view(d, id, resolution, described, view, loc);
    }

    /// What a dimension in a view of the assembly resolved to, recorded; a
    /// dimension that cannot be drawn there, or is not drawn once, said so.
    fn record_in_view(
        &mut self,
        d: &Dimension,
        id: DimensionId,
        resolution: Result<Resolution<cad_board::api::drawing::InView>, Unmeasurable>,
        described: String,
        view: &View,
        loc: Loc,
    ) {
        let resolution = match resolution {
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
                "it can be read {} ways in view `{}`: several of the view's {} lie where it is drawn",
                c.as_slice().len(),
                view.name(),
                if d.kind() == DimensionKind::Angle {
                    "edges"
                } else {
                    "vertices"
                }
            )),
            Resolution::Lost(_) => Some(format!(
                "it is lost in view `{}`: the view draws no {} where it is drawn",
                view.name(),
                if d.kind() == DimensionKind::Angle {
                    "edge along one of its faces"
                } else {
                    "vertex"
                }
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
                    reference: described,
                    detail,
                },
                loc,
            );
        }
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

    /// Every view the kernel drew is a fact on the board, asked of by a
    /// dimension or a balloon or not: a drawn view is settled in the outline
    /// (cad-core-006 ruling 5), a section as a sheet's views (T6.6).
    pub(crate) fn record_drawn_views(&mut self) {
        let Some(oracle) = self.oracle else {
            return;
        };
        let views: Vec<_> = self
            .sheet_views
            .iter()
            .chain(&self.section_views)
            .copied()
            .collect();
        for (view, loc) in views {
            let Some(geometry) = self
                .board
                .get(view)
                .and_then(|v| oracle.views.get(v.name()))
            else {
                continue;
            };
            if let Err(err) = self.board.record_fact(view, geometry.clone()) {
                self.board_problem(err, loc);
            }
        }
    }

    /// Resolve a dimension in its view, once the kernel has drawn the view and
    /// the reference has resolved on the solid.
    pub(crate) fn resolve_dimension(&mut self, id: DimensionId, loc: Loc) {
        let Some(d) = self.board.get(id).cloned() else {
            return;
        };
        // one between two instances' interfaces is resolved once the mates
        // have placed them (`resolve_assembly_drawing`)
        let Some(reference) = d.reference() else {
            return;
        };
        // a dimension on what waits on a value waits on it too (Law 12): it is
        // listed under the query, and drawn with `?` where the board knows
        if let Some(Resolution::Pending(q)) = self.board.resolution(reference).cloned() {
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
        let Some(Resolution::Resolved(set)) = self.board.resolution(reference) else {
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
                    reference: self.board.describe_ref(reference),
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
        d: &cad_board::api::drawing::Dimension,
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

/// The processes a finish may name, as the drawing office writes them over
/// the ISO 1302 symbol.
const FINISH_PROCESSES: [&str; 4] = ["ground", "lapped", "honed", "scraped"];

/// The ISO 1302 preferred Ra values, µm (the R10/3 series the symbol takes).
const RA_PREFERRED: [f64; 12] = [
    0.025, 0.05, 0.1, 0.2, 0.4, 0.8, 1.6, 3.2, 6.3, 12.5, 25.0, 50.0,
];

/// A finish's text: a process named, or `Ra <n>` at a preferred value.
fn finish_surface(text: &str) -> Result<(), String> {
    if FINISH_PROCESSES.contains(&text) {
        return Ok(());
    }
    let ra = text
        .strip_prefix("Ra ")
        .and_then(|n| n.trim().parse::<f64>().ok());
    match ra {
        Some(v) if RA_PREFERRED.iter().any(|p| (p - v).abs() < 1e-9) => Ok(()),
        Some(v) => Err(format!(
            "Ra {v} µm is not an ISO 1302 preferred value (0.025, 0.05, 0.1, 0.2, 0.4, 0.8, 1.6, 3.2, 6.3, 12.5, 25, 50)"
        )),
        None => Err(format!(
            "a finish is a process ({}) or a roughness `Ra <n>` in µm, and \"{text}\" is neither",
            FINISH_PROCESSES.join(", ")
        )),
    }
}

/// A datum's letter: one capital, not I, O or Q (ISO 5459).
fn datum_letter(text: &str) -> Result<(), String> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_uppercase() && !matches!(c, 'I' | 'O' | 'Q') => Ok(()),
        _ => Err(format!(
            "a datum's letter is one capital, not I, O or Q (ISO 5459), and \"{text}\" is not"
        )),
    }
}

/// How far apart two bubbles in a view stand on the sheet, at least: a
/// bubble's width and a little (cad-core-029-R5, the balloon crowding).
const BUBBLE_CLEAR: f64 = 15.0;

/// A bubble moved up its view by `clear` until it is `clear` from every one
/// placed before it there (in source order), its tip where it was: balloons
/// on instances that share a place no longer lie on one another.
fn clear_of(
    mut bubble: [f64; 2],
    clear: f64,
    before: impl Iterator<Item = [f64; 2]> + Clone,
) -> [f64; 2] {
    let near = |b: [f64; 2], o: [f64; 2]| {
        let (dx, dy) = (b[0] - o[0], b[1] - o[1]);
        dx.hypot(dy) < clear - 1e-9
    };
    // a bubble before it holds it back two steps at most (it spans two
    // clearances), so twice as many steps as bubbles clear them all
    for _ in 0..=before.clone().count().saturating_mul(2) {
        if !before.clone().any(|o| near(bubble, o)) {
            break;
        }
        bubble[1] += clear;
    }
    bubble
}
