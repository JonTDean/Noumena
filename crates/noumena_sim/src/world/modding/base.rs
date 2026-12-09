//! The shipped base package, available regardless of the executable's current directory.
use noumena_mod_host::package::{PackageError, PackageSet};
use std::path::PathBuf;

macro_rules! file {
    ($path:literal) => {
        (
            $path,
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../content/base/",
                $path
            ))
            .as_slice(),
        )
    };
}

/// Load the embedded base beside the selected package roots in the same candidate registry.
pub fn base_packages(addons: &[PathBuf]) -> Result<PackageSet, PackageError> {
    PackageSet::with_embedded(
        &[
            file!("package.toml"),
            file!("data/materials.toml"),
            file!("data/ecology.toml"),
            file!("data/pawns.toml"),
            file!("data/events.toml"),
            file!("data/worlds.toml"),
            file!("data/factions.toml"),
            file!("data/settlement/people.toml"),
            file!("data/settlement/places.toml"),
            file!("data/settlement/economy.toml"),
            file!("assets/meadow_grass.toml"),
            file!("assets/meadow_grazer.toml"),
            file!("assets/colonist.toml"),
        ],
        addons,
    )
}
