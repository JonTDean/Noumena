//! Batched embarkation spawning helpers for Lone Founder, Colony Charter, and 1k-scale runs.

use super::{PawnRecord, world_objects::ColonyMetaRecord};
use crate::pawns::PawnsCatalog;
use noumena_mod_sdk::{Coord, EntityId, Host, HostResult, abi::Command};

pub struct PendingFounder {
    pub pos: Coord,
    pub calling: u8,
    pub is_hero: bool,
    pub skills: [u8; 5],
    pub name: String,
    pub appearance_blob: Vec<u8>,
}

/// Spawns all queued founders using chunked `host.submit` batches to stay well within host call caps.
pub fn spawn_founders(
    host: &mut dyn Host,
    cat: &PawnsCatalog,
    meta: &mut ColonyMetaRecord,
    pawns: &mut Vec<(EntityId, PawnRecord)>,
    pending: Vec<PendingFounder>,
    tick: u64,
) -> HostResult<()> {
    const CHUNK: usize = 512;
    let mut records: Vec<(PawnRecord, bool, Vec<u8>)> = pending
        .into_iter()
        .map(|f| {
            let rec = PawnRecord::new_founder(f.pos, f.calling, f.is_hero, f.skills, f.name, tick);
            (rec, f.is_hero, f.appearance_blob)
        })
        .collect();
    let mut offset = 0;
    while offset < records.len() {
        let end = (offset + CHUNK).min(records.len());
        let encoded: Vec<Vec<u8>> = records[offset..end]
            .iter()
            .map(|(rec, _, _)| rec.encode())
            .collect();
        let spawn_cmds: Vec<Command<'_>> = encoded
            .iter()
            .map(|payload| Command::Spawn {
                component: cat.pawn,
                payload,
            })
            .collect();
        let receipt = host.submit(&spawn_cmds)?;
        let mut appearance_puts: Vec<(EntityId, &[u8])> = Vec::new();
        for (i, &entity) in receipt.spawned.iter().enumerate() {
            let (rec, is_hero, blob) = &records[offset + i];
            if *is_hero || meta.avatar_entity == 0 {
                meta.avatar_entity = entity.get();
            }
            if !blob.is_empty() {
                appearance_puts.push((entity, blob.as_slice()));
            }
            pawns.push((entity, rec.clone()));
        }
        if !appearance_puts.is_empty() {
            let put_cmds: Vec<Command<'_>> = appearance_puts
                .iter()
                .map(|&(entity, payload)| Command::Put {
                    entity,
                    component: cat.pawn_appearance,
                    payload,
                })
                .collect();
            let _ = host.submit(&put_cmds)?;
        }
        offset = end;
    }
    records.clear();
    Ok(())
}
