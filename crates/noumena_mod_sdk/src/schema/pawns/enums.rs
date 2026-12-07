//! Shared v0.4 pawn, work, item, structure, zone, and hero ability enums.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Facing {
    #[default]
    South = 0,
    East = 1,
    North = 2,
    West = 3,
}

impl Facing {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::South),
            1 => Some(Self::East),
            2 => Some(Self::North),
            3 => Some(Self::West),
            _ => None,
        }
    }
    #[must_use]
    pub const fn from_delta(dx: i32, dy: i32) -> Self {
        if dx.abs() >= dy.abs() {
            if dx < 0 { Self::West } else { Self::East }
        } else if dy < 0 {
            Self::North
        } else {
            Self::South
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PawnAction {
    #[default]
    Idle = 0,
    Walk = 1,
    Run = 2,
    Work = 3,
    Mine = 4,
    Farm = 5,
    Build = 6,
    Attack = 7,
    Cast = 8,
    Read = 9,
    Eat = 10,
    Sit = 11,
    Sleep = 12,
    Swim = 13,
    Fly = 14,
}

impl PawnAction {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Idle),
            1 => Some(Self::Walk),
            2 => Some(Self::Run),
            3 => Some(Self::Work),
            4 => Some(Self::Mine),
            5 => Some(Self::Farm),
            6 => Some(Self::Build),
            7 => Some(Self::Attack),
            8 => Some(Self::Cast),
            9 => Some(Self::Read),
            10 => Some(Self::Eat),
            11 => Some(Self::Sit),
            12 => Some(Self::Sleep),
            13 => Some(Self::Swim),
            14 => Some(Self::Fly),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WorkKind {
    Mining = 0,
    Build = 1,
    Haul = 2,
    Forage = 3,
    Craft = 4,
}

impl WorkKind {
    pub const ALL: [Self; 5] = [
        Self::Mining,
        Self::Build,
        Self::Haul,
        Self::Forage,
        Self::Craft,
    ];
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Mining),
            1 => Some(Self::Build),
            2 => Some(Self::Haul),
            3 => Some(Self::Forage),
            4 => Some(Self::Craft),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ItemKind {
    Stone = 0,
    Ore = 1,
    Timber = 2,
    CutStone = 3,
    Planks = 4,
    Rations = 5,
    Tool = 6,
}

impl ItemKind {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Stone),
            1 => Some(Self::Ore),
            2 => Some(Self::Timber),
            3 => Some(Self::CutStone),
            4 => Some(Self::Planks),
            5 => Some(Self::Rations),
            6 => Some(Self::Tool),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StructureKind {
    Wall = 0,
    Floor = 1,
    StairUp = 2,
    StairDown = 3,
    Cot = 4,
    Workbench = 5,
    Lantern = 6,
}

impl StructureKind {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Wall),
            1 => Some(Self::Floor),
            2 => Some(Self::StairUp),
            3 => Some(Self::StairDown),
            4 => Some(Self::Cot),
            5 => Some(Self::Workbench),
            6 => Some(Self::Lantern),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ZoneKind {
    Stockpile = 0,
    Growing = 1,
}

impl ZoneKind {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Stockpile),
            1 => Some(Self::Growing),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HeroAbilityKind {
    SurveyPulse = 0,
    DeepStrike = 1,
    ArcaneMend = 2,
    BountifulHarvest = 3,
    InspiringBanner = 4,
}

impl HeroAbilityKind {
    #[must_use]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::SurveyPulse),
            1 => Some(Self::DeepStrike),
            2 => Some(Self::ArcaneMend),
            3 => Some(Self::BountifulHarvest),
            4 => Some(Self::InspiringBanner),
            _ => None,
        }
    }
}
