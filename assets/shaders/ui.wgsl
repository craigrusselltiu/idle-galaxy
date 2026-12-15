// Generated from shaders/ui.wgsl by src/shaderpp.rs. Edit the source, not this file.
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
// Interface shapes on quads, drawn with signed distances so edges stay crisp at any size.
// params: 0 size (w, h, interface units), corner cut, shape; 1 fill rgba; 2 edge rgba;
// 3 edge width, softness, progress or angle, icon number.
// Shapes: 0 plate (a rectangle with two opposite corners cut), 1 ring or arc, 2 glow dot,
// 3 bar, 4 icon, 5 diamond, 6 arrowhead.

struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;

fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    return length(pa - ba * clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0));
}

fn circle(p: vec2<f32>, c: vec2<f32>, r: f32) -> f32 {
    return abs(length(p - c) - r);
}

// Distance to an icon's strokes. `p` runs from -1 to 1 with y up.
fn icon(i: u32, p: vec2<f32>) -> f32 {
    var d = 9.0;
    let q = vec2<f32>(abs(p.x), p.y);
    switch i {
        case 0u: {
            // Ore: a cut stone.
            d = min(seg(q, vec2<f32>(0.0, -0.68), vec2<f32>(0.66, 0.12)), seg(q, vec2<f32>(0.66, 0.12), vec2<f32>(0.34, 0.58)));
            d = min(d, seg(q, vec2<f32>(0.34, 0.58), vec2<f32>(0.0, 0.58)));
            d = min(d, seg(q, vec2<f32>(0.66, 0.12), vec2<f32>(0.0, 0.12)));
            d = min(d, seg(q, vec2<f32>(0.0, -0.68), vec2<f32>(0.26, 0.12)));
        }
        case 1u: {
            // Biomass: a leaf.
            d = min(seg(p, vec2<f32>(-0.62, -0.62), vec2<f32>(0.3, 0.3)), seg(p, vec2<f32>(-0.4, -0.4), vec2<f32>(-0.5, 0.2)));
            d = min(d, seg(p, vec2<f32>(-0.5, 0.2), vec2<f32>(-0.05, 0.62)));
            d = min(d, seg(p, vec2<f32>(-0.05, 0.62), vec2<f32>(0.64, 0.66)));
            d = min(d, seg(p, vec2<f32>(0.64, 0.66), vec2<f32>(0.6, -0.02)));
            d = min(d, seg(p, vec2<f32>(0.6, -0.02), vec2<f32>(0.18, -0.48)));
            d = min(d, seg(p, vec2<f32>(0.18, -0.48), vec2<f32>(-0.4, -0.4)));
        }
        case 2u: {
            // Helium-3: three bubbles.
            d = min(circle(p, vec2<f32>(-0.22, -0.24), 0.4), circle(p, vec2<f32>(0.42, 0.2), 0.24));
            d = min(d, circle(p, vec2<f32>(-0.08, 0.55), 0.13));
        }
        case 3u: {
            // Energy: a bolt.
            d = min(seg(p, vec2<f32>(0.28, 0.7), vec2<f32>(-0.34, -0.04)), seg(p, vec2<f32>(-0.34, -0.04), vec2<f32>(0.34, 0.04)));
            d = min(d, seg(p, vec2<f32>(0.34, 0.04), vec2<f32>(-0.28, -0.7)));
        }
        case 4u: {
            // Troops: two chevrons.
            d = min(seg(q, vec2<f32>(0.0, 0.6), vec2<f32>(0.55, 0.12)), seg(q, vec2<f32>(0.0, 0.05), vec2<f32>(0.55, -0.43)));
        }
        case 5u: {
            // Ships: an arrowhead.
            d = min(seg(q, vec2<f32>(0.0, 0.7), vec2<f32>(0.52, -0.58)), seg(q, vec2<f32>(0.52, -0.58), vec2<f32>(0.0, -0.26)));
        }
        case 6u: {
            // Defense: a shield.
            d = min(seg(q, vec2<f32>(0.0, 0.6), vec2<f32>(0.52, 0.6)), seg(q, vec2<f32>(0.52, 0.6), vec2<f32>(0.52, -0.02)));
            d = min(d, seg(q, vec2<f32>(0.52, -0.02), vec2<f32>(0.0, -0.7)));
        }
        case 7u: {
            // Attack: a reticle.
            d = circle(p, vec2<f32>(0.0), 0.48);
            let r = vec2<f32>(max(abs(p.x), abs(p.y)), min(abs(p.x), abs(p.y)));
            d = min(d, seg(r, vec2<f32>(0.3, 0.0), vec2<f32>(0.78, 0.0)));
        }
        case 8u: {
            // Home.
            d = min(seg(q, vec2<f32>(0.0, 0.66), vec2<f32>(0.66, 0.04)), seg(q, vec2<f32>(0.44, 0.1), vec2<f32>(0.44, -0.6)));
            d = min(d, seg(q, vec2<f32>(0.44, -0.6), vec2<f32>(0.0, -0.6)));
        }
        case 9u: {
            // Colonize: a flag.
            d = min(seg(p, vec2<f32>(-0.4, -0.7), vec2<f32>(-0.4, 0.68)), seg(p, vec2<f32>(-0.4, 0.66), vec2<f32>(0.54, 0.38)));
            d = min(d, seg(p, vec2<f32>(0.54, 0.38), vec2<f32>(-0.4, 0.08)));
        }
        case 10u: {
            // Time: a clock.
            d = min(circle(p, vec2<f32>(0.0), 0.6), seg(p, vec2<f32>(0.0), vec2<f32>(0.0, 0.36)));
            d = min(d, seg(p, vec2<f32>(0.0), vec2<f32>(0.26, -0.14)));
        }
        case 11u: {
            // Warning.
            d = min(seg(q, vec2<f32>(0.0, 0.66), vec2<f32>(0.68, -0.52)), seg(q, vec2<f32>(0.68, -0.52), vec2<f32>(0.0, -0.52)));
            d = min(d, seg(p, vec2<f32>(0.0, 0.26), vec2<f32>(0.0, -0.08)));
            d = min(d, length(p - vec2<f32>(0.0, -0.3)) - 0.02);
        }
        case 12u, 13u: {
            // Sound on, sound off.
            d = min(seg(p, vec2<f32>(-0.66, 0.2), vec2<f32>(-0.36, 0.2)), seg(p, vec2<f32>(-0.36, 0.2), vec2<f32>(-0.02, 0.52)));
            d = min(d, seg(p, vec2<f32>(-0.02, 0.52), vec2<f32>(-0.02, -0.52)));
            d = min(d, seg(p, vec2<f32>(-0.02, -0.52), vec2<f32>(-0.36, -0.2)));
            d = min(d, seg(p, vec2<f32>(-0.36, -0.2), vec2<f32>(-0.66, -0.2)));
            d = min(d, seg(p, vec2<f32>(-0.66, -0.2), vec2<f32>(-0.66, 0.2)));
            if (i == 12u) {
                d = min(d, seg(vec2<f32>(p.x, abs(p.y)), vec2<f32>(0.3, 0.3), vec2<f32>(0.44, 0.0)));
                d = min(d, seg(vec2<f32>(p.x, abs(p.y)), vec2<f32>(0.56, 0.5), vec2<f32>(0.74, 0.0)));
            } else {
                d = min(d, seg(vec2<f32>(p.x, abs(p.y)), vec2<f32>(0.28, 0.26), vec2<f32>(0.72, -0.26)));
            }
        }
        case 14u: {
            // Full screen: four corners.
            let r = abs(p);
            d = min(seg(r, vec2<f32>(0.62, 0.62), vec2<f32>(0.62, 0.24)), seg(r, vec2<f32>(0.62, 0.62), vec2<f32>(0.24, 0.62)));
        }
        case 15u: {
            // Plus.
            let r = vec2<f32>(max(abs(p.x), abs(p.y)), min(abs(p.x), abs(p.y)));
            d = seg(r, vec2<f32>(0.0), vec2<f32>(0.56, 0.0));
        }
        case 16u: {
            // Minus.
            d = seg(p, vec2<f32>(-0.56, 0.0), vec2<f32>(0.56, 0.0));
        }
        case 17u: {
            // Close.
            d = seg(abs(p), vec2<f32>(0.0), vec2<f32>(0.5, 0.5));
        }
        case 18u: {
            // Capital: a star.
            let a = atan2(p.x, p.y);
            let s = 6.2831853 / 5.0;
            let b = abs(fract(a / s + 0.5) - 0.5) * s;
            let r = length(p);
            let c = vec2<f32>(r * cos(b), r * sin(b));
            d = seg(c, vec2<f32>(0.7, 0.0), vec2<f32>(0.29 * cos(s * 0.5), 0.29 * sin(s * 0.5)));
        }
        case 19u: {
            // Onward: a chevron.
            d = seg(vec2<f32>(p.x, abs(p.y)), vec2<f32>(0.3, 0.0), vec2<f32>(-0.24, 0.54));
        }
        case 20u: {
            // Loot: a crate.
            d = min(seg(q, vec2<f32>(0.0, 0.5), vec2<f32>(0.6, 0.5)), seg(q, vec2<f32>(0.6, 0.5), vec2<f32>(0.6, -0.56)));
            d = min(d, seg(q, vec2<f32>(0.6, -0.56), vec2<f32>(0.0, -0.56)));
            d = min(d, seg(q, vec2<f32>(0.0, 0.1), vec2<f32>(0.6, 0.1)));
            d = min(d, seg(p, vec2<f32>(0.0, 0.1), vec2<f32>(0.0, -0.2)));
        }
        case 21u: {
            // Build: a hammer.
            d = min(seg(p, vec2<f32>(-0.56, -0.6), vec2<f32>(0.2, 0.16)), seg(p, vec2<f32>(-0.14, 0.5), vec2<f32>(0.54, -0.18)));
            d = min(d, seg(p, vec2<f32>(-0.14, 0.5), vec2<f32>(0.1, 0.66)));
        }
        case 22u: {
            // Map: a cluster of stars joined up.
            d = min(seg(p, vec2<f32>(-0.5, -0.3), vec2<f32>(0.0, 0.42)), seg(p, vec2<f32>(0.0, 0.42), vec2<f32>(0.52, -0.1)));
            d = min(d, length(p - vec2<f32>(-0.5, -0.3)) - 0.1);
            d = min(d, length(p - vec2<f32>(0.0, 0.42)) - 0.1);
            d = min(d, length(p - vec2<f32>(0.52, -0.1)) - 0.1);
        }
        case 23u: {
            // Recall: a turned-back arrow.
            d = min(seg(p, vec2<f32>(0.5, -0.4), vec2<f32>(0.5, 0.2)), seg(p, vec2<f32>(0.5, 0.2), vec2<f32>(-0.5, 0.2)));
            d = min(d, seg(vec2<f32>(p.x, abs(p.y - 0.2)), vec2<f32>(-0.5, 0.0), vec2<f32>(-0.2, 0.3)));
        }
        case 24u: {
            // Hostile: a skull.
            d = min(circle(p, vec2<f32>(0.0, 0.12), 0.56) + step(p.y, -0.2) * 9.0, seg(q, vec2<f32>(0.46, -0.2), vec2<f32>(0.3, -0.62)));
            d = min(d, seg(q, vec2<f32>(0.3, -0.62), vec2<f32>(0.0, -0.62)));
            d = min(d, seg(q, vec2<f32>(0.1, -0.62), vec2<f32>(0.1, -0.44)));
            d = min(d, length(q - vec2<f32>(0.23, 0.12)) - 0.13);
            d = min(d, seg(p, vec2<f32>(0.0, -0.1), vec2<f32>(0.0, -0.2)));
        }
        case 25u: {
            // Trade: goods going one way and coming back the other.
            d = min(seg(p, vec2<f32>(-0.56, 0.26), vec2<f32>(0.56, 0.26)), seg(vec2<f32>(p.x, abs(p.y - 0.26)), vec2<f32>(0.56, 0.0), vec2<f32>(0.3, 0.24)));
            d = min(d, seg(p, vec2<f32>(-0.56, -0.26), vec2<f32>(0.56, -0.26)));
            d = min(d, seg(vec2<f32>(p.x, abs(p.y + 0.26)), vec2<f32>(-0.56, 0.0), vec2<f32>(-0.3, 0.24)));
        }
        case 26u: {
            // Here: a pointer.
            d = min(seg(q, vec2<f32>(0.0, -0.6), vec2<f32>(0.42, 0.0)), seg(p, vec2<f32>(0.0, -0.6), vec2<f32>(0.0, 0.62)));
        }
        default: {
            d = circle(p, vec2<f32>(0.0), 0.5);
        }
    }
    return d;
}

// A rectangle with its top-right and bottom-left corners cut off by `c`.
fn plate(p: vec2<f32>, half: vec2<f32>, c: f32) -> f32 {
    let q = abs(p) - half;
    let box = max(q.x, q.y);
    let tr = ((p.x - half.x) + (-p.y - half.y) + c) * 0.70710678;
    let bl = ((-p.x - half.x) + (p.y - half.y) + c) * 0.70710678;
    return max(box, max(tr, bl));
}

fn material(in: MaterialInput) -> vec4<f32> {
    let size = params.rows[0].xy;
    let cut = params.rows[0].z;
    let shape = u32(params.rows[0].w);
    let fill = params.rows[1];
    let edge = params.rows[2];
    let ew = params.rows[3].x;
    let soft = max(params.rows[3].y, 0.5);
    let amount = params.rows[3].z;
    let p = (in.uv - 0.5) * size;
    let half = min(size.x, size.y) * 0.5;
    if (shape == 1u) {
        // A ring, or the first `amount` of one clockwise from the top.
        let d = abs(length(p) - (half - ew * 0.5 - 1.0)) - ew * 0.5;
        let turn = fract(atan2(p.x, -p.y) / 6.2831853 + 1.0);
        let a = (1.0 - smoothstep(-soft, soft, d)) * step(turn, amount);
        let inner = (1.0 - smoothstep(-soft, soft, length(p) - (half - ew - 1.0))) * fill.a;
        let alpha = max(edge.a * a, inner);
        return vec4<f32>(mix(fill.rgb, edge.rgb, a * edge.a / max(alpha, 1e-4)), alpha);
    }
    if (shape == 2u) {
        let r = length(p) / half;
        let a = exp(-r * r * 4.0) + (1.0 - smoothstep(0.18, 0.28, r));
        return vec4<f32>(fill.rgb, clamp(a, 0.0, 1.0) * fill.a * (1.0 - smoothstep(0.85, 1.0, r)));
    }
    if (shape == 3u) {
        // A bar: a track filled from the left, its leading edge lit.
        let filled = 1.0 - smoothstep(amount - 0.5 / size.x, amount + 0.5 / size.x, in.uv.x);
        let lead = (1.0 - smoothstep(0.0, 3.0 / size.x, abs(in.uv.x - amount))) * step(0.004, amount) * step(amount, 0.996);
        let c = mix(fill, edge, filled);
        return vec4<f32>(c.rgb + vec3<f32>(lead * 0.5), c.a);
    }
    if (shape == 4u) {
        let d = icon(u32(params.rows[3].w), vec2<f32>(p.x, -p.y) / half) * half;
        let w = max(half * 0.085, 0.8);
        return vec4<f32>(fill.rgb, fill.a * (1.0 - smoothstep(w - soft, w + soft, d)));
    }
    if (shape == 5u) {
        // A diamond with a rim.
        let d = (abs(p.x) + abs(p.y)) - (half - 1.0);
        let inside = 1.0 - smoothstep(-soft, soft, d);
        let rim = (1.0 - smoothstep(-soft, soft, abs(d + ew * 0.7) - ew * 0.7)) * edge.a;
        let alpha = max(fill.a * inside, rim);
        return vec4<f32>(mix(fill.rgb, edge.rgb, rim / max(alpha, 1e-4)), alpha);
    }
    if (shape == 6u) {
        // An arrowhead pointing along `amount` radians (0 is right, turning clockwise).
        let c = cos(amount);
        let s = sin(amount);
        let r = vec2<f32>(c * p.x + s * p.y, -s * p.x + c * p.y) / half;
        let d = max(abs(r.y) - (0.7 - r.x) * 0.55, -r.x - 0.6 + abs(r.y) * 0.6) * half;
        return vec4<f32>(fill.rgb, fill.a * (1.0 - smoothstep(-soft, soft, d)));
    }
    let d = plate(p, size * 0.5, cut);
    let inside = 1.0 - smoothstep(-soft, soft, d);
    let rim = (1.0 - smoothstep(-soft * 0.5, soft * 0.5, abs(d + ew * 0.5) - ew * 0.5)) * edge.a * step(0.01, ew);
    let alpha = max(fill.a * inside, rim);
    return vec4<f32>(mix(fill.rgb, edge.rgb, rim / max(alpha, 1e-4)), alpha);
}
