// A planet's rings: in its equatorial plane (y = 0 in the planet's frame), from RING_INNER to
// RING_OUTER planet radii. Shared by the rings themselves and the shadow they cast.
#include "noise"

const RING_INNER: f32 = 1.3;
const RING_OUTER: f32 = 2.45;

fn ring_noise(x: f32, seed: u32) -> f32 {
    let i = floor(x);
    let f = x - i;
    let a = f32(pcg(u32(i32(i) + 65536) + seed) & 0xffffu) / 65535.0;
    let b = f32(pcg(u32(i32(i) + 65537) + seed) & 0xffffu) / 65535.0;
    return mix(a, b, f * f * (3.0 - 2.0 * f));
}

// How much of the light the rings stop at `u`, 0 at the inner edge to 1 at the outer.
fn ring_density(u: f32, seed: u32) -> f32 {
    if (u <= 0.0 || u >= 1.0) {
        return 0.0;
    }
    // Seven plain bands, each as thick as chance made it, with a thin gap between each
    // pair and one wide division.
    let x = u * 7.0;
    let f = fract(x);
    let pick = f32(pcg(u32(i32(floor(x)) + 65536) + seed) & 0xffffu) / 65535.0;
    var d = 0.4 + 0.28 * floor(pick * 3.0);
    d *= mix(0.3, 1.0, smoothstep(0.0, 0.06, f) * smoothstep(1.0, 0.94, f));
    let gap = 0.55 + 0.15 * ring_noise(3.7, seed + 3u);
    d *= smoothstep(0.02, 0.03, abs(u - gap));
    d *= smoothstep(0.0, 0.015, u) * smoothstep(1.0, 0.985, u);
    return d;
}

// Shadow of the rings at `p` (planet frame, planet radii) toward the star along `l`.
fn ring_shadow(p: vec3<f32>, l: vec3<f32>, seed: u32) -> f32 {
    if (abs(l.y) < 1e-4) {
        return 1.0;
    }
    let t = -p.y / l.y;
    if (t <= 0.0) {
        return 1.0;
    }
    let r = length((p + l * t).xz);
    return 1.0 - 0.85 * ring_density((r - RING_INNER) / (RING_OUTER - RING_INNER), seed);
}
