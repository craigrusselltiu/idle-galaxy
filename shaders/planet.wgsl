// A planet seen from space. The view's numbers rows 5 and 6 hold its star. The air between
// the eye and the ground is added by its shell (atmo.wgsl).
// params: 0 centre (eye-relative) and radius, 1 inverse spin (quaternion),
// 2 kind (plus 16 with rings), seed, sea fraction, atmosphere, 3 sky colour and temperature.
#include "cam"
#include "color"
#include "planet"
#include "atmosphere"
#include "rings"

// How strongly the land's relief bends the light, per unit of height slope.
const RELIEF: f32 = 0.05;

// Microfacet highlight of the sea (GGX), for roughness `a`.
fn sea_glint(n: vec3<f32>, l: vec3<f32>, v: vec3<f32>, a: f32) -> f32 {
    let h = normalize(l + v);
    let ndh = max(dot(n, h), 0.0);
    let a2 = a * a;
    let k = ndh * ndh * (a2 - 1.0) + 1.0;
    let d = a2 / (3.14159 * k * k);
    let f = 0.02 + 0.98 * pow(1.0 - max(dot(v, h), 0.0), 5.0);
    return d * f / max(4.0 * max(dot(n, v), 0.05), 1e-3);
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let q = fowlr_mesh.params[1];
    let k = fowlr_mesh.params[2];
    let sky = fowlr_mesh.params[3].rgb;
    let temp = fowlr_mesh.params[3].w;
    // The kind, plus 16 when the planet has rings.
    let kind = u32(k.x) & 15u;
    let ringed = u32(k.x) >= 16u;
    let seed = u32(k.y);
    let strength = k.w;
    let time = cam_time();
    let centre = p0.xyz;
    let radius = p0.w;

    // World directions about the planet's centre, and the same in the planet's own frame.
    let wn = normalize(in.world_position - centre);
    let l = normalize(fowlr_view.numbers[5].xyz - centre);
    let v = normalize(-in.world_position);
    let on = qrot(q, wn);
    let lo = qrot(q, l);
    let vo = qrot(q, v);
    // The eye adapts to the star it is near: its colour, at a steady brightness.
    let sunlight = fowlr_view.numbers[6].rgb * PLANET_LIGHT;

    let s = surface(kind, on, seed, k.z, time, temp);
    let giant = kind == 7u || kind == 8u;

    // Relief: bend the normal down the slope of the land.
    var nrm = on;
    if (!giant && s.wet < 0.5) {
        let eps = 0.0012;
        let t1 = normalize(cross(on, vec3<f32>(0.0, 1.0, 0.001)));
        let t2 = cross(on, t1);
        let h0 = relief_height(kind, on, seed);
        let h1 = relief_height(kind, normalize(on + t1 * eps), seed);
        let h2 = relief_height(kind, normalize(on + t2 * eps), seed);
        let slope = (t1 * (h1 - h0) + t2 * (h2 - h0)) / eps;
        nrm = normalize(on - slope * RELIEF);
    }

    let air = air_for(sky, strength, kind);
    // Starlight reaching the ground, reddened through the air near the terminator.
    let to_star = exp(-air_extinction(air, air_depth_to_star(wn * 1.0005, l)));
    let ndl_sphere = dot(on, lo);
    let day = smoothstep(-0.04, 0.06, ndl_sphere);
    let diffuse = max(dot(nrm, lo), 0.0) * day;
    // Light from the sky dome on the day side, and faint starlight on the night side.
    let sky_light = air.beta_r * ATMO_H_R * sunlight * 0.5 * smoothstep(-0.3, 0.25, ndl_sphere);
    let night_light = vec3<f32>(0.004, 0.005, 0.008);

    // Cloud shadows, cast a little way from the clouds, away from the star.
    var shade = 1.0;
    if (s.cloud > 0.0 || kind == 0u || kind == 1u || kind == 3u || kind == 5u) {
        shade = 1.0 - 0.65 * clouds(kind, normalize(on + lo * 0.015), seed, time);
    }

    if (ringed) {
        shade *= ring_shadow(on, lo, seed);
    }
    var color = s.albedo * (sunlight * to_star * diffuse * shade + sky_light + night_light);
    // The sea: a broad glint, sharper where the water is calm.
    if (s.wet > 0.0) {
        let spec = sea_glint(on, lo, vo, mix(0.22, 0.09, s.wet)) * max(ndl_sphere, 0.0);
        color += sunlight * to_star * spec * s.wet * shade * 0.6;
    }
    // Clouds over everything, lit from above with light that wraps past the terminator.
    let cloud_lit = sunlight * to_star * clamp((ndl_sphere + 0.12) / 1.12, 0.0, 1.0);
    color = mix(color, vec3<f32>(0.92, 0.94, 0.97) * (cloud_lit + sky_light + night_light), s.cloud);

    // What glows by itself: lava always, cities only once the sun has set.
    color += s.glow;
    color += s.lights * (1.0 - smoothstep(-0.12, 0.04, ndl_sphere)) * (1.0 - s.cloud * 0.85);

    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
