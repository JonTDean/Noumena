//! Ecology records as mod entities: base species bound to the installed registry, one ID space,
//! shared quotas, and commands on records refused until the engine serves them.
use super::{ecology_app, install, species};
use crate::{
    disabled,
    fixtures::{TestMod, Touch},
    status, ticks,
};
use bevy_app::App;
use bevy_ecs::prelude::Mut;
use noumena_mod_host::storage::RECORD_OVERHEAD_BYTES;
use noumena_mod_sdk::{ComponentId, EntityId, FaultCode, Query, abi::Records};
use noumena_sim::ecology::{BaseSpecies, EcologyState, MEADOW_GRASS};
use noumena_sim::{ModRuntime, ModStorage};
use noumena_world::{ChunkStore, MaterialIndex, Shape, Tile, WorldGen};

#[test]
fn base_species_take_the_ids_the_installed_registry_gives_them() {
    let mut app = ecology_app();
    let (plants, animals) = species(&app);
    assert!(!plants.is_empty() && !animals.is_empty(), "founders");
    let base = install(&mut app, true, None).expect("installed");
    assert_ne!(base, BaseSpecies::default(), "`aa.m` shifts every base ID");
    assert_eq!(app.world().resource::<EcologyState>().base(), base);
    // Founders are renumbered, and new plants take their parents' new ID.
    let check = |app: &App| {
        let (plants, animals) = species(app);
        assert!(plants.iter().all(|&species| species == base.grass.0));
        assert!(animals.iter().all(|&species| species == base.grazer.0));
    };
    let founders = app.world().resource::<EcologyState>().last_id();
    check(&app);
    ticks(&mut app, 256);
    check(&app);
    let born = app.world().resource::<EcologyState>().last_id() - founders;
    assert!(born > 0, "plants spread");
}

#[test]
fn mods_without_the_base_package_are_refused_over_an_ecology() {
    let mut app = ecology_app();
    let before = species(&app);
    let error = install(&mut app, false, None).unwrap_err();
    assert!(error.contains(MEADOW_GRASS), "{error}");
    let world = app.world();
    assert!(!world.contains_resource::<ModRuntime>() && !world.contains_resource::<ModStorage>());
    assert_eq!(
        world.resource::<EcologyState>().base(),
        BaseSpecies::default()
    );
    assert_eq!(species(&app), before, "nothing renumbered");
}

/// What the generic store holds: the `t.m:note` entity IDs, and `noumena.base`'s quota use.
fn accounted(app: &App) -> (Vec<u64>, usize) {
    let world = app.world();
    let (storage, mods) = (
        world.resource::<ModStorage>(),
        world.resource::<ModRuntime>(),
    );
    let registry = mods.packages().registry();
    let component = ComponentId(registry.id("t.m:note").expect("t.m installed"));
    let (after, limit, due, bounds) = (EntityId::START, 1024, None, None);
    let query = Query {
        component,
        after,
        limit,
        due,
        bounds,
    };
    let notes = storage.components.query(registry, query).expect("notes");
    let notes = Records::decode(&notes.bytes).expect("records");
    let ids = notes.iter().map(|record| record.entity.get()).collect();
    (ids, storage.components.package_bytes("noumena.base"))
}

#[test]
fn ecology_records_share_the_id_space_and_count_against_the_quotas() {
    let mut app = ecology_app();
    install(&mut app, true, Some(Box::new(TestMod::default()))).expect("installed");
    // One plant loses its soil and dies at its next update.
    let plants = app.world().resource::<EcologyState>().plants();
    let (&doomed, plant) = plants.iter().next().expect("founders");
    let (position, open) = (plant.position, Tile::new(MaterialIndex(1), Shape::Open));
    app.world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            store.set_tile(world.resource::<WorldGen>(), position, open);
        });
    // Mods spawn a note every tick while plants are born and die.
    for _ in 0..2 {
        let (notes, bytes) = accounted(&app);
        let ecology = app.world().resource::<EcologyState>();
        let (plants, animals) = (ecology.plants(), ecology.animals());
        let schema = plants.len() * (RECORD_OVERHEAD_BYTES + 40);
        let schema = schema + animals.len() * (RECORD_OVERHEAD_BYTES + 61);
        assert_eq!(bytes, schema, "every live record, at its schema size");
        let storage = &app.world().resource::<ModStorage>().components;
        let live = plants.len() + animals.len() + notes.len();
        assert_eq!(storage.live_entity_count(), live);
        let native = |id: &u64| plants.contains_key(id) || animals.contains_key(id);
        assert!(!notes.iter().any(native), "no ID is shared");
        assert!(storage.last_entity_id() <= ecology.last_id());
        ticks(&mut app, 128);
    }
    assert!(accounted(&app).0.len() >= 128, "notes were spawned");
    let ecology = app.world().resource::<EcologyState>();
    assert!(!ecology.plants().contains_key(&doomed), "the plant died");
    let storage = &app.world().resource::<ModStorage>().components;
    assert!(
        !storage.is_live(EntityId::new(doomed).unwrap()),
        "and left the store"
    );
}

#[test]
fn commands_on_ecology_records_are_unavailable_until_the_engine_serves_them() {
    for touch in [Touch::Put, Touch::Remove, Touch::Despawn] {
        let mut app = ecology_app();
        let plants = app.world().resource::<EcologyState>().plants();
        let (&target, _) = plants.iter().next().expect("founders");
        let rule = TestMod {
            target: Some((target, touch)),
            ..TestMod::default()
        };
        install(&mut app, true, Some(Box::new(rule))).expect("installed");
        ticks(&mut app, 1);
        let refused = disabled(FaultCode::Unavailable, 1);
        assert_eq!(status(&app, "t.m:sow"), refused, "{touch:?}");
        let (notes, _) = accounted(&app);
        assert!(notes.is_empty(), "nothing of the batch committed");
        let storage = &app.world().resource::<ModStorage>().components;
        let target = EntityId::new(target).unwrap();
        assert!(storage.is_live(target), "nor its target");
    }
}
