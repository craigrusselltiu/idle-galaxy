// The sky everywhere: the galaxy volume, then faint background stars in what it leaves.
#include "cam"
#include "galaxy"

// One layer of background stars on a cube-map grid of `cells` per face.
fn star_layer(rd: vec3<f32>, cells: f32, salt: u32, density: f32, gain: f32) -> vec3<f32> {
    let a = abs(rd);
    var face: u32;
    var uv: vec2<f32>;
    if (a.x >= a.y && a.x >= a.z) {
        face = select(1u, 0u, rd.x > 0.0);
        uv = rd.zy / a.x;
    } else if (a.y >= a.z) {
        face = select(3u, 2u, rd.y > 0.0);
        uv = rd.xz / a.y;
    } else {
        face = select(5u, 4u, rd.z > 0.0);
        uv = rd.xy / a.z;
    }
    let g = (uv * 0.5 + 0.5) * cells;
    let base = floor(g);
    // Pixels per grid cell: a face spans about 90 degrees.
    let cell_px = (1.5707963 / cells) / cam_pixel_angle();
    var light = vec3<f32>(0.0);
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let c = base + vec2<f32>(f32(i), f32(j));
            let id = vec2<u32>(vec2<i32>(c));
            let h = pcg(id.x + pcg(id.y + pcg(face * 7919u + salt)));
            let h2 = pcg(h);
            let h3 = pcg(h2);
            if (f32(h & 0xffffu) / 65535.0 > density) {
                continue;
            }
            let at = c + vec2<f32>(0.15 + 0.7 * f32(h2 & 0xffffu) / 65535.0, 0.15 + 0.7 * f32(h2 >> 16u) / 65535.0);
            let d_px = length(g - at) * cell_px;
            let mag = pow(f32(h3 & 0xffffu) / 65535.0, 9.0);
            let t = f32(h3 >> 16u) / 65535.0;
            let tint = mix(vec3<f32>(1.0, 0.72, 0.5), vec3<f32>(0.7, 0.82, 1.0), t);
            light += tint * (0.012 + mag * 2.5) * gain * exp(-d_px * d_px * 1.1);
        }
    }
    return light;
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let px = in.position.xy;
    let rd = cam_ray(px);
    let eye = cam_eye();
    // Interleaved gradient noise: well spread step offsets with no visible pattern.
    let jitter = fract(52.9829189 * fract(dot(px, vec2<f32>(0.06711056, 0.00583715))));
    let g = galaxy_light(eye, rd, jitter, 80);

    // numbers[4].y: the eye's adaptation; inside the disc the band stays faint.
    var light = g.rgb * 0.38 * fowlr_view.numbers[4].y;
    // Background stars and a faint cosmic glow, dimmed where the galaxy's dust hides them.
    let stars = star_layer(rd, 300.0, 3u, 0.22, 0.5) + star_layer(rd, 90.0, 5u, 0.3, 1.0);
    light += stars * g.a;
    light += vec3<f32>(0.0025, 0.003, 0.005) * g.a;
    return vec4<f32>(finish(light, cam_exposure(), px), 1.0);
}
