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
use cad_document::api::assembly::{
    Assembly, CONTAINER, Link, LinkTarget, NestedPair, PartDocument, Placeholder, PlaceholderShape,
};

/// An instance's subname in a link to the sub-assembly it is in: its
/// object's name, through each sub-assembly it is named through.
fn subname(path: &str) -> String {
    path.split("'s ").map(|n| object_name(n) + ".").collect()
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
