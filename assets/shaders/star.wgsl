// Generated from shaders/star.wgsl by src/shaderpp.rs. Edit the source, not this file.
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
// A star's surface: boiling granulation, drifting spots and limb darkening.
// params: 0 centre (eye-relative) and radius, 1 colour and temperature / 10,000 K,
// 2 seed, time, class, power.

fn spin_y(v: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec3<f32>(c * v.x + s * v.z, v.y, -s * v.x + c * v.z);
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let col = fowlr_mesh.params[1].rgb;
    let p2 = fowlr_mesh.params[2];
    let seed = u32(p2.x);
    let t = p2.y;
    let power = p2.w;

    let n = normalize(in.world_position - p0.xyz);
    let v = normalize(-in.world_position);
    let mu = clamp(dot(n, v), 0.0, 1.0);
    let s = spin_y(n, t * 0.015);

    // Convection cells at two scales, drifting against each other.
    let drift = vec3<f32>(t * 0.05, t * 0.031, -t * 0.04);
    let c1 = vnoise3(s * 48.0 + drift, seed);
    let c2 = vnoise3(s * 131.0 - drift * 1.7, seed + 1u);
    let cells = 1.0 - abs(c1 * 2.0 - 1.0);
    let gran = cells * 0.65 + c2 * 0.35;
    // Spots: cool, dark patches in two bands either side of the equator.
    let band = smoothstep(0.05, 0.25, abs(s.y)) * (1.0 - smoothstep(0.35, 0.55, abs(s.y)));
    let spot = smoothstep(0.66, 0.8, vnoise3(s * 6.0 + vec3<f32>(t * 0.004), seed + 7u)) * band;
    // Bright faculae near the limb.
    let fac = smoothstep(0.55, 0.85, vnoise3(s * 18.0 + drift * 0.3, seed + 3u)) * (1.0 - mu) * 0.8;

    let limb = pow(mu, 0.42);
    let tint = mix(col * vec3<f32>(1.0, 0.72, 0.5), col, limb);
    let intensity = (2.4 + 1.8 * gran + fac) * (0.25 + 0.75 * limb) * (1.0 - 0.7 * spot) * power;
    return vec4<f32>(finish(tint * intensity, cam_exposure(), in.position.xy), 1.0);
}
