//! Incremental room detection (`T05`): 4,096-cell/tick budget, stable Room ID split/merge,
//! doors as boundaries (open or closed), stairs as vertical portals, roof occlusion, exterior cap.

mod flood;

use noumena_mod_sdk::{
    Coord, EntityId,
    schema::settlement::{
        Revision, RoomId,
        places::{BuildingRecord, RoomEnvironment, RoomRecord, RoomStatus},
    },
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const DEFAULT_REBUILD_BUDGET: u32 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CellKind {
    Open,
    Wall,
    Door { open: bool },
    Stair { to_z: i32 },
}

/// Persisted incremental spatial map & room index for one settlement world.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RoomIndex {
    pub next_room_id: u64,
    pub region_revision: u64,
    pub cells: BTreeMap<(i32, i32, i32), CellKind>,
    pub roofs: BTreeSet<(i32, i32, i32)>,
    pub dirty_seeds: VecDeque<(i32, i32, i32)>,
    pub rooms: BTreeMap<u64, RoomData>,
    pub tile_to_room: BTreeMap<(i32, i32, i32), u64>,
    pub cells_visited_last: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomData {
    pub id: u64,
    pub level: i32,
    pub region_revision: u64,
    pub tiles: Vec<(i32, i32, i32)>,
    pub sheltered: bool,
    pub status: u8,
    pub assigned_use: Option<String>,
    pub assigned_household: Option<u64>,
    pub public_access: bool,
    pub temp_tenths_c: i16,
    pub light: u16,
    pub noise: u16,
    pub comfort: u16,
}

impl RoomData {
    #[must_use]
    pub fn to_sdk(&self) -> RoomRecord {
        let status = match self.status {
            1 => RoomStatus::Rebuilding,
            2 => RoomStatus::NeedsReview,
            3 => RoomStatus::Exterior,
            _ => RoomStatus::Settled,
        };
        RoomRecord {
            id: RoomId(self.id),
            level: self.level,
            region_revision: Revision(self.region_revision),
            tiles: self
                .tiles
                .iter()
                .map(|&(x, y, z)| Coord { x, y, z })
                .collect(),
            sheltered: self.sheltered,
            status,
            assigned_use: self.assigned_use.as_ref().map(|d| {
                noumena_mod_sdk::schema::settlement::places::RoomUse {
                    definition: d.clone(),
                    public_fallback: self.public_access,
                }
            }),
            assigned_household: self
                .assigned_household
                .and_then(|id| EntityId::new(id).ok()),
            assigned_pawns: Vec::new(),
            public_access: self.public_access,
            environment: RoomEnvironment {
                temp_tenths_c: self.temp_tenths_c,
                light: self.light,
                noise: self.noise,
                comfort: self.comfort,
            },
        }
    }
}

impl RoomIndex {
    pub fn set_cell(&mut self, c: (i32, i32, i32), kind: CellKind) {
        let prev = self.cells.insert(c, kind);
        // Opening/closing a door preserves room boundaries and room IDs (`contracts.md` §5).
        if matches!(
            (prev, kind),
            (Some(CellKind::Door { .. }), CellKind::Door { .. })
        ) {
            return;
        }
        self.region_revision += 1;
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            self.dirty_seeds.push_back((c.0 + dx, c.1 + dy, c.2));
        }
    }

    pub fn set_roof(&mut self, c: (i32, i32, i32), roofed: bool) {
        if roofed {
            self.roofs.insert(c);
        } else {
            self.roofs.remove(&c);
        }
        self.region_revision += 1;
        if let Some(&rid) = self.tile_to_room.get(&c)
            && let Some(room) = self.rooms.get_mut(&rid)
        {
            room.sheltered = room.tiles.iter().all(|t| self.roofs.contains(t));
            room.region_revision = self.region_revision;
        }
    }

    /// Rebuilds dirty regions up to `budget` visited cells/tick with stable split/merge Room IDs.
    pub fn rebuild(&mut self, buildings: &[BuildingRecord], budget: u32) -> u32 {
        let mut visited = 0u32;
        let mut seen_this_tick = BTreeSet::new();
        while visited < budget {
            let Some(seed) = self.dirty_seeds.pop_front() else {
                break;
            };
            if seen_this_tick.contains(&seed) || !self.is_interior_passable(seed) {
                continue;
            }
            let (tiles, exterior, steps) = self.flood_room(seed, (budget - visited) as usize);
            visited = visited.saturating_add(steps as u32);
            for &t in &tiles {
                seen_this_tick.insert(t);
            }
            if exterior || tiles.is_empty() {
                for t in tiles {
                    if let Some(old_id) = self.tile_to_room.remove(&t)
                        && let Some(r) = self.rooms.get_mut(&old_id)
                    {
                        r.tiles.retain(|x| *x != t);
                        if r.tiles.is_empty() {
                            self.rooms.remove(&old_id);
                        }
                    }
                }
                continue;
            }
            self.commit_component(tiles, buildings);
        }
        self.cells_visited_last = visited;
        visited
    }
}
