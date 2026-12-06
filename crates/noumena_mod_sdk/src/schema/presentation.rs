use crate::{
    Chunk, Coord, EntityId, HostError, HostResult,
    abi::{MAX_FOOTPRINT_CHUNKS, MAX_RECORDS, Reader},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Draw {
    pub entity: EntityId,
    pub position: Coord,
    pub appearance: u32,
    pub rgba: u32,
    pub frame: u16,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    pub entity: EntityId,
    pub species: crate::SpeciesId,
    pub appearance: u32,
    pub position: Coord,
    pub state: Vec<u8>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputEvent {
    pub kind: u32,
    pub value: i32,
    pub position: Option<Coord>,
}

fn frame(magic: &[u8; 4], count: usize, width: usize, max: usize) -> HostResult<Vec<u8>> {
    if count > max {
        return Err(HostError::limit("output count"));
    }
    // Both call sites use a fixed width <= 30 with count <= 4096.
    let mut bytes = Vec::with_capacity(8 + count * width);
    bytes.extend(magic);
    bytes.extend((count as u32).to_le_bytes());
    Ok(bytes)
}
fn body<'a>(
    bytes: &'a [u8],
    magic: &[u8; 4],
    width: usize,
    max: usize,
) -> HostResult<(Reader<'a>, usize)> {
    let mut r = Reader::frame(bytes, magic)?;
    let count = r.count(max)?;
    if r.0.len() != count * width {
        return Err(HostError::malformed("output frame length"));
    }
    Ok((r, count))
}
pub fn encode_draws(draws: &[Draw]) -> HostResult<Vec<u8>> {
    let mut bytes = frame(b"ND01", draws.len(), 30, MAX_RECORDS)?;
    for draw in draws {
        bytes.extend(EntityId::new(draw.entity.get())?.get().to_le_bytes());
        for v in [draw.position.x, draw.position.y, draw.position.z] {
            bytes.extend(v.to_le_bytes());
        }
        bytes.extend(draw.appearance.to_le_bytes());
        bytes.extend(draw.rgba.to_le_bytes());
        bytes.extend(draw.frame.to_le_bytes());
    }
    Ok(bytes)
}
pub fn decode_draws(bytes: &[u8]) -> HostResult<Vec<Draw>> {
    let (mut r, count) = body(bytes, b"ND01", 30, MAX_RECORDS)?;
    (0..count)
        .map(|_| {
            Ok(Draw {
                entity: r.id()?,
                position: r.coord()?,
                appearance: r.u32()?,
                rgba: r.u32()?,
                frame: u16::from_le_bytes(r.array()?),
            })
        })
        .collect()
}
pub fn encode_footprint(chunks: &[Chunk]) -> HostResult<Vec<u8>> {
    let mut bytes = frame(b"NF01", chunks.len(), 12, MAX_FOOTPRINT_CHUNKS)?;
    if chunks.windows(2).any(|w| w[0] >= w[1]) {
        return Err(HostError::malformed("footprint order"));
    }
    for c in chunks {
        for v in [c.x, c.y, c.z] {
            bytes.extend(v.to_le_bytes());
        }
    }
    Ok(bytes)
}
/// The length `encode_footprint` produces for `chunks` chunks, computed without encoding.
pub fn footprint_wire_len(chunks: usize) -> usize {
    chunks.saturating_mul(12).saturating_add(8)
}
pub fn decode_footprint(bytes: &[u8]) -> HostResult<Vec<Chunk>> {
    let (mut r, count) = body(bytes, b"NF01", 12, MAX_FOOTPRINT_CHUNKS)?;
    let mut chunks = Vec::with_capacity(count);
    for _ in 0..count {
        let Coord { x, y, z } = r.coord()?;
        let c = Chunk { x, y, z };
        if chunks.last().is_some_and(|last| *last >= c) {
            return Err(HostError::malformed("footprint order"));
        }
        chunks.push(c);
    }
    Ok(chunks)
}
