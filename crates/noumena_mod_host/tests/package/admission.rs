#[path = "admission/data.rs"]
mod data;
#[path = "admission/embedded.rs"]
mod embedded;

use noumena_mod_host::package::{PackageError, PackageSet};
use std::{fs, path::PathBuf};
use tempfile::TempDir;

struct Package(TempDir);
impl Package {
    fn new(fields: &str) -> Self {
        let root = Self(tempfile::tempdir().unwrap());
        root.write("package.toml", &format!("id = 'test.admission'\nversion = '1.0.0'\napi = {{ major = 0, minor = 1 }}\n{fields}"));
        root
    }

    fn write(&self, name: &str, data: &str) {
        fs::write(self.0.path().join(name), data).unwrap();
    }

    fn sized_file(&self, name: &str, size: u64, text: &[u8]) {
        use std::io::Write;
        let mut file = fs::File::create(self.0.path().join(name)).unwrap();
        file.set_len(size).unwrap();
        if !text.is_empty() {
            file.write_all(text).unwrap();
            for _ in 0..(size - text.len() as u64) / 4096 {
                file.write_all(&[b' '; 4096]).unwrap();
            }
            file.write_all(&vec![b' '; ((size - text.len() as u64) % 4096) as usize])
                .unwrap();
        }
    }

    fn path(&self) -> PathBuf {
        self.0.path().into()
    }

    fn load(&self) -> Result<PackageSet, PackageError> {
        PackageSet::load(&[self.path()])
    }
}

#[test]
fn manifest_validation_rejects_incompatible_api_and_invalid_ids() {
    for manifest in [
        "id = 'test.bad'\nversion = '1.0.0'\napi = { major = 2, minor = 0 }",
        "id = 'test.bad'\nversion = '1.0.0'\napi = { major = 1, minor = 1 }",
        "id = 'test.bad'\nversion = '1.0.0'\napi = { major = 0, minor = 0 }",
        "id = 'test.bad'\nversion = '1.0.0'\napi = { major = 0, minor = 8 }",
        "id = 'test.bad'\nversion = 'not a version'\napi = { major = 0, minor = 1 }",
        "id = 'testbad'\nversion = '1.0.0'\napi = { major = 0, minor = 1 }",
        "id = 'test:bad'\nversion = '1.0.0'\napi = { major = 0, minor = 1 }",
        "id = 'test.bäd'\nversion = '1.0.0'\napi = { major = 0, minor = 1 }",
    ] {
        let package = Package::new("");
        package.write("package.toml", manifest);
        assert!(
            matches!(package.load(), Err(PackageError::Manifest(..))),
            "accepted {manifest}"
        );
    }
    let package = Package::new("");
    fs::write(package.path().join("package.toml"), b"id = '\xff'").unwrap();
    assert!(matches!(package.load(), Err(PackageError::Manifest(..))));
}

#[test]
fn rejects_parent_absolute_and_noncanonical_paths() {
    for path in [
        "../escape",
        "contained/../escape",
        "/host.txt",
        "C:/host.txt",
        r"root\escape",
        "./asset",
        "nested//asset",
        "asset/",
    ] {
        let package = Package::new(&format!("assets = ['{path}']"));
        assert!(
            matches!(package.load(), Err(PackageError::Path(..))),
            "accepted {path}"
        );
    }
}

#[cfg(unix)]
#[test]
fn rejects_root_manifest_file_and_ancestor_symlinks() {
    use std::os::unix::fs::symlink;
    let source = Package::new("");
    fs::create_dir(source.path().join("sub")).unwrap();
    source.write("asset", "bytes");
    let package = Package::new("assets = ['link']");
    symlink(source.path().join("asset"), package.path().join("link")).unwrap();
    assert!(matches!(package.load(), Err(PackageError::Path(..))));
    let package = Package::new("assets = ['nested/asset']");
    symlink(source.path(), package.path().join("nested")).unwrap();
    assert!(matches!(package.load(), Err(PackageError::Path(..))));
    let root_link = package.path().join("root");
    symlink(source.path(), &root_link).unwrap();
    for root in [
        root_link.clone(),
        root_link.join("."),
        root_link.join(""),
        root_link.join("sub/.."),
    ] {
        assert!(matches!(
            PackageSet::load(&[root]),
            Err(PackageError::Path(..))
        ));
    }
    fs::remove_file(package.path().join("package.toml")).unwrap();
    symlink(
        source.path().join("package.toml"),
        package.path().join("package.toml"),
    )
    .unwrap();
    assert!(matches!(package.load(), Err(PackageError::Path(..))));
    let local = Package::new("assets = ['link']");
    local.write("asset", "bytes");
    symlink("asset", local.path().join("link")).unwrap();
    assert!(matches!(local.load(), Err(PackageError::Path(..))));
}

#[test]
fn enforces_package_and_file_counts_at_the_boundary() {
    let packages: Vec<_> = (0..65)
        .map(|i| {
            let p = Package::new("");
            p.write(
                "package.toml",
                &format!("id = 'test.p{i}'\nversion = '1.0.0'\napi = {{ major = 0, minor = 1 }}"),
            );
            p
        })
        .collect();
    let paths: Vec<_> = packages.iter().map(Package::path).collect();
    assert!(PackageSet::load(&paths[..64]).is_ok());
    assert!(matches!(
        PackageSet::load(&paths),
        Err(PackageError::Limit(..))
    ));
    for count in [255, 256] {
        let names: Vec<_> = (0..count).map(|i| format!("file{i}")).collect();
        let package = Package::new(&format!("assets = {names:?}"));
        for name in &names {
            package.write(name, "bytes");
        }
        if count == 255 {
            assert!(package.load().is_ok());
        } else {
            assert!(matches!(package.load(), Err(PackageError::Limit(..))));
        }
    }
}

#[test]
fn enforces_data_manifest_component_and_total_byte_limits() {
    let package = Package::new(
        "data = ['data.toml']\nserver = 'server.wasm'\nclient = 'client.wasm'\nassets = ['asset']",
    );
    let manifest_size = fs::metadata(package.path().join("package.toml"))
        .unwrap()
        .len();
    let mib = 1 << 20;
    package.sized_file("data.toml", mib, b"\n");
    package.sized_file("server.wasm", 16 * mib, b"");
    package.sized_file("client.wasm", 16 * mib, b"");
    let remaining = 31 * mib - manifest_size;
    package.sized_file("asset", remaining, b"");
    assert!(package.load().is_ok());
    for (name, bound) in [
        ("asset", remaining),
        ("server.wasm", 16 * mib),
        ("client.wasm", 16 * mib),
        ("data.toml", mib),
    ] {
        let path = package.path().join(name);
        let file = fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_len(bound + 1).unwrap();
        assert!(
            matches!(package.load(), Err(PackageError::Limit(..))),
            "accepted oversized {name}"
        );
        file.set_len(bound).unwrap();
    }
    let empty = Package::new("");
    let manifest = fs::read(empty.path().join("package.toml")).unwrap();
    empty.sized_file("package.toml", mib, &manifest);
    assert!(empty.load().is_ok());
    empty.sized_file("package.toml", mib + 1, &manifest);
    assert!(matches!(empty.load(), Err(PackageError::Limit(..))));
}

#[test]
fn rejects_repeated_and_conflicting_file_declarations() {
    for data in [
        "assets = ['x', 'x']",
        "assets = ['x']\ndata = ['x']",
        "server = 'x'\nclient = 'x'",
        "data = ['package.toml']",
    ] {
        let package = Package::new(data);
        package.write("x", "");
        assert!(matches!(package.load(), Err(PackageError::Manifest(..))));
    }
}
