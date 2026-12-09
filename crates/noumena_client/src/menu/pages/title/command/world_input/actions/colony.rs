//! Picture-backed Colony Mode Architect drawer button rows.

use bevy::prelude::*;
use noumena_mod_sdk::schema::{DesignationKind, StructureKind, WorkKind, ZoneKind};

use super::super::drawers::{
    DesignateBtnNode, DrawerRow, WorkPriorityLabel, hidden_row, spawn_icon_btn, work_short_name,
};
use crate::menu::pages::title::command::CommandAction;
use crate::menu::settings::PaletteRgba;
use crate::render::life::icons::IconId;

pub(crate) fn spawn_colony_drawers(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    const ORDERS: [(IconId, &str, DesignationKind); 3] = [
        (IconId::Mine, "Mine", DesignationKind::Mine),
        (IconId::Harvest, "Harvest", DesignationKind::Harvest),
        (IconId::Cancel, "Cancel", DesignationKind::Cancel),
    ];
    const BUILD: [(&str, StructureKind); 11] = [
        ("Wall", StructureKind::Wall),
        ("Floor", StructureKind::Floor),
        ("Track", StructureKind::Track),
        ("Door", StructureKind::Door),
        ("Stair Up", StructureKind::StairUp),
        ("Stair Dn", StructureKind::StairDown),
        ("Bench", StructureKind::Workbench),
        ("Hearth", StructureKind::Hearth),
        ("Chest", StructureKind::Chest),
        ("Cot", StructureKind::Cot),
        ("Lantern", StructureKind::Lantern),
    ];
    const ZONES: [(IconId, &str, ZoneKind); 2] = [
        (IconId::StockpileZone, "Stockpile 3x3", ZoneKind::Stockpile),
        (IconId::GrowZone, "Grow Plot 3x3", ZoneKind::Growing),
    ];
    const WORK: [(IconId, WorkKind); 5] = [
        (IconId::Mine, WorkKind::Mining),
        (IconId::Build, WorkKind::Build),
        (IconId::Pack, WorkKind::Haul),
        (IconId::Harvest, WorkKind::Forage),
        (IconId::Craft, WorkKind::Craft),
    ];
    parent
        .spawn((hidden_row(5), DrawerRow::ColonyOrders))
        .with_children(|r| {
            for (icon, lbl, k) in ORDERS {
                spawn_icon_btn(
                    r,
                    icon,
                    lbl,
                    CommandAction::ArmDesignate(k),
                    (),
                    DesignateBtnNode(k),
                    p,
                );
            }
        });
    parent
        .spawn((hidden_row(5), DrawerRow::ColonyBuild))
        .with_children(|r| {
            for (lbl, st) in BUILD {
                let k = DesignationKind::Build(st);
                spawn_icon_btn(
                    r,
                    IconId::from_structure(st),
                    lbl,
                    CommandAction::ArmDesignate(k),
                    (),
                    DesignateBtnNode(k),
                    p,
                );
            }
        });
    parent
        .spawn((hidden_row(5), DrawerRow::ColonyZones))
        .with_children(|r| {
            for (icon, lbl, zk) in ZONES {
                let k = DesignationKind::Zone(zk);
                spawn_icon_btn(
                    r,
                    icon,
                    lbl,
                    CommandAction::ArmDesignate(k),
                    (),
                    DesignateBtnNode(k),
                    p,
                );
            }
        });
    parent
        .spawn((hidden_row(5), DrawerRow::ColonyWork))
        .with_children(|r| {
            for (icon, w) in WORK {
                spawn_icon_btn(
                    r,
                    icon,
                    work_short_name(w),
                    CommandAction::CycleWorkPriority(w),
                    WorkPriorityLabel(w),
                    (),
                    p,
                );
            }
        });
    parent
        .spawn((hidden_row(5), DrawerRow::ColonyLogistics))
        .with_children(|r| {
            spawn_icon_btn(
                r,
                IconId::RallyBanner,
                "Rally Point",
                CommandAction::IssueWc3Command(7),
                (),
                (),
                p,
            );
            spawn_icon_btn(
                r,
                IconId::FocusColony,
                "Focus Colony",
                CommandAction::FocusColony,
                (),
                (),
                p,
            );
            spawn_icon_btn(
                r,
                IconId::Inspect,
                "Assume Avatar",
                CommandAction::ToggleControlMode,
                (),
                (),
                p,
            );
        });
}
