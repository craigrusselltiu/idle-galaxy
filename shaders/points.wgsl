// Screen-facing star points (crates/cosmos_core/src/billboard.rs builds the quads).
// The corner colour carries the star's light; the quad's uv locates the centre.
#include "color"

fn mesh(in: MeshInput) -> vec4<f32> {
    let d = in.uv * 2.0 - 1.0;
    let r2 = dot(d, d);
    let core = exp(-r2 * 7.0);
    let halo = exp(-r2 * 2.2) * 0.12;
    let light = in.color.rgb * (core + halo);
    // Compress so a bright star saturates to white instead of clipping one channel.
    let mapped = vec3<f32>(1.0) - exp(-light);
    return vec4<f32>(mapped, 1.0);
}
