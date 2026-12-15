// The sky everywhere: the galaxy's glow, then faint background stars in what it leaves,
// twinkling, and now and then a shooting star.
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
    // A star keeps well inside its own cell, so no neighbour's light reaches this pixel.
    let id = vec2<u32>(vec2<i32>(base));
    let h = pcg(id.x + pcg(id.y + pcg(face * 7919u + salt)));
    if (f32(h & 0xffffu) / 65535.0 > density) {
        return vec3<f32>(0.0);
    }
    let h2 = pcg(h);
    let h3 = pcg(h2);
    let at = base + vec2<f32>(0.28 + 0.44 * f32(h2 & 0xffffu) / 65535.0, 0.28 + 0.44 * f32(h2 >> 16u) / 65535.0);
    let d_px = length(g - at) * cell_px;
    let mag = pow(f32(h3 & 0xffffu) / 65535.0, 9.0);
    let t = f32(h3 >> 16u) / 65535.0;
    let tint = mix(vec3<f32>(1.0, 0.72, 0.5), vec3<f32>(0.7, 0.82, 1.0), t);
    let wink = 0.72 + 0.42 * sin(cam_time() * (1.2 + 3.5 * t) + f32(h3 & 255u));
    return tint * (0.012 + mag * 2.5) * gain * exp(-d_px * d_px * 1.1) * wink;
}

fn any_way(h: u32) -> vec3<f32> {
    return normalize(vec3<f32>(f32(h & 1023u), f32((h >> 10u) & 1023u), f32((h >> 20u) & 1023u)) / 511.5 - 1.0 + vec3<f32>(0.001));
}

// A shooting star: every few seconds a short streak across some patch of sky, bright at
// its head and fading behind.
fn meteor(rd: vec3<f32>, slot: u32) -> f32 {
    let period = 4.0 + 2.6 * f32(slot);
    let t = cam_time() / period + f32(slot) * 0.37;
    let k = fract(t) * period / 0.8;
    if (k > 1.0) {
        return 0.0;
    }
    let h = pcg(u32(floor(t)) * 2u + slot * 7717u + 13u);
    let start = any_way(h);
    let dir = normalize(cross(start, any_way(pcg(h))));
    if (dot(rd, start) < 0.8) {
        return 0.0;
    }
    let behind = k * 0.34 - dot(rd, dir);
    if (behind < 0.0 || behind > 0.14) {
        return 0.0;
    }
    let off = dot(rd, cross(dir, start)) / (cam_pixel_angle() * 1.3);
    return exp(-off * off) * pow(1.0 - behind / 0.14, 2.0) * sin(k * 3.14159) * 2.2;
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let px = in.position.xy;
    let rd = cam_ray(px);
    let stars = star_layer(rd, 150.0, 3u, 0.07, 0.4) + star_layer(rd, 48.0, 5u, 0.16, 1.0) + vec3<f32>(1.0, 0.93, 0.8) * (meteor(rd, 0u) + meteor(rd, 1u) + meteor(rd, 2u));
    // numbers[4].z: 0 reads the kept panorama (image2), 1 marches the galaxy afresh, which
    // only the views from outside it need.
    if (fowlr_view.numbers[4].z < 0.5) {
        let uv = vec2<f32>(atan2(rd.x, rd.z) / 6.2831853 + 0.5, 0.5 - asin(clamp(rd.y, -1.0, 1.0)) / 3.14159265);
        let kept = textureSampleLevel(image2, image2_sampler, uv, 0.0);
        let add = vec3<f32>(1.0) - exp(-stars * cam_exposure() * 1.6);
        return vec4<f32>(kept.rgb + add * kept.a, 1.0);
    }
    // Interleaved gradient noise: well spread step offsets with no visible pattern.
    let jitter = fract(52.9829189 * fract(dot(px, vec2<f32>(0.06711056, 0.00583715))));
    let g = galaxy_light(cam_eye(), rd, jitter, 56);
    // numbers[4].y: the eye's adaptation; inside the disc the band stays faint.
    var light = g.rgb * 0.38 * fowlr_view.numbers[4].y;
    light += stars * g.a;
    light += vec3<f32>(0.0025, 0.003, 0.005) * g.a;
    return vec4<f32>(finish(light, cam_exposure(), px), 1.0);
}
