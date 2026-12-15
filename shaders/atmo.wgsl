// A world's air, on a larger sphere drawn from its far side so that it is there from inside
// as well: a thin glow beyond the world's edge from space, and from down among its buildings
// the sky itself, deep overhead and pale at the horizon, which hides the stars by day.
// params: 0 centre (eye-relative) and the world's radius, 1 sky colour and strength.
#include "cam"
#include "color"

// How much air a line of sight passes through, in scale heights (Schuler's approximation to
// the Chapman function). `x` is the world's radius and `h` the height it starts from, both in
// scale heights; `mu` is the cosine of its angle from straight up.
fn air_depth(x: f32, h: f32, mu: f32) -> f32 {
    let c = sqrt(x + h);
    if (mu >= 0.0) {
        return c / (c * mu + 1.0) * exp(-h);
    }
    let x0 = sqrt(1.0 - mu * mu) * (x + h);
    return 2.0 * sqrt(x0) * exp(min(x - x0, 0.0)) - c / (1.0 - c * mu) * exp(-h);
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let p1 = fowlr_mesh.params[1];
    let centre = p0.xyz;
    let rd = normalize(in.world_position);
    let far = length(centre);
    let up = -centre / far;
    let high = max(far / p0.w - 1.0, 0.0);
    let mu = dot(rd, up);
    // The thin air seen edge on from space, and the deep air the eye is in once it is down.
    let thin = air_depth(1.0 / 0.026, high / 0.026, mu) * 0.065;
    let deep = air_depth(1.0 / 0.12, high / 0.12, mu) * 0.42 * (1.0 - smoothstep(0.12, 0.6, high));
    let l = normalize(fowlr_view.numbers[5].xyz - centre);
    // Lit as the sun stands where the line of sight comes nearest the ground.
    let at = normalize(rd * max(dot(centre, rd), 0.0) - centre);
    let sun = dot(at, l);
    let lit = smoothstep(-0.35, 0.3, sun);
    let toward = max(dot(rd, l), 0.0);
    // Low sun reddens the sky on its side; a long path through the air pales it.
    let dusk = (1.0 - smoothstep(0.0, 0.4, sun)) * (0.25 + 0.75 * toward * toward);
    let depth = 1.0 - exp(-deep * p1.w);
    var sky = mix(p1.rgb, vec3<f32>(1.0, 0.5, 0.24), dusk * 0.7);
    sky = mix(sky, vec3<f32>(1.0), 0.45 * depth * depth * (1.0 - dusk));
    let glare = pow(toward, 14.0) * 0.5 * depth;
    let light = fowlr_view.numbers[6].rgb * lit * (p1.rgb * thin * p1.w + sky * depth * 2.2 + vec3<f32>(glare));
    let mapped = vec3<f32>(1.0) - exp(-light * cam_exposure());
    return vec4<f32>(mapped, (1.0 - exp(-deep * p1.w * 4.0)) * lit);
}
