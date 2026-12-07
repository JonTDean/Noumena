use super::{
    InvocationMeta, StoreOptions,
    classify::{classify_wasmtime_error, finalize_draws},
    compiled::new_store,
};
use crate::runtime::{
    Diagnostic, SandboxEngine, SandboxLimiter,
    admit::{check_imports, compile_checked_component, verify_client_exports},
    bindings::{
        ClientInvocationData, ClientPhase, refuse_after,
        server::TYPES_INTERFACE,
        wit::{WitInputEvent, WitInstance},
    },
    bounded_text,
};
use noumena_mod_sdk::{
    FaultCode, HostError, HostResult,
    abi::MAX_RECORDS,
    schema::{Draw, InputEvent, Instance, decode_draws},
};
use wasmtime::{
    Engine,
    component::{InstancePre, Linker, WasmList},
};

pub const CLIENT_INTERFACE: &str = "noumena:api/client@0.1.0";

#[derive(Clone)]
pub struct CompiledClientMod {
    engine: SandboxEngine,
    pre: InstancePre<ClientInvocationData>,
    options: StoreOptions,
}

impl CompiledClientMod {
    pub fn compile(engine: &SandboxEngine, wasm_bytes: &[u8]) -> HostResult<Self> {
        let component = compile_checked_component(&engine.inner, wasm_bytes)?;
        check_imports(
            &engine.inner,
            &component,
            &[TYPES_INTERFACE, CLIENT_INTERFACE],
        )?;
        let linker = build_client_linker(&engine.inner)?;
        let pre = linker
            .instantiate_pre(&component)
            .map_err(|err| HostError::new(FaultCode::Incompatible, bounded_text(&err)))?;
        verify_client_exports(&engine.inner, &component)?;
        Ok(Self {
            engine: engine.clone(),
            pre,
            options: StoreOptions::default(),
        })
    }

    /// Admit every presentation component against only the public client linker. Run its
    /// instance start with inactive imports before allowing this package set to go live.
    pub fn for_packages(
        engine: &SandboxEngine,
        set: &crate::package::PackageSet,
    ) -> Result<Vec<(String, Self)>, String> {
        let mut rules = Vec::new();
        for id in set.package_order() {
            let package = set.package(id).expect("ordered package");
            let Some(path) = &package.manifest().client else {
                continue;
            };
            let bytes = package.file(path).expect("admitted client component");
            let rule = Self::compile(engine, bytes).map_err(|e| format!("{id} client: {e}"))?;
            let mut store = new_store(&engine.inner, ClientInvocationData::empty(), rule.options)
                .map_err(|e| format!("{id} client: {}", bounded_text(e)))?;
            rule.pre
                .instantiate(&mut store)
                .map_err(|e| format!("{id} client start: {}", bounded_text(e)))?;
            if let Some(error) = store.data_mut().latched_fault.take() {
                return Err(format!("{id} client start: {error}"));
            }
            rules.push((id.clone(), rule));
        }
        Ok(rules)
    }

    /// The same client component invoked with `options` instead of the defaults.
    #[must_use]
    pub fn with_options(mut self, options: StoreOptions) -> Self {
        self.options = options;
        self
    }

    pub fn invoke_present(
        &self,
        package: &str,
        system: &str,
        tick: u64,
        instances: &[Instance],
        input: &[InputEvent],
    ) -> Result<Vec<Draw>, Diagnostic> {
        let meta = InvocationMeta {
            package,
            system,
            tick,
        };
        if instances.len() > MAX_RECORDS || input.len() > MAX_RECORDS {
            return Err(meta.fault(FaultCode::Limit, "client present list count exceeds 4096"));
        }
        let unlimited = SandboxLimiter::default();
        let mut store = new_store(
            &self.engine.inner,
            ClientInvocationData::empty(),
            self.options,
        )
        .map_err(|err| classify_wasmtime_error(meta, &unlimited, None, err))?;
        let input_bytes: usize =
            8 + instances.iter().map(|i| 40 + i.state.len()).sum::<usize>() + input.len() * 24;
        store
            .data_mut()
            .budget
            .charge_bytes(input_bytes)
            .map_err(|e| meta.host_fault(e))?;

        let inst = match self.pre.instantiate(&mut store) {
            Ok(inst) => inst,
            Err(err) => {
                let mut data = store.into_data();
                return Err(classify_wasmtime_error(
                    meta,
                    &data.limiter,
                    data.latched_fault.take(),
                    err,
                ));
            }
        };
        if let Some(fault) = store.data_mut().latched_fault.take() {
            return Err(meta.host_fault(fault));
        }

        let wit_instances: Vec<WitInstance> = instances.iter().map(Into::into).collect();
        let wit_input: Vec<WitInputEvent> = input.iter().map(Into::into).collect();
        store.data_mut().phase = ClientPhase::Present;
        let call_res = (|| -> wasmtime::Result<u32> {
            let f = inst.get_typed_func::<(u64, &[WitInstance], &[WitInputEvent]), (u32,)>(
                &mut store, "present",
            )?;
            f.call(&mut store, (tick, &wit_instances, &wit_input))
                .map(|(rc,)| rc)
        })();
        let mut data = store.into_data();
        match call_res {
            Ok(status) => finalize_draws(meta, status, data),
            Err(err) => Err(classify_wasmtime_error(
                meta,
                &data.limiter,
                data.latched_fault.take(),
                err,
            )),
        }
    }
}

fn build_client_linker(engine: &Engine) -> HostResult<Linker<ClientInvocationData>> {
    let mut linker: Linker<ClientInvocationData> = Linker::new(engine);
    let _ = linker
        .instance(TYPES_INTERFACE)
        .map_err(|err| HostError::new(FaultCode::Incompatible, bounded_text(&err)))?;
    let mut inst = linker
        .instance(CLIENT_INTERFACE)
        .map_err(|err| HostError::new(FaultCode::Incompatible, bounded_text(&err)))?;
    inst.func_wrap("publish-draws", |mut cx, (bytes,): (WasmList<u8>,)| {
        let status = match (|| -> HostResult<()> {
            refuse_after(&cx.data().latched_fault)?;
            if cx.data().published || cx.data().phase != ClientPhase::Present {
                return Err(HostError::new(
                    FaultCode::Protocol,
                    "publish-draws disallowed in current phase",
                ));
            }
            cx.data_mut().budget.charge_call()?;
            cx.data_mut().budget.charge_bytes(bytes.len())?;
            let draws = decode_draws(bytes.as_le_slice(&cx))?;
            let data = cx.data_mut();
            data.published = true;
            data.draws = Some(draws);
            Ok(())
        })() {
            Ok(()) => 0,
            Err(err) => cx.data_mut().latch_fault(err).code as u32,
        };
        Ok((status,))
    })
    .map_err(|err| HostError::new(FaultCode::Incompatible, bounded_text(&err)))?;
    Ok(linker)
}
