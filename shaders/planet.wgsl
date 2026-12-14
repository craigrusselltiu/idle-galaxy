// A world seen from space. The view's numbers rows 5 and 6 hold its star.
// params: 0 centre (eye-relative) and radius, 1 the rotation into its own frame (quaternion),
// 2 kind (plus 16 with rings), seed, sea fraction, atmosphere, 3 sky colour and its radius on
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
    let ringed = u32(k.x) >= 16u;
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

    let s = world(kind, on, seed, k.z, time, octaves);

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
        nrm = normalize(on - slope * 0.09 * (1.0 - s.wet));
    }

    let ndl = dot(on, lo);
    let day = smoothstep(-0.1, 0.18, ndl);
    let lit = max(dot(nrm, lo), 0.0);
    // A soft step at the terminator keeps the day side bright and the shape graphic.
    let diffuse = mix(lit, smoothstep(0.0, 0.45, lit), 0.4) * day;
    var shade = 1.0;
    if (ringed) {
        shade = ring_shadow(on, lo, seed);
    }
    let night = vec3<f32>(0.012, 0.016, 0.03);
    var color = s.albedo * (sunlight * diffuse * shade + night);
    let glint = pow(max(dot(reflect(-lo, on), vo), 0.0), 48.0) * s.wet * day;
    color += sunlight * glint * 0.5;
    let wrap = clamp((ndl + 0.15) / 1.15, 0.0, 1.0);
    color = mix(color, vec3<f32>(0.93, 0.95, 0.98) * (sunlight * wrap * shade + night), s.cloud);
    color += s.glow;

    // The air: a rim of sky colour that brightens toward the limb on the day side.
    let rim = pow(1.0 - max(dot(wn, v), 0.0), 2.6);
    color += sky * sunlight * rim * air * (0.08 + 0.92 * wrap) * 0.55;
    // A warm line along the terminator where the light comes in low.
    color += vec3<f32>(1.0, 0.42, 0.18) * sunlight * air * (1.0 - smoothstep(0.0, 0.16, abs(ndl))) * 0.035;

    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
