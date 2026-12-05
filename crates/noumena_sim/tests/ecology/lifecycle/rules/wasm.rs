use noumena_mod_host::runtime::{CompiledMod, PackageRule, SandboxEngine};
use noumena_sim::EngineAdapter;
use serde_json::Value;
use std::{path::Path, process::Command, sync::OnceLock};

/// Compile the same Rust rule for wasm32, wrap its WIT metadata, and instantiate it through
/// the production sandbox. Cargo's JSON reports the actual artifact under any target directory.
pub(crate) fn rule() -> PackageRule<EngineAdapter> {
    static COMPONENT: OnceLock<CompiledMod> = OnceLock::new();
    guest(&COMPONENT, "noumena_base_rules", &[])
}

pub(super) fn guest(
    cache: &OnceLock<CompiledMod>,
    artifact: &str,
    args: &[&str],
) -> PackageRule<EngineAdapter> {
    let compiled = cache.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let built = Command::new(env!("CARGO"))
            .current_dir(root)
            .args([
                "build",
                "--locked",
                "--offline",
                "--release",
                "--target",
                "wasm32-unknown-unknown",
                "--message-format=json-render-diagnostics",
            ])
            .args(if args.is_empty() {
                &["-p", "noumena_base_rules"][..]
            } else {
                args
            })
            .output()
            .expect("cargo for the workspace toolchain");
        assert!(
            built.status.success(),
            "base guest build: {}",
            String::from_utf8_lossy(&built.stderr)
        );
        let stream = serde_json::Deserializer::from_slice(&built.stdout).into_iter::<Value>();
        let mut path = None;
        for item in stream {
            let item = item.unwrap();
            if item["target"]["name"] == artifact
                && let Some(files) = item["filenames"].as_array()
            {
                path = files
                    .iter()
                    .filter_map(Value::as_str)
                    .find(|p| p.ends_with(".wasm"))
                    .map(str::to_owned);
            }
        }
        let module_path = std::path::PathBuf::from(path.expect("base cdylib artifact"));
        let module = std::fs::read(&module_path).unwrap();
        let component = wit_component::ComponentEncoder::default()
            .module(&module)
            .unwrap()
            .validate(true)
            .encode()
            .unwrap();
        let output = module_path.with_extension("component.wasm");
        let mut file = tempfile::NamedTempFile::new_in(output.parent().unwrap()).unwrap();
        std::io::Write::write_all(&mut file, &component).unwrap();
        file.persist(output).unwrap();
        CompiledMod::compile(&SandboxEngine::new().unwrap(), &component)
            .expect("sandbox admits base component")
    });
    PackageRule::guest(compiled).expect("base component imports match the engine")
}
