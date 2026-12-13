// A star's surface: boiling granulation, drifting spots and limb darkening.
// params: 0 centre (eye-relative) and radius, 1 colour and temperature / 10,000 K,
// 2 seed, time, class, power.
#include "cam"
#include "color"

fn spin_y(v: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec3<f32>(c * v.x + s * v.z, v.y, -s * v.x + c * v.z);
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let col = fowlr_mesh.params[1].rgb;
    let p2 = fowlr_mesh.params[2];
    let seed = u32(p2.x);
    let t = p2.y;
    let power = p2.w;

    let n = normalize(in.world_position - p0.xyz);
    let v = normalize(-in.world_position);
    let mu = clamp(dot(n, v), 0.0, 1.0);
    let s = spin_y(n, t * 0.015);

    // Convection cells at two scales, drifting against each other.
    let drift = vec3<f32>(t * 0.05, t * 0.031, -t * 0.04);
    let c1 = vnoise3(s * 48.0 + drift, seed);
    let c2 = vnoise3(s * 131.0 - drift * 1.7, seed + 1u);
    let cells = 1.0 - abs(c1 * 2.0 - 1.0);
    let gran = cells * 0.65 + c2 * 0.35;
    // Spots: cool, dark patches in two bands either side of the equator.
    let band = smoothstep(0.05, 0.25, abs(s.y)) * (1.0 - smoothstep(0.35, 0.55, abs(s.y)));
    let spot = smoothstep(0.66, 0.8, vnoise3(s * 6.0 + vec3<f32>(t * 0.004), seed + 7u)) * band;
    // Bright faculae near the limb.
    let fac = smoothstep(0.55, 0.85, vnoise3(s * 18.0 + drift * 0.3, seed + 3u)) * (1.0 - mu) * 0.8;

    let limb = pow(mu, 0.42);
    let tint = mix(col * vec3<f32>(1.0, 0.72, 0.5), col, limb);
    let intensity = (2.4 + 1.8 * gran + fac) * (0.25 + 0.75 * limb) * (1.0 - 0.7 * spot) * power;
    return vec4<f32>(finish(tint * intensity, cam_exposure(), in.position.xy), 1.0);
}
