#![forbid(unsafe_code)]
use noumena_mod_sdk::{
    Chunk, ComponentId, EntityId, FaultCode, Host, HostError, HostResult, MigrationHost, PlanHost,
    Query, Rule,
    abi::{Command, Records},
    schema::{Activity, Animal, DefinitionKey, DefinitionKind, SpeciesDefinition},
};

const REST_PERIOD: u64 = 4;
struct MossHare;

fn species(host: &dyn PlanHost) -> HostResult<SpeciesDefinition> {
    let key = DefinitionKey::Name("example.creature:moss_hare".into());
    let defs = host.definitions(&[key])?;
    let kind = defs.first().and_then(Option::as_ref).map(|d| &d.kind);
    match kind {
        Some(DefinitionKind::Species(species)) => Ok(species.clone()),
        _ => Err(HostError::new(
            FaultCode::Incompatible,
            "missing moss hare species",
        )),
    }
}

fn next_animal(
    host: &dyn PlanHost,
    component: ComponentId,
    after: EntityId,
) -> HostResult<Option<(EntityId, Animal)>> {
    let batch = host.query(Query {
        component,
        after,
        limit: 1,
        due: None,
        bounds: None,
    })?;
    let records = Records::decode(&batch.bytes)?;
    records
        .iter()
        .next()
        .map(|r| Ok((r.entity, Animal::decode(r.payload)?)))
        .transpose()
}

fn saved_id(state: &[u8]) -> HostResult<EntityId> {
    let bytes = state
        .try_into()
        .map_err(|_| HostError::new(FaultCode::Malformed, "expected an eight-byte hare ID"))?;
    EntityId::new(u64::from_le_bytes(bytes))
}

impl Rule for MossHare {
    fn initialize(&self, host: &mut dyn Host) -> HostResult<Vec<u8>> {
        let species = species(host)?;
        let (_, founder) =
            next_animal(host, species.component, EntityId::START)?.ok_or_else(|| {
                HostError::new(FaultCode::Unavailable, "moss hare needs a meadow founder")
            })?;
        let tick = host.context()?.tick;
        let hare = Animal {
            species: species.species,
            position: founder.position,
            activity: Activity::Wandering,
            hunger: 0,
            fatigue: 0,
            age_ticks: 0,
            reproduce_after: 0,
            last_accounted: tick,
            next_update: tick.saturating_add(1),
        };
        let receipt = host.submit(&[Command::Spawn {
            component: species.component,
            payload: &hare.encode()?,
        }])?;
        let [id] = receipt.spawned.as_slice() else {
            return Err(HostError::new(
                FaultCode::Protocol,
                "expected one spawn receipt",
            ));
        };
        Ok(id.get().to_le_bytes().to_vec())
    }

    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        // Updating an animal record needs no terrain access.
        Ok(Vec::new())
    }

    fn run(&self, host: &mut dyn Host, _: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        let id = saved_id(state)?;
        let species = species(host)?;
        let after = if id.get() == 1 {
            EntityId::START
        } else {
            EntityId::new(id.get() - 1)?
        };
        if let Some((found, mut hare)) = next_animal(host, species.component, after)?
            && found == id
            && hare.species == species.species
        {
            let tick = host.context()?.tick;
            hare.age_ticks = hare.age_ticks.saturating_add(1);
            hare.last_accounted = tick;
            hare.next_update = tick.saturating_add(1);
            hare.activity = if tick.is_multiple_of(REST_PERIOD) {
                Activity::Resting
            } else {
                Activity::Wandering
            };
            host.submit(&[Command::Put {
                entity: id,
                component: species.component,
                payload: &hare.encode()?,
            }])?;
        }
        Ok(state.to_vec())
    }

    fn migrate(
        &self,
        _: &mut dyn MigrationHost,
        from: u32,
        to: u32,
        state: &[u8],
    ) -> HostResult<Vec<u8>> {
        if (from, to) != (1, 1) {
            return Err(HostError::new(
                FaultCode::Incompatible,
                "unsupported moss hare schema",
            ));
        }
        saved_id(state)?;
        Ok(state.to_vec())
    }
}

noumena_mod_sdk::export_rule!(MossHare);
