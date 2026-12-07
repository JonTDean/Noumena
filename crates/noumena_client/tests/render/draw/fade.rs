use super::*;

#[test]
fn navigating_a_full_stack_keeps_retained_meshes_when_ground_is_unchanged() {
    for bottom in [open(), floor()] {
        let mut app = view_app(4, [0, 0], [32, 32]);
        let mut messages = vec![full(coord(0, 0), 0, bottom)];
        messages.extend((1..=4).map(|level| full(coord(0, level), level, floor())));
        deliver(&mut app, messages);
        let retained: Vec<_> = (1..=4)
            .map(|level| terrain_at(&mut app, 4, level))
            .collect();

        app.world_mut().resource_mut::<RenderView>().level = 5;
        app.update();
        for (level, (&original, alpha)) in
            (1..=4).zip(retained.iter().zip([0.316_406_25, 0.421_875, 0.5625, 0.75]))
        {
            assert_eq!(
                terrain_at(&mut app, 5, level),
                original,
                "evicted {bottom:?}"
            );
            assert_tint(&app, original.2, alpha);
        }

        app.world_mut().resource_mut::<RenderView>().level = 4;
        deliver(&mut app, vec![full(coord(0, 0), 0, bottom)]);
        for (level, (&original, alpha)) in
            (1..=4).zip(retained.iter().zip([0.421_875, 0.5625, 0.75, 1.0]))
        {
            assert_eq!(
                terrain_at(&mut app, 4, level),
                original,
                "received {bottom:?}"
            );
            assert_tint(&app, original.2, alpha);
        }
    }
}

fn terrain_at(
    app: &mut App,
    current: i32,
    level: i32,
) -> (Entity, AssetId<Mesh>, AssetId<ColorMaterial>) {
    layer(
        app.world_mut(),
        Vec3::new(0.0, 0.0, -2.0 * (current - level) as f32),
    )
}

fn assert_tint(app: &App, id: AssetId<ColorMaterial>, alpha: f32) {
    let materials = app.world().resource::<Assets<ColorMaterial>>();
    assert_eq!(materials.get(id).unwrap().color.alpha(), alpha);
}

#[test]
fn receiving_and_evicting_an_open_shaft_changes_the_rim() {
    use noumena_client::render::shade::ground_heights;
    let mut app = view_app(16, [0, 0], [64, 32]);
    deliver(&mut app, vec![full(coord(0, 16), 16, floor())]);
    let flat = terrain_vertices(&mut app);
    assert_eq!(flat, 4 * 1024);
    for depth in 0..=4 {
        let level = 16 - depth;
        deliver(&mut app, vec![full(coord(1, level), level, open())]);
        assert_eq!(terrain_vertices(&mut app), flat + 32 * 4);
        let stack = app.world().resource::<SliceStore>().stack(16);
        assert_eq!(ground_heights(&stack, 32, 0), Some(level - 1));
    }
    app.world_mut().resource_mut::<RenderView>().max.x = 32;
    app.update();
    assert_eq!(terrain_vertices(&mut app), flat);
}
