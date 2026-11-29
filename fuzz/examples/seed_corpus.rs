//! Generate a small, valid save so fuzz mutations reach indexed chunk decoding.
use bevy_math::IVec3;
use noumena_save::ecology::{Activity, Animal, EcologyData};
use noumena_save::{write_save_ecology, write_save_with_sleep};
use noumena_world::{
    ChunkStore, LiquidKind, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen, to_save,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::path::PathBuf::from(
        std::env::args_os()
            .nth(1)
            .unwrap_or_else(|| "corpus/save_load".into()),
    );
    std::fs::create_dir_all(&output)?;
    let mut registry = MaterialRegistry::default();
    let config = WorldConfig {
        width: 256,
        depth: 256,
        levels: 32,
        surface_level: 16,
        sea_level: 15,
    };
    let generator = WorldGen::new(42, config, &mut registry)?;
    let mut store = ChunkStore::default();
    let water = Tile::new(registry.index_of("noumena.base:air").unwrap(), Shape::Open)
        .with_liquid(LiquidKind::Water, 7);
    store.set_tile(&generator, IVec3::new(30, 30, 18), water);
    store.set_tile(&generator, IVec3::new(240, 240, 18), water);
    for coord in store.unsettled() {
        store.settle(coord);
    }
    store.wake(
        &generator,
        noumena_world::ChunkCoord::of(IVec3::new(30, 30, 18)),
    );
    let data = to_save(&generator, &registry, &store, 42, 1, IVec3::new(32, 32, 18))?;
    std::fs::write(output.join("valid-chunk.zstd"), &data.chunks[0].1)?;
    let path = output.join("valid-v2.nsave");
    write_save_with_sleep(&path, &data, &[([0, 0, 1], 3)])?;
    let ecology = EcologyData {
        habitat: Some(([16, 16], [47, 47])),
        animals_seeded: true,
        last_id: 2,
        animals: vec![Animal {
            id: 2,
            species: 0,
            position: [30, 30, 18],
            hunger: 129,
            fatigue: 1,
            age_ticks: 33,
            last_accounted: 41,
            next_update: 45,
            reproduce_after: 555,
            activity: Activity::Seeking(1),
        }],
        ..Default::default()
    };
    write_save_ecology(
        &output.join("valid-v2-ecology-indexed.nsave"),
        &data,
        &[],
        &store.chunk_hashes(),
        &ecology,
    )?;
    println!(
        "{}: {} bytes",
        path.display(),
        std::fs::metadata(&path)?.len()
    );
    Ok(())
}
