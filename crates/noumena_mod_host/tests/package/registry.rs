#[path = "registry/basic.rs"]
mod basic;

#[path = "registry/invalid.rs"]
mod invalid;

use noumena_mod_host::package::PackageSet;
use noumena_mod_sdk::schema::{DefinitionKey, DefinitionKind, SchemaKind};
use std::{fs, path::PathBuf};
use tempfile::TempDir;

struct Fixtures(TempDir);
impl Fixtures {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }
    fn package(&self, dir: &str, id: &str, fields: &str, definitions: &str) -> PathBuf {
        let root = self.0.path().join(dir);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("package.toml"), format!("id = '{id}'\nversion = '1.0.0'\napi = {{ major = 0, minor = 1 }}\ndata = ['data.toml']\n{fields}")).unwrap();
        fs::write(root.join("data.toml"), definitions).unwrap();
        root
    }
}

const BASE: &str = "
[[definitions]]
id = 'test.base:plant'
kind = 'component'
schema = { kind = 'plant', version = 1, max_bytes = 40 }
[[definitions]]
id = 'test.base:art'
kind = 'appearance'
asset = 'leaf.png'
[[definitions]]
id = 'test.base:grass'
kind = 'species'
component = 'test.base:plant'
appearance = 'test.base:art'
profile = { name = 'test.base:grass', parameters = { growth = 4, age = 20 } }
[[definitions]]
id = 'test.base:ground'
kind = 'material'
material = { name = 'Stone', color = [1, 2, 3], solid = true, hardness = 5, permeable = false }
";
const BETTER: &str = "
[[definitions]]
id = 'test.better:art'
replaces = 'test.base:art'
kind = 'appearance'
asset = 'leaf.png'
";

fn base(f: &Fixtures) -> PathBuf {
    let path = f.package("base", "test.base", "assets = ['leaf.png']", BASE);
    fs::write(path.join("leaf.png"), b"original asset").unwrap();
    path
}

#[test]
fn public_lookup_resolves_species_schema_profile_asset_and_per_world_material_index() {
    let f = Fixtures::new();
    let set = PackageSet::load(&[base(&f)]).unwrap();
    let registry = set.registry();
    assert_eq!(
        registry.names().collect::<Vec<_>>(),
        [
            "test.base:art",
            "test.base:grass",
            "test.base:ground",
            "test.base:plant"
        ]
    );
    let definitions = registry
        .definitions(
            &[
                DefinitionKey::Name("test.base:grass".into()),
                DefinitionKey::Id(0),
                DefinitionKey::Id(2),
                DefinitionKey::Name("absent".into()),
            ],
            |name| (name == "test.base:ground").then_some(173),
        )
        .unwrap();
    let grass = definitions[0].as_ref().unwrap();
    let DefinitionKind::Species(species) = &grass.kind else {
        panic!("species definition")
    };
    assert_eq!(grass.id, 1);
    assert_eq!(species.species.0, 1);
    assert_eq!(species.component.0, 3);
    assert_eq!(species.schema.kind, SchemaKind::Plant);
    assert_eq!(species.schema.max_bytes, 40);
    assert_eq!(species.profile.name, "test.base:grass");
    assert_eq!(
        species.profile.parameters,
        [("age".into(), 20), ("growth".into(), 4)]
    );
    assert_eq!(species.appearance, 0);
    assert_eq!(
        definitions[1].as_ref().unwrap().kind,
        DefinitionKind::Appearance {
            asset: "test.base:leaf.png".into()
        }
    );
    assert_eq!(
        definitions[2].as_ref().unwrap().kind,
        DefinitionKind::Material { packed_index: 173 }
    );
    assert!(definitions[3].is_none());
    assert!(
        registry
            .definitions(&[DefinitionKey::Id(2)], |_| None)
            .unwrap()[0]
            .is_none()
    );
    assert!(
        registry
            .definitions(&vec![DefinitionKey::Id(0); 4097], |_| None)
            .is_err()
    );
}

#[test]
fn explicit_override_keeps_target_identity_and_switches_asset_provider() {
    let f = Fixtures::new();
    let baseline = base(&f);
    let replacement = f.package(
        "replacement",
        "test.better",
        "assets = ['leaf.png']\ndependencies = { 'test.base' = '*' }",
        BETTER,
    );
    fs::write(replacement.join("leaf.png"), b"replacement asset").unwrap();
    let old = PackageSet::load(std::slice::from_ref(&baseline)).unwrap();
    let first = PackageSet::load(&[baseline.clone(), replacement.clone()]).unwrap();
    let reverse = PackageSet::load(&[replacement, baseline]).unwrap();
    for set in [first, reverse] {
        assert_eq!(
            set.registry().names().collect::<Vec<_>>(),
            old.registry().names().collect::<Vec<_>>()
        );
        let appearance = set
            .registry()
            .definitions(&[DefinitionKey::Id(0)], |_| None)
            .unwrap()[0]
            .clone()
            .unwrap();
        assert_eq!(appearance.name, "test.base:art");
        assert_eq!(
            appearance.kind,
            DefinitionKind::Appearance {
                asset: "test.better:leaf.png".into()
            }
        );
        assert_eq!(
            set.appearance_asset(0),
            Some(b"replacement asset".as_slice())
        );
        assert_eq!(old.appearance_asset(0), Some(b"original asset".as_slice()));
    }
}

#[test]
fn fingerprint_covers_exact_contents_and_paths_independently_of_root_and_creation_order() {
    let f = Fixtures::new();
    let a = f.package("a", "test.asset", "assets = ['a.png', 'b.png']", "");
    let b = f.package("b", "test.asset", "assets = ['a.png', 'b.png']", "");
    for (root, assets) in [(&a, ["a.png", "b.png"]), (&b, ["b.png", "a.png"])] {
        for asset in assets {
            fs::write(root.join(asset), asset).unwrap();
        }
    }
    let fp = |path: &PathBuf| {
        PackageSet::load(std::slice::from_ref(path))
            .unwrap()
            .package("test.asset")
            .unwrap()
            .fingerprint()
    };
    assert_eq!(fp(&a), fp(&b));
    fs::write(b.join("unlisted"), "not package content").unwrap();
    assert_eq!(fp(&a), fp(&b));
    fs::write(b.join("a.png"), "a.PNG").unwrap();
    assert_ne!(fp(&a), fp(&b));
    fs::write(b.join("a.png"), "a.png").unwrap();
    fs::rename(b.join("a.png"), b.join("renamed.png")).unwrap();
    let manifest = fs::read_to_string(b.join("package.toml"))
        .unwrap()
        .replace("a.png", "renamed.png");
    fs::write(b.join("package.toml"), manifest).unwrap();
    assert_ne!(fp(&a), fp(&b));
}

#[path = "registry/restore.rs"]
mod restore;
