//! Shared character pose computation and layer-ordered rasterizer (`rig.js`).

pub mod canvas;
pub mod geometry;
pub mod kinematics;
mod raster;

pub use canvas::MaskCanvas;
pub use kinematics::{Pose, actions, motion, pose};
pub use raster::rasterize;
