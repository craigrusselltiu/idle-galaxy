// Generated from shaders/sky.wgsl by src/shaderpp.rs. Edit the source, not this file.
// ---- lib/cam.wgsl
// The camera rows every view carries (src/gfx.rs camera_rows). Mesh shaders only.

fn cam_eye() -> vec3<f32> {
    return fowlr_view.numbers[0].xyz;
}

fn cam_time() -> f32 {
    return fowlr_view.numbers[0].w;
}

fn cam_exposure() -> f32 {
    return fowlr_view.numbers[3].w;
}

// Normalised device coordinates of a canvas pixel.
fn cam_ndc(px: vec2<f32>) -> vec2<f32> {
    let vp = fowlr_view.viewport;
    return vec2<f32>((px.x - vp.x) / vp.z * 2.0 - 1.0, 1.0 - (px.y - vp.y) / vp.w * 2.0);
}

// World-space direction through a canvas pixel.
fn cam_ray(px: vec2<f32>) -> vec3<f32> {
    let n = cam_ndc(px);
    let r = fowlr_view.numbers[1];
    let u = fowlr_view.numbers[2];
    return normalize(fowlr_view.numbers[3].xyz + n.x * r.w * r.xyz + n.y * u.w * u.xyz);
}

// Angular size of one pixel, in radians.
fn cam_pixel_angle() -> f32 {
    return 2.0 * fowlr_view.numbers[2].w / fowlr_view.viewport.w;
}
// ---- lib/noise.wgsl
// Twin of crates/galaxy_core/src/noise.rs: the same values with the same f32 steps.
// pcg(0) == 129708002u and pcg(1) == 2831084092u.

fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

fn cell2(x: i32, y: i32, seed: u32) -> f32 {
    let h = pcg(u32(x) + pcg(u32(y) + pcg(seed)));
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

fn cell3(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let h = pcg(u32(x) + pcg(u32(y) + pcg(u32(z) + seed)));
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

fn fade(t: f32) -> f32 {
    return t * t * (3.0 - 2.0 * t);
}

fn vnoise2(p: vec2<f32>, seed: u32) -> f32 {
    let f = floor(p);
    let i = vec2<i32>(f);
    let t = vec2<f32>(fade(p.x - f.x), fade(p.y - f.y));
    let a = cell2(i.x, i.y, seed);
    let b = cell2(i.x + 1, i.y, seed);
    let c = cell2(i.x, i.y + 1, seed);
    let d = cell2(i.x + 1, i.y + 1, seed);
    let ab = a + (b - a) * t.x;
    let cd = c + (d - c) * t.x;
    return ab + (cd - ab) * t.y;
}

fn vnoise3(p: vec3<f32>, seed: u32) -> f32 {
    let f = floor(p);
    let i = vec3<i32>(f);
    let t = vec3<f32>(fade(p.x - f.x), fade(p.y - f.y), fade(p.z - f.z));
    let x00 = mix(cell3(i.x, i.y, i.z, seed), cell3(i.x + 1, i.y, i.z, seed), t.x);
    let x10 = mix(cell3(i.x, i.y + 1, i.z, seed), cell3(i.x + 1, i.y + 1, i.z, seed), t.x);
    let x01 = mix(cell3(i.x, i.y, i.z + 1, seed), cell3(i.x + 1, i.y, i.z + 1, seed), t.x);
    let x11 = mix(cell3(i.x, i.y + 1, i.z + 1, seed), cell3(i.x + 1, i.y + 1, i.z + 1, seed), t.x);
    return mix(mix(x00, x10, t.y), mix(x01, x11, t.y), t.z);
}

fn fbm2(p0: vec2<f32>, octaves: u32, seed: u32) -> f32 {
    var p = p0;
    var sum = 0.0;
    var amp = 0.5;
    var norm = 0.0;
    for (var i = 0u; i < octaves; i++) {
        sum += amp * vnoise2(p, seed + i);
        norm += amp;
        amp *= 0.5;
        p = vec2<f32>(1.6 * p.x + 1.2 * p.y, -1.2 * p.x + 1.6 * p.y);
    }
    return sum / norm;
}
// ---- lib/color.wgsl
// Colour helpers usable by mesh shaders and materials alike (no engine bindings).

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((max(c, vec3<f32>(0.0)) + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

// Filmic curve (Narkowicz's ACES fit), input in linear light, output in linear 0..1.
fn tonemap(x: vec3<f32>) -> vec3<f32> {
    let a = x * (2.51 * x + 0.03);
    let b = x * (2.43 * x + 0.59) + 0.14;
    return clamp(a / b, vec3<f32>(0.0), vec3<f32>(1.0));
}

// Integer hash of a pixel to [0, 1).
fn pixel_hash(p: vec2<f32>, salt: u32) -> f32 {
    let q = vec2<u32>(vec2<i32>(floor(p)));
    let h = pcg(q.x + pcg(q.y + pcg(salt)));
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

// Tone-maps scene light and adds a triangular dither of one 8-bit step in display space,
// so dark gradients of space never band. Returns linear light for the sRGB target.
fn finish(hdr: vec3<f32>, exposure: f32, px: vec2<f32>) -> vec3<f32> {
    let mapped = to_srgb(tonemap(hdr * exposure));
    let d = (pixel_hash(px, 11u) + pixel_hash(px, 23u) - 1.0) / 255.0;
    return to_linear(clamp(mapped + vec3<f32>(d), vec3<f32>(0.0), vec3<f32>(1.0)));
}
// ---- lib/galaxy.wgsl
// The galaxy's light, twin of crates/galaxy_core/src/galaxy.rs. Units: kly. The baked map
// (R arms, G dust, B knots, A grain) is the mesh's first image; numbers[4].x is its extent.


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
// The sky everywhere: the galaxy's glow, then faint background stars in what it leaves,
// twinkling, and now and then a shooting star.

// One layer of background stars on a cube-map grid of `cells` per face.
fn star_layer(rd: vec3<f32>, cells: f32, salt: u32, density: f32, gain: f32) -> vec3<f32> {
    let a = abs(rd);
    var face: u32;
    var uv: vec2<f32>;
    if (a.x >= a.y && a.x >= a.z) {
        face = select(1u, 0u, rd.x > 0.0);
        uv = rd.zy / a.x;
    } else if (a.y >= a.z) {
        face = select(3u, 2u, rd.y > 0.0);
        uv = rd.xz / a.y;
    } else {
        face = select(5u, 4u, rd.z > 0.0);
        uv = rd.xy / a.z;
    }
    let g = (uv * 0.5 + 0.5) * cells;
    let base = floor(g);
    // Pixels per grid cell: a face spans about 90 degrees.
    let cell_px = (1.5707963 / cells) / cam_pixel_angle();
    // A star keeps well inside its own cell, so no neighbour's light reaches this pixel.
    let id = vec2<u32>(vec2<i32>(base));
    let h = pcg(id.x + pcg(id.y + pcg(face * 7919u + salt)));
    if (f32(h & 0xffffu) / 65535.0 > density) {
        return vec3<f32>(0.0);
    }
    let h2 = pcg(h);
    let h3 = pcg(h2);
    let at = base + vec2<f32>(0.28 + 0.44 * f32(h2 & 0xffffu) / 65535.0, 0.28 + 0.44 * f32(h2 >> 16u) / 65535.0);
    let d_px = length(g - at) * cell_px;
    let mag = pow(f32(h3 & 0xffffu) / 65535.0, 9.0);
    let t = f32(h3 >> 16u) / 65535.0;
    let tint = mix(vec3<f32>(1.0, 0.72, 0.5), vec3<f32>(0.7, 0.82, 1.0), t);
    let wink = 0.72 + 0.42 * sin(cam_time() * (1.2 + 3.5 * t) + f32(h3 & 255u));
    return tint * (0.012 + mag * 2.5) * gain * exp(-d_px * d_px * 1.1) * wink;
}

fn any_way(h: u32) -> vec3<f32> {
    return normalize(vec3<f32>(f32(h & 1023u), f32((h >> 10u) & 1023u), f32((h >> 20u) & 1023u)) / 511.5 - 1.0 + vec3<f32>(0.001));
}

// A shooting star: every few seconds a short streak across some patch of sky, bright at
// its head and fading behind.
fn meteor(rd: vec3<f32>, slot: u32) -> f32 {
    let period = 4.0 + 2.6 * f32(slot);
    let t = cam_time() / period + f32(slot) * 0.37;
    let k = fract(t) * period / 0.8;
    if (k > 1.0) {
        return 0.0;
    }
    let h = pcg(u32(floor(t)) * 2u + slot * 7717u + 13u);
    let start = any_way(h);
    let dir = normalize(cross(start, any_way(pcg(h))));
    if (dot(rd, start) < 0.8) {
        return 0.0;
    }
    let behind = k * 0.34 - dot(rd, dir);
    if (behind < 0.0 || behind > 0.14) {
        return 0.0;
    }
    let off = dot(rd, cross(dir, start)) / (cam_pixel_angle() * 1.3);
    return exp(-off * off) * pow(1.0 - behind / 0.14, 2.0) * sin(k * 3.14159) * 2.2;
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let px = in.position.xy;
    let rd = cam_ray(px);
    let stars = star_layer(rd, 150.0, 3u, 0.07, 0.4) + star_layer(rd, 48.0, 5u, 0.16, 1.0) + vec3<f32>(1.0, 0.93, 0.8) * (meteor(rd, 0u) + meteor(rd, 1u) + meteor(rd, 2u));
    // numbers[4].z: 0 reads the kept panorama (image2), 1 marches the galaxy afresh, which
    // only the views from outside it need.
    if (fowlr_view.numbers[4].z < 0.5) {
        let uv = vec2<f32>(atan2(rd.x, rd.z) / 6.2831853 + 0.5, 0.5 - asin(clamp(rd.y, -1.0, 1.0)) / 3.14159265);
        let kept = textureSampleLevel(image2, image2_sampler, uv, 0.0);
        let add = vec3<f32>(1.0) - exp(-stars * cam_exposure() * 1.6);
        return vec4<f32>(kept.rgb + add * kept.a, 1.0);
    }
    // Interleaved gradient noise: well spread step offsets with no visible pattern.
    let jitter = fract(52.9829189 * fract(dot(px, vec2<f32>(0.06711056, 0.00583715))));
    let g = galaxy_light(cam_eye(), rd, jitter, 56);
    // numbers[4].y: the eye's adaptation; inside the disc the band stays faint.
    var light = g.rgb * 0.38 * fowlr_view.numbers[4].y;
    light += stars * g.a;
    light += vec3<f32>(0.0025, 0.003, 0.005) * g.a;
    return vec4<f32>(finish(light, cam_exposure(), px), 1.0);
}
