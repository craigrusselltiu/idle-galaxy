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
// ---- lib/planet.wgsl
// Planet surfaces, shared by the orbital view and the terrain. Kinds follow PlanetKind:
// 0 terran, 1 ocean, 2 desert, 3 arctic, 4 lava, 5 toxic, 6 barren, 7 gas giant, 8 ice giant.

fn qrot(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

fn fbm3(p0: vec3<f32>, octaves: u32, seed: u32) -> f32 {
    var p = p0;
    var sum = 0.0;
    var amp = 0.5;
    var norm = 0.0;
    for (var i = 0u; i < octaves; i++) {
        sum += amp * vnoise3(p, seed + i);
        norm += amp;
        amp *= 0.5;
        p = vec3<f32>(1.7 * p.x + 1.1 * p.z, 1.9 * p.y + 0.3 * p.x, -1.1 * p.x + 1.7 * p.z) + vec3<f32>(3.1, 1.7, 5.3);
    }
    return sum / norm;
}

// Ridged noise: sharp crests for mountain chains.
fn ridged3(p0: vec3<f32>, octaves: u32, seed: u32) -> f32 {
    var p = p0;
    var sum = 0.0;
    var amp = 0.5;
    var norm = 0.0;
    var prev = 1.0;
    for (var i = 0u; i < octaves; i++) {
        let n = 1.0 - abs(vnoise3(p, seed + i) * 2.0 - 1.0);
        let r = n * n * prev;
        prev = r;
        sum += amp * r;
        norm += amp;
        amp *= 0.5;
        p = p * 2.03 + vec3<f32>(1.3, 4.1, 2.7);
    }
    return sum / norm;
}

struct Surface {
    albedo: vec3<f32>,
    // 0 rough land, 1 calm water (glint).
    wet: f32,
    // Light the surface gives off (lava, city lights), linear.
    glow: vec3<f32>,
    // Cloud cover 0..1.
    cloud: f32,
    // City lights, seen on the night side, linear.
    lights: vec3<f32>,
}

// Cloud cover 0..1 for the kinds that have weather.
fn clouds(kind: u32, n: vec3<f32>, seed: u32, time: f32) -> f32 {
    if (kind == 5u) {
        return smoothstep(0.35, 0.75, fbm3(n * 2.5 + vec3<f32>(time * 0.003, 0.0, 0.0), 5u, seed + 60u));
    }
    if (kind == 0u || kind == 1u || kind == 3u) {
        let swirl = vec3<f32>(time * 0.004, 0.0, time * 0.0015);
        let w = fbm3(n * 3.0 + swirl, 3u, seed + 80u) - 0.5;
        // Bands of weather: busier near the equator and in the storm latitudes.
        let belt = 0.06 * cos(n.y * 9.0);
        // Fine noise eats into the edges so they break up instead of blurring.
        let fine = fbm3(n * 26.0 + w * 3.0 + swirl * 3.0, 3u, seed + 82u);
        let body = fbm3(n * 4.2 + w * 1.5 + swirl, 6u, seed + 81u) - (fine - 0.5) * 0.16;
        return smoothstep(0.52 - belt, 0.7 - belt, body);
    }
    return 0.0;
}

// Impact craters from the cells of a grid: bowls with raised rims, a height offset about 0.
fn craters(n: vec3<f32>, scale: f32, seed: u32) -> f32 {
    let p = n * scale;
    let base = floor(p);
    var h = 0.0;
    for (var z = -1; z <= 1; z++) {
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let c = base + vec3<f32>(f32(x), f32(y), f32(z));
                let id = vec3<u32>(vec3<i32>(c) + vec3<i32>(8192));
                let hs = pcg(id.x + pcg(id.y + pcg(id.z + seed)));
                if ((hs & 3u) != 0u) {
                    continue;
                }
                let r = 0.15 + 0.3 * f32((hs >> 2u) & 255u) / 255.0;
                let off = vec3<f32>(f32((hs >> 10u) & 63u), f32((hs >> 16u) & 63u), f32((hs >> 22u) & 63u)) / 63.0;
                let d = length(p - (c + 0.2 + off * 0.6)) / r;
                let bowl = select(0.0, d * d - 1.0, d < 1.0);
                let rim = 0.4 * exp(-(d - 1.0) * (d - 1.0) * 9.0);
                h += (bowl + rim) * r;
            }
        }
    }
    return h;
}

// The ground's height for its kind: continents, with craters on airless worlds.
fn relief_height(kind: u32, n: vec3<f32>, seed: u32) -> f32 {
    var h = land_height(n, seed);
    if (kind == 6u) {
        h += craters(n, 7.0, seed + 31u) * 0.12 + craters(n, 23.0, seed + 32u) * 0.04;
    }
    return h;
}

// Sea level for a fraction `sea` of the surface under water (fbm3 is roughly 0.25..0.75).
fn sea_level(sea: f32) -> f32 {
    return mix(0.3, 0.62, sea);
}

// Continent height in 0..1 at object-space unit direction `n`.
fn land_height(n: vec3<f32>, seed: u32) -> f32 {
    let warp = vec3<f32>(fbm3(n * 1.6, 3u, seed + 40u), fbm3(n * 1.6 + 7.0, 3u, seed + 41u), fbm3(n * 1.6 + 13.0, 3u, seed + 42u)) - 0.5;
    let base = fbm3(n * 2.1 + warp * 0.9, 6u, seed);
    let mountains = ridged3(n * 4.5 + warp, 5u, seed + 20u);
    return base + (mountains - 0.4) * 0.22 * smoothstep(0.45, 0.6, base);
}

// `temp` is the mean surface temperature in kelvin: it sets how far the ice reaches.
fn surface(kind: u32, n: vec3<f32>, seed: u32, sea: f32, time: f32, temp: f32) -> Surface {
    var s: Surface;
    s.glow = vec3<f32>(0.0);
    s.lights = vec3<f32>(0.0);
    s.cloud = clouds(kind, n, seed, time);
    let cold = clamp((272.0 - temp) / 70.0, -0.35, 0.7);
    s.wet = 0.0;
    let lat = abs(n.y);
    if (kind == 7u || kind == 8u) {
        // Giants: latitude bands torn by turbulence, a great storm.
        let turb = fbm3(n * vec3<f32>(3.0, 14.0, 3.0) + vec3<f32>(time * 0.002, 0.0, 0.0), 5u, seed) - 0.5;
        let y = n.y + turb * 0.09;
        let bands = sin(y * 26.0 + f32(seed % 7u)) * 0.5 + 0.5;
        let fine = sin(y * 71.0 + turb * 8.0) * 0.5 + 0.5;
        var a = mix(vec3<f32>(0.78, 0.62, 0.44), vec3<f32>(0.95, 0.88, 0.74), bands);
        a = mix(a, vec3<f32>(0.62, 0.36, 0.22), smoothstep(0.75, 1.0, fine) * 0.4);
        if (kind == 8u) {
            a = mix(vec3<f32>(0.32, 0.62, 0.78), vec3<f32>(0.55, 0.82, 0.9), bands * 0.6 + fine * 0.15);
        }
        // Storm: an oval in one hemisphere.
        let sc = normalize(vec3<f32>(0.8, -0.32, 0.5));
        let d = length((n - sc) * vec3<f32>(1.0, 2.2, 1.0));
        let storm = 1.0 - smoothstep(0.05, 0.16, d + turb * 0.05);
        a = mix(a, select(vec3<f32>(0.78, 0.33, 0.2), vec3<f32>(0.9, 0.95, 1.0), kind == 8u), storm * 0.8);
        s.albedo = a;
        return s;
    }
    let h = relief_height(kind, n, seed);
    let level = sea_level(sea);
    let detail = vnoise3(n * 40.0, seed + 9u);
    if (kind == 4u) {
        // Lava: black crust, glowing rivers in the low ground.
        let crack = 1.0 - smoothstep(0.0, 0.025, abs(fbm3(n * 6.0, 4u, seed + 3u) - 0.5));
        s.albedo = mix(vec3<f32>(0.05, 0.04, 0.035), vec3<f32>(0.18, 0.13, 0.1), h);
        let heat = crack * smoothstep(0.62, 0.35, h) + smoothstep(0.42, 0.3, h) * 0.8;
        s.glow = vec3<f32>(1.4, 0.36, 0.06) * heat * heat;
        return s;
    }
    if (kind == 6u) {
        // Barren: grey regolith pocked with craters.
        // Fresh ejecta are brighter; the old plains between them darker.
        let mare = smoothstep(0.42, 0.5, fbm3(n * 1.8, 4u, seed + 5u));
        s.albedo = vec3<f32>(0.42, 0.4, 0.38) * (0.75 + 0.5 * (h - 0.5) + 0.15 * detail) * (1.0 - mare * 0.3);
        return s;
    }
    if (kind == 5u) {
        // Toxic: sulphur seas under a thick yellow-green sky.
        s.albedo = mix(vec3<f32>(0.42, 0.45, 0.12), vec3<f32>(0.75, 0.7, 0.3), h);
        return s;
    }
    if (h < level) {
        // Water: deep blue to shallow teal; ice in arctic seas.
        // Shelves glow turquoise just off the coast, then the water falls away to deep blue.
        let shelf = smoothstep(level, level - 0.035, h);
        let depth = smoothstep(level - 0.02, level - 0.15, h);
        s.albedo = mix(vec3<f32>(0.06, 0.3, 0.34), vec3<f32>(0.02, 0.1, 0.18), shelf);
        s.albedo = mix(s.albedo, vec3<f32>(0.006, 0.03, 0.09), depth);
        s.wet = 1.0;
        if (kind == 3u || lat + detail * 0.06 > 0.9 - cold * 0.5) {
            s.albedo = vec3<f32>(0.75, 0.85, 0.92);
            s.wet = 0.2;
        }
    } else {
        let up = (h - level) / (1.0 - level);
        var land: vec3<f32>;
        if (kind == 2u) {
            let dunes = fbm3(n * vec3<f32>(22.0, 9.0, 22.0), 3u, seed + 6u);
            land = mix(vec3<f32>(0.76, 0.52, 0.3), vec3<f32>(0.9, 0.72, 0.48), dunes * 0.5 + up * 0.5);
        } else if (kind == 3u) {
            land = mix(vec3<f32>(0.82, 0.88, 0.95), vec3<f32>(0.55, 0.6, 0.68), smoothstep(0.3, 0.8, up));
        } else {
            // Terran and ocean worlds. Rain decides the biome: forest where it is wet, steppe,
            // then desert where it is dry; dry belts sit near the tropics. Rock above it all.
            let rain = fbm3(n * 2.3, 4u, seed + 70u) + 0.1 - 0.16 * max(1.0 - abs(lat - 0.3) * 5.0, 0.0);
            let mottle = fbm3(n * 11.0, 3u, seed + 71u);
            let forest = mix(vec3<f32>(0.05, 0.13, 0.04), vec3<f32>(0.1, 0.19, 0.06), mottle);
            let steppe = mix(vec3<f32>(0.25, 0.27, 0.12), vec3<f32>(0.33, 0.3, 0.16), mottle);
            let desert = mix(vec3<f32>(0.55, 0.42, 0.26), vec3<f32>(0.68, 0.55, 0.36), mottle);
            land = mix(desert, steppe, smoothstep(0.34, 0.44, rain));
            land = mix(land, forest, smoothstep(0.46, 0.56, rain));
            // Cold forest gives way to tundra toward the poles.
            land = mix(land, vec3<f32>(0.3, 0.3, 0.24), smoothstep(0.55, 0.75, lat + cold * 0.5));
            land = mix(land, vec3<f32>(0.33, 0.3, 0.27), smoothstep(0.35, 0.65, up));
            // A trace of sand right at the water's edge.
            land = mix(vec3<f32>(0.5, 0.46, 0.34), land, smoothstep(0.0, 0.004, up));
        }
        // Snow on high ground and toward the poles.
        let snow = smoothstep(0.62, 0.78, up + lat * 0.55 + detail * 0.08 + cold);
        s.albedo = mix(land * (0.85 + 0.3 * detail), vec3<f32>(0.92, 0.95, 1.0), snow);
        if (kind == 0u) {
            // Cities: clustered on low, temperate ground near the coasts.
            let region = smoothstep(0.5, 0.68, fbm3(n * 7.0, 3u, seed + 12u));
            let towns = smoothstep(0.55, 0.9, vnoise3(n * 90.0, seed + 11u));
            let lowland = 1.0 - smoothstep(0.05, 0.3, up);
            s.lights = vec3<f32>(1.0, 0.62, 0.3) * 0.08 * region * towns * lowland * (1.0 - snow);
        }
    }
    return s;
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
// A planet seen from space. The view's numbers rows 5 and 6 hold its star. The air between
// the eye and the ground is added by its shell (atmo.wgsl).
// params: 0 centre (eye-relative) and radius, 1 inverse spin (quaternion),
// 2 kind (plus 16 with rings), seed, sea fraction, atmosphere, 3 sky colour and temperature.

// How strongly the land's relief bends the light, per unit of height slope.
const RELIEF: f32 = 0.05;

// Microfacet highlight of the sea (GGX), for roughness `a`.
fn sea_glint(n: vec3<f32>, l: vec3<f32>, v: vec3<f32>, a: f32) -> f32 {
    let h = normalize(l + v);
    let ndh = max(dot(n, h), 0.0);
    let a2 = a * a;
    let k = ndh * ndh * (a2 - 1.0) + 1.0;
    let d = a2 / (3.14159 * k * k);
    let f = 0.02 + 0.98 * pow(1.0 - max(dot(v, h), 0.0), 5.0);
    return d * f / max(4.0 * max(dot(n, v), 0.05), 1e-3);
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let q = fowlr_mesh.params[1];
    let k = fowlr_mesh.params[2];
    let sky = fowlr_mesh.params[3].rgb;
    let temp = fowlr_mesh.params[3].w;
    // The kind, plus 16 when the planet has rings.
    let kind = u32(k.x) & 15u;
    let ringed = u32(k.x) >= 16u;
    let seed = u32(k.y);
    let strength = k.w;
    let time = cam_time();
    let centre = p0.xyz;
    let radius = p0.w;

    // World directions about the planet's centre, and the same in the planet's own frame.
    let wn = normalize(in.world_position - centre);
    let l = normalize(fowlr_view.numbers[5].xyz - centre);
    let v = normalize(-in.world_position);
    let on = qrot(q, wn);
    let lo = qrot(q, l);
    let vo = qrot(q, v);
    // The eye adapts to the star it is near: its colour, at a steady brightness.
    let sunlight = fowlr_view.numbers[6].rgb * PLANET_LIGHT;

    let s = surface(kind, on, seed, k.z, time, temp);
    let giant = kind == 7u || kind == 8u;

    // Relief: bend the normal down the slope of the land.
    var nrm = on;
    if (!giant && s.wet < 0.5) {
        let eps = 0.0012;
        let t1 = normalize(cross(on, vec3<f32>(0.0, 1.0, 0.001)));
        let t2 = cross(on, t1);
        let h0 = relief_height(kind, on, seed);
        let h1 = relief_height(kind, normalize(on + t1 * eps), seed);
        let h2 = relief_height(kind, normalize(on + t2 * eps), seed);
        let slope = (t1 * (h1 - h0) + t2 * (h2 - h0)) / eps;
        nrm = normalize(on - slope * RELIEF);
    }

    let air = air_for(sky, strength, kind);
    // Starlight reaching the ground, reddened through the air near the terminator.
    let to_star = exp(-air_extinction(air, air_depth_to_star(wn * 1.0005, l)));
    let ndl_sphere = dot(on, lo);
    let day = smoothstep(-0.04, 0.06, ndl_sphere);
    let diffuse = max(dot(nrm, lo), 0.0) * day;
    // Light from the sky dome on the day side, and faint starlight on the night side.
    let sky_light = air.beta_r * ATMO_H_R * sunlight * 0.5 * smoothstep(-0.3, 0.25, ndl_sphere);
    let night_light = vec3<f32>(0.004, 0.005, 0.008);

    // Cloud shadows, cast a little way from the clouds, away from the star.
    var shade = 1.0;
    if (s.cloud > 0.0 || kind == 0u || kind == 1u || kind == 3u || kind == 5u) {
        shade = 1.0 - 0.65 * clouds(kind, normalize(on + lo * 0.015), seed, time);
    }

    if (ringed) {
        shade *= ring_shadow(on, lo, seed);
    }
    var color = s.albedo * (sunlight * to_star * diffuse * shade + sky_light + night_light);
    // The sea: a broad glint, sharper where the water is calm.
    if (s.wet > 0.0) {
        let spec = sea_glint(on, lo, vo, mix(0.22, 0.09, s.wet)) * max(ndl_sphere, 0.0);
        color += sunlight * to_star * spec * s.wet * shade * 0.6;
    }
    // Clouds over everything, lit from above with light that wraps past the terminator.
    let cloud_lit = sunlight * to_star * clamp((ndl_sphere + 0.12) / 1.12, 0.0, 1.0);
    color = mix(color, vec3<f32>(0.92, 0.94, 0.97) * (cloud_lit + sky_light + night_light), s.cloud);

    // What glows by itself: lava always, cities only once the sun has set.
    color += s.glow;
    color += s.lights * (1.0 - smoothstep(-0.12, 0.04, ndl_sphere)) * (1.0 - s.cloud * 0.85);

    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
