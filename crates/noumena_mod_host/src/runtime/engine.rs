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
use std::{
    sync::{Arc, mpsc},
    thread,
    time::Duration,
};
use wasmtime::{
    Config, Engine,
    component::{Component, InstancePre, Linker},
};

#[derive(Clone)]
pub struct SandboxEngine {
    pub(crate) inner: Engine,
    _ticker: Arc<EpochTicker>,
}

struct EpochTicker {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Drop for EpochTicker {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl SandboxEngine {
    pub fn new() -> HostResult<Self> {
        // Two epochs allow at least 30 seconds even when a call starts just before a tick.
        Self::with_epoch_period(Duration::from_secs(30))
    }

    pub fn with_epoch_period(period: Duration) -> HostResult<Self> {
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
        if period.is_zero() {
            return Err(HostError::new(FaultCode::Malformed, "zero watchdog period"));
        }
        let clock = inner.clone();
        let (stop, wake) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("noumena-mod-watchdog".into())
            .spawn(move || {
                while wake.recv_timeout(period) == Err(mpsc::RecvTimeoutError::Timeout) {
                    clock.increment_epoch();
                }
            })
            .map_err(|e| HostError::new(FaultCode::Memory, bounded_text(&e)))?;
        Ok(Self {
            inner,
            _ticker: Arc::new(EpochTicker {
                stop: Some(stop),
                thread: Some(thread),
            }),
        })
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn last_owner_wakes_and_joins_the_watchdog() {
        let engine = SandboxEngine::new().unwrap();
        let weak = engine.inner.weak();
        let clone = engine.clone();
        assert!(Arc::ptr_eq(&engine._ticker, &clone._ticker));
        drop(engine);
        assert!(weak.upgrade().is_some());
        let start = std::time::Instant::now();
        drop(clone);
        assert!(
            weak.upgrade().is_none(),
            "worker still owns the Wasmtime engine"
        );
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
