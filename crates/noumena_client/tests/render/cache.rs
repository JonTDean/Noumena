use bevy::prelude::*;
use noumena_client::{
    ServerMessages,
    render::{RenderPlugin, RenderView, shade::ground_heights, slices::SliceStore},
};
use noumena_server::ServerMessage;
use noumena_world::{ChunkCoord, MaterialIndex, Shape, Tile, WorldConfig};

use super::fixtures::*;

#[test]
fn ground_height_finds_highest_non_open_tile() {
    let mut app = view_app(17, [0, 0], [32, 32]);
    deliver(
        &mut app,
        vec![
            full(coord(0, 15), 15, floor()),
            full(coord(0, 16), 16, open()),
            full(coord(0, 17), 17, floor()),
            delta(coord(0, 17), 17, vec![(1, open().bits())]),
        ],
    );
    let store = app.world().resource::<SliceStore>();
    let stack = store.stack(17);
    assert_eq!(ground_heights(&stack, 0, 0), Some(17));
    assert_eq!(ground_heights(&stack, 1, 0), Some(15));
    assert_eq!(ground_heights(&store.stack(16), 0, 0), Some(15));
    assert_eq!(ground_heights(&stack, 32, 0), None);
}

#[test]
fn malformed_packets_leave_previous_slice_intact() {
    let mut app = view_app(2, [0, 0], [32, 32]);
    let key = coord(0, 2);
    deliver(&mut app, vec![full(key, 2, floor())]);
    let invalid_shape = 15 << 12;
    let invalid_liquid = 3 << 16;
    let invalid_material = Tile::new(MaterialIndex(4095), Shape::Floor).bits();
    for tiles in [
        vec![open().bits(); 1023],
        vec![invalid_shape; 1024],
        vec![invalid_liquid; 1024],
        vec![invalid_material; 1024],
    ] {
        deliver(
            &mut app,
            vec![ServerMessage::ChunkSlice {
                coord: key,
                level: 2,
                tiles,
            }],
        );
        assert!(
            app.world()
                .resource::<SliceStore>()
                .tiles(key, 2)
                .unwrap()
                .iter()
                .all(|tile| *tile == floor())
        );
    }
    for changes in [
        vec![(0, open().bits()), (1024, open().bits())],
        vec![(0, open().bits()), (1, invalid_shape)],
    ] {
        deliver(&mut app, vec![delta(key, 2, changes)]);
        assert_eq!(
            app.world().resource::<SliceStore>().tiles(key, 2).unwrap()[0],
            floor()
        );
    }
    deliver(
        &mut app,
        vec![full(ChunkCoord(IVec3::new(0, 0, 1)), 2, open())],
    );
    assert!(
        app.world()
            .resource::<SliceStore>()
            .tiles(ChunkCoord(IVec3::new(0, 0, 1)), 2)
            .is_none()
    );
}

#[test]
fn overlap_survives_view_change_and_world_reset_clears_slices() {
    let mut app = view_app(2, [16, 0], [48, 32]);
    let old = coord(0, 2);
    let retained = coord(1, 2);
    let outside = coord(2, 2);
    deliver(
        &mut app,
        vec![full(old, 2, floor()), full(retained, 2, floor())],
    );
    *app.world_mut().resource_mut::<RenderView>() = RenderView {
        level: 2,
        min: IVec2::new(32, 0),
        max: IVec2::new(64, 32),
    };
    deliver(
        &mut app,
        vec![full(old, 2, open()), full(outside, 2, open())],
    );
    let store = app.world().resource::<SliceStore>();
    assert!(store.tiles(old, 2).is_none());
    assert!(store.tiles(outside, 2).is_none());
    assert_eq!(store.tiles(retained, 2).unwrap()[0], floor());

    deliver(
        &mut app,
        vec![ServerMessage::WorldReset {
            content: noumena_sim::base_packages(&[]).unwrap().content_identity(),
            view: None,
            seed: 20,
            config: WorldConfig::default(),
            materials: vec!["noumena.base:air".into()],
        }],
    );
    let store = app.world().resource::<SliceStore>();
    assert!(store.tiles(retained, 2).is_none());
    deliver(&mut app, vec![full(retained, 2, floor())]);
    assert!(
        app.world()
            .resource::<SliceStore>()
            .tiles(retained, 2)
            .is_none()
    );
    deliver(&mut app, vec![full(retained, 2, open())]);
    assert_eq!(
        app.world()
            .resource::<SliceStore>()
            .tiles(retained, 2)
            .unwrap()[0],
        open()
    );
}

#[test]
fn render_plugin_can_use_an_app_without_window_or_gpu() {
    let mut app = App::new();
    app.add_plugins(RenderPlugin);
    app.world_mut().resource_mut::<ServerMessages>().0.clear();
    app.update();
}
