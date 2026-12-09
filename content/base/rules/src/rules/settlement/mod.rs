//! Root Living Settlements authoritative engine (`T02`, `T03`): idempotent command envelopes,
//! deterministic tick ordering across places/economy/people, and authoritative state hashing.

mod dispatch;
pub mod economy;
pub mod people;
pub mod places;
pub mod query;
mod query_rows;

pub use economy::EconomyState;
pub use people::PeopleState;
pub use places::PlacesState;
pub use query::QueryCache;

use noumena_mod_sdk::{
    Chunk, Host, HostResult, PlanHost,
    schema::settlement::{
        CommandEnvelope, CommandOutcome, CommandResult, MAX_SESSION_ACK_HISTORY, ReasonCode,
        Revision, RuleError,
    },
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use xxhash_rust::xxh3::xxh3_64;

/// Per-session idempotency ledger (`contracts.md` §2): 256 recent acks + monotonic high-water mark.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SessionLedger {
    pub high_water: u64,
    pub recent: VecDeque<(u64, u64, u64, Option<String>)>,
}

/// Complete authoritative v0.5 Living Settlements simulation state.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SettlementEngine {
    pub tick: u64,
    pub revision: u64,
    pub seed: u64,
    pub places: PlacesState,
    pub economy: EconomyState,
    pub people: PeopleState,
    pub sessions: BTreeMap<u64, SessionLedger>,
    /// Authorized colony ownership per session (`session_id -> colony_id`).
    pub session_colonies: BTreeMap<u64, u64>,
}

impl Default for SettlementEngine {
    fn default() -> Self {
        Self::new(42)
    }
}

impl SettlementEngine {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            tick: 0,
            revision: 1,
            seed,
            places: PlacesState::new(),
            economy: EconomyState::with_base_recipes(),
            people: PeopleState::default(),
            sessions: BTreeMap::new(),
            session_colonies: BTreeMap::new(),
        }
    }

    /// Authoritative deterministic state hash covering records, queues, leases, IDs, and sessions.
    #[must_use]
    pub fn state_hash(&self) -> u64 {
        let bytes = postcard::to_stdvec(self).unwrap_or_default();
        xxh3_64(&bytes)
    }

    /// Executes one authenticated, idempotent, revision-checked [`CommandEnvelope`] (`T03`).
    pub fn apply_envelope(&mut self, env: &CommandEnvelope) -> CommandResult {
        let sid = env.session.0;
        let rid = env.request.0;
        if rid == 0 || sid == 0 {
            return reject(rid, self.tick, self.revision, RuleError::Unauthorized);
        }
        // Check foreign colony authorization.
        if let Some(&allowed_col) = self.session_colonies.get(&sid)
            && allowed_col != env.colony.0
        {
            return reject(rid, self.tick, self.revision, RuleError::Unauthorized);
        }
        // Check idempotency cache & high-water mark (`contracts.md` §2).
        let ledger = self.sessions.entry(sid).or_default();
        if let Some(&(_, at, rev, ref err)) = ledger.recent.iter().find(|(id, ..)| *id == rid) {
            return CommandResult {
                request: env.request,
                applied_tick: at,
                revision: Revision(rev),
                outcome: match err {
                    None => CommandOutcome::Applied,
                    Some(code) => CommandOutcome::Rejected(ReasonCode::new(code.clone())),
                },
            };
        }
        if rid < ledger.high_water {
            return reject(rid, self.tick, self.revision, RuleError::ExpiredRequest);
        }
        if let Some(exp) = env.expected_revision
            && exp.0 != self.revision
        {
            return reject(rid, self.tick, self.revision, RuleError::StaleRevision);
        }

        let res = self.dispatch_command(env);
        let outcome_err = match &res {
            Ok(()) => {
                self.revision += 1;
                None
            }
            Err(e) => Some(e.reason_name().to_owned()),
        };
        let ledger = self.sessions.entry(sid).or_default();
        ledger.high_water = ledger.high_water.max(rid);
        ledger
            .recent
            .push_back((rid, self.tick, self.revision, outcome_err.clone()));
        while ledger.recent.len() > MAX_SESSION_ACK_HISTORY {
            ledger.recent.pop_front();
        }
        CommandResult {
            request: env.request,
            applied_tick: self.tick,
            revision: Revision(self.revision),
            outcome: match outcome_err {
                None => CommandOutcome::Applied,
                Some(code) => CommandOutcome::Rejected(ReasonCode::new(code)),
            },
        }
    }

    /// Deterministic single-tick step following `contracts.md` §9 ordering:
    /// room rebuild → social facts → staggered decisions → power → recipes/transit → environment.
    pub fn step_tick(&mut self) {
        self.tick += 1;
        let t = self.tick;
        if !self.places.room_index.dirty_seeds.is_empty() {
            let b = self.places.sdk_buildings();
            self.places
                .room_index
                .rebuild(&b, places::DEFAULT_REBUILD_BUDGET);
        }
        self.people.drain_facts(t);
        self.people.step_decisions(t);
        if t.is_multiple_of(15) {
            let _ = self.economy.power.step_networks();
            let vids: Vec<u64> = self.economy.transit.vehicles.keys().copied().collect();
            for vid in vids {
                let _ = self.economy.transit.step_vehicle(vid, 15);
            }
        }
        if t.is_multiple_of(60) {
            let b = self.places.sdk_buildings();
            places::step_environment(
                &mut self.places.room_index,
                &b,
                self.places.exterior_temp_tenths_c,
            );
            self.economy.step_freshness(60);
        }
    }
}

fn reject(rid: u64, tick: u64, rev: u64, err: RuleError) -> CommandResult {
    CommandResult {
        request: noumena_mod_sdk::schema::settlement::RequestId(rid),
        applied_tick: tick,
        revision: Revision(rev),
        outcome: CommandOutcome::Rejected(ReasonCode::new(err.reason_name())),
    }
}

/// Zero-footprint public mod plan hook for `noumena.base:settlement`.
pub fn plan_settlement(_host: &dyn PlanHost) -> HostResult<Vec<Chunk>> {
    Ok(Vec::new())
}

/// Public mod run hook for `noumena.base:settlement` (dormant in uninhabited ecology worlds).
pub fn run_settlement(_host: &mut dyn Host) -> HostResult<()> {
    Ok(())
}
