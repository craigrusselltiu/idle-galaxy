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
