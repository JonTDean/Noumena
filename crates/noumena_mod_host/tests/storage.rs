#[path = "storage/external/mod.rs"]
mod external;
#[path = "storage/pagination.rs"]
mod pagination;
#[path = "storage/quotas.rs"]
mod quotas;
#[path = "storage/rollback.rs"]
mod rollback;
#[path = "storage/snapshot/mod.rs"]
mod snapshot;
#[path = "storage/validation.rs"]
mod validation;

use noumena_mod_host::package::{PackageSet, Registry};
use noumena_mod_sdk::{ComponentId, Coord, SpeciesId, schema::Plant};
use std::{fs, path::PathBuf};
use tempfile::TempDir;

pub(crate) struct TestPackages {
    _dir: TempDir,
    pub set: PackageSet,
}

impl TestPackages {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let base = write_pkg(
            dir.path().join("base"),
            "test.base",
            "",
            r#"
[[definitions]]
id = 'test.base:plant'
kind = 'component'
schema = { kind = 'plant', version = 1, max_bytes = 40 }
[[definitions]]
id = 'test.base:animal'
kind = 'component'
schema = { kind = 'animal', version = 1, max_bytes = 61 }
[[definitions]]
id = 'test.base:art'
kind = 'appearance'
asset = 'art.toml'
[[definitions]]
id = 'test.base:grass'
kind = 'species'
component = 'test.base:plant'
appearance = 'test.base:art'
profile = { name = 'test.base:grass' }
[[definitions]]
id = 'test.base:grazer'
kind = 'species'
component = 'test.base:animal'
appearance = 'test.base:art'
profile = { name = 'test.base:grazer' }
[[definitions]]
id = 'test.base:note'
kind = 'component'
schema = { kind = 'opaque', version = 1, max_bytes = 64 }
[[definitions]]
id = 'test.base:ping'
kind = 'event'
"#,
        );
        let extra = write_pkg(
            dir.path().join("extra"),
            "test.extra",
            "dependencies = { 'test.base' = '*' }",
            r#"
[[definitions]]
id = 'test.extra:tag'
kind = 'component'
schema = { kind = 'opaque', version = 2, max_bytes = 1024 }
[[definitions]]
id = 'test.extra:alert'
kind = 'event'
"#,
        );
        let set = PackageSet::load(&[base, extra]).unwrap();
        Self { _dir: dir, set }
    }

    pub fn registry(&self) -> &Registry {
        self.set.registry()
    }

    pub fn cid(&self, name: &str) -> ComponentId {
        ComponentId(self.registry().id(name).unwrap())
    }

    pub fn sid(&self, name: &str) -> SpeciesId {
        SpeciesId(self.registry().id(name).unwrap())
    }

    pub fn eid(&self, name: &str) -> u32 {
        self.registry().id(name).unwrap()
    }
}

fn write_pkg(root: PathBuf, id: &str, extra_manifest: &str, data: &str) -> PathBuf {
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("package.toml"),
        format!(
            "id = '{id}'\nversion = '1.0.0'\napi = {{ major = 0, minor = 1 }}\n\
             data = ['data.toml']\nassets = ['art.toml']\n{extra_manifest}"
        ),
    )
    .unwrap();
    fs::write(root.join("data.toml"), data).unwrap();
    fs::write(root.join("art.toml"), "quad = []").unwrap();
    root
}

pub(crate) fn sample_plant(species: SpeciesId, x: i32, due: u64) -> [u8; 40] {
    Plant {
        species,
        position: Coord { x, y: 0, z: 1 },
        biomass: 10,
        age_ticks: 5,
        growth_remainder: 0,
        last_accounted: 1,
        next_update: due,
    }
    .encode()
}
