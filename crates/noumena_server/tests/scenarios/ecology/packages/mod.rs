use super::*;
use noumena_mod_host::package::PackageSet;
use noumena_server::load_world_with_packages;
use noumena_sim::{ModRuntime, base_packages, run_tick, world_state_hash};
use std::path::Path;

mod admission;
mod candidate;
mod guest;
mod resume;
mod sandbox;
#[allow(dead_code)]
#[path = "../../../../../noumena_mod_host/tests/runtime/fixtures/wat.rs"]
mod wat;

fn frozen(dir: &Path) -> std::path::PathBuf {
    let path = dir.join("frozen");
    let bytes = include_str!("../../../../../noumena_save/tests/ecology/fixtures/founders-v2.hex")
        .split_whitespace()
        .map(|b| u8::from_str_radix(b, 16).unwrap())
        .collect::<Vec<_>>();
    std::fs::write(&path, bytes).unwrap();
    path
}

/// A real server component and an animal outside the base system's profiles. Only the
/// supplied migration may shrink its old four-byte generic component into the new schema.
fn packages(dir: &Path, version: &str, schema: u32, migration: &str) -> PackageSet {
    let root = dir.join(format!("addon-{version}-{schema}"));
    std::fs::create_dir_all(&root).unwrap();
    let manifest = format!(
        "id='zz.test'\nversion='{version}'\nstate_schema={schema}\napi={{major=0,minor=1}}\ndata=['data.toml']\n[dependencies]\n'noumena.base'='*'\n"
    );
    let max = if schema == 1 { 4 } else { 1 };
    let defs = format!(
        "[[definitions]]\nid='zz.test:note'\nkind='component'\nschema={{kind='opaque',version=1,max_bytes={max}}}\n[[definitions]]\nid='zz.test:notice'\nkind='event'\n[[definitions]]\nid='zz.test:fox'\nkind='species'\ncomponent='noumena.base:animal'\nappearance='noumena.base:meadow_grazer_appearance'\n[definitions.profile]\nname='zz.test:fox'\n"
    );
    std::fs::write(root.join("data.toml"), defs).unwrap();
    std::fs::write(root.join("package.toml"), &manifest).unwrap();
    let set = base_packages(std::slice::from_ref(&root)).unwrap();
    let server = guest::component(set.registry(), migration);
    std::fs::write(root.join("rules.wasm"), server).unwrap();
    let mut manifest = manifest.replace("data=", "server='rules.wasm'\ndata=");
    manifest.push_str("[[systems]]\nid='zz.test:counter'\nphase='lifecycle'\n[[systems]]\nid='zz.test:fault'\nphase='plants'\nreplaces=['noumena.base:plants']\n");
    std::fs::write(root.join("package.toml"), manifest).unwrap();
    base_packages(&[root]).unwrap()
}
