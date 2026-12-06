#![forbid(unsafe_code)]
use bindings::noumena::api::types::{InputEvent, Instance};
use noumena_mod_sdk::{
    Coord, EntityId, HostResult,
    guest::bindings::client as bindings,
    schema::{Draw, encode_draws},
};

struct FieldGuide;

fn resting_draws(instances: &[Instance]) -> HostResult<Vec<u8>> {
    let mut draws = Vec::new();
    for animal in instances.iter().filter(|i| i.state == [1, 1]) {
        let p = animal.position;
        draws.push(Draw {
            entity: EntityId::new(animal.entity)?,
            position: Coord {
                x: p.x,
                y: p.y,
                z: p.z,
            },
            appearance: animal.appearance,
            rgba: 0xa6ddffff,
            frame: 2,
        });
    }
    encode_draws(&draws)
}

impl bindings::Guest for FieldGuide {
    fn present(_: u64, instances: Vec<Instance>, _: Vec<InputEvent>) -> u32 {
        match resting_draws(&instances) {
            Ok(bytes) => bindings::noumena::api::client::publish_draws(&bytes),
            Err(error) => error.code as u32,
        }
    }
}

bindings::export_client!(FieldGuide with_types_in bindings);
