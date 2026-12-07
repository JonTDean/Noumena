//! Pixel-exact material-mask rasterizer canvas with affine transforms, clipping, and garment capture.

mod primitives;
mod region;

use crate::render::character::catalog::{
    CharacterSpec,
    parts::{self, RenderOptions},
};

struct CaptureBuf {
    mask: Vec<u8>,
    bounds: [usize; 4],
}

pub struct MaskCanvas<'a> {
    pub pixels: Vec<u8>,
    pub size: usize,
    scale: f32,
    transform: [f32; 6],
    det: f32,
    spec: &'a CharacterSpec,
    opts: &'a RenderOptions,
    part: &'static str,
    part_id: u8,
    pub clipped: bool,
    capture: Option<CaptureBuf>,
}

impl<'a> MaskCanvas<'a> {
    pub fn new(
        size: usize,
        transform: [f32; 6],
        spec: &'a CharacterSpec,
        opts: &'a RenderOptions,
    ) -> Self {
        let det = transform[0] * transform[3] - transform[1] * transform[2];
        Self {
            pixels: vec![0; size * size * 4],
            size,
            scale: size as f32 / 64.0,
            transform,
            det,
            spec,
            opts,
            part: "chest",
            part_id: 2,
            clipped: false,
            capture: None,
        }
    }

    pub fn use_part(&mut self, key: &'static str) {
        self.part = key;
        self.part_id = parts::part_id(key);
    }

    fn project(&self, x: f32, y: f32) -> [f32; 2] {
        let [a, b, c, d, tx, ty] = self.transform;
        [a * x + c * y + tx, b * x + d * y + ty]
    }

    fn local(&self, px: f32, py: f32) -> [f32; 2] {
        let [a, b, c, d, tx, ty] = self.transform;
        let (qx, qy) = (px / self.scale - tx, py / self.scale - ty);
        [(d * qx - c * qy) / self.det, (-b * qx + a * qy) / self.det]
    }

    fn put_pixel(&mut self, px: usize, py: usize, mat: u8, shade: u8, vis: bool) {
        if px >= self.size || py >= self.size {
            return;
        }
        let cell = py * self.size + px;
        let at = cell * 4;
        if self.clipped
            && self.pixels[at + 2] != self.part_id
            && !self.capture.as_ref().is_some_and(|c| c.mask[cell] != 0)
        {
            return;
        }
        if let Some(cap) = &mut self.capture {
            cap.mask[cell] = 1;
            cap.bounds[0] = cap.bounds[0].min(px);
            cap.bounds[1] = cap.bounds[1].min(py);
            cap.bounds[2] = cap.bounds[2].max(px + 1);
            cap.bounds[3] = cap.bounds[3].max(py + 1);
        }
        if !vis {
            return;
        }
        self.pixels[at..at + 4].copy_from_slice(&[mat, shade, self.part_id, 255]);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn area(
        &mut self,
        l: f32,
        t: f32,
        r: f32,
        bot: f32,
        test: impl Fn(f32, f32) -> bool,
        mat: u8,
        shade: u8,
    ) {
        let vis = parts::visible(self.spec, self.part, self.opts);
        if !vis && self.capture.is_none() {
            return;
        }
        let cs = [
            self.project(l, t),
            self.project(r, t),
            self.project(r, bot),
            self.project(l, bot),
        ];
        let (min_x, max_x) = (
            cs.iter().map(|c| c[0]).fold(f32::INFINITY, f32::min),
            cs.iter().map(|c| c[0]).fold(f32::NEG_INFINITY, f32::max),
        );
        let (min_y, max_y) = (
            cs.iter().map(|c| c[1]).fold(f32::INFINITY, f32::min),
            cs.iter().map(|c| c[1]).fold(f32::NEG_INFINITY, f32::max),
        );
        let x0 = (min_x * self.scale).floor().max(0.0) as usize;
        let x1 = ((max_x * self.scale).ceil().max(0.0) as usize).min(self.size);
        let y0 = (min_y * self.scale).floor().max(0.0) as usize;
        let y1 = ((max_y * self.scale).ceil().max(0.0) as usize).min(self.size);
        for py in y0..y1 {
            for px in x0..x1 {
                let [lx, ly] = self.local(px as f32 + 0.5, py as f32 + 0.5);
                if test(lx, ly) {
                    self.put_pixel(px, py, mat, shade, vis);
                }
            }
        }
    }

    pub fn clip(&mut self, f: impl FnOnce(&mut Self)) {
        let prev = self.clipped;
        self.clipped = true;
        f(self);
        self.clipped = prev;
    }
}
