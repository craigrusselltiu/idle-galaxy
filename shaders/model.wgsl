// Buildings, troops and ships (crates/galaxy_core/src/models.rs): flat faces lit in three
// steps. A corner colour's alpha says what the face is: 1 plain, 0.75 the owner's colour,
// 0.5 glowing, 0.25 glowing in the owner's colour. uv.y is height, 0 to 1.
// params: 0 owner's colour and a white flash (0 to 1), 1 how far it has risen (1 is built),
// glow gain, dimming (1 is full light), spare.
// numbers: 5 the star (eye-relative) and 6 its colour; 7.x is 1 for interface thumbnails,
// which are lit from a fixed direction in row 5.
#include "cam"
#include "color"

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let p1 = fowlr_mesh.params[1];
    let rise = p1.x;
    if (in.uv.y > rise) {
        discard;
    }
    let flag = in.color.a;
    let team = flag < 0.375 || (flag > 0.625 && flag < 0.875);
    let glows = flag < 0.625;
    var base = in.color.rgb;
    if (team) {
        base *= p0.rgb;
    }
    let thumb = fowlr_view.numbers[7].x > 0.5;
    let n = normalize(in.normal);
    var l = normalize(fowlr_view.numbers[5].xyz - in.world_position);
    var v = normalize(-in.world_position);
    if (thumb) {
        l = normalize(fowlr_view.numbers[5].xyz);
        v = vec3<f32>(0.0, 0.0, 1.0);
    }
    let ndl = dot(n, l);
    let band = 0.22 + 0.48 * smoothstep(-0.06, 0.06, ndl) + 0.3 * smoothstep(0.52, 0.62, ndl);
    let sun = fowlr_view.numbers[6].rgb * 2.2;
    let ground = 0.72 + 0.28 * in.uv.y;
    var color = base * (sun * band + vec3<f32>(0.03, 0.04, 0.07)) * ground * p1.z;
    color += base * sun * pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.18;
    if (glows) {
        color = base * 2.8 * p1.y;
    }
    // The edge that construction rises along burns in the owner's colour.
    if (rise < 1.0) {
        color += p0.rgb * smoothstep(rise - 0.07, rise, in.uv.y) * 5.0;
    }
    color = mix(color, vec3<f32>(3.5), p0.w);
    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
