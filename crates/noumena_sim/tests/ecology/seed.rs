use bevy_math::IVec3;
use noumena_sim::ecology::SeedPlan;
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, LiquidKind, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen,
};

pub(super) fn small() -> (WorldGen, MaterialRegistry) {
    let mut registry = MaterialRegistry::default();
    let config = WorldConfig {
        width: 32,
        depth: 32,
        ..Default::default()
    };
    let generator = WorldGen::new(42, config, &mut registry).unwrap();
    (generator, registry)
}

#[test]
fn seeding_filters_actual_surface_before_ranking_and_allocation() {
    let (generator, registry) = small();
    let plan = SeedPlan::new(&generator, 32).unwrap();
    let grass = registry.index_of("noumena.base:grass").unwrap();
    let rock = registry.index_of("noumena.base:granite").unwrap();
    let floor = Tile::new(grass, Shape::Floor);
    let choose = |reverse: bool| {
        let mut store = ChunkStore::default();
        let mut chunks: Vec<_> = plan.required_chunks().collect();
        assert!(chunks.len() <= 2);
        if reverse {
            chunks.reverse();
        }
        for c in chunks {
            store.insert_loaded(c, Chunk::Uniform(Tile::new(rock, Shape::Floor)));
        }
        let mut valid = Vec::new();
        for (x, tile) in [
            floor,
            floor.with_liquid(LiquidKind::Water, 1),
            Tile::new(grass, Shape::Open),
            floor,
        ]
        .into_iter()
        .enumerate()
        {
            let x = 2 + x as i32;
            let p = IVec3::new(x, 4, generator.surface_level(x, 4));
            store.set_tile(&generator, p, tile);
            if x == 2 || x == 5 {
                valid.push(p);
            }
        }
        valid.sort_by_key(|p| (p.z, p.y, p.x));
        let positions = plan.sites(&mut store, &registry, 10, 10).unwrap();
        assert_eq!(positions, valid);
        positions
    };
    assert_eq!(choose(false), choose(true));
    assert!(SeedPlan::new(&generator, 0).is_err());
    assert!(SeedPlan::new(&generator, 513).is_err());
    assert!(
        plan.sites(&mut ChunkStore::default(), &registry, 100, 10)
            .unwrap()
            .is_empty()
    );
    assert!(plan.required_chunks().all(|c| c.0.x == 0 && c.0.y == 0));
}

#[test]
fn capacity_is_per_chunk_and_seed_selection_ignores_prior_discovery() {
    let (generator, registry) = small();
    let plan = SeedPlan::new(&generator, 32).unwrap();
    let floor = Tile::new(
        registry.index_of("noumena.base:soil").unwrap(),
        Shape::Floor,
    );
    let select = |reverse: bool| {
        let mut store = ChunkStore::default();
        let mut chunks: Vec<_> = plan.required_chunks().collect();
        if reverse {
            chunks.reverse();
        }
        for c in chunks {
            store.insert_loaded(c, Chunk::Uniform(floor));
        }
        plan.sites(&mut store, &registry, 100, 3).unwrap()
    };
    let sites = select(false);
    assert_eq!(sites, select(true));
    assert!(sites.len() >= 3);
    for p in &sites {
        assert!(
            sites
                .iter()
                .filter(|q| ChunkCoord::of(**q) == ChunkCoord::of(*p))
                .count()
                <= 3
        );
    }
}

#[test]
fn default_world_seeds_real_plants_with_sparse_order_independent_residency() {
    use noumena_sim::ecology::{EcologyConfig, EcologyState, seed_habitat};
    for seed in [0, 42] {
        let mut registry = MaterialRegistry::default();
        let generator = WorldGen::new(seed, WorldConfig::default(), &mut registry).unwrap();
        let config = EcologyConfig::default();
        let plan = SeedPlan::new(&generator, config.habitat_side).unwrap();
        let chunks: Vec<_> = plan.required_chunks().collect();
        assert!((2..=8).contains(&chunks.len()));
        let establish = |preload: bool| {
            let mut state = EcologyState::default();
            let mut store = ChunkStore::default();
            if preload {
                for &c in chunks.iter().rev() {
                    store.try_chunk(&generator, c).unwrap();
                }
            }
            let result =
                seed_habitat(&generator, &mut store, &registry, &config, &mut state, 0).unwrap();
            assert_eq!(result.shortfall(), 0, "seed {seed}");
            assert_eq!(state.plants().len(), 96);
            assert_eq!(store.resident_chunks(), chunks.len());
            state
        };
        let a = establish(false);
        let b = establish(true);
        assert_eq!(a.plants(), b.plants());
        assert_eq!(a.habitat(), b.habitat());
    }
}

#[test]
fn founders_use_the_candidate_species_profiles_and_world_population_counts() {
    use noumena_sim::{base_packages, ecology::seed_session};
    let mut app = super::plants::garden(Default::default());
    let mut set = base_packages(&[]).unwrap();
    set.set_profile_parameters("noumena.base:meadow_grazer", &[("founder_hunger", 321)])
        .unwrap();
    set.set_profile_parameters("noumena.base:meadow_grass", &[("mature_biomass", 12)])
        .unwrap();
    app.world_mut()
        .resource_scope(|world, mut store: bevy_ecs::prelude::Mut<ChunkStore>| {
            let (config, state) =
                seed_session(&set, world.resource(), &mut store, world.resource()).unwrap();
            assert_eq!(
                state.population_counts(),
                (
                    config.initial_plants as usize,
                    config.initial_animals as usize
                )
            );
            assert!(state.animals().values().all(|a| a.hunger == 321));
            assert!(state.plants().values().all(|p| p.biomass == 6));
        });
}
