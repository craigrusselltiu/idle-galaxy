// The glow of a world's air beyond its edge, on a slightly larger sphere, added over the sky.
// params: 0 centre (eye-relative) and the world's radius, 1 sky colour and strength.
#include "cam"
#include "color"

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let p1 = fowlr_mesh.params[1];
    let centre = p0.xyz;
    let rd = normalize(in.world_position);
    // How far the line of sight passes from the world's centre, in radii.
    let along = dot(centre, rd);
    let miss = length(centre - rd * along) / p0.w;
    let halo = exp(-max(miss - 1.0, 0.0) / 0.035) * step(1.0, miss);
    let l = normalize(fowlr_view.numbers[5].xyz - centre);
    let at = normalize(rd * along - centre);
    let lit = smoothstep(-0.35, 0.3, dot(at, l));
    let light = p1.rgb * fowlr_view.numbers[6].rgb * halo * lit * p1.w * 1.3;
    let mapped = vec3<f32>(1.0) - exp(-light * cam_exposure());
    return vec4<f32>(mapped, 0.0);
}
