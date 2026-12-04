//! A fault as the runtime reports it, and the invocation's ways of raising one.
use super::super::InvocationMeta;
use noumena_mod_sdk::{FaultCode, HostError};
use std::{error::Error, fmt};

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
