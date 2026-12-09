//! Host storage IO for v0.7 multi-world atlas metadata and background world records.

use noumena_mod_sdk::{
    ComponentId, EntityId, Host, HostResult, PlanHost, Query,
    abi::{Command, MAX_RECORDS, Records},
    guest::EventQuery,
    schema::{
        DefinitionKey,
        worlds::{
            BackgroundWorldRecord, GateState, HOME_WORLD_ID, WorldCommand, decode_world_command,
            decode_world_record, encode_world_record,
        },
    },
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug)]
pub struct WorldsCatalog {
    pub atlas_meta: ComponentId,
    pub bg_world: ComponentId,
    pub world_command_topic: u32,
}

impl WorldsCatalog {
    pub fn discover(host: &dyn PlanHost) -> HostResult<Option<Self>> {
        let keys = [
            DefinitionKey::Name("noumena.base:world_atlas_meta".into()),
            DefinitionKey::Name("noumena.base:background_world".into()),
            DefinitionKey::Name("noumena.base:world_command".into()),
        ];
        let defs = host.definitions(&keys)?;
        let Some(atlas_meta) = defs[0].as_ref().map(|d| ComponentId(d.id)) else {
            return Ok(None);
        };
        Ok(Some(Self {
            atlas_meta,
            bg_world: ComponentId(defs[1].as_ref().map_or(0, |d| d.id)),
            world_command_topic: defs[2].as_ref().map_or(0, |d| d.id),
        }))
    }
}

/// Persistent gate progression, discovered word lexicon, and focused world index.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldAtlasMeta {
    pub gate_state: u8,
    pub research_progress: u16,
    pub build_stone: u32,
    pub build_ore: u32,
    pub focused_world: u32,
    pub next_world_id: u32,
    pub discovered_words: Vec<String>,
}

impl Default for WorldAtlasMeta {
    fn default() -> Self {
        Self {
            gate_state: GateState::Unresearched as u8,
            research_progress: 0,
            build_stone: 0,
            build_ore: 0,
            focused_world: HOME_WORLD_ID,
            next_world_id: 1,
            discovered_words: vec!["hearth".into(), "verdant".into(), "iron".into()],
        }
    }
}

pub fn drain_commands(host: &dyn Host, topic: u32, tick: u64) -> HostResult<Vec<WorldCommand>> {
    let Some(prev) = tick.checked_sub(1) else {
        return Ok(Vec::new());
    };
    if topic == 0 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let mut after = 0u32;
    while let Ok(evs) = host.events(EventQuery {
        tick: prev,
        topic: Some(topic),
        after,
        limit: 256,
    }) {
        if evs.is_empty() {
            break;
        }
        let len = evs.len();
        for ev in evs {
            after = ev.sequence;
            if let Some(cmd) = decode_world_command(&ev.payload) {
                out.push(cmd);
            }
        }
        if len < 256 {
            break;
        }
    }
    Ok(out)
}

pub fn load_meta(
    host: &dyn PlanHost,
    comp: ComponentId,
) -> HostResult<(Option<EntityId>, WorldAtlasMeta)> {
    let batch = host.query(Query {
        component: comp,
        after: EntityId::START,
        limit: 4,
        due: None,
        bounds: None,
    })?;
    let records = Records::decode(&batch.bytes)?;
    for rec in records.iter() {
        if let Ok(meta) = postcard::from_bytes::<WorldAtlasMeta>(rec.payload) {
            return Ok((Some(rec.entity), meta));
        }
    }
    Ok((None, WorldAtlasMeta::default()))
}

pub fn load_worlds(
    host: &dyn PlanHost,
    comp: ComponentId,
) -> HostResult<Vec<(EntityId, BackgroundWorldRecord)>> {
    let mut out = Vec::new();
    let mut after = EntityId::START;
    loop {
        let batch = host.query(Query {
            component: comp,
            after,
            limit: 64,
            due: None,
            bounds: None,
        })?;
        let records = Records::decode(&batch.bytes)?;
        for rec in records.iter() {
            if let Some(w) = decode_world_record(rec.payload) {
                out.push((rec.entity, w));
            }
        }
        let Some(next) = batch.next else { break };
        after = next;
    }
    Ok(out)
}

pub fn commit_worlds(
    host: &mut dyn Host,
    cat: &WorldsCatalog,
    meta_id: Option<EntityId>,
    meta: &WorldAtlasMeta,
    updated: &[(EntityId, BackgroundWorldRecord)],
    spawns: &[BackgroundWorldRecord],
) -> HostResult<()> {
    let mut puts: Vec<(ComponentId, EntityId, Vec<u8>)> = Vec::new();
    let mut new_spawns: Vec<(ComponentId, Vec<u8>)> = Vec::new();
    if let Ok(bytes) = postcard::to_stdvec(meta) {
        if let Some(id) = meta_id {
            puts.push((cat.atlas_meta, id, bytes));
        } else {
            new_spawns.push((cat.atlas_meta, bytes));
        }
    }
    for (id, rec) in updated {
        puts.push((cat.bg_world, *id, encode_world_record(rec)));
    }
    for rec in spawns {
        new_spawns.push((cat.bg_world, encode_world_record(rec)));
    }
    if puts.is_empty() && new_spawns.is_empty() {
        return Ok(());
    }
    let mut cmds: Vec<Command<'_>> = Vec::with_capacity(puts.len() + new_spawns.len());
    for (component, entity, payload) in &puts {
        cmds.push(Command::Put {
            entity: *entity,
            component: *component,
            payload,
        });
    }
    for (component, payload) in &new_spawns {
        cmds.push(Command::Spawn {
            component: *component,
            payload,
        });
    }
    for chunk in cmds.chunks(MAX_RECORDS) {
        let _ = host.submit(chunk)?;
    }
    Ok(())
}
