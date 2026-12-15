//! The buildings every world can raise.

use super::*;

pub(super) fn build(m: &mut Kit, b: usize, kind: usize) {
    match b {
        0 => command(m),
        1 => mine(m),
        2 => biodome(m),
        3 => reactor(m),
        4 => depot(m),
        5 => market(m),
        6 => barracks(m),
        7 => shipyard(m),
        8 => turret(m),
        9 => battery(m),
        10 => shield(m),
        11 => bastion(m),
        12 => arc(m),
        13 => rail(m),
        14 => frost(m),
        15 => repair(m),
        _ => specials::build(m, kind),
    }
}

/// A foundation of two steps with a light at each corner; returns the height of its top.
pub(super) fn plinth(m: &mut Kit, r: f32, n: u32) -> f32 {
    m.paint(CONCRETE);
    m.prism(0.0, 0.0, 0.0, r, r * 0.97, 0.12, n);
    m.paint(SLATE);
    m.prism(0.0, 0.12, 0.0, r * 0.9, r * 0.88, 0.1, n);
    m.round(n, |m, k| {
        m.with(Mat4::from_rotation_y(PI / n as f32), |m| {
            m.metal(IRON);
            m.chip(r * 0.93, 0.12, 0.0, 0.12, 0.07, 0.12);
            m.team_glow(RUN + k as f32 / n as f32 * 0.95);
            m.chip(r * 0.93, 0.19, 0.0, 0.07, 0.03, 0.07);
        });
    });
    0.22
}

/// A paved yard `w` by `d` with marked corners; returns the height of its top.
pub(super) fn yard(m: &mut Kit, w: f32, d: f32) -> f32 {
    m.paint(CONCRETE);
    m.slab(0.0, 0.0, 0.0, w, 0.12, d);
    m.paint(SLATE);
    m.slab(0.0, 0.12, 0.0, w - 0.2, 0.05, d - 0.2);
    for (k, (sx, sz)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].into_iter().enumerate() {
        m.paint(HAZARD);
        m.chip(sx * (w * 0.5 - 0.3), 0.17, sz * (d * 0.5 - 0.16), 0.34, 0.012, 0.07);
        m.chip(sx * (w * 0.5 - 0.16), 0.17, sz * (d * 0.5 - 0.3), 0.07, 0.012, 0.34);
        m.team_glow(RUN + k as f32 * 0.24);
        m.chip(sx * (w * 0.5 - 0.06), 0.12, sz * (d * 0.5 - 0.06), 0.07, 0.05, 0.07);
    }
    0.17
}

/// A shipping container lying along z.
fn container(m: &mut Kit, x: f32, y: f32, z: f32, hex: Option<u32>) {
    match hex {
        Some(hex) => m.paint(hex),
        None => m.team(0.95),
    }
    m.slab(x, y, z, 0.4, 0.34, 0.86);
    m.metal(IRON);
    for k in [-0.3, -0.1, 0.1, 0.3] {
        m.chip(x, y + 0.03, z + k, 0.42, 0.28, 0.025);
    }
    m.chip(x, y + 0.05, z + 0.43, 0.3, 0.24, 0.012);
}

/// A rooftop vent.
fn vent(m: &mut Kit, x: f32, y: f32, z: f32, s: f32) {
    m.metal(IRON);
    m.slab(x, y, z, s, s * 0.6, s);
    m.metal(DARK);
    for k in 0..3 {
        m.chip(x, y + s * (0.12 + 0.15 * k as f32), z + s * 0.5, s * 0.8, s * 0.06, 0.01);
    }
}

/// Command: a tiered tower with a watch deck, a spire ringed with light and a turning dish.
fn command(m: &mut Kit) {
    let y = plinth(m, 2.05, 8);
    // The hall.
    m.paint(HULL);
    m.prism(0.0, y, 0.0, 1.3, 1.3, 1.1, 8);
    m.glow(WARM, STEADY);
    m.round(8, |m, k| {
        if k != 0 {
            m.windows(0.0, y + 0.62, 1.204, 4, 2, 0.12, 0.2, 0.2, 0.36);
        }
    });
    m.metal(IRON);
    m.slab(0.0, y, 1.3, 0.72, 0.78, 0.3);
    m.glow(WARM, STEADY);
    m.chip(0.0, y + 0.05, 1.452, 0.42, 0.56, 0.01);
    m.halo(0.0, y + 0.3, 1.7, 0.6, 0.3);
    m.team(1.0);
    m.slab(0.0, y + 0.78, 1.36, 0.95, 0.07, 0.46);
    m.paint(CONCRETE);
    m.slab(0.0, y, 1.62, 0.85, 0.07, 0.34);
    m.both(|m| {
        m.team(1.0);
        m.chip(0.62, y + 0.2, 1.22, 0.16, 0.8, 0.02);
        m.metal(IRON);
        m.tube(v(0.62, y, 1.24), v(0.62, y + 1.06, 1.24), 0.02, 0.02, 4);
    });
    // Buttresses on the diagonals.
    m.round(4, |m, k| {
        m.with(Mat4::from_rotation_y(TAU / 8.0), |m| {
            m.metal(STEEL);
            m.taper(1.5, y, 0.0, 0.74, 1.5, 0.52, 1.0, 0.7);
            m.team(1.0);
            m.slab(1.5, y + 1.5, 0.0, 0.5, 0.1, 0.3);
            m.glow(CYAN, RUN + k as f32 * 0.25);
            m.chip(1.875, y + 0.3, 0.0, 0.012, 0.9, 0.1);
            m.metal(IRON);
            m.pipe(&[v(1.3, y + 1.6, 0.0), v(1.3, y + 1.9, 0.0), v(0.9, y + 1.9, 0.0)], 0.05, 0.05);
        });
    });
    m.metal(IRON);
    m.prism(0.0, y + 1.1, 0.0, 1.42, 1.42, 0.08, 8);
    m.team(1.0);
    m.prism(0.0, y + 1.18, 0.0, 1.34, 1.34, 0.12, 8);
    // The second tier, with what stands on the hall's roof round it.
    let y2 = y + 1.3;
    m.paint(HULL);
    m.prism(0.0, y2, 0.0, 0.95, 0.95, 1.0, 8);
    m.glow(CYAN, STEADY);
    m.round(8, |m, _| {
        m.windows(0.0, y2 + 0.66, 0.882, 1, 1, 0.52, 0.13, 0.0, 0.0);
        m.windows(0.0, y2 + 0.3, 0.882, 3, 1, 0.1, 0.14, 0.17, 0.0);
    });
    vent(m, 0.2, y2, -1.1, 0.24);
    vent(m, -0.45, y2, 1.02, 0.2);
    m.paint(HULL);
    m.tank(1.1, y2, -0.25, 0.14, 0.34);
    m.metal(IRON);
    m.pipe(&[v(1.1, y2 + 0.3, -0.25), v(1.1, y2 + 0.62, -0.25), v(0.85, y2 + 0.62, -0.2)], 0.035, 0.035);
    // The dish, turning.
    m.metal(IRON);
    m.tube(v(-1.1, y2, 0.3), v(-1.1, y2 + 0.4, 0.3), 0.06, 0.04, 6);
    m.turning(v(-1.1, 0.0, 0.3), Vec3::Y, 1.1, 0.0);
    m.with(shift(-1.1, y2 + 0.46, 0.3) * Mat4::from_rotation_x(-1.0), |m| {
        m.paint(HULL);
        m.dome(0.0, 0.0, 0.0, &[(0.0, 0.0), (0.2, 0.03), (0.34, 0.12), (0.42, 0.24)], 12);
        m.metal(STEEL);
        m.dome(0.0, 0.0, 0.0, &[(0.42, 0.24), (0.33, 0.14), (0.2, 0.05), (0.0, 0.02)], 12);
        m.metal(IRON);
        m.tube(v(0.0, 0.02, 0.0), v(0.0, 0.34, 0.0), 0.02, 0.01, 4);
        m.glow(RED, BLINK);
        m.lamp(0.0, 0.36, 0.0, 0.03);
    });
    m.still();
    // The watch deck.
    let y3 = y2 + 1.0;
    m.metal(STEEL);
    m.lathe(0.0, y3, 0.0, &[(0.9, 0.0), (1.22, 0.14), (1.22, 0.24), (1.16, 0.24)], 16);
    m.glow(CYAN, STEADY);
    m.lathe(0.0, y3, 0.0, &[(1.17, 0.24), (1.1, 0.5)], 16);
    m.metal(IRON);
    m.round(8, |m, _| m.chip(1.14, y3 + 0.24, 0.0, 0.05, 0.27, 0.05));
    m.team(1.0);
    m.band(0.0, y3 + 0.5, 0.0, 1.0, 1.17, 0.05, 16);
    m.paint(HULL);
    m.dome(0.0, y3 + 0.55, 0.0, &[(1.12, 0.0), (0.98, 0.14), (0.6, 0.27), (0.0, 0.31)], 16);
    // The spire and the rings that turn round it.
    let y4 = y3 + 0.86;
    m.mast(0.0, y4 - 0.05, 0.0, 1.6, WHITE, 0.0);
    m.metal(STEEL);
    m.band(0.0, y4, 0.0, 0.0, 0.2, 0.08, 8);
    m.turning(v(0.0, y4 + 0.75, 0.0), Vec3::Y, 0.6, 0.0);
    m.with(shift(0.0, y4 + 0.75, 0.0) * Mat4::from_rotation_z(0.35), |m| {
        m.team_glow(STEADY);
        m.torus(0.0, 0.0, 0.0, 0.66, 0.022, 32, 5);
        m.lamp(0.66, 0.0, 0.0, 0.05);
        m.lamp(-0.66, 0.0, 0.0, 0.05);
    });
    m.turning(v(0.0, y4 + 0.75, 0.0), Vec3::Y, -0.9, 0.0);
    m.with(shift(0.0, y4 + 0.75, 0.0) * Mat4::from_rotation_x(-0.5), |m| {
        m.team_glow(BREATHE);
        m.torus(0.0, 0.0, 0.0, 0.46, 0.018, 28, 5);
        m.lamp(0.0, 0.0, 0.46, 0.04);
    });
    m.still();
}

/// Mine: a headframe over a glowing shaft, a drill turning in it, and ore on its way out.
fn mine(m: &mut Kit) {
    let y = yard(m, 3.1, 2.5);
    let (sx, sz) = (-0.75, 0.1);
    // The shaft.
    m.metal(IRON);
    m.band(sx, y, sz, 0.42, 0.58, 0.14, 14);
    m.glow(LAVA, BREATHE);
    m.lathe(sx, y + 0.03, sz, &[(0.42, 0.0), (0.0, 0.0)], 14);
    m.halo(sx, y + 0.1, sz, 0.95, 0.5);
    // The headframe and its winding wheel.
    m.metal(STEEL);
    m.truss(v(sx, y, sz), v(sx, y + 2.5, sz), 1.2, 0.46, 4);
    m.paint(HAZARD);
    m.slab(sx, y + 2.5, sz, 0.64, 0.1, 0.64);
    m.metal(IRON);
    for s in [-1.0, 1.0] {
        m.slab(sx + s * 0.2, y + 2.6, sz, 0.06, 0.36, 0.22);
    }
    m.turning(v(sx, y + 2.92, sz), Vec3::X, 2.4, 0.0);
    m.with(shift(sx, y + 2.92, sz) * Mat4::from_rotation_z(FRAC_PI_2), |m| {
        m.metal(DARK);
        m.torus(0.0, 0.0, 0.0, 0.34, 0.045, 16, 5);
        m.metal(STEEL);
        for k in 0..3 {
            let a = k as f32 * PI / 3.0;
            m.rod(v(-0.34 * a.cos(), 0.0, -0.34 * a.sin()), v(0.34 * a.cos(), 0.0, 0.34 * a.sin()), 0.022);
        }
        m.lathe(0.0, -0.06, 0.0, &[(0.0, 0.0), (0.08, 0.0), (0.08, 0.12), (0.0, 0.12)], 8);
    });
    m.still();
    m.metal(DARK);
    m.rod(v(sx, y + 2.9, sz + 0.34), v(sx, y + 0.1, sz + 0.3), 0.012);
    m.rod(v(sx, y + 2.9, sz - 0.34), v(0.45, y + 0.75, -0.9), 0.012);
    m.glow(RED, BLINK);
    m.lamp(sx, y + 3.34, sz, 0.045);
    // The drill.
    m.turning(v(sx, 0.0, sz), Vec3::Y, 5.0, 0.0);
    m.metal(STEEL);
    m.tube(v(sx, y, sz), v(sx, y + 1.5, sz), 0.07, 0.07, 6);
    for k in 0..6 {
        m.with(shift(sx, y + 0.12 + 0.2 * k as f32, sz) * turn(k, 6), |m| {
            m.paint(HAZARD);
            m.chip(0.13, 0.0, 0.0, 0.18, 0.05, 0.08);
        });
    }
    m.still();
    // The works: a shed with a hot chimney.
    m.paint(HULL);
    m.slab(0.75, y, -0.6, 1.2, 0.8, 1.0);
    m.metal(STEEL);
    m.taper(0.75, y + 0.8, -0.6, 1.3, 0.3, 1.1, 1.0, 0.3);
    m.team(1.0);
    m.chip(0.75, y + 0.58, -0.095, 1.1, 0.1, 0.01);
    m.glow(WARM, STEADY);
    m.windows(0.75, y + 0.32, -0.095, 3, 1, 0.16, 0.16, 0.32, 0.0);
    m.metal(IRON);
    m.lathe(1.15, y + 0.85, -0.85, &[(0.15, 0.0), (0.11, 0.9), (0.15, 0.95), (0.15, 1.04), (0.09, 1.04)], 10);
    m.glow(LAVA, BREATHE + 0.3);
    m.lathe(1.15, y + 1.87, -0.85, &[(0.1, 0.0), (0.0, 0.0)], 10);
    m.halo(1.15, y + 2.0, -0.85, 0.45, 0.55);
    vent(m, 0.4, y + 0.95, -0.6, 0.2);
    // The belt up from the shaft, on trestles, carrying ore.
    let (a, b) = (v(-0.2, y + 0.25, 0.55), v(0.95, y + 0.95, 0.2));
    m.span(a, b, |m, len| {
        m.metal(DARK);
        m.slab(0.0, 0.0, 0.0, 0.3, len, 0.05);
        m.metal(STEEL);
        m.chip(0.17, 0.0, 0.0, 0.03, len, 0.1);
        m.chip(-0.17, 0.0, 0.0, 0.03, len, 0.1);
        m.paint(RUST);
        for k in 0..5 {
            m.prism(0.03 * (k % 2) as f32, 0.12 + len * 0.19 * k as f32, 0.06, 0.07, 0.03, 0.1, 5);
        }
    });
    m.metal(IRON);
    for k in [0.3, 0.75] {
        let p = a.lerp(b, k);
        m.rod(v(p.x, p.y, p.z - 0.14), v(p.x, y, p.z - 0.24), 0.025);
        m.rod(v(p.x, p.y, p.z + 0.14), v(p.x, y, p.z + 0.24), 0.025);
    }
    m.slab(0.95, y, 0.2, 0.3, 0.9, 0.3);
    // The heaps.
    for (x, z, r, h, hex) in [(1.0, 0.8, 0.46, 0.42, RUST), (0.5, 0.95, 0.32, 0.26, 0x8A4B2E), (1.3, 0.45, 0.22, 0.2, 0x8A4B2E)] {
        m.paint(hex);
        m.prism(x, y, z, r, r * 0.12, h, 7);
    }
    m.glow(WARM, BREATHE + 0.5);
    for (x, z) in [(0.9, 0.72), (1.12, 0.92), (0.52, 0.93)] {
        m.prism(x, y + 0.22, z, 0.045, 0.0, 0.2, 4);
    }
    m.glow(WARM, STEADY);
    m.tube(v(-1.4, y, 1.1), v(-1.4, y + 1.1, 1.1), 0.03, 0.02, 5);
    m.lamp(-1.4, y + 1.14, 1.1, 0.05);
}

/// Biodome: a garden under glass.
fn biodome(m: &mut Kit) {
    let y = plinth(m, 1.62, 12);
    m.metal(STEEL);
    m.band(0.0, y, 0.0, 1.12, 1.3, 0.16, 24);
    m.team(1.0);
    m.band(0.0, y + 0.16, 0.0, 1.2, 1.32, 0.06, 24);
    // The garden.
    m.paint(MOSS);
    m.dome(0.0, y, 0.0, &[(1.14, 0.1), (0.7, 0.2), (0.0, 0.26)], 16);
    m.gloss(0x2E7FA8);
    m.lathe(0.42, y + 0.235, 0.4, &[(0.26, 0.0), (0.0, 0.0)], 10);
    for (x, z, h, r, hex) in [(-0.45, 0.25, 0.5, 0.3, LEAF), (0.1, -0.5, 0.72, 0.36, MOSS), (0.6, -0.2, 0.42, 0.26, LEAF), (-0.3, -0.5, 0.36, 0.22, 0x7CC96B), (-0.05, 0.05, 0.85, 0.3, LEAF), (-0.75, -0.1, 0.28, 0.18, 0x7CC96B)] {
        m.paint(WOOD);
        m.tube(v(x, y + 0.15, z), v(x, y + 0.2 + h, z), 0.045, 0.03, 5);
        m.paint(hex);
        m.ball(x, y + 0.25 + h, z, r, r * 0.85, r, 7, 0.0);
        m.ball(x + r * 0.5, y + 0.15 + h, z + r * 0.3, r * 0.6, r * 0.5, r * 0.6, 6, 0.0);
    }
    m.glow(0xFF8AD8, BREATHE);
    m.round(6, |m, _| m.chip(1.06, y + 0.3, 0.0, 0.04, 0.03, 0.22));
    m.halo(0.0, y + 0.6, 0.0, 1.0, 0.16);
    // The dome and its ribs.
    m.glass(GLASS);
    m.orb(v(0.0, y + 0.2, 0.0), v(1.2, 1.15, 1.2), 24, 0.5, 0.0);
    m.paint(HULL);
    m.round(8, |m, _| {
        let pts: Vec<Vec3> = (0..=6).map(|j| { let t = j as f32 / 6.0 * FRAC_PI_2 * 0.96; v(1.21 * t.cos(), y + 0.2 + 1.16 * t.sin(), 0.0) }).collect();
        m.arc(&pts, 0.03);
    });
    m.torus(0.0, y + 0.2 + 1.16 * 0.5, 0.0, 1.21 * 0.866, 0.025, 24, 4);
    m.torus(0.0, y + 0.2 + 1.16 * 0.866, 0.0, 1.21 * 0.5, 0.025, 20, 4);
    // The crown, with a fan turning in it.
    m.metal(IRON);
    m.lathe(0.0, y + 1.3, 0.0, &[(0.22, 0.0), (0.22, 0.12), (0.16, 0.12)], 12);
    m.turning(Vec3::ZERO, Vec3::Y, 2.2, 0.0);
    m.metal(STEEL);
    m.round(4, |m, _| m.with(shift(0.09, y + 1.4, 0.0) * Mat4::from_rotation_x(0.4), |m| m.chip(0.0, 0.0, 0.0, 0.17, 0.012, 0.07)));
    m.still();
    // The airlock.
    m.paint(HULL);
    m.slab(0.0, y, 1.32, 0.62, 0.56, 0.5);
    m.metal(IRON);
    m.slab(0.0, y, 1.56, 0.44, 0.5, 0.06);
    m.glow(WARM, STEADY);
    m.chip(0.0, y + 0.05, 1.59, 0.28, 0.38, 0.01);
    m.team(1.0);
    m.slab(0.0, y + 0.56, 1.36, 0.7, 0.06, 0.5);
    // Water.
    m.paint(HULL);
    m.tank(-1.3, y, -0.55, 0.2, 0.5);
    m.metal(STEEL);
    m.pipe(&[v(-1.3, y + 0.5, -0.55), v(-1.3, y + 0.8, -0.55), v(-1.0, y + 0.8, -0.42)], 0.04, 0.04);
}

/// Market: a landing pad with a shuttle on it, an exchange hall and goods waiting.
fn market(m: &mut Kit) {
    let y = yard(m, 3.4, 3.0);
    m.paint(SLATE);
    m.prism(-0.5, y, 0.3, 1.05, 1.0, 0.08, 12);
    m.paint(HAZARD);
    m.band(-0.5, y + 0.08, 0.3, 0.8, 0.9, 0.012, 24);
    m.with(shift(-0.5, 0.0, 0.3), |m| {
        m.round(8, |m, k| {
            m.glow(WARM, RUN + k as f32 / 8.0 * 0.95);
            m.chip(0.98, y + 0.08, 0.0, 0.06, 0.03, 0.06);
        })
    });
    m.with(shift(-0.5, y + 0.38, 0.3) * Mat4::from_rotation_y(0.7), |m| {
        m.paint(HULL);
        m.loft(&[[-0.6, 0.2, 0.16, 0.14], [0.0, 0.24, 0.2, 0.16], [0.45, 0.16, 0.14, 0.12], [0.75, 0.0, 0.03, 0.03]], 0.5);
        m.gloss(NAVY);
        m.loft(&[[0.15, 0.12, 0.22, -0.1], [0.35, 0.11, 0.2, -0.08], [0.55, 0.05, 0.1, -0.05]], 0.5);
        m.both(|m| {
            m.team(1.0);
            m.wing(v(0.2, 0.0, 0.1), v(0.2, 0.0, -0.55), v(0.6, -0.05, -0.3), v(0.6, -0.05, -0.58), 0.05);
            m.metal(IRON);
            m.rod(v(0.14, -0.1, 0.25), v(0.2, -0.3, 0.3), 0.02);
            m.rod(v(0.14, -0.1, -0.35), v(0.2, -0.3, -0.4), 0.02);
        });
        m.metal(IRON);
        m.with(shift(0.0, 0.0, -0.6) * backward(), |m| m.lathe(0.0, 0.0, 0.0, &[(0.1, -0.05), (0.14, 0.1), (0.1, 0.1)], 10));
    });
    m.paint(BONE);
    m.slab(1.0, y, -0.75, 1.1, 0.8, 1.1);
    m.team(1.0);
    m.slab(1.0, y + 0.8, -0.75, 1.2, 0.08, 1.2);
    m.taper(1.0, y + 0.88, -0.75, 0.8, 0.22, 0.8, 0.6, 0.6);
    m.glow(WARM, STEADY);
    m.windows(1.0, y + 0.45, -0.195, 3, 2, 0.2, 0.16, 0.3, 0.26);
    m.glow(GOLD, BREATHE);
    m.chip(1.0, y + 1.12, -0.32, 0.5, 0.2, 0.03);
    m.mast(1.4, y + 0.88, -1.1, 0.9, GREEN, 0.3);
    container(m, 0.7, y, 0.95, Some(RUST));
    container(m, 1.2, y, 0.95, None);
    container(m, 0.95, y + 0.34, 0.95, Some(TEAL));
    m.paint(WOOD);
    m.slab(-1.35, y, -1.05, 0.3, 0.3, 0.3);
    m.slab(-1.0, y, -1.1, 0.26, 0.26, 0.26);
}

/// Arc Tower: a coil on a stack of insulators, lightning leaping to the rods round it.
fn arc(m: &mut Kit) {
    let y = plinth(m, 1.0, 6);
    m.metal(IRON);
    m.lathe(0.0, y, 0.0, &[(0.62, 0.0), (0.5, 0.25), (0.3, 0.32)], 10);
    m.paint(BONE);
    for k in 0..6 {
        let r = 0.3 - 0.022 * k as f32;
        m.lathe(0.0, y + 0.32 + 0.24 * k as f32, 0.0, &[(r * 0.6, 0.0), (r, 0.06), (r, 0.12), (r * 0.6, 0.2), (r * 0.6, 0.24)], 12);
    }
    m.metal(STEEL);
    m.torus(0.0, y + 1.95, 0.0, 0.42, 0.09, 20, 6);
    m.metal(DARK);
    m.tube(v(0.0, y + 1.76, 0.0), v(0.0, y + 2.2, 0.0), 0.1, 0.06, 8);
    m.glow(VIOLET, BREATHE);
    m.ball(0.0, y + 2.32, 0.0, 0.17, 0.17, 0.17, 10, 0.0);
    m.halo(0.0, y + 2.32, 0.0, 0.8, 0.7);
    m.round(3, |m, k| {
        m.metal(IRON);
        m.tube(v(0.72, y, 0.0), v(0.72, y + 1.2, 0.0), 0.05, 0.03, 6);
        m.metal(STEEL);
        m.ball(0.72, y + 1.24, 0.0, 0.07, 0.07, 0.07, 6, 0.0);
        m.glow(VIOLET, BLINK + k as f32 * 0.33);
        m.arc(&[v(0.72, y + 1.3, 0.0), v(0.52, y + 1.7, 0.08), v(0.4, y + 1.78, -0.06), v(0.16, y + 2.24, 0.0)], 0.014);
        m.halo(0.72, y + 1.26, 0.0, 0.3, 0.4);
    });
    m.turning(Vec3::ZERO, Vec3::Y, 2.4, 0.0);
    m.glow(VIOLET, STEADY);
    m.with(shift(0.0, y + 2.32, 0.0) * Mat4::from_rotation_x(1.2), |m| m.torus(0.0, 0.0, 0.0, 0.3, 0.012, 16, 4));
    m.still();
}

/// Railgun: two long rails on a sweeping mount, light running down them.
fn rail(m: &mut Kit) {
    let y = plinth(m, 1.15, 6);
    m.metal(IRON);
    m.prism(0.0, y, 0.0, 0.8, 0.62, 0.45, 8);
    m.metal(STEEL);
    m.band(0.0, y + 0.45, 0.0, 0.3, 0.5, 0.1, 16);
    m.turning(Vec3::ZERO, Vec3::Y, 0.3, 1.1);
    m.paint(HULL);
    m.zbox(0.0, y + 0.95, -0.75, 0.7, 0.6, 0.9, 1.0, 1.0);
    m.team(1.0);
    m.slab(0.0, y + 1.25, -0.3, 0.5, 0.05, 0.6);
    m.metal(DARK);
    m.zbox(0.0, y + 0.95, 0.15, 0.5, 0.44, 0.3, 0.8, 0.8);
    m.both(|m| {
        m.metal(STEEL);
        m.zbox(0.13, y + 0.95, 0.45, 0.07, 0.2, 2.3, 1.0, 0.7);
        m.metal(IRON);
        m.zbox(0.42, y + 0.8, -0.6, 0.14, 0.34, 0.7, 1.0, 1.0);
        m.team_glow(BREATHE);
        m.chip(0.495, y + 0.72, -0.25, 0.01, 0.16, 0.5);
    });
    for k in 0..6 {
        m.metal(IRON);
        m.chip(0.0, y + 0.8, 0.75 + 0.34 * k as f32, 0.36, 0.05, 0.05);
        m.glow(CYAN, RUN + k as f32 * 0.15);
        m.chip(0.0, y + 0.92, 0.6 + 0.34 * k as f32, 0.17, 0.06, 0.08);
    }
    m.glow(CYAN, BREATHE);
    m.halo(0.0, y + 0.95, 2.8, 0.35, 0.5);
    m.metal(IRON);
    m.rod(v(0.28, y + 1.25, -0.6), v(0.3, y + 1.9, -0.7), 0.012);
    m.glow(RED, BLINK);
    m.lamp(0.3, y + 1.92, -0.7, 0.03);
    m.still();
}

/// Frost Tower: coolant tanks feeding a crown of ice round a cold core.
fn frost(m: &mut Kit) {
    let y = plinth(m, 1.0, 6);
    m.metal(IRON);
    m.prism(0.0, y, 0.0, 0.6, 0.45, 0.4, 6);
    m.paint(HULL);
    m.lathe(0.0, y + 0.4, 0.0, &[(0.4, 0.0), (0.26, 0.5), (0.22, 1.1), (0.34, 1.25)], 6);
    m.round(3, |m, _| {
        m.paint(ICE);
        m.tank(0.62, y, 0.0, 0.17, 0.5);
        m.metal(IRON);
        m.pipe(&[v(0.62, y + 0.6, 0.0), v(0.45, y + 0.8, 0.0), v(0.25, y + 0.8, 0.0)], 0.035, 0.035);
    });
    m.gloss(ICE);
    m.round(6, |m, k| {
        m.with(shift(0.3, y + 1.6, 0.0) * Mat4::from_rotation_z(-0.5), |m| m.prism(0.0, 0.0, 0.0, 0.09, 0.0, 0.55 + 0.12 * (k % 2) as f32, 5));
    });
    m.glow(CYAN, BREATHE);
    m.prism(0.0, y + 1.5, 0.0, 0.13, 0.0, 0.95, 6);
    m.halo(0.0, y + 1.9, 0.0, 0.9, 0.6);
    m.turning(v(0.0, y + 1.3, 0.0), Vec3::Y, -0.5, 0.0);
    m.team(1.0);
    m.band(0.0, y + 1.65, 0.0, 0.34, 0.42, 0.07, 12);
    m.round(4, |m, _| {
        m.team_glow(STEADY);
        m.chip(0.43, y + 1.66, 0.0, 0.02, 0.05, 0.12);
    });
    m.still();
}

/// Repair Bay: a workshop under a lit cross, and an arm that swings out to mend.
fn repair(m: &mut Kit) {
    let y = yard(m, 2.6, 2.4);
    m.paint(BONE);
    m.slab(-0.45, y, -0.3, 1.3, 0.7, 1.4);
    m.metal(STEEL);
    m.taper(-0.45, y + 0.7, -0.3, 1.3, 0.3, 1.4, 0.55, 1.0);
    m.glow(GREEN, BREATHE);
    m.chip(-0.45, y + 1.0, -0.3, 0.14, 0.03, 0.5);
    m.chip(-0.45, y + 1.0, -0.3, 0.5, 0.03, 0.14);
    m.glow(WARM, STEADY);
    m.chip(-0.45, y + 0.02, 0.405, 0.5, 0.5, 0.01);
    m.team(1.0);
    m.slab(-0.45, y + 0.56, 0.42, 0.7, 0.08, 0.1);
    m.mast(-0.95, y + 1.0, -0.8, 0.7, GREEN, 0.0);
    container(m, -0.5, y, 0.85, Some(BONE));
    m.metal(IRON);
    m.prism(0.7, y, 0.4, 0.32, 0.26, 0.2, 8);
    m.turning(v(0.7, 0.0, 0.4), Vec3::Y, 0.5, 1.2);
    m.paint(HAZARD);
    m.pipe(&[v(0.7, y + 0.2, 0.4), v(0.7, y + 1.1, 0.4), v(0.7, y + 1.5, -0.3), v(0.7, y + 0.9, -0.75)], 0.08, 0.04);
    m.metal(DARK);
    m.prism(0.7, y + 0.78, -0.75, 0.05, 0.02, 0.12, 6);
    m.glow(CYAN, BLINK);
    m.lamp(0.7, y + 0.74, -0.75, 0.04);
    m.still();
}

/// Reactor: a bright core clamped in a ring, gyros turning round it.
fn reactor(m: &mut Kit) {
    let y = plinth(m, 1.65, 8);
    m.metal(IRON);
    m.lathe(0.0, y, 0.0, &[(1.12, 0.0), (1.0, 0.3), (0.5, 0.36), (0.36, 0.36)], 16);
    m.glow(CYAN, BREATHE);
    m.lathe(0.0, y + 0.36, 0.0, &[(0.36, 0.0), (0.22, 0.5), (0.36, 1.0)], 14);
    m.halo(0.0, y + 0.86, 0.0, 1.15, 0.5);
    m.metal(STEEL);
    m.torus(0.0, y + 0.86, 0.0, 0.8, 0.26, 28, 10);
    m.round(8, |m, k| {
        if k % 2 == 0 {
            m.paint(HULL);
        } else {
            m.team(1.0);
        }
        m.slab(0.8, y + 0.55, 0.0, 0.64, 0.62, 0.2);
        m.glow(CYAN, RUN + k as f32 / 8.0 * 0.95);
        m.chip(0.8, y + 1.17, 0.0, 0.4, 0.014, 0.08);
    });
    // The yoke over the core.
    m.metal(IRON);
    m.round(4, |m, _| m.tube(v(0.8, y + 1.17, 0.0), v(0.18, y + 1.72, 0.0), 0.06, 0.05, 6));
    m.lathe(0.0, y + 1.36, 0.0, &[(0.36, 0.0), (0.3, 0.3), (0.2, 0.42), (0.1, 0.6), (0.0, 0.6)], 12);
    m.tube(v(0.0, y + 1.9, 0.0), v(0.0, y + 2.6, 0.0), 0.04, 0.015, 5);
    m.glow(CYAN, BLINK);
    m.lamp(0.0, y + 2.64, 0.0, 0.05);
    // Gyros.
    m.turning(v(0.0, y + 0.86, 0.0), Vec3::Y, 0.9, 0.0);
    m.with(shift(0.0, y + 0.86, 0.0) * Mat4::from_rotation_x(0.45), |m| {
        m.team_glow(STEADY);
        m.torus(0.0, 0.0, 0.0, 1.17, 0.028, 36, 5);
        m.lamp(1.17, 0.0, 0.0, 0.06);
    });
    m.turning(v(0.0, y + 0.86, 0.0), Vec3::Y, -0.6, 0.0);
    m.with(shift(0.0, y + 0.86, 0.0) * Mat4::from_rotation_z(-0.5), |m| {
        m.glow(CYAN, BREATHE);
        m.torus(0.0, 0.0, 0.0, 1.26, 0.02, 36, 5);
        m.lamp(0.0, 0.0, 1.26, 0.05);
    });
    m.still();
    // Radiators on the diagonals.
    m.round(4, |m, k| {
        m.with(Mat4::from_rotation_y(TAU / 8.0), |m| {
            m.metal(IRON);
            m.slab(1.42, y, 0.0, 0.14, 1.15, 0.46);
            m.metal(STEEL);
            for f in 0..7 {
                m.chip(1.42, y + 0.12 + 0.15 * f as f32, 0.0, 0.34, 0.025, 0.6);
            }
            m.glow(WARM, BLINK + k as f32 * 0.25);
            m.chip(1.42, y + 1.15, 0.0, 0.08, 0.05, 0.08);
            m.metal(IRON);
            m.pipe(&[v(1.35, y + 0.3, 0.0), v(1.15, y + 0.3, 0.0), v(1.0, y + 0.3, 0.0)], 0.05, 0.05);
        });
    });
}

/// Depot: a vaulted store, stacked containers and a crane swinging over them.
fn depot(m: &mut Kit) {
    let y = yard(m, 3.2, 2.6);
    // The store.
    m.with(shift(-0.7, y, 0.0), |m| {
        m.paint(HULL);
        m.loft(&[[-1.2, 0.78, 1.05, 0.0], [0.35, 0.78, 1.05, 0.0]], 0.55);
        m.metal(STEEL);
        for k in 0..6 {
            let z = -1.16 + 0.29 * k as f32;
            m.loft(&[[z, 0.81, 1.08, 0.0], [z + 0.06, 0.81, 1.08, 0.0]], 0.55);
        }
        m.metal(IRON);
        m.slab(0.0, 0.0, 0.36, 1.1, 0.78, 0.05);
        m.glow(WARM, STEADY);
        m.chip(0.0, 0.0, 0.39, 0.36, 0.66, 0.01);
        m.halo(0.0, 0.3, 0.6, 0.7, 0.3);
        m.team(1.0);
        m.slab(-0.36, 0.0, 0.41, 0.36, 0.68, 0.04);
        m.slab(0.36, 0.0, 0.41, 0.36, 0.68, 0.04);
        m.chip(0.0, 0.84, 0.36, 0.5, 0.1, 0.02);
        vent(m, 0.0, 1.03, -0.4, 0.22);
    });
    // Containers.
    for (x, z, stack) in [(0.5, -0.7, &[Some(TEAL), Some(RUST), None][..]), (0.95, -0.7, &[Some(HAZARD), Some(STEEL)][..]), (1.4, -0.7, &[None, Some(TEAL), Some(HAZARD)][..])] {
        for (k, hex) in stack.iter().enumerate() {
            container(m, x, y + 0.35 * k as f32, z, *hex);
        }
    }
    m.with(shift(1.2, y, 0.85) * Mat4::from_rotation_y(1.2), |m| {
        container(m, 0.0, 0.0, 0.0, Some(RUST));
        container(m, 0.02, 0.35, 0.03, Some(STEEL));
    });
    // The crane.
    let (cx, cz) = (0.3, 0.55);
    m.metal(HAZARD);
    m.truss(v(cx, y, cz), v(cx, y + 2.3, cz), 0.3, 0.26, 6);
    m.metal(IRON);
    m.slab(cx, y, cz, 0.46, 0.14, 0.46);
    m.turning(v(cx, 0.0, cz), Vec3::Y, 0.35, 1.0);
    m.paint(HULL);
    m.slab(cx, y + 2.3, cz, 0.34, 0.3, 0.34);
    m.glow(CYAN, STEADY);
    m.chip(cx + 0.171, y + 2.42, cz, 0.01, 0.12, 0.24);
    m.metal(HAZARD);
    m.truss(v(cx + 0.15, y + 2.72, cz), v(cx + 1.75, y + 2.72, cz), 0.2, 0.14, 7);
    m.truss(v(cx - 0.15, y + 2.72, cz), v(cx - 0.7, y + 2.72, cz), 0.2, 0.2, 2);
    m.metal(DARK);
    m.slab(cx - 0.62, y + 2.42, cz, 0.3, 0.22, 0.3);
    m.tube(v(cx, y + 2.6, cz), v(cx, y + 3.05, cz), 0.04, 0.03, 5);
    m.rod(v(cx, y + 3.05, cz), v(cx + 1.7, y + 2.8, cz), 0.01);
    m.rod(v(cx, y + 3.05, cz), v(cx - 0.68, y + 2.8, cz), 0.01);
    m.rod(v(cx + 1.3, y + 2.66, cz), v(cx + 1.3, y + 1.56, cz), 0.01);
    m.with(shift(cx + 1.3, y + 1.2, cz) * Mat4::from_rotation_y(FRAC_PI_2), |m| container(m, 0.0, 0.0, 0.0, None));
    m.glow(RED, BLINK);
    m.lamp(cx, y + 3.1, cz, 0.04);
    m.still();
    // A floodlight.
    m.metal(IRON);
    m.tube(v(-1.42, y, 1.1), v(-1.42, y + 1.5, 1.1), 0.035, 0.025, 5);
    m.glow(WARM, STEADY);
    m.lamp(-1.42, y + 1.54, 1.1, 0.06);
}

/// Barracks: a bunker, a hut, a watchtower sweeping its light, and the colours flying.
fn barracks(m: &mut Kit) {
    let y = yard(m, 3.2, 2.5);
    let (bx, bz) = (-0.4, -0.4);
    m.paint(OLIVE);
    m.taper(bx, y, bz, 2.0, 0.3, 1.34, 0.93, 0.88);
    m.slab(bx, y + 0.3, bz, 1.8, 0.52, 1.12);
    m.metal(STEEL);
    m.taper(bx, y + 0.82, bz, 1.92, 0.22, 1.24, 0.9, 0.7);
    m.team(1.0);
    m.slab(bx, y + 1.04, bz, 1.3, 0.05, 0.5);
    m.glow(WARM, STEADY);
    m.windows(bx - 0.6, y + 0.6, bz + 0.563, 2, 1, 0.22, 0.08, 0.3, 0.0);
    m.windows(bx + 0.6, y + 0.6, bz + 0.563, 2, 1, 0.22, 0.08, 0.3, 0.0);
    m.metal(IRON);
    m.slab(bx, y, bz + 0.6, 0.44, 0.62, 0.12);
    m.glow(WARM, STEADY);
    m.chip(bx, y + 0.05, bz + 0.665, 0.22, 0.44, 0.01);
    vent(m, bx + 0.55, y + 1.02, bz - 0.2, 0.2);
    m.mast(bx - 0.6, y + 1.04, bz - 0.2, 0.9, RED, 0.3);
    // A hut.
    m.with(shift(1.05, y, -0.6), |m| {
        m.paint(HULL);
        m.loft(&[[-0.55, 0.4, 0.5, 0.0], [0.55, 0.4, 0.5, 0.0]], 0.55);
        m.team(0.9);
        m.loft(&[[-0.1, 0.42, 0.52, 0.0], [0.1, 0.42, 0.52, 0.0]], 0.55);
        m.glow(WARM, STEADY);
        m.chip(0.0, 0.04, 0.555, 0.2, 0.3, 0.01);
    });
    // The watchtower.
    let (tx, tz) = (1.1, 0.75);
    m.metal(IRON);
    m.truss(v(tx, y, tz), v(tx, y + 1.6, tz), 0.56, 0.4, 3);
    m.paint(OLIVE);
    m.slab(tx, y + 1.6, tz, 0.6, 0.4, 0.6);
    m.glow(CYAN, STEADY);
    m.with(shift(tx, 0.0, tz), |m| m.round(4, |m, _| m.windows(0.0, y + 1.84, 0.302, 1, 1, 0.42, 0.14, 0.0, 0.0)));
    m.team(1.0);
    m.taper(tx, y + 2.0, tz, 0.76, 0.26, 0.76, 0.15, 0.15);
    m.turning(v(tx, 0.0, tz), Vec3::Y, 0.5, 1.3);
    m.with(shift(tx, y + 1.5, tz + 0.36) * Mat4::from_rotation_x(2.0), |m| {
        m.metal(IRON);
        m.lathe(0.0, -0.1, 0.0, &[(0.0, 0.0), (0.07, 0.0), (0.1, 0.16), (0.07, 0.16)], 8);
        m.glow(WHITE, STEADY);
        m.lathe(0.0, 0.05, 0.0, &[(0.08, 0.0), (0.0, 0.0)], 8);
        m.beam(0.0, 0.06, 0.0, 0.07, 0.75, 3.6, 0.5);
        m.halo(0.0, 0.1, 0.0, 0.3, 0.6);
    });
    m.still();
    // The colours.
    m.metal(IRON);
    m.tube(v(-1.38, y, 0.95), v(-1.38, y + 2.0, 0.95), 0.03, 0.02, 5);
    m.team(1.0);
    m.wing(v(-1.36, y + 1.95, 0.95), v(-1.36, y + 1.5, 0.95), v(-0.72, y + 1.88, 1.08), v(-0.72, y + 1.52, 1.08), 0.03);
    // Barriers and stores along the front.
    for (k, x) in [-0.9, -0.3, 0.3].into_iter().enumerate() {
        m.paint(CONCRETE);
        m.taper(x, y, 1.05, 0.4, 0.2, 0.16, 0.9, 0.5);
        m.paint(if k == 1 { HAZARD } else { OLIVE });
        m.slab(x + 0.1, y, 0.72, 0.22, 0.16, 0.16);
    }
}

/// Shipyard: a hull on the slip under a gantry, half plated, welders at work on it.
fn shipyard(m: &mut Kit) {
    let y = yard(m, 3.4, 3.0);
    for k in 0..5 {
        m.glow(CYAN, RUN + k as f32 * 0.19);
        m.chip(0.0, y, -1.25 + k as f32 * 0.14, 0.3, 0.012, 0.05);
        m.chip(0.0, y, 1.25 - k as f32 * 0.14, 0.3, 0.012, 0.05);
    }
    // The cradle.
    for z in [-0.85, -0.25, 0.35, 0.95] {
        m.both(|m| {
            m.metal(IRON);
            m.taper(0.66, y, z, 0.2, 0.62, 0.16, 0.7, 0.8);
            m.slab(0.52, y + 0.5, z, 0.3, 0.1, 0.12);
        });
    }
    // The hull: plated forward, bare frames aft.
    m.with(shift(0.0, y + 0.98, 0.0), |m| {
        m.paint(HULL);
        m.loft(&[[-0.1, 0.38, 0.3, 0.26], [0.6, 0.32, 0.27, 0.22], [1.1, 0.14, 0.13, 0.11], [1.32, 0.0, 0.03, 0.03]], 0.5);
        m.team(1.0);
        m.zbox(0.0, 0.3, 0.0, 0.2, 0.03, 0.7, 0.6, 1.0);
        m.gloss(NAVY);
        m.zbox(0.0, 0.22, 0.62, 0.22, 0.1, 0.3, 0.5, 0.4);
        m.metal(STEEL);
        let ring = |z: f32, w: f32, u: f32, d: f32| [v(w, u * 0.5, z), v(w * 0.5, u, z), v(-w * 0.5, u, z), v(-w, u * 0.5, z), v(-w, -d * 0.5, z), v(-w * 0.5, -d, z), v(w * 0.5, -d, z), v(w, -d * 0.5, z)];
        let frames = [ring(-0.4, 0.38, 0.3, 0.26), ring(-0.7, 0.37, 0.3, 0.26), ring(-1.0, 0.34, 0.28, 0.24), ring(-1.3, 0.28, 0.24, 0.2)];
        for f in &frames {
            for k in 0..8 {
                m.rod(f[k], f[(k + 1) % 8], 0.02);
            }
        }
        for k in 0..8 {
            m.rod(ring(-0.1, 0.38, 0.3, 0.26)[k], frames[3][k], 0.018);
        }
        m.metal(IRON);
        m.with(shift(0.0, 0.0, -1.3) * backward(), |m| m.lathe(0.0, 0.0, 0.0, &[(0.12, -0.3), (0.2, 0.0), (0.24, 0.2), (0.18, 0.2), (0.1, 0.0)], 10));
    });
    // The gantry, and the welders hanging from it.
    m.metal(HAZARD);
    m.both(|m| m.truss(v(1.4, y, 0.1), v(1.4, y + 2.35, 0.1), 0.36, 0.3, 5));
    m.truss(v(-1.4, y + 2.5, 0.1), v(1.4, y + 2.5, 0.1), 0.3, 0.3, 9);
    m.team(1.0);
    m.slab(0.0, y + 2.3, 0.1, 0.8, 0.4, 0.36);
    for (k, x) in [-0.4, 0.45].into_iter().enumerate() {
        m.metal(IRON);
        m.pipe(&[v(x, y + 2.34, 0.1), v(x, y + 1.75, 0.1), v(x * 0.7, y + 1.42, -0.3 + 0.5 * k as f32)], 0.035, 0.02);
        m.glow(WHITE, BLINK + 0.45 * k as f32);
        m.lamp(x * 0.7, y + 1.4, -0.3 + 0.5 * k as f32, 0.035);
    }
    // A jib swinging at the back.
    m.metal(IRON);
    m.tube(v(-1.35, y, -1.15), v(-1.35, y + 1.5, -1.15), 0.07, 0.05, 6);
    m.turning(v(-1.35, 0.0, -1.15), Vec3::Y, 0.4, 0.8);
    m.metal(HAZARD);
    m.truss(v(-1.35, y + 1.5, -1.15), v(-0.45, y + 1.9, -0.95), 0.14, 0.08, 4);
    m.metal(DARK);
    m.rod(v(-0.5, y + 1.86, -0.96), v(-0.5, y + 1.35, -0.96), 0.01);
    m.metal(STEEL);
    m.slab(-0.5, y + 1.26, -0.96, 0.36, 0.04, 0.24);
    m.still();
    // The control tower.
    m.paint(HULL);
    m.slab(-1.35, y, 1.15, 0.5, 1.2, 0.5);
    m.metal(STEEL);
    m.slab(-1.35, y + 1.2, 1.15, 0.66, 0.06, 0.66);
    m.glow(CYAN, STEADY);
    m.with(shift(-1.35, 0.0, 1.15), |m| m.round(4, |m, _| m.windows(0.0, y + 1.4, 0.292, 1, 1, 0.5, 0.2, 0.0, 0.0)));
    m.paint(HULL);
    m.slab(-1.35, y + 1.26, 1.15, 0.58, 0.28, 0.58);
    m.team(1.0);
    m.taper(-1.35, y + 1.54, 1.15, 0.7, 0.14, 0.7, 0.6, 0.6);
    m.mast(-1.35, y + 1.68, 1.15, 0.7, RED, 0.6);
    // Fuel.
    m.paint(HULL);
    m.tank(1.3, y, -1.15, 0.2, 0.55);
    m.paint(HULL);
    m.tank(0.86, y, -1.2, 0.16, 0.42);
    m.metal(STEEL);
    m.pipe(&[v(1.3, y + 0.6, -1.15), v(1.3, y + 0.85, -1.15), v(0.86, y + 0.85, -1.2), v(0.86, y + 0.55, -1.2)], 0.035, 0.035);
    for k in 0..4 {
        m.metal(STEEL);
        m.slab(1.25, y + 0.05 * k as f32, 1.15, 0.6 - 0.03 * k as f32, 0.04, 0.4);
    }
}

/// Turret: twin guns in an armoured house, sweeping.
fn turret(m: &mut Kit) {
    let y = plinth(m, 1.1, 6);
    m.metal(IRON);
    m.prism(0.0, y, 0.0, 0.82, 0.68, 0.34, 6);
    m.round(6, |m, k| {
        m.paint(if k % 2 == 0 { HAZARD } else { DARK });
        m.chip(0.0, y + 0.08, 0.66, 0.3, 0.1, 0.02);
    });
    m.metal(STEEL);
    m.band(0.0, y + 0.34, 0.0, 0.3, 0.54, 0.1, 16);
    m.turning(Vec3::ZERO, Vec3::Y, 0.45, 0.9);
    m.paint(HULL);
    m.zbox(0.0, y + 0.74, -0.55, 0.86, 0.5, 0.75, 1.0, 1.0);
    m.zbox(0.0, y + 0.74, 0.2, 0.86, 0.5, 0.36, 0.72, 0.56);
    m.team(1.0);
    m.both(|m| m.slab(0.46, y + 0.54, -0.18, 0.06, 0.4, 0.66));
    m.slab(0.0, y + 0.99, -0.2, 0.5, 0.04, 0.5);
    m.metal(DARK);
    m.with(shift(0.0, y + 0.74, -0.6) * Mat4::from_rotation_z(FRAC_PI_2), |m| m.lathe(0.0, -0.3, 0.0, &[(0.0, 0.0), (0.2, 0.0), (0.2, 0.6), (0.0, 0.6)], 10));
    m.both(|m| {
        m.metal(IRON);
        m.zbox(0.2, y + 0.72, 0.5, 0.22, 0.24, 0.14, 1.0, 1.0);
        m.barrel(v(0.2, y + 0.72, 0.6), v(0.2, y + 0.72, 1.7), 0.055);
        m.glow(WARM, BREATHE);
        m.with(shift(0.2, y + 0.72, 1.73) * forward(), |m| m.lathe(0.0, 0.0, 0.0, &[(0.04, 0.0), (0.0, 0.0)], 6));
        m.halo(0.2, y + 0.72, 1.76, 0.16, 0.5);
    });
    m.glow(CYAN, BREATHE);
    m.lamp(0.0, y + 1.07, 0.12, 0.07);
    m.metal(IRON);
    m.rod(v(-0.3, y + 1.0, -0.4), v(-0.3, y + 1.75, -0.52), 0.012);
    m.glow(RED, BLINK);
    m.lamp(-0.3, y + 1.77, -0.52, 0.03);
    m.still();
}

/// Battery: a rack of missiles that sweeps the sky, and the radar that finds its marks.
fn battery(m: &mut Kit) {
    let y = plinth(m, 1.3, 8);
    m.metal(IRON);
    m.prism(0.15, y, 0.1, 0.7, 0.6, 0.3, 8);
    m.metal(STEEL);
    m.band(0.15, y + 0.3, 0.1, 0.2, 0.42, 0.1, 12);
    m.turning(v(0.15, 0.0, 0.1), Vec3::Y, 0.3, 0.7);
    m.metal(IRON);
    m.with(shift(0.15, 0.0, 0.1), |m| m.both(|m| m.taper(0.42, y + 0.4, 0.0, 0.14, 0.6, 0.5, 1.0, 0.6)));
    m.with(shift(0.15, y + 1.05, 0.1) * Mat4::from_rotation_x(-0.62), |m| {
        m.paint(HULL);
        m.slab(0.0, -0.3, 0.0, 0.72, 0.6, 1.2);
        m.team(1.0);
        m.slab(0.0, 0.3, 0.0, 0.76, 0.06, 1.24);
        m.both(|m| m.chip(0.37, -0.1, 0.0, 0.02, 0.2, 1.0));
        for (c, x) in [-0.22, 0.0, 0.22].into_iter().enumerate() {
            for (r, yy) in [-0.16, 0.08].into_iter().enumerate() {
                m.with(shift(x, yy, 0.6) * forward(), |m| {
                    m.metal(DARK);
                    m.lathe(0.0, 0.0, 0.0, &[(0.095, 0.0), (0.095, 0.02), (0.075, 0.02)], 8);
                    if (c + r) % 3 != 2 {
                        m.paint(BONE);
                        m.lathe(0.0, 0.0, 0.0, &[(0.07, 0.0), (0.07, 0.06)], 8);
                        m.paint(RED);
                        m.dome(0.0, 0.06, 0.0, &[(0.07, 0.0), (0.045, 0.1), (0.0, 0.16)], 8);
                    }
                });
            }
        }
        m.metal(DARK);
        m.slab(0.0, -0.22, -0.62, 0.5, 0.4, 0.06);
    });
    m.still();
    // The radar.
    m.metal(IRON);
    m.truss(v(-0.8, y, -0.6), v(-0.8, y + 1.3, -0.6), 0.28, 0.16, 3);
    m.turning(v(-0.8, 0.0, -0.6), Vec3::Y, 1.6, 0.0);
    m.with(shift(-0.8, y + 1.42, -0.6) * Mat4::from_rotation_x(-1.25), |m| {
        m.metal(STEEL);
        m.dome(0.0, 0.0, 0.0, &[(0.0, 0.0), (0.24, 0.03), (0.44, 0.14)], 12);
        m.paint(HULL);
        m.dome(0.0, 0.0, 0.0, &[(0.44, 0.14), (0.24, 0.05), (0.0, 0.02)], 12);
        m.metal(IRON);
        m.tube(v(0.0, 0.02, 0.0), v(0.0, 0.3, 0.0), 0.02, 0.01, 4);
    });
    m.still();
    m.glow(RED, BLINK + 0.5);
    m.lamp(-0.8, y + 1.36, -0.6, 0.035);
    // Reloads.
    for k in 0..3 {
        m.with(shift(-0.75 + 0.16 * k as f32, y + 0.08, 0.75) * forward(), |m| {
            m.paint(BONE);
            m.lathe(0.0, -0.25, 0.0, &[(0.0, 0.0), (0.06, 0.0), (0.06, 0.4)], 8);
            m.paint(RED);
            m.dome(0.0, 0.15, 0.0, &[(0.06, 0.0), (0.04, 0.09), (0.0, 0.14)], 8);
        });
    }
    m.paint(HAZARD);
    m.slab(-0.6, y, 0.75, 0.56, 0.04, 0.62);
}

/// Shield: a pylon with light climbing it, claws holding an orb with rings turning round it.
fn shield(m: &mut Kit) {
    let y = plinth(m, 1.2, 6);
    m.metal(IRON);
    m.lathe(0.0, y, 0.0, &[(0.7, 0.0), (0.6, 0.2), (0.4, 0.26)], 12);
    m.paint(HULL);
    m.lathe(0.0, y + 0.26, 0.0, &[(0.4, 0.0), (0.24, 0.5), (0.18, 1.5), (0.26, 1.7)], 12);
    for k in 0..5 {
        m.team_glow(RUN + 0.8 - k as f32 * 0.19);
        m.band(0.0, y + 0.72 + 0.22 * k as f32, 0.0, 0.17, 0.26, 0.05, 12);
    }
    // Capacitors.
    m.round(3, |m, k| {
        m.with(Mat4::from_rotation_y(TAU / 6.0), |m| {
            m.metal(DARK);
            m.lathe(0.78, y, 0.0, &[(0.0, 0.0), (0.16, 0.0), (0.16, 0.66), (0.0, 0.66)], 10);
            m.metal(STEEL);
            for f in 0..4 {
                m.band(0.78, y + 0.1 + 0.15 * f as f32, 0.0, 0.16, 0.22, 0.04, 10);
            }
            m.team_glow(BREATHE + k as f32 * 0.3);
            m.ball(0.78, y + 0.68, 0.0, 0.08, 0.08, 0.08, 6, 0.0);
            m.metal(IRON);
            m.pipe(&[v(0.78, y + 0.5, 0.0), v(0.5, y + 0.62, 0.0), v(0.28, y + 0.62, 0.0)], 0.04, 0.04);
        });
    });
    // Claws.
    m.round(3, |m, _| {
        m.metal(STEEL);
        m.pipe(&[v(0.2, y + 1.9, 0.0), v(0.62, y + 2.2, 0.0), v(0.72, y + 2.75, 0.0), v(0.5, y + 3.15, 0.0)], 0.08, 0.025);
        m.team(1.0);
        m.slab(0.7, y + 2.3, 0.0, 0.1, 0.4, 0.16);
    });
    // The orb.
    m.team_glow(BREATHE);
    m.ball(0.0, y + 2.7, 0.0, 0.26, 0.26, 0.26, 12, 0.0);
    m.halo(0.0, y + 2.7, 0.0, 1.0, 0.7);
    m.turning(v(0.0, y + 2.7, 0.0), Vec3::Y, 1.4, 0.0);
    m.with(shift(0.0, y + 2.7, 0.0) * Mat4::from_rotation_x(0.6), |m| {
        m.metal(HULL);
        m.torus(0.0, 0.0, 0.0, 0.44, 0.022, 24, 5);
    });
    m.turning(v(0.0, y + 2.7, 0.0), Vec3::Y, -1.0, 0.0);
    m.with(shift(0.0, y + 2.7, 0.0) * Mat4::from_rotation_z(0.9), |m| {
        m.team_glow(STEADY);
        m.torus(0.0, 0.0, 0.0, 0.52, 0.016, 24, 5);
    });
    m.still();
}

/// Bastion: a gun platform that hangs over the colony on four jets, its great gun pointing
/// down.
fn bastion(m: &mut Kit) {
    m.metal(STEEL);
    m.lathe(0.0, 0.0, 0.0, &[(0.5, -0.5), (1.1, -0.22), (1.5, -0.05), (1.5, 0.1), (1.05, 0.26), (0.62, 0.3)], 24);
    m.team(1.0);
    m.band(0.0, -0.04, 0.0, 1.48, 1.56, 0.13, 24);
    m.glow(CYAN, STEADY);
    m.lathe(0.0, 0.0, 0.0, &[(1.3, 0.18), (1.12, 0.244)], 24);
    // Armour plates and the guns between them.
    m.round(8, |m, k| {
        m.paint(HULL);
        m.with(shift(0.86, 0.3, 0.0) * Mat4::from_rotation_z(-0.14), |m| m.slab(0.0, -0.04, 0.0, 0.42, 0.06, 0.5));
        if k % 2 == 1 {
            m.metal(IRON);
            m.slab(1.42, 0.08, 0.0, 0.3, 0.2, 0.34);
            for s in [-0.08, 0.08] {
                m.barrel(v(1.5, 0.2, s), v(2.05, 0.2, s), 0.03);
            }
        } else {
            m.glow(RED, BLINK + k as f32 * 0.1);
            m.chip(1.57, 0.0, 0.0, 0.012, 0.05, 0.14);
        }
    });
    // The bridge.
    m.paint(HULL);
    m.lathe(0.0, 0.3, 0.0, &[(0.62, 0.0), (0.56, 0.22), (0.5, 0.22)], 12);
    m.glow(CYAN, STEADY);
    m.lathe(0.0, 0.52, 0.0, &[(0.5, 0.0), (0.44, 0.16)], 12);
    m.metal(STEEL);
    m.dome(0.0, 0.68, 0.0, &[(0.46, 0.0), (0.36, 0.12), (0.0, 0.2)], 12);
    m.mast(0.0, 0.86, 0.0, 0.7, RED, 0.2);
    // The great gun.
    m.metal(IRON);
    m.lathe(0.0, -1.5, 0.0, &[(0.2, 0.0), (0.3, 0.06), (0.26, 0.5), (0.44, 0.9), (0.5, 1.0)], 14);
    m.metal(DARK);
    m.lathe(0.0, -1.5, 0.0, &[(0.12, 0.2), (0.2, 0.0)], 14);
    for k in 0..3 {
        m.glow(LAVA, RUN + k as f32 * 0.3);
        m.torus(0.0, -1.12 + 0.2 * k as f32, 0.0, 0.31 + 0.03 * k as f32, 0.03, 16, 5);
    }
    m.glow(LAVA, BREATHE);
    m.lathe(0.0, -1.44, 0.0, &[(0.0, 0.0), (0.15, 0.0)], 10);
    m.halo(0.0, -1.6, 0.0, 0.7, 0.6);
    // Jets.
    m.round(4, |m, _| {
        m.with(Mat4::from_rotation_y(TAU / 8.0), |m| {
            m.metal(IRON);
            m.pipe(&[v(1.0, -0.2, 0.0), v(1.3, -0.4, 0.0)], 0.1, 0.08);
            m.lathe(1.3, -0.72, 0.0, &[(0.14, 0.0), (0.2, 0.2), (0.2, 0.42), (0.1, 0.5)], 10);
            m.glow(CYAN, STEADY);
            m.lathe(1.3, -0.7, 0.0, &[(0.0, 0.0), (0.12, 0.0)], 8);
            m.with(shift(1.3, -0.7, 0.0) * Mat4::from_rotation_x(PI), |m| m.flame(0.0, 0.0, 0.0, 0.15, 0.9, 0.9));
        });
    });
    // A ring of lights turning the other way.
    m.turning(Vec3::ZERO, Vec3::Y, -0.5, 0.0);
    m.metal(IRON);
    m.torus(0.0, -0.3, 0.0, 1.05, 0.035, 28, 5);
    m.round(6, |m, k| {
        m.team_glow(BREATHE + k as f32 * 0.16);
        m.lamp(1.05, -0.36, 0.0, 0.05);
    });
    m.still();
}
