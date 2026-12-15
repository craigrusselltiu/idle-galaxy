// What a world looks like from space, by kind: a painted toy. Each is a few flat colours laid
// in bands with clean edges (sea, shallows, sand, grass, hills, snow), under round white
// clouds. Nothing is grained or speckled. `n` is a direction in the world's own frame.
#include "noise"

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
