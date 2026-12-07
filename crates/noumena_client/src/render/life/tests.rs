use super::{LifeStore, Occupant, Population, presentation::ClientMods};
use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
use bevy::prelude::IVec3;
use noumena_server::{EcologyPage, Inhabitant, LIFE_PAGE_SIZE, LifeState};
use noumena_world::ChunkCoord;
use std::collections::BTreeMap;

fn inhabitant(id: u64, tile: u16) -> Inhabitant {
    Inhabitant {
        id,
        tile,
        species: 1,
        appearance: 2,
        kind: LifeState::Plant { biomass: 100 },
    }
}

fn page(
    coord: ChunkCoord,
    level: i32,
    serial: u64,
    tick: u64,
    offset: u32,
    last: bool,
    occupants: Vec<Inhabitant>,
) -> EcologyPage {
    EcologyPage {
        coord,
        level,
        serial,
        tick,
        offset,
        last,
        occupants,
    }
}

#[test]
fn changed_tick_continuation_discards_partial_and_preserves_committed_slice() {
    let mut store = LifeStore::default();
    let coord = ChunkCoord(IVec3::new(1, 2, 0));
    let level = 0;
    let key = (coord, level);

    // Commit an initial coherent snapshot at serial 1, tick 10.
    let initial = inhabitant(10, 0);
    store.receive(&page(coord, level, 1, 10, 0, true, vec![initial]));
    assert_eq!(store.ticks.get(&key), Some(&10));
    assert_eq!(store.slices[&key].len(), 1);
    assert_eq!(
        store.slices[&key].get(&10).map(|o| (o.record, o.page)),
        Some((initial, 0))
    );

    // Begin a multi-page snapshot at serial 2, tick 11.
    let first_page: Vec<_> = (0..LIFE_PAGE_SIZE)
        .map(|i| inhabitant(100 + i as u64, i as u16))
        .collect();
    store.receive(&page(coord, level, 2, 11, 0, false, first_page));
    assert!(store.partial.is_some());
    assert_eq!(store.ticks.get(&key), Some(&10));

    // Obsolete serials are ignored without disturbing the active partial snapshot.
    store.receive(&page(
        coord,
        level,
        1,
        999,
        LIFE_PAGE_SIZE as u32,
        true,
        vec![inhabitant(500, 1)],
    ));
    assert!(store.partial.is_some());

    // A continuation for the current serial with a changed tick discards partial
    // and leaves the previously committed slice intact.
    store.receive(&page(
        coord,
        level,
        2,
        12,
        LIFE_PAGE_SIZE as u32,
        true,
        vec![inhabitant(900, 2)],
    ));
    assert!(store.partial.is_none());
    assert_eq!(store.ticks.get(&key), Some(&10));
    assert_eq!(store.slices[&key].len(), 1);
    assert_eq!(store.slices[&key][&10].record, initial);
    assert_eq!(store.owners.get(&10), Some(&key));
    assert!(!store.owners.contains_key(&100));
    assert!(!store.owners.contains_key(&900));

    // A later final page for the discarded serial is ignored.
    store.receive(&page(
        coord,
        level,
        2,
        11,
        LIFE_PAGE_SIZE as u32,
        true,
        vec![inhabitant(901, 3)],
    ));
    assert!(store.partial.is_none());
    assert_eq!(store.ticks.get(&key), Some(&10));
    assert_eq!(store.slices[&key].len(), 1);
}

#[test]
fn depleted_grass_quads_emit_positive_front_facing_winding() {
    let mods = ClientMods::default();
    let catalog = mods.current().expect("shipped base catalog");
    let grass_appearance = catalog
        .packages
        .registry()
        .id("noumena.base:meadow_grass_appearance")
        .expect("meadow_grass appearance");
    let grass_species = catalog
        .packages
        .registry()
        .id("noumena.base:meadow_grass")
        .expect("meadow_grass species");
    let mut pop: Population = BTreeMap::new();
    pop.insert(
        1,
        Occupant {
            record: Inhabitant {
                id: 1,
                tile: 0,
                species: grass_species,
                appearance: grass_appearance,
                kind: LifeState::Plant { biomass: 0 },
            },
            page: 0,
        },
    );
    let mut notice = String::new();
    let (geometry, batch) =
        catalog.geometry((ChunkCoord(IVec3::ZERO), 0), 1, &pop, &[], &mut notice);
    assert_eq!(batch.plants, 1);
    let mesh = geometry.finish().expect("depleted grass mesh");
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing mesh positions");
    };
    let Some(Indices::U32(indices)) = mesh.indices() else {
        panic!("missing mesh indices");
    };
    assert_eq!(indices.len(), 4 * 6);
    for &[i0, i1, i2] in indices.as_chunks::<3>().0 {
        let [a, b, c] = [pos[i0 as usize], pos[i1 as usize], pos[i2 as usize]];
        let cross_z = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(
            cross_z > 0.0,
            "inverted triangle winding: cross_z={cross_z}"
        );
    }
}
