//! Anatomy region rendering with silhouette capture and fitted wardrobe overlay pass.

use super::{CaptureBuf, MaskCanvas};
use crate::render::character::catalog::{parts, variants};
use crate::render::character::rig::{
    Pose,
    geometry::{body, traits, wardrobe},
};

impl MaskCanvas<'_> {
    pub(in crate::render::character::rig) fn draw_region(
        &mut self,
        part: &'static str,
        seg: Option<&str>,
        p: &Pose,
        head_pose: &Pose,
        regions: &body::BodyRegions,
    ) {
        let feature = variants::FEATURE_PARTS.contains(&part);
        let idx = if feature {
            traits::trait_index(part, self.spec)
        } else {
            self.spec
                .variants
                .get(part)
                .and_then(|id| variants::variant_index(part, id))
        };
        if feature && (idx.is_none() || !self.opts.traits) {
            return;
        }
        self.use_part(part);
        let outfit_name = self
            .spec
            .outfit
            .get(part)
            .map(String::as_str)
            .unwrap_or_else(|| variants::default_outfit(part));
        let wear_key = parts::PART_IDS
            .iter()
            .find_map(|&(k, _, _)| (k.strip_prefix("wear_") == Some(part)).then_some(k));
        let oi = variants::outfit_index(part, outfit_name);
        let paint = |g: &mut Self| {
            if feature {
                let pose_ref = if matches!(part, "crest" | "horns" | "halo") {
                    head_pose
                } else {
                    p
                };
                traits::shape(part, idx.unwrap_or(0), g.spec, pose_ref, regions, g);
            } else if let Some(reg) = regions.get(part) {
                body::shape(part, idx, p, reg, seg, g);
            }
        };
        if let (Some(oi), Some(wk)) = (oi, wear_key)
            && parts::visible(self.spec, wk, self.opts)
        {
            let prev = self.capture.replace(CaptureBuf {
                mask: vec![0; self.size * self.size],
                bounds: [self.size, self.size, 0, 0],
            });
            paint(self);
            let cap = self.capture.take().expect("capture");
            self.capture = prev;
            let b = cap.bounds;
            if b[0] < b[2] && b[1] < b[3] {
                let cs = [
                    self.local(b[0] as f32, b[1] as f32),
                    self.local(b[2] as f32, b[1] as f32),
                    self.local(b[2] as f32, b[3] as f32),
                    self.local(b[0] as f32, b[3] as f32),
                ];
                let logical = [
                    cs.iter().map(|c| c[0]).fold(f32::INFINITY, f32::min),
                    cs.iter().map(|c| c[1]).fold(f32::INFINITY, f32::min),
                    cs.iter().map(|c| c[0]).fold(f32::NEG_INFINITY, f32::max),
                    cs.iter().map(|c| c[1]).fold(f32::NEG_INFINITY, f32::max),
                ];
                self.use_part(wk);
                for py in b[1]..b[3] {
                    for px in b[0]..b[2] {
                        if cap.mask[py * self.size + px] != 0 {
                            let [lx, ly] = self.local(px as f32 + 0.5, py as f32 + 0.5);
                            if let Some((mat, sh)) =
                                wardrobe::sample(part, oi, regions.get(part), logical, lx, ly)
                            {
                                self.put_pixel(px, py, mat, sh, true);
                            }
                        }
                    }
                }
            }
        } else {
            paint(self);
        }
    }
}
