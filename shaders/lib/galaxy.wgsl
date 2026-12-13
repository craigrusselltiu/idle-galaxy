// The galaxy's light, twin of crates/cosmos_core/src/galaxy.rs. Units: kly. The baked map
// (R arms, G dust, B knots, A grain) is the mesh's first image; numbers[4].x is its extent.

#include "color"

const G_RADIUS: f32 = 62.0;
const G_HALF_HEIGHT: f32 = 9.0;
// The glow fades in between these distances from the eye; nearer stars are drawn as points.
const G_GLOW_NEAR: vec2<f32> = vec2<f32>(0.3, 2.5);

fn galaxy_map(p: vec2<f32>) -> vec4<f32> {
    let uv = p / (2.0 * fowlr_view.numbers[4].x) + 0.5;
    let raw = textureSampleLevel(image, image_sampler, uv, 0.0);
    // The game blends in linear light, so the engine decoded the map as sRGB; undo that.
    return vec4<f32>(to_srgb(raw.rgb), raw.a);
}

struct GalaxySample {
    light: vec3<f32>,
    dust: f32,
}

fn galaxy_sample(p: vec3<f32>) -> GalaxySample {
    let m = galaxy_map(p.xz);
    let r = length(p.xz);
    let ay = abs(p.y);
    let grain = 0.55 + 0.9 * m.a;

    let disc = exp(-r / 13.0) * exp(-ay / 0.45);
    let young = m.r * exp(-ay / 0.16) * exp(-r / 21.0);
    let s = length(vec3<f32>(p.x, p.y * 1.6, p.z));
    let bulge = exp(-pow(s / 3.6, 1.3)) * 2.2;
    let bc = cos(0.45);
    let bs = sin(0.45);
    let bx = bc * p.x + bs * p.z;
    let bz = -bs * p.x + bc * p.z;
    let bar = exp(-(bx * bx / 56.25 + bz * bz / 2.2 + p.y * p.y / 0.8)) * 1.6;

    let old_c = vec3<f32>(1.0, 0.74, 0.48);
    let young_c = vec3<f32>(0.52, 0.68, 1.0);
    let core_c = vec3<f32>(1.0, 0.72, 0.42);
    let pink = vec3<f32>(1.0, 0.22, 0.42);

    var light = old_c * disc * 0.3 * grain;
    light += mix(old_c, young_c, 0.75) * disc * m.r * 1.5 * grain;
    light += young_c * young * 2.4 * grain;
    light += core_c * (bulge + bar);
    light += pink * m.b * m.b * exp(-ay / 0.1) * 3.0;

    var out: GalaxySample;
    out.light = light;
    out.dust = m.g * exp(-ay / 0.09) * 9.0 + exp(-r / 16.0) * exp(-ay / 0.12) * 0.9;
    return out;
}

// Light reaching `eye` along `rd` through the galaxy. `jitter` in [0, 1) offsets the steps
// per pixel; `steps` trades quality for speed.
fn galaxy_light(eye: vec3<f32>, rd: vec3<f32>, jitter: f32, steps: i32) -> vec4<f32> {
    let b = dot(eye, rd);
    let c = dot(eye, eye) - G_RADIUS * G_RADIUS;
    let disc = b * b - c;
    if (disc <= 0.0) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let sq = sqrt(disc);
    var t0 = max(-b - sq, 0.0);
    var t1 = -b + sq;
    if (abs(rd.y) > 1e-5) {
        let ta = (-G_HALF_HEIGHT - eye.y) / rd.y;
        let tb = (G_HALF_HEIGHT - eye.y) / rd.y;
        t0 = max(t0, min(ta, tb));
        t1 = min(t1, max(ta, tb));
    } else if (abs(eye.y) > G_HALF_HEIGHT) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    if (t1 <= t0) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    // Steps bunch up near the eye (quadratic spacing): fine detail close, coarse far away.
    let span = t1 - t0;
    let n = f32(steps);
    var trans = vec3<f32>(1.0);
    var light = vec3<f32>(0.0);
    let extinction = vec3<f32>(0.75, 1.0, 1.35);
    for (var i = 0; i < steps; i++) {
        let f = (f32(i) + jitter) / n;
        let t = t0 + span * f * f;
        let dt = span * 2.0 * max(f, 0.5 / n) / n;
        let smp = galaxy_sample(eye + rd * t);
        light += trans * smp.light * dt * smoothstep(G_GLOW_NEAR.x, G_GLOW_NEAR.y, t);
        trans *= exp(-extinction * smp.dust * dt);
        if (max(trans.r, max(trans.g, trans.b)) < 0.01) {
            break;
        }
    }
    return vec4<f32>(light, (trans.r + trans.g + trans.b) / 3.0);
}
