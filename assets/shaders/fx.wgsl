// Generated from shaders/fx.wgsl by src/shaderpp.rs. Edit the source, not this file.
// Sparks, smoke, blasts, rings, glints, petals and hearts as screen-facing quads (src/fx.rs).
// The corner colour is the light. The normal is (shape, turn, 1), which the engine hands on
// at unit length, so each is read against its z: shape 0 a soft dot, 1 an expanding ring,
// 2 a hard spark, 3 a four-pointed glint, 4 a petal, 5 a heart; turn in radians.

fn dot2(v: vec2<f32>) -> f32 {
    return dot(v, v);
}

// Distance to a heart standing on the origin, one unit tall.
fn heart(at: vec2<f32>) -> f32 {
    let p = vec2<f32>(abs(at.x), at.y);
    if (p.y + p.x > 1.0) {
        return sqrt(dot2(p - vec2<f32>(0.25, 0.75))) - 0.35355;
    }
    return sqrt(min(dot2(p - vec2<f32>(0.0, 1.0)), dot2(p - 0.5 * max(p.x + p.y, 0.0)))) * sign(p.x - p.y);
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let shape = in.normal.x / in.normal.z;
    let turn = in.normal.y / in.normal.z;
    let q = in.uv * 2.0 - 1.0;
    let c = cos(turn);
    let s = sin(turn);
    // Up the screen is up the shape.
    let d = vec2<f32>(c * q.x + s * q.y, s * q.x - c * q.y);
    let r2 = dot(d, d);
    let r = sqrt(r2);
    var a = exp(-r2 * 4.5) * (1.0 - smoothstep(0.8, 1.0, r2));
    if (shape > 4.5) {
        let h = heart(d * 0.62 + vec2<f32>(0.0, 0.52));
        a = (1.0 - smoothstep(-0.03, 0.03, h)) * 0.9 + exp(-max(h, 0.0) * 9.0) * 0.3 * (1.0 - smoothstep(0.7, 1.0, r));
    } else if (shape > 3.5) {
        let e = length(vec2<f32>(d.x * 2.3, d.y * 1.15));
        a = (1.0 - smoothstep(0.75, 1.0, e)) * (0.65 + 0.35 * d.y);
    } else if (shape > 2.5) {
        let glint = 0.014 / (abs(d.x * d.y) + 0.014);
        a = (glint * pow(max(1.0 - r, 0.0), 2.2) + exp(-r2 * 26.0) * 1.4) * (1.0 - smoothstep(0.7, 1.0, r));
    } else if (shape > 1.5) {
        a = (exp(-r2 * 9.0) * 1.6 + exp(-r2 * 2.5) * 0.25) * (1.0 - smoothstep(0.8, 1.0, r2));
    } else if (shape > 0.5) {
        a = smoothstep(0.62, 0.86, r) * (1.0 - smoothstep(0.88, 1.0, r));
    }
    let light = in.color.rgb * a;
    return vec4<f32>(vec3<f32>(1.0) - exp(-light), 1.0);
}
