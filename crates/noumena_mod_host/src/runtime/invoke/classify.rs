use super::InvocationMeta;
use crate::runtime::{
    SandboxLimiter,
    bindings::{ClientInvocationData, InvocationData, OutputSlot},
    bounded_text,
};
use noumena_mod_sdk::{Chunk, FaultCode, HostError, abi::MAX_STATE_BYTES, schema::Draw};
use std::{error::Error, fmt};
use wasmtime::{OutOfMemory, Trap};

/// Structured fault diagnostic. Only `(package, system, tick, code)` is authoritative;
/// `message` is human-facing diagnostic text and never enters saves or state hashes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub package: String,
    pub system: String,
    pub tick: u64,
    pub code: FaultCode,
    pub message: String,
    engine: bool,
}

impl Diagnostic {
    pub fn new(
        package: impl Into<String>,
        system: impl Into<String>,
        tick: u64,
        code: FaultCode,
        message: impl Into<String>,
    ) -> Self {
        Self {
            package: package.into(),
            system: system.into(),
            tick,
            code,
            message: message.into(),
            engine: false,
        }
    }

    /// Whether the engine itself failed, not the rule: its own allocation, which depends on the
    /// machine, so the scheduler returns it as an engine error and never records it as a fault.
    pub fn is_engine_failure(&self) -> bool {
        self.engine
    }

    pub fn from_host_error(
        package: impl Into<String>,
        system: impl Into<String>,
        tick: u64,
        error: HostError,
    ) -> Self {
        Self::new(package, system, tick, error.code, error.message)
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}) at tick {} [{:?}]: {}",
            self.system, self.package, self.tick, self.code, self.message
        )
    }
}

impl Error for Diagnostic {}

impl InvocationMeta<'_> {
    pub(crate) fn fault(&self, code: FaultCode, message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(self.package, self.system, self.tick, code, message)
    }

    /// A fault the host raised. Only the engine's own allocation failures carry `Memory` here
    /// (a rule claiming it is a protocol error, and caps report `Limit`): those are the
    /// engine's failures, never the rule's.
    pub(crate) fn host_fault(&self, error: HostError) -> Diagnostic {
        if error.code == FaultCode::Memory {
            return self.engine_failure(error.message);
        }
        Diagnostic::from_host_error(self.package, self.system, self.tick, error)
    }

    /// The engine's own allocation failed during the invocation.
    pub(crate) fn engine_failure(&self, message: impl Into<String>) -> Diagnostic {
        let mut failure = self.fault(FaultCode::Memory, message);
        failure.engine = true;
        failure
    }

    /// A fault a rule reported itself. Only the engine observes fuel, memory and watchdog
    /// exhaustion, and a watchdog halts the simulation, so a rule naming one of those is a
    /// protocol error instead.
    pub(crate) fn claimed_fault(&self, error: HostError) -> Diagnostic {
        match error.code {
            FaultCode::Fuel | FaultCode::Memory | FaultCode::Watchdog => {
                let message = format!("a rule reported the engine-only fault {:?}", error.code);
                self.fault(FaultCode::Protocol, message)
            }
            _ => self.host_fault(error),
        }
    }
}

pub fn check_input_state(meta: InvocationMeta<'_>, state: &[u8]) -> Result<(), Diagnostic> {
    if state.len() > MAX_STATE_BYTES {
        return Err(meta.fault(FaultCode::Limit, "input package state exceeds 1 MiB"));
    }
    Ok(())
}

pub fn fault_from_status(status: u32) -> Option<FaultCode> {
    Some(match status {
        0 => return None,
        1 => FaultCode::Malformed,
        2 => FaultCode::InvalidId,
        3 => FaultCode::Limit,
        4 => FaultCode::Unavailable,
        5 => FaultCode::ReadOnly,
        6 => FaultCode::InvalidTransition,
        7 => FaultCode::Footprint,
        8 => FaultCode::Protocol,
        9 => FaultCode::Trap,
        10 => FaultCode::Fuel,
        11 => FaultCode::Memory,
        12 => FaultCode::Watchdog,
        13 => FaultCode::Incompatible,
        _ => FaultCode::Protocol,
    })
}

/// How Wasmtime 51's own error for an exceeded store instance, memory or table count begins.
/// Matched only against the root cause of a non-trap error, never against guest-chosen text.
const STORE_COUNT_LIMIT: &str = "resource limit exceeded: ";

/// Classify a failed instantiation or call. A trap that names its own cause wins; otherwise the
/// first latched host fault outranks later guest failures, such as a trap after a refused
/// `memory.grow`.
pub fn classify_wasmtime_error(
    meta: InvocationMeta<'_>,
    limiter: &SandboxLimiter,
    latched: Option<HostError>,
    err: wasmtime::Error,
) -> Diagnostic {
    let msg = bounded_text(&err);
    let trap_code = err.downcast_ref::<Trap>().and_then(|trap| match trap {
        Trap::OutOfFuel => Some(FaultCode::Fuel),
        Trap::Interrupt => Some(FaultCode::Watchdog),
        Trap::HostcallFuelExhausted => Some(FaultCode::Limit),
        Trap::AllocationTooLarge => Some(FaultCode::Memory),
        Trap::CannotLeaveComponent | Trap::CannotEnterComponent => Some(FaultCode::Protocol),
        _ => None,
    });
    if let Some(code) = trap_code {
        return meta.fault(code, msg);
    }
    if err.is::<OutOfMemory>() {
        return meta.engine_failure(msg);
    }
    if let Some(fault) = latched {
        return meta.host_fault(fault);
    }
    if limiter.memory_exhausted() || limiter.table_exhausted() {
        return meta.fault(FaultCode::Memory, msg);
    }
    if err.downcast_ref::<Trap>().is_none()
        && bounded_text(err.root_cause()).starts_with(STORE_COUNT_LIMIT)
    {
        return meta.fault(FaultCode::Limit, msg);
    }
    meta.fault(FaultCode::Trap, msg)
}

/// A call's outcome: a latched fault, then a nonzero status, then the one required output.
fn finalize<T>(
    meta: InvocationMeta<'_>,
    status: u32,
    latched: Option<HostError>,
    output: Option<T>,
    missing: &str,
) -> Result<T, Diagnostic> {
    if let Some(fault) = latched {
        return Err(meta.host_fault(fault));
    }
    if let Some(code) = fault_from_status(status) {
        let message = format!("guest returned nonzero status {status}");
        return Err(meta.claimed_fault(HostError::new(code, message)));
    }
    output.ok_or_else(|| meta.fault(FaultCode::Protocol, missing))
}

pub fn finalize_state<H>(
    meta: InvocationMeta<'_>,
    status: u32,
    mut data: InvocationData<H>,
) -> Result<Vec<u8>, Diagnostic> {
    let output = match data.output.take() {
        Some(OutputSlot::State(bytes)) => Some(bytes),
        _ => None,
    };
    let missing = "missing required state publication";
    finalize(meta, status, data.latched_fault.take(), output, missing)
}

pub fn finalize_footprint<H>(
    meta: InvocationMeta<'_>,
    status: u32,
    mut data: InvocationData<H>,
) -> Result<Vec<Chunk>, Diagnostic> {
    let output = match data.output.take() {
        Some(OutputSlot::Footprint(chunks)) => Some(chunks),
        _ => None,
    };
    let missing = "missing required footprint publication";
    finalize(meta, status, data.latched_fault.take(), output, missing)
}

pub fn finalize_draws(
    meta: InvocationMeta<'_>,
    status: u32,
    mut data: ClientInvocationData,
) -> Result<Vec<Draw>, Diagnostic> {
    let missing = "missing required draws publication";
    finalize(
        meta,
        status,
        data.latched_fault.take(),
        data.draws.take(),
        missing,
    )
}
