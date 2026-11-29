//! Deterministic value noise. Only addition, multiplication, division and `floor` are used, never
//! platform maths functions such as `sin` or `powf`, so every platform produces the same bits.

use xxhash_rust::xxh3::xxh3_64_with_seed;

/// A pseudo-random value in `[-1, 1)` for one integer lattice point.
#[must_use]
pub fn lattice(seed: u64, x: i64, y: i64, z: i64) -> f64 {
    let mut packed = [0u8; 24];
    packed[..8].copy_from_slice(&x.to_le_bytes());
    packed[8..16].copy_from_slice(&y.to_le_bytes());
    packed[16..].copy_from_slice(&z.to_le_bytes());
    let bits = xxh3_64_with_seed(&packed, seed) >> 11;
    bits as f64 / (1u64 << 52) as f64 - 1.0
}

fn smoothstep(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Splits a coordinate into its lattice cell and the smoothed position inside it.
fn split(v: f64) -> (i64, f64) {
    let floor = v.floor();
    (floor as i64, smoothstep(v - floor))
}

/// Value noise in 2D: lattice values blended with smoothstep weights.
#[must_use]
pub fn value2(seed: u64, x: f64, y: f64) -> f64 {
    let ((ix, tx), (iy, ty)) = (split(x), split(y));
    let row = |y: i64| lerp(lattice(seed, ix, y, 0), lattice(seed, ix + 1, y, 0), tx);
    lerp(row(iy), row(iy + 1), ty)
}

/// Value noise in 3D.
#[must_use]
pub fn value3(seed: u64, x: f64, y: f64, z: f64) -> f64 {
    let ((ix, tx), (iy, ty), (iz, tz)) = (split(x), split(y), split(z));
    let row = |y: i64, z: i64| lerp(lattice(seed, ix, y, z), lattice(seed, ix + 1, y, z), tx);
    let plane = |z: i64| lerp(row(iy, z), row(iy + 1, z), ty);
    lerp(plane(iz), plane(iz + 1), tz)
}

/// Fractal value noise: `octaves` layers at lacunarity 2.0 and gain 0.5, normalised to `[-1, 1]`.
/// Each octave uses its own seed so the layers don't share lattice points.
#[must_use]
pub fn fbm2(seed: u64, x: f64, y: f64, octaves: u32) -> f64 {
    let (mut sum, mut total, mut amplitude, mut frequency) = (0.0, 0.0, 1.0, 1.0);
    for octave in 0..octaves.max(1) {
        let octave_seed = seed.wrapping_add(u64::from(octave).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        sum += amplitude * value2(octave_seed, x * frequency, y * frequency);
        total += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    sum / total
}
