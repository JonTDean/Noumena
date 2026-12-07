use bevy_math::IVec3;
use noumena_server::{ClientMessage, ServerMessage};
use noumena_sim::SimSpeed;

use crate::support::{Server, config};
use crate::view_at;

fn debug_config() -> noumena_server::ServerConfig {
    let mut cfg = config();
    cfg.allow_debug_commands = true;
    cfg
}

#[cfg(not(feature = "dev"))]
#[test]
fn production_rejects_step_ticks() {
    let mut server = Server::new(&config());
    let before = noumena_server::status(&mut server.app).unwrap();
    let messages = server.send(ClientMessage::StepTicks(1));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::CommandRejected(_)))
    );
    assert_eq!(noumena_server::status(&mut server.app).unwrap(), before);
}

#[test]
fn local_debug_server_steps_ticks_deterministically_while_paused() {
    let mut a = Server::new(&debug_config());
    let mut b = Server::new(&debug_config());
    let messages = a.send(ClientMessage::StepTicks(10));
    let expected = noumena_server::status(&mut a.app).unwrap();
    assert_eq!(expected.tick, 10);
    assert_eq!(expected.speed, SimSpeed::Paused);
    assert!(messages.contains(&ServerMessage::Status(expected)));

    for _ in 0..10 {
        b.send(ClientMessage::StepTicks(1));
    }
    let single_stepped = noumena_server::status(&mut b.app).unwrap();
    assert_eq!(single_stepped.tick, expected.tick);
    assert_eq!(single_stepped.state_hash, expected.state_hash);
}

#[test]
fn step_ticks_rejects_invalid_counts_and_unpaused_speed() {
    let mut server = Server::new(&debug_config());
    for bad in [0, 101] {
        let messages = server.send(ClientMessage::StepTicks(bad));
        assert!(
            messages
                .iter()
                .any(|m| matches!(m, ServerMessage::CommandRejected(_))),
            "expected rejection for count {bad}"
        );
    }
    server.send(ClientMessage::SetSpeed(SimSpeed::X1));
    let messages = server.send(ClientMessage::StepTicks(1));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::CommandRejected(_)))
    );
}

#[test]
fn local_debug_server_accepts_breach_and_updates_hash() {
    let mut server = Server::new(&debug_config());
    let at = IVec3::new(160, 160, 2);
    let before = server
        .send(view_at(at))
        .into_iter()
        .find_map(|m| match m {
            ServerMessage::Status(status) => Some(status),
            _ => None,
        })
        .unwrap();
    let messages = server.send(ClientMessage::DebugBreach(at));
    let expected = noumena_server::status(&mut server.app).unwrap();
    assert_eq!(expected.tick, before.tick);
    assert_ne!(expected.state_hash, before.state_hash);
    assert!(messages.contains(&ServerMessage::Status(expected)));
}
