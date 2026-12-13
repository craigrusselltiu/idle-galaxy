// A planet's air, drawn on a sphere a little larger than the planet: the light it scatters
// toward the eye, over the sky and over the ground alike, and how much of what is behind it
// gets through (premultiplied). Integrating to the true sphere leaves no seam at the edge.
// params: 0 centre (eye-relative) and planet radius, 1 sky colour and strength, 2 kind.
#include "cam"
#include "color"
#include "atmosphere"

// Scattered light relative to lit ground: about pi for a matte surface.
const AIR_GAIN: f32 = 4.0;

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let centre = p0.xyz;
    let radius = p0.w;
    let sky = fowlr_mesh.params[1].rgb;
    let strength = fowlr_mesh.params[1].w;
    let kind = u32(fowlr_mesh.params[2].x);

    let d = normalize(in.world_position);
    let o = -centre / radius;
    let ground = sphere_hit(o, d, 1.0);
    let t_end = select(1e9, ground.x, ground.x < ground.y && ground.x > 0.0);
    let l = normalize(fowlr_view.numbers[5].xyz - centre);
    // The eye adapts to the star it is near: its colour, at a steady brightness.
    let sunlight = fowlr_view.numbers[6].rgb * PLANET_LIGHT;
    let a = air_along(o, d, t_end, l, air_for(sky, strength, kind), 12);
    let cover = 1.0 - (a.transmit.r + a.transmit.g + a.transmit.b) / 3.0;
    // No dither: it would lie over the whole shell.
    return vec4<f32>(tonemap(a.inscatter * sunlight * AIR_GAIN * cam_exposure()), cover);
}
