// The galaxy's glow in every direction from where the eye is, kept as a panorama so the sky
// costs one lookup per pixel. Redrawn only when the eye has moved far enough to change it.
// Alpha keeps how much of the far background the dust lets through.
#include "cam"
#include "galaxy"

fn mesh(in: MeshInput) -> vec4<f32> {
    let vp = fowlr_view.viewport;
    let uv = (in.position.xy - vp.xy) / vp.zw;
    let phi = (uv.x * 2.0 - 1.0) * 3.14159265;
    let theta = (0.5 - uv.y) * 3.14159265;
    let rd = vec3<f32>(cos(theta) * sin(phi), sin(theta), cos(theta) * cos(phi));
    let jitter = fract(52.9829189 * fract(dot(in.position.xy, vec2<f32>(0.06711056, 0.00583715))));
    let g = galaxy_light(cam_eye(), rd, jitter, 96);
    let light = g.rgb * 0.38 * fowlr_view.numbers[4].y + vec3<f32>(0.0025, 0.003, 0.005) * g.a;
    return vec4<f32>(finish(light, cam_exposure(), in.position.xy), g.a);
}
