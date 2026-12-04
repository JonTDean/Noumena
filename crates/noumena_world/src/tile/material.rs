//! Materials: stable string IDs mapped to per-world 12-bit indices.
//!
//! Each world numbers materials in first-use order and stores that order in its saves, so the order
//! mods register materials in never changes an existing world.

use std::collections::BTreeMap;
use std::fmt;

use bevy_ecs::prelude::Resource;

use super::MaterialIndex;

const MAX_MATERIALS: usize = 4096;

/// What a material is. In v0.3 these come from data packages; v0.1 defines the base set in code.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialDef {
    pub id: String,
    pub name: String,
    pub color: [u8; 3],
    pub solid: bool,
    pub hardness: u8,
    pub permeable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// The world already has 4096 materials.
    Full,
    /// A saved world names a material no loaded definition provides.
    Unknown(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Full => f.write_str("the world already has 4096 materials"),
            Self::Unknown(id) => write!(f, "no definition for material {id}"),
        }
    }
}

impl std::error::Error for RegistryError {}

#[derive(Resource, Clone, Debug, Default)]
pub struct MaterialRegistry {
    defs: Vec<MaterialDef>,
    by_id: BTreeMap<String, MaterialIndex>,
}

impl MaterialRegistry {
    /// Adds a material, or returns its existing index if the ID is already registered.
    pub fn register(&mut self, def: MaterialDef) -> Result<MaterialIndex, RegistryError> {
        if let Some(&index) = self.by_id.get(&def.id) {
            return Ok(index);
        }
        if self.defs.len() >= MAX_MATERIALS {
            return Err(RegistryError::Full);
        }
        let index = MaterialIndex(self.defs.len() as u16);
        self.by_id.insert(def.id.clone(), index);
        self.defs.push(def);
        Ok(index)
    }

    /// Whether this registry issued `index`.
    #[must_use]
    pub fn holds(&self, index: MaterialIndex) -> bool {
        usize::from(index.0) < self.defs.len()
    }

    #[must_use]
    pub fn index_of(&self, id: &str) -> Option<MaterialIndex> {
        self.by_id.get(id).copied()
    }

    /// # Panics
    /// If `index` was not issued by this registry.
    #[must_use]
    pub fn def(&self, index: MaterialIndex) -> &MaterialDef {
        &self.defs[usize::from(index.0)]
    }

    /// Material IDs in index order, as a save stores them.
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        self.defs.iter().map(|d| d.id.clone()).collect()
    }

    /// Rebuilds a registry in a saved world's order from the available definitions.
    pub fn rebuild(
        ids: &[String],
        defs: &[MaterialDef],
    ) -> Result<MaterialRegistry, RegistryError> {
        let mut registry = MaterialRegistry::default();
        for id in ids {
            let def = defs.iter().find(|d| &d.id == id);
            let def = def.ok_or_else(|| RegistryError::Unknown(id.clone()))?;
            registry.register(def.clone())?;
        }
        Ok(registry)
    }
}

fn base(id: &str, name: &str, color: [u8; 3], solid: bool, hardness: u8) -> MaterialDef {
    MaterialDef {
        id: format!("noumena.base:{id}"),
        name: name.to_owned(),
        color,
        solid,
        hardness,
        permeable: !solid,
    }
}

/// The base game's materials, with placeholder colours.
#[must_use]
pub fn base_materials() -> Vec<MaterialDef> {
    vec![
        base("air", "Air", [0, 0, 0], false, 0),
        base("granite", "Granite", [138, 128, 122], true, 8),
        base("basalt", "Basalt", [70, 72, 78], true, 9),
        base("limestone", "Limestone", [196, 189, 166], true, 5),
        base("sandstone", "Sandstone", [201, 160, 106], true, 4),
        base("soil", "Soil", [112, 84, 56], true, 2),
        base("clay", "Clay", [160, 104, 80], true, 2),
        base("sand", "Sand", [222, 205, 150], true, 1),
        base("grass", "Grass", [92, 140, 64], true, 2),
        base("snow", "Snow", [236, 240, 246], true, 1),
        base("gravel", "Gravel", [150, 146, 140], true, 3),
        base("coal_ore", "Coal ore", [52, 50, 52], true, 6),
        base("iron_ore", "Iron ore", [150, 98, 74], true, 7),
        base("copper_ore", "Copper ore", [92, 150, 128], true, 7),
    ]
}
