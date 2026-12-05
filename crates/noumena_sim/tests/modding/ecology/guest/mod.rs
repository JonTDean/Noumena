//! A real guest, a WASM component, through the engine's adapter: in one batch it moves, clears
//! and sows base plants, sows a plant of `t.m`'s own species, spawns a generic record and an
//! animal of its own species and moves a base animal onto another's tile, its spawns taking the
//! next IDs of the one space ecology records and mod entities share; then it reads back its own
//! species' staged plants and the base animals on that tile, committed and staged, and keeps
//! what it found.
mod engine;
mod wat;

use super::ecology_app;
use super::writes::plants;
use super::writes::writer::{ANIMAL, PLANT, animal_payload, plant_payload};
use crate::fixtures::Inert;
use crate::package::write_test_mod;
use crate::{status, ticks};
use bevy_app::App;
use noumena_mod_host::package::{PackageSet, Registry};
use noumena_mod_host::runtime::{NativeRule, Runtime, SandboxEngine, SystemStatus};
use noumena_mod_sdk::abi::{Command, Records, encode_commands};
use noumena_mod_sdk::{ComponentId, EntityId, SpeciesId};
use noumena_sim::ecology::{Animal, EcologyState, Plant};
use noumena_sim::{ModRuntime, ModStorage, install_mods};
use std::{collections::BTreeMap, fs, path::Path, path::PathBuf, sync::Arc};

/// An animal component of `t.m`'s own, and its one species.
const HERD: &str = "
[[definitions]]
id = 't.m:herd'
kind = 'component'
schema = { kind = 'animal', version = 1, max_bytes = 61 }

[[definitions]]
id = 't.m:boar'
kind = 'species'
component = 't.m:herd'
appearance = 't.m:bracken_appearance'

[definitions.profile]
name = 't.m:boar'
";

/// The base package and `t.m` with its herd, whose systems are those of `server` if given.
fn roots(dir: &Path, server: Option<Vec<u8>>) -> Vec<PathBuf> {
    let root = write_test_mod(dir);
    let data = fs::read_to_string(root.join("data.toml")).expect("data file");
    fs::write(root.join("data.toml"), data + HERD).expect("data file");
    if let Some(server) = server {
        let manifest = fs::read_to_string(root.join("package.toml")).expect("manifest");
        let manifest = manifest.replacen("data = ", "server = 'server.wasm'\ndata = ", 1);
        fs::write(root.join("package.toml"), manifest).expect("manifest");
        fs::write(root.join("server.wasm"), server).expect("component");
    }
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    vec![base, root]
}

/// Installs the base package, its rules inert, and `t.m` as `guest`.
fn install(app: &mut App, guest: Vec<u8>) {
    let dir = tempfile::tempdir().expect("temp dir");
    let set = PackageSet::load(&roots(dir.path(), Some(guest))).expect("valid package set");
    let natives = BTreeMap::from([("noumena.base".to_owned(), Box::new(Inert) as NativeRule)]);
    let engine = SandboxEngine::new().expect("sandbox engine");
    let runtime = Runtime::from_package_set(&engine, &set, natives).expect("runtime");
    let faults = install_mods(app.world_mut(), runtime, Arc::new(set)).expect("installed");
    assert!(faults.is_empty(), "{faults:?}");
}

fn id(registry: &Registry, name: &str) -> u32 {
    registry.id(name).expect("a definition")
}

/// Records' IDs and bytes.
fn found(bytes: &[u8]) -> Vec<(u64, Vec<u8>)> {
    let records = Records::decode(bytes).expect("records");
    let found = records.iter().map(|r| (r.entity.get(), r.payload.to_vec()));
    found.collect()
}

#[test]
fn a_wasm_guest_writes_and_reads_mixed_records_through_the_adapter() {
    // The same packages but for the server: the installed set gives the same IDs, `t.m`'s names
    // sorting after the base package's.
    let dir = tempfile::tempdir().expect("temp dir");
    let set = PackageSet::load(&roots(dir.path(), None)).expect("valid package set");
    let component = |name| ComponentId(id(set.registry(), name));
    let species = |name| SpeciesId(id(set.registry(), name));
    let mut app = ecology_app();
    let ecology = app.world().resource::<EcologyState>();
    // A plant moves onto the tile of one cleared, another is sown where it stood, and a bracken
    // takes a third plant's place; a boar is born where the first plant stood, a note is
    // spawned, and an animal walks onto another's tile. The fixture is seeded, so the plants a
    // grazer due at tick 1 might eat are known: none of these; and neither animal is due.
    let [(moved, a), (cleared, b), (replaced, c)] = plants(ecology, 1);
    let away = Plant {
        position: b.position,
        ..a
    };
    let bracken = Plant {
        species: species("t.m:bracken"),
        ..c
    };
    let not_due = |(_, animal): &(&u64, &Animal)| animal.next_update > 1;
    let mut idle = ecology.animals().iter().filter(not_due);
    let (&walker, animal) = idle.next().expect("an animal");
    let elsewhere = |(_, other): &(&u64, &Animal)| other.position != animal.position;
    let tile = idle
        .find(elsewhere)
        .expect("another animal elsewhere")
        .1
        .position;
    let walked = Animal {
        position: tile,
        ..*animal
    };
    let boar = Animal {
        species: species("t.m:boar"),
        position: a.position,
        ..*animal
    };
    // The animals on that tile as the guest's batch leaves them: those there, committed, and
    // the walker, staged.
    let mut there: BTreeMap<_, _> = (ecology.animals().iter())
        .filter(|(_, animal)| animal.position == tile)
        .map(|(&id, animal)| (id, animal_payload(animal)))
        .collect();
    assert!(!there.contains_key(&walker), "the walker starts elsewhere");
    there.insert(walker, animal_payload(&walked));
    assert!(there.len() >= 2, "a committed animal beside the staged one");
    // The ecology has issued five IDs no record holds now, as of plants born and dead since
    // mods last ran: the guest's spawns take the IDs after them.
    let issued = ecology.last_id() + 5;
    let new = issued + 1;
    let entity = |raw| EntityId::new(raw).expect("an entity");
    let [plant, fern, herd] = [PLANT, "t.m:fern", "t.m:herd"].map(component);
    let payloads = [&away, &a, &bracken].map(plant_payload);
    let [walked_payload, boar_payload] = [&walked, &boar].map(animal_payload);
    let note = [7; 8];
    let commands = encode_commands(&[
        Command::Remove {
            entity: entity(cleared),
            component: plant,
        },
        Command::Put {
            entity: entity(moved),
            component: plant,
            payload: &payloads[0],
        },
        Command::Spawn {
            component: plant,
            payload: &payloads[1],
        },
        Command::Remove {
            entity: entity(replaced),
            component: plant,
        },
        Command::Spawn {
            component: fern,
            payload: &payloads[2],
        },
        Command::Spawn {
            component: component("t.m:note"),
            payload: &note,
        },
        Command::Spawn {
            component: herd,
            payload: &boar_payload,
        },
        Command::Put {
            entity: entity(walker),
            component: component(ANIMAL),
            payload: &walked_payload,
        },
    ])
    .expect("valid commands");
    let animals = component(ANIMAL).0;
    install(&mut app, wat::writer(&commands, fern.0, animals, tile));
    let mut ecology = app.world_mut().resource_mut::<EcologyState>();
    ecology.reserve_through(issued);
    ticks(&mut app, 1);
    for system in ["t.m:far", "t.m:sow", "t.m:graze"] {
        assert_eq!(
            status(&app, system),
            Some(SystemStatus::Enabled),
            "{system}"
        );
    }
    // The spawns took the next four IDs; the guest read its bracken back as staged, and on the
    // walker's new tile the animals there and the walker.
    let world = app.world();
    let state = world.resource::<ModRuntime>().state().package("t.m");
    let (ids, rest) = state.expect("state").split_at(32);
    let spawned = [new, new + 1, new + 2, new + 3];
    assert_eq!(ids, spawned.map(u64::to_le_bytes).concat());
    let (len, rest) = rest.split_at(4);
    let len = u32::from_le_bytes(len.try_into().unwrap()) as usize;
    let (ferns, animals) = rest.split_at(len);
    assert_eq!(found(ferns), [(new + 1, payloads[2].clone())]);
    assert_eq!(found(animals), there.into_iter().collect::<Vec<_>>());
    // The ecology and the store hold the batch as committed.
    let ecology = world.resource::<EcologyState>();
    let plants = ecology.plants();
    assert_eq!((plants.get(&cleared), plants.get(&replaced)), (None, None));
    assert_eq!(plants.get(&moved), Some(&away));
    let sown = (plants.get(&new), plants.get(&(new + 1)));
    assert_eq!(sown, (Some(&a), Some(&bracken)));
    let animals = ecology.animals();
    let moved = (animals.get(&walker), animals.get(&(new + 3)));
    assert_eq!(moved, (Some(&walked), Some(&boar)));
    let storage = &world.resource::<ModStorage>().components;
    let note_id = component("t.m:note");
    assert_eq!(storage.get(note_id, entity(new + 2)), Some(&note[..]));
}
