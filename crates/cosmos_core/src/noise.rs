//! Noise used on both sides of the CPU/GPU line. Each function here has a WGSL twin in
//! `shaders/lib/noise.wgsl` that computes the same value with the same `f32` steps, so a star
//! placed on an arm by the CPU sits on the arm the shader paints.

/// PCG hash (Jarkko and Olano, "Hash Functions for GPU Rendering", 2020).
#[inline]
pub fn pcg(v: u32) -> u32 {
    let state = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let word = ((state >> ((state >> 28) + 4)) ^ state).wrapping_mul(277_803_737);
    (word >> 22) ^ word
}

#[inline]
fn cell2(x: i32, y: i32, seed: u32) -> f32 {
    let h = pcg((x as u32).wrapping_add(pcg((y as u32).wrapping_add(pcg(seed)))));
    (h >> 8) as f32 * (1.0 / 16_777_216.0)
}

#[inline]
fn cell3(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let h = pcg(
        (x as u32).wrapping_add(pcg((y as u32).wrapping_add(pcg((z as u32).wrapping_add(seed))))),
    );
    (h >> 8) as f32 * (1.0 / 16_777_216.0)
}

#[inline]
fn fade(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Value noise in [0, 1].
pub fn vnoise2(x: f32, y: f32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let (tx, ty) = (fade(x - fx), fade(y - fy));
    let a = cell2(ix, iy, seed);
    let b = cell2(ix + 1, iy, seed);
    let c = cell2(ix, iy + 1, seed);
    let d = cell2(ix + 1, iy + 1, seed);
    let ab = a + (b - a) * tx;
    let cd = c + (d - c) * tx;
    ab + (cd - ab) * ty
}

/// Value noise in [0, 1].
pub fn vnoise3(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let (fx, fy, fz) = (x.floor(), y.floor(), z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let (tx, ty, tz) = (fade(x - fx), fade(y - fy), fade(z - fz));
    let l = |dx: i32, dy: i32, dz: i32| cell3(ix + dx, iy + dy, iz + dz, seed);
    let x00 = l(0, 0, 0) + (l(1, 0, 0) - l(0, 0, 0)) * tx;
    let x10 = l(0, 1, 0) + (l(1, 1, 0) - l(0, 1, 0)) * tx;
    let x01 = l(0, 0, 1) + (l(1, 0, 1) - l(0, 0, 1)) * tx;
    let x11 = l(0, 1, 1) + (l(1, 1, 1) - l(0, 1, 1)) * tx;
    let y0 = x00 + (x10 - x00) * ty;
    let y1 = x01 + (x11 - x01) * ty;
    y0 + (y1 - y0) * tz
}

/// Fractal sum of `vnoise2`, normalised to [0, 1].
pub fn fbm2(mut x: f32, mut y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut norm) = (0.0, 0.5, 0.0);
    for i in 0..octaves {
        sum += amp * vnoise2(x, y, seed.wrapping_add(i));
        norm += amp;
        amp *= 0.5;
        // Rotate and scale each octave so the lattice does not line up.
        let (nx, ny) = (1.6 * x + 1.2 * y, -1.2 * x + 1.6 * y);
        x = nx;
        y = ny;
    }
    sum / norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        for i in 0..2000 {
            let t = i as f32 * 0.137 - 50.0;
            let a = vnoise2(t, t * 0.7, 3);
            let b = vnoise3(t, -t * 0.3, t * 1.1, 9);
            let c = fbm2(t, t * 0.2, 5, 1);
            assert!((0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b) && (0.0..=1.0).contains(&c));
        }
    }

    #[test]
    fn twin_reference() {
        // Shared reference values with shaders/lib/noise.wgsl; keep both in step.
        assert_eq!(pcg(0), 129_708_002);
        assert_eq!(pcg(1), 2_831_084_092);
    }
}
