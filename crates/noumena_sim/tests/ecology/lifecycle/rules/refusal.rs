use super::{garden, wasm};
#[path = "../../../../../noumena_mod_sdk/tests/contract/submit_fixture.rs"]
mod fixture;
use noumena_mod_host::{
    package::Phase,
    runtime::{CompiledMod, PackageRule, Runtime, SystemStatus},
};
use noumena_mod_sdk::FaultCode;
use noumena_sim::{
    ModDiagnostics, ModPlugin, ModRuntime, base_packages,
    ecology::{EcologyConfig, EcologyState},
    install_mods, run_tick,
};
use std::{
    fs,
    sync::{Arc, OnceLock},
};

#[test]
fn native_and_exported_sdk_rules_save_the_same_submission_fault_and_rollback() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("package.toml"),"id='test.submit'\nversion='1.0.0'\napi={major=0,minor=1}\ndependencies={'noumena.base'='*'}\ndata=['data.toml']\n").unwrap();
    fs::write(dir.path().join("data.toml"),"[[definitions]]\nid='test.submit:marker'\nkind='component'\nschema={kind='opaque',version=1,max_bytes=1}\n").unwrap();
    let set = Arc::new(base_packages(&[dir.path().into()]).unwrap());
    for (suffix, expected) in [
        ("state_ceiling", None),
        ("oversized_state", Some(FaultCode::Limit)),
        ("duplicate20", Some(FaultCode::Limit)),
        ("duplicate32", Some(FaultCode::Malformed)),
        ("many_chunks", Some(FaultCode::Limit)),
        ("full", Some(FaultCode::Limit)),
        ("panic", Some(FaultCode::InvalidId)),
        ("detail_full", Some(FaultCode::Limit)),
        ("panic_full", Some(FaultCode::Trap)),
        ("detail", Some(FaultCode::Malformed)),
    ] {
        let system = format!("test.submit:{suffix}");
        let mut results = Vec::new();
        for guest in [false, true] {
            static COMPILED: OnceLock<CompiledMod> = OnceLock::new();
            let rule = if guest {
                wasm::guest(
                    &COMPILED,
                    "submit_contract",
                    &[
                        "-p",
                        "noumena_mod_sdk",
                        "--example",
                        "submit_contract",
                        "--features",
                        "guest",
                    ],
                )
            } else {
                PackageRule::Native(Box::new(fixture::SubmitContract))
            };
            let mut app = garden(EcologyConfig::default());
            app.add_plugins(ModPlugin);
            let runtime = Runtime::new(
                vec![("test.submit".into(), rule)],
                vec![(system.clone(), Phase::Animals)],
            )
            .unwrap();
            assert!(
                install_mods(app.world_mut(), runtime, set.clone())
                    .unwrap()
                    .is_empty()
            );
            let before = app.world().resource::<EcologyState>().last_id();
            assert!(run_tick(app.world_mut()));
            let state = app.world().resource::<ModRuntime>().state();
            let faults = &app.world().resource::<ModDiagnostics>().0;
            if let Some(expected) = expected {
                assert_eq!(faults.len(), 1);
                if suffix == "duplicate20" {
                    assert_eq!(faults[0].message, "invocation transfer byte limit");
                }
                if suffix == "duplicate32" {
                    assert_eq!(faults[0].message, "footprint order");
                }
                if suffix == "oversized_state" {
                    assert_eq!(faults[0].message, "package state exceeds 1 MiB");
                }
                if suffix == "detail" {
                    assert_eq!(
                        faults[0].message.len(),
                        noumena_mod_host::runtime::MAX_DIAGNOSTIC_BYTES - 1
                    );
                }
                assert_eq!(faults[0].code, expected, "{guest}: {faults:?}");
                assert_eq!(
                    state.system(&system),
                    Some(SystemStatus::Disabled {
                        code: expected,
                        tick: 1
                    })
                );
                assert_eq!(state.package("test.submit"), Some(&[7][..]));
            } else {
                assert!(faults.is_empty(), "{guest}: {faults:?}");
                assert_eq!(state.system(&system), Some(SystemStatus::Enabled));
                let bytes = state.package("test.submit").unwrap();
                assert_eq!(bytes.len(), noumena_mod_sdk::abi::MAX_STATE_BYTES);
                assert!(bytes.iter().all(|&byte| byte == 0xa5));
            }
            assert_eq!(app.world().resource::<EcologyState>().last_id(), before);
            results.push(state.clone());
        }
        assert!(
            results[0] == results[1],
            "runtime states differ for {system}"
        );
    }
}
