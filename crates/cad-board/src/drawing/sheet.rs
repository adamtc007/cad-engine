//! Layer 9, drawing: the sheets and what is exported from them (split from
//! the drawing, rule 14 clusters).

use std::convert::Infallible;

use crate::board::{Board, BoardError, NodeId};
use crate::delta::native_extension;
use crate::table::{Fact, no_facts};
use cad_document::api::kernel::KernelProfile;

/// A sheet on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SheetId(pub(crate) usize);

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

    pub(crate) fn name(self) -> &'static str {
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
    pub(crate) fn drawing_space(self) -> ([f64; 2], [f64; 2]) {
        let [w, h] = self.paper();
        ([20.0, 10.0], [w - 10.0, h - 10.0])
    }

    /// The title block in the frame's lower right corner: 180 mm wide (ISO
    /// 7200), 48 mm high with the row of material, tolerances and scale the
    /// sheet's template sets above it (read from the A4 and A3 templates).
    pub(crate) fn title_block(self) -> ([f64; 2], [f64; 2]) {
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

/// What a sheet or a solid is written out as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExportFormat {
    Dxf,
    Svg,
    Pdf,
    Step,
    Stl,
    Fcstd,
    /// The kernel's own document, written with the kernel's extension.
    Native,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 7] = [
        ExportFormat::Dxf,
        ExportFormat::Svg,
        ExportFormat::Pdf,
        ExportFormat::Step,
        ExportFormat::Stl,
        ExportFormat::Fcstd,
        ExportFormat::Native,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ExportFormat::Dxf => "dxf",
            ExportFormat::Svg => "svg",
            ExportFormat::Pdf => "pdf",
            ExportFormat::Step => "step",
            ExportFormat::Stl => "stl",
            ExportFormat::Fcstd => "fcstd",
            ExportFormat::Native => "native",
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
            ExportFormat::Dxf
            | ExportFormat::Step
            | ExportFormat::Stl
            | ExportFormat::Fcstd
            | ExportFormat::Native => false,
        }
    }

    /// A solid is written as STEP, STL or the kernel's own document; a sheet
    /// as DXF, SVG or PDF.
    pub fn of_a_solid(self) -> bool {
        match self {
            ExportFormat::Step | ExportFormat::Stl | ExportFormat::Fcstd | ExportFormat::Native => {
                true
            }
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

    /// The file written on `profile`'s kernel: a native document is named
    /// `.native` in the source and takes the kernel's own extension.
    pub fn written(&self, profile: KernelProfile) -> String {
        match (self.format, self.path.strip_suffix(".native")) {
            (ExportFormat::Native, Some(stem)) => format!("{stem}.{}", native_extension(profile)),
            _ => self.path.clone(),
        }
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
    /// Which sheet of the drawing this is, as written ("1 of 2").
    pub page: Option<String>,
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
