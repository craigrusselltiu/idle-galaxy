// Generated from shaders/glow.wgsl by src/shaderpp.rs. Edit the source, not this file.
// The glow round whatever is bright (src/post.rs), in three steps at a quarter of the
// picture's size: 0 keeps what is bright of the picture, 1 spreads it sideways, 2 up and down.
// params: 0.x the step, 0.yz the size of one texel of what it reads.
fn mesh(in: MeshInput) -> vec4<f32> {
    let p = fowlr_mesh.params[0];
    let px = p.yz;
    if (p.x < 0.5) {
        var sum = vec3<f32>(0.0);
        for (var i = 0; i < 4; i++) {
            let o = vec2<f32>(f32(i & 1) * 2.0 - 1.0, f32(i >> 1) * 2.0 - 1.0);
            let c = textureSampleLevel(image, image_sampler, in.uv + o * px, 0.0).rgb;
            let top = max(c.r, max(c.g, c.b));
            sum += c * smoothstep(0.78, 1.0, top);
        }
        return vec4<f32>(sum * 0.25, 1.0);
    }
    let along = select(vec2<f32>(0.0, px.y), vec2<f32>(px.x, 0.0), p.x < 1.5);
    var sum = textureSampleLevel(image, image_sampler, in.uv, 0.0).rgb * 0.16;
    var total = 0.16;
    for (var i = 1; i < 9; i++) {
        let w = 0.16 * exp(-f32(i * i) / 22.0);
        let o = along * (f32(i) * 1.45);
        sum += (textureSampleLevel(image, image_sampler, in.uv + o, 0.0).rgb + textureSampleLevel(image, image_sampler, in.uv - o, 0.0).rgb) * w;
        total += 2.0 * w;
    }
    return vec4<f32>(sum / total, 1.0);
}
