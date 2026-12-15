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
// What a world looks like from space, by kind: a painted toy. Each is a few flat colours laid
// in bands with clean edges (sea, shallows, sand, grass, hills, snow), under round white
// clouds. Nothing is grained or speckled. `n` is a direction in the world's own frame.

// How brightly a star lights its worlds, whatever its real output: the eye adapts.
const PLANET_LIGHT: f32 = 1.9;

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
    // Solid ground, 0 to 1, and how cloudy this kind of world is.
    land: f32,
    cover: f32,
}

// The lie of the land, 0 to 1, with `octaves` of detail: never more than four, so coasts
// are rounded (crates/galaxy_core/src/terrain.rs works out the same height).
fn world_height(n: vec3<f32>, seed: u32, octaves: i32) -> f32 {
    let warp = fbm3(n * 1.1 + vec3<f32>(7.0), 2, seed + 11u) - 0.5;
    return fbm3(n * 1.9 + vec3<f32>(warp * 1.3), min(octaves, 4), seed);
}

// Sea level for a world `sea` of whose surface is under water.
fn sea_level(sea: f32) -> f32 {
    return 0.5 + 0.27 * (sea - 0.5);
}

// 0 below `at`, 1 above, across an edge `w` either side: a clean line that does not shimmer.
fn edge(at: f32, x: f32, w: f32) -> f32 {
    return smoothstep(at - w, at + w, x);
}

// Cloud over n: round white puffs, drifting.
fn world_cloud(n: vec3<f32>, seed: u32, time: f32, cover: f32) -> f32 {
    let drift = vec3<f32>(time * 0.004, 0.0, time * 0.0025);
    let curl = fbm3(n * 1.6 + drift * 0.5, 2, seed + 37u) - 0.5;
    let c = fbm3(n * 4.6 + vec3<f32>(curl * 1.1, curl * 0.5, -curl * 0.8) + drift, 2, seed + 31u);
    return edge(0.69 - (cover - 0.5) * 0.16, c, 0.012) * min(cover * 1.6, 0.96);
}

fn world(kind: u32, n: vec3<f32>, seed: u32, sea: f32, time: f32, octaves: i32) -> World {
    var w: World;
    w.glow = vec3<f32>(0.0);
    w.wet = 0.0;
    w.cloud = 0.0;
    w.land = 0.0;
    w.cover = 0.0;
    let lat = abs(n.y);
    // A seeded cast, so two worlds of a kind are not the same colour.
    let tinge = vec3<f32>(
        0.92 + 0.16 * f32(pcg(seed) & 255u) / 255.0,
        0.92 + 0.16 * f32(pcg(seed + 1u) & 255u) / 255.0,
        0.92 + 0.16 * f32(pcg(seed + 2u) & 255u) / 255.0,
    );

    if (kind >= 7u) {
        // Giants: candy stripes along the latitude, their edges waved, and one round storm.
        let stir = fbm3(n * vec3<f32>(1.6, 4.0, 1.6) + vec3<f32>(time * 0.003, 0.0, 0.0), min(octaves, 3), seed) - 0.5;
        let band = sin((n.y + stir * 0.14) * 12.0 + f32(seed & 63u));
        var a = vec3<f32>(0.76, 0.58, 0.38);
        var b = vec3<f32>(0.72, 0.4, 0.24);
        var c = vec3<f32>(0.5, 0.26, 0.2);
        var d = vec3<f32>(0.84, 0.72, 0.52);
        if (kind == 8u) {
            a = vec3<f32>(0.38, 0.68, 0.68);
            b = vec3<f32>(0.24, 0.46, 0.72);
            c = vec3<f32>(0.2, 0.3, 0.62);
            d = vec3<f32>(0.6, 0.8, 0.82);
        }
        var col = mix(c, b, edge(-0.55, band, 0.03));
        col = mix(col, a, edge(0.0, band, 0.03));
        col = mix(col, d, edge(0.62, band, 0.03));
        let spot = fbm3(n * 2.3 + vec3<f32>(time * 0.002, 0.0, 9.0), 2, seed + 5u) * (1.0 - smoothstep(0.3, 0.6, lat));
        col = mix(col, d, edge(0.72, spot, 0.006));
        col = mix(col, b, edge(0.76, spot, 0.006));
        w.albedo = col * tinge;
        return w;
    }
    if (kind == 5u) {
        // Toxic: a deck of cloud in lime and green, blotted with purple.
        let stir = fbm3(n * 2.1 + vec3<f32>(time * 0.004, 0.0, 0.0), min(octaves, 3), seed) - 0.5;
        let band = sin((n.y + stir * 0.5) * 8.0 + f32(seed & 31u));
        var col = mix(vec3<f32>(0.2, 0.42, 0.1), vec3<f32>(0.5, 0.66, 0.12), edge(-0.2, band, 0.03));
        col = mix(col, vec3<f32>(0.76, 0.8, 0.3), edge(0.66, band, 0.03));
        let blot = fbm3(n * 2.6 + vec3<f32>(9.0), 2, seed + 3u);
        w.albedo = mix(col, vec3<f32>(0.46, 0.22, 0.56), edge(0.62, blot, 0.008)) * tinge;
        return w;
    }

    let h = world_height(n, seed, octaves);
    w.land = 1.0;
    if (kind == 4u) {
        // Lava: a chocolate crust in steps, split by rivers of orange with yellow hearts.
        let crack = 1.0 - abs(2.0 * fbm3(n * 3.1 + vec3<f32>(3.0), min(octaves, 4), seed + 5u) - 1.0);
        let f = crack + (0.5 - h) * 0.35;
        var col = mix(vec3<f32>(0.1, 0.055, 0.07), vec3<f32>(0.19, 0.1, 0.1), edge(0.47, h, 0.004));
        col = mix(col, vec3<f32>(0.3, 0.16, 0.13), edge(0.58, h, 0.004));
        w.albedo = mix(col, vec3<f32>(0.42, 0.09, 0.05), edge(0.88, f, 0.006)) * tinge;
        let beat = 0.9 + 0.1 * sin(time * 0.7 + h * 12.0);
        w.glow = (vec3<f32>(0.95, 0.26, 0.03) * edge(0.92, f, 0.006) + vec3<f32>(0.7, 0.5, 0.1) * edge(0.965, f, 0.006)) * beat;
        return w;
    }
    if (kind == 6u) {
        // Barren: soft grey in steps, with round craters, each a dark floor in a pale rim.
        let pit = vnoise3(n * 8.0, seed + 3u);
        var col = mix(vec3<f32>(0.3, 0.29, 0.31), vec3<f32>(0.42, 0.4, 0.41), edge(0.46, h, 0.004));
        col = mix(col, vec3<f32>(0.54, 0.52, 0.51), edge(0.56, h, 0.004));
        col = mix(col, vec3<f32>(0.66, 0.64, 0.62), edge(0.66, pit, 0.004));
        col = mix(col, vec3<f32>(0.22, 0.21, 0.24), edge(0.7, pit, 0.004));
        w.albedo = col * tinge;
        return w;
    }

    let level = sea_level(sea);
    let t = h - level;
    // How wet the land is, which with the latitude says what grows there.
    let damp = fbm3(n * 2.3 + vec3<f32>(5.0), 3, seed + 21u);
    var land: vec3<f32>;
    var deep = vec3<f32>(0.03, 0.12, 0.42);
    var mid = vec3<f32>(0.05, 0.24, 0.56);
    var shallow = vec3<f32>(0.12, 0.46, 0.64);
    var foam = vec3<f32>(0.74, 0.88, 0.92);
    if (kind == 2u) {
        // Desert: sand in steps up to terracotta mesas, striped with dunes; plum rock where
        // it is damp; and salt pans the colour of cream in place of seas.
        let dune = edge(0.0, sin(h * 70.0 + n.y * 9.0), 0.25);
        land = mix(vec3<f32>(0.8, 0.56, 0.27), vec3<f32>(0.86, 0.64, 0.33), dune * (1.0 - edge(0.05, t, 0.004)));
        land = mix(land, vec3<f32>(0.72, 0.4, 0.18), edge(0.05, t, 0.004));
        land = mix(land, vec3<f32>(0.52, 0.24, 0.14), edge(0.1, t, 0.004));
        land = mix(land, vec3<f32>(0.34, 0.17, 0.17), edge(0.66, damp, 0.008));
        deep = vec3<f32>(0.78, 0.72, 0.58);
        mid = vec3<f32>(0.84, 0.78, 0.64);
        shallow = vec3<f32>(0.9, 0.85, 0.72);
        foam = vec3<f32>(0.96, 0.93, 0.84);
        w.cover = 0.25;
    } else if (kind == 3u) {
        // Frozen: pale ice rising to snow, cracked in blue, slate where the rock shows, over
        // a deep sea.
        let crack = 1.0 - edge(0.012, abs(fbm3(n * 4.0, 3, seed + 9u) - 0.5), 0.004);
        land = mix(vec3<f32>(0.46, 0.66, 0.86), vec3<f32>(0.72, 0.82, 0.92), edge(0.045, t, 0.004));
        land = mix(land, vec3<f32>(0.26, 0.5, 0.82), crack * 0.8);
        land = mix(land, vec3<f32>(0.32, 0.38, 0.54), edge(0.66, damp, 0.008) * (1.0 - edge(0.045, t, 0.004)));
        deep = vec3<f32>(0.04, 0.14, 0.4);
        mid = vec3<f32>(0.07, 0.26, 0.54);
        shallow = vec3<f32>(0.2, 0.5, 0.7);
        w.cover = 0.45;
    } else {
        // Terran and ocean worlds: grass, forest where it rains and savanna where it does
        // not, meadow on the hills, rock and snow above, tundra and ice toward the poles,
        // and sand along every shore.
        let arid = 1.0 - damp + 0.16 * (1.0 - min(abs(lat - 0.3) * 3.0, 1.0));
        land = mix(vec3<f32>(0.24, 0.5, 0.11), vec3<f32>(0.1, 0.34, 0.13), edge(0.56, damp, 0.008));
        land = mix(land, vec3<f32>(0.6, 0.62, 0.28), edge(0.66, arid, 0.008));
        land = mix(land, vec3<f32>(0.42, 0.56, 0.16), edge(0.085, t, 0.004));
        land = mix(land, vec3<f32>(0.46, 0.52, 0.36), edge(0.66, lat, 0.01));
        land = mix(land, vec3<f32>(0.5, 0.4, 0.34), edge(0.14, t, 0.004));
        land = mix(land, vec3<f32>(0.86, 0.9, 0.95), edge(0.18, t + lat * 0.04, 0.004));
        land = mix(vec3<f32>(0.86, 0.72, 0.42), land, edge(0.008, t, 0.002));
        if (kind == 1u) {
            mid = vec3<f32>(0.04, 0.3, 0.56);
            shallow = vec3<f32>(0.1, 0.56, 0.62);
        }
        // Polar caps.
        let cap = edge(0.83, lat + (h - 0.5) * 0.5, 0.006);
        land = mix(land, vec3<f32>(0.86, 0.9, 0.95), cap);
        shallow = mix(shallow, vec3<f32>(0.76, 0.85, 0.93), cap);
        mid = mix(mid, vec3<f32>(0.76, 0.85, 0.93), cap);
        deep = mix(deep, vec3<f32>(0.68, 0.79, 0.9), cap);
        w.cover = 0.62;
    }
    // The sea in three steps of depth, with a line of foam where it meets the land.
    var water = mix(deep, mid, edge(-0.075, t, 0.004));
    water = mix(water, shallow, edge(-0.028, t, 0.004));
    water = mix(water, foam, edge(-0.005, t, 0.0015) * step(0.02, sea));
    let is_land = edge(0.0, t, 0.0015);
    w.albedo = mix(water, land, is_land) * tinge;
    w.wet = (1.0 - is_land) * f32(kind <= 1u || kind == 3u);
    w.land = is_land;
    if (octaves >= 3) {
        w.cloud = world_cloud(n, seed, time, w.cover);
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
// A world seen from space. The view's numbers rows 5 and 6 hold its star.
// params: 0 centre (eye-relative) and radius, 1 the rotation into its own frame (quaternion),
// 2 kind (plus 16 with rings, plus 32 when someone lives there, whose towns light its
// night, plus a fraction for how far its clouds have parted), seed, sea fraction,
// atmosphere, 3 sky colour and its radius on
// screen in pixels, which sets how much detail is worth drawing.

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let q = fowlr_mesh.params[1];
    let k = fowlr_mesh.params[2];
    let sky = fowlr_mesh.params[3].rgb;
    let kind = u32(k.x) & 15u;
    let ringed = (u32(k.x) & 16u) != 0u;
    let lived = (u32(k.x) & 32u) != 0u;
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

    var s = world(kind, on, seed, k.z, time, octaves);
    // The world's colours are written as they should look on screen.
    s.albedo = to_linear(s.albedo);
    // The clouds part for a building carried to its place and for an eye come down under them.
    let clear = clamp(fract(k.x) / 0.9, 0.0, 1.0);
    s.cloud *= 1.0 - clear;
    // Lit like a ball in a lamp's light: the light comes softly round toward the dark side,
    // which is dusk blue, never black.
    let ndl = dot(on, lo);
    let day = smoothstep(-0.06, 0.14, ndl);
    let lit = smoothstep(-0.22, 0.62, ndl);
    var shade = 1.0;
    if (ringed) {
        shade = ring_shadow(on, lo, seed);
    }
    // Clouds throw their shadows on the ground a little way down-sun.
    if (s.cover > 0.0 && octaves >= 4) {
        shade *= 1.0 - 0.3 * world_cloud(normalize(on + lo * 0.025), seed, time, s.cover) * (1.0 - s.cloud) * (1.0 - clear);
    }
    let night = vec3<f32>(0.05, 0.06, 0.13);
    var color = s.albedo * (sunlight * lit * shade + night);
    // The sun on the sea: one soft round shine.
    let gleam = max(dot(reflect(-lo, on), vo), 0.0);
    color += sunlight * pow(gleam, 30.0) * 0.16 * s.wet * day * shade * (1.0 - s.cloud);
    let wrap = clamp((ndl + 0.15) / 1.15, 0.0, 1.0);
    // Cloud: plain white.
    color = mix(color, vec3<f32>(0.58, 0.6, 0.64) * (sunlight * mix(lit, 1.0, 0.12 * day) * (0.5 + 0.5 * shade) + night * 1.6), s.cloud);
    color += s.glow;
    // Towns: lights on the night side, gathered where the land is low.
    if (lived && octaves >= 3) {
        let town = smoothstep(0.52, 0.7, fbm3(on * 6.0 + vec3<f32>(2.0), 3, seed + 43u)) * smoothstep(0.5, 0.82, vnoise3(on * 46.0, seed + 41u));
        color += vec3<f32>(1.6, 1.05, 0.5) * town * s.land * (1.0 - day) * (1.0 - 0.85 * s.cloud);
    }

    // The air: haze that thickens toward the limb, and its blue thrown back at the eye. Seen
    // from the ground there is little of it before what is near.
    let rim = pow(1.0 - max(dot(wn, v), 0.0), 3.0) * clamp(length(in.world_position) / (p0.w * 0.3), 0.0, 1.0);
    color = mix(color, sky * sunlight * wrap * 0.5, clamp(rim * air * 0.6, 0.0, 0.8));
    color += sky * sunlight * air * wrap * 0.035;
    // A warm line along the terminator where the light comes in low.
    color += vec3<f32>(1.0, 0.4, 0.15) * sunlight * air * (1.0 - smoothstep(0.0, 0.14, abs(ndl))) * 0.03;

    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
