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
}
impl Measurement {
    pub(in super::super) fn new(probe: ModProbe) -> Self {
        Self {
            probe,
            before: (0, 0),
            start: std::time::Instant::now(),
            searches: Cell::default(),
        }
    }
    pub(in super::super) fn begin(&mut self) {
        self.start = std::time::Instant::now();
        self.before = (self.probe.allocation_counters)();
        self.searches.set((0, 0));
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
