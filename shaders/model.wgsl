// Buildings, troops and ships (crates/galaxy_core/src/models.rs): painted plate, metal,
// concrete and glass, textured from where a point lies on its face, lit by the sun under the
// colony's shadows and by the sky.
// uv is where the point lies on its face, in the model's units. The corner colour holds
// r the paint, packed (seven bits a channel of its square root); g the height in the model,
// 0 to 1, or for light how strong it is there; b what the face is (whole part: 0 plain,
// 1 the owner's colour, 2 glowing, 3 glowing in the owner's colour; fraction: gloss);
// a what it is made of (whole part: 0 paint, 1 metal, 2 concrete, 3 glass, 4 living;
// fraction: shade of the ground it stands on), or for a glowing face how its light plays.
// params: 0 owner's colour and a white flash (0 to 1); 1 how far it has risen (1 is built),
// glow gain, dimming (1 is full light), and which part this is (0 surfaces, 1 glass,
// 2 light); 2 which way is up for the model, and 1 if it stands on a colony (whose sun
// sets), 2 if that colony is the one under the shadow map.
// numbers: 5 the star (eye-relative) and 6 its colour; 7.x is 1 for interface thumbnails,
// which are lit from a fixed direction in row 5; the rest of 7 and 9 to 12 as lib/shadow.
#include "cam"
#include "color"
#include "shadow"

// How bright a light is at time t: steady, breathing, blinking or running (models.rs).
fn play(code: f32, t: f32) -> f32 {
    let kind = floor(code);
    let phase = fract(code);
    if (kind < 0.5) {
        return 1.0;
    }
    if (kind < 1.5) {
        return 0.72 + 0.28 * sin(t * 2.2 + phase * 6.2832);
    }
    if (kind < 2.5) {
        return 0.08 + 1.6 * pow(max(sin(t * 2.6 + phase * 6.2832), 0.0), 16.0);
    }
    return 0.15 + 1.5 * pow(1.0 - fract(t * 0.7 - phase), 5.0);
}

fn paint_of(v: f32) -> vec3<f32> {
    let q = u32(v + 0.5);
    let c = vec3<f32>(f32(q & 127u), f32((q >> 7u) & 127u), f32((q >> 14u) & 127u)) / 127.0;
    return c * c;
}

// Plates in staggered rows: x the seam between them, y a number for each plate, z its rivets.
fn plates(uv: vec2<f32>, cell: vec2<f32>, w: f32, aa: f32) -> vec3<f32> {
    let row = floor(uv.y / cell.y);
    let q = vec2<f32>(uv.x / cell.x + 0.5 * (row - 2.0 * floor(row * 0.5)), uv.y / cell.y);
    let f = (0.5 - abs(fract(q) - 0.5)) * cell;
    let seam = (1.0 - smoothstep(w, w + aa, min(f.x, f.y))) * clamp(2.0 * w / aa, 0.0, 1.0);
    let rivet = (1.0 - smoothstep(0.009, 0.009 + aa, length(f - vec2<f32>(0.04)))) * clamp(0.012 / aa, 0.0, 1.0);
    return vec3<f32>(seam, cell2(i32(floor(q.x)), i32(row), 5u), rivet);
}

// What the sky and the ground give from the direction d: a colony's sky by day, or space.
fn surround(d: vec3<f32>, up: vec3<f32>, day: f32, colony: f32) -> vec3<f32> {
    let y = dot(d, up);
    let sky = mix(vec3<f32>(0.2, 0.235, 0.29), vec3<f32>(0.065, 0.115, 0.24), smoothstep(0.0, 0.85, y));
    let land = mix(vec3<f32>(0.085, 0.076, 0.066) * day, sky, smoothstep(-0.2, 0.1, y));
    let space = vec3<f32>(0.075, 0.09, 0.13) * (0.75 + 0.25 * y);
    return mix(space, land * (0.3 + 0.7 * day), colony);
}

fn mesh(in: MeshInput) -> vec4<f32> {
    let p0 = fowlr_mesh.params[0];
    let p1 = fowlr_mesh.params[1];
    let p2 = fowlr_mesh.params[2];
    let part = p1.w;
    let rise = p1.x;
    let height = in.color.g;
    let flag = floor(in.color.b + 0.001);
    let gloss = fract(in.color.b);
    let glows = flag > 1.5;
    let surf = floor(in.color.a + 0.001);
    let dark = clamp((fract(in.color.a) - 0.05) / 0.9, 0.0, 1.0);

    // The texture, worked out before anything is thrown away: derivatives need every pixel.
    let uv = in.uv;
    let aa = max(fwidth(uv.x), fwidth(uv.y)) + 1e-5;
    let mid = clamp(0.06 / aa, 0.0, 1.0);
    let fine = clamp(0.015 / aa, 0.0, 1.0);
    let n0 = normalize(in.normal);
    let grime = fbm2(uv * 4.3, 3u, 3u);
    var tone = 0.88;
    var rough = 1.0 - gloss;
    var seam = 0.0;
    var relief = 0.0;
    var metal = 0.0;
    if (surf < 0.5) {
        // Painted plate: seams, a shade to each plate, grime, and streaks down its sides.
        let pl = plates(uv, vec2<f32>(0.64, 0.37), 0.006, aa);
        let side = 1.0 - abs(dot(n0, p2.xyz));
        let streak = smoothstep(0.55, 0.95, vnoise2(vec2<f32>(uv.x * 17.0, uv.y * 1.2), 9u));
        tone *= (1.0 + (pl.y - 0.5) * 0.12 * mid) * (1.0 - (0.3 * (grime - 0.5) + 0.16 * streak * side) * mid);
        seam = pl.x;
        relief = pl.z * 0.004 - seam * 0.007;
        rough += (grime - 0.5) * 0.2;
    } else if (surf < 1.5) {
        // Metal: brushed along its length, plated and riveted.
        let pl = plates(uv, vec2<f32>(0.9, 0.5), 0.005, aa);
        let brush = vnoise2(vec2<f32>(uv.x * 7.0, uv.y * 90.0), 4u) - 0.5;
        tone *= (1.0 + (pl.y - 0.5) * 0.1 * mid) * (1.0 + 0.1 * brush * fine) * (1.0 - 0.24 * (grime - 0.5) * mid);
        seam = pl.x;
        relief = pl.z * 0.004 - seam * 0.006;
        rough = clamp(rough + (0.2 * brush * fine + 0.25 * (grime - 0.5)), 0.12, 1.0);
        metal = 0.9;
    } else if (surf < 2.5) {
        // Concrete: speckled and stained, poured in slabs.
        let pl = plates(uv, vec2<f32>(1.15, 1.15), 0.008, aa);
        let speck = vnoise2(uv * 75.0, 6u) - 0.5;
        tone *= (1.0 + 0.2 * speck * fine) * (1.0 - 0.42 * (grime - 0.5) * mid) * (1.0 + (pl.y - 0.5) * 0.08 * mid);
        seam = pl.x;
        relief = speck * 0.0015 * fine - seam * 0.008;
        rough = 0.92;
    } else if (surf > 3.5) {
        // Living things: mottled.
        tone = 1.0 + (fbm2(uv * 11.0, 3u, 8u) - 0.5) * 0.75 * mid;
        rough = 0.9;
    }
    // The relief bends the light: the slope of its height across the screen, laid on the face.
    let dpx = dpdx(in.world_position);
    let dpy = dpdy(in.world_position);
    let dux = dpdx(uv);
    let duy = dpdy(uv);
    let scale = sqrt((dot(dpx, dpx) + dot(dpy, dpy)) / max(dot(dux, dux) + dot(duy, duy), 1e-12));
    let lift = relief * scale * fine;
    let r1 = cross(dpy, n0);
    let r2 = cross(n0, dpx);
    let det = dot(dpx, r1);
    let slope = (dpdx(lift) * r1 + dpdy(lift) * r2) * sign(det);
    let n = normalize(abs(det) * n0 - slope);

    if (part < 1.5 && height > rise) {
        discard;
    }
    let team = flag > 0.5 && (flag < 1.5 || flag > 2.5);
    var base = paint_of(in.color.r);
    if (team) {
        // Paint, not light: the owner's colour a little duller than its lamps.
        base *= mix(vec3<f32>(dot(p0.rgb, vec3<f32>(0.3, 0.5, 0.2))), p0.rgb, 0.9) * 0.48;
    }
    let thumb = fowlr_view.numbers[7].x > 0.5;
    var l = normalize(fowlr_view.numbers[5].xyz - in.world_position);
    var v = normalize(-in.world_position);
    if (thumb) {
        l = normalize(fowlr_view.numbers[5].xyz);
        v = vec3<f32>(0.0, 0.0, 1.0);
    }
    let t = cam_time();
    if (part > 1.5) {
        // Light: brightest where it is seen square on, so a ball of it is a soft glow.
        let k = height * pow(abs(dot(n0, v)), 3.0) * play(in.color.a, t) * p1.y * 0.4;
        return vec4<f32>(tonemap(base * k * cam_exposure()), 1.0);
    }
    if (glows) {
        var lamp = base * (2.8 * p1.y * play(in.color.a, t) * p1.z * p1.z);
        lamp = mix(lamp, vec3<f32>(3.5), p0.w);
        return vec4<f32>(finish(lamp, cam_exposure(), in.position.xy), 1.0);
    }

    let sun = fowlr_view.numbers[6].rgb * 1.75;
    let up = p2.xyz;
    let colony = min(p2.w, 1.0);
    let day = mix(1.0, smoothstep(-0.08, 0.22, dot(up, l)), colony);
    var shadow = 1.0;
    if (p2.w > 1.5) {
        shadow = sun_shadow(in.world_position, n0);
    }
    let ndl = max(dot(n, l), 0.0);
    let ndv = max(dot(n, v), 0.02);
    let direct = ndl * day * shadow;
    base *= tone * (1.0 - 0.5 * seam);
    let f0 = mix(vec3<f32>(0.04), base, metal);
    let matte = base * (1.0 - metal);
    // The sun's glint off a rough or a polished face.
    let h = normalize(l + v);
    let a = max(rough * rough, 0.02);
    let ndh = max(dot(n, h), 0.0);
    let lobe = ndh * ndh * (a * a - 1.0) + 1.0;
    let spread = a * a / (lobe * lobe);
    let seen = 0.5 / max(mix(2.0 * ndl * ndv, ndl + ndv, a), 0.02);
    let edge = pow(1.0 - max(dot(v, h), 0.0), 5.0);
    let glint = min(spread * seen, 30.0) * (f0 + (vec3<f32>(1.0) - f0) * edge) * direct;
    // The sky's light, less in the corners, and its picture in whatever shines.
    let nook = (1.0 - 0.5 * dark) * (1.0 - 0.45 * seam) * (0.84 + 0.16 * height);
    let around = surround(n, up, day, colony) * nook;
    let mirror = surround(mix(reflect(-v, n), n, rough * rough), up, day, colony) * nook;
    let sheen = f0 + (max(vec3<f32>(1.0 - rough), f0) - f0) * pow(1.0 - ndv, 5.0);

    if (part > 0.5) {
        // Glass: mostly what is behind it, with the sky along its edges and the sun's glint.
        let rim = pow(1.0 - ndv, 4.0);
        let glass = (base * sun * (direct * 0.4 + around) + sun * glint + sun * mirror * (0.6 + 2.4 * rim)) * p1.z;
        let cover = clamp(0.16 + 0.62 * rim + glint.g, 0.0, 0.95);
        return vec4<f32>(finish(glass, cam_exposure(), in.position.xy), cover);
    }

    var color = matte * sun * (direct + around * 1.5) + sun * glint + sun * mirror * sheen * (1.0 + 1.5 * metal);
    // By night a colony's own lamps light it from below.
    color += base * vec3<f32>(1.0, 0.7, 0.42) * ((1.0 - day) * colony * 0.5 * pow(1.0 - height, 2.0) * (0.7 - 0.3 * dot(n, up)));
    color *= p1.z;
    // The edge that construction rises along burns in the owner's colour.
    if (rise < 1.0) {
        color += p0.rgb * smoothstep(rise - 0.07, rise, height) * 5.0;
    }
    color = mix(color, vec3<f32>(3.5), p0.w);
    return vec4<f32>(finish(color, cam_exposure(), in.position.xy), 1.0);
}
