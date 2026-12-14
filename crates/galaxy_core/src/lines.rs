//! Lines of constant pixel width (orbits, trails), built as ribbons in clip space. Each corner
//! keeps its true depth, so bodies in front of a line hide it.

/// Appends a ribbon through `points` (eye-relative positions) to `verts` and `indices`.
/// `alpha(i)` scales each point's colour; `uv.x` runs along the line from 0 to 1, `uv.y` across.
pub fn ribbon(
    points: &[[f32; 3]],
    color: [f32; 4],
    alpha: impl Fn(usize) -> f32,
    view_projection: &[f32; 16],
    px: [f32; 2],
    width_px: f32,
    verts: &mut Vec<[f32; 12]>,
    indices: &mut Vec<u32>,
) {
    let m = view_projection;
    let clip = |p: &[f32; 3]| -> [f32; 4] {
        let (x, y, z) = (p[0], p[1], p[2]);
        [
            m[0] * x + m[4] * y + m[8] * z + m[12],
            m[1] * x + m[5] * y + m[9] * z + m[13],
            m[2] * x + m[6] * y + m[10] * z + m[14],
            m[3] * x + m[7] * y + m[11] * z + m[15],
        ]
    };
    let n = points.len();
    if n < 2 {
        return;
    }
    let half = [width_px / px[0], width_px / px[1]];
    for i in 0..n - 1 {
        let a = clip(&points[i]);
        let b = clip(&points[i + 1]);
        if a[3] <= 1e-6 || b[3] <= 1e-6 {
            continue;
        }
        let (ax, ay, az) = (a[0] / a[3], a[1] / a[3], a[2] / a[3]);
        let (bx, by, bz) = (b[0] / b[3], b[1] / b[3], b[2] / b[3]);
        if (ax.abs() > 1.5 && bx.abs() > 1.5 && ax.signum() == bx.signum())
            || (ay.abs() > 1.5 && by.abs() > 1.5 && ay.signum() == by.signum())
        {
            continue;
        }
        // Perpendicular in pixels, converted back to clip units.
        let (dx, dy) = ((bx - ax) * px[0], (by - ay) * px[1]);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (nx, ny) = (-dy / len * half[0], dx / len * half[1]);
        let base = verts.len() as u32;
        let (ta, tb) = (i as f32 / (n - 1) as f32, (i + 1) as f32 / (n - 1) as f32);
        let (ka, kb) = (alpha(i), alpha(i + 1));
        let col = |k: f32| [color[0] * k, color[1] * k, color[2] * k, color[3]];
        for (x, y, z, u, v, c) in [
            (ax - nx, ay - ny, az, ta, 0.0, col(ka)),
            (ax + nx, ay + ny, az, ta, 1.0, col(ka)),
            (bx + nx, by + ny, bz, tb, 1.0, col(kb)),
            (bx - nx, by - ny, bz, tb, 0.0, col(kb)),
        ] {
            verts.push([x, y, z.clamp(0.0, 1.0), 0.0, 0.0, 1.0, u, v, c[0], c[1], c[2], c[3]]);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}
