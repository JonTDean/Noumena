//! Derived 14-slot material palette and procedural skin surface patterns.

use crate::render::character::catalog::CharacterSpec;

#[must_use]
pub fn derived_palette(spec: &CharacterSpec) -> [[u8; 3]; 14] {
    let base = spec.colors;
    let skin = base[0];
    let cloth = base[1];
    let boots = base[6];
    let blend = |a: [u8; 3], wa: f32, b: [u8; 3], wb: f32| -> [u8; 3] {
        std::array::from_fn(|i| {
            ((a[i] as f32 * wa + b[i] as f32 * wb).round()).clamp(0.0, 255.0) as u8
        })
    };
    [
        base[0],
        base[1],
        base[2],
        base[3],
        base[4],
        base[5],
        base[6],
        [236, 233, 213],
        [30, 33, 29],
        blend(skin, 0.65, [142, 66, 58], 0.35),
        [235, 222, 191],
        [164, 178, 184],
        blend(boots, 0.80, [104, 72, 46], 0.20),
        blend(cloth, 0.60, [210, 205, 170], 0.40),
    ]
}

pub(super) fn apply_skin_pattern(
    mode: u8,
    [p_x, p_y]: [f32; 2],
    seed: f32,
    time: f32,
    c: &mut [f32; 3],
    shade: &mut f32,
) {
    match mode {
        1 => {
            if ((p_x + (p_y * 0.5).floor().rem_euclid(2.0)).rem_euclid(3.0) < 1.0)
                && (p_y.rem_euclid(2.0) < 1.0)
            {
                *shade *= 0.78;
            }
        }
        2 => {
            if (p_x + (p_y * 0.5).floor() + seed).rem_euclid(7.0) < 2.0 {
                *shade *= 0.76;
            }
        }
        3 => {
            if (p_x + (p_y / 5.0).floor() * 3.0).rem_euclid(9.0) < 1.0 || p_y.rem_euclid(8.0) < 1.0
            {
                *shade *= 0.68;
            }
        }
        4 => {
            let fire =
                0.5 + 0.5 * (p_y * 0.7 + p_x * 0.4 - (time * 6.0).floor() * 0.7 + seed).sin();
            for (i, tgt) in [1.0, 0.75, 0.22].into_iter().enumerate() {
                c[i] += (tgt - c[i]) * fire * 0.65;
            }
        }
        5 => {
            let rip = if (p_y * 0.7 + p_x * 0.2 - (time * 4.0).floor() * 0.4).sin() >= 0.75 {
                1.0
            } else {
                0.0
            };
            for (i, tgt) in [0.7, 0.9, 0.92].into_iter().enumerate() {
                c[i] += (tgt - c[i]) * rip * 0.3;
            }
        }
        _ => {}
    }
}
