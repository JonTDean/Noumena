//! Warcraft III tactical direct unit orders and Calling-specific Hero Abilities.

use crate::pawns::{
    PawnsCatalog,
    jobs::work::{SHAPE_FLOOR, SHAPE_SOLID, pack_tile, tile_shape},
    state::{
        ActiveJob, PawnRecord,
        world_objects::{BlueprintRecord, ColonyMetaRecord, DesignationEntry},
    },
};
use noumena_mod_sdk::{
    Coord, EntityId, Host, HostResult,
    abi::Command,
    schema::{HeroAbilityKind, ItemKind, PawnAction, TacticalOrder},
};

#[allow(clippy::too_many_arguments)]
pub fn apply_order(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    entity: u64,
    order: TacticalOrder,
    pawns: &mut [(EntityId, PawnRecord)],
    meta: &mut ColonyMetaRecord,
    blueprints: &mut Vec<(EntityId, BlueprintRecord)>,
    tick: u64,
) -> HostResult<()> {
    if let TacticalOrder::Rally(pos) = order {
        meta.rally_point = Some(pos);
    }
    let Some(idx) = pawns.iter().position(|(id, _)| id.get() == entity) else {
        return Ok(());
    };
    match order {
        TacticalOrder::HeroAbility(ability, target) => {
            trigger_hero_ability(host, cat, idx, ability, target, pawns, meta, tick)?;
        }
        TacticalOrder::Build(pos, structure) => {
            let bp_id = if let Some((id, _)) = blueprints.iter().find(|(_, b)| b.pos == pos) {
                id.get()
            } else {
                let bp = BlueprintRecord::new(pos, structure);
                let payload = bp.encode();
                let r = host.submit(&[Command::Spawn {
                    component: cat.blueprint,
                    payload: &payload,
                }])?;
                let id = r.spawned.first().copied().map_or(0, EntityId::get);
                if let Some(&eid) = r.spawned.first() {
                    blueprints.push((eid, bp));
                }
                id
            };
            let pawn = &mut pawns[idx].1;
            pawn.job = if bp_id > 0 {
                Some(ActiveJob::BuildBlueprint(bp_id, pos))
            } else {
                Some(ActiveJob::OrderBuild(pos, structure))
            };
            pawn.job_progress = 0;
        }
        TacticalOrder::Gather(pos) => {
            if !meta.designations.iter().any(|d| d.pos == pos) && meta.designations.len() < 120 {
                meta.designations.push(DesignationEntry {
                    pos,
                    kind: 0,
                    reserved_by: entity,
                    lease_until: tick + 60,
                });
            }
            pawns[idx].1.job = Some(ActiveJob::OrderGather(pos));
            pawns[idx].1.job_progress = 0;
        }
        other => {
            let origin = pawns[idx].1.pos;
            pawns[idx].1.job = PawnRecord::from_order(other, origin);
            pawns[idx].1.job_progress = 0;
            if matches!(other, TacticalOrder::Stop | TacticalOrder::Hold) {
                pawns[idx].1.action = PawnAction::Idle;
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn trigger_hero_ability(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    idx: usize,
    ability: HeroAbilityKind,
    target: Coord,
    pawns: &mut [(EntityId, PawnRecord)],
    meta: &mut ColonyMetaRecord,
    _tick: u64,
) -> HostResult<()> {
    if pawns[idx].1.ability_cd > 0 {
        return Ok(());
    }
    pawns[idx].1.ability_cd = 24;
    pawns[idx].1.action = PawnAction::Cast;
    meta.ability_pulses = meta.ability_pulses.saturating_add(1);
    let caster_pos = pawns[idx].1.pos;
    match ability {
        HeroAbilityKind::SurveyPulse => {
            for (_, p) in pawns.iter_mut() {
                p.needs[3] = p.needs[3].saturating_sub(300);
            }
        }
        HeroAbilityKind::DeepStrike => {
            if host.world()?.extent.contains(target)
                && let Ok(tiles) = host.terrain(&[target])
                && tiles
                    .first()
                    .copied()
                    .is_some_and(|t| tile_shape(t) == SHAPE_SOLID)
            {
                let _ = host.submit(&[Command::Terrain {
                    position: target,
                    tile: pack_tile(cat.floor_mat, SHAPE_FLOOR),
                }]);
                pawns[idx].1.inventory[ItemKind::Stone as usize] =
                    pawns[idx].1.inventory[ItemKind::Stone as usize].saturating_add(4);
            }
        }
        HeroAbilityKind::ArcaneMend => {
            for (_, p) in pawns.iter_mut() {
                if (p.pos.x - caster_pos.x).abs() + (p.pos.y - caster_pos.y).abs() <= 8 {
                    p.health = 100;
                    p.needs[1] = p.needs[1].saturating_sub(350);
                }
            }
        }
        HeroAbilityKind::BountifulHarvest => {
            pawns[idx].1.inventory[ItemKind::Rations as usize] =
                pawns[idx].1.inventory[ItemKind::Rations as usize].saturating_add(4);
            pawns[idx].1.inventory[ItemKind::Timber as usize] =
                pawns[idx].1.inventory[ItemKind::Timber as usize].saturating_add(4);
        }
        HeroAbilityKind::InspiringBanner => {
            for (_, p) in pawns.iter_mut() {
                if (p.pos.x - caster_pos.x).abs() + (p.pos.y - caster_pos.y).abs() <= 10 {
                    p.mood = p.mood.saturating_add(15).min(100);
                }
            }
        }
    }
    let mut payload = Vec::with_capacity(21);
    payload.extend_from_slice(&pawns[idx].0.get().to_le_bytes());
    payload.push(ability as u8);
    payload.extend_from_slice(&target.x.to_le_bytes());
    payload.extend_from_slice(&target.y.to_le_bytes());
    payload.extend_from_slice(&target.z.to_le_bytes());
    let _ = host.submit(&[Command::Event {
        topic: cat.hero_ability_topic,
        payload: &payload,
    }]);
    Ok(())
}
