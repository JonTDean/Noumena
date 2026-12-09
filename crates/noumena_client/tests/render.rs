use noumena_client::render::{fade::fade_factor, shade::*};

#[test]
fn flat_ground_is_unshaded() {
    assert_eq!(hillshade([[Some(10); 3]; 3]), 1.0);
}

#[test]
fn northwest_facing_slope_is_lighter_than_southeast() {
    let northwest = [
        [Some(0), Some(1), Some(2)],
        [Some(1), Some(2), Some(3)],
        [Some(2), Some(3), Some(4)],
    ];
    let southeast = northwest.map(|row| row.map(|height| height.map(|z| 4 - z)));
    assert!(hillshade(northwest) > 1.0);
    assert!(hillshade(southeast) < 1.0);
}

#[test]
fn steeper_slopes_shade_more() {
    let shallow = [[Some(2), Some(1), Some(0)]; 3];
    let steep = [[Some(5), Some(1), Some(0)]; 3];
    assert!(hillshade(steep) < hillshade(shallow));
    assert!((0.55..=1.25).contains(&hillshade(steep)));
}

#[test]
fn highlights_and_shadows_strengthen_up_to_saturation() {
    let mut previous_highlight = 1.0;
    let mut previous_shadow = 1.0;
    for drop in 1..=4 {
        let low = Some(4 - drop);
        let high = Some(4);
        let northwest = [[low, low, high], [low, high, high], [high; 3]];
        let southeast = [[high; 3], [high, high, low], [high, low, low]];
        let highlight = hillshade(northwest);
        let shadow = hillshade(southeast);
        assert!(highlight > previous_highlight || highlight == 1.25);
        assert!(shadow < previous_shadow || shadow == 0.55);
        previous_highlight = highlight;
        previous_shadow = shadow;
    }
}

#[test]
fn missing_neighbours_treated_as_level() {
    let mut missing = [[None; 3]; 3];
    missing[1][1] = Some(5);
    assert_eq!(hillshade(missing), 1.0);
}

#[test]
fn drop_edge_detected_only_for_whole_level() {
    let heights = [
        [Some(0), Some(9), Some(0)],
        [None, Some(10), Some(10)],
        [Some(0), Some(12), Some(0)],
    ];
    assert_eq!(drop_edges(heights), [true, false, false, false]);
}

#[test]
fn tile_color_darkens_edges() {
    let base = [200, 100, 80];
    assert_eq!(tile_color(base, 1.0, [false; 4]), [200, 100, 80, 255]);
    for edge in 0..4 {
        let mut edges = [false; 4];
        edges[edge] = true;
        assert_eq!(tile_color(base, 1.0, edges), [120, 60, 48, 255]);
    }
}

#[test]
fn liquid_deeper_is_darker() {
    let shallow = liquid_color(1);
    let deep = liquid_color(7);
    assert!(deep[2] < shallow[2]);
    for [red, green, blue, alpha] in [shallow, deep] {
        assert!(blue > green && green > red);
        assert!((160..=230).contains(&alpha));
    }
}

#[test]
fn fade_factor_decreases_and_stops_after_four_levels() {
    assert_eq!(fade_factor(0), 1.0);
    assert_eq!(fade_factor(1), 0.75);
    assert_eq!(fade_factor(4), 0.316_406_25);
    assert_eq!(fade_factor(5), 0.0);
}

#[path = "render/cache.rs"]
mod cache;
#[path = "render/draw.rs"]
mod draw;
#[path = "render/fixtures.rs"]
mod fixtures;
#[path = "render/geometry.rs"]
mod geometry;
#[path = "render/draw/life.rs"]
mod life;

#[path = "render/creature/mod.rs"]
mod creature;
#[path = "render/draw/returning.rs"]
mod returning;

pub(crate) fn meadow_grass_ids() -> (u32, u32) {
    let base = noumena_sim::base_packages(&[]).unwrap();
    let reg = base.registry();
    let sid = noumena_mod_sdk::SpeciesId(reg.id("noumena.base:meadow_grass").unwrap());
    reg.presentation_ids(sid).unwrap()
}
