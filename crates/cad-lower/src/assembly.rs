//! An assembly lowered to its own document (T3.1 step 3): one link per
//! instance, to the body in its part's own document (a document of its own,
//! under the build's output directory, as the part's own build saved it), or,
//! for a `tbd` part, to a placeholder document holding its envelope as a box
//! or a cylinder. A `tbd` part with no envelope lowers to no object: its
//! instance is counted on the board and pending there, and no link to
//! nothing is written (cad-asm-001 ruling 2). Each link is placed as the
//! board says. Names no kernel.

use cad_board::api::core::Ops;
use std::collections::BTreeMap;

use std::collections::HashSet;

use cad_board::api::{
    assembly::{Envelope, InstanceId, PartSource},
    board::Board,
};
use cad_vocab::api::program::Program;

use crate::lower::{LowerError, lower_drawing, object_name};
use crate::model::Drawing;

/// The name of the body a part's own lowering makes, in its own document.
pub const BODY: &str = "Part";

/// The name of the container an assembly's document holds its links in: what
/// a link to the assembly from above, as a sub-assembly, is to.
pub const CONTAINER: &str = "Assembly";

/// A part's own document, by its path relative to the build's output
/// directory, and the object in it the links are to: a part's body, or a
/// sub-assembly's container of links.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartDocument {
    pub document: String,
    pub body: String,
}

/// What stands in for a `tbd` part with a declared envelope: a box from its
/// origin along x, y and z, or a cylinder on its z axis from its origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlaceholderShape {
    Box { x: f64, y: f64, z: f64 },
    Cylinder { radius: f64, height: f64 },
}

/// A placeholder document, written by the assembly's run: its path relative
/// to the build's output directory, the object in it, and that object's shape.
#[derive(Clone, Debug, PartialEq)]
pub struct Placeholder {
    pub document: String,
    pub object: String,
    pub shape: PlaceholderShape,
}

/// What a link is to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkTarget {
    /// The body of a part's document, by its place in `Assembly::parts`.
    Part(usize),
    /// The shape of a placeholder, by its place in `Assembly::placeholders`.
    Placeholder(usize),
}

/// One instance: its object's name, what it links to, and where it is (the
/// part's frame turned `angle` degrees about `axis`, then moved to `at`, as
/// the source wrote them).
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub name: String,
    /// The instance's name on the board.
    pub instance: String,
    pub target: LinkTarget,
    pub at: [f64; 3],
    pub axis: [f64; 3],
    pub angle: f64,
}

/// A pair of a sub-assembly's own instances its build asked the kernel
/// about, asked again inside this assembly through the link to it, where
/// this one stands it (T6.6, cad-core-016): the link, by its place in
/// `links`, and the two instances, in the sub-assembly's names
/// (`motor-1's stator-1` one deeper), each with its subname in the link
/// (`motor_1.stator_1.`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPair {
    pub link: usize,
    pub a: String,
    pub b: String,
    pub a_sub: String,
    pub b_sub: String,
}

/// An instance's subname in a link to the sub-assembly it is in: its
/// object's name, through each sub-assembly it is named through.
fn subname(path: &str) -> String {
    path.split("'s ").map(|n| object_name(n) + ".").collect()
}

/// The assembly's document: the parts' documents its links are to, the
/// placeholders it writes, its links, in the board's order (an instance of a
/// `tbd` part with no envelope has none), held in one container named
/// `name` (what a link to it as a sub-assembly is to), and the pairs of
/// links, by their places in `links`, whose common volume the kernel is asked
/// for: those whose predicted boxes are not apart. A pair whose boxes are
/// apart is clear by bounds and is not asked (cad-asm-001 ruling 9).
#[derive(Clone, Debug, PartialEq)]
pub struct Assembly {
    pub name: String,
    pub parts: Vec<PartDocument>,
    pub placeholders: Vec<Placeholder>,
    pub links: Vec<Link>,
    pub asked: Vec<(usize, usize)>,
    /// A sub-assembly's own pairs, asked through its link.
    pub nested: Vec<NestedPair>,
    /// The assembly's drawing (T3.4): its pages, views of the container, the
    /// dimensions resolved in them, balloons placed, tables, exports.
    pub drawing: Drawing,
}

/// How far apart two predicted boxes must be, in mm, for the shapes in them
/// to be clear without asking: twice the tolerance within which the kernel's
/// box for a link is held to the board's (each box may be that far out).
pub(crate) const CLEAR_BY_BOUNDS: f64 = 2e-3;

/// What stands in for an envelope: its box, or its cylinder.
fn shape(envelope: Envelope) -> PlaceholderShape {
    match (envelope.as_cylinder(), envelope.as_box()) {
        (Some((diameter, length)), _) => PlaceholderShape::Cylinder {
            radius: diameter / 2.0,
            height: length,
        },
        (None, Some([x, y, z])) => PlaceholderShape::Box { x, y, z },
        // an envelope is a box or a cylinder: the box it fills stands in
        (None, None) => {
            let [x, y, z] = envelope.bbox().max;
            PlaceholderShape::Box { x, y, z }
        }
    }
}

/// Lower the board's instances to an assembly document. `documents` gives,
/// by the file a part is made in (as `part` writes it), the document its own
/// build saved, relative to the build's output directory, and the object in
/// it a link is to: a part's body, or a sub-assembly's container.
/// A design that makes features of its own is not lowered as an assembly
/// (not yet: an explicit gap); its drawing is the assembly's (T3.4), its
/// views of the container that holds the links.
pub fn lower_assembly(
    board: &Board,
    program: &Program,
    documents: &BTreeMap<String, PartDocument>,
) -> Result<Assembly, LowerError> {
    if !program.items().is_empty() {
        return Err(LowerError::MixedDesign {
            labels: program.labels().iter().map(|l| (*l).to_owned()).collect(),
        });
    }
    let mut parts: Vec<PartDocument> = Vec::new();
    let mut placeholders: Vec<Placeholder> = Vec::new();
    let mut links = Vec::new();
    // the container holds the links: no link takes its name
    let mut names: Vec<String> = vec![CONTAINER.to_owned()];
    // the instances lowered to a link, in the links' order
    let mut ids = Vec::new();
    let mut nested = Vec::new();
    for id in board.iter::<InstanceId>() {
        let Some(i) = board.get(id) else {
            continue;
        };
        let part = board
            .part_of(id)
            .and_then(|p| board.get(p))
            .ok_or(LowerError::Incomplete)?;
        let target = match part.source() {
            PartSource::Made { file, facts } => {
                // a sub-assembly's own pairs, asked through this link
                let own = facts.as_ref().and_then(|f| f.assembly.as_ref());
                for (a, b) in own.map(|s| s.pairs.as_slice()).unwrap_or_default() {
                    nested.push(NestedPair {
                        link: links.len(),
                        a: a.clone(),
                        b: b.clone(),
                        a_sub: subname(a),
                        b_sub: subname(b),
                    });
                }
                let document = documents
                    .get(file)
                    .ok_or_else(|| LowerError::NoPartDocument { file: file.clone() })?;
                let at = parts.iter().position(|p| p == document);
                LinkTarget::Part(at.unwrap_or_else(|| {
                    let added = parts.len();
                    parts.push(document.clone());
                    added
                }))
            }
            PartSource::Tbd {
                envelope: Some(envelope),
            } => {
                let document = format!("tbd-{}.FCStd", object_name(part.name()));
                let at = placeholders.iter().position(|p| p.document == document);
                LinkTarget::Placeholder(at.unwrap_or_else(|| {
                    let added = placeholders.len();
                    placeholders.push(Placeholder {
                        document,
                        object: "Envelope".to_owned(),
                        shape: shape(*envelope),
                    });
                    added
                }))
            }
            PartSource::Tbd { envelope: None } => continue,
        };
        let name = object_name(i.name());
        if names.contains(&name) {
            return Err(LowerError::NameClash { name });
        }
        names.push(name.clone());
        ids.push(id);
        links.push(Link {
            name,
            instance: i.name().to_owned(),
            target,
            at: i.placement().at(),
            axis: i.placement().axis(),
            angle: i.placement().angle(),
        });
    }
    // the pairs whose boxes the board cannot hold apart: asked of the kernel
    let boxes: Vec<_> = ids
        .iter()
        .map(|id| board.predict_instance(*id).map(|p| p.bbox()))
        .collect();
    let mut asked = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().skip(i.saturating_add(1)) {
            let clear = a.zip(*b).is_some_and(|(a, b)| a.apart(b, CLEAR_BY_BOUNDS));
            if !clear {
                asked.push((i, j));
            }
        }
    }
    let mut used: HashSet<String> = names.iter().cloned().collect();
    let drawing = lower_drawing(board, &mut used)?;
    Ok(Assembly {
        name: CONTAINER.to_owned(),
        drawing,
        parts,
        placeholders,
        links,
        asked,
        nested,
    })
}
