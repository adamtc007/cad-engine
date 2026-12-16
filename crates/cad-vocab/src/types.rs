//! Shared types: source locations, stack types, signatures, unit literals.

#[cfg(any(test, feature = "test-fixtures"))]
use dsl_diagnostics::Span;

/// A source range, 1-based line and column, end column exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loc {
    pub line: u32,
    pub col: u32,
    pub end_line: u32,
    pub end_col: u32,
}

impl Loc {
    /// From the start of `self` to the end of `last`.
    pub(crate) fn through(self, last: Loc) -> Loc {
        Loc {
            line: self.line,
            col: self.col,
            end_line: last.end_line,
            end_col: last.end_col,
        }
    }

    #[cfg(any(test, feature = "test-fixtures"))]
    pub(crate) fn span(self, file: &str) -> Span {
        Span {
            file: file.to_owned(),
            start_line: self.line,
            start_col: self.col,
            end_line: self.end_line,
            end_col: self.end_col,
        }
    }
}

/// The types of values on the stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Ty {
    Length,
    Angle,
    /// A length written `Ø10 mm`: a circle is sized by diameter, never by a bare length.
    Diameter,
    /// A point in the sketch plane, as `origin` and `at` give it.
    Point2,
    Terminator,
    /// A plane to sketch on, as `xy` pushes it.
    Plane,
    Sketch,
    Solid,
    /// A set of faces, named by what they are for, not by a kernel index.
    Faces,
    /// A set of edges, likewise.
    Edges,
    /// A whole number of copies, written `2 off`.
    Count,
    /// A direction or an axis, written as the word `x`, `y` or `z`: only as a named value.
    Axis,
    /// Where a face's frame has its origin: `centre`, or a corner (`lower-left`,
    /// `lower-right`, `upper-left`, `upper-right`): only as a named value.
    Corner,
    /// What an interface is for (`journal`, `bore`, `shoulder`, `bolt-circle`,
    /// `bolt-pattern`, `face`, `axis`): only as a named value.
    InterfaceKind,
    /// An ISO 286 tolerance class from the table (`H7`, `g6`): only as a named value.
    Fit,
    /// A length or a diameter: only as a named value.
    Size,
    /// A mating site a part exposes, as `expose` makes it.
    Interface,
    /// A part: made in a file of its own, as `part` brings it (its recorded
    /// facts and interfaces, never its history), or a placeholder, as `tbd`
    /// makes it (interfaces and nothing else).
    Part,
    /// A drawing sheet, as `sheet` makes it.
    Sheet,
    /// A view of a solid on a sheet, as `view` makes it.
    View,
    /// A projection group, several views of one solid, as `views` makes it.
    Views,
    /// A drawing scale, written `1:2` (drawn size to true size).
    Scale,
    /// A place on a sheet, x then y in mm from its lower left: only as a named value.
    Position,
    /// Which way a view looks (`front`, `top`, `right`): only as a named value.
    Projection,
    /// Several of those, the first the anchor of a group (`front top right`):
    /// only as a named value.
    Projections,
    /// A sheet size (`A4`): only as a named value.
    SheetSize,
    /// What a dimension measures (`distance`, `distance-x`, `distance-y`,
    /// `diameter`, `radius`, `angle`, `thread`): only as a named value.
    DimensionKind,
    /// Which side of its base view a section is seen from (`left`, `right`,
    /// `above`, `below`): only as a named value.
    SectionSide,
    /// Which side of the view a dimension between two lines is drawn on
    /// (`below`, `above`, `left`, `right`): only as a named value.
    DimensionSide,
    /// What a sheet is written out as (`dxf`, `svg`, `pdf`), or a solid (`step`,
    /// `stl`, `fcstd`): only as a named value.
    ExportFormat,
    /// A file, relative to the build's output directory and inside it: only
    /// as a named value.
    Path,
    /// A line of text in quotes (`"Spindle housing"`): only as a named value.
    Text,
    /// The space a `tbd` part takes: a diameter and a length (a cylinder on
    /// its z axis) or three lengths (a box): only as a named value.
    Envelope,
    /// An instance of a part on the assembly, as `instance` makes it.
    Instance,
    /// A point in the assembly's frame, x y z in mm: only as a named value.
    Point3,
    /// A turn about x, y or z by an angle (`z 90 deg`): only as a named value.
    Rotation,
    /// The assembly the file makes, its instances where they are placed, as
    /// `assembly` gives it: what an assembly drawing projects.
    Assembly,
    /// A balloon's item in the bill of materials: `auto` (the bill's), or a
    /// count (`2 off`) the bill must agree with: only as a named value.
    Item,
    /// An element of the sketch being drawn, by the name `:as` gave it
    /// (`lobe`): what a repeat in the sketch takes (T4.2).
    Element,
    /// One or more points in the sketch plane, each two lengths, no two the
    /// same (`:centres 20 mm 12 mm 200 mm 12 mm`): only as a definition's
    /// named value, where the word that takes it is said once per point,
    /// each use labelled `name.1` … `name.n` (cad-core-005 ruling 1).
    Points,
    /// A thread's designation, ISO metric `M16x2` or trapezoidal `Tr16x4`
    /// (T6.3): only as a named value.
    Thread,
    /// The range a freedom travels, from and to, two values of one unit:
    /// lengths along a slide, angles about a turn (`:travel 300 mm 900 mm`,
    /// M4): only as a named value.
    Travel,
    /// A material's density, `7850 kg/m3` (T7.3): a part's nominal.
    Density,
    /// What a brief's `define` names: the product (T8.10), or the domain in
    /// its place (cad-core-079), or a node of its
    /// tree, an assembly, a part, an alternative or a state (T8.8,
    /// cad-core-047), or an interface of a part (cad-core-070): only as a
    /// named value.
    NounKind,
    /// A side of a part, as a brief names it, `part.side` (`hull-body.lee-side`,
    /// T8.10): only as a named value.
    Side,
    /// A state the design draws, a variant's name (`folded`, T8.10): only as a
    /// named value.
    State,
    /// A node of a brief's tree, an assembly or a part, by its full path from
    /// the product (`proa.main-hull`, T8.8): only as a named value.
    Node,
    /// The movement a brief's connection allows (`turn`, `slide`,
    /// `turn-and-slide`, T8.8): only as a named value.
    Movement,
    /// A face of a box in a brief, where a connection lands (`top`, `bottom`,
    /// `front`, `back`, `left`, `right`; T8.8, cad-core-048): only as a
    /// named value.
    Face,
    /// A connection's name in a brief, one name, its path the product then
    /// the name (`ama-clamp`, T8.8, cad-core-048): only as a named value.
    Connection,
    /// A named value written with no value after it, said or not (`:released`;
    /// T8.8, cad-core-049): only as a named value.
    Flag,
    /// A side of a box in a brief, as its envelope gives them (`length` along
    /// x, `width` across y, `height` up z; T8.8, cad-core-049): only as a
    /// named value.
    Extent,
    /// The design's instances or mates a brief's path is realised by
    /// (`realise … :by hull-1`, cad-core-058): as many names as follow on
    /// the line; only as a named value.
    Names,
    /// What a brief's requirement needs before the engine can judge it
    /// (`require … :needs loads`, `trials`; cad-core-066, rulings on
    /// cad-core-065): only as a named value.
    Referee,
    /// A figure that is a length or an angle, as its subject is (`5800 mm`,
    /// `30 deg`): a limit's bound, a freedom's setting (`require … :at`;
    /// cad-core-100): only as a named value.
    Figure,
    /// How many freedoms a brief's joint leaves, 0 to 6, or `?` where not
    /// decided (`connect … :freedoms 1`, cad-core-100): only as a named
    /// value.
    Freedoms,
}

impl Ty {
    pub(crate) const ALL: [Ty; 56] = [
        Ty::Length,
        Ty::Angle,
        Ty::Diameter,
        Ty::Point2,
        Ty::Terminator,
        Ty::Plane,
        Ty::Sketch,
        Ty::Solid,
        Ty::Faces,
        Ty::Edges,
        Ty::Count,
        Ty::Axis,
        Ty::Corner,
        Ty::InterfaceKind,
        Ty::Fit,
        Ty::Size,
        Ty::Interface,
        Ty::Part,
        Ty::Sheet,
        Ty::View,
        Ty::Views,
        Ty::Scale,
        Ty::Position,
        Ty::Projection,
        Ty::Projections,
        Ty::SheetSize,
        Ty::DimensionKind,
        Ty::DimensionSide,
        Ty::SectionSide,
        Ty::ExportFormat,
        Ty::Path,
        Ty::Text,
        Ty::Envelope,
        Ty::Instance,
        Ty::Point3,
        Ty::Rotation,
        Ty::Assembly,
        Ty::Item,
        Ty::Element,
        Ty::Points,
        Ty::Thread,
        Ty::Travel,
        Ty::Density,
        Ty::NounKind,
        Ty::Side,
        Ty::State,
        Ty::Node,
        Ty::Movement,
        Ty::Face,
        Ty::Connection,
        Ty::Flag,
        Ty::Extent,
        Ty::Names,
        Ty::Referee,
        Ty::Figure,
        Ty::Freedoms,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Ty::Length => "length",
            Ty::Angle => "angle",
            Ty::Diameter => "diameter",
            Ty::Point2 => "point2",
            Ty::Terminator => "terminator",
            Ty::Plane => "plane",
            Ty::Sketch => "sketch",
            Ty::Solid => "solid",
            Ty::Faces => "faces",
            Ty::Edges => "edges",
            Ty::Count => "count",
            Ty::Axis => "axis",
            Ty::Corner => "corner",
            Ty::InterfaceKind => "interface-kind",
            Ty::Fit => "fit",
            Ty::Size => "size",
            Ty::Interface => "interface",
            Ty::Part => "part",
            Ty::Sheet => "sheet",
            Ty::View => "view",
            Ty::Views => "views",
            Ty::Scale => "scale",
            Ty::Position => "position",
            Ty::Projection => "projection",
            Ty::Projections => "projections",
            Ty::SheetSize => "sheet-size",
            Ty::DimensionKind => "dimension-kind",
            Ty::DimensionSide => "dimension-side",
            Ty::SectionSide => "section-side",
            Ty::ExportFormat => "export-format",
            Ty::Path => "path",
            Ty::Text => "text",
            Ty::Envelope => "envelope",
            Ty::Instance => "instance",
            Ty::Point3 => "point3",
            Ty::Rotation => "rotation",
            Ty::Assembly => "assembly",
            Ty::Item => "item",
            Ty::Element => "element",
            Ty::Points => "[point2…]",
            Ty::Thread => "thread",
            Ty::Travel => "travel",
            Ty::Density => "density",
            Ty::NounKind => "noun-kind",
            Ty::Side => "side",
            Ty::State => "state",
            Ty::Node => "node",
            Ty::Movement => "movement",
            Ty::Face => "face",
            Ty::Connection => "connection",
            Ty::Flag => "flag",
            Ty::Extent => "extent",
            Ty::Names => "names",
            Ty::Referee => "referee",
            Ty::Figure => "figure",
            Ty::Freedoms => "freedoms",
        }
    }

    /// Whether a literal of type `found` may be given where this is declared.
    pub(crate) fn takes(self, found: Ty) -> bool {
        found == self
            || (self == Ty::Size && matches!(found, Ty::Length | Ty::Diameter))
            || (self == Ty::Item && found == Ty::Count)
    }

    /// The words a named value of this type is written as, if it is written as a word.
    pub(crate) fn names(self) -> Option<&'static [&'static str]> {
        match self {
            Ty::Axis => Some(&["x", "y", "z"]),
            Ty::Corner => Some(&[
                "centre",
                "lower-left",
                "lower-right",
                "upper-left",
                "upper-right",
            ]),
            Ty::InterfaceKind => Some(&[
                "journal",
                "bore",
                "shoulder",
                "bolt-circle",
                "bolt-pattern",
                "face",
                "axis",
                "taper",
                "gear",
                "dog",
            ]),
            Ty::Fit => Some(&cad_board::api::assembly::FIT_CLASSES),
            Ty::Projection | Ty::Projections => Some(&["front", "top", "right"]),
            Ty::SheetSize => Some(&["A4", "A3"]),
            Ty::DimensionKind => Some(&[
                "distance",
                "distance-x",
                "distance-y",
                "diameter",
                "radius",
                "angle",
                "thread",
            ]),
            Ty::DimensionSide => Some(&["below", "above", "left", "right"]),
            Ty::SectionSide => Some(&["left", "right", "above", "below"]),
            Ty::ExportFormat => Some(&["dxf", "svg", "pdf", "step", "stl", "fcstd", "native"]),
            Ty::Item => Some(&["auto"]),
            Ty::NounKind => Some(&[
                "product",
                "domain",
                "module",
                "assembly",
                "part",
                "alternative",
                "state",
                "interface",
                "freedom",
            ]),
            Ty::Movement => Some(&["turn", "slide", "turn-and-slide"]),
            Ty::Face => Some(&["top", "bottom", "front", "back", "left", "right"]),
            Ty::Extent => Some(&["length", "width", "height"]),
            Ty::Referee => Some(&["loads", "trials"]),
            Ty::Length
            | Ty::Angle
            | Ty::Diameter
            | Ty::Point2
            | Ty::Terminator
            | Ty::Plane
            | Ty::Sketch
            | Ty::Solid
            | Ty::Faces
            | Ty::Edges
            | Ty::Count
            | Ty::Size
            | Ty::Interface
            | Ty::Part
            | Ty::Sheet
            | Ty::View
            | Ty::Views
            | Ty::Scale
            | Ty::Position
            | Ty::Path
            | Ty::Text
            | Ty::Envelope
            | Ty::Instance
            | Ty::Point3
            | Ty::Rotation
            | Ty::Assembly
            | Ty::Element
            | Ty::Points
            | Ty::Thread
            | Ty::Travel
            | Ty::Density
            | Ty::Side
            | Ty::State
            | Ty::Node
            | Ty::Connection
            | Ty::Names
            | Ty::Figure
            | Ty::Freedoms
            | Ty::Flag => None,
        }
    }

    pub(crate) fn parse(name: &str) -> Option<Ty> {
        Ty::ALL.iter().copied().find(|t| t.name() == name)
    }
}

/// One input, output or named value of a word: a label for the reader and a type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Param {
    pub(crate) label: String,
    pub(crate) ty: Ty,
}

impl Param {
    pub(crate) fn typed(ty: Ty) -> Param {
        Param {
            label: ty.name().to_owned(),
            ty,
        }
    }
}

/// A word's declared effect: inputs bottom to top, outputs, and named values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Signature {
    pub(crate) inputs: Vec<Param>,
    pub(crate) outputs: Vec<Param>,
    pub(crate) named: Vec<Param>,
}

impl Signature {
    pub(crate) fn of_types(inputs: &[Ty], outputs: &[Ty]) -> Signature {
        Signature {
            inputs: inputs.iter().copied().map(Param::typed).collect(),
            outputs: outputs.iter().copied().map(Param::typed).collect(),
            named: Vec::new(),
        }
    }

    #[cfg(test)]
    pub(crate) fn input_types(&self) -> Vec<Ty> {
        self.inputs.iter().map(|p| p.ty).collect()
    }

    #[cfg(test)]
    pub(crate) fn output_types(&self) -> Vec<Ty> {
        self.outputs.iter().map(|p| p.ty).collect()
    }

    /// `( point2 w h -- )`, as the reader writes it.
    pub(crate) fn render(&self) -> String {
        render_effect(
            self.inputs.iter().map(|p| p.label.as_str()),
            self.outputs.iter().map(|p| p.label.as_str()),
        )
    }

    /// `( faces :centre point2 :dia diameter -- solid )`: as `render`, with
    /// the named values after the inputs, as a definition writes them.
    pub(crate) fn render_named(&self) -> String {
        let inputs: Vec<String> = self
            .inputs
            .iter()
            .map(|p| p.label.clone())
            .chain(
                self.named
                    .iter()
                    .flat_map(|p| [format!(":{}", p.label), p.ty.name().to_owned()]),
            )
            .collect();
        render_effect(
            inputs.iter().map(String::as_str),
            self.outputs.iter().map(|p| p.label.as_str()),
        )
    }

    /// Whether a stack comment describes this signature: the same arity, and
    /// each item names the parameter by its label or by its type.
    pub(crate) fn matches_comment(&self, inputs: &[String], outputs: &[String]) -> bool {
        let side = |params: &[Param], items: &[String]| {
            params.len() == items.len()
                && params
                    .iter()
                    .zip(items)
                    .all(|(p, item)| *item == p.label || *item == p.ty.name())
        };
        side(&self.inputs, inputs) && side(&self.outputs, outputs)
    }
}

pub(crate) fn render_effect<'a>(
    inputs: impl Iterator<Item = &'a str>,
    outputs: impl Iterator<Item = &'a str>,
) -> String {
    let join = |it: Box<dyn Iterator<Item = &str>>| it.collect::<Vec<_>>().join(" ");
    let (i, o) = (join(Box::new(inputs)), join(Box::new(outputs)));
    match (i.is_empty(), o.is_empty()) {
        (true, true) => "( -- )".to_owned(),
        (true, false) => format!("( -- {o} )"),
        (false, true) => format!("( {i} -- )"),
        (false, false) => format!("( {i} -- {o} )"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    Mm,
    Deg,
    /// A count of copies, in the drawing office's "2 off".
    Off,
    /// A drawing scale, `1:2`: the ratio is its own unit.
    Ratio,
    /// A density in kilograms to the cubic metre, `7850 kg/m3`.
    Density,
}

impl Unit {
    pub(crate) fn parse(word: &str) -> Option<Unit> {
        match word {
            "mm" => Some(Unit::Mm),
            "deg" => Some(Unit::Deg),
            "off" => Some(Unit::Off),
            "kg/m3" => Some(Unit::Density),
            _ => None,
        }
    }
}

/// A number carrying its unit (`10 mm`, `5 deg`, `Ø10 mm`), or a typed
/// unknown of its unit (`? mm`, `Ø? mm`, Law 12): the value is then `None`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Literal {
    pub(crate) value: Option<f64>,
    pub(crate) unit: Unit,
    pub(crate) diameter: bool,
}

impl Literal {
    pub(crate) fn ty(self) -> Ty {
        match (self.unit, self.diameter) {
            (Unit::Mm, false) => Ty::Length,
            (Unit::Mm, true) => Ty::Diameter,
            (Unit::Deg, true | false) => Ty::Angle,
            (Unit::Off, true | false) => Ty::Count,
            (Unit::Ratio, true | false) => Ty::Scale,
            (Unit::Density, true | false) => Ty::Density,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plane {
    Xy,
}

/// How far a pocket goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Terminator {
    /// All the way through the solid.
    Through,
    /// To a depth, in mm, from the sketch plane into the solid.
    Depth(f64),
}

/// A count read from source (`2 off`): a whole number of at least one that a
/// u32 holds, refused at parse, never cast later (AGENTS rule 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Count(u32);

impl Count {
    /// `None` unless `n` is whole, at least one, and within a u32.
    pub(crate) fn parse(n: f64) -> Option<Count> {
        if n.fract() != 0.0 || n < 1.0 || n > f64::from(u32::MAX) {
            return None;
        }
        #[expect(
            clippy::as_conversions,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "whole and within 1..=u32::MAX, checked just above"
        )]
        let whole = n as u32;
        Some(Count(whole))
    }

    pub(crate) fn get(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_names_round_trip() {
        for t in Ty::ALL {
            assert_eq!(Ty::parse(t.name()), Some(t));
        }
        assert_eq!(Ty::parse("solidd"), None);
    }

    #[test]
    fn signature_renders_as_the_reader_writes_it() {
        assert_eq!(Signature::default().render(), "( -- )");
        assert_eq!(
            Signature::of_types(&[Ty::Sketch, Ty::Length], &[Ty::Solid]).render(),
            "( sketch length -- solid )"
        );
        assert_eq!(
            Signature::of_types(&[], &[Ty::Sketch]).render(),
            "( -- sketch )"
        );
    }

    #[test]
    fn comment_matches_by_label_or_type_and_arity() {
        let sig = Signature {
            inputs: vec![
                Param {
                    label: "w".into(),
                    ty: Ty::Length,
                },
                Param {
                    label: "corner".into(),
                    ty: Ty::Point2,
                },
            ],
            outputs: vec![],
            named: vec![],
        };
        let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
        assert!(sig.matches_comment(&s(&["w", "corner"]), &[]));
        assert!(sig.matches_comment(&s(&["length", "point2"]), &[]));
        assert!(!sig.matches_comment(&s(&["w"]), &[]));
        assert!(!sig.matches_comment(&s(&["w", "length"]), &[]));
        assert!(!sig.matches_comment(&s(&["w", "corner"]), &s(&["solid"])));
    }

    #[test]
    fn literal_types() {
        let l = |unit, diameter| Literal {
            value: Some(1.0),
            unit,
            diameter,
        };
        assert_eq!(l(Unit::Mm, false).ty(), Ty::Length);
        assert_eq!(l(Unit::Mm, true).ty(), Ty::Diameter);
        assert_eq!(l(Unit::Deg, false).ty(), Ty::Angle);
    }
}
