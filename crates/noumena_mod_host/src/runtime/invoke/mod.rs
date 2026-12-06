pub mod classify;
pub mod client;
pub(crate) mod compiled;
pub mod schedule;

pub use compiled::StoreOptions;

use super::{
    Diagnostic, HostSlot, InvocationHost, PreparedMod, SandboxLimiter,
    bindings::{InvocationData, PhaseKind},
    slot::StoreGuard,
};
use classify::{check_input_state, classify_wasmtime_error, finalize_footprint, finalize_state};
use compiled::new_store;
use noumena_mod_sdk::Chunk;
use wasmtime::{OutOfMemory, Store, component::Instance};

#[derive(Clone, Copy, Debug)]
pub struct InvocationMeta<'a> {
    pub package: &'a str,
    pub system: &'a str,
    pub tick: u64,
}

impl<H: InvocationHost + 'static> PreparedMod<H> {
    pub fn invoke_initialize(
        &self,
        slot: &mut HostSlot<H>,
        package: &str,
        tick: u64,
    ) -> Result<Vec<u8>, Diagnostic> {
        let meta = InvocationMeta {
            package,
            system: "initialize",
            tick,
        };
        let (status, data) = self.run_export(slot, meta, PhaseKind::Initialize, 0, |s, i| {
            let f = i.get_typed_func::<(), (u32,)>(&mut *s, "initialize")?;
            f.call(s, ()).map(|(rc,)| rc)
        })?;
        finalize_state(meta, status, data)
    }

    pub fn invoke_plan(
        &self,
        slot: &mut HostSlot<H>,
        package: &str,
        system: &str,
        tick: u64,
        state: &[u8],
    ) -> Result<Vec<Chunk>, Diagnostic> {
        let meta = InvocationMeta {
            package,
            system,
            tick,
        };
        check_input_state(meta, state)?;
        let (status, data) = self.run_export(
            slot,
            meta,
            PhaseKind::Plan,
            system.len() + state.len(),
            |s, i| {
                let f = i.get_typed_func::<(&str, &[u8]), (u32,)>(&mut *s, "plan")?;
                f.call(s, (system, state)).map(|(rc,)| rc)
            },
        )?;
        finalize_footprint(meta, status, data)
    }

    pub fn invoke_run(
        &self,
        slot: &mut HostSlot<H>,
        meta: InvocationMeta<'_>,
        state: &[u8],
    ) -> Result<Vec<u8>, Diagnostic> {
        check_input_state(meta, state)?;
        let (status, data) = self.run_export(
            slot,
            meta,
            PhaseKind::RunSystem,
            meta.system.len() + state.len(),
            |s, i| {
                let f = i.get_typed_func::<(&str, &[u8]), (u32,)>(&mut *s, "run-system")?;
                f.call(s, (meta.system, state)).map(|(rc,)| rc)
            },
        )?;
        finalize_state(meta, status, data)
    }

    pub fn invoke_migrate(
        &self,
        slot: &mut HostSlot<H>,
        package: &str,
        tick: u64,
        from_version: u32,
        to_version: u32,
        state: &[u8],
    ) -> Result<Vec<u8>, Diagnostic> {
        let meta = InvocationMeta {
            package,
            system: "migrate-state",
            tick,
        };
        check_input_state(meta, state)?;
        let (status, data) = self.run_export(
            slot,
            meta,
            PhaseKind::MigrateState,
            8 + state.len(),
            |s, i| {
                let f = i.get_typed_func::<(u32, u32, &[u8]), (u32,)>(&mut *s, "migrate-state")?;
                f.call(s, (from_version, to_version, state)).map(|(rc,)| rc)
            },
        )?;
        finalize_state(meta, status, data)
    }

    fn run_export(
        &self,
        slot: &mut HostSlot<H>,
        meta: InvocationMeta<'_>,
        phase: PhaseKind,
        input_bytes: usize,
        call: impl FnOnce(&mut Store<InvocationData<H>>, &Instance) -> wasmtime::Result<u32>,
    ) -> Result<(u32, InvocationData<H>), Diagnostic> {
        let store = if self.options.fail_setup == Some(phase) {
            Err(OutOfMemory::new(0).into())
        } else {
            new_store(&self.engine.inner, InvocationData::empty(), self.options)
        };
        let unlimited = SandboxLimiter::default();
        let store = store.map_err(|err| classify_wasmtime_error(meta, &unlimited, None, err))?;
        let mut guard = StoreGuard::attach(slot, store).map_err(|e| meta.host_fault(e))?;
        let instance = match self.pre.instantiate(guard.store_mut()) {
            Ok(inst) => inst,
            Err(err) => {
                let mut data = guard.finish();
                let latched = data.latched_fault.take();
                return Err(classify_wasmtime_error(meta, &data.limiter, latched, err));
            }
        };
        let data = guard.store_mut().data_mut();
        if let Some(host) = &data.host {
            host.instance_ready();
        }
        if let Some(fault) = data.latched_fault.take() {
            guard.finish();
            return Err(meta.host_fault(fault));
        }
        if let Err(err) = data.charge_bytes(input_bytes) {
            guard.finish();
            return Err(meta.host_fault(err));
        }
        data.phase = phase;

        let call_res = call(guard.store_mut(), &instance);
        let used = self.options.fuel - guard.store_mut().get_fuel().expect("fuel-enabled store");
        let mut data = guard.finish();
        let memory = data.limiter.memory_bytes();
        slot.as_ref()
            .expect("returned host")
            .observe(phase, &data.budget, Some((used, memory)));
        match call_res {
            Ok(status) => Ok((status, data)),
            Err(err) => {
                let latched = data.latched_fault.take();
                Err(classify_wasmtime_error(meta, &data.limiter, latched, err))
            }
        }
    }
}
