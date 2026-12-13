// A star's corona and glare on a screen-facing quad, added over the scene.
// Corner colour r: the quad's half size in pixels.
// params: 0 colour and apparent radius (px), 1 time, class, power, seed.
#include "cam"
#include "color"

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let p1 = fowlr_mesh.params[1];
    let col = p0.rgb;
    let r = p0.w;
    let t = p1.x;
    let kind = u32(p1.y);
    let power = p1.z;
    let seed = u32(p1.w);

    let uv = in.uv * 2.0 - 1.0;
    let d = length(uv) * in.color.r;
    let x = max(d - r, 0.0);
    let ang = atan2(uv.y, uv.x);

    // A tight halo that hugs the disc, a wide soft one, and a long faint tail.
    var glow = exp(-x / (r * 0.12 + 1.2)) * 1.4;
    glow += exp(-x / (r * 0.6 + 6.0)) * 0.45;
    glow += exp(-x / (r * 2.5 + 40.0)) * 0.12;
    // Coronal streamers close to the disc: angular noise that shifts slowly.
    let streak = vnoise2(vec2<f32>(ang * 9.0 + 40.0, t * 0.05), seed);
    let streak2 = vnoise2(vec2<f32>(ang * 23.0 + 9.0, t * 0.08), seed + 1u);
    glow += pow(streak * 0.7 + streak2 * 0.3, 4.0) * exp(-x / (r * 0.7 + 3.0)) * 0.9;
    // Faint four-point lens spikes, as a camera sees a bright point.
    let spikes = pow(abs(cos(ang * 2.0 + 0.4)), 2400.0);
    glow += spikes * exp(-x / (r * 1.5 + 70.0)) * 0.22;

    var light = col * glow * power;
    if (kind == 10u) {
        // A black hole: a hot orange ring of infalling matter, nothing at the centre.
        let ring = exp(-pow((d - r * 3.0) / (r * 0.9 + 1.0), 2.0)) * 2.0;
        light = vec3<f32>(1.0, 0.55, 0.25) * (ring + glow * 0.15) * (1.0 - smoothstep(r * 2.2, r * 1.6, d));
    }
    // Compress so the centre saturates smoothly; fade to nothing at the quad's edge.
    let e = clamp(1.0 - dot(uv, uv), 0.0, 1.0);
    let edge = e * e;
    let mapped = (vec3<f32>(1.0) - exp(-light * cam_exposure() * 0.9)) * edge;
    return vec4<f32>(mapped, 1.0);
}
