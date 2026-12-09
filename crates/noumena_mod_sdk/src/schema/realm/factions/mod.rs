//! Public v0.9 faction, diplomacy, trade, raid, and deterministic combat schemas (`NF01`).

pub mod codec;
mod records;

use crate::Coord;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FactionKind {
    #[default]
    Player = 0,
    Trader = 1,
    Raider = 2,
    Settler = 3,
}

impl FactionKind {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Player),
            1 => Some(Self::Trader),
            2 => Some(Self::Raider),
            3 => Some(Self::Settler),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Stance {
    Allied = 0,
    Friendly = 1,
    #[default]
    Neutral = 2,
    Hostile = 3,
    AtWar = 4,
}

impl Stance {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Allied),
            1 => Some(Self::Friendly),
            2 => Some(Self::Neutral),
            3 => Some(Self::Hostile),
            4 => Some(Self::AtWar),
            _ => None,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Allied => "Allied",
            Self::Friendly => "Friendly",
            Self::Neutral => "Neutral",
            Self::Hostile => "Hostile",
            Self::AtWar => "At War",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FactionGoal {
    Expand = 0,
    #[default]
    Trade = 1,
    Fortify = 2,
    Raid = 3,
}

impl FactionGoal {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Expand),
            1 => Some(Self::Trade),
            2 => Some(Self::Fortify),
            3 => Some(Self::Raid),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FactionRecord {
    pub id: u32,
    pub kind: FactionKind,
    pub goal: FactionGoal,
    pub wealth: u32,
    pub territory_tiles: u32,
    pub power: u32,
    pub stock: [u16; 7],
    pub name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RelationRecord {
    pub a: u32,
    pub b: u32,
    pub stance: Stance,
    pub trust: i16,
    pub last_changed_tick: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TradeOffer {
    pub id: u64,
    pub from_faction: u32,
    pub to_faction: u32,
    pub offer_item: u8,
    pub offer_qty: u16,
    pub want_item: u8,
    pub want_qty: u16,
    /// `0` = pending, `1` = accepted, `2` = rejected.
    pub status: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CombatUnitRecord {
    pub id: u64,
    pub faction_id: u32,
    pub is_attacker: bool,
    pub pos: Coord,
    pub hp: u16,
    pub max_hp: u16,
    pub attack: u16,
    pub armor: u16,
    pub morale: u8,
    pub retreating: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RaidSummary {
    pub id: u64,
    pub raider_faction: u32,
    pub target_faction: u32,
    pub started_tick: u64,
    pub attackers_initial: u16,
    pub attackers_alive: u16,
    pub defenders_alive: u16,
    pub casualties_attackers: u16,
    pub casualties_defenders: u16,
    pub active: bool,
    /// `0` = ongoing, `1` = repelled, `2` = breached.
    pub outcome: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FactionCommand {
    RegisterFaction {
        faction_id: u32,
        kind: FactionKind,
        name: String,
    },
    DeclareStance {
        from_faction: u32,
        to_faction: u32,
        stance: Stance,
    },
    ProposeTrade {
        from_faction: u32,
        to_faction: u32,
        offer_item: u8,
        offer_qty: u16,
        want_item: u8,
        want_qty: u16,
    },
    AcceptTrade {
        actor_faction: u32,
        offer_id: u64,
    },
    RejectTrade {
        actor_faction: u32,
        offer_id: u64,
    },
    DispatchRaid {
        raider_faction: u32,
        target_faction: u32,
        attackers: u16,
        origin: Coord,
    },
    RallyDefenders {
        faction_id: u32,
        target: Coord,
    },
    OrderAttack {
        faction_id: u32,
        target: Coord,
    },
}

impl FactionCommand {
    /// Returns the acting faction ID for multiplayer authority verification (`MultiClientHub`).
    #[must_use]
    pub const fn acting_faction(&self) -> u32 {
        match *self {
            Self::RegisterFaction { faction_id, .. }
            | Self::RallyDefenders { faction_id, .. }
            | Self::OrderAttack { faction_id, .. } => faction_id,
            Self::DeclareStance { from_faction, .. } | Self::ProposeTrade { from_faction, .. } => {
                from_faction
            }
            Self::AcceptTrade { actor_faction, .. } | Self::RejectTrade { actor_faction, .. } => {
                actor_faction
            }
            Self::DispatchRaid { target_faction, .. } => target_faction,
        }
    }
}
