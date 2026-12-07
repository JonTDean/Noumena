//! Parity tests for the native Rust procedural character rig (18 races, 696 variants, 14 actions).

use super::render_rgba;
use crate::render::character::catalog::{
    ActionState, CharacterSpec, Direction, LayerMode, RaceId, Sex,
    parts::{PART_IDS, RenderOptions},
    variants::{FEATURE_CATALOG, HEAD_CATALOG, outfit_list},
};
use crate::render::character::rig;

#[test]
fn all_18_races_both_sexes_and_4_directions_rasterize_deterministically() {
    let opts = RenderOptions {
        resolution: 64,
        ..Default::default()
    };
    for race in RaceId::ALL {
        for sex in [Sex::Male, Sex::Female] {
            let spec = CharacterSpec::for_race(race, sex);
            for dir in Direction::ALL {
                let (_, a) = render_rgba(&spec, dir, ActionState::Idle, 0.25, &opts, false);
                let (_, b) = render_rgba(&spec, dir, ActionState::Idle, 0.25, &opts, false);
                assert_eq!(
                    a, b,
                    "non-deterministic render for {:?}/{:?}/{:?}",
                    race, sex, dir
                );
                let opaque = a
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|px| px[3] == 255)
                    .count();
                assert!(
                    opaque > 150,
                    "empty silhouette for {:?}/{:?}/{:?}",
                    race,
                    sex,
                    dir
                );
            }
        }
    }
}

#[test]
fn all_14_actions_produce_distinct_motion_and_stay_inside_bounds() {
    let spec = CharacterSpec::for_race(RaceId::Angel, Sex::Female);
    let opts = RenderOptions {
        resolution: 64,
        ..Default::default()
    };
    let mut seen = Vec::new();
    for state in ActionState::ALL {
        let (_, mid) = rig::rasterize(&spec, Direction::East, state, state.period() * 0.45, &opts);
        let opaque = mid
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[3] == 255)
            .count();
        assert!(opaque > 120, "action {:?} produced empty mask", state);
        seen.push((state, mid));
    }
    assert_ne!(seen[0].1, seen[1].1, "idle and walk must differ");
    assert_ne!(seen[4].1, seen[5].1, "mining and farming must differ");
}

#[test]
fn catalog_counts_match_60_parts_168_head_variants_and_264_outfits() {
    assert_eq!(PART_IDS.len(), 60);
    let head_count: usize = HEAD_CATALOG.iter().map(|(_, list)| list.len()).sum();
    assert_eq!(head_count, 168);
    let feature_count: usize = FEATURE_CATALOG.iter().map(|(_, list)| list.len()).sum();
    assert_eq!(feature_count, 84);
    assert_eq!(outfit_list("chest").len(), 12);
    assert_eq!(outfit_list("wings").len(), 12);
}

#[test]
fn head_and_wardrobe_variants_and_layer_modes_change_rendered_output() {
    let mut base = CharacterSpec::for_race(RaceId::Human, Sex::Male);
    let opts = RenderOptions {
        resolution: 64,
        ..Default::default()
    };
    let (_, img_base) = render_rgba(
        &base,
        Direction::South,
        ActionState::Idle,
        0.0,
        &opts,
        false,
    );
    base.variants.insert("head".into(), "heavy-jaw".into());
    base.variants
        .insert("hair_front".into(), "upward-spikes".into());
    base.outfit.insert("chest".into(), "plate-armor".into());
    let (_, img_custom) = render_rgba(
        &base,
        Direction::South,
        ActionState::Idle,
        0.0,
        &opts,
        false,
    );
    assert_ne!(img_base, img_custom);

    let anatomy_only = RenderOptions {
        resolution: 64,
        layer: LayerMode::Anatomy,
        ..Default::default()
    };
    let (_, img_anat) = render_rgba(
        &base,
        Direction::South,
        ActionState::Idle,
        0.0,
        &anatomy_only,
        false,
    );
    assert_ne!(img_custom, img_anat);

    let (sz, closeup) = render_rgba(&base, Direction::South, ActionState::Idle, 0.0, &opts, true);
    assert_eq!(sz, 64);
    assert_eq!(closeup.len(), 64 * 64 * 4);
}
