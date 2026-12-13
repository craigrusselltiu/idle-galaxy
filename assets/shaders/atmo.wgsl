// Generated from shaders/atmo.wgsl by src/shaderpp.rs. Edit the source, not this file.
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
// Twin of crates/cosmos_core/src/noise.rs: the same values with the same f32 steps.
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
// ---- lib/atmosphere.wgsl
// A planet's air: single scattering of starlight, Rayleigh and Mie, in units of the planet's
// radius with the planet at the origin. Shared by the planet (aerial perspective, reddened
// sunlight) and its shell (the glowing limb beyond the edge).

// The shell's radius and the air's scale heights, in planet radii. Thicker than Earth's so
// the limb reads at a glance.
const ATMO_TOP: f32 = 1.06;
// Starlight on planets once the eye has adapted to it.
const PLANET_LIGHT: f32 = 2.4;
const ATMO_H_R: f32 = 0.011;
const ATMO_H_M: f32 = 0.004;

struct Air {
    // Scattering per planet radius at the ground.
    beta_r: vec3<f32>,
    beta_m: f32,
    // Mie forward-scattering asymmetry.
    g: f32,
}

// `sky` is the colour the air scatters most (brightest channel about 1), `strength` 0 to 1.
fn air_for(sky: vec3<f32>, strength: f32, kind: u32) -> Air {
    var a: Air;
    let tint = sky / max(max(sky.r, sky.g), max(sky.b, 1e-3));
    // Vertical optical depth: Earth's is about (0.05, 0.11, 0.27).
    a.beta_r = tint * 0.3 * strength / ATMO_H_R;
    var haze = 0.03;
    if (kind == 2u) { haze = 0.12; }
    if (kind == 4u) { haze = 0.2; }
    if (kind == 5u) { haze = 0.9; }
    if (kind == 7u || kind == 8u) { haze = 0.25; }
    a.beta_m = haze * strength / ATMO_H_M;
    a.g = 0.76;
    return a;
}

// Where a ray meets a sphere about the origin: (near, far), or near > far when it misses.
// Measured from the ray's closest approach, so it stays exact from far away.
fn sphere_hit(o: vec3<f32>, d: vec3<f32>, r: f32) -> vec2<f32> {
    let b = dot(o, d);
    let ca = o - b * d;
    let h2 = r * r - dot(ca, ca);
    if (h2 < 0.0) {
        return vec2<f32>(1e9, -1e9);
    }
    let h = sqrt(h2);
    return vec2<f32>(-b - h, -b + h);
}

// Rayleigh and Mie densities at `p`, relative to the ground.
fn air_density(p: vec3<f32>) -> vec2<f32> {
    let h = max(length(p) - 1.0, 0.0);
    return vec2<f32>(exp(-h / ATMO_H_R), exp(-h / ATMO_H_M));
}

// Optical depth (Rayleigh, Mie) from `p` toward the star along `l`. The planet's shadow
// arrives softly, so the terminator has no hard band.
fn air_depth_to_star(p: vec3<f32>, l: vec3<f32>) -> vec2<f32> {
    let far = sphere_hit(p, l, ATMO_TOP).y;
    let n = 5;
    let dt = max(far, 0.0) / f32(n);
    var od = vec2<f32>(0.0);
    for (var i = 0; i < n; i++) {
        od += air_density(p + l * (f32(i) + 0.5) * dt) * dt;
    }
    // Behind the planet: the ray's closest approach dips under the ground.
    let b = dot(p, l);
    let miss = length(p - b * l);
    // Zero at the edge of the shadow, wherever that falls, so the shadow has no seam.
    let shadow = select(0.0, 1.0 - smoothstep(0.985, 1.0, miss), b < 0.0);
    return od + vec2<f32>(shadow * 60.0);
}

fn air_extinction(a: Air, od: vec2<f32>) -> vec3<f32> {
    return a.beta_r * od.x + vec3<f32>(a.beta_m * 1.1 * od.y);
}

struct AirLight {
    // Light scattered toward the eye, per unit starlight.
    inscatter: vec3<f32>,
    // What is left of the light from behind.
    transmit: vec3<f32>,
}

// The air between the eye at `o` looking along `d` and distance `t_end` (planet radii).
fn air_along(o: vec3<f32>, d: vec3<f32>, t_end: f32, l: vec3<f32>, a: Air, steps: i32) -> AirLight {
    var out: AirLight;
    out.inscatter = vec3<f32>(0.0);
    out.transmit = vec3<f32>(1.0);
    let hit = sphere_hit(o, d, ATMO_TOP);
    let t0 = max(hit.x, 0.0);
    let t1 = min(hit.y, t_end);
    if (t1 <= t0) {
        return out;
    }
    let dt = (t1 - t0) / f32(steps);
    var od = vec2<f32>(0.0);
    var sum_r = vec3<f32>(0.0);
    var sum_m = vec3<f32>(0.0);
    for (var i = 0; i < steps; i++) {
        let p = o + d * (t0 + (f32(i) + 0.5) * dt);
        let dens = air_density(p) * dt;
        od += dens * 0.5;
        let att = exp(-air_extinction(a, od + air_depth_to_star(p, l)));
        od += dens * 0.5;
        sum_r += att * dens.x;
        sum_m += att * dens.y;
    }
    let mu = dot(d, l);
    let phase_r = 0.0596831 * (1.0 + mu * mu);
    let g2 = a.g * a.g;
    let phase_m = 0.0795775 * (1.0 - g2) / pow(1.0 + g2 - 2.0 * a.g * mu, 1.5);
    out.inscatter = sum_r * a.beta_r * phase_r + sum_m * a.beta_m * phase_m;
    out.transmit = exp(-air_extinction(a, od));
    return out;
}
// A planet's air, drawn on a sphere a little larger than the planet: the light it scatters
// toward the eye, over the sky and over the ground alike, and how much of what is behind it
// gets through (premultiplied). Integrating to the true sphere leaves no seam at the edge.
// params: 0 centre (eye-relative) and planet radius, 1 sky colour and strength, 2 kind.

// Scattered light relative to lit ground: about pi for a matte surface.
const AIR_GAIN: f32 = 4.0;

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let centre = p0.xyz;
    let radius = p0.w;
    let sky = fowlr_mesh.params[1].rgb;
    let strength = fowlr_mesh.params[1].w;
    let kind = u32(fowlr_mesh.params[2].x);

    let d = normalize(in.world_position);
    let o = -centre / radius;
    let ground = sphere_hit(o, d, 1.0);
    let t_end = select(1e9, ground.x, ground.x < ground.y && ground.x > 0.0);
    let l = normalize(fowlr_view.numbers[5].xyz - centre);
    // The eye adapts to the star it is near: its colour, at a steady brightness.
    let sunlight = fowlr_view.numbers[6].rgb * PLANET_LIGHT;
    let a = air_along(o, d, t_end, l, air_for(sky, strength, kind), 12);
    let cover = 1.0 - (a.transmit.r + a.transmit.g + a.transmit.b) / 3.0;
    // No dither: it would lie over the whole shell.
    return vec4<f32>(tonemap(a.inscatter * sunlight * AIR_GAIN * cam_exposure()), cover);
}
