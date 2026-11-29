//! Render-free spatial and path queries for simulation objects.
mod map;
pub use map::{MapError, NavigationBounds, NavigationMap};
mod path;
pub use path::PathError;
mod regions;
mod spatial;
pub use spatial::SpatialIndex;
