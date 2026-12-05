mod admit;
pub(crate) mod bindings;
mod engine;
mod invoke;
mod limits;
mod slot;

pub use admit::MAX_COMPONENT_BYTES;
pub use bindings::{InvocationData, PhaseKind, server::build_server_linker};
pub use engine::{CompiledMod, PreparedMod, SandboxEngine};
pub use invoke::{
    InvocationMeta, StoreOptions,
    classify::{Diagnostic, fault_from_status},
    client::CompiledClientMod,
    schedule::{
        NativeRule, PackageRule, PlanPass, PlannedTick, Runtime, RuntimeState, SystemStatus,
    },
};
pub use limits::{
    CallBudget, INVOCATION_FUEL, MAX_COMPONENT_HANDLES, MAX_DIAGNOSTIC_BYTES,
    MAX_GUEST_MEMORY_BYTES, MAX_GUEST_TABLE_ELEMENTS, MAX_STORE_INSTANCES, MAX_STORE_MEMORIES,
    MAX_STORE_TABLES, SandboxLimiter,
};
pub(crate) use limits::{bounded_text, machine_failure};
pub use slot::{HostSlot, InvocationHost, deterministic_random};
