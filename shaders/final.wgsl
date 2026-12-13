// The final pass over the 3D picture. params[0]: x fringe, y vignette, z grain, w time.
#include "color"

struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

fn material(in: MaterialInput) -> vec4<f32> {
    let p = params.rows[0];
    let uv = in.uv;
    let d = uv - 0.5;
    let r2 = dot(d, d);
    // Lens fringing grows toward the corners.
    let shift = d * p.x * r2 * 4.0;
    let col = vec3<f32>(
        textureSample(image, image_sampler, uv - shift).r,
        textureSample(image, image_sampler, uv).g,
        textureSample(image, image_sampler, uv + shift).b,
    );
    let vignette = 1.0 - smoothstep(0.1, 0.85, r2 * 2.0) * p.y;
    var s = to_srgb(col * vignette);
    let t = floor(p.w * 24.0);
    let grain = (pixel_hash(in.position.xy, u32(t)) - 0.5) * p.z * (1.0 - s * 0.6);
    s = clamp(s + grain, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(to_linear(s), 1.0);
}
