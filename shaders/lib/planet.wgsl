// Planet surfaces, shared by the orbital view and the terrain. Kinds follow PlanetKind:
// 0 terran, 1 ocean, 2 desert, 3 arctic, 4 lava, 5 toxic, 6 barren, 7 gas giant, 8 ice giant.
#include "noise"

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
