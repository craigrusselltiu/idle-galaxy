// Generated from shaders/line.wgsl by src/shaderpp.rs. Edit the source, not this file.
// Orbit and trail ribbons (crates/cosmos_core/src/lines.rs): the corner colour is the light;
// uv.y runs across, so the edges fall off softly.
fn mesh(in: MeshInput) -> vec4<f32> {
    let across = 1.0 - abs(in.uv.y * 2.0 - 1.0);
    let a = smoothstep(0.0, 0.7, across);
    return vec4<f32>(in.color.rgb * a, 1.0);
}
