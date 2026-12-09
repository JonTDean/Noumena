//! Shape rasterization primitives (ellipses, polygons, and capsule lines) on [`MaskCanvas`].

use super::MaskCanvas;

impl MaskCanvas<'_> {
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, mat: u8, shade: u8) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        self.area(
            cx - rx,
            cy - ry,
            cx + rx,
            cy + ry,
            |x, y| {
                let (dx, dy) = ((x - cx) / rx, (y - cy) / ry);
                dx * dx + dy * dy <= 1.0
            },
            mat,
            shade,
        );
    }

    pub fn poly(&mut self, pts: &[[f32; 2]], mat: u8, shade: u8) {
        if pts.len() < 3 {
            return;
        }
        let (mut l, mut t, mut r, mut b) = (
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        );
        for &[x, y] in pts {
            l = l.min(x);
            t = t.min(y);
            r = r.max(x);
            b = b.max(y);
        }
        self.area(
            l,
            t,
            r,
            b,
            |px, py| {
                let (mut inside, mut j) = (false, pts.len() - 1);
                for (i, &[xi, yi]) in pts.iter().enumerate() {
                    let [xj, yj] = pts[j];
                    if ((px - xi) * (yj - yi) - (py - yi) * (xj - xi)).abs() < 1e-6
                        && px >= xi.min(xj) - 1e-6
                        && px <= xi.max(xj) + 1e-6
                        && py >= yi.min(yj) - 1e-6
                        && py <= yi.max(yj) + 1e-6
                    {
                        return true;
                    }
                    if (yi > py) != (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi {
                        inside = !inside;
                    }
                    j = i;
                }
                inside
            },
            mat,
            shade,
        );
    }

    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, mat: u8, shade: u8) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let (len_sq, r) = (dx * dx + dy * dy, width * 0.5);
        self.area(
            a[0].min(b[0]) - r,
            a[1].min(b[1]) - r,
            a[0].max(b[0]) + r,
            a[1].max(b[1]) + r,
            |px, py| {
                let t = if len_sq > 0.0 {
                    (((px - a[0]) * dx + (py - a[1]) * dy) / len_sq).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (ex, ey) = (px - a[0] - t * dx, py - a[1] - t * dy);
                ex * ex + ey * ey <= r * r
            },
            mat,
            shade,
        );
    }
}
