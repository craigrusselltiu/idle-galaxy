// A planet's rings, on a flat annulus in its equatorial plane.
// params: 0 centre (eye-relative) and planet radius, 1 inverse spin (quaternion),
// 2 colour and seed.
#include "cam"
#include "color"
#include "planet"
#include "atmosphere"
#include "rings"

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let centre = p0.xyz;
    let radius = p0.w;
    let q = fowlr_mesh.params[1];
    let tint = fowlr_mesh.params[2].rgb;
    let seed = u32(fowlr_mesh.params[2].w);

    // The point in the planet's frame, in planet radii.
    let p = qrot(q, (in.world_position - centre) / radius);
    let r = length(p.xz);
    let u = (r - RING_INNER) / (RING_OUTER - RING_INNER);
    let density = ring_density(u, seed);
    if (density <= 0.002) {
        discard;
    }
    let l = qrot(q, normalize(fowlr_view.numbers[5].xyz - centre));
    let v = qrot(q, normalize(-in.world_position));
    let sunlight = fowlr_view.numbers[6].rgb * PLANET_LIGHT;

    // In the planet's shadow?
    let b = dot(p, l);
    let lit = select(1.0, smoothstep(0.97, 1.0, length(p - b * l)), b < 0.0);
    // Seen from the lit face the ice reflects; from the far face, thin parts let light through
    // and glow brighter toward the star.
    let same_side = sign(l.y) == sign(v.y);
    let incidence = abs(l.y);
    let forward = pow(max(dot(-v, l), 0.0), 6.0);
    var bright = 0.25 + 0.75 * sqrt(incidence);
    if (!same_side) {
        bright = (1.0 - density) * 0.9 * (0.3 + 2.5 * forward);
    }
    let grain = 0.85 + 0.3 * ring_noise(u * 420.0, seed + 9u);
    let color = tint * grain * sunlight * bright * lit * 0.55;
    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), density * 0.92);
}
