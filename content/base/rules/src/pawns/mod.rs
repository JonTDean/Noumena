//! Base game v0.4 pawn, dual-mode control, and job systems built strictly over `noumena_mod_sdk`.

pub mod control;
mod io;
pub mod jobs;
pub mod state;

use io::{
    commit_diff, load_blueprints, load_items, load_meta, load_pawns, load_zones, plan_footprint,
};
use noumena_mod_sdk::{
    Chunk, ComponentId, Coord, Host, HostResult, PlanHost,
    schema::{DefinitionKey, DefinitionKind},
};
use state::{
    PawnRecord,
    needs::{tick_needs, update_relationships},
};

#[derive(Clone, Copy, Debug)]
pub struct PawnsCatalog {
    pub pawn: ComponentId,
    pub pawn_appearance: ComponentId,
    pub item_stack: ComponentId,
    pub blueprint: ComponentId,
    pub zone: ComponentId,
    pub colony_meta: ComponentId,
    pub player_command_topic: u32,
    pub hero_ability_topic: u32,
    pub wall_mat: u16,
    pub floor_mat: u16,
}

impl PawnsCatalog {
    pub fn discover(host: &dyn PlanHost) -> HostResult<Option<Self>> {
        let keys = [
            DefinitionKey::Name("noumena.base:pawn".into()),
            DefinitionKey::Name("noumena.base:pawn_appearance".into()),
            DefinitionKey::Name("noumena.base:item_stack".into()),
            DefinitionKey::Name("noumena.base:blueprint".into()),
            DefinitionKey::Name("noumena.base:zone".into()),
            DefinitionKey::Name("noumena.base:colony_meta".into()),
            DefinitionKey::Name("noumena.base:player_command".into()),
            DefinitionKey::Name("noumena.base:hero_ability".into()),
            DefinitionKey::Name("noumena.base:granite".into()),
            DefinitionKey::Name("noumena.base:soil".into()),
        ];
        let defs = host.definitions(&keys)?;
        let Some(pawn) = defs[0].as_ref().map(|d| ComponentId(d.id)) else {
            return Ok(None);
        };
        let wall_mat = defs[8]
            .as_ref()
            .and_then(|d| match d.kind {
                DefinitionKind::Material { packed_index } => Some(packed_index),
                _ => None,
            })
            .unwrap_or(1);
        let floor_mat = defs[9]
            .as_ref()
            .and_then(|d| match d.kind {
                DefinitionKind::Material { packed_index } => Some(packed_index),
                _ => None,
            })
            .unwrap_or(wall_mat);
        Ok(Some(Self {
            pawn,
            pawn_appearance: ComponentId(defs[1].as_ref().map_or(0, |d| d.id)),
            item_stack: ComponentId(defs[2].as_ref().map_or(0, |d| d.id)),
            blueprint: ComponentId(defs[3].as_ref().map_or(0, |d| d.id)),
            zone: ComponentId(defs[4].as_ref().map_or(0, |d| d.id)),
            colony_meta: ComponentId(defs[5].as_ref().map_or(0, |d| d.id)),
            player_command_topic: defs[6].as_ref().map_or(0, |d| d.id),
            hero_ability_topic: defs[7].as_ref().map_or(0, |d| d.id),
            wall_mat,
            floor_mat,
        }))
    }
}

pub fn plan_pawns(host: &dyn PlanHost) -> HostResult<Vec<Chunk>> {
    let Some(cat) = PawnsCatalog::discover(host)? else {
        return Ok(Vec::new());
    };
    plan_footprint(host, &cat)
}

pub(super) fn peek_pos(bytes: &[u8]) -> Option<Coord> {
    if bytes.len() < 16 {
        return None;
    }
    Some(Coord {
        x: i32::from_le_bytes(bytes[4..8].try_into().ok()?),
        y: i32::from_le_bytes(bytes[8..12].try_into().ok()?),
        z: i32::from_le_bytes(bytes[12..16].try_into().ok()?),
    })
}

pub fn run_pawns(host: &mut dyn Host) -> HostResult<()> {
    let Some(cat) = PawnsCatalog::discover(host)? else {
        return Ok(());
    };
    let tick = host.context()?.tick;
    let mut pawns = load_pawns(host, cat.pawn)?;
    let (meta_id, mut meta) = load_meta(host, cat.colony_meta)?;
    let mut blueprints = load_blueprints(host, cat.blueprint)?;
    let mut items = load_items(host, cat.item_stack)?;
    let orig_pawns = pawns.clone();
    let orig_meta = meta.clone();
    let orig_bps = blueprints.clone();
    let orig_items = items.clone();

    control::process_commands(
        host,
        &cat,
        tick,
        &mut pawns,
        &mut meta,
        &mut blueprints,
        &mut items,
    )?;
    for (id, p) in &mut pawns {
        if p.job.is_some() || id.get().wrapping_add(tick).is_multiple_of(16) {
            tick_needs(p, tick);
        }
    }
    if tick.is_multiple_of(32) && pawns.len() >= 2 && pawns.len() <= 64 {
        let mut rel_buf: Vec<(u64, PawnRecord)> =
            pawns.iter().map(|(id, p)| (id.get(), p.clone())).collect();
        update_relationships(&mut rel_buf, tick);
        for ((_, dst), (_, src)) in pawns.iter_mut().zip(rel_buf) {
            dst.relationships = src.relationships;
        }
    }

    commit_diff(
        host,
        &cat,
        meta_id,
        &orig_meta,
        &meta,
        &orig_pawns,
        &pawns,
        &orig_bps,
        &blueprints,
        &orig_items,
        &items,
    )
}

pub fn run_jobs(host: &mut dyn Host) -> HostResult<()> {
    let Some(cat) = PawnsCatalog::discover(host)? else {
        return Ok(());
    };
    let tick = host.context()?.tick;
    let mut pawns = load_pawns(host, cat.pawn)?;
    if pawns.is_empty() {
        return Ok(());
    }
    let (meta_id, mut meta) = load_meta(host, cat.colony_meta)?;
    let mut blueprints = load_blueprints(host, cat.blueprint)?;
    let mut items = load_items(host, cat.item_stack)?;
    let zones = load_zones(host, cat.zone)?;
    let orig_pawns = pawns.clone();
    let orig_meta = meta.clone();
    let orig_bps = blueprints.clone();
    let orig_items = items.clone();

    jobs::run_jobs(
        host,
        &cat,
        tick,
        &mut pawns,
        &mut meta,
        &mut blueprints,
        &mut items,
        &zones,
    )?;
    commit_diff(
        host,
        &cat,
        meta_id,
        &orig_meta,
        &meta,
        &orig_pawns,
        &pawns,
        &orig_bps,
        &blueprints,
        &orig_items,
        &items,
    )
}
