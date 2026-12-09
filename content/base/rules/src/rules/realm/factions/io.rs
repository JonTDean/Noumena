//! Persistent state container for v0.9 factions, diplomacy, trade, and raids.

use noumena_mod_sdk::schema::factions::{
    CombatUnitRecord, FactionGoal, FactionKind, FactionRecord, RaidSummary, RelationRecord, Stance,
    TradeOffer,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredUnit {
    pub id: u64,
    pub faction_id: u32,
    pub is_attacker: bool,
    pub pos: [i32; 3],
    pub hp: u16,
    pub max_hp: u16,
    pub attack: u16,
    pub armor: u16,
    pub morale: u8,
    pub retreating: bool,
}

impl StoredUnit {
    #[must_use]
    pub fn from_record(u: CombatUnitRecord) -> Self {
        Self {
            id: u.id,
            faction_id: u.faction_id,
            is_attacker: u.is_attacker,
            pos: [u.pos.x, u.pos.y, u.pos.z],
            hp: u.hp,
            max_hp: u.max_hp,
            attack: u.attack,
            armor: u.armor,
            morale: u.morale,
            retreating: u.retreating,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactionsWorldState {
    pub initialized: bool,
    pub next_offer_id: u64,
    pub next_raid_id: u64,
    pub next_unit_id: u64,
    pub factions: Vec<Vec<u8>>,
    pub relations: Vec<Vec<u8>>,
    pub trades: Vec<Vec<u8>>,
    pub raids: Vec<Vec<u8>>,
    pub units: Vec<StoredUnit>,
    pub rally_point: Option<[i32; 3]>,
}

type SeedFaction = (
    u32,
    FactionKind,
    FactionGoal,
    u32,
    u32,
    u32,
    [u16; 7],
    &'static str,
);
const DEFAULTS: &[SeedFaction] = &[
    (
        1,
        FactionKind::Player,
        FactionGoal::Expand,
        500,
        256,
        240,
        [40, 20, 40, 16, 16, 32, 8],
        "Player Colony",
    ),
    (
        101,
        FactionKind::Trader,
        FactionGoal::Trade,
        1200,
        640,
        180,
        [80, 60, 80, 40, 40, 60, 24],
        "Ironbound Guild",
    ),
    (
        102,
        FactionKind::Raider,
        FactionGoal::Raid,
        480,
        420,
        320,
        [30, 40, 20, 10, 10, 20, 16],
        "Ashen Vanguard",
    ),
    (
        103,
        FactionKind::Settler,
        FactionGoal::Fortify,
        780,
        520,
        210,
        [50, 20, 60, 24, 24, 48, 12],
        "Mosskeep Compact",
    ),
];

impl FactionsWorldState {
    pub fn seed_defaults(&mut self) {
        if self.initialized {
            return;
        }
        (
            self.initialized,
            self.next_offer_id,
            self.next_raid_id,
            self.next_unit_id,
        ) = (true, 1, 1, 1);
        self.factions = DEFAULTS
            .iter()
            .map(
                |&(id, kind, goal, wealth, territory_tiles, power, stock, name)| {
                    FactionRecord {
                        id,
                        kind,
                        goal,
                        wealth,
                        territory_tiles,
                        power,
                        stock,
                        name: name.into(),
                    }
                    .encode()
                },
            )
            .collect();
        self.relations = [
            (101, Stance::Friendly, 35),
            (102, Stance::Hostile, -45),
            (103, Stance::Neutral, 5),
        ]
        .into_iter()
        .map(|(b, stance, trust)| {
            RelationRecord {
                a: 1,
                b,
                stance,
                trust,
                last_changed_tick: 0,
            }
            .encode()
        })
        .collect();
    }

    pub fn decoded_factions(&self) -> Vec<FactionRecord> {
        self.factions
            .iter()
            .filter_map(|b| FactionRecord::decode(b).ok())
            .collect()
    }
    pub fn set_factions(&mut self, list: &[FactionRecord]) {
        self.factions = list.iter().map(FactionRecord::encode).collect();
    }
    pub fn decoded_relations(&self) -> Vec<RelationRecord> {
        self.relations
            .iter()
            .filter_map(|b| RelationRecord::decode(b).ok())
            .collect()
    }
    pub fn set_relations(&mut self, list: &[RelationRecord]) {
        self.relations = list.iter().map(RelationRecord::encode).collect();
    }
    pub fn decoded_trades(&self) -> Vec<TradeOffer> {
        self.trades
            .iter()
            .filter_map(|b| TradeOffer::decode(b).ok())
            .collect()
    }
    pub fn set_trades(&mut self, list: &[TradeOffer]) {
        self.trades = list.iter().map(TradeOffer::encode).collect();
    }
    pub fn decoded_raids(&self) -> Vec<RaidSummary> {
        self.raids
            .iter()
            .filter_map(|b| RaidSummary::decode(b).ok())
            .collect()
    }
    pub fn set_raids(&mut self, list: &[RaidSummary]) {
        self.raids = list.iter().map(RaidSummary::encode).collect();
    }
}
