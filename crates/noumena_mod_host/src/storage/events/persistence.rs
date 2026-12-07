use super::{EventLog, TickEvents, event_charge};
use crate::package::Registry;
use noumena_mod_sdk::abi::MAX_TICK_EVENT_BYTES;
use noumena_save::mods;
use xxhash_rust::xxh3::Xxh3;

impl EventLog {
    fn retained(&self) -> impl Iterator<Item = &TickEvents> {
        self.previous.iter().chain(std::iter::once(&self.current))
    }

    pub fn snapshot(&self) -> Vec<(u64, Vec<mods::Event>)> {
        self.retained()
            .map(|window| {
                (
                    window.tick,
                    window
                        .items
                        .iter()
                        .map(|e| mods::Event {
                            topic: e.topic,
                            payload: e.payload.clone(),
                        })
                        .collect(),
                )
            })
            .collect()
    }

    pub fn restore(
        registry: &Registry,
        tick: u64,
        windows: Vec<(u64, Vec<mods::Event>)>,
    ) -> Result<Self, String> {
        let expected = tick.checked_sub(1).into_iter().chain(std::iter::once(tick));
        if !windows.iter().map(|w| w.0).eq(expected) {
            return Err("invalid saved event window".into());
        }
        let mut log = Self::new(tick.saturating_sub(1));
        for (time, events) in windows {
            log.advance_tick(time);
            for event in events {
                if !registry.is_event(event.topic)
                    || log.current.bytes + event_charge(event.payload.len()) > MAX_TICK_EVENT_BYTES
                {
                    return Err("invalid saved event topic or tick byte limit".into());
                }
                log.commit_current(vec![(event.topic, event.payload)]);
            }
        }
        Ok(log)
    }

    pub fn fingerprint(&self) -> u128 {
        let mut hash = Xxh3::new();
        hash.update(b"noumena:events:1\0");
        for window in self.retained() {
            hash.update(&window.tick.to_le_bytes());
            hash.update(&(window.items.len() as u64).to_le_bytes());
            for event in &window.items {
                hash.update(&event.topic.to_le_bytes());
                hash.update(&(event.payload.len() as u64).to_le_bytes());
                hash.update(&event.payload);
            }
        }
        hash.digest128()
    }
}
