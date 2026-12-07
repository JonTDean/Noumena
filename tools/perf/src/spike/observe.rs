use noumena_mod_host::runtime::PhaseKind;
use noumena_sim::{ModProbe, ModWork};
use serde::Serialize;
use std::cell::RefCell;

#[derive(Serialize, Default)]
pub(super) struct Observations {
    pub base_visits: usize,
    pub plans: usize,
    pub runs: usize,
    pub guest_instances: usize,
    pub guest_ns: u64,
    pub instance_setup_ns: u64,
    pub guest_calls: usize,
    pub guest_bytes: usize,
    pub census: Option<Census>,
}
#[derive(Serialize)]
pub(super) struct Census {
    ns: u64,
    invoke_ns: u64,
    host_response_ns: u64,
    fuel: u64,
    memory: usize,
    bytes: usize,
    calls: usize,
}
thread_local! {
    static WORK: RefCell<Observations> = RefCell::default();
}
pub(super) fn take() -> Observations {
    WORK.take()
}
pub(super) fn probe() -> ModProbe {
    ModProbe {
        allocation_counters: || (0, 0),
        observe: |system, phase, w: ModWork| {
            WORK.with_borrow_mut(|out| {
                if system.starts_with("noumena.base:") {
                    out.base_visits += w.native_query_visits;
                }
                match phase {
                    PhaseKind::Plan => out.plans += 1,
                    PhaseKind::RunSystem => out.runs += 1,
                    _ => return,
                }
                if let Some((fuel, memory)) = w.wasm_fuel_memory {
                    out.guest_instances += 1;
                    out.instance_setup_ns +=
                        w.instance_setup.expect("guest instantiated").as_nanos() as u64;
                    out.guest_ns += w.elapsed.as_nanos() as u64;
                    out.guest_calls += w.calls;
                    out.guest_bytes += w.transferred;
                    if system == "spike.census:work" && phase == PhaseKind::RunSystem {
                        out.census = w.context_interval.map(|duration| Census {
                            ns: duration.as_nanos() as u64,
                            invoke_ns: w.elapsed.as_nanos() as u64,
                            host_response_ns: w.query_prepared.expect("bracketed query").as_nanos()
                                as u64,
                            fuel,
                            memory,
                            bytes: w.transferred,
                            calls: w.calls,
                        });
                    }
                }
            })
        },
    }
}
