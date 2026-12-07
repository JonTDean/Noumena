use super::*;
use noumena_core::SimTick;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reloaded {
    pub tick: u64,
    pub content: u128,
}

pub fn reload_packages(world: &mut World, expected: Option<u128>) -> Result<Reloaded, String> {
    if !cfg!(debug_assertions) {
        return Err("reload requires a development build".into());
    }
    let roots = world
        .get_resource::<super::super::PackageRoots>()
        .ok_or("missing package configuration")?;
    let selected = noumena_sim::base_packages(&roots.0).map_err(|e| e.to_string())?;
    let content = selected.content_identity();
    if let Some(client) = expected
        && client != content
    {
        return Err(format!(
            "package mismatch: client {client:032x}, server {content:032x}"
        ));
    }
    session::reload_code(world, selected)?;
    Ok(Reloaded {
        tick: world.resource::<SimTick>().get(),
        content,
    })
}
