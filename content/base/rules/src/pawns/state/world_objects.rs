//! World objects stored in opaque mod components: items, blueprints, zones, and colony meta.

use super::{BinReader, malformed, put_coord};
use noumena_mod_sdk::{
    Coord, HostResult,
    schema::{ItemKind, StructureKind, ZoneKind},
};

const ITEM_MAGIC: &[u8; 4] = b"IS01";
const BP_MAGIC: &[u8; 4] = b"BP01";
const ZONE_MAGIC: &[u8; 4] = b"ZN01";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemStackRecord {
    pub pos: Coord,
    pub kind: ItemKind,
    pub count: u16,
    pub reserved_by: u64,
    pub lease_until: u64,
}

impl ItemStackRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(36);
        out.extend_from_slice(ITEM_MAGIC);
        put_coord(&mut out, self.pos);
        out.push(self.kind as u8);
        out.extend_from_slice(&self.count.to_le_bytes());
        out.extend_from_slice(&self.reserved_by.to_le_bytes());
        out.extend_from_slice(&self.lease_until.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut r = BinReader::frame(bytes, ITEM_MAGIC)?;
        let pos = r.coord()?;
        let kind = ItemKind::from_u8(r.array::<1>()?[0]).ok_or_else(|| malformed("item"))?;
        let count = u16::from_le_bytes(r.array()?);
        let reserved_by = u64::from_le_bytes(r.array()?);
        let lease_until = u64::from_le_bytes(r.array()?);
        r.end()?;
        Ok(Self {
            pos,
            kind,
            count,
            reserved_by,
            lease_until,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlueprintRecord {
    pub pos: Coord,
    pub structure: StructureKind,
    pub needed: u16,
    pub delivered: u16,
    pub work_done: u16,
    pub work_total: u16,
    pub reserved_by: u64,
    pub lease_until: u64,
}

impl BlueprintRecord {
    #[must_use]
    pub fn new(pos: Coord, structure: StructureKind) -> Self {
        let (needed, work_total) = match structure {
            StructureKind::Wall => (2, 8),
            StructureKind::Floor | StructureKind::Track => (1, 4),
            StructureKind::StairUp | StructureKind::StairDown => (2, 6),
            StructureKind::Cot | StructureKind::Workbench | StructureKind::Hearth => (3, 10),
            StructureKind::Chest | StructureKind::Door => (2, 6),
            StructureKind::Lantern => (1, 4),
        };
        Self {
            pos,
            structure,
            needed,
            delivered: 0,
            work_done: 0,
            work_total,
            reserved_by: 0,
            lease_until: 0,
        }
    }

    #[must_use]
    pub fn completed(pos: Coord, structure: StructureKind) -> Self {
        let mut bp = Self::new(pos, structure);
        bp.delivered = bp.needed;
        bp.work_done = bp.work_total;
        bp.reserved_by = u64::MAX;
        bp.lease_until = u64::MAX;
        bp
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(42);
        out.extend_from_slice(BP_MAGIC);
        put_coord(&mut out, self.pos);
        out.push(self.structure as u8);
        for v in [self.needed, self.delivered, self.work_done, self.work_total] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.reserved_by.to_le_bytes());
        out.extend_from_slice(&self.lease_until.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut r = BinReader::frame(bytes, BP_MAGIC)?;
        let pos = r.coord()?;
        let structure =
            StructureKind::from_u8(r.array::<1>()?[0]).ok_or_else(|| malformed("bp struct"))?;
        let needed = u16::from_le_bytes(r.array()?);
        let delivered = u16::from_le_bytes(r.array()?);
        let work_done = u16::from_le_bytes(r.array()?);
        let work_total = u16::from_le_bytes(r.array()?);
        let reserved_by = u64::from_le_bytes(r.array()?);
        let lease_until = u64::from_le_bytes(r.array()?);
        r.end()?;
        Ok(Self {
            pos,
            structure,
            needed,
            delivered,
            work_done,
            work_total,
            reserved_by,
            lease_until,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneRecord {
    pub min: Coord,
    pub max: Coord,
    pub kind: ZoneKind,
}

impl ZoneRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(30);
        out.extend_from_slice(ZONE_MAGIC);
        put_coord(&mut out, self.min);
        put_coord(&mut out, self.max);
        out.push(self.kind as u8);
        out
    }

    pub fn decode(bytes: &[u8]) -> HostResult<Self> {
        let mut r = BinReader::frame(bytes, ZONE_MAGIC)?;
        let min = r.coord()?;
        let max = r.coord()?;
        let kind = ZoneKind::from_u8(r.array::<1>()?[0]).ok_or_else(|| malformed("zone"))?;
        r.end()?;
        Ok(Self { min, max, kind })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesignationEntry {
    pub pos: Coord,
    /// `0` = Mine, `1` = Harvest.
    pub kind: u8,
    pub reserved_by: u64,
    pub lease_until: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColonyMetaRecord {
    pub avatar_mode: bool,
    pub avatar_entity: u64,
    pub rally_point: Option<Coord>,
    pub ability_pulses: u32,
    pub custom_jobs_completed: u32,
    pub designations: Vec<DesignationEntry>,
}
