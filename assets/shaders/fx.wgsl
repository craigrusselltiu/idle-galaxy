// Generated from shaders/fx.wgsl by src/shaderpp.rs. Edit the source, not this file.
// Sparks, smoke, blasts and rings as screen-facing quads (src/fx.rs). The corner colour is
// the light; normal.x picks the shape: 0 a soft dot, 1 an expanding ring, 2 a hard spark.
fn mesh(in: MeshInput) -> vec4<f32> {
    let d = in.uv * 2.0 - 1.0;
    let r2 = dot(d, d);
    var a = exp(-r2 * 4.5);
    if (in.normal.x > 1.5) {
        a = exp(-r2 * 9.0) * 1.6 + exp(-r2 * 2.5) * 0.25;
    } else if (in.normal.x > 0.5) {
        let r = sqrt(r2);
        a = smoothstep(0.62, 0.86, r) * (1.0 - smoothstep(0.88, 1.0, r));
    }
    let light = in.color.rgb * a * (1.0 - smoothstep(0.8, 1.0, r2) * step(in.normal.x, 0.5));
    return vec4<f32>(vec3<f32>(1.0) - exp(-light), 1.0);
}
