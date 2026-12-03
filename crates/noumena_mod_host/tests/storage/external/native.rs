//! Components the engine holds: their records commit to the engine, accounted once against
//! the quotas, and stage like any other, with generic components beside them.
use super::{commit, id};
use crate::{TestPackages, sample_plant};
use noumena_mod_host::storage::{ComponentStore, EventLog, NativeChange, RECORD_OVERHEAD_BYTES};
use noumena_mod_sdk::{
    ComponentId, Coord, EntityId, FaultCode,
    abi::Command,
    schema::{Activity, Animal},
};

/// A store over `t.base`'s packages with its plant and animal components declared native.
pub(super) fn native_store(
    pkgs: &TestPackages,
) -> (ComponentStore, EventLog, ComponentId, ComponentId) {
    let (plant, animal) = (pkgs.cid("test.base:plant"), pkgs.cid("test.base:animal"));
    let mut store = ComponentStore::new();
    store
        .set_native(pkgs.registry(), [plant, animal])
        .expect("known");
    (store, EventLog::new(1), plant, animal)
}

fn grazer(pkgs: &TestPackages) -> [u8; 61] {
    let position = Coord { x: 1, y: 0, z: 1 };
    let species = pkgs.sid("test.base:grazer");
    let (hunger, fatigue, age_ticks, reproduce_after) = (0, 0, 0, 0);
    let (activity, last_accounted, next_update) = (Activity::Wandering, 1, 9);
    let animal = Animal {
        species,
        position,
        hunger,
        fatigue,
        age_ticks,
        reproduce_after,
        activity,
        last_accounted,
        next_update,
    };
    animal.encode().expect("a valid animal")
}

fn change(component: ComponentId, entity: EntityId, payload: Option<&[u8]>) -> NativeChange {
    let payload = payload.map(<[u8]>::to_vec);
    NativeChange {
        component,
        entity,
        payload,
    }
}

#[test]
fn native_records_commit_to_the_engine_accounted_once_beside_generic_ones() {
    let pkgs = TestPackages::new();
    let (registry, note) = (pkgs.registry(), pkgs.cid("test.base:note"));
    let (mut store, mut events, plant, _) = native_store(&pkgs);
    let grass = pkgs.sid("test.base:grass");
    let (young, grown) = (sample_plant(grass, 1, 9), sample_plant(grass, 2, 9));
    let mut apply = |store: &mut ComponentStore, commands: &[Command<'_>]| {
        commit(store, &mut events, registry, commands).expect("committed")
    };
    let plant_bytes = RECORD_OVERHEAD_BYTES + 40;
    let spawned = apply(
        &mut store,
        &[Command::Spawn {
            component: plant,
            payload: &young,
        }],
    );
    let e = id(1);
    assert_eq!(spawned, [change(plant, e, Some(&young))]);
    assert_eq!(store.get(plant, e), None, "never stored here");
    assert_eq!(store.external_component(e), Some(plant));
    assert_eq!(
        (store.live_entity_count(), store.session_bytes()),
        (1, plant_bytes)
    );
    // Replacing it charges nothing more; a generic component joins it.
    let put = Command::Put {
        entity: e,
        component: plant,
        payload: &grown,
    };
    let tag = Command::Put {
        entity: e,
        component: note,
        payload: b"n",
    };
    assert_eq!(
        apply(&mut store, &[put, tag]),
        [change(plant, e, Some(&grown))]
    );
    let both = plant_bytes + RECORD_OVERHEAD_BYTES + 1;
    assert_eq!(
        (store.live_entity_count(), store.session_bytes()),
        (1, both)
    );
    // Removing the native record leaves the entity to its generic component, and back.
    let remove = Command::Remove {
        entity: e,
        component: plant,
    };
    assert_eq!(apply(&mut store, &[remove]), [change(plant, e, None)]);
    assert_eq!(store.external_component(e), None);
    assert_eq!(
        (store.live_entity_count(), store.session_bytes()),
        (1, both - plant_bytes)
    );
    apply(
        &mut store,
        &[Command::Put {
            entity: e,
            component: plant,
            payload: &young,
        }],
    );
    // A despawn takes both, refunding both.
    assert_eq!(
        apply(&mut store, &[Command::Despawn { entity: e }]),
        [change(plant, e, None)]
    );
    assert_eq!((store.live_entity_count(), store.session_bytes()), (0, 0));
    assert!(!store.is_live(e) && store.get(note, e).is_none());
}

#[test]
fn an_entity_holds_one_native_record_and_may_trade_it_in_one_transaction() {
    let pkgs = TestPackages::new();
    let (registry, note) = (pkgs.registry(), pkgs.cid("test.base:note"));
    let (mut store, mut events, plant, animal) = native_store(&pkgs);
    let (young, grazer) = (
        sample_plant(pkgs.sid("test.base:grass"), 1, 9),
        grazer(&pkgs),
    );
    let e = id(1);
    let setup = [
        Command::Spawn {
            component: plant,
            payload: &young,
        },
        Command::Put {
            entity: e,
            component: note,
            payload: b"n",
        },
    ];
    commit(&mut store, &mut events, registry, &setup).expect("a tagged plant");
    let become_animal = Command::Put {
        entity: e,
        component: animal,
        payload: &grazer,
    };
    let refused = commit(&mut store, &mut events, registry, &[become_animal]).unwrap_err();
    assert_eq!(refused.code, FaultCode::InvalidTransition);
    // A bare plant's entity ends with its record, so nothing more may touch it.
    let bare = id(2);
    let lone = Command::Spawn {
        component: plant,
        payload: &young,
    };
    commit(&mut store, &mut events, registry, &[lone]).expect("a bare plant");
    let uproot = Command::Remove {
        entity: bare,
        component: plant,
    };
    let tag = Command::Put {
        entity: bare,
        component: note,
        payload: b"n",
    };
    let refused = commit(&mut store, &mut events, registry, &[uproot, tag]).unwrap_err();
    assert_eq!(refused.code, FaultCode::InvalidId, "a stale entity");
    let missing = Command::Remove {
        entity: e,
        component: animal,
    };
    let refused = commit(&mut store, &mut events, registry, &[missing]).unwrap_err();
    assert_eq!(
        refused.code,
        FaultCode::InvalidTransition,
        "no animal to remove"
    );
    // Its tag keeps it live while it trades its plant for an animal. The removal comes first,
    // though the animal component sorts first, so the trade holds.
    let trade = [
        Command::Remove {
            entity: e,
            component: plant,
        },
        become_animal,
    ];
    let changes = commit(&mut store, &mut events, registry, &trade).expect("traded");
    assert_eq!(
        changes,
        [change(plant, e, None), change(animal, e, Some(&grazer))]
    );
    assert_eq!(store.external_component(e), Some(animal));
    // The traded entity, and the bare plant the refused transaction left standing.
    let traded = RECORD_OVERHEAD_BYTES + 61 + RECORD_OVERHEAD_BYTES + 1;
    let bytes = traded + RECORD_OVERHEAD_BYTES + 40;
    let counts = (store.live_entity_count(), store.session_bytes());
    assert_eq!(counts, (2, bytes));
}
