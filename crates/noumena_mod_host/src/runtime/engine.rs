use super::{
    admit::{check_imports, compile_checked_component, verify_server_exports},
    bindings::{
        InvocationData,
        server::{SERVER_INTERFACE, TYPES_INTERFACE, build_server_linker},
    },
    bounded_text,
    invoke::{StoreOptions, compiled::CompileCheckHost},
    slot::InvocationHost,
};
use noumena_mod_sdk::{FaultCode, HostError, HostResult};
use wasmtime::{
    Config, Engine,
    component::{Component, InstancePre, Linker},
};

#[derive(Clone)]
pub struct SandboxEngine {
    pub(crate) inner: Engine,
}

impl SandboxEngine {
    pub fn new() -> HostResult<Self> {
        let mut config = Config::new();
        config
            .wasm_component_model(true)
            .consume_fuel(true)
            .epoch_interruption(true)
            .cranelift_nan_canonicalization(true)
            .shared_memory(false)
            .wasm_relaxed_simd(false)
            // Backtraces would copy guest-chosen function names into every trap message; codes,
            // not messages, are authoritative, so none are captured.
            .wasm_backtrace_max_frames(None);
        let inner = Engine::new(&config)
            .map_err(|err| HostError::new(FaultCode::Incompatible, bounded_text(&err)))?;
        Ok(Self { inner })
    }

    pub fn increment_epoch(&self) {
        self.inner.increment_epoch();
    }
}

/// An admitted server component. Its `invoke_*` methods link and pre-instantiate on every call,
/// which suits tools and tests; a scheduler should `prepare` once and invoke the `PreparedMod`.
#[derive(Clone)]
pub struct CompiledMod {
    pub(crate) engine: SandboxEngine,
    pub(crate) component: Component,
    pub(crate) options: StoreOptions,
}

pub struct PreparedMod<H: 'static> {
    pub(crate) engine: SandboxEngine,
    pub(crate) pre: InstancePre<InvocationData<H>>,
    pub(crate) options: StoreOptions,
}

impl CompiledMod {
    pub fn compile(engine: &SandboxEngine, wasm_bytes: &[u8]) -> HostResult<Self> {
        let component = compile_checked_component(&engine.inner, wasm_bytes)?;
        check_imports(
            &engine.inner,
            &component,
            &[TYPES_INTERFACE, SERVER_INTERFACE],
        )?;
        let linker = build_server_linker::<CompileCheckHost>(&engine.inner)?;
        linker
            .instantiate_pre(&component)
            .map_err(|err| HostError::new(FaultCode::Incompatible, bounded_text(&err)))?;
        verify_server_exports(&engine.inner, &component)?;
        Ok(Self {
            engine: engine.clone(),
            component,
            options: StoreOptions::default(),
        })
    }

    /// The same component invoked with `options` instead of the defaults.
    #[must_use]
    pub fn with_options(mut self, options: StoreOptions) -> Self {
        self.options = options;
        self
    }

    pub fn prepare<H: InvocationHost + 'static>(
        &self,
        linker: &Linker<InvocationData<H>>,
    ) -> HostResult<PreparedMod<H>> {
        let pre = linker
            .instantiate_pre(&self.component)
            .map_err(|err| HostError::new(FaultCode::Incompatible, bounded_text(&err)))?;
        Ok(PreparedMod {
            engine: self.engine.clone(),
            pre,
            options: self.options,
        })
    }
}

impl<H: 'static> PreparedMod<H> {
    /// The same prepared component invoked with `options` instead of the compiled defaults.
    #[must_use]
    pub fn with_options(mut self, options: StoreOptions) -> Self {
        self.options = options;
        self
    }
}
