//! Applies live character preview turntable and customization actions to the selected founder.

use super::{CharacterPreviewState, PreviewAction};
use crate::menu::pages::title::charter::{SessionCharter, roster::apply_calling_attire};
use crate::render::character::{
    ActionState, CharacterSpec, LayerMode,
    catalog::{
        races::{CLOTH_SWATCHES, HAIR_SWATCHES, SKIN_SWATCHES},
        variants::{BODY_PROFILES, head_variants, outfit_list},
    },
};

pub(super) fn apply_preview_action(
    action: PreviewAction,
    preview: &mut CharacterPreviewState,
    charter: &mut SessionCharter,
) {
    match action {
        PreviewAction::SetDirection(dir) => preview.direction = dir,
        PreviewAction::NextAction => {
            preview.action_idx = (preview.action_idx + 1) % ActionState::ALL.len();
            preview.elapsed = 0.0;
        }
        PreviewAction::PrevAction => {
            let n = ActionState::ALL.len();
            preview.action_idx = (preview.action_idx + n - 1) % n;
            preview.elapsed = 0.0;
        }
        PreviewAction::ToggleCloseup => preview.face_closeup = !preview.face_closeup,
        PreviewAction::CycleLayer => {
            preview.layer = match preview.layer {
                LayerMode::All => LayerMode::Anatomy,
                LayerMode::Anatomy => LayerMode::Outfit,
                LayerMode::Outfit => LayerMode::All,
            };
        }
        PreviewAction::TogglePlay => preview.playing = !preview.playing,
        PreviewAction::PrevRace => update_founder(charter, |spec, calling| {
            let next = spec.race.cycle(-1);
            *spec = CharacterSpec::for_race(next, spec.sex);
            apply_calling_attire(spec, calling);
        }),
        PreviewAction::NextRace => update_founder(charter, |spec, calling| {
            let next = spec.race.cycle(1);
            *spec = CharacterSpec::for_race(next, spec.sex);
            apply_calling_attire(spec, calling);
        }),
        PreviewAction::ToggleSex => update_founder(charter, |spec, _| {
            spec.sex = spec.sex.toggle();
        }),
        PreviewAction::CycleSkin => update_founder(charter, |spec, _| {
            spec.colors[0] = next_swatch(spec.colors[0], &SKIN_SWATCHES);
        }),
        PreviewAction::CycleCloth => update_founder(charter, |spec, _| {
            spec.colors[1] = next_swatch(spec.colors[1], &CLOTH_SWATCHES);
        }),
        PreviewAction::CycleHair => update_founder(charter, |spec, _| {
            spec.colors[2] = next_swatch(spec.colors[2], &HAIR_SWATCHES);
        }),
        PreviewAction::CycleHeadVariant(part) => update_founder(charter, |spec, _| {
            if let Some(list) = head_variants(part) {
                let next = next_in_list(spec.variants.get(part).map(String::as_str), list);
                spec.variants.insert(part.into(), next.into());
            }
        }),
        PreviewAction::CycleOutfit(part) => update_founder(charter, |spec, _| {
            let list = outfit_list(part);
            let next = next_in_list(spec.outfit.get(part).map(String::as_str), list);
            spec.outfit.insert(part.into(), next.into());
        }),
        PreviewAction::CycleBodyBuild => update_founder(charter, |spec, _| {
            let next = next_in_list(
                spec.variants.get("chest").map(String::as_str),
                &BODY_PROFILES,
            );
            for part in [
                "chest",
                "waist",
                "upper_back",
                "lower_back",
                "left_arm",
                "right_arm",
                "left_leg",
                "right_leg",
            ] {
                spec.variants.insert(part.into(), next.into());
            }
        }),
        PreviewAction::ResetAppearance => update_founder(charter, |spec, calling| {
            *spec = CharacterSpec::for_race(spec.race, spec.sex);
            apply_calling_attire(spec, calling);
        }),
    }
    preview.dirty = true;
}

fn update_founder(
    charter: &mut SessionCharter,
    f: impl FnOnce(&mut CharacterSpec, crate::menu::pages::title::charter::Calling),
) {
    let idx = charter.selected_idx;
    if let Some(unit) = charter.roster.get_mut(idx) {
        let calling = unit.calling;
        f(&mut unit.appearance, calling);
    }
}

fn next_swatch(current: [u8; 3], list: &[[u8; 3]]) -> [u8; 3] {
    let pos = list
        .iter()
        .position(|&c| c == current)
        .map_or(0, |i| (i + 1) % list.len());
    list[pos]
}

fn next_in_list<'a>(current: Option<&str>, list: &[&'a str]) -> &'a str {
    let pos = current
        .and_then(|c| list.iter().position(|&id| id == c))
        .map_or(0, |i| (i + 1) % list.len());
    list[pos]
}
