// Generated from shaders/depth.wgsl by src/shaderpp.rs. Edit the source, not this file.
// What throws a shadow, as the sun sees it (src/base.rs): depth alone. A building still
// going up throws only as much shadow as has been built. params: 1.x how far it has risen.
fn mesh(in: MeshInput) -> vec4<f32> {
    if (in.color.g > fowlr_mesh.params[1].x) {
        discard;
    }
    return vec4<f32>(1.0);
}
