// Generated from shaders/show.wgsl by src/shaderpp.rs. Edit the source, not this file.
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
// The finished 3D picture (src/post.rs): the scene, the glow of its lights over it, a
// lamp-lit cast (cream in the lights, plum in the shade), a soft vignette and film grain. Down among a world's buildings the lens narrows its focus to a
// band across the middle, so the colony looks like a model on a table. The interface draws
// after it, untouched.
// params: 0.x glow, y vignette, z grain, w time; 1.x how narrow the focus is (0 to 1),
// 1.yz the widest blur across and down as fractions of the picture, 1.w the height of the
// band in focus. image is the scene, image2 its glow.

fn mesh(in: MeshInput) -> vec4<f32> {
    let p = fowlr_mesh.params[0];
    let q = fowlr_mesh.params[1];
    let d = in.uv - 0.5;
    var col = textureSampleLevel(image, image_sampler, in.uv, 0.0).rgb;
    let soft = q.x * smoothstep(0.07, 0.46, abs(in.uv.y - q.w));
    if (soft > 0.0) {
        // A disc of samples on a spiral, turned from pixel to pixel; what is bright counts
        // for more, as it does through a lens.
        let turn = pixel_hash(in.position.xy, 5u) * 6.2832;
        var sum = vec4<f32>(0.0);
        for (var i = 0; i < 24; i++) {
            let a = f32(i) * 2.39996 + turn;
            let r = sqrt((f32(i) + 0.5) / 24.0) * soft;
            let c = textureSampleLevel(image, image_sampler, in.uv + vec2<f32>(cos(a), sin(a)) * r * q.yz, 0.0).rgb;
            let w = 1.0 + 6.0 * pow(max(c.r, max(c.g, c.b)), 4.0);
            sum += vec4<f32>(c * w, w);
        }
        col = sum.rgb / sum.w;
    }
    // A model's colours: a little richer than life.
    col = max(mix(vec3<f32>(dot(col, vec3<f32>(0.2126, 0.7152, 0.0722))), col, 1.0 + 0.22 * q.x), vec3<f32>(0.0));
    let glow = textureSampleLevel(image2, image2_sampler, in.uv, 0.0).rgb;
    // Light adds, and never past white.
    col = vec3<f32>(1.0) - (vec3<f32>(1.0) - col) * (vec3<f32>(1.0) - min(glow * p.x, vec3<f32>(1.0)));
    col *= mix(vec3<f32>(0.95, 0.94, 1.07), vec3<f32>(1.05, 1.0, 0.93), smoothstep(0.0, 0.55, dot(col, vec3<f32>(0.2126, 0.7152, 0.0722))));
    let edge = smoothstep(0.1, 0.85, dot(d, d) * 2.0) * p.y;
    var s = to_srgb(col * mix(vec3<f32>(1.0), vec3<f32>(0.4, 0.33, 0.52), edge));
    let grain = (pixel_hash(in.position.xy, u32(floor(p.w * 24.0))) - 0.5) * p.z * (1.0 - s * 0.6);
    s = clamp(s + grain, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(to_linear(s), 1.0);
}
