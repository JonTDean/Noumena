use super::{EcologyPage, Inhabitant, LIFE_PAGE_SIZE, LifeState};
use crate::protocol::{
    ServerMessage,
    region::{Region, Slice},
};
use noumena_sim::ecology::{AnimalActivity, EcologyState};
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord};
use std::{
    collections::{BTreeSet, VecDeque},
    sync::mpsc::Sender,
};

const WORK_PER_UPDATE: usize = 16;

#[derive(Default)]
pub(in crate::protocol) struct LifeStream {
    waiting: VecDeque<Slice>,
    queued: BTreeSet<Slice>,
    populated: BTreeSet<Slice>,
    serial: u64,
    active: Option<Snapshot>,
}

struct Snapshot {
    slice: Slice,
    tick: u64,
    occupants: Vec<Inhabitant>,
    offset: usize,
}

impl LifeStream {
    pub fn retain(&mut self, bounds: Option<Region>) {
        let keep = |s: &Slice| bounds.is_some_and(|r| r.contains(*s));
        self.waiting.retain(keep);
        self.queued.retain(keep);
        self.populated.retain(keep);
        if self.active.as_ref().is_some_and(|s| !keep(&s.slice)) {
            self.active = None;
        }
    }

    pub fn queue(&mut self, slice: Slice) {
        if self.queued.insert(slice) {
            self.waiting.push_back(slice);
        }
    }

    /// A projection is frozen only when its FIFO entry reaches the head. Subsequent edits
    /// requeue the key at the tail, including while its previous pages are still in flight.
    pub fn send(&mut self, world: &bevy_ecs::world::World, tx: &Sender<ServerMessage>) -> usize {
        for used in 0..WORK_PER_UPDATE {
            if self.active.is_none() {
                let Some(slice) = self.waiting.pop_front() else {
                    return used;
                };
                self.queued.remove(&slice);
                let result = project(
                    world.resource(),
                    super::catalog::packages(world).registry(),
                    slice,
                );
                let occupants = match result {
                    Ok(occupants) => occupants,
                    Err(error) => {
                        let _ = tx.send(ServerMessage::CommandRejected(error));
                        continue;
                    }
                };
                if occupants.is_empty() {
                    if !self.populated.remove(&slice) {
                        continue;
                    }
                } else {
                    self.populated.insert(slice);
                }
                self.serial = self
                    .serial
                    .checked_add(1)
                    .expect("ecology stream serial exhausted");
                self.active = Some(Snapshot {
                    slice,
                    tick: world.resource::<noumena_core::SimTick>().get(),
                    occupants,
                    offset: 0,
                });
            }
            let snapshot = self.active.as_mut().expect("active snapshot");
            let end = (snapshot.offset + LIFE_PAGE_SIZE).min(snapshot.occupants.len());
            let last = end == snapshot.occupants.len();
            let _ = tx.send(ServerMessage::EcologyPage(EcologyPage {
                coord: snapshot.slice.coord(),
                level: snapshot.slice.level,
                serial: self.serial,
                tick: snapshot.tick,
                offset: snapshot.offset as u32,
                last,
                occupants: snapshot.occupants[snapshot.offset..end].to_vec(),
            }));
            snapshot.offset = end;
            if last {
                self.active = None;
            }
        }
        WORK_PER_UPDATE
    }
}

fn project(
    state: &EcologyState,
    registry: &noumena_mod_host::package::Registry,
    slice: Slice,
) -> Result<Vec<Inhabitant>, String> {
    let coord = slice.coord();
    let tile = |p| (ChunkCoord::local_index(p) % (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize) as u16;
    let inhabitant = |id, position, species, kind| {
        let (species, appearance) = registry
            .presentation_ids(species)
            .ok_or_else(|| format!("unknown public appearance for entity {id}"))?;
        Ok(Inhabitant {
            id,
            tile: tile(position),
            species,
            appearance,
            kind,
        })
    };
    state
        .plants_on(coord, slice.level)
        .map(|(id, p)| {
            inhabitant(
                id,
                p.position,
                p.species,
                LifeState::Plant { biomass: p.biomass },
            )
        })
        .chain(state.animals_on(coord, slice.level).map(|(id, a)| {
            inhabitant(
                id,
                a.position,
                a.species,
                LifeState::Animal {
                    resting: a.activity == AnimalActivity::Resting,
                },
            )
        }))
        .collect()
}
