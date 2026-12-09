//! The test mod's package, `t.m`: an opaque `t.m:note` component; a plant-kind `t.m:fern`
//! component, whose records the engine holds; and `t.m:bracken`, a species bound to it, so that
//! the ecology may hold records of a species and a component no base package defines.
use std::{
    fs,
    path::{Path, PathBuf},
};

const DATA: &str = "[[definitions]]
id = 't.m:note'
kind = 'component'
schema = { kind = 'opaque', version = 1, max_bytes = 64 }

[[definitions]]
id = 't.m:fern'
kind = 'component'
schema = { kind = 'plant', version = 1, max_bytes = 40 }

[[definitions]]
id = 't.m:bracken_appearance'
kind = 'appearance'
asset = 'assets/bracken.toml'

[[definitions]]
id = 't.m:bracken'
kind = 'species'
component = 't.m:fern'
appearance = 't.m:bracken_appearance'

[definitions.profile]
name = 't.m:bracken'
";

const BRACKEN: &str = "[[quad]]
bounds = [0.2, 0.2, 0.8, 0.8]
rgba = [52, 96, 40, 255]
";

/// Writes `t.m` into `dir`, with its plants systems `far` and `sow` and animals system `graze`.
pub fn write_test_mod(dir: &Path) -> PathBuf {
    let root = dir.join("t.m");
    fs::create_dir_all(root.join("assets")).expect("package dir");
    fs::write(root.join("data.toml"), DATA).expect("data file");
    fs::write(root.join("assets/bracken.toml"), BRACKEN).expect("appearance");
    let mut manifest = "id = 't.m'\nversion = '1.0.0'\napi = { major = 0, minor = 1 }\n".to_owned();
    manifest.push_str("data = ['data.toml']\nassets = ['assets/bracken.toml']\n");
    for (id, phase) in [("far", "plants"), ("sow", "plants"), ("graze", "animals")] {
        manifest.push_str(&format!(
            "\n[[systems]]\nid = 't.m:{id}'\nphase = '{phase}'\n"
        ));
    }
    fs::write(root.join("package.toml"), manifest).expect("manifest");
    root
}

#[test]
fn the_embedded_base_is_identical_to_its_disk_package_and_accepts_addons() {
    use noumena_mod_host::package::PackageSet;
    let dir = tempfile::tempdir().unwrap();
    let addon = write_test_mod(dir.path());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let disk = PackageSet::load(&[root, addon.clone()]).unwrap();
    let embedded = noumena_sim::base_packages(&[addon]).unwrap();
    for id in disk.package_order() {
        assert_eq!(
            disk.package(id).unwrap().fingerprint(),
            embedded.package(id).unwrap().fingerprint()
        );
    }
    assert_eq!(disk.systems(), embedded.systems());
    assert!(disk.registry().names().eq(embedded.registry().names()));
}

#[test]
fn embedded_base_reports_0_10_0_and_admits_caret_0_10_dependency() {
    let dir = tempfile::tempdir().unwrap();
    let addon = dir.path().join("dep.mod");
    fs::create_dir_all(&addon).unwrap();
    fs::write(
        addon.join("package.toml"),
        "id = 'dep.mod'\nversion = '0.1.0'\napi = { major = 1, minor = 0 }\n\
         dependencies = { 'noumena.base' = '^0.10' }\n",
    )
    .unwrap();
    let set = noumena_sim::base_packages(&[addon]).unwrap();
    let base = set.package("noumena.base").unwrap();
    assert_eq!(base.manifest().version.to_string(), "0.10.0");
    assert!(set.package("dep.mod").is_some());
}
