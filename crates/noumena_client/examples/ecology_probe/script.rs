use super::*;
pub(super) fn step(world: &mut World) {
    world.resource_scope(advance);
}

fn advance(world: &mut World, mut run: Mut<Run>) {
    let ready = world.resource::<probe::ReadyFrames>().get();
    let view = *world.resource::<RenderView>();
    let Some(status) = world.resource::<LatestServerStatus>().0 else {
        return;
    };
    let (plants, grazers) = world
        .query::<&LifeBatch>()
        .iter(world)
        .fold((0, 0), |(p, g), b| (p + b.plants, g + b.grazers));
    let saved = world.resource_mut::<probe::Saved>().0.take();
    let messages = &world.resource::<ServerMessages>().0;
    for m in messages {
        match m {
            ServerMessage::CommandRejected(e)
            | ServerMessage::SaveResult(Err(e))
            | ServerMessage::LoadResult(Err(e)) => panic!("acceptance protocol failed: {e}"),
            ServerMessage::EcologyPage(p)
                if matches!(run.stage, Stage::Restored | Stage::Continue) =>
            {
                for e in &p.occupants {
                    if matches!(e.kind, LifeKind::MeadowGrazer { .. }) {
                        let pos = p.coord.origin()
                            + IVec3::new(
                                i32::from(e.tile % 32),
                                i32::from(e.tile / 32),
                                p.level - p.coord.origin().z,
                            );
                        if let Some(old) = run.positions.insert(e.id, pos)
                            && old != pos
                            && run.moved.is_none()
                        {
                            run.moved = Some((e.id, old, pos));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let shot = |world: &mut World, name: &str, dir: &std::path::Path| {
        println!(
            "capture={name} tick={} speed={:?} view={:?} batches_plants={plants} batches_grazers={grazers}",
            status.tick, status.speed, view
        );
        probe::capture(&mut world.commands(), dir.join(name));
    };
    match run.stage {
        Stage::Menu if plants > 0 && grazers > 0 && full(world, view) && ready >= 3 => {
            run.first = view;
            key(world, KeyCode::Escape, Pressed);
            run.stage = Stage::Scene;
        }
        Stage::Scene => {
            run.frame += 1;
            if run.frame >= 8 && ready >= 3 {
                key(world, KeyCode::Escape, Released);
                shot(world, "01-habitat.png", &run.dir);
                run.stage = Stage::FirstShot;
            }
        }
        Stage::FirstShot if saved.is_some() => {
            key(world, KeyCode::KeyD, Pressed);
            key(world, KeyCode::PageUp, Pressed);
            run.stage = Stage::Pan;
        }
        Stage::Pan if view.level == run.first.level + 1 && view.min.x >= run.first.min.x + 12 => {
            key(world, KeyCode::KeyD, Released);
            key(world, KeyCode::PageUp, Released);
            run.stage = Stage::Shifted;
            run.frame = 0;
        }
        Stage::Shifted if full(world, view) && ready >= 3 && plants > 0 && grazers > 0 => {
            run.frame += 1;
            if run.frame >= 8 {
                shot(world, "02-pan-level.png", &run.dir);
                run.saved = view;
                run.stage = Stage::SecondShot;
            }
        }
        Stage::SecondShot if saved.is_some() => {
            command(
                world,
                ClientMessage::Save(run.dir.join("continuation.nsave")),
            );
            run.stage = Stage::Save;
        }
        Stage::Save
            if messages
                .iter()
                .any(|m| matches!(m, ServerMessage::SaveResult(Ok(())))) =>
        {
            key(world, KeyCode::KeyD, Pressed);
            key(world, KeyCode::PageDown, Pressed);
            run.stage = Stage::Away;
        }
        Stage::Away if view.level == run.first.level && view.min.x >= run.saved.min.x + 12 => {
            println!("before_load view={view:?}");
            key(world, KeyCode::KeyD, Released);
            key(world, KeyCode::PageDown, Released);
            command(
                world,
                ClientMessage::Load(run.dir.join("continuation.nsave")),
            );
            run.stage = Stage::Load;
        }
        Stage::Load
            if messages
                .iter()
                .any(|m| matches!(m, ServerMessage::LoadResult(Ok(())))) =>
        {
            println!("load_ok tick={} view={view:?}", status.tick);
            assert_eq!(view.level, run.saved.level);
            assert!((view.min - run.saved.min).abs().max_element() <= 1);
            assert_eq!(status.tick, 0);
            run.stage = Stage::Restored;
        }
        Stage::Restored if !run.positions.is_empty() && full(world, view) => {
            command(world, ClientMessage::SetSpeed(SimSpeed::X1));
            run.stage = Stage::Continue;
        }
        Stage::Continue
            if status.tick >= 30
                && run.moved.is_some()
                && plants > 0
                && grazers > 0
                && ready >= 3 =>
        {
            println!("continued_grazer={:?}", run.moved.unwrap());
            shot(world, "03-resumed.png", &run.dir);
            run.stage = Stage::ThirdShot;
        }
        Stage::ThirdShot if saved.is_some() => {
            let ready = world.resource::<probe::ReadyFrames>().clone();
            probe::exit(&mut world.commands(), &ready, AppExit::Success);
            run.stage = Stage::Done;
        }
        _ => {}
    }
}
