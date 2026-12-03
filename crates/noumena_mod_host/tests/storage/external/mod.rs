//! Records the engine holds natively, accounted in the generic store: each entity counts once
//! however its generic components and external record come and go.
use super::TestPackages;
use noumena_mod_host::{
    package::Registry,
    storage::{ComponentStore, EventLog, Transaction},
};
use noumena_mod_sdk::{EntityId, HostResult, abi::Command};

/// Submits, validates and commits `commands` as one transaction at tick 1.
fn commit(
    store: &mut ComponentStore,
    events: &mut EventLog,
    registry: &Registry,
    commands: &[Command<'_>],
) -> HostResult<()> {
    let mut tx = Transaction::new(1);
    tx.submit(store, events, registry, commands)?;
    let validated = tx.validate(store, events, registry)?;
    store.commit(validated, events);
    Ok(())
}

fn id(raw: u64) -> EntityId {
    EntityId::new(raw).unwrap()
}

#[test]
fn an_external_entity_counts_once_as_components_and_its_record_come_and_go() {
    let pkgs = TestPackages::new();
    let (registry, note) = (pkgs.registry(), pkgs.cid("test.base:note"));
    let (mut store, mut events) = (ComponentStore::new(), EventLog::new(1));
    let mut apply = |store: &mut ComponentStore, commands: &[Command<'_>]| {
        commit(store, &mut events, registry, commands).expect("committed");
    };
    let put = |raw| Command::Put {
        entity: id(raw),
        component: note,
        payload: b"n",
    };
    let remove = |raw| Command::Remove {
        entity: id(raw),
        component: note,
    };
    store.account_external("test.base", id(5), 40);
    store.account_external("test.base", id(6), 40);
    store
        .insert_external("test.base", id(6), 40)
        .expect("the same owner");
    assert_eq!(store.live_entity_count(), 2);
    // A component on a native entity, or accounting it again, adds no entity.
    apply(&mut store, &[put(5)]);
    store.account_external("test.base", id(5), 40);
    assert_eq!(store.live_entity_count(), 2);
    // Its last component gone, its record still counts it.
    apply(&mut store, &[put(6)]);
    apply(&mut store, &[remove(6)]);
    assert_eq!(store.live_entity_count(), 2);
    // Without its record, its component still counts it, and then nothing does.
    store.remove_external(id(5));
    assert_eq!(store.live_entity_count(), 2);
    apply(&mut store, &[remove(5)]);
    assert_eq!(store.live_entity_count(), 1);
    store.remove_external(id(6));
    assert_eq!(store.live_entity_count(), 0);
    // A despawn takes a native entity's record, and its components if it has any.
    store.account_external("test.base", id(7), 40);
    store.account_external("test.base", id(8), 40);
    apply(&mut store, &[put(7)]);
    assert_eq!(store.live_entity_count(), 2);
    let despawn = |raw| Command::Despawn { entity: id(raw) };
    apply(&mut store, &[despawn(7), despawn(8)]);
    assert_eq!(store.live_entity_count(), 0);
    assert!(!store.is_live(id(7)) && !store.is_live(id(8)));
}
