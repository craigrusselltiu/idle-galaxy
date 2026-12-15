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
