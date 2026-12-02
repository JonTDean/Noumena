use noumena_mod_sdk::{
    FaultCode, HostError, HostResult,
    abi::{MAX_CALL_BYTES, MAX_HOST_CALLS, MAX_INVOCATION_BYTES},
};
use std::fmt;
use wasmtime::ResourceLimiter;
use xxhash_rust::xxh3::Xxh3;

pub const MAX_GUEST_MEMORY_BYTES: usize = 64 << 20;
/// Diagnostic text kept from any error a guest can influence (names, paths, messages).
pub const MAX_DIAGNOSTIC_BYTES: usize = 1024;
pub const MAX_GUEST_TABLE_ELEMENTS: usize = 65_536;
pub const MAX_STORE_MEMORIES: usize = 4;
pub const MAX_STORE_TABLES: usize = 8;
pub const MAX_STORE_INSTANCES: usize = 16;
pub const MAX_COMPONENT_HANDLES: usize = 64;
pub const INVOCATION_FUEL: u64 = 10_000_000;

/// Store-wide aggregate guest linear-memory, table, and instance limiter.
#[derive(Debug, Default)]
pub struct SandboxLimiter {
    memory_bytes: usize,
    table_elements: usize,
    memory_exhausted: bool,
    table_exhausted: bool,
}

impl SandboxLimiter {
    pub fn memory_exhausted(&self) -> bool {
        self.memory_exhausted
    }

    pub fn table_exhausted(&self) -> bool {
        self.table_exhausted
    }

    pub fn memory_bytes(&self) -> usize {
        self.memory_bytes
    }
}

impl ResourceLimiter for SandboxLimiter {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        if maximum.is_some_and(|max| desired > max) {
            self.memory_exhausted = true;
            return Ok(false);
        }
        let growth = desired.saturating_sub(current);
        let Some(next) = self
            .memory_bytes
            .checked_add(growth)
            .filter(|&total| total <= MAX_GUEST_MEMORY_BYTES)
        else {
            self.memory_exhausted = true;
            return Ok(false);
        };
        self.memory_bytes = next;
        Ok(true)
    }

    fn table_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        if maximum.is_some_and(|max| desired > max) {
            self.table_exhausted = true;
            return Ok(false);
        }
        let growth = desired.saturating_sub(current);
        let Some(next) = self
            .table_elements
            .checked_add(growth)
            .filter(|&total| total <= MAX_GUEST_TABLE_ELEMENTS)
        else {
            self.table_exhausted = true;
            return Ok(false);
        };
        self.table_elements = next;
        Ok(true)
    }

    /// Growth this limiter admitted can still fail when the allocator cannot supply it; that is
    /// exhaustion too, not a guest trap. (With 64 KiB pages every growth Wasmtime refuses by
    /// type, such as past a declared maximum, is already refused in `memory_growing`.)
    fn memory_grow_failed(&mut self, _error: wasmtime::Error) -> wasmtime::Result<()> {
        self.memory_exhausted = true;
        Ok(())
    }

    fn table_grow_failed(&mut self, _error: wasmtime::Error) -> wasmtime::Result<()> {
        self.table_exhausted = true;
        Ok(())
    }

    fn instances(&self) -> usize {
        MAX_STORE_INSTANCES
    }

    fn tables(&self) -> usize {
        MAX_STORE_TABLES
    }

    fn memories(&self) -> usize {
        MAX_STORE_MEMORIES
    }
}

/// Per-invocation host call and cumulative host-transfer byte budget.
#[derive(Clone, Debug, Default)]
pub struct CallBudget {
    calls: usize,
    call_bytes: usize,
    bytes: usize,
}

impl CallBudget {
    pub fn charge_call(&mut self) -> HostResult<()> {
        if self.calls >= MAX_HOST_CALLS {
            return Err(HostError::new(FaultCode::Limit, "host call count exceeded"));
        }
        self.calls += 1;
        self.call_bytes = 0;
        Ok(())
    }

    pub fn charge_bytes(&mut self, len: usize) -> HostResult<()> {
        let next_call = self
            .call_bytes
            .checked_add(len)
            .filter(|&total| total <= MAX_CALL_BYTES)
            .ok_or_else(|| HostError::new(FaultCode::Limit, "single call byte limit"))?;
        let next = self
            .bytes
            .checked_add(len)
            .filter(|&total| total <= MAX_INVOCATION_BYTES)
            .ok_or_else(|| HostError::new(FaultCode::Limit, "invocation transfer byte limit"))?;
        self.call_bytes = next_call;
        self.bytes = next;
        Ok(())
    }

    /// Bytes the current call may still transfer under both the call and invocation caps.
    pub fn remaining(&self) -> usize {
        let call = MAX_CALL_BYTES.saturating_sub(self.call_bytes);
        call.min(MAX_INVOCATION_BYTES.saturating_sub(self.bytes))
    }

    pub fn calls(&self) -> usize {
        self.calls
    }

    pub fn bytes(&self) -> usize {
        self.bytes
    }
}

/// Deterministic host RNG derived from seed, package, system, tick, stream, and counter.
pub fn deterministic_random(
    seed: u64,
    package: &str,
    system: &str,
    tick: u64,
    stream: u64,
    counter: u64,
) -> u64 {
    let mut hash = Xxh3::new();
    hash.update(b"noumena:rng:1\0");
    hash.update(&seed.to_le_bytes());
    for text in [package, system] {
        hash.update(&(text.len() as u64).to_le_bytes());
        hash.update(text.as_bytes());
    }
    for n in [tick, stream, counter] {
        hash.update(&n.to_le_bytes());
    }
    hash.digest()
}

/// Formats `value` (with its cause chain) into at most [`MAX_DIAGNOSTIC_BYTES`], cut on a
/// character boundary, so guest-chosen names cannot grow host memory through an error message.
pub(crate) fn bounded_text(value: impl fmt::Display) -> String {
    struct Capped(String);
    impl fmt::Write for Capped {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            let room = MAX_DIAGNOSTIC_BYTES - self.0.len();
            if s.len() <= room {
                self.0.push_str(s);
                return Ok(());
            }
            let mut end = room;
            while !s.is_char_boundary(end) {
                end -= 1;
            }
            self.0.push_str(&s[..end]);
            Err(fmt::Error)
        }
    }
    let mut out = Capped(String::new());
    let _ = fmt::write(&mut out, format_args!("{value:#}"));
    out.0
}

#[cfg(test)]
mod tests {
    #[test]
    fn bounded_text_cuts_on_a_character_boundary() {
        assert_eq!(super::bounded_text("short"), "short");
        // One ASCII byte, then two-byte characters: byte 1,024 splits a character.
        let cut = super::bounded_text(format_args!("x{}", "é".repeat(1_000)));
        assert_eq!(cut.len(), super::MAX_DIAGNOSTIC_BYTES - 1);
    }
}
