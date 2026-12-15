//! The buildings only one kind of world can raise.

use super::buildings::{plinth, yard};
use super::*;

pub(super) fn build(m: &mut Kit, kind: usize) {
    match kind {
        0 => academy(m),
        1 => tidal(m),
        2 => spire(m),
        3 => cryo(m),
        4 => forge(m),
        5 => brood(m),
        6 => driver(m),
        7 => harbor(m),
        _ => phase(m),
    }
}

/// A crystal: two pyramids foot to foot, `r` across and `h` tall, its middle at (x, y, z).
fn crystal(m: &mut Kit, x: f32, y: f32, z: f32, r: f32, h: f32) {
    m.prism(x, y - h * 0.45, z, 0.0, r, h * 0.45, 4);
    m.prism(x, y, z, r, 0.0, h * 0.55, 4);
}

/// Academy: a rotunda in a ring of columns, a globe of light turning under its glass dome.
fn academy(m: &mut Kit) {
    let y = yard(m, 3.2, 2.9);
    m.paint(BONE);
    m.prism(0.0, y, 0.0, 1.5, 1.5, 0.1, 12);
    m.prism(0.0, y + 0.1, 0.0, 1.38, 1.38, 0.1, 12);
    let y1 = y + 0.2;
    m.lathe(0.0, y1, 0.0, &[(0.8, 0.0), (0.8, 1.2)], 20);
    m.glow(WARM, STEADY);
    m.round(10, |m, k| {
        if k != 0 {
            m.windows(0.0, y1 + 0.68, 0.806, 1, 1, 0.13, 0.56, 0.0, 0.0);
        }
    });
    m.metal(GOLD);
    m.slab(0.0, y1, 0.8, 0.42, 0.8, 0.08);
    m.glow(WARM, STEADY);
    m.chip(0.0, y1 + 0.04, 0.845, 0.26, 0.66, 0.01);
    m.halo(0.0, y1 + 0.3, 1.1, 0.5, 0.3);
    m.round(12, |m, _| {
        m.with(Mat4::from_rotation_y(TAU / 24.0), |m| {
            m.paint(BONE);
            m.lathe(1.14, y1, 0.0, &[(0.1, 0.0), (0.1, 0.05), (0.07, 0.08), (0.06, 1.1), (0.1, 1.15), (0.1, 1.2)], 8);
        });
    });
    m.paint(BONE);
    m.band(0.0, y1 + 1.2, 0.0, 0.78, 1.27, 0.14, 24);
    m.team(1.0);
    m.band(0.0, y1 + 1.34, 0.0, 0.9, 1.2, 0.07, 24);
    m.paint(BONE);
    m.lathe(0.0, y1 + 1.41, 0.0, &[(1.12, 0.0), (0.92, 0.1), (0.9, 0.1)], 24);
    // The globe, and the dome over it.
    let yg = y1 + 1.82;
    m.turning(v(0.0, yg, 0.0), Vec3::Y, 0.7, 0.0);
    m.glow(CYAN, BREATHE);
    for tilt in [0.0, 1.05, 2.1] {
        m.with(shift(0.0, yg, 0.0) * Mat4::from_rotation_z(FRAC_PI_2) * Mat4::from_rotation_x(tilt), |m| m.torus(0.0, 0.0, 0.0, 0.3, 0.012, 20, 4));
    }
    m.torus(0.0, yg, 0.0, 0.3, 0.012, 20, 4);
    m.ball(0.0, yg, 0.0, 0.07, 0.07, 0.07, 6, 0.0);
    m.halo(0.0, yg, 0.0, 0.6, 0.5);
    m.still();
    m.glass(0xBFE8F2);
    m.orb(v(0.0, y1 + 1.5, 0.0), v(0.9, 0.8, 0.9), 20, 0.5, 0.0);
    m.metal(GOLD);
    m.round(8, |m, _| {
        let pts: Vec<Vec3> = (0..=5).map(|j| { let t = j as f32 / 5.0 * FRAC_PI_2 * 0.94; v(0.91 * t.cos(), y1 + 1.5 + 0.81 * t.sin(), 0.0) }).collect();
        m.arc(&pts, 0.022);
    });
    m.lathe(0.0, y1 + 2.27, 0.0, &[(0.16, 0.0), (0.16, 0.08), (0.08, 0.14), (0.03, 0.4), (0.0, 0.42)], 8);
    m.glow(WARM, BREATHE);
    m.lamp(0.0, y1 + 2.74, 0.0, 0.05);
    // The steps and what flanks them.
    m.paint(BONE);
    for k in 0..3 {
        m.slab(0.0, y + 0.07 * k as f32, 1.5 - 0.11 * k as f32, 0.9, 0.07, 0.24);
    }
    m.both(|m| {
        m.paint(BONE);
        m.taper(0.75, y, 1.35, 0.22, 0.9, 0.22, 0.5, 0.5);
        m.team(1.0);
        m.chip(0.75, y + 0.35, 1.47, 0.14, 0.4, 0.01);
        m.glow(WARM, BREATHE + 0.4);
        m.lamp(0.75, y + 0.98, 1.35, 0.06);
        m.paint(MOSS);
        m.ball(1.35, y + 0.2, 0.9, 0.2, 0.2, 0.2, 7, 0.0);
        m.ball(1.35, y + 0.22, -0.9, 0.24, 0.24, 0.24, 7, 0.0);
    });
}

/// Tidal Works: a great wheel turning in a race of water, a powerhouse behind it.
fn tidal(m: &mut Kit) {
    let y = yard(m, 3.2, 2.7);
    // The race.
    m.paint(SLATE);
    m.slab(0.0, y, 0.35, 1.1, 0.12, 1.9);
    m.gloss(0x2E7FA8);
    m.chip(0.0, y + 0.12, 0.35, 0.94, 0.012, 1.76);
    for k in 0..5 {
        m.glow(CYAN, RUN + k as f32 * 0.19);
        m.chip(0.0, y + 0.135, 1.1 - 0.37 * k as f32, 0.7, 0.004, 0.04);
    }
    // The piers and the wheel.
    let (wy, wz) = (y + 0.92, 0.35);
    m.both(|m| {
        m.metal(STEEL);
        m.taper(0.72, y, wz, 0.3, 1.0, 0.8, 0.7, 0.5);
        m.team(1.0);
        m.with(shift(0.72, wy, wz) * Mat4::from_rotation_z(FRAC_PI_2), |m| m.lathe(0.0, -0.2, 0.0, &[(0.0, 0.0), (0.16, 0.0), (0.16, 0.4), (0.0, 0.4)], 10));
    });
    m.turning(v(0.0, wy, wz), Vec3::X, 1.1, 0.0);
    m.with(shift(0.0, wy, wz) * Mat4::from_rotation_z(FRAC_PI_2), |m| {
        m.metal(IRON);
        m.lathe(0.0, -0.56, 0.0, &[(0.0, 0.0), (0.1, 0.0), (0.1, 1.12), (0.0, 1.12)], 8);
        for s in [-0.36, 0.36] {
            m.metal(HULL);
            m.torus(0.0, s, 0.0, 0.84, 0.045, 28, 5);
            m.metal(IRON);
            m.round(6, |m, _| m.rod(v(0.1, s, 0.0), v(0.84, s, 0.0), 0.025));
        }
        m.round(12, |m, k| {
            if k % 3 == 0 {
                m.team(1.0);
            } else {
                m.metal(STEEL);
            }
            m.with(shift(0.8, 0.0, 0.0) * Mat4::from_rotation_y(0.5), |m| m.slab(0.0, -0.36, 0.0, 0.26, 0.72, 0.03));
        });
    });
    m.still();
    m.glow(CYAN, BREATHE);
    m.halo(0.0, y + 0.25, wz, 1.1, 0.25);
    // Intakes.
    m.both(|m| {
        m.metal(IRON);
        m.pipe(&[v(1.55, y + 0.26, 1.05), v(1.0, y + 0.26, 1.05), v(0.56, y + 0.2, 1.05)], 0.15, 0.15);
        m.metal(STEEL);
        m.with(shift(1.2, y + 0.26, 1.05) * Mat4::from_rotation_z(FRAC_PI_2), |m| m.band(0.0, -0.04, 0.0, 0.15, 0.2, 0.08, 10));
    });
    // The powerhouse.
    m.paint(HULL);
    m.slab(0.0, y, -0.95, 2.5, 0.85, 0.62);
    m.metal(STEEL);
    m.taper(0.0, y + 0.85, -0.95, 2.6, 0.16, 0.72, 0.94, 0.7);
    m.team(1.0);
    m.chip(0.0, y + 0.66, -0.635, 2.3, 0.08, 0.01);
    m.glow(CYAN, STEADY);
    m.windows(0.0, y + 0.38, -0.635, 9, 1, 0.14, 0.24, 0.26, 0.0);
    for (k, x) in [-0.85, 0.0, 0.85].into_iter().enumerate() {
        m.metal(DARK);
        m.lathe(x, y + 1.0, -0.95, &[(0.0, 0.0), (0.13, 0.0), (0.13, 0.5), (0.0, 0.5)], 10);
        m.metal(STEEL);
        for f in 0..4 {
            m.band(x, y + 1.06 + 0.11 * f as f32, -0.95, 0.13, 0.2, 0.035, 10);
        }
        m.glow(CYAN, BREATHE + k as f32 * 0.3);
        m.lamp(x, y + 1.56, -0.95, 0.06);
    }
}

/// Sun Spire: a needle with a burning head, a field of mirrors throwing their light up to it.
fn spire(m: &mut Kit) {
    let y = plinth(m, 1.65, 6);
    m.paint(BONE);
    m.lathe(0.0, y, 0.0, &[(0.56, 0.0), (0.38, 0.45), (0.2, 1.5), (0.12, 3.3), (0.2, 3.5)], 12);
    m.team(1.0);
    m.band(0.0, y + 1.5, 0.0, 0.19, 0.27, 0.12, 12);
    m.band(0.0, y + 2.5, 0.0, 0.15, 0.22, 0.1, 12);
    let top = v(0.0, y + 3.86, 0.0);
    m.metal(GOLD);
    m.round(4, |m, _| m.arc(&[v(0.2, y + 3.5, 0.0), v(0.42, y + 3.8, 0.0), v(0.32, y + 4.15, 0.0), v(0.0, y + 4.3, 0.0)], 0.025));
    m.glow(WARM, BREATHE);
    m.ball(top.x, top.y, top.z, 0.26, 0.26, 0.26, 12, 0.0);
    m.halo(top.x, top.y, top.z, 0.9, 0.6);
    // The mirrors, and the light they throw.
    m.round(6, |m, k| {
        m.metal(IRON);
        m.tube(v(1.2, y, 0.0), v(1.2, y + 0.5, 0.0), 0.05, 0.04, 6);
        m.with(shift(1.2, y + 0.56, 0.0) * Mat4::from_rotation_z(0.6), |m| {
            m.metal(GOLD);
            m.slab(0.0, -0.03, 0.0, 0.66, 0.03, 0.58);
            m.gloss(GLASS);
            m.chip(0.0, 0.0, 0.0, 0.6, 0.012, 0.52);
        });
        m.glow(WARM, BREATHE + k as f32 * 0.16);
        m.span(v(1.2, y + 0.6, 0.0), top, |m, len| m.beam(0.0, 0.0, 0.0, 0.1, 0.03, len, 0.16));
    });
    // A crown of mirrors turning under the head.
    m.turning(Vec3::ZERO, Vec3::Y, 0.4, 0.0);
    m.round(6, |m, _| {
        m.metal(GOLD);
        m.rod(v(0.15, y + 3.2, 0.0), v(0.62, y + 3.05, 0.0), 0.018);
        m.with(shift(0.7, y + 3.05, 0.0) * Mat4::from_rotation_z(-0.9), |m| {
            m.gloss(GLASS);
            m.slab(0.0, 0.0, 0.0, 0.34, 0.02, 0.3);
        });
    });
    m.still();
    // Three great petals part way up.
    m.round(3, |m, _| {
        m.with(Mat4::from_rotation_y(0.5), |m| {
            m.gloss(GLASS);
            m.wing(v(0.24, y + 1.0, -0.22), v(0.24, y + 1.0, 0.22), v(1.0, y + 1.75, -0.12), v(1.0, y + 1.75, 0.12), 0.05);
            m.metal(GOLD);
            m.rod(v(0.2, y + 0.9, 0.0), v(1.02, y + 1.72, 0.0), 0.022);
        });
    });
}

/// Cryo Vault: a frosted dome behind a vault door, tanks breathing cold and ice growing
/// round it.
fn cryo(m: &mut Kit) {
    let y = plinth(m, 1.65, 8);
    let shell = [(1.18, 0.0), (1.12, 0.42), (0.82, 0.84), (0.32, 1.02), (0.0, 1.05)];
    m.metal(ICE);
    m.dome(0.0, y, 0.0, &shell, 20);
    m.team(1.0);
    m.band(0.0, y, 0.0, 1.16, 1.24, 0.12, 20);
    m.metal(STEEL);
    m.round(6, |m, _| {
        m.with(Mat4::from_rotation_y(TAU / 12.0), |m| {
            let pts: Vec<Vec3> = shell.iter().map(|p| v(p.0 * 1.02, y + p.1 * 1.02, 0.0)).collect();
            m.arc(&pts[..4], 0.035);
        });
    });
    m.metal(IRON);
    m.lathe(0.0, y + 1.0, 0.0, &[(0.36, 0.0), (0.3, 0.14), (0.2, 0.14)], 10);
    m.glow(CYAN, BREATHE);
    m.lathe(0.0, y + 1.12, 0.0, &[(0.2, 0.0), (0.0, 0.0)], 10);
    m.halo(0.0, y + 1.35, 0.0, 0.7, 0.3);
    // The door, its wheel turning.
    m.with(shift(0.0, y + 0.5, 1.02) * forward(), |m| {
        m.metal(IRON);
        m.slab(0.0, -0.2, -0.05, 1.0, 0.36, 1.0);
        m.metal(STEEL);
        m.lathe(0.0, 0.16, 0.0, &[(0.4, 0.0), (0.4, 0.07), (0.3, 0.1), (0.0, 0.1)], 14);
        m.glow(CYAN, BREATHE);
        m.band(0.0, 0.16, 0.0, 0.4, 0.44, 0.03, 14);
        m.turning(Vec3::ZERO, Vec3::Y, 0.6, 0.0);
        m.metal(IRON);
        m.torus(0.0, 0.3, 0.0, 0.2, 0.022, 12, 4);
        m.round(3, |m, _| m.rod(v(-0.2, 0.3, 0.0), v(0.2, 0.3, 0.0), 0.018));
        m.tube(v(0.0, 0.24, 0.0), v(0.0, 0.32, 0.0), 0.04, 0.04, 6);
        m.still();
    });
    // Tanks.
    for (k, a) in [2.0f32, 3.2, 4.4].into_iter().enumerate() {
        let (x, z) = (1.32 * a.cos(), 1.32 * a.sin());
        m.paint(HULL);
        m.tank(x, y, z, 0.2, 0.75);
        m.glow(CYAN, BREATHE + k as f32 * 0.3);
        m.band(x, y + 0.36, z, 0.2, 0.215, 0.07, 12);
        m.metal(STEEL);
        m.pipe(&[v(x, y + 0.82, z), v(x, y + 1.0, z), v(x * 0.62, y + 0.9, z * 0.62)], 0.04, 0.04);
        m.glow(CYAN, BREATHE + k as f32 * 0.3);
        m.halo(x, y + 0.5, z, 0.5, 0.2);
    }
    // Ice.
    for (x, z, s, lean) in [(1.25, 0.6, 1.0, 0.3), (1.05, 0.95, 0.7, -0.4), (1.45, 0.3, 0.5, 0.5), (-1.2, 0.75, 0.9, -0.3), (-0.95, 1.05, 0.55, 0.45), (0.5, -1.4, 0.6, 0.2)] {
        m.gloss(ICE);
        m.with(shift(x, y, z) * Mat4::from_rotation_z(lean) * Mat4::from_rotation_x(lean * 0.6), |m| m.prism(0.0, -0.05, 0.0, 0.14 * s, 0.0, 0.75 * s, 5));
    }
}

/// Deep Forge: a furnace with burning stacks, gears turning on its flank and a hammer working.
fn forge(m: &mut Kit) {
    let y = yard(m, 3.2, 2.7);
    let (fx, fz) = (-0.35, -0.35);
    m.metal(DARK);
    m.taper(fx, y, fz, 1.9, 1.15, 1.5, 0.84, 0.84);
    m.metal(IRON);
    m.slab(fx, y + 0.5, fz, 1.84, 0.08, 1.44);
    m.slab(fx, y + 1.15, fz, 1.7, 0.1, 1.36);
    m.team(1.0);
    m.slab(fx, y + 1.25, fz, 1.2, 0.05, 0.9);
    // The mouth, the crucible and the run of metal between them.
    let front = fz + 0.72;
    m.metal(IRON);
    m.slab(fx, y, front, 0.9, 0.66, 0.16);
    m.glow(LAVA, BREATHE);
    m.chip(fx, y + 0.06, front + 0.085, 0.66, 0.46, 0.01);
    m.halo(fx, y + 0.3, front + 0.3, 0.9, 0.5);
    m.metal(IRON);
    m.taper(fx, y + 0.66, front + 0.1, 1.0, 0.2, 0.4, 0.7, 0.5);
    m.lathe(fx, y, 1.0, &[(0.2, 0.0), (0.34, 0.26), (0.34, 0.32), (0.27, 0.32), (0.2, 0.1)], 12);
    m.glow(LAVA, BREATHE + 0.4);
    m.lathe(fx, y + 0.27, 1.0, &[(0.27, 0.0), (0.0, 0.0)], 12);
    m.halo(fx, y + 0.4, 1.0, 0.6, 0.5);
    for k in 0..4 {
        m.glow(LAVA, RUN + k as f32 * 0.24);
        m.chip(fx, y, front + 0.12 + 0.1 * k as f32, 0.12, 0.012, 0.08);
    }
    // Stacks.
    for (k, (x, z, h)) in [(-0.85, -0.6, 1.5), (-0.3, -0.75, 1.9), (0.2, -0.5, 1.1)].into_iter().enumerate() {
        m.metal(IRON);
        m.lathe(x, y + 1.25, z, &[(0.2, 0.0), (0.14, h), (0.19, h + 0.06), (0.19, h + 0.14), (0.11, h + 0.14)], 10);
        m.team(0.9);
        m.band(x, y + 1.25 + h * 0.55, z, 0.16, 0.19, 0.1, 10);
        m.glow(LAVA, BREATHE + k as f32 * 0.3);
        m.lathe(x, y + 1.36 + h, z, &[(0.12, 0.0), (0.0, 0.0)], 10);
        m.halo(x, y + 1.5 + h, z, 0.5, 0.6);
    }
    // Gears.
    let gear = |m: &mut Kit, r: f32, n: u32| {
        m.metal(IRON);
        m.prism(0.0, -0.06, 0.0, r, r, 0.12, n);
        m.round(n, |m, _| m.chip(r * 1.02, -0.05, 0.0, r * 0.22, 0.1, r * 0.2));
        m.metal(STEEL);
        m.prism(0.0, -0.09, 0.0, r * 0.3, r * 0.3, 0.18, 6);
    };
    let side = fx + 0.86;
    m.turning(v(side, y + 0.62, -0.1), Vec3::X, 0.8, 0.0);
    m.with(shift(side, y + 0.62, -0.1) * Mat4::from_rotation_z(FRAC_PI_2), |m| gear(m, 0.42, 12));
    m.turning(v(side, y + 0.34, -0.72), Vec3::X, -1.6, 0.0);
    m.with(shift(side, y + 0.34, -0.72) * Mat4::from_rotation_z(FRAC_PI_2), |m| gear(m, 0.22, 6));
    m.still();
    // The hammer and its anvil.
    let (hx, hz) = (1.2, 0.72);
    m.metal(IRON);
    m.taper(hx, y, hz, 0.4, 0.3, 0.36, 0.6, 0.7);
    m.slab(hx, y + 0.3, hz, 0.42, 0.08, 0.3);
    m.glow(LAVA, BREATHE + 0.7);
    m.chip(hx, y + 0.38, hz, 0.24, 0.05, 0.1);
    m.halo(hx, y + 0.45, hz, 0.35, 0.5);
    m.metal(DARK);
    m.slab(0.55, y, hz, 0.18, 1.2, 0.2);
    m.turning(v(0.55, y + 1.08, hz), Vec3::Z, 3.2, 0.2);
    m.metal(STEEL);
    m.slab(0.87, y + 1.02, hz, 0.86, 0.12, 0.12);
    m.metal(DARK);
    m.slab(hx, y + 0.62, hz, 0.26, 0.46, 0.26);
    m.still();
}

/// Brood Vat: a bubbling vat under bone claws, with sacs swelling on stalks round it.
fn brood(m: &mut Kit) {
    let y = plinth(m, 1.6, 7);
    m.paint(CHITIN);
    m.lathe(0.0, y, 0.0, &[(0.92, 0.0), (1.02, 0.3), (0.84, 0.7), (0.66, 0.78), (0.6, 0.6)], 14);
    m.team(1.0);
    m.band(0.0, y + 0.3, 0.0, 1.0, 1.07, 0.1, 14);
    m.glow(ACID, BREATHE);
    m.lathe(0.0, y + 0.66, 0.0, &[(0.62, 0.0), (0.0, 0.0)], 14);
    m.halo(0.0, y + 0.8, 0.0, 1.0, 0.45);
    for (k, (x, z, r)) in [(0.2, 0.1, 0.1), (-0.25, 0.2, 0.07), (0.05, -0.3, 0.12), (-0.3, -0.15, 0.06)].into_iter().enumerate() {
        m.glow(ACID, BLINK + k as f32 * 0.23);
        m.ball(x, y + 0.68, z, r, r, r, 6, 0.0);
    }
    // Claws arching over, a heart hung between them.
    m.round(5, |m, _| {
        m.paint(BONE);
        m.pipe(&[v(1.1, y, 0.0), v(1.38, y + 0.85, 0.0), v(1.1, y + 1.65, 0.0), v(0.55, y + 2.0, 0.0), v(0.2, y + 1.85, 0.0)], 0.11, 0.02);
        m.team(1.0);
        m.with(shift(1.36, y + 0.85, 0.0), |m| m.slab(0.06, -0.25, 0.0, 0.06, 0.5, 0.2));
    });
    m.glow(ACID, BREATHE + 0.5);
    m.ball(0.0, y + 1.6, 0.0, 0.24, 0.3, 0.24, 10, 0.0);
    m.halo(0.0, y + 1.6, 0.0, 0.8, 0.6);
    m.paint(CHITIN);
    m.torus(0.0, y + 1.66, 0.0, 0.235, 0.025, 12, 4);
    m.rod(v(0.0, y + 1.88, 0.0), v(0.0, y + 2.0, 0.0), 0.03);
    // Sacs.
    for (k, (a, d, h, r)) in [(0.6f32, 1.25, 0.7, 0.3), (1.9, 1.3, 1.0, 0.24), (3.1, 1.2, 0.5, 0.34), (4.4, 1.32, 0.85, 0.22), (5.5, 1.22, 0.4, 0.2)].into_iter().enumerate() {
        let (x, z) = (d * a.cos(), d * a.sin());
        m.paint(CHITIN);
        m.pipe(&[v(x * 0.8, y, z * 0.8), v(x * 0.86, y + h * 0.6, z * 0.86), v(x, y + h, z)], 0.07, 0.04);
        m.glow(ACID, BREATHE + k as f32 * 0.19);
        m.ball(x, y + h + r * 0.8, z, r, r * 1.15, r, 10, 0.0);
        m.halo(x, y + h + r * 0.8, z, r * 2.2, 0.4);
        m.paint(CHITIN);
        m.torus(x, y + h + r * 0.5, z, r * 0.92, r * 0.1, 10, 4);
        m.ball(x, y + h + r * 1.9, z, r * 0.3, r * 0.2, r * 0.3, 6, 0.0);
    }
    for (x, z) in [(0.9f32, 1.0), (1.02, 0.86), (0.82, 0.84), (-1.25, 0.3), (-1.3, 0.12), (0.2, -1.35)] {
        m.glow(ACID, BREATHE + x.abs() * 0.3);
        m.ball(x, y + 0.07, z, 0.08, 0.1, 0.08, 6, 0.0);
    }
}

/// Mass Driver: a long gun of rails and coils, light running up it to the muzzle.
fn driver(m: &mut Kit) {
    let y = plinth(m, 1.65, 8);
    m.metal(IRON);
    m.lathe(0.0, y, 0.0, &[(0.95, 0.0), (0.9, 0.24), (0.6, 0.3), (0.0, 0.3)], 16);
    m.metal(STEEL);
    m.band(0.0, y + 0.1, 0.0, 0.93, 1.0, 0.07, 16);
    m.both(|m| {
        m.metal(IRON);
        m.taper(0.5, y + 0.3, -0.2, 0.2, 1.0, 0.8, 1.0, 0.5);
        m.team(1.0);
        m.with(shift(0.62, y + 1.15, -0.2) * Mat4::from_rotation_z(FRAC_PI_2), |m| m.lathe(0.0, -0.05, 0.0, &[(0.0, 0.0), (0.2, 0.0), (0.2, 0.1), (0.0, 0.1)], 10));
    });
    m.with(shift(0.0, y + 1.15, -0.2) * Mat4::from_rotation_x(-0.55), |m| {
        m.both(|m| {
            m.paint(HULL);
            m.zbox(0.17, 0.0, -1.3, 0.1, 0.34, 3.6, 1.0, 0.8);
            m.metal(DARK);
            m.with(shift(0.42, -0.05, -1.45) * forward(), |m| m.lathe(0.0, 0.0, 0.0, &[(0.0, 0.0), (0.13, 0.0), (0.13, 0.7), (0.0, 0.7)], 8));
        });
        m.metal(IRON);
        m.zbox(0.0, -0.22, -1.3, 0.3, 0.16, 3.3, 0.7, 0.7);
        m.metal(DARK);
        m.zbox(0.0, -0.02, -1.8, 0.7, 0.62, 0.55, 1.0, 1.0);
        m.team(1.0);
        m.zbox(0.0, 0.31, -1.75, 0.5, 0.05, 0.45, 1.0, 1.0);
        for k in 0..9 {
            m.with(shift(0.0, 0.0, -1.0 + 0.36 * k as f32) * forward(), |m| {
                m.metal(STEEL);
                m.band(0.0, -0.05, 0.0, 0.3, 0.37, 0.1, 10);
                m.glow(CYAN, RUN + k as f32 / 9.0 * 0.95);
                m.band(0.0, -0.02, 0.0, 0.36, 0.39, 0.04, 10);
            });
        }
        m.glow(CYAN, BREATHE);
        m.lamp(0.0, 0.0, 2.36, 0.07);
        m.halo(0.0, 0.0, 2.4, 0.5, 0.5);
    });
    m.metal(STEEL);
    m.truss(v(0.0, y + 0.3, 0.72), v(0.0, y + 1.36, 0.73), 0.44, 0.26, 3);
    // Shot, a cab and an aerial.
    for k in 0..4 {
        m.metal(DARK);
        m.lathe(-1.0 + 0.2 * (k % 2) as f32, y + 0.14 * (k / 2) as f32, 0.85, &[(0.0, 0.0), (0.09, 0.0), (0.09, 0.13), (0.0, 0.13)], 8);
    }
    m.paint(HULL);
    m.slab(-1.05, y, -0.75, 0.5, 0.5, 0.5);
    m.glow(CYAN, STEADY);
    m.windows(-1.05, y + 0.32, -0.495, 2, 1, 0.16, 0.14, 0.2, 0.0);
    m.team(1.0);
    m.slab(-1.05, y + 0.5, -0.75, 0.56, 0.05, 0.56);
    m.mast(-1.2, y + 0.55, -0.9, 0.9, RED, 0.4);
}

/// Sky Harbor: a mooring mast under gas cells, a docking ring, and an airship on its rounds.
fn harbor(m: &mut Kit) {
    let y = plinth(m, 1.55, 8);
    m.metal(STEEL);
    m.truss(v(0.0, y, 0.0), v(0.0, y + 2.6, 0.0), 0.56, 0.2, 6);
    m.metal(IRON);
    m.lathe(0.0, y + 2.6, 0.0, &[(0.16, 0.0), (0.2, 0.08), (0.1, 0.2), (0.0, 0.2)], 8);
    // The docking ring.
    m.torus(0.0, y + 1.5, 0.0, 1.05, 0.05, 32, 5);
    m.round(4, |m, k| {
        m.metal(IRON);
        m.rod(v(0.18, y + 1.5, 0.0), v(1.05, y + 1.5, 0.0), 0.028);
        m.rod(v(0.2, y + 0.9, 0.0), v(1.05, y + 1.5, 0.0), 0.02);
        m.metal(STEEL);
        m.slab(1.3, y + 1.46, 0.0, 0.5, 0.06, 0.26);
        m.team(1.0);
        m.slab(1.5, y + 1.52, 0.0, 0.1, 0.1, 0.3);
        m.glow(CYAN, RUN + k as f32 * 0.24);
        m.lamp(1.56, y + 1.66, 0.0, 0.04);
    });
    // The cells.
    let cell = |m: &mut Kit, x: f32, yy: f32, z: f32, r: f32, hex: u32| {
        m.paint(hex);
        m.ball(x, yy, z, r, r * 0.68, r, 14, 0.0);
        m.team(1.0);
        m.torus(x, yy, z, r * 1.0, r * 0.06, 16, 4);
        m.metal(IRON);
        m.lathe(x, yy - r * 0.8, z, &[(r * 0.18, 0.0), (r * 0.3, r * 0.16)], 8);
    };
    cell(m, 0.0, y + 3.5, 0.0, 0.82, SAND);
    m.metal(DARK);
    m.round(4, |m, _| m.rod(v(0.6, y + 3.2, 0.0), v(0.1, y + 2.75, 0.0), 0.012));
    for (a, d, h, r) in [(0.9f32, 1.05, 2.75, 0.4), (3.0, 1.1, 2.95, 0.34), (5.0, 1.0, 2.6, 0.3)] {
        let (x, z) = (d * a.cos(), d * a.sin());
        cell(m, x, y + h, z, r, BONE);
        m.metal(DARK);
        m.rod(v(x, y + h - r * 0.8, z), v(x * 0.15, y + 2.3, z * 0.15), 0.012);
    }
    m.glow(WARM, BLINK);
    m.lamp(0.0, y + 4.1, 0.0, 0.05);
    // The airship.
    m.turning(Vec3::ZERO, Vec3::Y, 0.45, 0.0);
    m.with(shift(1.75, y + 2.25, 0.0), |m| {
        m.paint(HULL);
        m.ball(0.0, 0.0, 0.0, 0.17, 0.17, 0.46, 12, 0.0);
        m.team(1.0);
        m.with(forward(), |m| m.band(0.0, -0.05, 0.0, 0.165, 0.18, 0.1, 12));
        m.metal(IRON);
        m.slab(0.0, -0.26, -0.05, 0.1, 0.09, 0.26);
        m.glow(WARM, STEADY);
        m.chip(0.0, -0.22, -0.185, 0.07, 0.04, 0.01);
        m.team(0.9);
        m.wing(v(0.0, 0.1, 0.25), v(0.0, 0.1, 0.46), v(0.0, 0.34, 0.36), v(0.0, 0.34, 0.5), 0.03);
        m.wing(v(0.1, 0.0, 0.25), v(0.1, 0.0, 0.46), v(0.32, 0.0, 0.36), v(0.32, 0.0, 0.5), 0.03);
        m.wing(v(-0.1, 0.0, 0.25), v(-0.1, 0.0, 0.46), v(-0.32, 0.0, 0.36), v(-0.32, 0.0, 0.5), 0.03);
        m.glow(RED, BLINK + 0.5);
        m.lamp(0.0, -0.32, -0.05, 0.03);
    });
    m.still();
    m.paint(HULL);
    m.tank(-0.95, y, 0.7, 0.2, 0.5);
    m.metal(STEEL);
    m.pipe(&[v(-0.95, y + 0.55, 0.7), v(-0.95, y + 0.8, 0.7), v(-0.2, y + 0.8, 0.15)], 0.04, 0.04);
}

/// Phase Lab: a crystal turning in three claws, shards circling it.
fn phase(m: &mut Kit) {
    let y = plinth(m, 1.55, 6);
    m.metal(STEEL);
    m.lathe(0.0, y, 0.0, &[(0.98, 0.0), (0.88, 0.26), (0.5, 0.34), (0.0, 0.34)], 12);
    m.team(1.0);
    m.band(0.0, y + 0.08, 0.0, 0.95, 1.02, 0.1, 12);
    for k in 0..3 {
        m.glow(VIOLET, RUN + k as f32 * 0.3);
        m.band(0.0, y + 0.3 + 0.012 * k as f32, 0.0, 0.3 + 0.16 * k as f32, 0.36 + 0.16 * k as f32, 0.03, 12);
    }
    m.glow(VIOLET, BREATHE);
    m.beam(0.0, y + 0.36, 0.0, 0.28, 0.1, 1.2, 0.35);
    m.round(3, |m, k| {
        m.metal(IRON);
        m.pipe(&[v(0.78, y + 0.26, 0.0), v(1.12, y + 1.0, 0.0), v(1.0, y + 1.9, 0.0), v(0.62, y + 2.4, 0.0)], 0.1, 0.03);
        m.team(1.0);
        m.slab(1.14, y + 0.8, 0.0, 0.08, 0.5, 0.2);
        m.glow(VIOLET, BLINK + k as f32 * 0.3);
        m.lamp(0.6, y + 2.42, 0.0, 0.05);
    });
    // The crystal.
    let yc = y + 1.75;
    m.turning(v(0.0, yc, 0.0), Vec3::Y, 0.8, 0.0);
    m.glow(VIOLET, BREATHE);
    crystal(m, 0.0, yc, 0.0, 0.42, 1.3);
    m.halo(0.0, yc, 0.0, 1.3, 0.7);
    m.turning(v(0.0, yc, 0.0), Vec3::Y, -1.3, 0.0);
    for (k, (a, d, h)) in [(0.0f32, 0.85, 0.3), (1.6, 0.95, -0.25), (3.1, 0.8, 0.1), (4.6, 0.9, -0.45), (5.5, 0.7, 0.55)].into_iter().enumerate() {
        m.glow(VIOLET, BREATHE + k as f32 * 0.19);
        m.with(shift(d * a.cos(), yc + h, d * a.sin()) * Mat4::from_rotation_z(0.4 * a.sin()), |m| crystal(m, 0.0, 0.0, 0.0, 0.08, 0.3));
    }
    m.turning(v(0.0, yc, 0.0), Vec3::X, 0.5, 0.0);
    m.with(shift(0.0, yc, 0.0) * Mat4::from_rotation_z(0.3), |m| {
        m.metal(HULL);
        m.torus(0.0, 0.0, 0.0, 0.62, 0.02, 28, 5);
    });
    m.still();
    // Lab pods.
    for (a, s) in [(0.5f32, 1.0), (2.7, 0.8)] {
        m.with(Mat4::from_rotation_y(a) * shift(1.22, y, 0.0), |m| {
            m.paint(HULL);
            m.prism(0.0, 0.0, 0.0, 0.3 * s, 0.3 * s, 0.4 * s, 6);
            m.team(1.0);
            m.prism(0.0, 0.4 * s, 0.0, 0.33 * s, 0.2 * s, 0.1 * s, 6);
            m.glow(VIOLET, STEADY);
            m.chip(0.262 * s, 0.14 * s, 0.0, 0.01, 0.14 * s, 0.2 * s);
            m.metal(IRON);
            m.pipe(&[v(-0.2 * s, 0.3 * s, 0.0), v(-0.35, 0.36, 0.0), v(-0.42, 0.24, 0.0)], 0.04, 0.04);
        });
    }
}
