use super::MAX_CALL_BYTES;
use crate::{EntityId, HostError, HostResult};

/// Reads via checked slice splits, including on wasm32.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reader<'a>(pub &'a [u8]);
impl<'a> Reader<'a> {
    pub fn frame(bytes: &'a [u8], magic: &[u8; 4]) -> HostResult<Self> {
        if bytes.len() > MAX_CALL_BYTES {
            return Err(HostError::limit("call bytes"));
        }
        let mut r = Self(bytes);
        if r.take(4)? != magic {
            return Err(HostError::malformed("frame version or kind"));
        }
        Ok(r)
    }
    #[inline]
    pub fn take(&mut self, n: usize) -> HostResult<&'a [u8]> {
        let (part, rest) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| HostError::malformed("truncated field"))?;
        self.0 = rest;
        Ok(part)
    }
    pub fn array<const N: usize>(&mut self) -> HostResult<[u8; N]> {
        Ok(self.take(N)?.try_into().expect("fixed-size slice"))
    }
    pub fn u32(&mut self) -> HostResult<u32> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    pub fn coord(&mut self) -> HostResult<crate::Coord> {
        Ok(crate::Coord {
            x: i32::from_le_bytes(self.array()?),
            y: i32::from_le_bytes(self.array()?),
            z: i32::from_le_bytes(self.array()?),
        })
    }
    pub fn id(&mut self) -> HostResult<EntityId> {
        EntityId::new(u64::from_le_bytes(self.array()?))
    }
    pub fn payload(&mut self) -> HostResult<&'a [u8]> {
        let len = self.u32()? as usize;
        self.take(len)
    }
    pub fn count(&mut self, max: usize) -> HostResult<usize> {
        let n = self.u32()? as usize;
        if n > max {
            Err(HostError::limit("frame count"))
        } else {
            Ok(n)
        }
    }
    pub fn end(self) -> HostResult<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(HostError::malformed("trailing frame bytes"))
        }
    }
}
pub(crate) fn append(out: &mut Vec<u8>, data: &[u8]) -> HostResult<()> {
    if data.len() > MAX_CALL_BYTES - out.len() {
        return Err(HostError::limit("call bytes"));
    }
    out.extend_from_slice(data);
    Ok(())
}
