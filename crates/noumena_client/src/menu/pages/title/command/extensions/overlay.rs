//! 2D map hazard overlays rendered for active world events and mod-registered overlays.

use bevy::prelude::*;
use noumena_mod_sdk::schema::EventKind;

use super::EventsView;
use crate::menu::pages::title::TitleState;
use crate::render::RenderView;

pub(crate) fn draw_event_overlays(
    mut gizmos: Gizmos,
    title: Res<TitleState>,
    render_view: Res<RenderView>,
    events: Res<EventsView>,
) {
    if title.is_title() || events.events.is_empty() {
        return;
    }
    let custom_overlay = events
        .ui_extensions
        .iter()
        .find(|e| e.surface == "overlay" && e.overlay_color.is_some());
    for (_, ev) in events.events.iter().take(48) {
        if (ev.center.z - render_view.level).abs() > 2 {
            continue;
        }
        let color = match ev.kind {
            EventKind::Wildfire => Color::srgba(0.92, 0.36, 0.18, 0.72),
            EventKind::Drought | EventKind::Heatwave => Color::srgba(0.84, 0.68, 0.28, 0.55),
            EventKind::Rainstorm | EventKind::ColdSnap => Color::srgba(0.35, 0.62, 0.86, 0.55),
            EventKind::Plague | EventKind::Blight => Color::srgba(0.55, 0.72, 0.32, 0.62),
            EventKind::AnimalMigration | EventKind::FoodShortage => {
                Color::srgba(0.85, 0.55, 0.30, 0.55)
            }
            EventKind::Custom(_) => custom_overlay.and_then(|e| e.overlay_color).map_or(
                Color::srgba(0.70, 0.52, 0.88, 0.65),
                |[r, g, b, a]| {
                    Color::srgba(
                        f32::from(r) / 255.0,
                        f32::from(g) / 255.0,
                        f32::from(b) / 255.0,
                        f32::from(a) / 255.0,
                    )
                },
            ),
        };
        let center = Vec2::new(ev.center.x as f32 + 0.5, ev.center.y as f32 + 0.5);
        let radius = f32::from(ev.radius).min(24.0);
        gizmos.circle_2d(Isometry2d::from_translation(center), radius, color);
    }
}
