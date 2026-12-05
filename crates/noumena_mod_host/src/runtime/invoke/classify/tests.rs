//! The engine's own failures rank first, known by their errors; growth refused by type stays
//! the guest's deterministic refusal.
use super::*;
use wasmtime::{OutOfMemory, ResourceLimiter};

const META: InvocationMeta<'static> = InvocationMeta {
    package: "t.p",
    system: "t.p:x",
    tick: 1,
};

fn out_of_memory() -> wasmtime::Error {
    OutOfMemory::new(64).into()
}

/// A refused memory mapping, as Wasmtime raises one.
fn refused_mapping() -> wasmtime::Error {
    #[cfg(unix)]
    let error = wasmtime::Error::from(rustix::io::Errno::NOMEM);
    #[cfg(not(unix))]
    let error = wasmtime::Error::from(std::io::Error::from(std::io::ErrorKind::OutOfMemory));
    error.context("mmap failed to allocate 0x1000 bytes")
}

/// The system's error as the standard library raises it.
fn io_error() -> wasmtime::Error {
    let error = std::io::Error::from(std::io::ErrorKind::OutOfMemory);
    wasmtime::Error::from(error).context("growing a memory")
}

fn latched() -> Option<HostError> {
    Some(HostError::new(
        FaultCode::Limit,
        "over the call's allowance",
    ))
}

#[test]
fn the_engines_own_failure_outranks_every_trap_and_latched_fault() {
    let mut starved = SandboxLimiter::default();
    assert!(starved.memory_grow_failed(out_of_memory()).is_err());
    let fed = SandboxLimiter::default();
    let cases = [
        ("out of memory", &fed, out_of_memory()),
        ("a refused mapping", &fed, refused_mapping()),
        ("an io error", &fed, io_error()),
        (
            "growth after fuel ran out",
            &starved,
            Trap::OutOfFuel.into(),
        ),
        ("growth after a watchdog", &starved, Trap::Interrupt.into()),
    ];
    for (name, limiter, error) in cases {
        let failure = classify_wasmtime_error(META, limiter, latched(), error);
        assert!(failure.is_engine_failure(), "{name}");
        assert_eq!(failure.code, FaultCode::Memory, "{name}");
    }
}

#[test]
fn every_other_failure_is_the_guests_whatever_its_code() {
    let fed = SandboxLimiter::default();
    let memory = Some(HostError::new(FaultCode::Memory, "a host's own Memory"));
    let cases = [
        (Trap::OutOfFuel.into(), None, FaultCode::Fuel),
        (
            Trap::UnreachableCodeReached.into(),
            latched(),
            FaultCode::Limit,
        ),
        (
            Trap::UnreachableCodeReached.into(),
            memory,
            FaultCode::Memory,
        ),
        (
            wasmtime::Error::msg("guest-chosen text"),
            None,
            FaultCode::Trap,
        ),
    ];
    for (error, latched, code) in cases {
        let failure = classify_wasmtime_error(META, &fed, latched, error);
        assert_eq!(failure.code, code);
        assert!(!failure.is_engine_failure(), "{code:?}");
    }
}

#[test]
fn growth_the_machine_cannot_supply_traps_and_growth_refused_by_type_returns_minus_one() {
    let mut limiter = SandboxLimiter::default();
    let by_type = |text: &str| wasmtime::Error::msg(text.to_owned());
    let refused = limiter.memory_grow_failed(by_type("memory growth exceeds memory type's limits"));
    assert!(refused.is_ok() && limiter.memory_exhausted());
    assert!(
        limiter
            .table_grow_failed(by_type("Table maximum size exceeded"))
            .is_ok()
    );
    assert!(limiter.table_exhausted() && !limiter.engine_failed());
    let error = limiter
        .table_grow_failed(out_of_memory())
        .expect_err("traps");
    assert!(error.is::<OutOfMemory>() && limiter.engine_failed());
    let mut limiter = SandboxLimiter::default();
    assert!(limiter.memory_grow_failed(refused_mapping()).is_err());
    assert!(limiter.engine_failed() && !limiter.memory_exhausted());
}

#[test]
fn terminal_diagnostic_requires_matching_status_and_preserves_prior_host_faults() {
    for (status, earlier, expected) in [
        (FaultCode::Malformed as u32, None, FaultCode::Malformed),
        (0, None, FaultCode::Protocol),
        (FaultCode::Limit as u32, None, FaultCode::Protocol),
        (0, Some(FaultCode::ReadOnly), FaultCode::ReadOnly),
    ] {
        let mut data = crate::runtime::bindings::InvocationData::<()>::empty();
        data.reported = Some(HostError::new(FaultCode::Malformed, "invalid species"));
        data.latched_fault = earlier.map(|code| HostError::new(code, "prior refusal"));
        let diagnostic = super::finalize_state(META, status, data).unwrap_err();
        assert_eq!(diagnostic.code, expected);
        if expected == FaultCode::Malformed {
            assert_eq!(diagnostic.message, "invalid species");
        }
    }
}
