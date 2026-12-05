mod diagnostic;
#[cfg(test)]
mod tests;

pub use diagnostic::Diagnostic;

use super::InvocationMeta;
use crate::runtime::{
    SandboxLimiter,
    bindings::{ClientInvocationData, InvocationData, OutputSlot},
    bounded_text, machine_failure,
};
use noumena_mod_sdk::{Chunk, FaultCode, HostError, abi::MAX_STATE_BYTES, schema::Draw};
use wasmtime::Trap;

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

/// Classify a failed instantiation, store setup or call. The engine's own failure ranks first,
/// whatever the guest did after it: an allocation the engine could not make, growth the machine
/// could not supply, or the system's own error, such as a refused memory reservation. Otherwise
/// a trap that names its own cause wins; then the first latched host fault outranks later guest
/// failures, such as a trap after a refused `memory.grow`.
pub fn classify_wasmtime_error(
    meta: InvocationMeta<'_>,
    limiter: &SandboxLimiter,
    latched: Option<HostError>,
    err: wasmtime::Error,
) -> Diagnostic {
    let msg = bounded_text(&err);
    if machine_failure(&err) || limiter.engine_failed() {
        return meta.engine_failure(msg);
    }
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
    reported: Option<HostError>,
    output: Option<T>,
    missing: &str,
) -> Result<T, Diagnostic> {
    if let Some(fault) = latched {
        return Err(meta.host_fault(fault));
    }
    if let Some(error) = reported {
        return Err(if status == error.code as u32 {
            meta.claimed_fault(error)
        } else {
            meta.fault(
                FaultCode::Protocol,
                "reported fault does not match export status",
            )
        });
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
    finalize(
        meta,
        status,
        data.latched_fault.take(),
        data.reported.take(),
        output,
        missing,
    )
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
    finalize(
        meta,
        status,
        data.latched_fault.take(),
        data.reported.take(),
        output,
        missing,
    )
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
        None,
        data.draws.take(),
        missing,
    )
}
