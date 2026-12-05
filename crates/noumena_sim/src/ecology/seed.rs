#[path = "animals/founders/animals.rs"]
pub(super) mod animals;
#[path = "animals/founders/profiles.rs"]
pub(super) mod profiles;
use std::collections::{BTreeMap, BTreeSet};

use bevy_math::{IVec2, IVec3};
use noumena_core::StateHasher;
use noumena_world::{
    Biome, ChunkCoord, ChunkStore, CodecError, LiquidKind, MaterialIndex, MaterialRegistry, Tile,
    WorldGen, default_view_anchor,
};

/// Inclusive horizontal tile bounds, reusable for bounded navigation domains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Habitat {
    pub min: IVec2,
    pub max: IVec2,
}

impl Habitat {
    pub fn contains(self, point: IVec2) -> bool {
        point.cmpge(self.min).all() && point.cmple(self.max).all()
    }
}

pub(super) struct Soil([Option<MaterialIndex>; 2]);

impl Soil {
    pub(super) fn new(registry: &MaterialRegistry) -> Self {
        Self(["noumena.base:grass", "noumena.base:soil"].map(|id| registry.index_of(id)))
    }

    pub(super) fn supports(&self, tile: Tile) -> bool {
        tile.is_walkable()
            && tile.liquid_kind() == LiquidKind::None
            && tile.liquid_depth() == 0
            && self.0.contains(&Some(tile.material()))
    }
}

pub(super) fn rank(label: &[u8], seed: u64, p: IVec3) -> u64 {
    let mut h = StateHasher::new();
    h.write_bytes(label);
    h.write_u64(seed);
    for x in p.to_array() {
        h.write_bytes(&x.to_le_bytes());
    }
    h.finish()
}

/// Choose the nearest promising coarse terrain sample to the initial view. At most 81 probes;
/// actual surface suitability and local carrying capacity are checked independently below.
fn anchor(generator: &WorldGen) -> IVec2 {
    let center = default_view_anchor(&generator.config).truncate();
    let extent = IVec2::new(generator.config.width as i32, generator.config.depth as i32);
    let mut best = None;
    for j in -4..=4 {
        for i in -4..=4 {
            let p = (center + IVec2::new(i * (extent.x / 10), j * (extent.y / 10)))
                .clamp(IVec2::ZERO, extent - IVec2::ONE);
            let sample = generator.continent.sample(p.x, p.y);
            if matches!(sample.biome, Biome::Grassland | Biome::Forest) && sample.elevation >= 1.0 {
                let key = (i * i + j * j, rank(b"habitat", generator.seed, p.extend(0)));
                if best.is_none_or(|(score, _)| key < score) {
                    best = Some((key, p));
                }
            }
        }
    }
    best.map_or(center, |(_, p)| p)
}

/// All possible initial plant terrain reads. Construction only consults the generator.
pub struct SeedPlan<'a> {
    generator: &'a WorldGen,
    pub habitat: Habitat,
    columns: Vec<IVec3>,
    required: BTreeSet<ChunkCoord>,
}

impl<'a> SeedPlan<'a> {
    /// Side length in columns, at most 512 (262,144 candidates before world clipping).
    pub fn new(generator: &'a WorldGen, side: u16) -> Result<Self, &'static str> {
        if !(1..=512).contains(&side) {
            return Err("habitat side must be in 1..=512");
        }
        let extent = IVec2::new(generator.config.width as i32, generator.config.depth as i32);
        let size = IVec2::splat(i32::from(side)).min(extent);
        let min = (anchor(generator) - size / 2).clamp(IVec2::ZERO, extent - size);
        let habitat = Habitat {
            min,
            max: min + size - IVec2::ONE,
        };
        let mut columns = Vec::new();
        let mut required = BTreeSet::new();
        for y in min.y..=habitat.max.y {
            for x in min.x..=habitat.max.x {
                let p = IVec3::new(x, y, generator.surface_level(x, y));
                columns.push(p);
                required.insert(ChunkCoord::of(p));
            }
        }
        Ok(Self {
            generator,
            habitat,
            columns,
            required,
        })
    }

    pub fn required_chunks(&self) -> impl Iterator<Item = ChunkCoord> + '_ {
        self.required.iter().copied()
    }

    /// Select by a seed-labelled rank, then return (z,y,x) order for stable ID allocation.
    pub fn sites(
        &self,
        store: &mut ChunkStore,
        registry: &MaterialRegistry,
        requested: u32,
        per_chunk: u16,
    ) -> Result<Vec<IVec3>, CodecError> {
        self.species_sites(store, registry, requested, per_chunk, b"plant-site")
    }

    pub(super) fn species_sites(
        &self,
        store: &mut ChunkStore,
        registry: &MaterialRegistry,
        requested: u32,
        per_chunk: u16,
        label: &[u8],
    ) -> Result<Vec<IVec3>, CodecError> {
        store.prepare_chunks(self.required_chunks())?;
        let soil = Soil::new(registry);
        let mut eligible = Vec::new();
        for &p in &self.columns {
            let chunk = store.try_chunk(self.generator, ChunkCoord::of(p))?;
            if soil.supports(chunk.get(ChunkCoord::local_index(p))) {
                eligible.push((rank(label, self.generator.seed, p), p));
            }
        }
        eligible.sort_unstable_by_key(|&(key, p)| (key, p.z, p.y, p.x));
        let mut taken = BTreeMap::new();
        let mut sites = Vec::new();
        for (_, p) in eligible {
            if sites.len() >= requested as usize {
                break;
            }
            let count = taken.entry(ChunkCoord::of(p)).or_insert(0u16);
            if *count < per_chunk {
                *count += 1;
                sites.push(p);
            }
        }
        sites.sort_unstable_by_key(|p| (p.z, p.y, p.x));
        Ok(sites)
    }
}
