//! The ground of a world as the planet shader paints it (`shaders/lib/world.wgsl`), worked out
//! here too so the game can tell land from sea where a colony is to stand. Keep the two in
//! step: the numbers below are the shader's.

use crate::noise::vnoise3;
use glam::Vec3;

/// The room a new colony needs for its first buildings, as an angle at the planet's centre.
pub const FOOTPRINT: f32 = 0.08;

/// The seed the shader is given for a planet.
pub fn shader_seed(planet_seed: u64) -> u32 {
    (planet_seed % 9973) as u32
}

fn fbm3(mut p: Vec3, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut norm) = (0.0, 0.5, 0.0);
    for i in 0..octaves {
        sum += amp * vnoise3(p.x, p.y, p.z, seed.wrapping_add(i));
        norm += amp;
        amp *= 0.5;
        p = Vec3::new(1.6 * p.x + 1.2 * p.z, 2.0 * p.y + 3.1, -1.2 * p.x + 1.6 * p.z);
    }
    sum / norm
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The lie of the land at `n` (a direction in the planet's own frame), 0 to 1.
pub fn height(n: Vec3, seed: u32) -> f32 {
    let warp = fbm3(n * 1.1 + Vec3::splat(7.0), 2, seed.wrapping_add(11)) - 0.5;
    fbm3(n * 1.9 + Vec3::splat(warp * 1.3), 6, seed)
}

/// What a colony on each kind of world must stand on.
pub const NEEDS: [&str; 9] = ["Dry land", "Open water", "Firm ground", "The ice sheet", "Solid crust", "Anywhere", "Level ground", "Anywhere", "Anywhere"];

/// Whether the point `n` of a world will bear a building of a colony of its kind.
pub fn bears(kind: u8, seed: u32, sea: f32, n: Vec3) -> bool {
    match kind {
        0..=3 => {
            let t = height(n, seed) - (0.5 + 0.27 * (sea - 0.5));
            if kind == 1 { t < -0.004 } else { t > 0.004 }
        }
        4 => {
            let crack = 1.0 - (2.0 * fbm3(n * 3.1 + Vec3::splat(3.0), 4, seed.wrapping_add(5)) - 1.0).abs();
            smoothstep(0.82, 0.93, crack + (0.5 - height(n, seed)) * 0.35) < 0.02
        }
        6 => vnoise3(n.x * 8.0, n.y * 8.0, n.z * 8.0, seed.wrapping_add(3)) < 0.66,
        _ => true,
    }
}

/// Whether the ground at `site` and for `reach` round it will bear a colony's buildings.
pub fn holds(kind: u8, seed: u32, sea: f32, site: Vec3, reach: f32) -> bool {
    let site = site.normalize_or(Vec3::Y);
    let side = site.any_orthonormal_vector();
    let other = site.cross(side);
    bears(kind, seed, sea, site)
        && (0..8).all(|k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            bears(kind, seed, sea, (site + (side * a.cos() + other * a.sin()) * reach).normalize())
        })
}

/// Whether a colony can be founded at `site`: room there for its first buildings.
pub fn fits(kind: u8, seed: u32, sea: f32, site: Vec3) -> bool {
    holds(kind, seed, sea, site, FOOTPRINT * 0.85)
}

/// A good site near `near`: the closest of a few hundred points spread over the world with
/// room for a colony, or failing that for one building. `near` itself if none will do.
pub fn find(kind: u8, seed: u32, sea: f32, near: Vec3) -> Vec3 {
    const N: usize = 600;
    let mut best: [Option<(f32, Vec3)>; 2] = [None; 2];
    for i in 0..N {
        // A Fibonacci spiral, kept off the poles.
        let y = (1.0 - 2.0 * (i as f32 + 0.5) / N as f32) * 0.8;
        let a = i as f32 * 2.399_963;
        let r = (1.0 - y * y).sqrt();
        let p = Vec3::new(r * a.cos(), y, r * a.sin());
        let d = p.dot(near);
        if !bears(kind, seed, sea, p) {
            continue;
        }
        let roomy = fits(kind, seed, sea, p) as usize;
        if best[roomy].is_none_or(|b| d > b.0) {
            best[roomy] = Some((d, p));
        }
    }
    best[1].or(best[0]).map_or(near, |b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_site_is_found_on_the_right_ground() {
        for kind in 0..9u8 {
            for seed in [1u32, 77, 4242] {
                let site = find(kind, seed, 0.6, Vec3::new(0.6, 0.8, 0.0));
                assert!(fits(kind, seed, 0.6, site), "kind {kind} seed {seed}");
            }
        }
        // Land and sea are told apart: on a half-drowned world neither is everywhere.
        let (mut land, mut water) = (0, 0);
        for i in 0..200 {
            let a = i as f32 * 2.4;
            let p = Vec3::new(a.cos() * (i as f32 * 0.1).sin(), (i as f32 * 0.1).cos(), a.sin() * (i as f32 * 0.1).sin());
            if fits(0, 9, 0.5, p) {
                land += 1;
            }
            if fits(1, 9, 0.5, p) {
                water += 1;
            }
        }
        assert!(land > 10 && water > 10, "{land} on land, {water} on water");
    }
}
