use std::fmt;
/// Stable scalar codes. Zero is reserved for successful guest exports.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultCode {
    Malformed = 1,
    InvalidId,
    Limit,
    Unavailable,
    ReadOnly,
    InvalidTransition,
    Footprint,
    Protocol,
    Trap,
    Fuel,
    Memory,
    Watchdog,
    Incompatible,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostError {
    pub code: FaultCode,
    pub message: String,
}

pub type HostResult<T> = Result<T, HostError>;

impl HostError {
    pub fn new(code: FaultCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
    pub(crate) fn malformed(reason: &'static str) -> Self {
        Self::new(FaultCode::Malformed, reason)
    }
    pub(crate) fn limit(reason: &'static str) -> Self {
        Self::new(FaultCode::Limit, reason)
    }
}
impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}
impl std::error::Error for HostError {}
