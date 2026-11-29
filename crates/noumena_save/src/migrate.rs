//! Explicit upgrades of supported on-disk formats.

use crate::{SAVE_FORMAT_VERSION, SaveError, SaveHeader};

/// Brings a header read from an older save up to [`SAVE_FORMAT_VERSION`].
pub fn upgrade(mut header: SaveHeader) -> Result<SaveHeader, SaveError> {
    match header.format_version {
        1 | SAVE_FORMAT_VERSION => {
            header.format_version = SAVE_FORMAT_VERSION;
            Ok(header)
        }
        found if found > SAVE_FORMAT_VERSION => Err(SaveError::UnsupportedVersion {
            found,
            supported: SAVE_FORMAT_VERSION,
        }),
        found => Err(SaveError::Corrupt(format!(
            "format version {found} never existed"
        ))),
    }
}
