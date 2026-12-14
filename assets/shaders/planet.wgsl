// Generated from shaders/planet.wgsl by src/shaderpp.rs. Edit the source, not this file.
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
// ---- lib/world.wgsl
// What a world looks like from space, by kind. Stylised: a few octaves of noise, terraced
// colour ramps and clean coasts. `n` is a direction in the world's own frame.

// How brightly a star lights its worlds, whatever its real output: the eye adapts.
const PLANET_LIGHT: f32 = 2.4;

fn qrot(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

fn fbm3(p0: vec3<f32>, octaves: i32, seed: u32) -> f32 {
    var p = p0;
    var sum = 0.0;
    var amp = 0.5;
    var norm = 0.0;
    for (var i = 0; i < octaves; i++) {
        sum += amp * vnoise3(p, seed + u32(i));
        norm += amp;
        amp *= 0.5;
        p = vec3<f32>(1.6 * p.x + 1.2 * p.z, 2.0 * p.y + 3.1, -1.2 * p.x + 1.6 * p.z);
    }
    return sum / norm;
}

struct World {
    albedo: vec3<f32>,
    // Light of its own: lava.
    glow: vec3<f32>,
    // Open water, 0 to 1.
    wet: f32,
    cloud: f32,
}

// The lie of the land, 0 to 1, with `octaves` of detail.
fn world_height(n: vec3<f32>, seed: u32, octaves: i32) -> f32 {
    let warp = fbm3(n * 1.1 + vec3<f32>(7.0), 2, seed + 11u) - 0.5;
    return fbm3(n * 1.9 + vec3<f32>(warp * 1.3), octaves, seed);
}

// Sea level for a world `sea` of whose surface is under water.
fn sea_level(sea: f32) -> f32 {
    return 0.5 + 0.27 * (sea - 0.5);
}

fn terrace(e: f32, steps: f32) -> f32 {
    return mix(e, floor(e * steps) / steps, 0.65);
}

fn world(kind: u32, n: vec3<f32>, seed: u32, sea: f32, time: f32, octaves: i32) -> World {
    var w: World;
    w.glow = vec3<f32>(0.0);
    w.wet = 0.0;
    w.cloud = 0.0;
    let lat = abs(n.y);
    // A seeded cast, so two worlds of a kind are not the same colour.
    let tinge = vec3<f32>(
        0.88 + 0.24 * f32(pcg(seed) & 255u) / 255.0,
        0.88 + 0.24 * f32(pcg(seed + 1u) & 255u) / 255.0,
        0.88 + 0.24 * f32(pcg(seed + 2u) & 255u) / 255.0,
    );

    if (kind >= 7u) {
        // Giants: bands along the latitude, stirred, with a storm or two.
        let stir = fbm3(n * vec3<f32>(1.6, 5.0, 1.6) + vec3<f32>(time * 0.003, 0.0, 0.0), min(octaves, 4), seed) - 0.5;
        let band = sin((n.y + stir * 0.16) * 17.0 + f32(seed & 63u));
        let fine = sin((n.y + stir * 0.3) * 53.0);
        var a = vec3<f32>(0.78, 0.62, 0.42);
        var b = vec3<f32>(0.42, 0.24, 0.13);
        var c = vec3<f32>(0.9, 0.82, 0.68);
        if (kind == 8u) {
            a = vec3<f32>(0.2, 0.5, 0.66);
            b = vec3<f32>(0.1, 0.28, 0.52);
            c = vec3<f32>(0.5, 0.78, 0.84);
        }
        var col = mix(a, b, smoothstep(-0.35, 0.35, band));
        col = mix(col, c, smoothstep(0.55, 0.95, fine) * 0.35);
        let storm = smoothstep(0.7, 0.78, fbm3(n * 2.3 + vec3<f32>(time * 0.002, 0.0, 9.0), 2, seed + 5u)) * (1.0 - smoothstep(0.3, 0.6, lat));
        w.albedo = mix(col, c * 1.1, storm) * tinge;
        return w;
    }
    if (kind == 5u) {
        // Toxic: nothing but a boiling deck of cloud.
        let stir = fbm3(n * 2.1 + vec3<f32>(time * 0.004, 0.0, 0.0), min(octaves, 4), seed) - 0.5;
        let band = sin((n.y + stir * 0.5) * 9.0 + f32(seed & 31u));
        var col = mix(vec3<f32>(0.5, 0.56, 0.1), vec3<f32>(0.14, 0.3, 0.07), smoothstep(-0.5, 0.5, band));
        let blot = smoothstep(0.56, 0.7, fbm3(n * 3.0 + vec3<f32>(9.0), 3, seed + 3u));
        w.albedo = mix(col, vec3<f32>(0.32, 0.12, 0.36), blot * 0.7) * tinge;
        return w;
    }

    let h = world_height(n, seed, octaves);
    if (kind == 4u) {
        // Lava: a black crust split by rivers of fire.
        let crack = 1.0 - abs(2.0 * fbm3(n * 3.1 + vec3<f32>(3.0), min(octaves, 4), seed + 5u) - 1.0);
        let fire = smoothstep(0.82, 0.93, crack + (0.5 - h) * 0.35);
        w.albedo = mix(vec3<f32>(0.05, 0.04, 0.04), vec3<f32>(0.2, 0.09, 0.05), terrace(smoothstep(0.35, 0.7, h), 4.0)) * tinge;
        w.glow = vec3<f32>(5.0, 1.0, 0.12) * fire * (0.8 + 0.2 * sin(time * 0.7 + h * 40.0));
        return w;
    }
    if (kind == 6u) {
        // Barren: grey regolith, pocked.
        let pit = vnoise3(n * 8.0, seed + 3u);
        let pit2 = vnoise3(n * 19.0, seed + 4u);
        var col = mix(vec3<f32>(0.16, 0.155, 0.15), vec3<f32>(0.36, 0.34, 0.32), terrace(smoothstep(0.3, 0.7, h), 5.0));
        col *= 1.0 - 0.45 * smoothstep(0.7, 0.76, pit) + 0.25 * smoothstep(0.66, 0.7, pit) * (1.0 - smoothstep(0.7, 0.72, pit));
        col *= 1.0 - 0.3 * smoothstep(0.74, 0.78, pit2);
        w.albedo = col * tinge;
        return w;
    }

    let level = sea_level(sea);
    let t = h - level;
    let e = terrace(clamp(t / 0.2, 0.0, 1.0), 6.0);
    let shore = 1.0 - smoothstep(0.0, 0.012, abs(t));
    var land: vec3<f32>;
    var deep = vec3<f32>(0.008, 0.045, 0.17);
    var shallow = vec3<f32>(0.02, 0.2, 0.34);
    var cloud_cover = 0.0;
    if (kind == 2u) {
        // Desert: dunes and red rock; what little water there is lies in salt pans.
        let dune = 0.5 + 0.5 * sin(h * 70.0 + n.y * 9.0);
        land = mix(vec3<f32>(0.62, 0.4, 0.2), vec3<f32>(0.4, 0.2, 0.1), e);
        land = mix(land, vec3<f32>(0.72, 0.52, 0.3), dune * 0.25 * (1.0 - e));
        deep = vec3<f32>(0.62, 0.58, 0.5);
        shallow = vec3<f32>(0.7, 0.62, 0.48);
        cloud_cover = 0.3;
    } else if (kind == 3u) {
        // Frozen: sheet ice over rock and a dark sea.
        let crack = 1.0 - smoothstep(0.0, 0.02, abs(fbm3(n * 4.0, 3, seed + 9u) - 0.5));
        land = mix(vec3<f32>(0.5, 0.68, 0.84), vec3<f32>(0.86, 0.92, 0.96), e);
        land = mix(land, vec3<f32>(0.25, 0.45, 0.7), crack * 0.6);
        deep = vec3<f32>(0.01, 0.05, 0.13);
        shallow = vec3<f32>(0.08, 0.3, 0.45);
        cloud_cover = 0.5;
    } else {
        // Terran and ocean worlds: beach, green, rock, snow.
        land = mix(vec3<f32>(0.14, 0.36, 0.1), vec3<f32>(0.045, 0.17, 0.055), smoothstep(0.1, 0.45, e));
        land = mix(land, vec3<f32>(0.3, 0.26, 0.22), smoothstep(0.5, 0.7, e));
        land = mix(land, vec3<f32>(0.9, 0.92, 0.95), smoothstep(0.78, 0.9, e));
        land = mix(vec3<f32>(0.62, 0.55, 0.36), land, smoothstep(0.0, 0.07, t / 0.2));
        if (kind == 1u) {
            shallow = vec3<f32>(0.02, 0.3, 0.36);
        }
        // Polar caps, ragged at the edge.
        let cap = smoothstep(0.8, 0.86, lat + (h - 0.5) * 0.5);
        land = mix(land, vec3<f32>(0.9, 0.93, 0.96), cap);
        shallow = mix(shallow, vec3<f32>(0.8, 0.88, 0.94), cap);
        deep = mix(deep, vec3<f32>(0.7, 0.8, 0.9), cap);
        cloud_cover = 0.7;
    }
    let water = mix(shallow, deep, smoothstep(0.0, 0.1, -t));
    let is_land = step(0.0, t);
    w.albedo = mix(water, land, is_land) * tinge;
    w.albedo = mix(w.albedo, vec3<f32>(0.85, 0.9, 0.92), shore * 0.35 * step(0.02, sea));
    w.wet = (1.0 - is_land) * f32(kind <= 1u || kind == 3u);
    if (octaves >= 3) {
        let c = fbm3(n * 3.3 + vec3<f32>(time * 0.004, 0.0, time * 0.0025), 3, seed + 31u);
        w.cloud = smoothstep(0.6, 0.68, c) * cloud_cover;
    }
    return w;
}
// ---- lib/rings.wgsl
// A planet's rings: in its equatorial plane (y = 0 in the planet's frame), from RING_INNER to
// RING_OUTER planet radii. Shared by the rings themselves and the shadow they cast.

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
    let f = 0.45 * ring_noise(u * 9.0, seed) + 0.3 * ring_noise(u * 37.0, seed + 1u) + 0.25 * ring_noise(u * 160.0, seed + 2u);
    var d = clamp(f * 1.7 - 0.35, 0.0, 1.0);
    // A dark division two thirds of the way out, and soft inner and outer edges.
    let gap = 0.55 + 0.15 * ring_noise(3.7, seed + 3u);
    d *= smoothstep(0.012, 0.03, abs(u - gap));
    d *= smoothstep(0.0, 0.06, u) * smoothstep(1.0, 0.9, u);
    // The innermost ring is a faint haze.
    d *= mix(0.35, 1.0, smoothstep(0.08, 0.2, u));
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
// A world seen from space. The view's numbers rows 5 and 6 hold its star.
// params: 0 centre (eye-relative) and radius, 1 the rotation into its own frame (quaternion),
// 2 kind (plus 16 with rings), seed, sea fraction, atmosphere, 3 sky colour and its radius on
// screen in pixels, which sets how much detail is worth drawing.

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let q = fowlr_mesh.params[1];
    let k = fowlr_mesh.params[2];
    let sky = fowlr_mesh.params[3].rgb;
    let kind = u32(k.x) & 15u;
    let ringed = u32(k.x) >= 16u;
    let seed = u32(k.y);
    let air = k.w;
    let time = cam_time();
    let centre = p0.xyz;
    let octaves = i32(clamp(log2(max(fowlr_mesh.params[3].w, 1.0) / 10.0) + 2.0, 2.0, 6.0));

    let wn = normalize(in.world_position - centre);
    let l = normalize(fowlr_view.numbers[5].xyz - centre);
    let v = normalize(-in.world_position);
    let on = qrot(q, wn);
    let lo = qrot(q, l);
    let vo = qrot(q, v);
    let sunlight = fowlr_view.numbers[6].rgb * PLANET_LIGHT;

    let s = world(kind, on, seed, k.z, time, octaves);

    // Relief on rocky worlds: bend the normal down the slope of the land.
    var nrm = on;
    if (kind < 7u && kind != 5u && octaves >= 3) {
        let eps = 0.004;
        let t1 = normalize(cross(on, vec3<f32>(0.0, 1.0, 0.001)));
        let t2 = cross(on, t1);
        let h0 = world_height(on, seed, 3);
        let h1 = world_height(normalize(on + t1 * eps), seed, 3);
        let h2 = world_height(normalize(on + t2 * eps), seed, 3);
        let slope = (t1 * (h1 - h0) + t2 * (h2 - h0)) / eps;
        nrm = normalize(on - slope * 0.09 * (1.0 - s.wet));
    }

    let ndl = dot(on, lo);
    let day = smoothstep(-0.1, 0.18, ndl);
    let lit = max(dot(nrm, lo), 0.0);
    // A soft step at the terminator keeps the day side bright and the shape graphic.
    let diffuse = mix(lit, smoothstep(0.0, 0.45, lit), 0.4) * day;
    var shade = 1.0;
    if (ringed) {
        shade = ring_shadow(on, lo, seed);
    }
    let night = vec3<f32>(0.012, 0.016, 0.03);
    var color = s.albedo * (sunlight * diffuse * shade + night);
    let glint = pow(max(dot(reflect(-lo, on), vo), 0.0), 48.0) * s.wet * day;
    color += sunlight * glint * 0.5;
    let wrap = clamp((ndl + 0.15) / 1.15, 0.0, 1.0);
    color = mix(color, vec3<f32>(0.93, 0.95, 0.98) * (sunlight * wrap * shade + night), s.cloud);
    color += s.glow;

    // The air: a rim of sky colour that brightens toward the limb on the day side.
    let rim = pow(1.0 - max(dot(wn, v), 0.0), 2.6);
    color += sky * sunlight * rim * air * (0.08 + 0.92 * wrap) * 0.55;
    // A warm line along the terminator where the light comes in low.
    color += vec3<f32>(1.0, 0.42, 0.18) * sunlight * air * (1.0 - smoothstep(0.0, 0.16, abs(ndl))) * 0.035;

    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
