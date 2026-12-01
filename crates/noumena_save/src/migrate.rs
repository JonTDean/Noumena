//! Save migrations: each older format version upgraded to the next, in order. Version 1 is the first,
//! so there is nothing to upgrade yet; a future version adds one step here per format change.

use crate::{SAVE_FORMAT_VERSION, SaveError, SaveHeader};

/// Brings a header read from an older save up to [`SAVE_FORMAT_VERSION`].
pub fn upgrade(header: SaveHeader) -> Result<SaveHeader, SaveError> {
    match header.format_version {
        SAVE_FORMAT_VERSION => Ok(header),
        found if found > SAVE_FORMAT_VERSION => Err(SaveError::UnsupportedVersion {
            found,
            supported: SAVE_FORMAT_VERSION,
        }),
        found => Err(SaveError::Corrupt(format!(
            "format version {found} never existed"
        ))),
    }
}
