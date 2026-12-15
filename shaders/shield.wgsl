// A colony's shield: a dome of light cells that flares where it is struck.
// params: 0 colour and strength (0 to 1), 1 flare (0 to 1), time, how far outside the dome the
// eye is (0 inside, 1 well clear).
#include "cam"
#include "color"

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let p1 = fowlr_mesh.params[1];
    if (in.uv.y > 0.5) {
        discard;
    }
    let n = normalize(in.normal);
    let v = normalize(-in.world_position);
    let facing = abs(dot(n, v));
    let rim = pow(1.0 - facing, 2.2);
    // Cells: a skewed grid over the dome.
    let g = vec2<f32>(in.uv.x * 36.0 + in.uv.y * 18.0, in.uv.y * 30.0);
    let cell = abs(fract(g) - 0.5);
    let lines = smoothstep(0.42, 0.5, max(cell.x, cell.y));
    let sweep = 0.5 + 0.5 * sin(in.uv.y * 40.0 - p1.y * 2.0);
    let a = (rim * (0.25 + 0.3 * p1.z) + lines * (0.1 + 0.12 * sweep) * (0.15 + 0.85 * p1.z) + 0.02) * (0.35 + 0.65 * p0.w) * (0.4 + 0.6 * p1.z) * 0.22 + p1.x * (0.25 + lines * 0.6);
    let light = p0.rgb * a * 2.2;
    return vec4<f32>(vec3<f32>(1.0) - exp(-light * cam_exposure()), 0.0);
}
