// A planet seen from space. The view's numbers rows 5 and 6 hold its star.
// params: 0 centre (eye-relative) and radius, 1 inverse spin (quaternion),
// 2 kind, seed, sea fraction, atmosphere, 3 sky colour and temperature.
#include "cam"
#include "color"
#include "planet"

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let q = fowlr_mesh.params[1];
    let k = fowlr_mesh.params[2];
    let sky = fowlr_mesh.params[3].rgb;
    let kind = u32(k.x);
    let seed = u32(k.y);
    let atmo = k.w;
    let time = cam_time();

    let wn = normalize(in.world_position - p0.xyz);
    let on = qrot(q, wn);
    let sun_pos = fowlr_view.numbers[5].xyz;
    let sun_col = fowlr_view.numbers[6].rgb;
    let sun_pow = fowlr_view.numbers[6].w;
    let l = normalize(sun_pos - in.world_position);
    let v = normalize(-in.world_position);
    let ndl = dot(wn, l);
    let ndv = max(dot(wn, v), 0.0);

    let s = surface(kind, on, seed, k.z, time);
    // Soft terminator: an atmosphere carries light a little past the line.
    let wrap = atmo * 0.12;
    let lit = clamp((ndl + wrap) / (1.0 + wrap), 0.0, 1.0);
    let sunlight = sun_col * sun_pow * 1.7;

    var albedo = s.albedo;
    // Cloud shadows darken the ground a touch west of the clouds.
    albedo = mix(albedo, vec3<f32>(0.95), s.cloud * 0.92);
    // Faint starlight keeps the night side from being a hole.
    var color = albedo * (sunlight * lit + vec3<f32>(0.004, 0.005, 0.008));

    // Sun glint on water, through the clouds' gaps.
    let h = normalize(l + v);
    let glint = pow(max(dot(wn, h), 0.0), 160.0) * s.wet * (1.0 - s.cloud) * step(0.0, ndl);
    let fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
    color += sunlight * glint * (1.5 + fresnel * 4.0);

    // Atmosphere: blue haze toward the limb on the day side.
    let haze = pow(1.0 - ndv, 2.5) * atmo;
    color = mix(color, sky * sunlight * 0.9, haze * smoothstep(-0.25, 0.35, ndl) * 0.85);

    // Night side: what glows on its own.
    color += s.glow * (1.0 - lit * 0.7);
    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
