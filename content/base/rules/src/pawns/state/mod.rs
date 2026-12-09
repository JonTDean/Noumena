//! Authoritative pawn state, needs/skills/moods/relationships, world objects, and embark spawning.

pub mod codec;
pub mod embark;
pub mod needs;
pub mod world_objects;

pub(crate) use codec::{BinReader, malformed, put_coord};

use noumena_mod_sdk::{
    Coord,
    schema::{
        Facing, HeroAbilityKind, ItemKind, PawnAction, StructureKind, TacticalOrder, WorkKind,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveJob {
    OrderMove(Coord),
    OrderHold,
    OrderPatrol(Coord, Coord),
    OrderGather(Coord),
    OrderBuild(Coord, StructureKind),
    Mine(Coord),
    Harvest(Coord),
    BuildBlueprint(u64, Coord),
    HaulItem(u64, Coord, Coord),
    Craft(Coord, ItemKind),
    Rest,
    Eat,
    Custom(u16, Coord),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PawnRecord {
    pub pos: Coord,
    pub facing: Facing,
    pub action: PawnAction,
    pub is_hero: bool,
    pub calling: u8,
    pub skills: [u8; 5],
    pub xp: [u16; 5],
    pub needs: [u16; 4],
    pub mood: u8,
    pub health: u8,
    pub ability_cd: u16,
    pub work_priorities: [u8; 5],
    pub inventory: [u16; 7],
    pub active_slot: u8,
    pub carrying: Option<(ItemKind, u16)>,
    pub job: Option<ActiveJob>,
    pub job_progress: u16,
    pub relationships: Vec<(u64, i8)>,
    pub name: String,
    pub last_tick: u64,
}

impl PawnRecord {
    #[must_use]
    pub fn new_founder(
        pos: Coord,
        calling: u8,
        is_hero: bool,
        skills: [u8; 5],
        name: String,
        tick: u64,
    ) -> Self {
        let mut inventory = [0u16; 7];
        inventory[ItemKind::Stone as usize] = 16;
        inventory[ItemKind::Timber as usize] = 12;
        inventory[ItemKind::Planks as usize] = 8;
        inventory[ItemKind::Rations as usize] = 6;
        inventory[ItemKind::Tool as usize] = 2;
        Self {
            pos,
            facing: Facing::South,
            action: PawnAction::Idle,
            is_hero,
            calling,
            skills,
            xp: [0; 5],
            needs: [80, 60, 120, 100],
            mood: 88,
            health: 100,
            ability_cd: 0,
            work_priorities: [2; 5],
            inventory,
            active_slot: 0,
            carrying: None,
            job: None,
            job_progress: 0,
            relationships: Vec::new(),
            name,
            last_tick: tick,
        }
    }

    #[must_use]
    pub fn priority(&self, work: WorkKind) -> u8 {
        self.work_priorities[work as usize]
    }

    pub fn add_xp(&mut self, work: WorkKind, amount: u16) {
        let idx = work as usize;
        self.xp[idx] = self.xp[idx].saturating_add(amount);
        while self.xp[idx] >= 100 && self.skills[idx] < 20 {
            self.xp[idx] -= 100;
            self.skills[idx] += 1;
        }
    }

    #[must_use]
    pub fn calling_ability(&self) -> HeroAbilityKind {
        HeroAbilityKind::from_u8(self.calling % 5).unwrap_or(HeroAbilityKind::SurveyPulse)
    }

    pub fn from_order(order: TacticalOrder, origin: Coord) -> Option<ActiveJob> {
        match order {
            TacticalOrder::Move(c) | TacticalOrder::AttackMove(c) | TacticalOrder::Rally(c) => {
                Some(ActiveJob::OrderMove(c))
            }
            TacticalOrder::Stop | TacticalOrder::HeroAbility(_, _) => None,
            TacticalOrder::Hold => Some(ActiveJob::OrderHold),
            TacticalOrder::Patrol(c) => Some(ActiveJob::OrderPatrol(origin, c)),
            TacticalOrder::Gather(c) => Some(ActiveJob::OrderGather(c)),
            TacticalOrder::Build(c, s) => Some(ActiveJob::OrderBuild(c, s)),
        }
    }
}
