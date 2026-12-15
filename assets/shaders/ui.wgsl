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
// params: 0 size of the quad (w, h, interface units), corner radius, shape; 1 fill rgba;
// 2 edge rgba; 3 edge width, the margin the quad leaves round the shape for its shadow,
// progress or angle or style, icon number.
// Shapes: 0 plate (a rounded panel, lit from above, with a shadow under it and, when its
// style is 1, a line of stitching inside its edge), 1 ring or arc, 2 glow dot, 3 bar,
// 4 icon (a solid picture in shades of one colour), 5 marker (a round stud), 6 arrowhead, 7 button (a rounded key standing on a lip
// it sinks onto as its style goes from 0 to 1), 8 sparkle.

struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;

fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    return length(pa - ba * clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0));
}

// Solid shapes, as signed distances: negative inside.
// A stroke from a to b with round ends, r either side.
fn cap(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    return seg(p, a, b) - r;
}

fn disc(p: vec2<f32>, c: vec2<f32>, r: f32) -> f32 {
    return length(p - c) - r;
}

// How far p is to the right of the line from a to b.
fn side(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let e = normalize(b - a);
    return dot(p - a, vec2<f32>(e.y, -e.x));
}

fn tri(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, c: vec2<f32>) -> f32 {
    let e0 = b - a;
    let e1 = c - b;
    let e2 = a - c;
    let v0 = p - a;
    let v1 = p - b;
    let v2 = p - c;
    let q0 = v0 - e0 * clamp(dot(v0, e0) / dot(e0, e0), 0.0, 1.0);
    let q1 = v1 - e1 * clamp(dot(v1, e1) / dot(e1, e1), 0.0, 1.0);
    let q2 = v2 - e2 * clamp(dot(v2, e2) / dot(e2, e2), 0.0, 1.0);
    let s = sign(e0.x * e2.y - e0.y * e2.x);
    let d = min(min(vec2<f32>(dot(q0, q0), s * (v0.x * e0.y - v0.y * e0.x)), vec2<f32>(dot(q1, q1), s * (v1.x * e1.y - v1.y * e1.x))), vec2<f32>(dot(q2, q2), s * (v2.x * e2.y - v2.y * e2.x)));
    return -sqrt(d.x) * sign(d.y);
}

// One shade inside a line and another outside it.
fn shade(inside: f32, outside: f32, d: f32) -> f32 {
    return mix(inside, outside, smoothstep(-0.05, 0.05, d));
}

// An icon: a solid, rounded little picture. x is the distance to its edge (negative inside)
// and y how light it is there, so each has two or three shades of its one colour. `p` runs
// from -1 to 1 with y up.
fn icon(i: u32, p: vec2<f32>) -> vec2<f32> {
    var d = 9.0;
    var t = 1.0;
    let q = vec2<f32>(abs(p.x), p.y);
    // Along and across the rising diagonal.
    let u = (p.x + p.y) * 0.7071;
    let v = (p.x - p.y) * 0.7071;
    switch i {
        case 0u: {
            // Ore: a cut gem, its crown pale and its outer facets dark.
            d = max(max(side(q, vec2<f32>(0.0, -0.74), vec2<f32>(0.74, 0.14)), side(q, vec2<f32>(0.74, 0.14), vec2<f32>(0.4, 0.56))), p.y - 0.56) - 0.05;
            t = shade(1.22, shade(1.0, 0.74, q.x - 0.34 * (p.y + 0.74)), 0.14 - p.y);
        }
        case 1u: {
            // Food: a leaf on its stem, with a midrib.
            d = max(length(vec2<f32>(u - 0.06, v - 0.5)), length(vec2<f32>(u - 0.06, v + 0.5))) - 0.92;
            d = min(d, cap(p, vec2<f32>(-0.46, -0.46), vec2<f32>(-0.74, -0.74), 0.07));
            t = shade(0.7, shade(1.12, 0.92, v), abs(v) - 0.05);
        }
        case 2u: {
            // Three bubbles.
            d = min(min(disc(p, vec2<f32>(-0.2, -0.22), 0.46), disc(p, vec2<f32>(0.44, 0.26), 0.28)), disc(p, vec2<f32>(-0.1, 0.6), 0.16));
        }
        case 3u: {
            // Energy: a bolt.
            d = min(tri(p, vec2<f32>(0.3, 0.8), vec2<f32>(-0.44, -0.12), vec2<f32>(0.14, 0.03)), tri(p, vec2<f32>(-0.3, -0.8), vec2<f32>(0.44, 0.12), vec2<f32>(-0.14, -0.03))) - 0.06;
            t = shade(1.15, 0.92, -p.y);
        }
        case 4u: {
            // Troops: a little soldier, head and shoulders.
            d = min(disc(p, vec2<f32>(0.0, 0.42), 0.27), max(disc(p, vec2<f32>(0.0, -0.7), 0.62), -0.7 - p.y));
            t = shade(1.14, 0.94, 0.1 - p.y);
        }
        case 5u: {
            // Ships: a rocket with fins, a porthole and a flame.
            let body = max(max(length(p - vec2<f32>(0.44, 0.08)), length(p - vec2<f32>(-0.44, 0.08))) - 0.8, -0.42 - p.y);
            let fins = tri(q, vec2<f32>(0.22, -0.02), vec2<f32>(0.66, -0.66), vec2<f32>(0.22, -0.5)) - 0.03;
            let flame = disc(p, vec2<f32>(0.0, -0.68), 0.15);
            d = min(min(body, fins), flame);
            t = shade(1.3, shade(1.0, 0.76, body), flame);
            t = shade(0.4, t, disc(p, vec2<f32>(0.0, 0.2), 0.15));
        }
        case 6u: {
            // Defence: a shield in two halves.
            d = max(max(side(q, vec2<f32>(0.0, -0.78), vec2<f32>(0.6, -0.1)), q.x - 0.6), p.y - 0.64) - 0.07;
            t = shade(1.14, 0.82, p.x);
        }
        case 7u: {
            // Attack: a sword, point up.
            let blade = max(max(abs(v) - 0.13, -0.28 - u), (u - 0.98) + abs(v) * 1.2);
            let hilt = min(min(cap(vec2<f32>(u, v), vec2<f32>(-0.3, -0.36), vec2<f32>(-0.3, 0.36), 0.085), cap(vec2<f32>(u, v), vec2<f32>(-0.36, 0.0), vec2<f32>(-0.74, 0.0), 0.075)), disc(vec2<f32>(u, v), vec2<f32>(-0.82, 0.0), 0.13));
            d = min(blade, hilt);
            t = shade(shade(1.2, 0.9, v), 0.68, blade);
        }
        case 8u: {
            // Home: a house with a chimney and a door.
            let roof = tri(p, vec2<f32>(0.0, 0.8), vec2<f32>(0.84, 0.06), vec2<f32>(-0.84, 0.06)) - 0.04;
            d = min(min(roof, round_box(p - vec2<f32>(0.0, -0.34), vec2<f32>(0.5, 0.4), 0.06)), round_box(p - vec2<f32>(0.46, 0.5), vec2<f32>(0.1, 0.22), 0.03));
            t = shade(0.4, shade(1.16, 0.88, roof), round_box(p - vec2<f32>(0.0, -0.5), vec2<f32>(0.15, 0.24), 0.05));
        }
        case 9u: {
            // Colonize: a flag on its pole.
            let cloth = tri(p, vec2<f32>(-0.44, 0.74), vec2<f32>(0.7, 0.38), vec2<f32>(-0.44, 0.02)) - 0.03;
            d = min(cloth, cap(p, vec2<f32>(-0.48, -0.76), vec2<f32>(-0.48, 0.72), 0.075));
            t = shade(1.0, 0.7, cloth);
        }
        case 10u: {
            // Time: a clock.
            d = disc(p, vec2<f32>(0.0), 0.74);
            t = shade(0.3, shade(1.16, 0.68, length(p) - 0.56), min(cap(p, vec2<f32>(0.0), vec2<f32>(0.0, 0.4), 0.075), cap(p, vec2<f32>(0.0), vec2<f32>(0.28, -0.14), 0.075)));
        }
        case 11u: {
            // Warning.
            d = tri(p, vec2<f32>(0.0, 0.7), vec2<f32>(0.74, -0.56), vec2<f32>(-0.74, -0.56)) - 0.1;
            t = shade(0.25, 1.0, min(cap(p, vec2<f32>(0.0, 0.26), vec2<f32>(0.0, -0.12), 0.085), disc(p, vec2<f32>(0.0, -0.38), 0.095)));
        }
        case 12u, 13u: {
            // Sound on, sound off: a speaker, and its waves or a cross.
            d = min(round_box(p - vec2<f32>(-0.56, 0.0), vec2<f32>(0.16, 0.2), 0.05), tri(p, vec2<f32>(-0.62, 0.0), vec2<f32>(-0.06, 0.6), vec2<f32>(-0.06, -0.6)) - 0.03);
            if (i == 12u) {
                let r = length(p - vec2<f32>(-0.1, 0.0));
                let wedge = abs(p.y) - (p.x + 0.1) * 1.05;
                d = min(d, min(max(abs(r - 0.4) - 0.07, wedge), max(abs(r - 0.72) - 0.07, wedge)));
            } else {
                d = min(d, cap(abs(p - vec2<f32>(0.46, 0.0)), vec2<f32>(0.0), vec2<f32>(0.22, 0.22), 0.08));
            }
        }
        case 14u: {
            // Full screen: four corners.
            let r = abs(p);
            d = min(cap(r, vec2<f32>(0.66, 0.66), vec2<f32>(0.66, 0.3), 0.09), cap(r, vec2<f32>(0.66, 0.66), vec2<f32>(0.3, 0.66), 0.09));
        }
        case 15u: {
            // Plus.
            d = cap(vec2<f32>(max(abs(p.x), abs(p.y)), min(abs(p.x), abs(p.y))), vec2<f32>(0.0), vec2<f32>(0.58, 0.0), 0.13);
        }
        case 16u: {
            // Minus.
            d = cap(p, vec2<f32>(-0.58, 0.0), vec2<f32>(0.58, 0.0), 0.13);
        }
        case 17u: {
            // Close.
            d = cap(abs(p), vec2<f32>(0.0), vec2<f32>(0.5, 0.5), 0.13);
        }
        case 18u: {
            // A star, plump.
            let s = 6.2831853 / 5.0;
            let b = abs(fract(atan2(p.x, p.y) / s + 0.5) - 0.5) * s;
            let c = length(p) * vec2<f32>(cos(b), sin(b));
            let tip = vec2<f32>(0.84, 0.0);
            let e = vec2<f32>(0.42 * cos(s * 0.5), 0.42 * sin(s * 0.5)) - tip;
            let w = c - tip;
            d = seg(c, tip, tip + e) * -sign(e.x * w.y - e.y * w.x) - 0.04;
            t = shade(1.12, 0.94, -p.y - 0.05);
        }
        case 19u: {
            // Onward: a chevron.
            d = cap(vec2<f32>(p.x, abs(p.y)), vec2<f32>(0.32, 0.0), vec2<f32>(-0.22, 0.54), 0.12);
        }
        case 20u: {
            // Loot: a chest, its lid paler, banded and clasped.
            d = round_box(p - vec2<f32>(0.0, -0.04), vec2<f32>(0.68, 0.52), 0.12);
            t = shade(0.55, shade(1.18, 0.9, 0.1 - p.y), abs(p.y - 0.1) - 0.045);
            t = shade(0.36, t, round_box(p - vec2<f32>(0.0, 0.02), vec2<f32>(0.12, 0.17), 0.05));
        }
        case 21u: {
            // Build: a hammer.
            let c = p - vec2<f32>(0.2, 0.24);
            let head = round_box(vec2<f32>((c.y - c.x) * 0.7071, (c.x + c.y) * 0.7071), vec2<f32>(0.46, 0.21), 0.08);
            d = min(head, cap(p, vec2<f32>(-0.62, -0.66), vec2<f32>(0.1, 0.06), 0.09));
            t = shade(1.1, 0.7, head);
        }
        case 22u: {
            // Map: a ringed world, the ring passing behind it and in front.
            let a = vec2<f32>(p.x * 0.93 + p.y * 0.37, (p.y * 0.93 - p.x * 0.37) * 2.6);
            let e = max(length(a), 1e-4);
            let ring = abs(e - 0.84) * e / length(vec2<f32>(a.x, a.y * 2.6)) - 0.085;
            let ball = length(p) - 0.44;
            let front = step(a.y, 0.0);
            d = min(ball, mix(max(ring, 0.07 - ball), ring, front));
            t = mix(shade(1.0, 0.76, ball), shade(0.6, shade(1.0, 0.76, ball), ring), front);
        }
        case 23u: {
            // Recall: an arrow turned back.
            d = min(cap(p, vec2<f32>(0.52, -0.44), vec2<f32>(0.52, 0.2), 0.11), cap(p, vec2<f32>(0.52, 0.2), vec2<f32>(-0.3, 0.2), 0.11));
            d = min(d, tri(p, vec2<f32>(-0.78, 0.2), vec2<f32>(-0.3, 0.62), vec2<f32>(-0.3, -0.22)) - 0.03);
        }
        case 24u: {
            // Hostile: a skull.
            d = min(disc(p, vec2<f32>(0.0, 0.16), 0.6), round_box(p - vec2<f32>(0.0, -0.44), vec2<f32>(0.34, 0.24), 0.1));
            t = shade(0.2, 1.0, min(min(disc(q, vec2<f32>(0.25, 0.1), 0.17), disc(p, vec2<f32>(0.0, -0.2), 0.07)), cap(q, vec2<f32>(0.115, -0.46), vec2<f32>(0.115, -0.7), 0.035)));
        }
        case 25u: {
            // Trade: an arrow out and an arrow back.
            let out = min(cap(p, vec2<f32>(-0.62, 0.32), vec2<f32>(0.3, 0.32), 0.1), tri(p, vec2<f32>(0.78, 0.32), vec2<f32>(0.3, 0.62), vec2<f32>(0.3, 0.02)) - 0.03);
            let back = min(cap(-p, vec2<f32>(-0.62, 0.32), vec2<f32>(0.3, 0.32), 0.1), tri(-p, vec2<f32>(0.78, 0.32), vec2<f32>(0.3, 0.62), vec2<f32>(0.3, 0.02)) - 0.03);
            d = min(out, back);
            t = shade(1.12, 0.86, -p.y);
        }
        case 26u: {
            // Here: an arrow pointing down.
            d = min(cap(p, vec2<f32>(0.0, 0.62), vec2<f32>(0.0, 0.0), 0.14), tri(p, vec2<f32>(0.0, -0.74), vec2<f32>(0.54, -0.06), vec2<f32>(-0.54, -0.06)) - 0.04);
        }
        default: {
            d = disc(p, vec2<f32>(0.0), 0.5);
        }
    }
    return vec2<f32>(d, t);
}

// A rectangle with its corners rounded by `r`.
fn round_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// What lies under a shape and its shadow: the shape's colour where it is, shade round it.
fn over_shadow(rgb: vec3<f32>, alpha: f32, shadow: f32) -> vec4<f32> {
    let under = shadow * (1.0 - alpha);
    return vec4<f32>(rgb * alpha / max(alpha + under, 1e-4), alpha + under);
}

fn material(in: MaterialInput) -> vec4<f32> {
    let size = params.rows[0].xy;
    let cut = params.rows[0].z;
    let shape = u32(params.rows[0].w);
    let fill = params.rows[1];
    let edge = params.rows[2];
    let ew = params.rows[3].x;
    let margin = params.rows[3].y;
    let soft = 0.7;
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
        // A bar: a rounded track filled from the left, glossed along its top, its leading
        // edge lit.
        let filled = 1.0 - smoothstep(amount - 0.5 / size.x, amount + 0.5 / size.x, in.uv.x);
        let lead = (1.0 - smoothstep(0.0, 3.0 / size.x, abs(in.uv.x - amount))) * step(0.004, amount) * step(amount, 0.996);
        let c = mix(fill, edge, filled);
        let inside = 1.0 - smoothstep(-soft, soft, round_box(p, size * 0.5, size.y * 0.5));
        return vec4<f32>(c.rgb * (1.18 - 0.36 * in.uv.y) + vec3<f32>(lead * 0.5), c.a * inside);
    }
    if (shape == 4u) {
        // An icon: solid, lit from above, with its own shadow a little below it.
        let which = u32(params.rows[3].w);
        let g = half * 0.86;
        let q = vec2<f32>(p.x, -p.y) / g;
        let ic = icon(which, q);
        let body = (1.0 - smoothstep(-soft, soft, ic.x * g)) * fill.a;
        let under = (1.0 - smoothstep(-soft, soft + 1.0, icon(which, q + vec2<f32>(0.0, 0.13)).x * g)) * 0.5 * fill.a;
        return over_shadow(min(fill.rgb * ic.y * (1.04 + 0.12 * q.y), vec3<f32>(1.0)), body, under);
    }
    if (shape == 5u) {
        // A round stud with a rim.
        let d = length(p) - (half - 1.0);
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
    if (shape == 8u) {
        // A sparkle: four points and a bright heart, turned by `amount`.
        let c = cos(amount);
        let s = sin(amount);
        let q = vec2<f32>(c * p.x + s * p.y, -s * p.x + c * p.y) / half;
        let r = length(q);
        let glint = 0.02 / (abs(q.x * q.y) + 0.02);
        let a = (glint * pow(max(1.0 - r, 0.0), 2.0) + exp(-r * r * 22.0) * 1.2) * (1.0 - smoothstep(0.7, 1.0, r));
        return vec4<f32>(fill.rgb, clamp(a, 0.0, 1.0) * fill.a);
    }
    let box = (size - vec2<f32>(2.0 * margin)) * 0.5;
    let r = min(cut, min(box.x, box.y));
    if (shape == 7u) {
        // A key: its face stands a little above its lip, and sinks onto it when pressed.
        let down = mix(-2.0, 1.5, amount);
        let whole = 1.0 - smoothstep(-soft, soft, round_box(p, box, r));
        let df = round_box(p - vec2<f32>(0.0, down), box - vec2<f32>(0.0, 2.0), r);
        let top = 1.0 - smoothstep(-soft, soft, df);
        let v = clamp((p.y - down) / max(2.0 * box.y - 4.0, 1.0) + 0.5, 0.0, 1.0);
        var face = fill.rgb * (1.1 - 0.2 * v);
        face += vec3<f32>(0.09) * (1.0 - smoothstep(0.08, 0.5, v)) * smoothstep(1.0, 4.0, -df);
        let alpha = max(whole * edge.a, top * fill.a);
        let shade = (1.0 - smoothstep(-3.0, margin - 2.0, round_box(p - vec2<f32>(0.0, 3.0), box, r))) * 0.4 * edge.a * step(0.5, margin);
        return over_shadow(mix(edge.rgb, face, top * fill.a / max(alpha, 1e-4)), alpha, shade);
    }
    let d = round_box(p, box, r);
    let inside = 1.0 - smoothstep(-soft, soft, d);
    let rim = (1.0 - smoothstep(-soft * 0.5, soft * 0.5, abs(d + ew * 0.5) - ew * 0.5)) * edge.a * step(0.01, ew);
    var body = fill.rgb;
    var shade = 0.0;
    if (margin > 0.5) {
        // Lit from above: paler toward the top, a thin shine inside the top edge, a row of
        // stitches round a panel, and a shadow under it all.
        let v = clamp(p.y / (2.0 * box.y) + 0.5, 0.0, 1.0);
        body *= 1.16 - 0.3 * v;
        body += vec3<f32>(1.0, 0.94, 0.84) * ((1.0 - smoothstep(0.0, 1.6, abs(d + ew + 1.4))) * (1.0 - smoothstep(0.0, 0.35, v)) * 0.09);
        let q = abs(p) - box;
        let run = select(p.y, p.x, q.y > q.x);
        let stitch = (1.0 - smoothstep(0.4, 1.2, abs(d + 7.0))) * step(0.42, fract(run / 9.0)) * step(0.5, amount);
        body = mix(body, vec3<f32>(1.0, 0.92, 0.8), stitch * 0.2);
        shade = (1.0 - smoothstep(-4.0, margin - 2.0, round_box(p - vec2<f32>(0.0, 4.0), box, r))) * 0.45 * fill.a;
    }
    let alpha = max(fill.a * inside, rim);
    return over_shadow(mix(body, edge.rgb, rim / max(alpha, 1e-4)), alpha, shade);
}
