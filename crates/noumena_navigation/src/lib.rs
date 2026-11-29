//! Render-free spatial and path queries for simulation objects.
mod map;
pub use map::{MapError, NavigationBounds, NavigationMap};
mod spatial;
pub use spatial::SpatialIndex;
