pub mod server;
mod server_reads;
mod server_services;
pub mod wit;

use super::limits::{CallBudget, SandboxLimiter};
use noumena_mod_sdk::{Chunk, FaultCode, HostError, HostResult, schema::Draw};
use wit::WitHostError;

/// Why an import refused. A fault reaches the guest as an error value. The engine's own failure,
/// such as running out of memory lifting a guest value, depends on the machine, so it traps
/// instead: no guest can act on it, and the classifier knows it by its error.
pub(crate) enum Refusal {
    Fault(HostError),
    Engine(wasmtime::Error),
}

impl From<HostError> for Refusal {
    fn from(fault: HostError) -> Self {
        Self::Fault(fault)
    }
}

/// An import's result as the guest receives it, or the trap that ends the guest.
pub(crate) type Lowered<T> = wasmtime::Result<Result<T, WitHostError>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhaseKind {
    Inactive,
    Initialize,
    Plan,
    RunSystem,
    MigrateState,
}

#[derive(Debug)]
pub enum OutputSlot {
    Footprint(Vec<Chunk>),
    State(Vec<u8>),
}

pub struct InvocationData<H> {
    pub(crate) host: Option<H>,
    pub(crate) limiter: SandboxLimiter,
    pub(crate) budget: CallBudget,
    pub(crate) phase: PhaseKind,
    pub(crate) published: bool,
    pub(crate) output: Option<OutputSlot>,
    pub(crate) reported: Option<HostError>,
    pub(crate) latched_fault: Option<HostError>,
}

impl<H> InvocationData<H> {
    pub fn empty() -> Self {
        Self {
            host: None,
            limiter: SandboxLimiter::default(),
            budget: CallBudget::default(),
            phase: PhaseKind::Inactive,
            published: false,
            output: None,
            reported: None,
            latched_fault: None,
        }
    }

    pub fn latch_fault(&mut self, err: HostError) -> HostError {
        if self.latched_fault.is_none() {
            self.latched_fault = Some(err.clone());
        }
        err
    }

    /// Fails every application import after the first fault with that fault, so a guest that
    /// ignores errors cannot keep spending host work on an invocation that will be discarded.
    pub fn refuse_after_fault(&self) -> HostResult<()> {
        refuse_after(&self.latched_fault)
    }

    pub fn charge_bytes(&mut self, len: usize) -> HostResult<()> {
        self.budget
            .charge_bytes(len)
            .map_err(|e| self.latch_fault(e))
    }

    pub fn begin_plan_read(&mut self) -> HostResult<()> {
        self.refuse_after_fault()?;
        if self.published || self.phase == PhaseKind::Inactive {
            return Err(self.latch_fault(HostError::new(
                FaultCode::Protocol,
                "import disallowed in current phase",
            )));
        }
        self.budget.charge_call().map_err(|e| self.latch_fault(e))
    }

    pub fn begin_full_read(&mut self) -> HostResult<()> {
        self.refuse_after_fault()?;
        if self.published || !matches!(self.phase, PhaseKind::Initialize | PhaseKind::RunSystem) {
            return Err(self.latch_fault(HostError::new(
                FaultCode::Protocol,
                "service import disallowed in current phase",
            )));
        }
        self.budget.charge_call().map_err(|e| self.latch_fault(e))
    }

    pub fn begin_submit(&mut self) -> HostResult<()> {
        self.refuse_after_fault()?;
        if self.published {
            return Err(self.latch_fault(HostError::new(
                FaultCode::Protocol,
                "import after terminal publication",
            )));
        }
        match self.phase {
            PhaseKind::Initialize | PhaseKind::RunSystem => {
                self.budget.charge_call().map_err(|e| self.latch_fault(e))
            }
            PhaseKind::Plan => {
                Err(self.latch_fault(HostError::new(FaultCode::ReadOnly, "plan is read-only")))
            }
            PhaseKind::Inactive | PhaseKind::MigrateState => Err(self.latch_fault(HostError::new(
                FaultCode::Protocol,
                "submit disallowed in current phase",
            ))),
        }
    }

    pub fn begin_migration_submit(&mut self) -> HostResult<()> {
        self.refuse_after_fault()?;
        if self.published {
            return Err(self.latch_fault(HostError::new(
                FaultCode::Protocol,
                "import after terminal publication",
            )));
        }
        match self.phase {
            PhaseKind::MigrateState => self.budget.charge_call().map_err(|e| self.latch_fault(e)),
            PhaseKind::Plan => {
                Err(self.latch_fault(HostError::new(FaultCode::ReadOnly, "plan is read-only")))
            }
            PhaseKind::Inactive | PhaseKind::Initialize | PhaseKind::RunSystem => Err(self
                .latch_fault(HostError::new(
                    FaultCode::Protocol,
                    "submit-migration disallowed outside migrate-state",
                ))),
        }
    }

    /// A read's result for the guest: a fault, latched unless only unavailable, as an error
    /// value; the engine's own failure as a trap.
    pub(crate) fn map_read_result<T>(&mut self, res: Result<T, impl Into<Refusal>>) -> Lowered<T> {
        self.lowered(res, |fault| fault.code != FaultCode::Unavailable)
    }

    /// A write's result for the guest: a fault, always latched, as an error value; the engine's
    /// own failure as a trap.
    pub(crate) fn map_write_result<T>(&mut self, res: Result<T, impl Into<Refusal>>) -> Lowered<T> {
        self.lowered(res, |_| true)
    }

    fn lowered<T>(
        &mut self,
        res: Result<T, impl Into<Refusal>>,
        latched: fn(&HostError) -> bool,
    ) -> Lowered<T> {
        match res.map_err(Into::into) {
            Ok(value) => Ok(Ok(value)),
            Err(Refusal::Engine(error)) => Err(error),
            Err(Refusal::Fault(fault)) => {
                if latched(&fault) {
                    self.latch_fault(fault.clone());
                }
                Ok(Err(fault.into()))
            }
        }
    }

    pub fn host_ref(&mut self) -> HostResult<&H> {
        if self.host.is_none() {
            return Err(self.latch_fault(HostError::new(FaultCode::Protocol, "host unavailable")));
        }
        Ok(self.host.as_ref().expect("checked occupied host"))
    }

    pub fn host_mut(&mut self) -> HostResult<&mut H> {
        if self.host.is_none() {
            return Err(self.latch_fault(HostError::new(FaultCode::Protocol, "host unavailable")));
        }
        Ok(self.host.as_mut().expect("checked occupied host"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientPhase {
    Inactive,
    Present,
}

pub struct ClientInvocationData {
    pub(crate) limiter: SandboxLimiter,
    pub(crate) budget: CallBudget,
    pub(crate) phase: ClientPhase,
    pub(crate) published: bool,
    pub(crate) draws: Option<Vec<Draw>>,
    pub(crate) latched_fault: Option<HostError>,
}

pub(crate) fn refuse_after(latched: &Option<HostError>) -> HostResult<()> {
    latched.as_ref().map_or(Ok(()), |fault| Err(fault.clone()))
}

impl ClientInvocationData {
    pub fn empty() -> Self {
        Self {
            limiter: SandboxLimiter::default(),
            budget: CallBudget::default(),
            phase: ClientPhase::Inactive,
            published: false,
            draws: None,
            latched_fault: None,
        }
    }

    pub fn latch_fault(&mut self, err: HostError) -> HostError {
        if self.latched_fault.is_none() {
            self.latched_fault = Some(err.clone());
        }
        err
    }
}
