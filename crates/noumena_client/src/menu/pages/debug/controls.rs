//! Ruled field-ledger rows for Debug overlays, render layers, sim stepping, and world tools.

use bevy::prelude::*;

use super::DebugReadout;
use crate::menu::debug::actions::DebugAction;
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{ButtonVisual, ledger_header, ledger_row, spawn_debug_btn, text_bundle};

pub(super) fn spawn_master_and_overlays(tab: &mut ChildSpawnerCommands, p: PaletteRgba) {
    ledger_header(tab, "DIAGNOSTICS MASTER", p);
    ledger_row(
        tab,
        "Debug Mode",
        "Enable 2D overlays, perf strip & local debug tools",
        p,
        |r| {
            spawn_debug_btn(
                r,
                "Debug Mode",
                DebugAction::ToggleMaster,
                DebugReadout::Master,
                ButtonVisual {
                    accent: true,
                    ..default()
                },
                p,
            );
        },
    );
    tab.spawn((
        text_bundle("", 12.5, ThemeText::Muted, FontRole::Mono, p),
        DebugReadout::SimTelemetry,
    ));

    ledger_header(tab, "OVERLAYS & RENDER LAYERS", p);
    ledger_row(
        tab,
        "Viewport Overlays",
        "Chunk grid, tile inspect, bounds, perf & hillshade",
        p,
        |r| {
            for (name, act, tag) in [
                (
                    "Chunk Grid",
                    DebugAction::ToggleChunkGrid,
                    DebugReadout::ChunkGrid,
                ),
                (
                    "Tile Inspect",
                    DebugAction::ToggleTileInspector,
                    DebugReadout::TileInspector,
                ),
                (
                    "Render Bounds",
                    DebugAction::ToggleRenderBounds,
                    DebugReadout::RenderBounds,
                ),
                (
                    "Perf HUD",
                    DebugAction::TogglePerfHud,
                    DebugReadout::PerfHud,
                ),
                (
                    "Hillshade",
                    DebugAction::ToggleHillshade,
                    DebugReadout::Hillshade,
                ),
            ] {
                spawn_debug_btn(r, name, act, tag, default(), p);
            }
        },
    );
    ledger_row(
        tab,
        "Depth Fade & Layer Masks",
        "Fade depth 0..4 and render layer visibility",
        p,
        |r| {
            spawn_debug_btn(r, "Fade -", DebugAction::FadeDown, (), default(), p);
            r.spawn((
                text_bundle("", 13.0, ThemeText::Accent, FontRole::Mono, p),
                DebugReadout::FadeLevels,
            ));
            spawn_debug_btn(r, "Fade +", DebugAction::FadeUp, (), default(), p);
            for (name, act, tag) in [
                ("Terrain", DebugAction::ToggleTerrain, DebugReadout::Terrain),
                ("Water", DebugAction::ToggleWater, DebugReadout::Water),
                ("Plants", DebugAction::TogglePlants, DebugReadout::Plants),
                ("Animals", DebugAction::ToggleAnimals, DebugReadout::Animals),
                (
                    "Mod Draws",
                    DebugAction::ToggleModDraws,
                    DebugReadout::ModDraws,
                ),
            ] {
                spawn_debug_btn(r, name, act, tag, default(), p);
            }
        },
    );
}

pub(super) fn spawn_sim_and_tools(tab: &mut ChildSpawnerCommands, p: PaletteRgba) {
    ledger_header(tab, "SIMULATION, CAMERA & WORLD TOOLS", p);
    ledger_row(
        tab,
        "Deterministic Step & Camera",
        "Step paused ticks or reposition view",
        p,
        |r| {
            for (name, act) in [
                ("Step +1", DebugAction::StepTicks(1)),
                ("Step +10", DebugAction::StepTicks(10)),
                ("Step +100", DebugAction::StepTicks(100)),
                ("Focus Habitat", DebugAction::FocusHabitat),
                ("Reset Zoom", DebugAction::ResetZoom),
                ("Z -5", DebugAction::JumpLevel(-5)),
                ("Z +5", DebugAction::JumpLevel(5)),
            ] {
                spawn_debug_btn(r, name, act, (), default(), p);
            }
        },
    );
    ledger_row(
        tab,
        "World Breach & Mods",
        "Open a 3x3 shaft or trigger mod reload",
        p,
        |r| {
            let danger = ButtonVisual {
                danger: true,
                ..default()
            };
            spawn_debug_btn(
                r,
                "Cursor Breach",
                DebugAction::ToggleCursorBreach,
                DebugReadout::CursorBreach,
                danger,
                p,
            );
            spawn_debug_btn(r, "Breach Center", DebugAction::BreachCenter, (), danger, p);
            spawn_debug_btn(r, "Reload Mods", DebugAction::ReloadMods, (), default(), p);
            spawn_debug_btn(
                r,
                "Refresh View",
                DebugAction::RefreshView,
                (),
                default(),
                p,
            );
        },
    );
    ledger_header(tab, "PROTOCOL RING LOG", p);
    tab.spawn((
        Node {
            width: percent(100),
            padding: px(10).all(),
            border: px(1).all(),
            ..default()
        },
        BackgroundColor(PaletteRgba::color(p.surface_field)),
        BorderColor::all(PaletteRgba::color(p.border)),
        ThemeBg::Field,
        ThemeBorder::Subtle,
    ))
    .with_children(|log| {
        log.spawn((
            text_bundle("", 12.0, ThemeText::Muted, FontRole::Mono, p),
            DebugReadout::ProtocolLog,
        ));
    });
}
