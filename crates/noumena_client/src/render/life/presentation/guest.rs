//! Translate one public page and apply each guest's draw list only after validating its
//! complete output. Entity IDs and instance coordinates come from this frozen slice.
use super::{super::Key, Presentation};
use bevy::prelude::*;
use noumena_mod_sdk::{
    Coord, EntityId, SpeciesId,
    schema::{Draw, InputEvent, Instance},
};
use noumena_server::{Inhabitant, LifeState};
use noumena_world::CHUNK_SIZE_XY;
use std::collections::BTreeMap;

pub(crate) fn pointer_input(buttons: Option<&ButtonInput<MouseButton>>) -> Vec<InputEvent> {
    let mut events = Vec::new();
    if let Some(buttons) = buttons {
        for (kind, button) in [(1, MouseButton::Left), (2, MouseButton::Right)] {
            for (value, changed) in [
                (1, buttons.just_pressed(button)),
                (0, buttons.just_released(button)),
            ] {
                if changed {
                    events.push(InputEvent {
                        kind,
                        value,
                        position: None,
                    });
                }
            }
        }
    }
    events
}

fn instance(record: &Inhabitant, (coord, level): Key) -> Instance {
    let origin = coord.origin();
    let tile = i32::from(record.tile);
    let position = Coord {
        x: origin.x + tile % CHUNK_SIZE_XY,
        y: origin.y + tile / CHUNK_SIZE_XY,
        z: level,
    };
    let state = match record.kind {
        LifeState::Plant { biomass } => {
            let [lo, hi] = biomass.to_le_bytes();
            vec![0, lo, hi]
        }
        LifeState::Animal { resting } => vec![1, u8::from(resting)],
    };
    Instance {
        entity: EntityId::new(record.id).expect("validated public entity"),
        species: SpeciesId(record.species),
        appearance: record.appearance,
        position,
        state,
    }
}

impl Presentation {
    pub(in crate::render::life) fn guest_draws(
        &self,
        key: Key,
        tick: u64,
        records: &[&Inhabitant],
        input: &[InputEvent],
        notice: &mut String,
    ) -> BTreeMap<u64, Draw> {
        let mut output = BTreeMap::new();
        if self.rules.is_empty() {
            return output;
        }
        let instances: Vec<_> = records.iter().map(|r| instance(r, key)).collect();
        for (id, guest) in &self.rules {
            let result = guest
                .invoke_present(id, "present", tick, &instances, input)
                .map_err(|error| error.to_string())
                .and_then(|draws| {
                    self.validate_draws(key, records, &draws)?;
                    Ok(draws)
                });
            match result {
                Ok(draws) => output.extend(draws.into_iter().map(|draw| (draw.entity.get(), draw))),
                Err(error) => *notice = format!("{id} presentation: {error}"),
            }
        }
        output
    }

    fn validate_draws(
        &self,
        (coord, level): Key,
        records: &[&Inhabitant],
        draws: &[Draw],
    ) -> Result<(), String> {
        if draws.len() > records.len() {
            return Err("more draws than public instances".into());
        }
        let origin = coord.origin();
        let mut drawn = std::collections::BTreeSet::new();
        for draw in draws {
            let id = draw.entity.get();
            let index = records
                .binary_search_by_key(&id, |r| r.id)
                .map_err(|_| format!("entity {id} outside the public page"))?;
            if !drawn.insert(id) {
                return Err(format!("duplicate draw for {id}"));
            }
            if !self.assets.contains_key(&draw.appearance) {
                return Err(format!("unknown appearance {}", draw.appearance));
            }
            let valid_frame = match records[index].kind {
                LifeState::Plant { .. } => matches!(draw.frame, 0 | 1),
                LifeState::Animal { .. } => matches!(draw.frame, 0 | 2),
            };
            if !valid_frame {
                return Err(format!("invalid presentation frame {}", draw.frame));
            }
            let within = |value, start| {
                (0..i64::from(CHUNK_SIZE_XY)).contains(&(i64::from(value) - i64::from(start)))
            };
            if draw.position.z != level
                || !within(draw.position.x, origin.x)
                || !within(draw.position.y, origin.y)
            {
                return Err(format!("entity {id} drawn outside its subscribed slice"));
            }
        }
        Ok(())
    }
}
