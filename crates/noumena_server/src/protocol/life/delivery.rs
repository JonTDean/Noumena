use super::{EcologyPage, Inhabitant, LIFE_PAGE_SIZE, LifeKind};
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
    pub fn send(&mut self, state: &EcologyState, tx: &Sender<ServerMessage>) -> usize {
        for used in 0..WORK_PER_UPDATE {
            if self.active.is_none() {
                let Some(slice) = self.waiting.pop_front() else {
                    return used;
                };
                self.queued.remove(&slice);
                let occupants = project(state, slice);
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

fn project(state: &EcologyState, slice: Slice) -> Vec<Inhabitant> {
    let coord = slice.coord();
    let tile = |p| (ChunkCoord::local_index(p) % (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize) as u16;
    state
        .plants_on(coord, slice.level)
        .map(|(id, p)| Inhabitant {
            id,
            tile: tile(p.position),
            kind: LifeKind::MeadowGrass { biomass: p.biomass },
        })
        .chain(
            state
                .animals_on(coord, slice.level)
                .map(|(id, a)| Inhabitant {
                    id,
                    tile: tile(a.position),
                    kind: LifeKind::MeadowGrazer {
                        resting: a.activity == AnimalActivity::Resting,
                    },
                }),
        )
        .collect()
}
