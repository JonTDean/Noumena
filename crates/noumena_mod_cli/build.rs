//! Embed authoring sources while building the tool so an installed binary can work anywhere.
use std::{
    env,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};
use toml::Value;

fn watch(path: &Path) {
    println!("cargo:rerun-if-changed={}", path.display());
}

fn bundle(source: &Path, dest: &Path, entries: &mut String) {
    watch(source);
    if source.is_dir() {
        let mut children: Vec<_> = fs::read_dir(source)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        children.sort();
        for name in children {
            bundle(&source.join(&name), &dest.join(&name), entries);
        }
    } else {
        let name = dest.to_str().unwrap().replace('\\', "/");
        let name = name.strip_suffix(".in").unwrap_or(&name);
        if name == "rust-toolchain.toml" {
            let pin = Path::new("../../rust-toolchain.toml");
            watch(pin);
            let pin: Value = toml::from_str(&fs::read_to_string(pin).unwrap()).unwrap();
            let channel = pin["toolchain"]["channel"].as_str().unwrap();
            let template = fs::read_to_string(source)
                .unwrap()
                .replace("@RUST_CHANNEL@", channel);
            writeln!(entries, "({name:?}, {template:?}.as_bytes()),").unwrap();
        } else {
            let source = source.canonicalize().unwrap();
            writeln!(entries, "({name:?}, include_bytes!({source:?})),").unwrap();
        }
    }
}

// Resolve Cargo's workspace inheritance for the normal SDK build. Its own tests and examples
// stay in the engine checkout, and the installed SDK has no workspace or engine dependencies.
fn sdk_manifest() -> String {
    let read = |path: &str| -> Value {
        watch(Path::new(path));
        toml::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    };
    let root = read("../../Cargo.toml");
    let mut sdk = read("../noumena_mod_sdk/Cargo.toml");
    for key in ["dev-dependencies", "test", "example"] {
        sdk.as_table_mut().unwrap().remove(key);
    }
    let workspace = &root["workspace"];
    for (key, field) in sdk["package"].as_table_mut().unwrap() {
        if field.get("workspace").is_some() {
            *field = workspace["package"][key].clone();
        }
    }
    sdk["lints"] = workspace["lints"].clone();
    for (name, spec) in sdk["dependencies"].as_table_mut().unwrap() {
        if let Some(local) = spec.as_table_mut()
            && local.remove("workspace").is_some()
        {
            let inherited = &workspace["dependencies"][name];
            match inherited {
                Value::String(version) => {
                    local.insert("version".into(), version.clone().into());
                }
                Value::Table(fields) => local.extend(fields.clone()),
                _ => panic!("invalid workspace dependency {name}"),
            }
        }
    }
    toml::to_string(&sdk).unwrap()
}

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut entries = String::from("&[\n");
    for (source, dest) in [
        ("../../content/mod-template", ""),
        (
            "../noumena_mod_sdk/src",
            "vendor/crates/noumena_mod_sdk/src",
        ),
        ("../../wit/api", "vendor/wit/api"),
        ("../../LICENSES/MIT.txt", "LICENSES/MIT.txt"),
        ("../../LICENSES/Apache-2.0.txt", "LICENSES/Apache-2.0.txt"),
    ] {
        bundle(Path::new(source), Path::new(dest), &mut entries);
    }
    let manifest = out.join("sdk.toml");
    fs::write(&manifest, sdk_manifest()).unwrap();
    writeln!(
        entries,
        "(\"vendor/crates/noumena_mod_sdk/Cargo.toml\", include_bytes!({manifest:?})),\n]"
    )
    .unwrap();
    fs::write(out.join("bundle.rs"), entries).unwrap();
}
