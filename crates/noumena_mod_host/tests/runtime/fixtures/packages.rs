//! Package sets written to a temporary directory and loaded through the real loader.
use noumena_mod_host::package::PackageSet;
use std::fs;

/// One package: its ID, extra manifest lines (dependencies), `[[systems]]` tables, data
/// definitions and an optional server component.
pub struct Pkg<'a> {
    pub id: &'a str,
    pub manifest: &'a str,
    pub systems: &'a str,
    pub data: &'a str,
    pub server: Option<&'a [u8]>,
}

impl<'a> Pkg<'a> {
    pub fn new(id: &'a str, systems: &'a str) -> Self {
        Self {
            id,
            manifest: "",
            systems,
            data: "",
            server: None,
        }
    }
}

pub fn load(packages: &[Pkg<'_>]) -> PackageSet {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut roots = Vec::new();
    for pkg in packages {
        let root = dir.path().join(pkg.id);
        fs::create_dir_all(&root).expect("package dir");
        let mut manifest = format!(
            "id = '{}'\nversion = '1.0.0'\napi = {{ major = 0, minor = 1 }}\n{}\n",
            pkg.id, pkg.manifest
        );
        if !pkg.data.is_empty() {
            manifest.push_str("data = ['data.toml']\n");
            fs::write(root.join("data.toml"), pkg.data).expect("data file");
        }
        if let Some(server) = pkg.server {
            manifest.push_str("server = 'server.wasm'\n");
            fs::write(root.join("server.wasm"), server).expect("server file");
        }
        manifest.push_str(pkg.systems);
        fs::write(root.join("package.toml"), manifest).expect("manifest");
        roots.push(root);
    }
    PackageSet::load(&roots).expect("valid package set")
}

/// A `[[systems]]` table.
pub fn system(id: &str, phase: &str, extra: &str) -> String {
    format!("\n[[systems]]\nid = '{id}'\nphase = '{phase}'\n{extra}\n")
}
