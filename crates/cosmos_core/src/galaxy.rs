//! The galaxy's shape. Units are thousands of light years (kly); the disc lies in the x-z
//! plane with y up. `shaders/lib/galaxy.wgsl` paints the same shape.

use crate::noise::{fbm2, vnoise2};

/// Radius beyond which the disc has faded to nothing.
pub const RADIUS: f32 = 60.0;
/// Disc exponential scale length.
pub const SCALE_LENGTH: f32 = 13.0;
/// Bulge radius.
pub const BULGE: f32 = 4.2;
/// Half length of the central bar.
pub const BAR: f32 = 7.5;
/// Arm pitch: 1 / tan(pitch angle of about 13 degrees).
pub const ARM_WIND: f32 = 4.3;
/// Where the arms leave the bar.
pub const ARM_START: f32 = 6.5;

/// The strength of the spiral arms at a point of the disc, 0 to 1.
pub fn arms(x: f32, z: f32, seed: u32) -> f32 {
    arms_at(x, z, seed, 0.0)
}

/// Arms with their phase turned by `offset` radians; dust lanes trail the bright arms.
pub fn arms_at(x: f32, z: f32, seed: u32, offset: f32) -> f32 {
    let r = (x * x + z * z).sqrt().max(0.05);
    let theta = z.atan2(x);
    let warp = 1.3 * (fbm2(x * 0.09, z * 0.09, 3, seed) - 0.5)
        + 0.35 * (vnoise2(x * 0.5, z * 0.5, seed ^ 0x51) - 0.5);
    let phase = 2.0 * (theta - ARM_WIND * (r / ARM_START).ln()) + warp + offset;
    let major = (0.5 + 0.5 * phase.cos()).powf(7.0);
    let minor = (0.5 - 0.5 * phase.cos()).powf(14.0) * 0.45;
    // Arms begin at the bar's ends and fade at the rim.
    let start = smoothstep(ARM_START * 0.6, ARM_START * 1.25, r);
    let rim = 1.0 - smoothstep(RADIUS * 0.55, RADIUS * 0.95, r);
    (major + minor) * start * rim
}

/// Star density at a point, in arbitrary units: the sum of the disc (with its arms), the
/// bar and the bulge. Used to place stars and to light the galaxy.
pub fn density(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let r = (x * x + z * z).sqrt();
    let disc = (-r / SCALE_LENGTH).exp() * (-(y.abs()) / 0.45).exp();
    let arm = arms(x, z, seed);
    let young = arm * (-(y.abs()) / 0.18).exp() * (-r / (SCALE_LENGTH * 1.6)).exp();
    let s = (x * x + y * y * 4.0 + z * z).sqrt();
    let bulge = (-(s / BULGE).powf(1.4)).exp() * 3.5;
    let (bx, bz) = bar_frame(x, z);
    let bar = (-(bx * bx / (BAR * BAR) + bz * bz / 2.2 + y * y / 0.8)).exp() * 1.6;
    disc * (0.35 + 1.6 * arm) + young * 2.0 + bulge + bar
}

/// Half the width of the square the baked map covers, in kly.
pub const MAP_EXTENT: f32 = 64.0;

/// Bakes the disc's fine structure into an RGBA map seen from above, `size` texels a side,
/// covering `MAP_EXTENT` each way. R: arm strength. G: dust. B: star-forming knots.
/// A: small-scale clumping. The sky shader reads it instead of evaluating noise per step.
pub fn bake(size: usize, seed: u32) -> Vec<u8> {
    let mut out = vec![0u8; size * size * 4];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let rows_per = size.div_ceil(threads);
    std::thread::scope(|s| {
        for (chunk_index, chunk) in out.chunks_mut(rows_per * size * 4).enumerate() {
            s.spawn(move || {
                for (row_in_chunk, row) in chunk.chunks_mut(size * 4).enumerate() {
                    let j = chunk_index * rows_per + row_in_chunk;
                    let z = ((j as f32 + 0.5) / size as f32 * 2.0 - 1.0) * MAP_EXTENT;
                    for i in 0..size {
                        let x = ((i as f32 + 0.5) / size as f32 * 2.0 - 1.0) * MAP_EXTENT;
                        let texel = bake_texel(x, z, seed);
                        row[i * 4..i * 4 + 4].copy_from_slice(&texel);
                    }
                }
            });
        }
    });
    out
}

fn bake_texel(x: f32, z: f32, seed: u32) -> [u8; 4] {
    let r = (x * x + z * z).sqrt();
    let arm = arms(x, z, seed);
    // Dust lanes run along the inner edge of each arm, broken into filaments.
    let lane = arms_at(x, z, seed, -0.55);
    let filaments = fbm2(x * 0.55, z * 0.55, 5, seed ^ 0xD5);
    let clumps = smoothstep(0.38, 0.72, filaments);
    let inner = smoothstep(1.5, 6.0, r) * (1.0 - smoothstep(RADIUS * 0.5, RADIUS * 0.9, r));
    let dust = ((lane * 1.1 + 0.18) * clumps * inner).min(1.0);
    // Star-forming knots: bright pink clusters strung along the arms.
    let k = vnoise2(x * 2.4, z * 2.4, seed ^ 0x77);
    let knots = (smoothstep(0.72, 0.95, k) * arm * 1.6).min(1.0);
    let grain = fbm2(x * 3.1, z * 3.1, 3, seed ^ 0x31);
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    [q(arm), q(dust), q(knots), q(grain)]
}

/// A star drawn at galaxy scale: position in kly, colour (linear RGB) and brightness.
#[derive(Clone, Copy, Debug)]
pub struct GalaxyStar {
    pub pos: [f32; 3],
    pub color: [f32; 3],
    pub bright: f32,
}

/// Samples `count` stars that trace the galaxy's light: a bulge, a bar and an armed disc.
pub fn sample_stars(count: usize, seed: u64) -> Vec<GalaxyStar> {
    use crate::hash::Rng;
    let mut rng = Rng::new(seed ^ 0x57A2);
    let seed32 = seed as u32;
    let mut stars = Vec::with_capacity(count);
    while stars.len() < count {
        let pick = rng.f64();
        let (x, y, z, young) = if pick < 0.16 {
            // Bulge: a squashed Gaussian ball.
            let s = BULGE * 0.75;
            (
                (rng.normal() * s as f64) as f32,
                (rng.normal() * s as f64 * 0.55) as f32,
                (rng.normal() * s as f64) as f32,
                false,
            )
        } else if pick < 0.24 {
            // Bar.
            let along = (rng.normal() * BAR as f64 * 0.55) as f32;
            let across = (rng.normal() * 1.1) as f32;
            let (s, c) = 0.45f32.sin_cos();
            (c * along - s * across, (rng.normal() * 0.5) as f32, s * along + c * across, false)
        } else {
            // Disc: radius from an exponential disc (Gamma 2), kept where the arms are.
            let r = (-(SCALE_LENGTH as f64) * (rng.f64().max(1e-9) * rng.f64().max(1e-9)).ln()) as f32;
            if r > RADIUS {
                continue;
            }
            let theta = rng.range(0.0, std::f64::consts::TAU) as f32;
            let (x, z) = (r * theta.cos(), r * theta.sin());
            let arm = arms(x, z, seed32);
            let young = rng.f32() < arm;
            if !young && rng.f32() > 0.35 {
                continue;
            }
            let h = if young { 0.12 } else { 0.35 };
            let y = (h as f64 * (rng.f64().max(1e-9)).ln() * if rng.f64() < 0.5 { 1.0 } else { -1.0 }) as f32;
            (x, y, z, young)
        };
        // Young stars are hot and blue; old ones are warm.
        let t = if young { rng.range(0.55, 1.0) } else { rng.range(0.0, 0.5) } as f32;
        let color = temperature_tint(t);
        let bright = (rng.f64().powf(6.0) * 4.0 + 0.25) as f32 * if young { 1.4 } else { 1.0 };
        stars.push(GalaxyStar { pos: [x, y, z], color, bright });
    }
    stars
}

/// A star colour from 0 (cool, orange) to 1 (hot, blue-white), linear RGB.
pub fn temperature_tint(t: f32) -> [f32; 3] {
    let stops: [(f32, [f32; 3]); 5] = [
        (0.0, [1.0, 0.55, 0.28]),
        (0.3, [1.0, 0.78, 0.55]),
        (0.5, [1.0, 0.95, 0.88]),
        (0.75, [0.82, 0.88, 1.0]),
        (1.0, [0.62, 0.74, 1.0]),
    ];
    for w in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (w[0], w[1]);
        if t <= t1 {
            let k = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            return [c0[0] + (c1[0] - c0[0]) * k, c0[1] + (c1[1] - c0[1]) * k, c0[2] + (c1[2] - c0[2]) * k];
        }
    }
    stops[4].1
}

/// Galaxy light is drawn as a glow only beyond these distances (kly) from the eye, fading in
/// between: nearer stars are resolved as points instead. Twin of `shaders/lib/galaxy.wgsl`.
pub const GLOW_NEAR: (f32, f32) = (0.3, 2.5);

/// How much galaxy light surrounds a point (kly): the mean, over the six axis directions, of
/// the density summed along each ray beyond the resolved stars. The game adapts its exposure
/// to it.
pub fn ambient(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let dirs = [(1.0, 0.0, 0.0), (-1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, -1.0, 0.0), (0.0, 0.0, 1.0), (0.0, 0.0, -1.0)];
    let mut total = 0.0;
    for (dx, dy, dz) in dirs {
        let mut t = 0.0f32;
        let mut prev = 0.0f32;
        for i in 1..=24 {
            let f = i as f32 / 24.0;
            let next = 70.0 * f * f;
            let dt = next - prev;
            t = (prev + next) * 0.5;
            total += density(x + dx * t, y + dy * t, z + dz * t, seed) * dt * smoothstep(GLOW_NEAR.0, GLOW_NEAR.1, t);
            prev = next;
        }
        let _ = t;
    }
    total / 6.0
}

/// Point expressed along and across the bar.
fn bar_frame(x: f32, z: f32) -> (f32, f32) {
    let (s, c) = 0.45f32.sin_cos();
    (c * x + s * z, -s * x + c * z)
}

#[inline]
pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_is_densest() {
        let c = density(0.0, 0.0, 0.0, 1);
        let edge = density(55.0, 0.0, 0.0, 1);
        let above = density(20.0, 5.0, 0.0, 1);
        assert!(c > edge * 50.0 && c > above * 50.0, "{c} {edge} {above}");
    }
}

