use bevy_app::{App, Update};
use bevy_ecs::prelude::*;
use std::{
    io::{self, BufRead},
    sync::{Mutex, mpsc},
    thread,
};

pub(super) fn install(app: &mut App) -> Result<(), String> {
    if !cfg!(debug_assertions) {
        return Err("reload requires a development build".into());
    }
    let (request, commands) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("noumena-console".into())
        .spawn(move || {
            for line in io::stdin().lock().lines().map_while(Result::ok) {
                match line.trim() {
                    "reload" => {
                        if request.send(()).is_err() {
                            break;
                        }
                    }
                    "" => {}
                    _ => eprintln!("available command: reload"),
                }
            }
        })
        .map_err(|e| e.to_string())?;
    let mut commands = Mutex::new(commands);
    app.add_systems(
        Update,
        (move |world: &mut World| {
            if commands
                .get_mut()
                .expect("exclusive console")
                .try_recv()
                .is_ok()
            {
                match noumena_server::reload_packages(world, None) {
                    Ok(result) => eprintln!(
                        "reloaded packages at tick {}: {:032x}",
                        result.tick, result.content
                    ),
                    Err(error) => eprintln!("reload rejected: {error}"),
                }
            }
        })
        .before(noumena_sim::SimUpdateSet),
    );
    Ok(())
}
