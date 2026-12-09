//! Shared v0.4 pawn, work, item, structure, zone, and hero ability enums.

macro_rules! u8_enum {
    ($name:ident { $($variant:ident = $val:expr),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum $name { $($variant = $val),+ }
        impl $name {
            #[must_use]
            pub const fn from_u8(v: u8) -> Option<Self> {
                match v { $($val => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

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
        const ALL: [PawnAction; 15] = [
            PawnAction::Idle,
            PawnAction::Walk,
            PawnAction::Run,
            PawnAction::Work,
            PawnAction::Mine,
            PawnAction::Farm,
            PawnAction::Build,
            PawnAction::Attack,
            PawnAction::Cast,
            PawnAction::Read,
            PawnAction::Eat,
            PawnAction::Sit,
            PawnAction::Sleep,
            PawnAction::Swim,
            PawnAction::Fly,
        ];
        if (v as usize) < ALL.len() {
            Some(ALL[v as usize])
        } else {
            None
        }
    }
}

u8_enum!(WorkKind {
    Mining = 0,
    Build = 1,
    Haul = 2,
    Forage = 3,
    Craft = 4,
});

impl WorkKind {
    pub const ALL: [Self; 5] = [
        Self::Mining,
        Self::Build,
        Self::Haul,
        Self::Forage,
        Self::Craft,
    ];
}

u8_enum!(ItemKind {
    Stone = 0,
    Ore = 1,
    Timber = 2,
    CutStone = 3,
    Planks = 4,
    Rations = 5,
    Tool = 6,
});

u8_enum!(StructureKind {
    Wall = 0,
    Floor = 1,
    StairUp = 2,
    StairDown = 3,
    Cot = 4,
    Workbench = 5,
    Lantern = 6,
    Track = 7,
    Chest = 8,
    Hearth = 9,
    Door = 10,
});

impl StructureKind {
    /// Returns true for placeable/interactable fixtures that retain an in-world sprite once built.
    #[must_use]
    pub const fn keeps_fixture(self) -> bool {
        matches!(
            self,
            Self::Cot
                | Self::Workbench
                | Self::Lantern
                | Self::Track
                | Self::Chest
                | Self::Hearth
                | Self::Door
        )
    }
}

u8_enum!(ZoneKind {
    Stockpile = 0,
    Growing = 1,
});

u8_enum!(HeroAbilityKind {
    SurveyPulse = 0,
    DeepStrike = 1,
    ArcaneMend = 2,
    BountifulHarvest = 3,
    InspiringBanner = 4,
});
