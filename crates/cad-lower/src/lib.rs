//! cad-lower: the typed document model, and `lower`, which makes it from a
//! checked board and its program. It names no kernel and writes no script.
//! The crate root exposes exactly `pub mod api;`.

mod lower;
mod model;

pub mod api {
    pub use crate::lower::{LowerError, lower, lower_prefix};
    pub use crate::model::{
        Along, Body, Cons, Datum, DatumShape, Feature, Geom, Mm, Placement, Pos, Row, Sketch,
    };
}
