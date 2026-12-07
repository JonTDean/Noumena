//! Opt-in measurements across an actual rule invocation. No counters or results are serialized.
use super::EngineAdapter;
use bevy_ecs::prelude::Resource;
use noumena_mod_host::runtime::{CallBudget, PhaseKind};
use std::{cell::Cell, sync::atomic::Ordering::Relaxed};

/// Observed cost before transaction validation/commit. Host bytes are cumulative requested
/// heap bytes from the benchmark's allocator; guest linear memory is counted separately.
#[derive(Debug, Default)]
pub struct ModWork {
    pub elapsed: std::time::Duration,
    /// Time between the only two context imports, when the guest brackets a workload.
    pub context_interval: Option<std::time::Duration>,
    /// Time from the first context import through the host building its query response.
    pub query_prepared: Option<std::time::Duration>,
    /// Elapsed from invocation begin through store setup and successful instantiation.
    pub instance_setup: Option<std::time::Duration>,
    /// Native ecology ID-index entries and committed records inspected by component queries.
    pub native_query_visits: usize,
    pub calls: usize,
    pub transferred: usize,
    pub commands: usize,
    pub searches: usize,
    pub search_nodes: usize,
    pub spatial_visits: u64,
    pub domain_tiles: u64,
    pub peak_map: usize,
    pub peak_working_set: usize,
    pub allocated: usize,
    pub allocations: usize,
    pub wasm_fuel_memory: Option<(u64, usize)>,
}
#[derive(Clone, Copy, Resource)]
pub struct ModProbe {
    /// Monotonic process allocation count and cumulative requested bytes.
    pub allocation_counters: fn() -> (usize, usize),
    pub observe: fn(&str, PhaseKind, ModWork),
}
pub(in super::super) struct Measurement {
    probe: ModProbe,
    before: (usize, usize),
    start: std::time::Instant,
    searches: Cell<(usize, usize)>,
    context_count: Cell<usize>,
    first_context: Cell<Option<std::time::Instant>>,
    query_prepared: Cell<Option<std::time::Duration>>,
    context_interval: Cell<Option<std::time::Duration>>,
    instance_setup: Cell<Option<std::time::Duration>>,
    pub(in super::super) visits: Cell<usize>,
}
impl Measurement {
    pub(in super::super) fn new(probe: ModProbe) -> Self {
        Self {
            probe,
            before: (0, 0),
            start: std::time::Instant::now(),
            searches: Cell::default(),
            context_count: Cell::default(),
            first_context: Cell::default(),
            query_prepared: Cell::default(),
            context_interval: Cell::default(),
            instance_setup: Cell::default(),
            visits: Cell::default(),
        }
    }
    pub(in super::super) fn begin(&mut self) {
        self.start = std::time::Instant::now();
        self.before = (self.probe.allocation_counters)();
        self.searches.set((0, 0));
        self.context_count.set(0);
        self.first_context.set(None);
        self.query_prepared.set(None);
        self.context_interval.set(None);
        self.instance_setup.set(None);
        self.visits.set(0);
    }
    pub(in super::super) fn context(&self) {
        let count = self.context_count.get();
        self.context_count.set(count + 1);
        match count {
            0 => self.first_context.set(Some(std::time::Instant::now())),
            1 => self
                .context_interval
                .set(self.first_context.take().map(|t| t.elapsed())),
            _ => self.context_interval.set(None),
        }
    }
    pub(in super::super) fn queried(&self) {
        self.query_prepared
            .set(self.first_context.get().map(|t| t.elapsed()));
    }
    pub(in super::super) fn instance_ready(&self) {
        self.instance_setup.set(Some(self.start.elapsed()));
    }
    pub(in super::super) fn search(&self, nodes: usize) {
        let (n, work) = self.searches.get();
        self.searches.set((n + 1, work + nodes));
    }
}
impl EngineAdapter {
    pub(in super::super) fn report_work(
        &self,
        phase: PhaseKind,
        budget: &CallBudget,
        wasm_fuel_memory: Option<(u64, usize)>,
    ) {
        let Some(m) = &self.probe else {
            return;
        };
        let (system, tx) = match (&self.invocation, &self.staged) {
            (Some((_, system)), Some(tx)) => (system, tx),
            _ => return,
        };
        let (count, bytes) = (m.probe.allocation_counters)();
        let (domain_tiles, peak_map, peak_working_set) = self.maps.borrow().work();
        let (searches, search_nodes) = m.searches.get();
        (m.probe.observe)(
            system,
            phase,
            ModWork {
                elapsed: m.start.elapsed(),
                context_interval: m.context_interval.get(),
                instance_setup: m.instance_setup.get(),
                query_prepared: m.query_prepared.get(),
                native_query_visits: m.visits.get(),
                calls: budget.calls(),
                transferred: budget.bytes(),
                commands: tx.command_count(),
                searches,
                search_nodes,
                spatial_visits: self.spatial.load(Relaxed),
                domain_tiles,
                peak_map,
                peak_working_set,
                allocations: count - m.before.0,
                allocated: bytes - m.before.1,
                wasm_fuel_memory,
            },
        );
    }
}
