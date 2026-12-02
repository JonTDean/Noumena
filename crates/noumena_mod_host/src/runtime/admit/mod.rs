//! Candidate admission. Bytes become a component only if they are a bounded component using
//! enabled features, import nothing but the exact supported interfaces, and export each
//! lifecycle function with its declared signature.
mod exports;

pub(crate) use exports::{verify_client_exports, verify_server_exports};

use crate::runtime::bounded_text;
use noumena_mod_sdk::{FaultCode, HostError, HostResult};
use std::io;
use wasmparser::{Validator, WasmFeatures};
use wasmtime::{Engine, OutOfMemory, component::Component};

pub const MAX_COMPONENT_BYTES: usize = 16 << 20;

pub(crate) fn compile_checked_component(
    engine: &Engine,
    wasm_bytes: &[u8],
) -> HostResult<Component> {
    if wasm_bytes.len() > MAX_COMPONENT_BYTES {
        return Err(HostError::new(FaultCode::Limit, "component exceeds 16 MiB"));
    }
    if wasm_bytes.len() < 8 || &wasm_bytes[..4] != b"\0asm" {
        return Err(HostError::new(FaultCode::Malformed, "invalid wasm header"));
    }
    if wasm_bytes[4..8] == [1, 0, 0, 0] {
        return Err(HostError::new(
            FaultCode::Incompatible,
            "core module is not a component",
        ));
    }
    Component::from_binary(engine, wasm_bytes).map_err(|err| {
        // The host could not reserve memory, such as a failed code mapping.
        if err.is::<OutOfMemory>() || err.chain().any(|cause| cause.is::<io::Error>()) {
            return HostError::new(FaultCode::Memory, bounded_text(&err));
        }
        // Decided from the bytes, never from error text a guest's names can steer: a component
        // that some proposal makes valid is one this host cannot run (a disabled proposal, or a
        // construct Wasmtime does not support); otherwise it is malformed. Proposals include
        // experimental ones, so this boundary moves with the pinned wasmparser release.
        let incompatible = Validator::new_with_features(WasmFeatures::all())
            .validate_all(wasm_bytes)
            .is_ok();
        let code = if incompatible {
            FaultCode::Incompatible
        } else {
            FaultCode::Malformed
        };
        HostError::new(code, bounded_text(&err))
    })
}

/// Rejects every import not named exactly in `allowed`. Wasmtime's linker matches semver, so
/// without this check a registered `@0.1.0` interface would also satisfy an `@0.1.1` import.
pub(crate) fn check_imports(
    engine: &Engine,
    component: &Component,
    allowed: &[&str],
) -> HostResult<()> {
    let ty = component.component_type();
    match ty.imports(engine).find(|(name, _)| !allowed.contains(name)) {
        Some((name, _)) => Err(HostError::new(
            FaultCode::Incompatible,
            bounded_text(format_args!("unsupported import `{name}`")),
        )),
        None => Ok(()),
    }
}
