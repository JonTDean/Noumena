//! Container destruction safety, perishable freshness decay, and crop harvesting (`T09`).

use super::{EconomyState, SerLoc};
use noumena_mod_sdk::{
    Coord,
    schema::settlement::{TICKS_PER_DAY, economy::LotLocation},
};

impl EconomyState {
    /// Destroying a container safely drops its contents onto ground tiles (zero lost goods).
    pub fn destroy_container(&mut self, cid: u64) -> Option<[i32; 3]> {
        let c = self.containers.remove(&cid)?;
        for lot in self.lots.values_mut() {
            if lot.location == SerLoc::Container(cid) {
                lot.location = SerLoc::Ground(c.location);
                lot.revision += 1;
            }
        }
        Some(c.location)
    }

    /// Advances perishable freshness by `dt` ticks (`validation.md` §2: cooling `<=5°C` halves loss).
    pub fn step_freshness(&mut self, dt: u64) {
        for lot in self.lots.values_mut() {
            let life_days: u64 = match lot.definition.as_str() {
                "noumena.base:raw_grain" | "noumena.base:raw_beans" => 3,
                "noumena.base:cooked_meal" => 2,
                "noumena.base:preserved_food" => 30,
                _ => continue,
            };
            let cooled = matches!(lot.location, SerLoc::Container(cid) if self.containers.get(&cid).is_some_and(|c| c.cooled));
            let denom = (life_days * TICKS_PER_DAY) / 1000 * if cooled { 2 } else { 1 };
            let total = u64::from(lot.decay_rem) + dt;
            let loss = (total / denom.max(1)) as u16;
            lot.decay_rem = (total % denom.max(1)) as u16;
            if loss > 0 {
                lot.freshness = lot.freshness.saturating_sub(loss);
                if lot.freshness == 0 {
                    lot.definition = "noumena.base:waste".into();
                    lot.freshness = 1000;
                    lot.revision += 1;
                    self.total_spoiled += u64::from(lot.quantity);
                }
            }
        }
    }

    /// Harvests a grown crop plot once and resets growth; repeated harvest before regrowth yields 0.
    pub fn harvest_crop(&mut self, coord: [i32; 3]) -> u32 {
        let Some(plot) = self.crops.get_mut(&coord) else {
            return 0;
        };
        if plot.growth_permille < 1000 {
            return 0;
        }
        let qty = plot.yield_qty;
        let def = plot.crop_def.clone();
        plot.growth_permille = 0;
        self.spawn_lot_raw(
            &def,
            qty,
            LotLocation::Ground(Coord {
                x: coord[0],
                y: coord[1],
                z: coord[2],
            }),
        );
        *self.total_produced.entry(def).or_default() += u64::from(qty);
        qty
    }
}
