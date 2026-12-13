// Interface shapes on quads, drawn with signed distances so edges stay crisp at any size.
// params: 0 size (w, h, interface units), corner radius, shape (0 panel, 1 ring, 2 glow dot,
// 3 progress bar); 1 fill rgba; 2 edge rgba; 3 edge width, softness, progress, time.
#include "color"

struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;

fn rounded_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn material(in: MaterialInput) -> vec4<f32> {
    let size = params.rows[0].xy;
    let radius = params.rows[0].z;
    let shape = u32(params.rows[0].w);
    let fill = params.rows[1];
    let edge = params.rows[2];
    let ew = params.rows[3].x;
    let soft = max(params.rows[3].y, 0.75);
    let p = (in.uv - 0.5) * size;
    if (shape == 1u) {
        // Ring marker: a circle outline with a faint inner fill.
        let d = abs(length(p) - (min(size.x, size.y) * 0.5 - ew)) - ew * 0.5;
        let a = 1.0 - smoothstep(-soft, soft, d);
        let inner = 1.0 - smoothstep(-soft, soft, length(p) - (min(size.x, size.y) * 0.5 - ew));
        let c = edge.rgb * edge.a * a + fill.rgb * fill.a * inner * (1.0 - a);
        return vec4<f32>(c / max(edge.a * a + fill.a * inner * (1.0 - a), 1e-4), edge.a * a + fill.a * inner * (1.0 - a));
    }
    if (shape == 2u) {
        // Soft glowing dot.
        let r = length(p) / (min(size.x, size.y) * 0.5);
        let a = exp(-r * r * 4.0) + (1.0 - smoothstep(0.18, 0.28, r));
        return vec4<f32>(fill.rgb, clamp(a, 0.0, 1.0) * fill.a);
    }
    if (shape == 3u) {
        // Progress bar: rounded track, filled to `progress` from the left.
        let d = rounded_box(p, size * 0.5, radius);
        let inside = 1.0 - smoothstep(-soft, soft, d);
        let progress = params.rows[3].z;
        let x = in.uv.x;
        let filled = 1.0 - smoothstep(progress - 0.002, progress + 0.002, x);
        let c = mix(fill, edge, filled);
        return vec4<f32>(c.rgb, c.a * inside);
    }
    // Panel: rounded rectangle, fill and a hairline edge, slightly lit from the top.
    let d = rounded_box(p, size * 0.5, radius);
    let inside = 1.0 - smoothstep(-soft, soft, d);
    let border = (1.0 - smoothstep(-soft, soft, abs(d + ew * 0.5) - ew * 0.5)) * edge.a;
    let sheen = 1.0 + 0.06 * (1.0 - in.uv.y);
    let rgb = mix(fill.rgb * sheen, edge.rgb, border / max(fill.a * inside + border, 1e-4) * step(0.001, border));
    let alpha = max(fill.a * inside, border);
    return vec4<f32>(rgb, alpha);
}
