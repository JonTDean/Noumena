use std::fmt;
/// Stable scalar codes, persisted and hashed: never renumber them. Zero is reserved for
/// successful guest exports.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultCode {
    Malformed = 1,
    InvalidId = 2,
    Limit = 3,
    Unavailable = 4,
    ReadOnly = 5,
    InvalidTransition = 6,
    Footprint = 7,
    Protocol = 8,
    Trap = 9,
    Fuel = 10,
    Memory = 11,
    Watchdog = 12,
    Incompatible = 13,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostError {
    pub code: FaultCode,
    pub message: String,
}

pub type HostResult<T> = Result<T, HostError>;

impl HostError {
    /// The UTF-8 prefix that fits the server diagnostic output.
    pub fn diagnostic(&self) -> &str {
        let end = self
            .message
            .floor_char_boundary(self.message.len().min(crate::abi::MAX_DIAGNOSTIC_BYTES));
        &self.message[..end]
    }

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
