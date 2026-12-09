//! Fitted garment coverage and surface shading inside captured anatomy silhouettes.

use super::body::{Region, region_uv};
use crate::render::character::catalog::variants::FEATURE_PARTS;

fn frac(n: f32) -> f32 {
    n - n.floor()
}

#[must_use]
pub fn sample(
    part: &str,
    i: usize,
    r: Option<&Region>,
    bounds: [f32; 4],
    x: f32,
    y: f32,
) -> Option<(u8, u8)> {
    let (u, v) = region_uv(r, bounds, x, y);
    let edge = u.min(1.0 - u);
    let feature = FEATURE_PARTS.contains(&part);
    let arm = part.ends_with("_arm");
    let leg = part.ends_with("_leg");
    let hand = part.ends_with("_hand");
    let foot = part.ends_with("_foot");
    let mut coverage = true;
    let mut mat = 2_u8;
    let mut shade = 205_u8;
    match i {
        0 => {
            if part == "neck" {
                coverage = v > 0.5;
            } else if part == "chest" {
                coverage = v > 0.12 + if (u - 0.5).abs() < 0.18 { 0.14 } else { 0.0 };
            } else if part == "waist" {
                coverage = v > 0.22 && v < 0.85;
            } else if arm {
                coverage = v < 0.63;
            } else if feature {
                coverage = v > 0.15 && v < 0.9;
            }
            if foot {
                mat = 7;
                shade = if v > 0.72 { 140 } else { 220 };
                if v < 0.22 {
                    mat = 13;
                    shade = 240;
                }
            } else if leg {
                shade = if edge < 0.08 { 150 } else { 215 };
                if v > 0.9 {
                    mat = 13;
                    shade = 190;
                }
            } else if edge < 0.055 || (arm && (v - 0.6).abs() < 0.025) {
                mat = 4;
                shade = 210;
            } else if part == "chest" && (u - 0.5).abs() < 0.025 && v < 0.5 {
                mat = 14;
                shade = 235;
            }
        }
        1 => {
            let d = (frac(u * 2.0 + v * 5.0) - 0.5)
                .abs()
                .min((frac(u * 2.0 - v * 5.0) - 0.5).abs());
            coverage = d < 0.17;
            mat = if d < 0.045 { 4 } else { 14 };
            shade = 215;
        }
        2 => {
            coverage = if hand {
                v < 0.55
            } else if arm {
                v > 0.55
            } else if leg {
                v > 0.32 && v < 0.72
            } else if foot {
                v > 0.6 || edge < 0.14
            } else if feature {
                (v - 0.25).abs() < 0.08 || (v - 0.72).abs() < 0.08
            } else {
                (u - 0.5).abs() > 0.2
            };
            mat = if edge < 0.1 { 4 } else { 13 };
            shade = 220;
        }
        3 => {
            let s = (frac(u * 4.0 + v * 5.0) - 0.5)
                .abs()
                .min((frac(u * 4.0 - v * 5.0) - 0.5).abs());
            mat = if s < 0.05 { 14 } else { 2 };
            shade = if s < 0.05 { 135 } else { 235 };
        }
        4 => {
            coverage = !arm || v > 0.25;
            mat = 13;
            shade = (160.0 + (80.0 * (1.0 - (u - 0.35).abs())).round()).clamp(0.0, 255.0) as u8;
            if edge < 0.08 || (v - 0.3).abs() < 0.035 {
                mat = 4;
                shade = 230;
            }
            if (u - 0.6).abs() < 0.08 && (v - 0.35).abs() < 0.07 {
                mat = 12;
                shade = 245;
            }
        }
        5 => {
            let a = frac(u * 6.0 + ((v * 9.0).floor() as i32 & 1) as f32 * 0.5) - 0.5;
            let b = frac(v * 9.0) - 0.5;
            let d = a.hypot(b);
            mat = 12;
            shade = if (0.23..0.45).contains(&d) { 230 } else { 95 };
        }
        6 => {
            let a = frac(u * 5.0 + ((v * 7.0).floor() as i32 & 1) as f32 * 0.5) - 0.5;
            let b = frac(v * 7.0);
            mat = if edge < 0.07 { 4 } else { 12 };
            shade = if b < 0.12 || a.abs() > (1.0 - b) * 0.65 {
                100
            } else {
                (230.0 - (b * 60.0).round()).clamp(0.0, 255.0) as u8
            };
        }
        7 => {
            mat = 12;
            shade = (125.0 + (125.0 * (1.0 - (u - 0.35).abs())).round()).clamp(0.0, 255.0) as u8;
            if (v - 0.3).abs() < 0.035 || (v - 0.68).abs() < 0.035 {
                mat = 13;
                shade = 155;
            }
            if edge < 0.06 {
                mat = 4;
                shade = 235;
            }
            if ((u - 0.14).abs() < 0.035 || (u - 0.86).abs() < 0.035)
                && (frac(v * 4.0) - 0.5).abs() < 0.09
            {
                mat = 8;
                shade = 255;
            }
        }
        8 => {
            mat = if (u - 0.5).abs() < 0.14 || edge < 0.12 {
                4
            } else {
                14
            };
            shade = 235;
            if (u - 0.5).abs() < 0.06 && (frac(v * 4.0) - 0.5).abs() < 0.16 {
                mat = 6;
                shade = 255;
            }
        }
        9 => {
            mat = if ((v * 9.0 + u * 2.0).floor() as i32 & 1) != 0 {
                14
            } else {
                2
            };
            shade = if edge < 0.08 { 140 } else { 230 };
            if (frac(v * 9.0 + u * 2.0) - 0.5).abs() < 0.06 {
                mat = 4;
            }
        }
        10 => {
            let a = frac(u * 4.0) - 0.5;
            let b = frac(v * 7.0) - 0.5;
            let flower = a.abs() < 0.09 || b.abs() < 0.06;
            mat = if flower { 4 } else { 2 };
            shade = if flower { 250 } else { 195 };
            if edge < 0.06 {
                mat = 14;
                shade = 230;
            }
        }
        _ => {
            let a = frac(u * 3.0) - 0.5;
            let b = frac(v * 4.0) - 0.5;
            let rune = a.abs() < 0.055 || ((b - a * 0.8).abs() < 0.055 && b < 0.2);
            mat = if rune { 6 } else { 13 };
            shade = if rune { 255 } else { 170 };
            if edge < 0.07 {
                mat = 4;
                shade = 230;
            }
        }
    }
    coverage.then_some((mat, shade))
}
