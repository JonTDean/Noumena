use super::{
    super::{Key, LifeBatch, Population},
    Presentation,
};
use crate::render::slices::Geometry;
use noumena_mod_sdk::schema::InputEvent;
use noumena_server::{Inhabitant, LifeState};
use noumena_world::CHUNK_SIZE_XY;
use std::collections::BTreeMap;

impl Presentation {
    #[cfg(test)]
    pub(in crate::render::life) fn geometry(
        &self,
        key: Key,
        tick: u64,
        population: &Population,
        input: &[InputEvent],
        notice: &mut String,
    ) -> (Geometry, LifeBatch) {
        self.geometry_filtered(key, tick, population, input, (true, true, true), notice)
    }

    pub(in crate::render::life) fn geometry_filtered(
        &self,
        key: Key,
        tick: u64,
        population: &Population,
        input: &[InputEvent],
        filter: (bool, bool, bool),
        notice: &mut String,
    ) -> (Geometry, LifeBatch) {
        let (show_plants, show_animals, show_mod_draws) = filter;
        let mut overrides = BTreeMap::new();
        if show_mod_draws && !self.rules.is_empty() {
            let mut pages: BTreeMap<u32, Vec<&Inhabitant>> = BTreeMap::new();
            for occupant in population.values() {
                pages
                    .entry(occupant.page)
                    .or_default()
                    .push(&occupant.record);
            }
            for records in pages.values() {
                overrides.extend(self.guest_draws(key, tick, records, input, notice));
            }
        }
        let mut mesh = Geometry::default();
        let mut batch = LifeBatch {
            plants: 0,
            grazers: 0,
        };
        let origin = key.0.origin();
        for animals in [false, true] {
            if (!animals && !show_plants) || (animals && !show_animals) {
                continue;
            }
            for record in population
                .values()
                .map(|o| &o.record)
                .filter(|r| matches!(r.kind, LifeState::Animal { .. }) == animals)
            {
                let frame = match record.kind {
                    LifeState::Plant { biomass } => {
                        batch.plants += 1;
                        u16::from(biomass == 0)
                    }
                    LifeState::Animal { resting } => {
                        batch.grazers += 1;
                        if resting { 2 } else { 0 }
                    }
                };
                let tile = i32::from(record.tile);
                let (x, y, appearance, tint, frame) = overrides.get(&record.id).map_or(
                    (
                        tile % CHUNK_SIZE_XY,
                        tile / CHUNK_SIZE_XY,
                        record.appearance,
                        [255; 4],
                        frame,
                    ),
                    |d| {
                        (
                            d.position.x - origin.x,
                            d.position.y - origin.y,
                            d.appearance,
                            d.rgba.to_be_bytes(),
                            d.frame,
                        )
                    },
                );
                for quad in &self.assets[&appearance].quad {
                    let [left, mut top, right, mut bottom] = quad.bounds;
                    if frame == 1 {
                        top = quad.depleted_top.unwrap_or(top);
                    }
                    if frame == 2 {
                        bottom = quad.resting_bottom.unwrap_or(bottom);
                    }
                    let (top, bottom) = (top.min(bottom), top.max(bottom));
                    let rgba = std::array::from_fn(|i| {
                        ((u16::from(quad.rgba[i]) * u16::from(tint[i]) + 127) / 255) as u8
                    });
                    mesh.quad(
                        [
                            x as f32 + left,
                            y as f32 + top,
                            x as f32 + right,
                            y as f32 + bottom,
                        ],
                        rgba,
                    );
                }
            }
        }
        (mesh, batch)
    }
}
