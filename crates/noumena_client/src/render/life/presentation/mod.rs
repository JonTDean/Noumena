//! Only immutable package content and public presentation inputs enter the native client.
mod geometry;
mod guest;
use crate::{ClientModStatus, LocalServerHandle};
use bevy::prelude::*;
pub(super) use guest::pointer_input;
use noumena_mod_host::{
    package::{Appearance, PackageSet},
    runtime::{CompiledClientMod, SandboxEngine},
};
use noumena_server::{ClientMessage, ReloadRequestId, ServerMessage};
use std::{collections::BTreeMap, path::PathBuf};

pub(crate) struct Presentation {
    pub(super) assets: BTreeMap<u32, Appearance>,
    pub(super) rules: Vec<(String, CompiledClientMod)>,
    pub(crate) packages: PackageSet,
    pub(crate) materials: Vec<noumena_world::MaterialDef>,
    content: u128,
}

impl Presentation {
    pub(crate) fn validate(&self, page: &noumena_server::EcologyPage) -> Result<(), String> {
        use noumena_mod_sdk::{SpeciesId, schema::SchemaKind};
        use noumena_server::LifeState;
        if page.occupants.len() > noumena_server::LIFE_PAGE_SIZE {
            return Err("oversized ecology page".into());
        }
        for record in &page.occupants {
            let species = self
                .packages
                .registry()
                .species(SpeciesId(record.species))
                .ok_or_else(|| format!("unknown presentation species {}", record.species))?;
            let expected = match record.kind {
                LifeState::Plant { .. } => SchemaKind::Plant,
                LifeState::Animal { .. } => SchemaKind::Animal,
            };
            if species.appearance != record.appearance || species.schema.kind != expected {
                return Err(format!(
                    "incompatible presentation reference for entity {}",
                    record.id
                ));
            }
        }
        Ok(())
    }

    fn open(paths: &[PathBuf]) -> Result<Self, String> {
        let packages = noumena_sim::base_packages(paths).map_err(|e| e.to_string())?;
        let assets = packages.appearance_catalog()?;
        let engine = SandboxEngine::new().map_err(|e| e.to_string())?;
        let rules = CompiledClientMod::for_packages(&engine, &packages)?;
        let materials = noumena_server::package_materials(&packages);
        Ok(Self {
            assets,
            rules,
            materials,
            content: packages.content_identity(),
            packages,
        })
    }
}

#[derive(Resource)]
pub(crate) struct ClientMods {
    paths: Vec<PathBuf>,
    active: Result<Presentation, String>,
    staged: Option<(ReloadRequestId, Presentation)>,
    matched: bool,
}

impl Default for ClientMods {
    fn default() -> Self {
        // A standalone renderer starts with the shipped catalog. Connected clients wait for
        // the server announcement before accepting any public snapshots.
        Self {
            matched: true,
            ..Self::configured(Vec::new())
        }
    }
}

impl ClientMods {
    pub(crate) fn configured(paths: Vec<PathBuf>) -> Self {
        Self {
            active: Presentation::open(&paths),
            paths,
            staged: None,
            matched: false,
        }
    }

    pub(crate) fn current(&self) -> Option<&Presentation> {
        self.matched.then(|| self.active.as_ref().ok()).flatten()
    }

    pub(crate) fn accept_content(&mut self, server: u128) -> Result<(), String> {
        self.matched = false;
        let client = self.active.as_ref().map_err(Clone::clone)?.content;
        if server != client {
            return Err(format!(
                "package mismatch: client {client:032x}, server {server:032x}; check the selected mod paths"
            ));
        }
        self.matched = true;
        Ok(())
    }

    fn stage(&mut self, server: &LocalServerHandle) -> Result<(), String> {
        if !cfg!(debug_assertions) {
            return Err("reload requires a development build".into());
        }
        if self.staged.is_some() {
            return Err("package reload already pending".into());
        }
        let candidate = Presentation::open(&self.paths)?;
        let request = ReloadRequestId::allocate();
        server
            .send(ClientMessage::ReloadMods {
                request,
                expected_content: candidate.content,
                refresh_view: !self.matched,
            })
            .map_err(|_| "server disconnected")?;
        self.staged = Some((request, candidate));
        Ok(())
    }

    pub(crate) fn receive(
        &mut self,
        messages: Vec<ServerMessage>,
        mut status: Mut<ClientModStatus>,
    ) -> Vec<ServerMessage> {
        let mut out = Vec::with_capacity(messages.len());
        for message in messages {
            match &message {
                ServerMessage::WorldReset { content, .. } => {
                    let accepted = self.accept_content(*content);
                    if let Err(error) = accepted {
                        status.0.clone_from(&error);
                        out.push(ServerMessage::CommandRejected(error));
                    }
                }
                ServerMessage::ReloadResult { request, result } => {
                    let staged = self
                        .staged
                        .take_if(|(id, _)| id == request)
                        .map(|(_, candidate)| candidate);
                    match result {
                        Ok(done) => {
                            if let Some(candidate) = staged.filter(|c| c.content == done.content) {
                                self.active = Ok(candidate);
                            }
                            let accepted = self.accept_content(done.content);
                            status.0 = accepted.map_or_else(
                                |e| e,
                                |()| format!("Reloaded packages at tick {}", done.tick),
                            );
                        }
                        Err(error) => status.0 = format!("Reload rejected: {error}"),
                    }
                }
                ServerMessage::CommandRejected(error) => status.0.clone_from(error),
                ServerMessage::ChunkSlice { .. }
                | ServerMessage::SliceDelta { .. }
                | ServerMessage::EcologyPage(_)
                    if !self.matched =>
                {
                    continue;
                }
                _ => {}
            }
            out.push(message);
        }
        out
    }
}

/// The same operation as F5 in the native window. The server decides at its next tick boundary.
pub fn request_mod_reload(world: &mut World) -> Result<(), String> {
    let result =
        world.resource_scope(|world, mut mods: Mut<ClientMods>| mods.stage(world.resource()));
    let mut status = world.resource_mut::<ClientModStatus>();
    status.0 = match &result {
        Ok(()) => "Reloading packages…".into(),
        Err(e) => format!("Reload rejected: {e}"),
    };
    result
}

pub(crate) fn reload_shortcut(world: &mut World) {
    if world
        .get_resource::<ButtonInput<KeyCode>>()
        .is_some_and(|keys| keys.just_pressed(KeyCode::F5))
    {
        let _ = request_mod_reload(world);
    }
}
