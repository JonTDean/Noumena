//! Live 256x256 character preview stage and ruled appearance customization rows for Step 3.

use bevy::prelude::*;

use super::{CharacterPreviewImage, PreviewAction, PreviewReadout, activate_preview};
use crate::menu::settings::{FontRole, PaletteRgba, ThemeBg, ThemeBorder, ThemeText};
use crate::menu::widgets::{ButtonVisual, btn_shell, column, ledger_row, row, text_bundle};
use crate::render::character::Direction;

pub(crate) fn spawn_preview_stage(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    parent
        .spawn((
            Node {
                width: px(256),
                padding: px(12).all(),
                border: px(1).all(),
                align_items: AlignItems::Center,
                ..column(8)
            },
            BackgroundColor(PaletteRgba::color(p.surface_field)),
            BorderColor::all(PaletteRgba::color(p.border_strong)),
            ThemeBg::Field,
            ThemeBorder::Strong,
        ))
        .with_children(|st| {
            st.spawn((
                text_bundle("HUMAN // Male", 11.5, ThemeText::Accent, FontRole::Mono, p),
                PreviewReadout::RaceSex,
            ));
            st.spawn((
                Node {
                    width: px(224),
                    height: px(224),
                    border: px(1).all(),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(PaletteRgba::color(p.surface_panel)),
                BorderColor::all(PaletteRgba::color(p.border)),
                ThemeBg::Panel,
                ThemeBorder::Subtle,
            ))
            .with_children(|box_el| {
                box_el.spawn((
                    Node {
                        width: px(216),
                        height: px(216),
                        ..default()
                    },
                    ImageNode::default(),
                    CharacterPreviewImage,
                ));
            });
            st.spawn((
                text_bundle(
                    "S · Idle · Full Body · Full",
                    10.5,
                    ThemeText::Muted,
                    FontRole::Mono,
                    p,
                ),
                PreviewReadout::Meta,
            ));
            st.spawn(row(4)).with_children(|dirs| {
                for dir in Direction::ALL {
                    spawn_preview_btn(
                        dirs,
                        dir.label(),
                        PreviewAction::SetDirection(dir),
                        default(),
                        p,
                    );
                }
            });
            st.spawn(row(4)).with_children(|acts| {
                spawn_preview_btn(acts, "< Action", PreviewAction::PrevAction, default(), p);
                spawn_preview_btn(acts, "Action >", PreviewAction::NextAction, default(), p);
                spawn_preview_btn(acts, "Play/Pause", PreviewAction::TogglePlay, default(), p);
            });
            st.spawn(row(4)).with_children(|views| {
                spawn_preview_btn(views, "Face 2x", PreviewAction::ToggleCloseup, default(), p);
                spawn_preview_btn(views, "Layers", PreviewAction::CycleLayer, default(), p);
            });
        });
}

pub(crate) fn spawn_appearance_ledger(parent: &mut ChildSpawnerCommands, p: PaletteRgba) {
    ledger_row(
        parent,
        "Ancestry & Frame",
        "18 fantasy races, male/female proportions, and body build",
        p,
        |c| {
            spawn_preview_btn(c, "< Race", PreviewAction::PrevRace, default(), p);
            spawn_preview_btn(c, "Race >", PreviewAction::NextRace, default(), p);
            spawn_preview_btn(c, "Body M/F", PreviewAction::ToggleSex, default(), p);
            spawn_preview_btn(c, "Build", PreviewAction::CycleBodyBuild, default(), p);
        },
    );
    ledger_row(
        parent,
        "Palette & Face",
        "Skin, cloth & hair pigments plus skull, eyes, hair & beard",
        p,
        |c| {
            spawn_preview_btn(c, "Skin", PreviewAction::CycleSkin, default(), p);
            spawn_preview_btn(c, "Cloth", PreviewAction::CycleCloth, default(), p);
            spawn_preview_btn(c, "Hair Color", PreviewAction::CycleHair, default(), p);
            spawn_preview_btn(
                c,
                "Skull",
                PreviewAction::CycleHeadVariant("head"),
                default(),
                p,
            );
            spawn_preview_btn(
                c,
                "Hair Style",
                PreviewAction::CycleHeadVariant("hair_front"),
                default(),
                p,
            );
            spawn_preview_btn(
                c,
                "Beard",
                PreviewAction::CycleHeadVariant("beard"),
                default(),
                p,
            );
        },
    );
    ledger_row(
        parent,
        "Wardrobe",
        "Fitted torso garments, cloaks, and boots",
        p,
        |c| {
            spawn_preview_btn(
                c,
                "Torso",
                PreviewAction::CycleOutfit("chest"),
                default(),
                p,
            );
            spawn_preview_btn(
                c,
                "Cloak",
                PreviewAction::CycleOutfit("upper_back"),
                default(),
                p,
            );
            spawn_preview_btn(
                c,
                "Boots",
                PreviewAction::CycleOutfit("left_foot"),
                default(),
                p,
            );
            spawn_preview_btn(
                c,
                "Reset Look",
                PreviewAction::ResetAppearance,
                default(),
                p,
            );
        },
    );
    parent.spawn((
        text_bundle("", 11.0, ThemeText::Muted, FontRole::Mono, p),
        PreviewReadout::AppearanceSummary,
    ));
}

fn spawn_preview_btn(
    parent: &mut ChildSpawnerCommands,
    caption: &'static str,
    action: PreviewAction,
    visual: ButtonVisual,
    p: PaletteRgba,
) {
    let (shell, role) = btn_shell(caption, visual, p);
    parent
        .spawn((shell, action))
        .observe(activate_preview)
        .with_children(|b| {
            b.spawn((
                text_bundle(caption, 12.0, role, FontRole::Mono, p),
                Pickable::IGNORE,
            ));
        });
}
