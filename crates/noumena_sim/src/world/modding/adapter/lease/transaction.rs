//! The transaction and work counters around one SDK rule call.
use super::super::{EngineAdapter, native, paths, terrain};
use noumena_mod_host::{
    runtime::{InvocationHost, InvocationMeta},
    storage::Transaction,
};
use noumena_mod_sdk::{FaultCode, HostError, HostResult, abi::Command};
use std::{cell::RefCell, sync::atomic::AtomicU64};
impl InvocationHost for EngineAdapter {
    fn submit_migration(&mut self, commands: &[Command<'_>]) -> HostResult<()> {
        let (owner, phase) = self
            .invocation
            .as_ref()
            .ok_or_else(|| HostError::new(FaultCode::Protocol, "no migration invocation"))?;
        if self.reload && !commands.is_empty() {
            return Err(HostError::new(
                FaultCode::ReadOnly,
                "reload can migrate only opaque state",
            ));
        }
        if phase != "migrate-state" {
            return Err(HostError::new(
                FaultCode::ReadOnly,
                "migration outside candidate hook",
            ));
        }
        let tx = self
            .staged
            .as_mut()
            .ok_or_else(|| HostError::new(FaultCode::Protocol, "no migration transaction"))?;
        tx.submit_migration(
            &self.storage.components,
            &self.storage.events,
            self.packages.registry(),
            owner,
            commands,
        )
    }

    fn instance_ready(&self) {
        if let Some(measurement) = &self.probe {
            measurement.instance_ready();
        }
    }
    fn observe(
        &self,
        phase: noumena_mod_host::runtime::PhaseKind,
        budget: &noumena_mod_host::runtime::CallBudget,
        wasm: Option<(u64, usize)>,
    ) {
        self.report_work(phase, budget, wasm);
    }
    fn begin(&mut self, meta: InvocationMeta<'_>) {
        if let Some(probe) = &mut self.probe {
            probe.begin();
        }
        self.invocation = Some((meta.package.to_owned(), meta.system.to_owned()));
        self.staged = Some(Transaction::new(meta.tick));
        self.validated = None;
        self.spatial = AtomicU64::new(0);
        self.maps = RefCell::new(paths::Maps::new(self.grant.paths.working_set));
    }

    fn validate(&mut self) -> HostResult<()> {
        let missing = || HostError::new(FaultCode::Protocol, "no open invocation");
        let txn = self.staged.take().ok_or_else(missing)?;
        let storage = &self.storage;
        let registry = self.packages.registry();
        let last_id = txn.last_entity_id(&storage.components);
        let validated = txn.validate(&storage.components, &storage.events, registry)?;
        if let Some(ecology) = &self.ecology {
            let (habitat, tick) = (self.world.habitat, self.tick);
            native::writes::check(ecology, registry, &validated, habitat, tick, last_id)?;
        }
        self.validated = Some(validated);
        Ok(())
    }

    fn commit(&mut self) {
        let validated = self.validated.take().expect("validated before commit");
        if let Some(store) = &mut self.terrain {
            let store = store.get_mut();
            terrain::apply(store, &self.generator, validated.terrain_edits());
        }
        let storage = &mut self.storage;
        let changes = storage.components.commit(validated, &mut storage.events);
        if let Some(ecology) = &mut self.ecology {
            native::writes::apply(ecology, self.packages.registry(), changes);
        }
        self.invocation = None;
    }

    fn abort(&mut self) {
        (self.staged, self.validated, self.invocation) = (None, None, None);
    }
}
