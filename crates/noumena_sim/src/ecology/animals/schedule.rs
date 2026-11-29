use super::{Animal, AnimalActivity, EcologyState, Herd};
use crate::ecology::{AnimalNavigation, EcologyConfig, RequestedView};
use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_world::{ChunkCoord, WorldGen};

impl Animal {
    fn account(&mut self, t: u64) {
        let elapsed = u32::try_from(t - self.last_accounted).unwrap_or(u32::MAX);
        self.age_ticks = self.age_ticks.saturating_add(elapsed);
        self.hunger = self.hunger.saturating_add(elapsed);
        self.fatigue = if self.activity == AnimalActivity::Resting {
            self.fatigue.saturating_sub(elapsed.saturating_mul(4))
        } else {
            self.fatigue.saturating_add(elapsed)
        };
        self.last_accounted = t;
    }

    fn resting(&mut self) -> bool {
        if self.fatigue >= 384 || (self.activity == AnimalActivity::Resting && self.fatigue > 0) {
            self.activity = AnimalActivity::Resting;
            true
        } else {
            if self.activity == AnimalActivity::Resting {
                self.activity = AnimalActivity::Wandering;
            }
            false
        }
    }
}

impl Herd {
    pub(super) fn leave(&mut self, c: ChunkCoord) {
        let count = self.density.get_mut(&c).expect("inhabited chunk");
        *count -= 1;
        if *count == 0 {
            self.density.remove(&c);
        }
    }
}

pub(in crate::ecology) fn update(
    tick: Res<SimTick>,
    view: Res<RequestedView>,
    mut state: ResMut<EcologyState>,
    mut maps: ResMut<AnimalNavigation>,
    config: Res<EcologyConfig>,
    generator: Res<WorldGen>,
) {
    let t = tick.get() + 1;
    let mut due = Vec::new();
    while state.herd.due.first().is_some_and(|(when, _)| *when <= t) {
        due.push(state.herd.due.pop_first().unwrap().1);
    }
    due.sort_unstable();
    for id in due {
        let mut a = state.herd.records[&id];
        let c = ChunkCoord::of(a.position);
        a.account(t);
        if a.age_ticks >= 4608 || a.hunger >= 1536 {
            state.herd.index.remove(id);
            state.herd.leave(c);
            state.herd.records.remove(&id);
            continue;
        }
        if !a.resting() {
            let map = maps.0.get_mut(&c).expect("due animal navigation prepared");
            state.forage(map, &mut a, id, &config, generator.seed, t);
        }
        a.next_update = t.saturating_add(if view.active(ChunkCoord::of(a.position)) {
            4
        } else {
            64
        });
        state.herd.due.insert((a.next_update, id));
        state.herd.records.insert(id, a);
    }
}
