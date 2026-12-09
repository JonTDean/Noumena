//! Procedural 32x32 pixel-art canvas and icon dispatcher for every IconId.

mod items;

use super::{ICON_PX, IconId};

pub(super) const ST: [u8; 4] = [148, 152, 146, 255];
pub(super) const SH: [u8; 4] = [186, 190, 182, 255];
pub(super) const SL: [u8; 4] = [104, 108, 104, 255];
pub(super) const WD: [u8; 4] = [156, 106, 62, 255];
pub(super) const WH: [u8; 4] = [194, 142, 88, 255];
pub(super) const WL: [u8; 4] = [108, 70, 38, 255];
pub(super) const IR: [u8; 4] = [180, 196, 212, 255];
pub(super) const GD: [u8; 4] = [232, 186, 74, 255];
pub(super) const FL: [u8; 4] = [244, 134, 48, 255];
pub(super) const LF: [u8; 4] = [108, 178, 92, 255];
pub(super) const CY: [u8; 4] = [106, 194, 214, 255];
pub(super) const RD: [u8; 4] = [214, 86, 78, 255];

pub(super) struct Canvas(Vec<u8>);

impl Canvas {
    fn new() -> Self {
        Self(vec![0u8; (ICON_PX * ICON_PX * 4) as usize])
    }
    pub(super) fn set(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if (0..ICON_PX as i32).contains(&x) && (0..ICON_PX as i32).contains(&y) {
            let at = (y as usize * ICON_PX as usize + x as usize) * 4;
            self.0[at..at + 4].copy_from_slice(&c);
        }
    }
    pub(super) fn rects(&mut self, list: &[(i32, i32, i32, i32, [u8; 4])]) {
        for &(x0, y0, x1, y1, c) in list {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    self.set(x, y, c);
                }
            }
        }
    }
    pub(super) fn disc(&mut self, cx: i32, cy: i32, r: i32, c: [u8; 4]) {
        for y in (cy - r)..=(cy + r) {
            for x in (cx - r)..=(cx + r) {
                if (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r {
                    self.set(x, y, c);
                }
            }
        }
    }
    pub(super) fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, w: i32, c: [u8; 4]) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            let (x, y) = (x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n);
            self.rects(&[(x - w / 2, y - w / 2, x + w / 2, y + w / 2, c)]);
        }
    }
    fn finish(self) -> Vec<u8> {
        let sz = ICON_PX as usize;
        let mut out = self.0.clone();
        let solid = |x: isize, y: isize| {
            (0..sz as isize).contains(&x)
                && (0..sz as isize).contains(&y)
                && self.0[(y as usize * sz + x as usize) * 4 + 3] >= 128
        };
        for y in 0..sz {
            for x in 0..sz {
                let at = (y * sz + x) * 4;
                if self.0[at + 3] < 128 {
                    let (ix, iy) = (x as isize, y as isize);
                    if solid(ix + 1, iy)
                        || solid(ix - 1, iy)
                        || solid(ix, iy + 1)
                        || solid(ix, iy - 1)
                    {
                        out[at..at + 4].copy_from_slice(&[24, 30, 26, 255]);
                    }
                }
            }
        }
        out
    }
}

pub(super) fn render_icon(id: IconId) -> Vec<u8> {
    let mut c = Canvas::new();
    if !items::draw_item_or_placeable(&mut c, id) {
        draw_action(&mut c, id);
    }
    c.finish()
}

fn draw_action(c: &mut Canvas, id: IconId) {
    match id {
        IconId::StockpileZone | IconId::GrowZone | IconId::HomeZone => {
            let k = match id {
                IconId::StockpileZone => GD,
                IconId::GrowZone => LF,
                _ => CY,
            };
            c.rects(&[
                (5, 5, 26, 7, k),
                (5, 24, 26, 26, k),
                (5, 5, 7, 26, k),
                (24, 5, 26, 26, k),
                (11, 11, 20, 20, [k[0], k[1], k[2], 180]),
            ]);
        }
        IconId::RallyBanner => c.rects(&[
            (10, 6, 12, 26, WH),
            (13, 7, 25, 16, GD),
            (15, 9, 22, 13, RD),
        ]),
        IconId::Inspect | IconId::FocusColony => {
            c.disc(14, 14, 7, if id == IconId::FocusColony { GD } else { CY });
            c.disc(14, 14, 4, [24, 34, 38, 255]);
            c.line(19, 19, 26, 26, 2, WH);
        }
        IconId::Move => {
            c.line(7, 16, 23, 16, 2, LF);
            c.line(17, 10, 24, 16, 2, LF);
            c.line(17, 22, 24, 16, 2, LF);
        }
        IconId::Stop => c.rects(&[(9, 9, 22, 22, RD)]),
        IconId::Hold => c.rects(&[
            (9, 8, 22, 20, IR),
            (12, 20, 19, 25, IR),
            (12, 11, 19, 17, CY),
        ]),
        IconId::Attack => {
            c.line(8, 24, 24, 8, 2, IR);
            c.line(8, 8, 24, 24, 2, RD);
        }
        IconId::Patrol => {
            c.line(7, 11, 24, 11, 2, CY);
            c.line(7, 21, 24, 21, 2, GD);
            c.rects(&[(21, 8, 25, 14, CY), (6, 18, 10, 24, GD)]);
        }
        IconId::Gather | IconId::Mine => {
            c.disc(18, 20, 6, ST);
            c.line(7, 19, 18, 8, 2, WD);
            c.line(11, 6, 21, 14, 2, IR);
        }
        IconId::Harvest => {
            c.line(8, 24, 22, 10, 2, LF);
            c.disc(18, 12, 5, GD);
            c.disc(13, 17, 4, LF);
        }
        IconId::Build | IconId::Craft => {
            c.line(8, 24, 20, 12, 2, WD);
            c.rects(&[(15, 7, 25, 14, IR)]);
        }
        IconId::Ability => {
            c.disc(16, 16, 8, GD);
            c.disc(16, 16, 4, FL);
        }
        IconId::Cancel => {
            c.line(8, 8, 23, 23, 3, RD);
            c.line(23, 8, 8, 23, 3, RD);
        }
        IconId::Pack => c.rects(&[
            (7, 10, 24, 25, WD),
            (10, 7, 21, 11, WH),
            (13, 15, 18, 19, GD),
        ]),
        _ => {}
    }
}
