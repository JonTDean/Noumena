//! Records the engine holds natively, accounted in the generic store: each entity counts once
//! however its generic components and external record come and go, and native records filling
//! a quota past its limit refuse only the writes that would add to it.
mod forget;
mod native;
use super::TestPackages;
use noumena_mod_host::{
    package::Registry,
    storage::{ComponentStore, EventLog, NativeChange, Transaction},
};
use noumena_mod_sdk::{
    EntityId, FaultCode, HostResult,
    abi::{Command, MAX_PACKAGE_COMPONENT_BYTES, MAX_SESSION_COMPONENT_BYTES},
};

/// Submits, validates and commits `commands` as one transaction at tick 1.
fn commit(
    store: &mut ComponentStore,
    events: &mut EventLog,
    registry: &Registry,
    commands: &[Command<'_>],
) -> HostResult<Vec<NativeChange>> {
    let mut tx = Transaction::new(1);
    tx.submit(store, events, registry, commands)?;
    let validated = tx.validate(store, events, registry)?;
    Ok(store.commit(validated, events))
}

fn id(raw: u64) -> EntityId {
    EntityId::new(raw).unwrap()
}

#[test]
fn an_external_entity_counts_once_as_components_and_its_record_come_and_go() {
    let pkgs = TestPackages::new();
    let (registry, note) = (pkgs.registry(), pkgs.cid("test.base:note"));
    let (mut store, mut events) = (ComponentStore::new(), EventLog::new(1));
    let plant = pkgs.cid("test.base:plant");
    store.set_native(pkgs.registry(), [plant]).expect("known");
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
    store.account_external(id(5), plant, 40);
    store.account_external(id(6), plant, 40);
    assert_eq!(store.live_entity_count(), 2);
    // A component on a native entity, put again, or the entity accounted again, adds none.
    apply(&mut store, &[put(5)]);
    apply(&mut store, &[put(5)]);
    store.account_external(id(5), plant, 40);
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
    store.account_external(id(7), plant, 40);
    store.account_external(id(8), plant, 40);
    apply(&mut store, &[put(7)]);
    assert_eq!(store.live_entity_count(), 2);
    let despawn = |raw| Command::Despawn { entity: id(raw) };
    apply(&mut store, &[despawn(7), despawn(8)]);
    assert_eq!(store.live_entity_count(), 0);
    assert!(!store.is_live(id(7)) && !store.is_live(id(8)));
}

#[test]
fn native_records_past_a_quota_refuse_only_the_writes_that_add_to_it() {
    let pkgs = TestPackages::new();
    let registry = pkgs.registry();
    let (note, tag) = (pkgs.cid("test.base:note"), pkgs.cid("test.extra:tag"));
    let (mut store, mut events) = (ComponentStore::new(), EventLog::new(1));
    let plant = pkgs.cid("test.base:plant");
    store.set_native(pkgs.registry(), [plant]).expect("known");
    let mut commit = |store: &mut ComponentStore, commands: &[Command<'_>]| {
        commit(store, &mut events, registry, commands)
    };
    let spawn = |component| Command::Spawn {
        component,
        payload: b"x",
    };
    commit(&mut store, &[spawn(note), spawn(tag), spawn(tag)]).expect("under every quota");
    let refused = |result: HostResult<Vec<NativeChange>>| {
        let error = result.unwrap_err();
        assert_eq!(error.code, FaultCode::Limit);
        error.message
    };
    // Native records fill `test.base`'s quota past its limit.
    store.account_external(id(100), plant, MAX_PACKAGE_COMPONENT_BYTES);
    assert!(refused(commit(&mut store, &[spawn(note)])).contains("for test.base"));
    commit(&mut store, &[]).expect("a read-only invocation");
    commit(&mut store, &[spawn(tag)]).expect("another package's quota");
    let free = Command::Remove {
        entity: id(1),
        component: note,
    };
    commit(&mut store, &[free]).expect("freeing storage");
    // And then the whole session's.
    store.account_external(id(200), plant, MAX_SESSION_COMPONENT_BYTES);
    assert!(refused(commit(&mut store, &[spawn(tag)])).contains("session"));
    commit(&mut store, &[]).expect("a read-only invocation");
    commit(&mut store, &[Command::Despawn { entity: id(2) }]).expect("freeing storage");
}

#[test]
fn a_transaction_shows_the_records_it_stages_in_id_order() {
    let pkgs = TestPackages::new();
    let (registry, note) = (pkgs.registry(), pkgs.cid("test.base:note"));
    let (mut store, mut events) = (ComponentStore::new(), EventLog::new(1));
    let spawn = |payload| Command::Spawn {
        component: note,
        payload,
    };
    commit(
        &mut store,
        &mut events,
        registry,
        &[spawn(b"a"), spawn(b"b")],
    )
    .expect("two notes");
    let mut tx = Transaction::new(1);
    let commands = [
        Command::Remove {
            entity: id(2),
            component: note,
        },
        Command::Put {
            entity: id(1),
            component: note,
            payload: b"c",
        },
    ];
    tx.submit(&store, &events, registry, &commands)
        .expect("staged");
    let owned =
        |(entity, payload): (EntityId, Option<&[u8]>)| (entity, payload.map(<[u8]>::to_vec));
    let staged: Vec<_> = tx.staged(note).map(owned).collect();
    assert_eq!(staged, [(id(1), Some(b"c".to_vec())), (id(2), None)]);
    let validated = tx.validate(&store, &events, registry).expect("valid");
    assert!(validated.staged(note).map(owned).eq(staged));
    assert_eq!(validated.staged(pkgs.cid("test.extra:tag")).count(), 0);
}
