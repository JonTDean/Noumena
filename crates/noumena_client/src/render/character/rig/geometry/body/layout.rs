//! Articulated body region structs and pose-driven landmark layout solver.

use crate::render::character::catalog::{CharacterSpec, Direction};
use crate::render::character::rig::{Pose, actions};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionKind {
    Torso,
    Neck,
    Shoulder,
    Limb,
    Hand,
    Foot,
}

#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub kind: RegionKind,
    pub top: f32,
    pub bottom: f32,
    pub top_w: f32,
    pub bot_w: f32,
    pub cx: f32,
    pub center: [f32; 2],
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub c: [f32; 2],
    pub from: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub handed: f32,
}

impl Region {
    fn base(kind: RegionKind, center: [f32; 2]) -> Self {
        Self {
            kind,
            top: 0.0,
            bottom: 0.0,
            top_w: 0.0,
            bot_w: 0.0,
            cx: center[0],
            center,
            a: center,
            b: center,
            c: center,
            from: center,
            width: 0.0,
            height: 0.0,
            handed: 1.0,
        }
    }
}

pub struct BodyRegions {
    pub entries: [(&'static str, Region); 15],
}

impl BodyRegions {
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Region> {
        self.entries.iter().find(|(k, _)| *k == key).map(|(_, r)| r)
    }

    #[must_use]
    pub fn hand_centers(&self) -> ([f32; 2], [f32; 2]) {
        (
            self.get("left_hand").map_or([32.0, 40.0], |r| r.center),
            self.get("right_hand").map_or([32.0, 40.0], |r| r.center),
        )
    }
}

#[must_use]
pub fn layout(spec: &CharacterSpec, p: &Pose) -> BodyRegions {
    let (preset, x, y, h, hip_y) = (spec.preset(), p.x, p.head_y, p.h, p.hip_y);
    let sy = y + 11.0 * h;
    let my = sy + (hip_y - sy) * 0.58;
    let mw = p.shoulders * (1.0 + p.breath) + (p.hips - p.shoulders) * 0.58;
    let mut chest = Region::base(RegionKind::Torso, [x, (sy + my) * 0.5]);
    (chest.top, chest.bottom, chest.top_w, chest.bot_w, chest.cx) =
        (sy, my, p.shoulders * (1.0 + p.breath), mw, x + p.lean);
    let mut waist = Region::base(RegionKind::Torso, [x, (my + hip_y + 1.0) * 0.5]);
    (waist.top, waist.bottom, waist.top_w, waist.bot_w) = (my, hip_y + 1.0, mw, p.hips);
    let mut neck = Region::base(RegionKind::Neck, [x + p.head_offset, y + 9.0 * h]);
    (neck.width, neck.height) = (2.2, 4.0);

    let mk_limb = |s: f32| {
        let is_left = (if p.view_direction == Direction::North {
            -s
        } else {
            s
        }) > 0.0;
        let hip = [
            x + s * if p.side { p.sign * 0.65 } else { p.hips * 0.6 },
            hip_y,
        ];
        let step = s * p.swing;
        let mut foot = [
            x + s * if p.side { 2.0 } else { p.hips * 0.65 }
                + if p.side { step * 5.0 } else { 0.0 },
            58.0 - step.max(0.0) * 2.0,
        ];
        if p.sitting {
            foot[0] += if p.side { p.sign * 5.0 } else { 0.0 };
            foot[1] = 57.0;
        }
        let mut knee = [
            (hip[0] + foot[0]) * 0.5 + if p.sitting { p.sign * 4.0 } else { 0.0 },
            (hip_y + foot[1]) * 0.5,
        ];
        actions::leg(p, s, hip, &mut knee, &mut foot);

        let shoulder = [
            x + p.lean + s * if p.side { p.sign * 0.65 } else { p.shoulders },
            sy + p.shoulder_drop,
        ];
        let mut hand = [
            if p.side {
                x + p.sign * (0.7 + p.work * 8.0 + s * 0.35)
            } else {
                x + s * (p.shoulders + 1.0)
            },
            hip_y - 1.0 - p.work * 8.0 + if p.sitting { 1.0 } else { 0.0 },
        ];
        let mut elbow = [(shoulder[0] + hand[0]) * 0.5 + s, sy + 9.0 * h];
        actions::arm(p, s, shoulder, knee, &mut hand, &mut elbow);

        let (mut leg, mut arm, mut sh, mut ha, mut ft) = (
            Region::base(RegionKind::Limb, knee),
            Region::base(RegionKind::Limb, elbow),
            Region::base(RegionKind::Shoulder, shoulder),
            Region::base(RegionKind::Hand, hand),
            Region::base(
                RegionKind::Foot,
                [foot[0] + if p.side { p.sign } else { 0.0 }, foot[1] - 1.0],
            ),
        );
        (leg.a, leg.b, leg.c, leg.width) = (hip, knee, foot, 5.0 * preset.width);
        (arm.a, arm.b, arm.c, arm.width) = (shoulder, elbow, hand, 4.0);
        (sh.width, sh.height) = (2.3, 2.3);
        (ha.from, ha.handed, ha.width, ha.height) =
            (elbow, if is_left { 1.0 } else { -1.0 }, 1.6, 2.0);
        (ft.from, ft.width, ft.height) = (knee, 3.0, 2.0);
        (is_left, leg, arm, sh, ha, ft)
    };
    let (l_a, leg_a, arm_a, sh_a, ha_a, ft_a) = mk_limb(-1.0);
    let (_, leg_b, arm_b, sh_b, ha_b, ft_b) = mk_limb(1.0);
    let (l_leg, r_leg) = if l_a { (leg_a, leg_b) } else { (leg_b, leg_a) };
    let (l_arm, r_arm) = if l_a { (arm_a, arm_b) } else { (arm_b, arm_a) };
    let (l_sh, r_sh) = if l_a { (sh_a, sh_b) } else { (sh_b, sh_a) };
    let (l_ha, r_ha) = if l_a { (ha_a, ha_b) } else { (ha_b, ha_a) };
    let (l_ft, r_ft) = if l_a { (ft_a, ft_b) } else { (ft_b, ft_a) };
    BodyRegions {
        entries: [
            ("chest", chest),
            ("upper_back", chest),
            ("waist", waist),
            ("lower_back", waist),
            ("neck", neck),
            ("left_leg", l_leg),
            ("right_leg", r_leg),
            ("left_arm", l_arm),
            ("right_arm", r_arm),
            ("left_shoulder", l_sh),
            ("right_shoulder", r_sh),
            ("left_hand", l_ha),
            ("right_hand", r_ha),
            ("left_foot", l_ft),
            ("right_foot", r_ft),
        ],
    }
}
