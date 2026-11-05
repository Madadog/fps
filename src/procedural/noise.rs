//! Gradient noise and fractal sums of it.

use std::f32::consts::FRAC_1_SQRT_2 as D;

use bevy::math::Vec2;

/// Sixteen evenly spaced unit gradients.
const GRADS: [(f32, f32); 16] = [
    (1.0, 0.0),
    (0.923_88, 0.382_68),
    (D, D),
    (0.382_68, 0.923_88),
    (0.0, 1.0),
    (-0.382_68, 0.923_88),
    (-D, D),
    (-0.923_88, 0.382_68),
    (-1.0, 0.0),
    (-0.923_88, -0.382_68),
    (-D, -D),
    (-0.382_68, -0.923_88),
    (0.0, -1.0),
    (0.382_68, -0.923_88),
    (D, -D),
    (0.923_88, -0.382_68),
];

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

/// Perlin-style gradient noise, roughly in -1..1, zero at lattice points.
pub fn perlin(p: Vec2, seed: u32) -> f32 {
    let i = p.floor();
    let f = p - i;
    let (ix, iy) = (i.x as i32, i.y as i32);
    let g = |dx: i32, dy: i32| {
        let (gx, gy) = GRADS[(hash(ix + dx, iy + dy, seed) >> 28) as usize];
        gx * (f.x - dx as f32) + gy * (f.y - dy as f32)
    };
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (fade(f.x), fade(f.y));
    let a = g(0, 0) + (g(1, 0) - g(0, 0)) * u;
    let b = g(0, 1) + (g(1, 1) - g(0, 1)) * u;
    (a + (b - a) * v) * 1.4
}

/// Each octave is turned a little so the lattices don't line up.
fn next_octave(p: Vec2) -> Vec2 {
    Vec2::new(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + Vec2::new(17.3, -9.1)
}

/// Fractal sum of `octaves` layers, each twice the frequency and `gain`
/// times the amplitude of the last. Roughly -1..1.
pub fn fbm(mut p: Vec2, octaves: u32, gain: f32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut norm) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        sum += amp * perlin(p, seed.wrapping_add(o * 7919));
        norm += amp;
        amp *= gain;
        p = next_octave(p);
    }
    sum / norm
}

/// Ridged multifractal: sharp crests where the noise crosses zero, with
/// finer detail mostly on the crests. 0..1.
pub fn ridged(mut p: Vec2, octaves: u32, gain: f32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut norm, mut weight) = (0.0, 1.0, 0.0, 1.0);
    for o in 0..octaves {
        let r = 1.0 - perlin(p, seed.wrapping_add(o * 7919)).abs().min(1.0);
        let r = r * r;
        sum += amp * r * weight;
        norm += amp;
        weight = (r * 1.5).clamp(0.0, 1.0);
        amp *= gain;
        p = next_octave(p);
    }
    sum / norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_bounded_and_varied() {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for i in 0..4000 {
            let p = Vec2::new(i as f32 * 0.173, (i / 37) as f32 * 0.291);
            let n = fbm(p, 5, 0.5, 3);
            let r = ridged(p, 5, 0.5, 3);
            assert!(n.is_finite() && n.abs() <= 1.2 && (0.0..=1.0).contains(&r), "{n} {r}");
            lo = lo.min(n);
            hi = hi.max(n);
        }
        assert!(hi - lo > 0.8, "{lo}..{hi}");
        assert_ne!(perlin(Vec2::new(0.5, 0.5), 1), perlin(Vec2::new(0.5, 0.5), 2));
    }
}
