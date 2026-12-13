// Generated from shaders/ui.wgsl by src/shaderpp.rs. Edit the source, not this file.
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
// Interface shapes on quads, drawn with signed distances so edges stay crisp at any size.
// params: 0 size (w, h, interface units), corner radius, shape (0 panel, 1 ring, 2 glow dot,
// 3 progress bar); 1 fill rgba; 2 edge rgba; 3 edge width, softness, progress, time.

struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;

fn rounded_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn material(in: MaterialInput) -> vec4<f32> {
    let size = params.rows[0].xy;
    let radius = params.rows[0].z;
    let shape = u32(params.rows[0].w);
    let fill = params.rows[1];
    let edge = params.rows[2];
    let ew = params.rows[3].x;
    let soft = max(params.rows[3].y, 0.75);
    let p = (in.uv - 0.5) * size;
    if (shape == 1u) {
        // Ring marker: a circle outline with a faint inner fill.
        let d = abs(length(p) - (min(size.x, size.y) * 0.5 - ew)) - ew * 0.5;
        let a = 1.0 - smoothstep(-soft, soft, d);
        let inner = 1.0 - smoothstep(-soft, soft, length(p) - (min(size.x, size.y) * 0.5 - ew));
        let c = edge.rgb * edge.a * a + fill.rgb * fill.a * inner * (1.0 - a);
        return vec4<f32>(c / max(edge.a * a + fill.a * inner * (1.0 - a), 1e-4), edge.a * a + fill.a * inner * (1.0 - a));
    }
    if (shape == 2u) {
        // Soft glowing dot.
        let r = length(p) / (min(size.x, size.y) * 0.5);
        let a = exp(-r * r * 4.0) + (1.0 - smoothstep(0.18, 0.28, r));
        return vec4<f32>(fill.rgb, clamp(a, 0.0, 1.0) * fill.a);
    }
    if (shape == 3u) {
        // Progress bar: rounded track, filled to `progress` from the left.
        let d = rounded_box(p, size * 0.5, radius);
        let inside = 1.0 - smoothstep(-soft, soft, d);
        let progress = params.rows[3].z;
        let x = in.uv.x;
        let filled = 1.0 - smoothstep(progress - 0.002, progress + 0.002, x);
        let c = mix(fill, edge, filled);
        return vec4<f32>(c.rgb, c.a * inside);
    }
    // Panel: rounded rectangle, fill and a hairline edge, slightly lit from the top.
    let d = rounded_box(p, size * 0.5, radius);
    let inside = 1.0 - smoothstep(-soft, soft, d);
    let border = (1.0 - smoothstep(-soft, soft, abs(d + ew * 0.5) - ew * 0.5)) * edge.a;
    let sheen = 1.0 + 0.06 * (1.0 - in.uv.y);
    let rgb = mix(fill.rgb * sheen, edge.rgb, border / max(fill.a * inside + border, 1e-4) * step(0.001, border));
    let alpha = max(fill.a * inside, border);
    return vec4<f32>(rgb, alpha);
}
