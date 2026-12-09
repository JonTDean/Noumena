//! Accessibility settings: colour-blind-safe palettes and remappable persisted keybindings.

pub mod bindings;
pub mod palette;

pub use bindings::{KeyBindings, KeyPreset};
pub use palette::{ColorVisionMode, apply_vision_palette};
