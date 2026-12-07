use super::{MAX_COMMANDS, Reader, append};
use crate::{ComponentId, Coord, EntityId, HostError, HostResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command<'a> {
    Spawn {
        component: ComponentId,
        payload: &'a [u8],
    },
    Despawn {
        entity: EntityId,
    },
    Put {
        entity: EntityId,
        component: ComponentId,
        payload: &'a [u8],
    },
    Remove {
        entity: EntityId,
        component: ComponentId,
    },
    /// Writes the packed tile `tile` at `position`, a tile in a chunk of the footprint the
    /// system declared as it planned. Bits, from least significant: material 12, shape 4,
    /// liquid kind 2, liquid depth 3, flags 11. The material must be one the world holds and
    /// the shape one it knows; a liquid depth only with water, and water only with a depth;
    /// magma and the flags are reserved and must be clear. Anything else refuses the batch.
    /// Outside a planned tick's run, as a package initializes, terrain is unavailable. A refused
    /// write, like any refused batch, faults its system, or as it initializes its package.
    Terrain {
        position: Coord,
        tile: u32,
    },
    Event {
        topic: u32,
        payload: &'a [u8],
    },
}

fn decode_one<'a>(r: &mut Reader<'a>) -> HostResult<Command<'a>> {
    Ok(match r.array::<1>()?[0] {
        1 => Command::Spawn {
            component: ComponentId(r.u32()?),
            payload: r.payload()?,
        },
        2 => Command::Despawn { entity: r.id()? },
        3 => Command::Put {
            entity: r.id()?,
            component: ComponentId(r.u32()?),
            payload: r.payload()?,
        },
        4 => Command::Remove {
            entity: r.id()?,
            component: ComponentId(r.u32()?),
        },
        5 => Command::Terrain {
            position: r.coord()?,
            tile: r.u32()?,
        },
        6 => Command::Event {
            topic: r.u32()?,
            payload: r.payload()?,
        },
        _ => return Err(HostError::malformed("command tag")),
    })
}
#[derive(Debug)]
pub struct Commands<'a> {
    body: Reader<'a>,
    count: usize,
}
impl<'a> Commands<'a> {
    pub fn decode(bytes: &'a [u8]) -> HostResult<Self> {
        let mut r = Reader::frame(bytes, b"NC01")?;
        let count = r.count(MAX_COMMANDS)?;
        let body = r;
        for _ in 0..count {
            decode_one(&mut r)?;
        }
        r.end()?;
        Ok(Self { body, count })
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Command<'a>> {
        let mut r = self.body;
        (0..self.count).map(move |_| decode_one(&mut r).expect("validated command frame"))
    }
}
pub fn encode_commands(commands: &[Command<'_>]) -> HostResult<Vec<u8>> {
    if commands.len() > MAX_COMMANDS {
        return Err(HostError::limit("command count"));
    }
    let mut out = b"NC01".to_vec();
    out.extend((commands.len() as u32).to_le_bytes());
    for &command in commands {
        match command {
            Command::Spawn { component, payload } => {
                append(&mut out, &[1])?;
                put_payload(&mut out, component.0, payload)?;
            }
            Command::Despawn { entity } => put_entity(&mut out, 2, entity)?,
            Command::Put {
                entity,
                component,
                payload,
            } => {
                put_entity(&mut out, 3, entity)?;
                put_payload(&mut out, component.0, payload)?;
            }
            Command::Remove { entity, component } => {
                put_entity(&mut out, 4, entity)?;
                append(&mut out, &component.0.to_le_bytes())?;
            }
            Command::Terrain { position, tile } => {
                append(&mut out, &[5])?;
                for v in [position.x, position.y, position.z] {
                    append(&mut out, &v.to_le_bytes())?;
                }
                append(&mut out, &tile.to_le_bytes())?;
            }
            Command::Event { topic, payload } => {
                append(&mut out, &[6])?;
                put_payload(&mut out, topic, payload)?;
            }
        }
    }
    Ok(out)
}
fn put_entity(out: &mut Vec<u8>, tag: u8, entity: EntityId) -> HostResult<()> {
    EntityId::new(entity.get())?;
    append(out, &[tag])?;
    append(out, &entity.get().to_le_bytes())
}
/// The length `encode_commands` produces, computed without encoding: what a host charges for
/// commands that arrive already typed.
pub fn commands_wire_len(commands: &[Command<'_>]) -> usize {
    let body: usize = (commands.iter())
        .map(|command| match command {
            Command::Spawn { payload, .. } | Command::Event { payload, .. } => 9 + payload.len(),
            Command::Despawn { .. } => 9,
            Command::Put { payload, .. } => 17 + payload.len(),
            Command::Remove { .. } => 13,
            Command::Terrain { .. } => 17,
        })
        .fold(0, usize::saturating_add);
    body.saturating_add(8)
}
fn put_payload(out: &mut Vec<u8>, key: u32, bytes: &[u8]) -> HostResult<()> {
    let size = u32::try_from(bytes.len()).map_err(|_| HostError::limit("command payload"))?;
    append(out, &key.to_le_bytes())?;
    append(out, &size.to_le_bytes())?;
    append(out, bytes)
}
