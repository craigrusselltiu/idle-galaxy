// What a world looks like from space, by kind. Stylised: a few octaves of noise, terraced
// colour ramps and clean coasts. `n` is a direction in the world's own frame.
#include "noise"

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
