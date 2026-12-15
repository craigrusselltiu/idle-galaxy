// Generated from shaders/model.wgsl by src/shaderpp.rs. Edit the source, not this file.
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
// ---- lib/shadow.wgsl
// The sun's shadow over the colony nearest the eye (src/base.rs): its depth as the sun sees
// it is the view's image. numbers: 7.y the map's size in texels (0 when there is none) and
// 7.z a texel's size in the world; 9 to 12 the matrix from the world to the map.

fn shadow_tap(at: vec2<f32>, z: f32, size: f32) -> f32 {
    let t = at * size - 0.5;
    let i = vec2<i32>(floor(t));
    let f = fract(t);
    let top = vec2<i32>(i32(size) - 1);
    let a = step(textureLoad(view_image, clamp(i, vec2<i32>(0), top), 0).r, z);
    let b = step(textureLoad(view_image, clamp(i + vec2<i32>(1, 0), vec2<i32>(0), top), 0).r, z);
    let c = step(textureLoad(view_image, clamp(i + vec2<i32>(0, 1), vec2<i32>(0), top), 0).r, z);
    let d = step(textureLoad(view_image, clamp(i + vec2<i32>(1, 1), vec2<i32>(0), top), 0).r, z);
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// How much of the sun reaches the point p, whose surface faces n: 0 to 1.
fn sun_shadow(p: vec3<f32>, n: vec3<f32>) -> f32 {
    let info = fowlr_view.numbers[7];
    if (info.y < 1.0) {
        return 1.0;
    }
    let m = mat4x4<f32>(fowlr_view.numbers[9], fowlr_view.numbers[10], fowlr_view.numbers[11], fowlr_view.numbers[12]);
    let q = m * vec4<f32>(p + n * info.z * 1.6, 1.0);
    let at = vec2<f32>(q.x * 0.5 + 0.5, 0.5 - q.y * 0.5);
    if (at.x < 0.0 || at.x > 1.0 || at.y < 0.0 || at.y > 1.0) {
        return 1.0;
    }
    let z = q.z + 0.0015;
    let s = 0.8 / info.y;
    return 0.25 * (shadow_tap(at + vec2<f32>(-s, -s * 0.4), z, info.y) + shadow_tap(at + vec2<f32>(s * 0.4, -s), z, info.y)
        + shadow_tap(at + vec2<f32>(s, s * 0.4), z, info.y) + shadow_tap(at + vec2<f32>(-s * 0.4, s), z, info.y));
}
// Buildings, troops and ships (crates/galaxy_core/src/models.rs): plain colour like painted
// toys, lit softly by a warm sun under the colony's shadows and by the sky, and by their own
// lamps after dark. What a face is made of only sets how matt it is; a tiled roof also shows
// its courses.
// uv is where the point lies on its face, in the model's units. The corner colour holds
// r the paint, packed (seven bits a channel of its square root); g the height in the model,
// 0 to 1, or for light how strong it is there; b what the face is (whole part: 0 plain,
// 1 the owner's colour, 2 glowing, 3 glowing in the owner's colour; fraction: gloss);
// a what it is made of (whole part: 0 plaster, 1 metal, 2 stone, 3 glass, 4 living, 5 roof
// tiles, 6 boards, 7 brick, 8 thatch; fraction: shade of the ground it stands on), or for a
// glowing face how its light plays.
// params: 0 owner's colour and a white flash (0 to 1); 1 how far it has risen (1 is built),
// glow gain, dimming (1 is full light), and which part this is (0 surfaces, 1 glass,
// 2 light); 2 which way is up for the model, and 1 if it stands on a colony (whose sun
// sets), 2 if that colony is the one under the shadow map.
// numbers: 5 the star (eye-relative) and 6 its colour; 7.x is 1 for interface thumbnails,
// which are lit from a fixed direction in row 5; the rest of 7 and 9 to 12 as lib/shadow.

// How bright a light is at time t: steady, breathing, blinking or running (models.rs).
fn play(code: f32, t: f32) -> f32 {
    let kind = floor(code);
    let phase = fract(code);
    if (kind < 0.5) {
        return 1.0;
    }
    if (kind < 1.5) {
        return 0.72 + 0.28 * sin(t * 2.2 + phase * 6.2832);
    }
    if (kind < 2.5) {
        return 0.08 + 1.6 * pow(max(sin(t * 2.6 + phase * 6.2832), 0.0), 16.0);
    }
    return 0.15 + 1.5 * pow(1.0 - fract(t * 0.7 - phase), 5.0);
}

fn paint_of(v: f32) -> vec3<f32> {
    let q = u32(v + 0.5);
    let c = vec3<f32>(f32(q & 127u), f32((q >> 7u) & 127u), f32((q >> 14u) & 127u)) / 127.0;
    return c * c;
}

// What the sky and the ground give from the direction d: a colony's sky by day, or space.
fn surround(d: vec3<f32>, up: vec3<f32>, day: f32, colony: f32) -> vec3<f32> {
    let y = dot(d, up);
    // Peach at the horizon, soft blue overhead, and warm light thrown back by the ground.
    let sky = mix(vec3<f32>(0.34, 0.29, 0.3), vec3<f32>(0.13, 0.19, 0.36), smoothstep(0.0, 0.85, y));
    let land = mix(vec3<f32>(0.17, 0.135, 0.085) * day, sky, smoothstep(-0.2, 0.1, y));
    let space = vec3<f32>(0.1, 0.1, 0.15) * (0.75 + 0.25 * y);
    return mix(space, land * (0.3 + 0.7 * day), colony);
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let p1 = fowlr_mesh.params[1];
    let p2 = fowlr_mesh.params[2];
    let part = p1.w;
    let rise = p1.x;
    let height = in.color.g;
    let flag = floor(in.color.b + 0.001);
    let gloss = fract(in.color.b);
    let glows = flag > 1.5;
    let surf = floor(in.color.a + 0.001);
    let dark = clamp((fract(in.color.a) - 0.05) / 0.9, 0.0, 1.0);

    // Plain colour, as on a painted toy. Only what a face is made of sets how it takes the
    // light, and a tiled roof shows its courses. Derivatives need every pixel, so this comes
    // before anything is thrown away.
    let n = normalize(in.normal);
    let n0 = n;
    // A roof's courses, fading out where they would be finer than the pixels. Browsers want
    // the derivative taken outside any branch.
    let course = in.uv.y / 0.16;
    let near = clamp(0.25 / (fwidth(course) + 1e-5), 0.0, 1.0);
    var tone = 1.0;
    var rough = max(1.0 - gloss, 0.45);
    var metal = 0.0;
    if (surf > 0.5 && surf < 1.5) {
        // Metal: enamelled, with a soft shine.
        rough = 0.4;
        metal = 0.3;
    } else if (surf > 4.5 && surf < 5.5) {
        // Roof tiles: each course a little darker toward the one that laps it.
        tone = 1.0 + (0.5 - fract(course)) * 0.2 * near;
        rough = 0.7;
    } else if (surf > 1.5 && (surf < 2.5 || surf > 3.5)) {
        // Stone, leaves, boards, brick and thatch: matt.
        rough = 0.9;
    }

    if (part < 1.5 && height > rise) {
        discard;
    }
    let team = flag > 0.5 && (flag < 1.5 || flag > 2.5);
    var base = paint_of(in.color.r);
    if (team) {
        // Paint, not light: the owner's colour a little duller than its lamps.
        base *= mix(vec3<f32>(dot(p0.rgb, vec3<f32>(0.3, 0.5, 0.2))), p0.rgb, 0.92) * 0.56;
    }
    let thumb = fowlr_view.numbers[7].x > 0.5;
    var l = normalize(fowlr_view.numbers[5].xyz - in.world_position);
    var v = normalize(-in.world_position);
    if (thumb) {
        l = normalize(fowlr_view.numbers[5].xyz);
        v = vec3<f32>(0.0, 0.0, 1.0);
    }
    let t = cam_time();
    let up = p2.xyz;
    let colony = min(p2.w, 1.0);
    let day = mix(1.0, smoothstep(-0.08, 0.22, dot(up, l)), colony);
    // Lamps and windows burn brighter once the sun is down.
    let dusk = 1.0 + 1.3 * (1.0 - day) * colony;
    if (part > 1.5) {
        // Light: brightest where it is seen square on, so a ball of it is a soft glow.
        let k = height * pow(abs(dot(n0, v)), 3.0) * play(in.color.a, t) * p1.y * 0.4 * dusk;
        return vec4<f32>(tonemap(base * k * cam_exposure()), 1.0);
    }
    if (glows) {
        var lamp = base * (2.8 * p1.y * play(in.color.a, t) * p1.z * p1.z * dusk);
        lamp = mix(lamp, vec3<f32>(3.5), p0.w);
        return vec4<f32>(finish(lamp, cam_exposure(), in.position.xy), 1.0);
    }

    let sun = fowlr_view.numbers[6].rgb * vec3<f32>(1.9, 1.75, 1.52);
    var shadow = 1.0;
    if (p2.w > 1.5) {
        shadow = sun_shadow(in.world_position, n0);
    }
    let ndl = max(dot(n, l), 0.0);
    let ndv = max(dot(n, v), 0.02);
    let direct = ndl * day * shadow;
    // Matt things are lit a little way round the corner, so nothing has a hard dark side.
    let soft = clamp((dot(n, l) + 0.3) / 1.3, 0.0, 1.0) * day * (0.12 + 0.88 * shadow);
    base *= tone;
    let f0 = mix(vec3<f32>(0.04), base, metal);
    let matte = base * (1.0 - metal);
    // The sun's glint off a rough or a polished face.
    let h = normalize(l + v);
    let a = max(rough * rough, 0.02);
    let ndh = max(dot(n, h), 0.0);
    let lobe = ndh * ndh * (a * a - 1.0) + 1.0;
    let spread = a * a / (lobe * lobe);
    let seen = 0.5 / max(mix(2.0 * ndl * ndv, ndl + ndv, a), 0.02);
    let edge = pow(1.0 - max(dot(v, h), 0.0), 5.0);
    let glint = min(spread * seen, 30.0) * (f0 + (vec3<f32>(1.0) - f0) * edge) * direct;
    // The sky's light, less in the corners, and its picture in whatever shines.
    let nook = (1.0 - 0.5 * dark) * (0.84 + 0.16 * height);
    let around = surround(n, up, day, colony) * nook;
    let mirror = surround(mix(reflect(-v, n), n, rough * rough), up, day, colony) * nook;
    let sheen = f0 + (max(vec3<f32>(1.0 - rough), f0) - f0) * pow(1.0 - ndv, 5.0);

    if (part > 0.5) {
        // Glass: mostly what is behind it, with the sky along its edges and the sun's glint.
        let rim = pow(1.0 - ndv, 4.0);
        let glass = (base * sun * (direct * 0.4 + around) + sun * glint + sun * mirror * (0.6 + 2.4 * rim)) * p1.z;
        let cover = clamp(0.16 + 0.62 * rim + glint.g, 0.0, 0.95);
        return vec4<f32>(finish(glass, cam_exposure(), in.position.xy), cover);
    }

    var color = matte * sun * (soft + around * 1.6) + sun * glint + sun * mirror * sheen * (1.0 + 1.5 * metal);
    // A warm edge where the light catches a rounded corner.
    color += matte * sun * vec3<f32>(1.0, 0.86, 0.7) * (pow(1.0 - ndv, 3.0) * 0.22 * day);
    // By night a colony's own lamps light it from below.
    color += base * vec3<f32>(1.0, 0.68, 0.38) * ((1.0 - day) * colony * 0.95 * pow(1.0 - height, 1.5) * (0.7 - 0.3 * dot(n, up)));
    // A storybook's colours: a little richer than life.
    color = max(mix(vec3<f32>(dot(color, vec3<f32>(0.2126, 0.7152, 0.0722))), color, 1.14), vec3<f32>(0.0));
    color *= p1.z;
    // The edge that construction rises along burns in the owner's colour.
    if (rise < 1.0) {
        color += p0.rgb * smoothstep(rise - 0.07, rise, height) * 5.0;
    }
    color = mix(color, vec3<f32>(3.5), p0.w);
    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
