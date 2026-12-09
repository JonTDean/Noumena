//! Layer-ordered character mask rasterizer assembling traits, limbs, torso, head, and props.

use super::{
    MaskCanvas, Pose, actions,
    geometry::{body, head},
    pose,
};
use crate::render::character::catalog::{
    ActionState, CharacterSpec, Direction, parts::RenderOptions,
};

#[must_use]
pub fn rasterize(
    spec: &CharacterSpec,
    direction: Direction,
    state: ActionState,
    time: f32,
    opts: &RenderOptions,
) -> (Pose, Vec<u8>) {
    let p = pose(spec, direction, state, time);
    let size = if opts.resolution == 64 { 64 } else { 128 };
    let mut g = MaskCanvas::new(size, p.transform, spec, opts);
    let regions = body::layout(spec, &p);
    let mut head_pose = p;
    head_pose.direction = p.view_direction;
    head_pose.x = p.x + p.head_offset;
    let (lh, rh) = regions.hand_centers();
    let near = if p.side {
        Some(if p.sign > 0.0 { "right" } else { "left" })
    } else {
        None
    };
    let far = match near {
        Some("right") => Some("left"),
        Some("left") => Some("right"),
        _ => None,
    };
    let reaching = matches!(
        state,
        ActionState::Work
            | ActionState::Attacking
            | ActionState::Mining
            | ActionState::Farming
            | ActionState::Casting
            | ActionState::Reading
            | ActionState::Eating
    );

    if p.view_direction == Direction::North {
        actions::props(&p, lh, rh, &mut g, actions::PropLayer::All);
    }
    for feat in ["wings", "tail", "fins", "elemental_mantle"] {
        g.draw_region(feat, None, &p, &head_pose, &regions);
    }
    if !(opts.traits && spec.preset().tail == "optional" && spec.swimming_tail) {
        let leg_order = if let (Some(f), Some(n)) = (far, near) {
            [f, n]
        } else {
            ["right", "left"]
        };
        for limb in leg_order {
            let (lg, ft) = if limb == "left" {
                ("left_leg", "left_foot")
            } else {
                ("right_leg", "right_foot")
            };
            g.draw_region(lg, None, &p, &head_pose, &regions);
            g.draw_region(ft, None, &p, &head_pose, &regions);
        }
    }
    if let Some(f) = far {
        let (arm, sh, ha) = if f == "left" {
            ("left_arm", "left_shoulder", "left_hand")
        } else {
            ("right_arm", "right_shoulder", "right_hand")
        };
        g.draw_region(arm, Some("upper"), &p, &head_pose, &regions);
        g.draw_region(sh, None, &p, &head_pose, &regions);
        if !reaching {
            g.draw_region(arm, Some("lower"), &p, &head_pose, &regions);
            g.draw_region(ha, None, &p, &head_pose, &regions);
        }
    }
    if p.view_direction == Direction::North {
        g.draw_region("upper_back", None, &p, &head_pose, &regions);
        g.draw_region("lower_back", None, &p, &head_pose, &regions);
    } else {
        g.draw_region("chest", None, &p, &head_pose, &regions);
        g.draw_region("waist", None, &p, &head_pose, &regions);
    }
    let upper_limbs: &[&str] = if let Some(n) = near {
        &[n]
    } else {
        &["right", "left"]
    };
    for &limb in upper_limbs {
        let (arm, sh) = if limb == "left" {
            ("left_arm", "left_shoulder")
        } else {
            ("right_arm", "right_shoulder")
        };
        g.draw_region(arm, Some("upper"), &p, &head_pose, &regions);
        g.draw_region(sh, None, &p, &head_pose, &regions);
    }
    let fg: Vec<&str> = match (far, near) {
        (Some(f), Some(n)) if reaching => vec![f, n],
        (_, Some(n)) => vec![n],
        _ => vec!["right", "left"],
    };
    if p.view_direction == Direction::North {
        for &limb in &fg {
            let (arm, ha) = if limb == "left" {
                ("left_arm", "left_hand")
            } else {
                ("right_arm", "right_hand")
            };
            g.draw_region(arm, Some("lower"), &p, &head_pose, &regions);
            g.draw_region(ha, None, &p, &head_pose, &regions);
        }
    }
    g.draw_region("neck", None, &p, &head_pose, &regions);
    {
        let mut hc = head::HeadCanvas::new(&mut g, spec, head_pose, opts);
        head::portrait::draw(spec, &head_pose, opts, &mut hc);
    }
    if opts.traits {
        g.use_part("forehead");
        if spec.preset().feature == "brow"
            && !spec.variants.contains_key("forehead")
            && p.view_direction != Direction::North
        {
            let sides: &[f32] = if p.side { &[p.sign] } else { &[-1.0, 1.0] };
            for &s in sides {
                g.line(
                    [head_pose.x + s, head_pose.head_y - 1.0],
                    [head_pose.x + s * 4.0, head_pose.head_y],
                    2.0,
                    1,
                    155,
                );
            }
        }
        for feat in ["crest", "horns", "halo"] {
            g.draw_region(feat, None, &p, &head_pose, &regions);
        }
    }
    if p.view_direction != Direction::North {
        draw_foreground_arms_and_props(state, &fg, &p, &head_pose, &regions, (lh, rh), &mut g);
    }
    (p, g.pixels)
}

fn draw_foreground_arms_and_props(
    state: ActionState,
    fg: &[&str],
    p: &Pose,
    head_pose: &Pose,
    regions: &body::BodyRegions,
    (lh, rh): ([f32; 2], [f32; 2]),
    g: &mut MaskCanvas<'_>,
) {
    for &limb in fg {
        let arm = if limb == "left" {
            "left_arm"
        } else {
            "right_arm"
        };
        g.draw_region(arm, Some("lower"), p, head_pose, regions);
    }
    let draw_hands = |g: &mut MaskCanvas<'_>| {
        for &limb in fg {
            let hand = if limb == "left" {
                "left_hand"
            } else {
                "right_hand"
            };
            g.draw_region(hand, None, p, head_pose, regions);
        }
    };
    if matches!(state, ActionState::Reading | ActionState::Eating) {
        actions::props(p, lh, rh, g, actions::PropLayer::Support);
        draw_hands(g);
        actions::props(p, lh, rh, g, actions::PropLayer::Food);
    } else {
        draw_hands(g);
        actions::props(p, lh, rh, g, actions::PropLayer::All);
    }
}
