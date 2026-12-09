//! v0.5 Living Settlements shared SDK contract: stable IDs, error/reason codes, command envelopes,
//! paginated read-only query projections, and people/places/economy authoritative records.

pub mod commands;
pub mod economy;
pub mod people;
pub mod places;

pub use commands::{CommandEnvelope, CommandOutcome, CommandResult, SettlementCommand};

/// Canonical bounds enforced by every Living Settlements codec and admission path.
pub const MAX_NAME_BYTES: usize = 128;
pub const MAX_DESC_BYTES: usize = 1024;
pub const MAX_PAGE_ROWS: usize = 128;
pub const MAX_PAGE_BYTES: usize = 65_536;
pub const MAX_BULK_CELLS: usize = 4096;
pub const MAX_SESSION_ACK_HISTORY: usize = 256;
pub const MAX_EDGES_PER_PAWN: usize = 64;
pub const MAX_RECENT_MEMORIES: usize = 128;
pub const MAX_PINNED_MEMORIES: usize = 32;
pub const MAX_FACT_QUEUE: usize = 65_536;
pub const MAX_FACTS_PER_TICK: usize = 256;
pub const MAX_DECISIONS_PER_TICK: usize = 64;
pub const DEFAULT_DECISION_INTERVAL: u64 = 60;
pub const DEFAULT_LEASE_TICKS: u64 = 600;
pub const CONVERSATION_COOLDOWN_TICKS: u64 = 3_600;
pub const TICKS_PER_DAY: u64 = 72_000;
pub const SCORE_MIN: i16 = -1000;
pub const SCORE_MAX: i16 = 1000;

macro_rules! id_newtype {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u64);
        impl $name {
            #[must_use]
            pub const fn is_valid(self) -> bool {
                self.0 != 0
            }
        }
    };
}

id_newtype!(ColonyId);
id_newtype!(SessionId);
id_newtype!(RequestId);
id_newtype!(Revision);
id_newtype!(EventId);
id_newtype!(ReservationId);
id_newtype!(RoomId);
id_newtype!(RouteId);

/// Bounded score validator (`-1000..=1000`).
#[must_use]
pub const fn valid_score(v: i16) -> bool {
    v >= SCORE_MIN && v <= SCORE_MAX
}

/// Bounded magnitude validator (`0..=1000`).
#[must_use]
pub const fn valid_permille(v: u16) -> bool {
    v <= 1000
}

/// Typed, mod-extensible explanation / failure reason (`namespace:name` + bounded scalar args).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReasonCode {
    pub definition: String,
    pub args: Vec<i64>,
}

impl ReasonCode {
    #[must_use]
    pub fn new(definition: impl Into<String>) -> Self {
        Self {
            definition: definition.into(),
            args: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_args(definition: impl Into<String>, args: Vec<i64>) -> Self {
        Self {
            definition: definition.into(),
            args,
        }
    }
}

/// Unified authoritative rule/transaction/query error surface (`contracts.md` §6 & §8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleError {
    MissingInput,
    NoCapacity,
    NoAccess,
    NoRoute,
    StaleRevision,
    Occupied,
    NoPower,
    NoFuel,
    Incapacitated,
    InvalidDefinition,
    QuotaExceeded,
    Overflow,
    ExpiredRequest,
    ExpiredReservation,
    SnapshotExpired,
    QueryTooBroad,
    NotFound,
    Unauthorized,
}

impl RuleError {
    #[must_use]
    pub const fn reason_name(self) -> &'static str {
        match self {
            Self::MissingInput => "noumena.base:missing_input",
            Self::NoCapacity => "noumena.base:no_capacity",
            Self::NoAccess => "noumena.base:no_access",
            Self::NoRoute => "noumena.base:no_route",
            Self::StaleRevision => "noumena.base:stale_revision",
            Self::Occupied => "noumena.base:occupied",
            Self::NoPower => "noumena.base:no_power",
            Self::NoFuel => "noumena.base:no_fuel",
            Self::Incapacitated => "noumena.base:incapacitated",
            Self::InvalidDefinition => "noumena.base:invalid_definition",
            Self::QuotaExceeded => "noumena.base:quota_exceeded",
            Self::Overflow => "noumena.base:overflow",
            Self::ExpiredRequest => "noumena.base:expired_request",
            Self::ExpiredReservation => "noumena.base:expired_reservation",
            Self::SnapshotExpired => "noumena.base:snapshot_expired",
            Self::QueryTooBroad => "noumena.base:query_too_broad",
            Self::NotFound => "noumena.base:not_found",
            Self::Unauthorized => "noumena.base:unauthorized",
        }
    }
}

/// Read-only inspector query section (`contracts.md` §8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuerySection {
    Dossier,
    Relations,
    Memories,
    Rooms,
    Households,
    Institutions,
    Production,
    Storage,
    Utilities,
    Research,
    Health,
    Transit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completeness {
    Complete,
    MoreAvailable,
}

/// Paginated read-only projection request (`<= 128` rows, `<= 64 KiB` per page).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryRequest {
    pub session: SessionId,
    pub colony: ColonyId,
    pub subject: Option<u64>,
    pub section: QuerySection,
    pub cursor: Option<(u64, u32)>,
    pub limit: u16,
    pub known_revision: Option<Revision>,
}

/// Single typed inspector row returned by `QueryPage`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryRow {
    pub entity_id: u64,
    pub revision: Revision,
    pub label: String,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryPage {
    pub revision: Revision,
    pub tick: u64,
    pub rows: Vec<QueryRow>,
    pub next_cursor: Option<(u64, u32)>,
    pub completeness: Completeness,
}
