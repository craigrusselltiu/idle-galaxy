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

fn surface(kind: u32, n: vec3<f32>, seed: u32, sea: f32, time: f32) -> Surface {
    var s: Surface;
    s.glow = vec3<f32>(0.0);
    s.wet = 0.0;
    s.cloud = 0.0;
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
    let h = land_height(n, seed);
    let level = sea_level(sea);
    let detail = vnoise3(n * 40.0, seed + 9u);
    if (kind == 4u) {
        // Lava: black crust, glowing rivers in the low ground.
        let crack = 1.0 - smoothstep(0.0, 0.05, abs(fbm3(n * 6.0, 4u, seed + 3u) - 0.5));
        s.albedo = mix(vec3<f32>(0.05, 0.04, 0.035), vec3<f32>(0.18, 0.13, 0.1), h);
        let heat = crack * smoothstep(0.62, 0.35, h) + smoothstep(0.42, 0.3, h) * 0.8;
        s.glow = vec3<f32>(3.2, 0.9, 0.18) * heat;
        return s;
    }
    if (kind == 6u) {
        // Barren: grey regolith pocked with craters.
        let c = vnoise3(n * 9.0, seed + 5u);
        let crater = smoothstep(0.75, 0.8, c) - smoothstep(0.8, 0.9, c) * 0.6;
        s.albedo = vec3<f32>(0.42, 0.4, 0.38) * (0.7 + 0.5 * h + 0.15 * detail) * (1.0 - crater * 0.35);
        return s;
    }
    if (kind == 5u) {
        // Toxic: sulphur seas under a thick yellow-green sky.
        s.albedo = mix(vec3<f32>(0.42, 0.45, 0.12), vec3<f32>(0.75, 0.7, 0.3), h);
        s.cloud = smoothstep(0.35, 0.75, fbm3(n * 2.5 + vec3<f32>(time * 0.003, 0.0, 0.0), 5u, seed + 60u));
        return s;
    }
    if (h < level) {
        // Water: deep blue to shallow teal; ice in arctic seas.
        let depth = smoothstep(level, level - 0.12, h);
        s.albedo = mix(vec3<f32>(0.03, 0.17, 0.24), vec3<f32>(0.01, 0.045, 0.12), depth);
        s.wet = 1.0;
        if (kind == 3u || lat > 0.86) {
            s.albedo = vec3<f32>(0.75, 0.85, 0.92);
            s.wet = 0.2;
        }
    } else {
        let up = (h - level) / (1.0 - level);
        var land: vec3<f32>;
        if (kind == 2u) {
            let dunes = sin(dot(n, vec3<f32>(40.0, 13.0, 27.0)) + detail * 4.0) * 0.5 + 0.5;
            land = mix(vec3<f32>(0.76, 0.52, 0.3), vec3<f32>(0.9, 0.72, 0.48), dunes * 0.5 + up * 0.5);
        } else if (kind == 3u) {
            land = mix(vec3<f32>(0.82, 0.88, 0.95), vec3<f32>(0.55, 0.6, 0.68), smoothstep(0.3, 0.8, up));
        } else {
            // Terran and ocean worlds: beaches, forest, dry uplands, rock, snow.
            let wetland = fbm3(n * 5.0, 3u, seed + 70u);
            let green = mix(vec3<f32>(0.09, 0.2, 0.05), vec3<f32>(0.2, 0.26, 0.09), wetland);
            let dry = vec3<f32>(0.46, 0.38, 0.24);
            land = mix(vec3<f32>(0.62, 0.56, 0.4), green, smoothstep(0.0, 0.03, up));
            land = mix(land, dry, smoothstep(0.25, 0.5, up) * (0.4 + 0.6 * (1.0 - wetland)) * (1.0 - lat));
            land = mix(land, vec3<f32>(0.4, 0.38, 0.36), smoothstep(0.45, 0.7, up));
        }
        // Snow on high ground and toward the poles.
        let snow = smoothstep(0.62, 0.78, up + lat * 0.55 + detail * 0.08);
        s.albedo = mix(land * (0.85 + 0.3 * detail), vec3<f32>(0.92, 0.95, 1.0), snow);
    }
    if (kind == 0u || kind == 1u || kind == 3u) {
        let swirl = vec3<f32>(time * 0.004, 0.0, time * 0.0015);
        let w = fbm3(n * 3.0 + swirl, 3u, seed + 80u) - 0.5;
        s.cloud = smoothstep(0.52, 0.72, fbm3(n * 4.2 + w * 1.5 + swirl, 6u, seed + 81u));
    }
    return s;
}
// A planet seen from space. The view's numbers rows 5 and 6 hold its star.
// params: 0 centre (eye-relative) and radius, 1 inverse spin (quaternion),
// 2 kind, seed, sea fraction, atmosphere, 3 sky colour and temperature.

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let q = fowlr_mesh.params[1];
    let k = fowlr_mesh.params[2];
    let sky = fowlr_mesh.params[3].rgb;
    let kind = u32(k.x);
    let seed = u32(k.y);
    let atmo = k.w;
    let time = cam_time();

    let wn = normalize(in.world_position - p0.xyz);
    let on = qrot(q, wn);
    let sun_pos = fowlr_view.numbers[5].xyz;
    let sun_col = fowlr_view.numbers[6].rgb;
    let sun_pow = fowlr_view.numbers[6].w;
    let l = normalize(sun_pos - in.world_position);
    let v = normalize(-in.world_position);
    let ndl = dot(wn, l);
    let ndv = max(dot(wn, v), 0.0);

    let s = surface(kind, on, seed, k.z, time);
    // Soft terminator: an atmosphere carries light a little past the line.
    let wrap = atmo * 0.12;
    let lit = clamp((ndl + wrap) / (1.0 + wrap), 0.0, 1.0);
    let sunlight = sun_col * sun_pow * 1.7;

    var albedo = s.albedo;
    // Cloud shadows darken the ground a touch west of the clouds.
    albedo = mix(albedo, vec3<f32>(0.95), s.cloud * 0.92);
    // Faint starlight keeps the night side from being a hole.
    var color = albedo * (sunlight * lit + vec3<f32>(0.004, 0.005, 0.008));

    // Sun glint on water, through the clouds' gaps.
    let h = normalize(l + v);
    let glint = pow(max(dot(wn, h), 0.0), 160.0) * s.wet * (1.0 - s.cloud) * step(0.0, ndl);
    let fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
    color += sunlight * glint * (1.5 + fresnel * 4.0);

    // Atmosphere: blue haze toward the limb on the day side.
    let haze = pow(1.0 - ndv, 2.5) * atmo;
    color = mix(color, sky * sunlight * 0.9, haze * smoothstep(-0.25, 0.35, ndl) * 0.85);

    // Night side: what glows on its own.
    color += s.glow * (1.0 - lit * 0.7);
    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
