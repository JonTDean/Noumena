use bevy_app::App;
use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_sim::{SimPlugin, SimSpeed, SimTickSchedule, TickPacing, record_read_error, run_tick};

#[derive(Resource, Default)]
struct Mutations(u32);

#[test]
fn a_latched_input_failure_blocks_direct_and_driven_ticks_despite_speed_changes() {
    let mut app = App::new();
    app.init_resource::<bevy_time::Time>();
    app.add_plugins(SimPlugin {
        seed: 7,
        pacing: TickPacing::Unlimited,
        max_ticks: None,
    });
    app.init_resource::<Mutations>()
        .add_systems(SimTickSchedule, |mut writes: ResMut<Mutations>| {
            writes.0 += 1
        });
    assert!(run_tick(app.world_mut()));
    record_read_error(app.world_mut(), "damaged saved chunk");
    assert_eq!(*app.world().resource::<SimSpeed>(), SimSpeed::Paused);
    app.insert_resource(SimSpeed::X3);
    assert!(!run_tick(app.world_mut()));
    app.update();
    assert_eq!(app.world().resource::<SimTick>().get(), 1);
    assert_eq!(app.world().resource::<Mutations>().0, 1);
    assert_eq!(*app.world().resource::<SimSpeed>(), SimSpeed::Paused);
}
