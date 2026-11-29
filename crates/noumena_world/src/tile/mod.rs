//! The packed 32-bit tile. Bits, from least significant: material 12, shape 4, liquid kind 2,
//! liquid depth 3, flags 11. The layout is part of the save format.

mod material;

use std::fmt;

pub use material::{MaterialDef, MaterialRegistry, RegistryError, base_materials};

/// An index into the world's material registry; always below 4096.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MaterialIndex(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Shape {
    Solid,
    Floor,
    Open,
    RampN,
    RampE,
    RampS,
    RampW,
    StairsUp,
    StairsDown,
    StairsBoth,
}

const SHAPES: [Shape; 10] = [
    Shape::Solid,
    Shape::Floor,
    Shape::Open,
    Shape::RampN,
    Shape::RampE,
    Shape::RampS,
    Shape::RampW,
    Shape::StairsUp,
    Shape::StairsDown,
    Shape::StairsBoth,
];

/// The liquid in a tile. Magma is reserved in the format and not simulated in v0.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LiquidKind {
    None,
    Water,
    Magma,
}

const KINDS: [LiquidKind; 3] = [LiquidKind::None, LiquidKind::Water, LiquidKind::Magma];

/// Set once a player has seen the tile (reserved for later versions).
pub const FLAG_REVEALED: u16 = 1;

const SHAPE_SHIFT: u32 = 12;
const KIND_SHIFT: u32 = 16;
const DEPTH_SHIFT: u32 = 18;
const FLAGS_SHIFT: u32 = 21;
const MATERIAL_MASK: u32 = 0xFFF;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Tile(u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileError {
    UnknownShape(u8),
    UnknownLiquid(u8),
}

impl fmt::Display for TileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownShape(v) => write!(f, "unknown tile shape {v}"),
            Self::UnknownLiquid(v) => write!(f, "unknown liquid kind {v}"),
        }
    }
}

impl std::error::Error for TileError {}

impl Tile {
    /// # Panics
    /// If the material index does not fit in 12 bits.
    #[must_use]
    pub fn new(material: MaterialIndex, shape: Shape) -> Tile {
        assert!(
            u32::from(material.0) <= MATERIAL_MASK,
            "material index {} > 4095",
            material.0
        );
        Tile(u32::from(material.0) | (shape as u32) << SHAPE_SHIFT)
    }

    #[must_use]
    pub fn traversal_shape(self) -> Shape {
        match self.liquid_kind() {
            LiquidKind::Magma => Shape::Solid,
            LiquidKind::Water if self.liquid_depth() > 2 => Shape::Solid,
            _ => self.shape(),
        }
    }

    /// Whether an animal can stand here under the initial terrain traversal policy.
    #[must_use]
    pub fn is_walkable(self) -> bool {
        !matches!(self.traversal_shape(), Shape::Solid | Shape::Open)
    }

    #[must_use]
    pub fn material(self) -> MaterialIndex {
        MaterialIndex((self.0 & MATERIAL_MASK) as u16)
    }

    #[must_use]
    pub fn shape(self) -> Shape {
        SHAPES[((self.0 >> SHAPE_SHIFT) & 0xF) as usize]
    }

    #[must_use]
    pub fn liquid_kind(self) -> LiquidKind {
        KINDS[((self.0 >> KIND_SHIFT) & 0x3) as usize]
    }

    #[must_use]
    pub fn liquid_depth(self) -> u8 {
        ((self.0 >> DEPTH_SHIFT) & 0x7) as u8
    }

    #[must_use]
    pub fn flags(self) -> u16 {
        (self.0 >> FLAGS_SHIFT) as u16
    }

    /// # Panics
    /// If `depth` is greater than 7.
    #[must_use]
    pub fn with_liquid(self, kind: LiquidKind, depth: u8) -> Tile {
        assert!(depth <= 7, "liquid depth {depth} > 7");
        let cleared = self.0 & !(0x1F << KIND_SHIFT);
        Tile(cleared | (kind as u32) << KIND_SHIFT | u32::from(depth) << DEPTH_SHIFT)
    }

    /// # Panics
    /// If `flags` does not fit in 11 bits.
    #[must_use]
    pub fn with_flags(self, flags: u16) -> Tile {
        assert!(flags < 2048, "flags {flags} do not fit in 11 bits");
        Tile((self.0 & !(0x7FF << FLAGS_SHIFT)) | u32::from(flags) << FLAGS_SHIFT)
    }

    #[must_use]
    pub fn bits(self) -> u32 {
        self.0
    }

    /// Decodes stored bits, rejecting shapes and liquid kinds this version doesn't know.
    pub fn from_bits(bits: u32) -> Result<Tile, TileError> {
        let shape = ((bits >> SHAPE_SHIFT) & 0xF) as u8;
        if usize::from(shape) >= SHAPES.len() {
            return Err(TileError::UnknownShape(shape));
        }
        let kind = ((bits >> KIND_SHIFT) & 0x3) as u8;
        if usize::from(kind) >= KINDS.len() {
            return Err(TileError::UnknownLiquid(kind));
        }
        Ok(Tile(bits))
    }
}
