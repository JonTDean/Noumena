//! What a committed plan grants its tick's mod systems: each system's terrain footprint.
use super::Footprints;

/// A pass's grant: each admitted system's footprint, only as a planned tick runs.
#[derive(Debug, Default)]
pub struct Grant {
    pub footprints: Option<Footprints>,
}
