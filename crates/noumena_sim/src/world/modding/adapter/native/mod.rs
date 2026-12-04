//! The ecology's records as the generic store sees them. One ID space covers them and mod
//! entities, and every record counts against the shared quotas, owned by the package defining
//! the component its species is bound to.
//! Every lease syncs both: the store allocates past the ecology's IDs and accounts the records
//! changed since the last lease, and afterwards the ecology allocates past the store's.
use super::ModStorage;
use crate::ecology::{EcologyState, LifeId};
use noumena_mod_host::{package::Registry, storage::ComponentStore};
use noumena_mod_sdk::{ComponentId, EntityId, SpeciesId, schema::SchemaKind};

pub(super) mod reads;
pub(super) mod spatial;
pub(super) mod writes;

/// Declares every plant- and animal-kind component native: the engine holds their records.
pub(crate) fn declare(storage: &mut ModStorage, registry: &Registry) {
    let declared = storage
        .components
        .set_native(registry, components(registry));
    declared.expect("components the registry defines");
}

/// Every plant- and animal-kind component `registry` defines, in ID order.
fn components(registry: &Registry) -> impl Iterator<Item = ComponentId> + '_ {
    let ids = (0..registry.names().count() as u32).map(ComponentId);
    ids.filter(|&component| {
        let kind = registry.component(component).map(|(_, schema)| schema.kind);
        matches!(kind, Some(SchemaKind::Plant | SchemaKind::Animal))
    })
}

/// Starts observing `ecology` and accounts every record it holds. Run when mods are installed.
pub(crate) fn register(storage: &mut ModStorage, ecology: &mut EcologyState, registry: &Registry) {
    ecology.take_record_changes();
    let plants = ecology
        .plants()
        .iter()
        .map(|(&id, plant)| (id, plant.species));
    let animals = ecology
        .animals()
        .iter()
        .map(|(&id, animal)| (id, animal.species));
    for (id, species) in plants.chain(animals) {
        account(&mut storage.components, registry, id, species);
    }
    sync_in(storage, ecology, registry);
}

/// Before a pass: allocate past every ecology ID and account the records changed since. A
/// record the ecology removed takes its entity, and any components mods gave it, with it.
pub(super) fn sync_in(storage: &mut ModStorage, ecology: &mut EcologyState, registry: &Registry) {
    let components = &mut storage.components;
    let last = components.last_entity_id().max(ecology.last_id());
    components
        .advance_last_id(last)
        .expect("the allocator only moves forward");
    for (id, species) in ecology.take_record_changes() {
        match species {
            Some(species) => account(components, registry, id, species),
            None => components.forget_native(registry, entity(id)),
        }
    }
}

/// After a pass: the ecology never issues an ID a mod entity took.
pub(super) fn sync_out(storage: &ModStorage, ecology: &mut EcologyState) {
    ecology.reserve_through(storage.components.last_entity_id());
}

fn account(components: &mut ComponentStore, registry: &Registry, id: LifeId, species: SpeciesId) {
    let definition = registry
        .species(species)
        .expect("the ecology is bound to the registry");
    let length = definition.schema.max_bytes as usize;
    components.account_external(entity(id), definition.component, length);
}

fn entity(id: LifeId) -> EntityId {
    EntityId::new(id).expect("ecology IDs start at one")
}

#[cfg(test)]
mod tests {
    use super::*;
    use noumena_mod_host::package::PackageSet;

    #[test]
    fn mods_never_take_an_id_the_ecology_issued_even_to_a_record_now_gone() {
        let set = PackageSet::load(&[]).expect("no packages");
        let (mut storage, mut ecology) = (ModStorage::new(0), EcologyState::default());
        // IDs up to 10 were issued, and none of their records is still alive.
        ecology.reserve_through(10);
        register(&mut storage, &mut ecology, set.registry());
        assert_eq!(storage.components.last_entity_id(), 10);
        storage.components.advance_last_id(12).expect("forward");
        sync_out(&storage, &mut ecology);
        assert_eq!(ecology.last_id(), 12);
    }
}
