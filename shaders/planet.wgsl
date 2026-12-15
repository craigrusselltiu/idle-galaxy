// A world seen from space. The view's numbers rows 5 and 6 hold its star.
// params: 0 centre (eye-relative) and radius, 1 the rotation into its own frame (quaternion),
// 2 kind (plus 16 with rings, plus 32 when someone lives there, whose towns light its
// night, plus a fraction for how far its clouds have parted), seed, sea fraction,
// atmosphere, 3 sky colour and its radius on
// screen in pixels, which sets how much detail is worth drawing.
#include "cam"
#include "color"
#include "world"
#include "rings"

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let q = fowlr_mesh.params[1];
    let k = fowlr_mesh.params[2];
    let sky = fowlr_mesh.params[3].rgb;
    let kind = u32(k.x) & 15u;
    let ringed = (u32(k.x) & 16u) != 0u;
    let lived = (u32(k.x) & 32u) != 0u;
    let seed = u32(k.y);
    let air = k.w;
    let time = cam_time();
    let centre = p0.xyz;
    let octaves = i32(clamp(log2(max(fowlr_mesh.params[3].w, 1.0) / 10.0) + 2.0, 2.0, 6.0));

    let wn = normalize(in.world_position - centre);
    let l = normalize(fowlr_view.numbers[5].xyz - centre);
    let v = normalize(-in.world_position);
    let on = qrot(q, wn);
    let lo = qrot(q, l);
    let vo = qrot(q, v);
    let sunlight = fowlr_view.numbers[6].rgb * PLANET_LIGHT;

    var s = world(kind, on, seed, k.z, time, octaves);
    // The clouds part for a building carried to its place and for an eye come down under them.
    let clear = clamp(fract(k.x) / 0.9, 0.0, 1.0);
    s.cloud *= 1.0 - clear;
    // Up close the ground has a finer grain than a world seen whole.
    let closeup = 1.0 - smoothstep(0.0004, 0.002, length(in.world_position) * cam_pixel_angle() / p0.w);
    if (closeup > 0.0 && kind < 7u && kind != 5u) {
        let fine = fbm3(on * 150.0, 3, seed + 53u) + 0.4 * vnoise3(on * 900.0, seed + 57u) - 0.7;
        s.albedo *= 1.0 + fine * closeup * (0.15 + 0.45 * s.land);
    }

    // Relief on rocky worlds: bend the normal down the slope of the land.
    var nrm = on;
    if (kind < 7u && kind != 5u && octaves >= 3) {
        let eps = 0.004;
        let t1 = normalize(cross(on, vec3<f32>(0.0, 1.0, 0.001)));
        let t2 = cross(on, t1);
        let h0 = world_height(on, seed, 3);
        let h1 = world_height(normalize(on + t1 * eps), seed, 3);
        let h2 = world_height(normalize(on + t2 * eps), seed, 3);
        let slope = (t1 * (h1 - h0) + t2 * (h2 - h0)) / eps;
        nrm = normalize(on - slope * 0.16 * s.land);
    }

    let ndl = dot(on, lo);
    let day = smoothstep(-0.06, 0.14, ndl);
    let diffuse = max(dot(nrm, lo), 0.0) * day;
    var shade = 1.0;
    if (ringed) {
        shade = ring_shadow(on, lo, seed);
    }
    // Clouds throw their shadows on the ground a little way down-sun.
    if (s.cover > 0.0 && octaves >= 4) {
        shade *= 1.0 - 0.5 * world_cloud(normalize(on + lo * 0.025), seed, time, s.cover) * (1.0 - s.cloud) * (1.0 - clear);
    }
    let night = vec3<f32>(0.006, 0.009, 0.018);
    var color = s.albedo * (sunlight * diffuse * shade + night);
    // The sun on the sea: a hard glint in a wide sheen.
    let gleam = max(dot(reflect(-lo, on), vo), 0.0);
    color += sunlight * (pow(gleam, 180.0) * 1.4 + pow(gleam, 14.0) * 0.09) * s.wet * day * shade * (1.0 - s.cloud);
    let wrap = clamp((ndl + 0.15) / 1.15, 0.0, 1.0);
    // Cloud: lit through at its edges, grey in its depths.
    let white = mix(vec3<f32>(0.88, 0.9, 0.93), vec3<f32>(0.6, 0.63, 0.68), s.cloud * s.cloud * 0.6);
    color = mix(color, white * (sunlight * wrap * (0.25 + 0.75 * shade) + night), s.cloud);
    color += s.glow;
    // Towns: lights on the night side, gathered where the land is low.
    if (lived && octaves >= 3) {
        let town = smoothstep(0.52, 0.7, fbm3(on * 6.0 + vec3<f32>(2.0), 3, seed + 43u)) * smoothstep(0.5, 0.82, vnoise3(on * 46.0, seed + 41u));
        color += vec3<f32>(1.6, 1.05, 0.5) * town * s.land * (1.0 - day) * (1.0 - 0.85 * s.cloud);
    }

    // The air: haze that thickens toward the limb, and its blue thrown back at the eye. Seen
    // from the ground there is little of it before what is near.
    let rim = pow(1.0 - max(dot(wn, v), 0.0), 3.0) * clamp(length(in.world_position) / (p0.w * 0.3), 0.0, 1.0);
    color = mix(color, sky * sunlight * wrap * 0.5, clamp(rim * air * 0.6, 0.0, 0.8));
    color += sky * sunlight * air * wrap * 0.035;
    // A warm line along the terminator where the light comes in low.
    color += vec3<f32>(1.0, 0.4, 0.15) * sunlight * air * (1.0 - smoothstep(0.0, 0.14, abs(ndl))) * 0.03;

    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
