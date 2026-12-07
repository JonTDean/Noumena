//! Transform wrapper mapping head features onto resolved [`Skull`] landmarks.

use super::{Skull, resolve, variants};
use crate::render::character::catalog::{CharacterSpec, parts::RenderOptions, variants as cat_var};
use crate::render::character::rig::{MaskCanvas, Pose};

pub struct HeadCanvas<'a, 'b> {
    pub inner: &'a mut MaskCanvas<'b>,
    skull: Skull,
    pose: Pose,
    sx: f32,
    sy: f32,
    tx: f32,
    ty: f32,
    part: &'static str,
    suppressed: bool,
}

impl<'a, 'b> HeadCanvas<'a, 'b> {
    pub fn new(
        inner: &'a mut MaskCanvas<'b>,
        spec: &CharacterSpec,
        pose: Pose,
        opts: &RenderOptions,
    ) -> Self {
        Self {
            inner,
            skull: resolve(spec, opts),
            pose,
            sx: 1.0,
            sy: 1.0,
            tx: 0.0,
            ty: 0.0,
            part: "head",
            suppressed: false,
        }
    }

    pub fn use_part(&mut self, key: &'static str, spec: &CharacterSpec, opts: &RenderOptions) {
        self.part = key;
        (self.sx, self.sy, self.tx, self.ty) = (1.0, 1.0, 0.0, 0.0);
        let (m, p) = (self.skull, self.pose);
        match key {
            "eyes" | "eyebrows" => {
                if p.side {
                    self.sx = 0.82;
                    self.tx = p.sign * (m.brow - 1.8 - 2.65 * self.sx);
                } else {
                    self.sx = m.eyes / 2.65;
                }
            }
            "mouth" | "teeth" => {
                self.sx = if p.side {
                    0.63
                } else {
                    (m.chin / 2.3).clamp(0.8, 1.12)
                };
                self.tx = if p.side {
                    p.sign * (m.projection - 0.35 - 3.5 * self.sx)
                } else {
                    0.0
                };
                self.ty = m.depth - 8.25;
            }
            "nose" => {
                if p.side {
                    self.tx = p.sign * (m.brow - 4.5);
                } else {
                    self.sx = (m.cheek / 5.8).min(1.1);
                }
                self.sy = ((m.depth - 3.9) / 4.7).clamp(0.95, 1.12);
            }
            "forehead" if spec.variants.contains_key("forehead") => {
                self.sx = if p.side {
                    (m.brow + m.back) / 10.0
                } else {
                    m.temple / 6.0
                };
                self.tx = if p.side {
                    p.sign * (m.brow - m.back) * 0.5
                } else {
                    0.0
                };
            }
            k if k.starts_with("hair_") => {
                self.sx = if p.side {
                    (m.back + m.brow) / 10.0
                } else {
                    m.temple / 6.0
                };
                self.tx = if p.side {
                    p.sign * (m.brow - m.back) * 0.5
                } else {
                    0.0
                };
            }
            "beard" => {
                self.sx = if p.side { 0.8 } else { m.jaw / 4.8 };
                self.tx = if p.side {
                    p.sign * (m.projection - 2.0)
                } else {
                    0.0
                };
            }
            "moustache" => {
                self.sx = if p.side {
                    0.65
                } else {
                    (m.chin / 2.3).clamp(0.8, 1.1)
                };
                self.tx = if p.side {
                    p.sign * (m.projection - 0.4)
                } else {
                    0.0
                };
                self.ty = m.depth - 8.25;
            }
            _ => {}
        }
        self.inner.use_part(key);
        self.suppressed = false;
        if key != "head"
            && let Some(id) = spec.variants.get(key)
            && let Some(list) = cat_var::head_variants(key)
            && let Some(idx) = list.iter().position(|&v| v == id)
        {
            let pose = self.pose;
            variants::draw(key, idx, spec, &pose, opts, self);
            self.suppressed = true;
        }
    }

    fn map(&self, x: f32, y: f32) -> [f32; 2] {
        [
            self.pose.x + (x - self.pose.x) * self.sx + self.tx,
            self.pose.head_y + (y - self.pose.head_y) * self.sy + self.ty,
        ]
    }

    pub fn poly(&mut self, pts: &[[f32; 2]], mat: u8, shade: u8) {
        if self.suppressed {
            return;
        }
        let mapped: Vec<[f32; 2]> = pts.iter().map(|&[x, y]| self.map(x, y)).collect();
        self.inner.poly(&mapped, mat, shade);
    }

    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f32, mat: u8, shade: u8) {
        if self.suppressed {
            return;
        }
        let (aa, bb) = (self.map(a[0], a[1]), self.map(b[0], b[1]));
        self.inner
            .line(aa, bb, w * self.sx.min(self.sy), mat, shade);
    }

    pub fn ellipse(&mut self, x: f32, y: f32, rx: f32, ry: f32, mat: u8, shade: u8) {
        if self.suppressed {
            return;
        }
        let [mx, my] = self.map(x, y);
        self.inner
            .ellipse(mx, my, rx * self.sx, ry * self.sy, mat, shade);
    }

    pub fn clip(&mut self, f: impl FnOnce(&mut Self)) {
        if self.suppressed {
            return;
        }
        let prev = self.inner.clipped;
        self.inner.clipped = true;
        f(self);
        self.inner.clipped = prev;
    }
}
