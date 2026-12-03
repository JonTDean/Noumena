//! A record the engine removes on its own, as when an animal eats a plant, takes its entity
//! with it: the entity's generic components go too, each refunded.
use super::{commit, id, native::native_store};
use crate::TestPackages;
use noumena_mod_host::storage::RECORD_OVERHEAD_BYTES;
use noumena_mod_sdk::abi::Command;

#[test]
fn a_record_the_engine_removes_takes_its_entity_and_generic_components() {
    let pkgs = TestPackages::new();
    let (registry, note) = (pkgs.registry(), pkgs.cid("test.base:note"));
    let (mut store, mut events, plant, _) = native_store(&pkgs);
    store.account_external(id(4), plant, 40);
    store.account_external(id(5), plant, 40);
    let tag = |raw| Command::Put {
        entity: id(raw),
        component: note,
        payload: b"n",
    };
    commit(&mut store, &mut events, registry, &[tag(4)]).expect("tagged");
    store.forget_native(registry, id(4));
    assert!(!store.is_live(id(4)) && store.get(note, id(4)).is_none());
    assert_eq!(store.live_entity_count(), 1);
    assert_eq!(store.session_bytes(), RECORD_OVERHEAD_BYTES + 40);
    assert_eq!(store.package_bytes("test.base"), RECORD_OVERHEAD_BYTES + 40);
}
