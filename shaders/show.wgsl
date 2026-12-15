// The finished 3D picture (src/post.rs): the scene, the glow of its lights over it, a
// lamp-lit cast (cream in the lights, plum in the shade), a soft vignette and film grain. Down among a world's buildings the lens narrows its focus to a
// band across the middle, so the colony looks like a model on a table. The interface draws
// after it, untouched.
// params: 0.x glow, y vignette, z grain, w time; 1.x how narrow the focus is (0 to 1),
// 1.yz the widest blur across and down as fractions of the picture, 1.w the height of the
// band in focus. image is the scene, image2 its glow.
#include "color"

fn mesh(in: MeshInput) -> vec4<f32> {
    let p = fowlr_mesh.params[0];
    let q = fowlr_mesh.params[1];
    let d = in.uv - 0.5;
    var col = textureSampleLevel(image, image_sampler, in.uv, 0.0).rgb;
    let soft = q.x * smoothstep(0.07, 0.46, abs(in.uv.y - q.w));
    if (soft > 0.0) {
        // A disc of samples on a spiral, turned from pixel to pixel; what is bright counts
        // for more, as it does through a lens.
        let turn = pixel_hash(in.position.xy, 5u) * 6.2832;
        var sum = vec4<f32>(0.0);
        for (var i = 0; i < 24; i++) {
            let a = f32(i) * 2.39996 + turn;
            let r = sqrt((f32(i) + 0.5) / 24.0) * soft;
            let c = textureSampleLevel(image, image_sampler, in.uv + vec2<f32>(cos(a), sin(a)) * r * q.yz, 0.0).rgb;
            let w = 1.0 + 6.0 * pow(max(c.r, max(c.g, c.b)), 4.0);
            sum += vec4<f32>(c * w, w);
        }
        col = sum.rgb / sum.w;
    }
    // A model's colours: a little richer than life.
    col = max(mix(vec3<f32>(dot(col, vec3<f32>(0.2126, 0.7152, 0.0722))), col, 1.0 + 0.22 * q.x), vec3<f32>(0.0));
    let glow = textureSampleLevel(image2, image2_sampler, in.uv, 0.0).rgb;
    // Light adds, and never past white.
    col = vec3<f32>(1.0) - (vec3<f32>(1.0) - col) * (vec3<f32>(1.0) - min(glow * p.x, vec3<f32>(1.0)));
    col *= mix(vec3<f32>(0.95, 0.94, 1.07), vec3<f32>(1.05, 1.0, 0.93), smoothstep(0.0, 0.55, dot(col, vec3<f32>(0.2126, 0.7152, 0.0722))));
    let edge = smoothstep(0.1, 0.85, dot(d, d) * 2.0) * p.y;
    var s = to_srgb(col * mix(vec3<f32>(1.0), vec3<f32>(0.4, 0.33, 0.52), edge));
    let grain = (pixel_hash(in.position.xy, u32(floor(p.w * 24.0))) - 0.5) * p.z * (1.0 - s * 0.6);
    s = clamp(s + grain, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(to_linear(s), 1.0);
}
