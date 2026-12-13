//! Point lights drawn as quads that face the screen. Fowlr gives game meshes a fixed vertex
//! stage, so the quads are built here in clip space every frame: never smaller than a pixel
//! (no shimmer), and dimmed as they shrink so their light stays the same.

use crate::galaxy::GalaxyStar;

/// Settings for one batch.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Eye position, same units as the stars.
    pub eye: [f64; 3],
    /// Column-major world-to-clip matrix for positions relative to the eye.
    pub view_projection: [f32; 16],
    /// Canvas size in pixels.
    pub px: [f32; 2],
    /// Distance at which a star shows its own brightness.
    pub reference: f32,
    /// Overall gain.
    pub gain: f32,
    /// Stars nearer than this fade out (another pass draws them up close).
    pub near_fade: f32,
}

/// Appends a quad per visible star to `out`. Each vertex is the twelve floats of a Fowlr
/// `MeshVertex`: position (clip space, w = 1), normal, uv, colour. Returns the quad count.
pub fn build(stars: &[GalaxyStar], s: &Settings, out: &mut Vec<[f32; 12]>) -> usize {
    let m = &s.view_projection;
    let mut quads = 0;
    let (hx, hy) = (2.0 / s.px[0], 2.0 / s.px[1]);
    let ref2 = s.reference * s.reference;
    for star in stars {
        let x = (star.pos[0] as f64 - s.eye[0]) as f32;
        let y = (star.pos[1] as f64 - s.eye[1]) as f32;
        let z = (star.pos[2] as f64 - s.eye[2]) as f32;
        let w = m[3] * x + m[7] * y + m[11] * z + m[15];
        if w <= 1e-6 {
            continue;
        }
        let cx = (m[0] * x + m[4] * y + m[8] * z + m[12]) / w;
        let cy = (m[1] * x + m[5] * y + m[9] * z + m[13]) / w;
        if cx.abs() > 1.05 || cy.abs() > 1.05 {
            continue;
        }
        let d2 = x * x + y * y + z * z;
        let fade = if s.near_fade > 0.0 {
            ((d2.sqrt() - s.near_fade) / s.near_fade).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let flux = (star.bright * s.gain * ref2 / d2.max(1e-12)).min(6.0) * fade;
        if flux < 0.004 {
            continue;
        }
        // Radius in pixels grows slowly with brightness; light is spread over the area.
        let radius = 1.35 + 0.45 * flux.min(16.0).sqrt();
        let energy = flux * (1.35 * 1.35) / (radius * radius) * 3.0;
        let color = [star.color[0] * energy, star.color[1] * energy, star.color[2] * energy, 1.0];
        let (rx, ry) = (radius * hx, radius * hy);
        for (ox, oy, u, v) in [(-1.0, -1.0, 0.0, 1.0), (1.0, -1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 0.0), (-1.0, 1.0, 0.0, 0.0)] {
            out.push([
                cx + ox * rx,
                cy + oy * ry,
                0.0,
                0.0,
                0.0,
                1.0,
                u,
                v,
                color[0],
                color[1],
                color[2],
                color[3],
            ]);
        }
        quads += 1;
    }
    quads
}

/// Indices for `quads` quads laid out as `build` writes them.
pub fn indices(quads: usize) -> Vec<u32> {
    let mut out = Vec::with_capacity(quads * 6);
    for q in 0..quads as u32 {
        let b = q * 4;
        out.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    out
}
