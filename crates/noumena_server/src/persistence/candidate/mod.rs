//! The live server is touched only after the complete candidate has passed admission.
use super::{CameraAnchor, read_sleep};
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_mod_host::package::PackageSet;
use noumena_save::SaveReader;
use noumena_sim::{
    SimSpeed, ViewChunks,
    ecology::{
        AnimalNavigation,
        persistence::{restore, restore_session},
    },
    world::modding::session,
};
use noumena_world::{ChunkStore, MaterialDef, from_save_indexed_with_progress};
use std::{path::Path, sync::Arc};

pub(super) fn materials(set: &PackageSet) -> Vec<MaterialDef> {
    set.registry()
        .materials()
        .map(|(id, m)| MaterialDef {
            id: id.to_owned(),
            name: m.name.clone(),
            color: m.color,
            solid: m.solid,
            hardness: m.hardness,
            permeable: m.permeable,
        })
        .collect()
}

pub(super) fn load(
    world: &mut World,
    path: &Path,
    mut set: PackageSet,
    mut progress: impl FnMut(u32, u32),
) -> Result<(IVec3, u32, u32), String> {
    let mut reader = SaveReader::open(path).map_err(|e| e.to_string())?;
    let session = reader.take_session();
    let legacy = reader.take_ecology();
    let speed = SimSpeed::from_u8(reader.header().speed).ok_or("invalid saved speed")?;
    let sleep = reader.liquid_sleep().to_vec();
    if let Some((_, mods)) = &session {
        set.admit_saved_packages(&mods.packages)?;
        if !mods.packages.iter().any(|p| p.id == "noumena.base") {
            return Err("save is missing the base package identity".into());
        }
        set.restore_names(&mods.names).map_err(|e| e.to_string())?;
    } else {
        set.restore_names(&[]).map_err(|e| e.to_string())?;
    }
    let defs = materials(&set);
    let mut last = None;
    let mut loaded = from_save_indexed_with_progress(reader, &defs, |done, total| {
        if let Some((previous, count)) = last.replace((done, total)) {
            progress(previous, count);
        }
    })
    .map_err(|e| e.to_string())?;
    let (_, total) = last.unwrap_or((0, 0));
    for def in defs {
        loaded.registry.register(def).map_err(|e| e.to_string())?;
    }
    let liquid = read_sleep(&sleep, &loaded.store)?;
    let view = loaded.view;
    let tick = loaded.tick;
    let (state, config, tier, mods, grass) = match session {
        Some((data, mods)) => {
            let grass = mods.grass_override;
            session::apply_grass(&mut set, grass)?;
            let (state, config, tier) = restore_session(
                data,
                mods.last_id,
                grass,
                set.registry(),
                &loaded.world_gen,
                tick,
            )?;
            (state, config, tier, Some(mods), grass)
        }
        None => {
            let (state, config, tier) = restore(
                legacy.ok_or("missing legacy ecology")?,
                &loaded.world_gen,
                tick,
            )?;
            let grass = Some(session::grass_settings(&config));
            session::apply_grass(&mut set, grass)?;
            (state, config, tier, None, grass)
        }
    };
    let mut candidate =
        session::candidate_world(loaded.world_gen, loaded.registry, loaded.store, tick, speed);
    candidate.insert_resource(state);
    candidate.insert_resource(config);
    candidate.insert_resource(tier);
    let set = Arc::new(set);
    match mods {
        Some(envelope) => session::restore_mods(&mut candidate, set, envelope)?,
        None => session::initialize_session(&mut candidate, set, grass)?,
    }
    session::admit_resume(&mut candidate)?;
    let checked = candidate.resource::<ChunkStore>().payload_reads() as u32;
    publish(world, candidate, liquid);
    world.insert_resource(CameraAnchor(Some(view)));
    crate::protocol::reset_stream(world);
    Ok((view, checked, total))
}

pub(super) fn publish(world: &mut World, candidate: World, liquid: noumena_liquid::LiquidState) {
    session::publish_candidate(world, candidate);
    world.remove_resource::<noumena_sim::WorldReadError>();
    world.insert_resource(AnimalNavigation::default());
    world.insert_resource(liquid);
    world.resource_mut::<ViewChunks>().0.clear();
}
