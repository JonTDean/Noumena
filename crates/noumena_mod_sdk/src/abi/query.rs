use super::{MAX_RECORDS, Reader, append};
use crate::{ComponentId, EntityId, HostError, HostResult};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record<'a> {
    pub entity: EntityId,
    pub payload: &'a [u8],
}

#[inline]
fn record<'a>(r: &mut Reader<'a>) -> HostResult<Record<'a>> {
    // ID and length are adjacent in NQ01. Check their combined header once.
    let Some((header, rest)) = r.0.split_at_checked(12) else {
        // An available invalid ID precedes the error for a truncated length.
        r.id()?;
        return Err(HostError::malformed("truncated field"));
    };
    r.0 = rest;
    let id = u64::from_le_bytes(header[..8].try_into().expect("eight-byte ID"));
    let size = u32::from_le_bytes(header[8..].try_into().expect("four-byte length"));
    Ok(Record {
        entity: EntityId::new(id)?,
        payload: r.take(size as usize)?,
    })
}

/// Validated view of ordered records borrowing the original contiguous batch.
#[derive(Debug)]
pub struct Records<'a> {
    pub component: ComponentId,
    pub version: u32,
    body: Reader<'a>,
    count: usize,
}
impl<'a> Records<'a> {
    pub fn decode(bytes: &'a [u8]) -> HostResult<Self> {
        let mut r = Reader::frame(bytes, b"NQ01")?;
        let component = ComponentId(r.u32()?);
        let version = r.u32()?;
        let count = r.count(MAX_RECORDS)?;
        let body = r;
        let mut previous = EntityId::START;
        for _ in 0..count {
            let entity = record(&mut r)?.entity;
            if entity <= previous {
                return Err(HostError::malformed("record ordering"));
            }
            previous = entity;
        }
        r.end()?;
        Ok(Self {
            component,
            version,
            count,
            body,
        })
    }
    #[inline]
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Record<'a>> {
        let mut r = self.body;
        (0..self.count).map(move |_| record(&mut r).expect("validated record frame"))
    }
}
pub fn encode_records(
    component: ComponentId,
    version: u32,
    records: &[Record<'_>],
) -> HostResult<Vec<u8>> {
    if records.len() > MAX_RECORDS {
        return Err(HostError::limit("record count"));
    }
    let mut out = b"NQ01".to_vec();
    for value in [component.0, version, records.len() as u32] {
        out.extend(value.to_le_bytes());
    }
    let mut previous = EntityId::START;
    for rec in records {
        EntityId::new(rec.entity.get())?;
        if rec.entity <= previous {
            return Err(HostError::malformed("record ordering"));
        }
        previous = rec.entity;
        let size =
            u32::try_from(rec.payload.len()).map_err(|_| HostError::limit("record payload"))?;
        append(&mut out, &rec.entity.get().to_le_bytes())?;
        append(&mut out, &size.to_le_bytes())?;
        append(&mut out, rec.payload)?;
    }
    Ok(out)
}
