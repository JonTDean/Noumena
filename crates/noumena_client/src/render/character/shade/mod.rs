//! Material palette lookup, 6 surface pattern shaders, and crisp 1px outline pass (`material.js`).

pub mod atlas;
mod palette;
#[cfg(test)]
mod tests;

pub use palette::derived_palette;

use super::catalog::{ActionState, CharacterSpec, Direction, parts::RenderOptions};
use super::rig;
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[must_use]
pub fn shade_mask(
    spec: &CharacterSpec,
    mask: &[u8],
    size: usize,
    time: f32,
    opts: &RenderOptions,
) -> Vec<u8> {
    let palette = derived_palette(spec);
    let mode = if opts.traits {
        spec.preset().pattern
    } else {
        0
    };
    let seed = spec.preset().seed as f32;
    let mut out = vec![0u8; size * size * 4];
    let covered = |x: isize, y: isize| -> bool {
        if x < 0 || y < 0 || x >= size as isize || y >= size as isize {
            return false;
        }
        mask[(y as usize * size + x as usize) * 4 + 3] >= 128
    };
    let scale_down = if size >= 128 { 0.5_f32 } else { 1.0_f32 };
    for py in 0..size {
        for px in 0..size {
            let at = (py * size + px) * 4;
            let a = mask[at + 3];
            if a < 128 {
                let (ix, iy) = (px as isize, py as isize);
                if covered(ix + 1, iy)
                    || covered(ix - 1, iy)
                    || covered(ix, iy + 1)
                    || covered(ix, iy - 1)
                {
                    out[at..at + 4].copy_from_slice(&[31, 43, 33, 255]);
                }
                continue;
            }
            let mat = mask[at];
            let g = mask[at + 1] as f32 / 255.0;
            let part = mask[at + 2];
            let slot = usize::from(mat.saturating_sub(1)).min(13);
            let mut c = palette[slot].map(|v| v as f32 / 255.0);
            let mut shade = 0.68 + 0.32 * g;
            let p_x = (px as f32 * scale_down).floor();
            let p_y = (py as f32 * scale_down).floor();
            if mat == 1 && part != 18 {
                palette::apply_skin_pattern(mode, [p_x, p_y], seed, time, &mut c, &mut shade);
            }
            if mat == 3 {
                shade = 0.48 + 0.52 * g;
                let hi = (g - 0.87).max(0.0) * 1.5;
                for (i, tgt) in [0.94, 0.85, 0.68].into_iter().enumerate() {
                    c[i] += (tgt - c[i]) * hi;
                }
            }
            if mat == 12 {
                shade = 0.40 + 0.60 * g;
            }
            if mat == 6 {
                shade = 1.0;
            }
            if opts.highlight_part > 0 {
                if part == opts.highlight_part {
                    for (i, tgt) in [1.0, 0.76, 0.25].into_iter().enumerate() {
                        c[i] += (tgt - c[i]) * 0.7;
                    }
                } else {
                    for ch in &mut c {
                        *ch *= 0.28;
                    }
                }
            }
            out[at] = ((c[0] * shade * 255.0).round()).clamp(0.0, 255.0) as u8;
            out[at + 1] = ((c[1] * shade * 255.0).round()).clamp(0.0, 255.0) as u8;
            out[at + 2] = ((c[2] * shade * 255.0).round()).clamp(0.0, 255.0) as u8;
            out[at + 3] = 255;
        }
    }
    out
}

/// Renders a full character cell (`64×64` or `128×128`) into crisp nearest-neighbor RGBA8 bytes.
#[must_use]
pub fn render_rgba(
    spec: &CharacterSpec,
    direction: Direction,
    state: ActionState,
    time: f32,
    opts: &RenderOptions,
    face_closeup: bool,
) -> (u32, Vec<u8>) {
    let size = if opts.resolution == 64 { 64 } else { 128 };
    let (p, mask) = rig::rasterize(spec, direction, state, time, opts);
    let full = shade_mask(spec, &mask, size, time, opts);
    if !face_closeup {
        return (size as u32, full);
    }
    // Native 2x integer face close-up crop centered on the head landmark.
    let scale = size as f32 / 64.0;
    let crop = size / 2;
    let cx = ((p.x + p.head_offset) * scale).round() as isize;
    let cy = ((p.head_y + 2.0) * scale).round() as isize;
    let ox = (cx - crop as isize / 2).clamp(0, (size - crop) as isize) as usize;
    let oy = (cy - crop as isize / 2).clamp(0, (size - crop) as isize) as usize;
    let mut zoomed = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let sx = ox + x / 2;
            let sy = oy + y / 2;
            let src = (sy * size + sx) * 4;
            let dst = (y * size + x) * 4;
            zoomed[dst..dst + 4].copy_from_slice(&full[src..src + 4]);
        }
    }
    (size as u32, zoomed)
}

/// Builds a nearest-neighbor Bevy [`Image`] from raw RGBA8 character sprite pixels.
#[must_use]
pub fn rgba_to_bevy_image(size: u32, rgba: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    img
}
