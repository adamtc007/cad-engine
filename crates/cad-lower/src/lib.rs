//! cad-lower: typed intent model and its lowering to FreeCAD document operations.
//! The crate root exposes exactly `pub mod api;`.

mod emit;
mod lower;
mod model;

pub mod api {
    pub use crate::emit::body_to_python;
    pub use crate::lower::{LowerError, lower};
    pub use crate::model::{Body, Cons, Feature, Geom, Mm, Pos, Sketch};
}
