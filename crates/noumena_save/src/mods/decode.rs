//! Decode length-prefixed Postcard collections only after checking their count and charged size.
//! Individual records with fixed layout continue to use the ordinary Postcard decoder.
use super::*;
use crate::{SaveError, ecology::v3};

struct Fields<'a>(&'a [u8]);

impl<'a> Fields<'a> {
    fn get<T: Deserialize<'a>>(&mut self) -> Result<T, SaveError> {
        let (value, rest) = postcard::take_from_bytes(self.0)
            .map_err(|e| SaveError::Corrupt(format!("unreadable format-3 field: {e}")))?;
        self.0 = rest;
        Ok(value)
    }

    fn length(&mut self, label: &str, max: usize) -> Result<usize, SaveError> {
        let count = self.get::<usize>()?;
        if count > max {
            return Err(limit(label));
        }
        if count > self.0.len() {
            return Err(SaveError::Truncated);
        }
        Ok(count)
    }

    fn bytes(&mut self, label: &str, max: usize) -> Result<&'a [u8], SaveError> {
        let n = self.length(label, max)?;
        let (value, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(value)
    }

    fn name(&mut self, max: usize) -> Result<String, SaveError> {
        let bytes = self.bytes("name", max.min(1 << 20))?;
        Ok(std::str::from_utf8(bytes)
            .map_err(|_| SaveError::Corrupt("non-UTF8 name".into()))?
            .to_owned())
    }

    fn items<T>(
        &mut self,
        label: &str,
        max: usize,
        mut read: impl FnMut(&mut Self) -> Result<T, SaveError>,
    ) -> Result<Vec<T>, SaveError> {
        let count = self.length(label, max)?;
        let mut values = Vec::new();
        for _ in 0..count {
            values.push(read(self)?);
        }
        Ok(values)
    }

    fn finish(self) -> Result<(), SaveError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(SaveError::Corrupt("trailing format-3 bytes".into()))
        }
    }
}

fn limit(label: &str) -> SaveError {
    SaveError::Corrupt(format!("{label} exceeds format-3 limit"))
}

const MIB: usize = 1 << 20;
const SESSION_STORAGE: usize = 256 * MIB;
const RECORD_CHARGE: usize = 128;
const EVENT_CHARGE: usize = 24;
const ENTITIES: usize = 1_000_000;

// Even the largest resident animal record fits in 128 encoded bytes, plus a fixed prefix.
pub(crate) const MAX_ECOLOGY_BYTES: u32 = (128 * ENTITIES + 256) as u32;

pub(crate) fn ecology(bytes: &[u8]) -> Result<v3::EcologyData, SaveError> {
    let mut f = Fields(bytes);
    let config = f.get()?;
    let habitat = f.get()?;
    let animals_seeded = f.get()?;
    let plants = f.items("plants", ENTITIES, |f| f.get())?;
    let animals = f.items("animals", ENTITIES - plants.len(), |f| f.get())?;
    let view = f.get()?;
    f.finish()?;
    Ok(v3::EcologyData {
        config,
        habitat,
        animals_seeded,
        plants,
        animals,
        view,
    })
}

pub(crate) fn envelope(bytes: &[u8]) -> Result<Envelope, SaveError> {
    let mut f = Fields(bytes);
    let packages = f.items("packages", 64, |f| {
        let id = f.name(MIB)?;
        let version = f.name(MIB)?;
        let content = f.get()?;
        let state_schema = f.get()?;
        let state = if f.get::<bool>()? {
            Some(f.bytes("package state", MIB)?.to_vec())
        } else {
            None
        };
        Ok(Package {
            id,
            version,
            content,
            state_schema,
            state,
        })
    })?;
    // Charge each name's metadata as well as its UTF-8 bytes. This prevents short names from
    // expanding a compact encoded table into an arbitrarily larger collection.
    let mut names_budget = MAX_ENVELOPE_BYTES as usize;
    let names = f.items("names", names_budget / size_of::<String>(), |f| {
        names_budget = names_budget
            .checked_sub(size_of::<String>())
            .ok_or_else(|| limit("names"))?;
        let name = f.name(names_budget)?;
        names_budget -= name.len();
        Ok(name)
    })?;
    let systems = f.items("systems", 128, |f| Ok((f.name(MIB)?, f.get()?)))?;
    let last_id = f.get()?;
    let mut row_bytes = SESSION_STORAGE;
    let records = f.items("rows", SESSION_STORAGE / RECORD_CHARGE, |f| {
        let component = f.get()?;
        let entity = f.get()?;
        row_bytes = row_bytes
            .checked_sub(RECORD_CHARGE)
            .ok_or_else(|| limit("rows"))?;
        let payload = f.bytes("row payload", row_bytes.min(4 * MIB))?;
        row_bytes -= payload.len();
        Ok(Row {
            component,
            entity,
            payload: payload.to_vec(),
        })
    })?;
    let events = f.items("event windows", 2, |f| {
        let tick = f.get()?;
        let mut remaining = 4 * MIB;
        let items = f.items("events", remaining / EVENT_CHARGE, |f| {
            let topic = f.get()?;
            remaining = remaining
                .checked_sub(EVENT_CHARGE)
                .ok_or_else(|| limit("events"))?;
            let payload = f.bytes("event payload", remaining)?;
            remaining -= payload.len();
            Ok(Event {
                topic,
                payload: payload.to_vec(),
            })
        })?;
        Ok((tick, items))
    })?;
    let grass_override = f.get()?;
    f.finish()?;
    Ok(Envelope {
        packages,
        names,
        systems,
        last_id,
        records,
        events,
        grass_override,
    })
}
