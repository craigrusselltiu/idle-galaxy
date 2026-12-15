//! The buildings a colony lives in: the hall, the diggings, the garden, the kiln, the barn,
//! the bazaar and the lodge.

use super::buildings::{plinth, yard};
use super::*;

/// Command: a round keep of plaster under a pointed roof in its owner's colours, a clock
/// over the door, a balcony, two turrets, a garden and bunting.
pub(super) fn command(m: &mut Kit) {
    let y = plinth(m, 2.05, 8);
    // The hall.
    m.stone(CONCRETE);
    m.lathe(0.0, y, 0.0, &[(1.28, 0.0), (1.22, 0.24), (1.14, 0.24)], 20);
    m.paint(HULL);
    m.lathe(0.0, y + 0.24, 0.0, &[(1.16, 0.0), (1.1, 0.96), (0.0, 0.96)], 20);
    m.planks(TIMBER);
    m.band(0.0, y + 1.1, 0.0, 1.06, 1.15, 0.08, 20);
    m.round(8, |m, k| {
        if k != 0 {
            m.window(0.0, y + 0.72, 1.135, 0.22, 0.28, k % 2 == 1);
        }
    });
    m.door(0.0, y, 1.21, 0.36, 0.5);
    // The porch.
    m.planks(TIMBER);
    m.both(|m| m.tube(v(0.36, y, 1.72), v(0.36, y + 0.86, 1.72), 0.035, 0.03, 5));
    m.roof(0.0, y + 0.86, 1.5, 0.84, 0.56, 0.3, 0.07, |m| m.team_tiles());
    // The skirt of roof round the hall, and a chimney through it.
    m.team_tiles();
    m.lathe(0.0, y + 1.2, 0.0, &[(1.0, 0.0), (1.5, -0.1), (1.52, -0.03), (0.9, 0.56), (0.8, 0.56)], 20);
    m.chimney(-0.82, y + 1.4, -0.7, 0.78);
    // Two turrets at the back.
    m.both(|m| {
        m.stone(CONCRETE);
        m.lathe(1.42, y, -0.62, &[(0.42, 0.0), (0.4, 0.2), (0.0, 0.2)], 10);
        m.paint(BONE);
        m.lathe(1.42, y + 0.2, -0.62, &[(0.38, 0.0), (0.34, 1.5), (0.0, 1.5)], 10);
        m.tiles(TILE);
        m.spire(1.42, y + 1.72, -0.62, 0.48, 0.74);
        m.with(shift(1.42, 0.0, -0.62) * Mat4::from_rotation_y(0.9), |m| m.window(0.0, y + 1.25, 0.352, 0.16, 0.22, false));
    });
    // The upper storey: a balcony round its foot, windows, and the clock.
    let y2 = y + 1.74;
    m.paint(HULL);
    m.lathe(0.0, y2 - 0.1, 0.0, &[(0.86, 0.0), (0.8, 1.0), (0.0, 1.0)], 16);
    m.planks(TIMBER);
    m.band(0.0, y2 - 0.02, 0.0, 0.82, 1.02, 0.05, 16);
    m.round(12, |m, _| m.chip(0.98, y2 + 0.03, 0.0, 0.035, 0.17, 0.035));
    m.torus(0.0, y2 + 0.21, 0.0, 0.98, 0.02, 24, 4);
    m.round(6, |m, k| m.with(Mat4::from_rotation_y(TAU / 12.0), |m| m.window(0.0, y2 + 0.48, 0.835, 0.18, 0.26, k % 2 == 0)));
    m.with(shift(0.0, y2 + 0.5, 0.8) * forward(), |m| {
        m.planks(TIMBER);
        m.lathe(0.0, 0.0, 0.0, &[(0.0, 0.0), (0.3, 0.0), (0.3, 0.07), (0.0, 0.07)], 16);
        m.paint(BONE);
        m.lathe(0.0, 0.0, 0.0, &[(0.25, 0.075), (0.0, 0.075)], 16);
        m.metal(DARK);
        m.round(12, |m, _| m.chip(0.21, 0.076, 0.0, 0.03, 0.004, 0.012));
        m.chip(0.05, 0.078, 0.0, 0.13, 0.008, 0.03);
        m.metal(GOLD);
        m.ball(0.0, 0.08, 0.0, 0.03, 0.015, 0.03, 6, 0.0);
    });
    // The roof.
    let y3 = y2 + 0.9;
    m.team_tiles();
    m.lathe(0.0, y3, 0.0, &[(0.7, 0.02), (1.16, -0.12), (1.17, -0.04), (0.6, 0.62), (0.2, 1.3), (0.0, 1.52)], 16);
    m.planks(TIMBER);
    m.band(0.0, y3 - 0.06, 0.0, 0.78, 0.86, 0.07, 16);
    m.metal(GOLD);
    m.ball(0.0, y3 + 1.56, 0.0, 0.08, 0.08, 0.08, 8, 0.0);
    m.metal(IRON);
    m.tube(v(0.0, y3 + 1.6, 0.0), v(0.0, y3 + 2.1, 0.0), 0.018, 0.012, 5);
    // The garden.
    m.tree(1.5, y, 0.95, 1.05, LEAF);
    m.pine(-1.62, y, 0.62, 1.0);
    m.bush(0.85, y, 1.5, 0.2, true);
    m.bush(-0.95, y, 1.45, 0.17, true);
    m.flowers(-1.3, y, 1.2, 5);
    m.flowers(1.1, y, 1.3, 4);
    m.both(|m| {
        m.lantern(0.62, y, 1.72, 0.62, 0.3);
        m.bunting(v(1.42, y + 2.44, -0.62), v(0.36, y + 1.16, 1.72), 7);
    });
    // The clock's long hand goes round.
    m.turning(v(0.0, y2 + 0.5, 0.0), Vec3::Z, -0.7, 0.0);
    m.metal(DARK);
    m.chip(0.0, y2 + 0.5, 0.884, 0.022, 0.21, 0.01);
    // A vane on the spire swings in the wind, and a ring of lights turns about it.
    m.turning(v(0.0, y3 + 1.9, 0.0), Vec3::Y, 0.5, 1.3);
    m.metal(GOLD);
    m.rod(v(0.0, y3 + 1.95, -0.3), v(0.0, y3 + 1.95, 0.32), 0.012);
    m.prism(0.0, y3 + 1.91, 0.34, 0.05, 0.0, 0.08, 4);
    m.team(1.0);
    m.leafed(&[v(0.0, y3 + 2.08, 0.0), v(0.0, y3 + 1.88, 0.0), v(0.0, y3 + 1.98, -0.4)]);
    m.turning(v(0.0, y3 + 1.0, 0.0), Vec3::Y, 0.5, 0.0);
    m.with(shift(0.0, y3 + 1.0, 0.0) * Mat4::from_rotation_z(0.3), |m| {
        m.team_glow(STEADY);
        m.torus(0.0, 0.0, 0.0, 0.62, 0.014, 32, 4);
        m.round(4, |m, k| {
            m.team_glow(BREATHE + k as f32 * 0.24);
            m.lamp(0.62, 0.0, 0.0, 0.04);
        });
    });
    m.still();
}

/// Mine: a timber headframe over a glowing shaft, a cottage with a smoking chimney, and a
/// cart of ore on its rails.
pub(super) fn mine(m: &mut Kit) {
    let y = yard(m, 3.1, 2.5);
    let (sx, sz) = (-0.75, 0.1);
    // The shaft.
    m.stone(CONCRETE);
    m.lathe(sx, y, sz, &[(0.64, 0.0), (0.6, 0.22), (0.44, 0.22), (0.44, 0.0)], 14);
    m.glow(WARM, BREATHE);
    m.lathe(sx, y + 0.05, sz, &[(0.44, 0.0), (0.0, 0.0)], 14);
    m.halo(sx, y + 0.15, sz, 0.95, 0.45);
    // The headframe: four timbers leaning in, braced, under a little roof.
    m.planks(TIMBER);
    for (px, pz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.tube(v(sx + px * 0.66, y, sz + pz * 0.66), v(sx + px * 0.3, y + 2.2, sz + pz * 0.3), 0.065, 0.055, 6);
    }
    m.with(shift(sx, 0.0, sz), |m| {
        m.round(4, |m, k| {
            for (h, w) in [(0.75, 0.54), (1.5, 0.42)] {
                m.rod(v(-w, y + h, w), v(w, y + h, w), 0.035);
            }
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            m.rod(v(-0.54 * s, y + 0.75, 0.54), v(0.42 * s, y + 1.5, 0.42), 0.028);
        })
    });
    m.slab(sx, y + 2.2, sz, 0.8, 0.08, 0.8);
    for (px, pz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.chip(sx + px * 0.32, y + 2.28, sz + pz * 0.32, 0.06, 0.42, 0.06);
    }
    m.roof(sx, y + 2.7, sz, 0.84, 0.84, 0.44, 0.1, |m| m.tiles(TILE));
    m.metal(DARK);
    m.rod(v(sx, y + 2.5, sz), v(sx, y + 0.72, sz), 0.012);
    m.planks(WOOD);
    m.lathe(sx, y + 0.5, sz, &[(0.0, 0.0), (0.12, 0.0), (0.16, 0.22), (0.12, 0.22), (0.1, 0.04)], 8);
    m.glow(HAZARD, BREATHE + 0.3);
    m.prism(sx, y + 0.6, sz, 0.07, 0.0, 0.26, 5);
    // The cottage.
    let (cx, cz) = (0.78, -0.6);
    m.stone(CONCRETE);
    m.slab(cx, y, cz, 1.28, 0.14, 1.06);
    m.paint(HULL);
    m.slab(cx, y + 0.14, cz, 1.2, 0.6, 0.98);
    m.roof(cx, y + 0.74, cz, 1.2, 0.98, 0.66, 0.11, |m| m.tiles(TILE));
    m.door(cx - 0.22, y, cz + 0.5, 0.26, 0.4);
    m.window(cx + 0.28, y + 0.46, cz + 0.49, 0.22, 0.22, true);
    m.window(cx, y + 1.02, cz + 0.49, 0.16, 0.16, false);
    m.with(shift(cx + 0.6, 0.0, cz) * Mat4::from_rotation_y(FRAC_PI_2), |m| m.window(0.0, y + 0.46, 0.0, 0.26, 0.22, false));
    m.chimney(cx - 0.36, y + 0.86, cz - 0.26, 0.72);
    // Rails, and a cart on them heaped with ore.
    m.metal(IRON);
    for s in [-0.1, 0.1] {
        m.rod(v(-0.3, y + 0.03, 0.8 + s), v(1.4, y + 0.03, 0.8 + s), 0.016);
    }
    m.planks(TIMBER);
    for k in 0..8 {
        m.chip(-0.2 + 0.21 * k as f32, y, 0.8, 0.06, 0.02, 0.34);
    }
    m.planks(WOOD);
    m.taper(0.45, y + 0.1, 0.8, 0.44, 0.22, 0.3, 1.2, 1.15);
    m.metal(DARK);
    for (wx, wz) in [(0.3, 0.92), (0.6, 0.92), (0.3, 0.68), (0.6, 0.68)] {
        m.ball(wx, y + 0.08, wz, 0.07, 0.07, 0.03, 8, 0.0);
    }
    m.paint(0x9C6B4B);
    m.ball(0.45, y + 0.3, 0.8, 0.2, 0.1, 0.13, 7, 0.0);
    for (k, (hx, hz, hex)) in [(0.36, 0.82, HAZARD), (0.5, 0.76, CYAN), (0.55, 0.86, HAZARD)].into_iter().enumerate() {
        m.glow(hex, BREATHE + k as f32 * 0.3);
        m.prism(hx, y + 0.32, hz, 0.045, 0.0, 0.16 + 0.04 * k as f32, 5);
    }
    // The heaps.
    for (hx, hz, r, h, hex) in [(1.18, 0.3, 0.36, 0.34, 0x9C6B4B), (0.86, 0.22, 0.22, 0.2, 0x86583C)] {
        m.paint(hex);
        m.prism(hx, y, hz, r, r * 0.15, h, 7);
    }
    for (k, (hx, hz)) in [(1.1, 0.34), (1.26, 0.24), (0.88, 0.24)].into_iter().enumerate() {
        m.glow(if k == 1 { CYAN } else { HAZARD }, BREATHE + 0.2 + k as f32 * 0.3);
        m.prism(hx, y + 0.2, hz, 0.04, 0.0, 0.2, 5);
    }
    m.halo(1.1, y + 0.4, 0.3, 0.5, 0.3);
    m.lantern(-1.36, y, 1.05, 0.7, 0.1);
    m.cask(1.36, y, 0.95, 0.26);
    m.bush(-1.32, y, -1.0, 0.18, true);
    m.pine(-0.1, y, -1.0, 0.8);
    // The winding wheel.
    m.turning(v(sx, y + 2.5, sz), Vec3::X, 2.2, 0.0);
    m.with(shift(sx, y + 2.5, sz) * Mat4::from_rotation_z(FRAC_PI_2), |m| {
        m.metal(IRON);
        m.torus(0.0, 0.0, 0.0, 0.2, 0.035, 14, 5);
        for k in 0..3 {
            let a = k as f32 * PI / 3.0;
            m.rod(v(-0.2 * a.cos(), 0.0, -0.2 * a.sin()), v(0.2 * a.cos(), 0.0, 0.2 * a.sin()), 0.018);
        }
    });
    m.still();
}

/// Farm: a garden under a dome of glass, a windmill turning beside it, and rows of
/// pumpkins.
pub(super) fn farm(m: &mut Kit) {
    let y = plinth(m, 1.62, 12);
    // The glasshouse.
    m.with(shift(-0.3, 0.0, 0.12), |m| {
        m.stone(CONCRETE);
        m.band(0.0, y, 0.0, 0.84, 1.0, 0.18, 20);
        m.leaf(MOSS);
        m.dome(0.0, y, 0.0, &[(0.88, 0.1), (0.5, 0.18), (0.0, 0.22)], 14);
        m.gloss(0x4FA3C8);
        m.lathe(0.3, y + 0.2, 0.34, &[(0.2, 0.0), (0.0, 0.0)], 10);
        for (k, (x, z, s, hex)) in [(-0.36, 0.2, 0.62, LEAF), (0.1, -0.4, 0.82, MOSS), (0.5, -0.1, 0.5, 0x8FCF68), (-0.3, -0.42, 0.46, 0x8FCF68), (-0.04, 0.04, 0.95, LEAF)].into_iter().enumerate() {
            m.tree(x, y + 0.14, z, s, hex);
            m.paint(if k % 2 == 0 { BERRY } else { PUMPKIN });
            for f in 0..3 {
                let a = f as f32 * 2.1 + k as f32;
                m.ball(x + a.cos() * 0.26 * s, y + 0.14 + (0.62 + 0.12 * f as f32) * s, z + a.sin() * 0.26 * s, 0.045, 0.045, 0.045, 5, 0.0);
            }
        }
        m.glow(WARM, BREATHE);
        m.halo(0.0, y + 0.6, 0.0, 0.9, 0.2);
        m.glass(GLASS);
        m.orb(v(0.0, y + 0.18, 0.0), v(0.95, 0.98, 0.95), 20, 0.5, 0.0);
        m.planks(BONE);
        m.round(6, |m, _| {
            let pts: Vec<Vec3> = (0..=6).map(|j| { let t = j as f32 / 6.0 * FRAC_PI_2 * 0.96; v(0.96 * t.cos(), y + 0.18 + 0.99 * t.sin(), 0.0) }).collect();
            m.arc(&pts, 0.03);
        });
        m.torus(0.0, y + 0.18 + 0.99 * 0.55, 0.0, 0.96 * 0.835, 0.025, 20, 4);
        m.metal(COPPER);
        m.lathe(0.0, y + 1.12, 0.0, &[(0.2, 0.0), (0.16, 0.1), (0.05, 0.16), (0.0, 0.3)], 10);
        m.door(0.0, y, 0.98, 0.26, 0.36);
    });
    // The windmill.
    let (wx, wz) = (1.02, -0.6);
    m.stone(CONCRETE);
    m.lathe(wx, y, wz, &[(0.42, 0.0), (0.38, 0.24), (0.0, 0.24)], 10);
    m.paint(HULL);
    m.lathe(wx, y + 0.24, wz, &[(0.36, 0.0), (0.25, 1.3), (0.0, 1.3)], 10);
    m.team_tiles();
    m.spire(wx, y + 1.56, wz, 0.36, 0.52);
    m.with(shift(wx, 0.0, wz), |m| {
        m.door(0.0, y, 0.39, 0.2, 0.32);
        m.window(0.0, y + 0.86, 0.3, 0.14, 0.18, true);
    });
    // Pumpkins in rows, a hive, and a fence along the front.
    for row in 0..3 {
        let z = 0.5 + 0.24 * row as f32;
        m.paint(0x6D4A36);
        m.chip(0.95, y - 0.01, z, 0.7, 0.03, 0.14);
        for k in 0..4 {
            let x = 0.68 + 0.18 * k as f32;
            m.leaf(LEAF);
            m.ball(x, y + 0.04, z, 0.07, 0.04, 0.07, 5, 0.0);
            if (row + k) % 2 == 0 {
                m.paint(PUMPKIN);
                m.ball(x + 0.03, y + 0.06, z + 0.02, 0.055, 0.045, 0.055, 6, 0.0);
            }
        }
    }
    m.thatch(STRAW);
    m.dome(-0.25, y, -1.22, &[(0.0, 0.0), (0.14, 0.0), (0.16, 0.12), (0.11, 0.24), (0.0, 0.3)], 8);
    m.paint(DARK);
    m.ball(-0.25, y + 0.08, -1.07, 0.035, 0.03, 0.02, 5, 0.0);
    m.fence(v(0.5, y, 1.3), v(1.25, y, 0.55));
    m.lantern(-1.22, y, 0.95, 0.6, 0.5);
    m.flowers(-1.15, y, -0.75, 5);
    m.bush(1.36, y, 0.1, 0.16, true);
    // The sails.
    let hub = v(wx, y + 1.36, wz + 0.36);
    m.planks(TIMBER);
    m.tube(v(wx, y + 1.36, wz + 0.2), hub + v(0.0, 0.0, 0.04), 0.045, 0.04, 6);
    m.turning(hub, Vec3::Z, 0.8, 0.0);
    for k in 0..4 {
        m.with(Mat4::from_translation(hub) * Mat4::from_rotation_z(k as f32 * FRAC_PI_2), |m| {
            m.planks(TIMBER);
            m.chip(0.0, 0.0, 0.0, 0.035, 0.95, 0.03);
            m.paint(BONE);
            m.chip(0.1, 0.24, 0.0, 0.18, 0.68, 0.012);
            m.planks(TIMBER);
            for r in 0..4 {
                m.chip(0.1, 0.26 + 0.2 * r as f32, 0.004, 0.19, 0.016, 0.016);
            }
        });
    }
    m.still();
}

/// Reactor: a kiln of copper round a core as warm as a hearth, rings of light turning about
/// it and two boilers letting off steam.
pub(super) fn reactor(m: &mut Kit) {
    let y = plinth(m, 1.65, 8);
    m.stone(CONCRETE);
    m.lathe(0.0, y, 0.0, &[(1.12, 0.0), (1.0, 0.3), (0.5, 0.36), (0.36, 0.36)], 16);
    m.glow(WARM, BREATHE);
    m.lathe(0.0, y + 0.36, 0.0, &[(0.36, 0.0), (0.22, 0.5), (0.36, 1.0)], 14);
    m.halo(0.0, y + 0.86, 0.0, 1.2, 0.55);
    m.metal(COPPER);
    m.torus(0.0, y + 0.86, 0.0, 0.8, 0.26, 28, 10);
    m.round(8, |m, k| {
        if k % 2 == 0 {
            m.paint(HULL);
        } else {
            m.team(1.0);
        }
        m.slab(0.8, y + 0.55, 0.0, 0.64, 0.62, 0.2);
        m.glow(HAZARD, RUN + k as f32 / 8.0 * 0.95);
        m.chip(0.8, y + 1.17, 0.0, 0.4, 0.014, 0.08);
        m.with(Mat4::from_rotation_y(FRAC_PI_2), |m| m.window(0.0, y + 0.86, 1.126, 0.12, 0.2, false));
    });
    // The hood over the core, and its lamp.
    m.metal(IRON);
    m.round(4, |m, _| m.tube(v(0.8, y + 1.17, 0.0), v(0.2, y + 1.7, 0.0), 0.06, 0.05, 6));
    m.metal(COPPER);
    m.lathe(0.0, y + 1.36, 0.0, &[(0.4, 0.0), (0.44, 0.1), (0.3, 0.36), (0.12, 0.52), (0.07, 0.8), (0.0, 0.8)], 12);
    m.metal(GOLD);
    m.ball(0.0, y + 2.2, 0.0, 0.07, 0.07, 0.07, 8, 0.0);
    m.glow(WARM, BREATHE + 0.5);
    m.lamp(0.0, y + 2.34, 0.0, 0.05);
    // Boilers on the diagonals: two let off steam.
    m.round(4, |m, k| {
        m.with(Mat4::from_rotation_y(-TAU / 8.0), |m| {
            m.metal(COPPER);
            m.lathe(1.42, y, 0.0, &[(0.0, 0.0), (0.26, 0.0), (0.28, 0.5), (0.2, 0.72), (0.0, 0.78)], 10);
            m.metal(DARK);
            m.band(1.42, y + 0.16, 0.0, 0.27, 0.3, 0.05, 10);
            m.band(1.42, y + 0.46, 0.0, 0.27, 0.3, 0.05, 10);
            m.metal(IRON);
            m.tube(v(1.48, y + 0.7, 0.0), v(1.48, y + 1.2, 0.0), 0.06, 0.05, 6);
            m.band(1.48, y + 1.16, 0.0, 0.05, 0.085, 0.06, 6);
            m.glow(WARM, BREATHE + k as f32 * 0.25);
            m.ball(1.16, y + 0.4, 0.0, 0.035, 0.07, 0.07, 6, 0.0);
            m.metal(IRON);
            m.pipe(&[v(1.3, y + 0.3, 0.0), v(1.12, y + 0.3, 0.0), v(1.0, y + 0.3, 0.0)], 0.05, 0.05);
        });
    });
    m.flowers(0.0, y, 1.45, 5);
    m.flowers(0.0, y, -1.45, 4);
    // Rings of light.
    m.turning(v(0.0, y + 0.86, 0.0), Vec3::Y, 0.7, 0.0);
    m.with(shift(0.0, y + 0.86, 0.0) * Mat4::from_rotation_x(0.45), |m| {
        m.team_glow(STEADY);
        m.torus(0.0, 0.0, 0.0, 1.17, 0.024, 36, 5);
        m.lamp(1.17, 0.0, 0.0, 0.06);
        m.lamp(-1.17, 0.0, 0.0, 0.06);
    });
    m.turning(v(0.0, y + 0.86, 0.0), Vec3::Y, -0.5, 0.0);
    m.with(shift(0.0, y + 0.86, 0.0) * Mat4::from_rotation_z(-0.5), |m| {
        m.glow(WARM, BREATHE);
        m.torus(0.0, 0.0, 0.0, 1.26, 0.018, 36, 5);
        m.lamp(0.0, 0.0, 1.26, 0.05);
    });
    m.still();
}

/// Depot: a red barn with its loft lit, hay, barrels and crates in the yard, and a hoist
/// swinging a crate over them.
pub(super) fn depot(m: &mut Kit) {
    let y = yard(m, 3.2, 2.6);
    let (bx, bz) = (-0.62, -0.18);
    m.stone(CONCRETE);
    m.slab(bx, y, bz, 1.68, 0.12, 1.98);
    m.planks(BARN);
    m.slab(bx, y + 0.12, bz, 1.6, 0.86, 1.9);
    m.roof(bx, y + 0.98, bz, 1.6, 1.9, 0.92, 0.13, |m| m.tiles(SLATE));
    // The doors, braced in white, and the loft over them.
    let fz = bz + 0.955;
    m.planks(TIMBER);
    m.chip(bx, y + 0.12, fz, 0.86, 0.66, 0.02);
    m.paint(BONE);
    m.chip(bx, y + 0.78, fz + 0.005, 0.96, 0.05, 0.03);
    for s in [-1.0, 0.0, 1.0] {
        m.chip(bx + s * 0.45, y + 0.12, fz + 0.005, 0.045, 0.68, 0.03);
    }
    for s in [-1.0, 1.0] {
        m.span(v(bx + s * 0.03, y + 0.14, fz + 0.016), v(bx + s * 0.43, y + 0.76, fz + 0.016), |m, len| m.chip(0.0, 0.0, 0.0, 0.04, len, 0.012));
        m.span(v(bx + s * 0.43, y + 0.14, fz + 0.016), v(bx + s * 0.03, y + 0.76, fz + 0.016), |m, len| m.chip(0.0, 0.0, 0.0, 0.04, len, 0.012));
    }
    m.window(bx, y + 1.3, fz - 0.005, 0.26, 0.26, false);
    m.planks(TIMBER);
    m.tube(v(bx, y + 1.66, fz - 0.1), v(bx, y + 1.66, fz + 0.36), 0.03, 0.03, 5);
    m.metal(DARK);
    m.rod(v(bx, y + 1.66, fz + 0.32), v(bx, y + 1.36, fz + 0.32), 0.008);
    m.team(1.0);
    for s in [-1.0, 1.0] {
        m.chip(bx + s * 0.64, y + 0.36, fz + 0.002, 0.14, 0.46, 0.014);
    }
    // The yard.
    m.bale(0.52, y, -0.9, 0.34);
    m.bale(0.56, y + 0.27, -0.92, 0.3);
    m.bale(1.08, y, -0.95, 0.34);
    m.cask(0.5, y, -0.3, 0.3);
    m.cask(0.78, y, -0.38, 0.26);
    m.chest(1.3, y, -0.3, 0.32, Some(WOOD));
    m.chest(1.28, y + 0.32, -0.32, 0.26, None);
    m.chest(0.95, y, 0.95, 0.3, None);
    m.chest(1.3, y, 0.92, 0.26, Some(TEAL));
    m.sack(0.45, y, 0.98, 0.26);
    m.sack(0.62, y, 0.82, 0.22);
    m.lantern(-1.42, y, 1.1, 0.72, 0.6);
    m.bush(-1.4, y, -1.12, 0.16, false);
    m.flowers(0.2, y, 1.12, 4);
    // The hoist.
    let (cx, cz) = (0.95, 0.25);
    m.planks(TIMBER);
    m.tube(v(cx, y, cz), v(cx, y + 1.9, cz), 0.07, 0.055, 6);
    m.stone(CONCRETE);
    m.prism(cx, y, cz, 0.2, 0.16, 0.12, 8);
    m.turning(v(cx, 0.0, cz), Vec3::Y, 0.35, 0.9);
    m.planks(TIMBER);
    m.tube(v(cx - 0.4, y + 1.78, cz), v(cx + 0.2, y + 1.84, cz), 0.045, 0.045, 5);
    m.tube(v(cx + 0.2, y + 1.84, cz), v(cx + 0.95, y + 1.6, cz), 0.045, 0.035, 5);
    m.rod(v(cx, y + 1.3, cz), v(cx + 0.5, y + 1.72, cz), 0.025);
    m.metal(DARK);
    m.rod(v(cx + 0.9, y + 1.6, cz), v(cx + 0.9, y + 1.0, cz), 0.008);
    m.chest(cx + 0.9, y + 0.7, cz, 0.3, None);
    m.glow(WARM, BREATHE);
    m.lamp(cx - 0.4, y + 1.7, cz, 0.04);
    m.still();
}

/// A stall: a counter heaped with goods under a striped awning.
fn stall(m: &mut Kit, x: f32, y: f32, z: f32, turn: f32) {
    m.with(shift(x, y, z) * Mat4::from_rotation_y(turn), |m| {
        m.planks(WOOD);
        m.slab(0.0, 0.0, 0.0, 0.72, 0.24, 0.3);
        m.planks(TIMBER);
        for (px, pz, h) in [(-0.34, -0.16, 0.86), (0.34, -0.16, 0.86), (-0.34, 0.22, 0.66), (0.34, 0.22, 0.66)] {
            m.tube(v(px, 0.0, pz), v(px, h, pz), 0.022, 0.022, 4);
        }
        m.with(shift(0.0, 0.78, 0.03) * Mat4::from_rotation_x(0.46), |m| {
            for k in 0..5 {
                if k % 2 == 0 { m.team(1.0) } else { m.paint(BONE) }
                m.chip((k as f32 - 2.0) * 0.16, 0.0, 0.0, 0.16, 0.025, 0.56);
            }
        });
        for (k, hex) in [BERRY, PUMPKIN, LEAF, HAZARD, PINK].into_iter().enumerate() {
            m.paint(hex);
            m.ball(-0.26 + 0.13 * k as f32, 0.27, 0.03 * (k % 2) as f32, 0.055, 0.05, 0.055, 6, 0.0);
            m.ball(-0.24 + 0.13 * k as f32, 0.27, -0.08, 0.05, 0.045, 0.05, 6, 0.0);
        }
    });
}

/// Market: stalls under striped awnings, a counting house, and a shuttle on the green
/// waiting for its load.
pub(super) fn market(m: &mut Kit) {
    let y = yard(m, 3.4, 3.0);
    // The landing green.
    m.stone(SLATE);
    m.prism(-0.6, y, 0.5, 0.95, 0.92, 0.05, 16);
    m.paint(BONE);
    m.band(-0.6, y + 0.05, 0.5, 0.72, 0.8, 0.012, 24);
    m.with(shift(-0.6, 0.0, 0.5), |m| {
        m.round(8, |m, k| {
            m.glow(WARM, RUN + k as f32 / 8.0 * 0.95);
            m.ball(0.9, y + 0.07, 0.0, 0.04, 0.04, 0.04, 5, 0.0);
        })
    });
    m.with(shift(-0.6, y + 0.36, 0.5) * Mat4::from_rotation_y(0.7), |m| {
        m.paint(BONE);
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
        m.metal(COPPER);
        m.with(shift(0.0, 0.0, -0.6) * backward(), |m| m.lathe(0.0, 0.0, 0.0, &[(0.1, -0.05), (0.14, 0.1), (0.1, 0.1)], 10));
    });
    // The counting house.
    let (hx, hz) = (1.0, -0.82);
    m.stone(CONCRETE);
    m.slab(hx, y, hz, 1.18, 0.12, 1.1);
    m.paint(HULL);
    m.slab(hx, y + 0.12, hz, 1.1, 0.62, 1.02);
    m.roof(hx, y + 0.74, hz, 1.1, 1.02, 0.62, 0.11, |m| m.team_tiles());
    m.door(hx - 0.2, y, hz + 0.52, 0.26, 0.4);
    m.window(hx + 0.26, y + 0.46, hz + 0.51, 0.22, 0.22, true);
    m.chimney(hx + 0.32, y + 0.9, hz - 0.18, 0.56);
    m.planks(TIMBER);
    m.tube(v(hx, y + 1.06, hz + 0.5), v(hx, y + 1.06, hz + 0.86), 0.02, 0.02, 4);
    m.glow(GOLD, BREATHE);
    m.with(shift(hx, y + 0.9, hz + 0.8) * forward(), |m| m.lathe(0.0, -0.02, 0.0, &[(0.0, 0.0), (0.13, 0.0), (0.13, 0.04), (0.0, 0.04)], 12));
    m.halo(hx, y + 0.9, hz + 0.8, 0.4, 0.4);
    // The stalls, and what has not been sold yet.
    stall(m, -1.18, y, -1.05, 0.25);
    stall(m, -0.25, y, -1.15, -0.1);
    m.cask(0.4, y, -0.2, 0.26);
    m.chest(1.3, y, 0.3, 0.3, None);
    m.chest(1.0, y, 0.42, 0.26, Some(WOOD));
    m.chest(1.26, y + 0.3, 0.32, 0.24, Some(TEAL));
    m.sack(0.7, y, 0.2, 0.24);
    m.planks(TIMBER);
    m.tube(v(1.45, y, 1.25), v(1.45, y + 1.5, 1.25), 0.035, 0.025, 5);
    m.bunting(v(1.45, y + 1.48, 1.25), v(hx, y + 1.38, hz + 0.6), 7);
    m.bunting(v(1.45, y + 1.48, 1.25), v(-0.3, y + 0.9, 1.3), 7);
    m.lantern(-1.5, y, 1.3, 0.7, 0.2);
    m.flowers(0.3, y, 1.32, 5);
}

/// Barracks: a timber lodge with its fire lit, tents, a campfire, a lookout and the colours
/// flying.
pub(super) fn barracks(m: &mut Kit) {
    let y = yard(m, 3.2, 2.5);
    let (bx, bz) = (-0.5, -0.5);
    // The lodge, its ridge running across.
    m.with(shift(bx, 0.0, bz) * Mat4::from_rotation_y(FRAC_PI_2), |m| {
        m.stone(CONCRETE);
        m.slab(0.0, y, 0.0, 1.16, 0.16, 1.86);
        m.planks(WOOD);
        m.slab(0.0, y + 0.16, 0.0, 1.08, 0.54, 1.78);
        m.roof(0.0, y + 0.7, 0.0, 1.08, 1.78, 0.62, 0.11, |m| m.team_tiles());
    });
    m.door(bx, y, bz + 0.55, 0.28, 0.42);
    m.window(bx - 0.55, y + 0.46, bz + 0.545, 0.22, 0.2, true);
    m.window(bx + 0.55, y + 0.46, bz + 0.545, 0.22, 0.2, true);
    m.chimney(bx + 0.7, y + 0.8, bz - 0.16, 0.72);
    // A shield on the wall in the colony's colours.
    m.team(1.0);
    m.with(shift(bx, y + 0.98, bz + 0.6) * forward(), |m| m.lathe(0.0, 0.0, 0.0, &[(0.0, 0.0), (0.15, 0.0), (0.12, 0.05), (0.0, 0.07)], 10));
    // Tents.
    m.tent(1.1, y, -0.62, 0.74, false);
    m.with(shift(0.32, y, -0.72) * Mat4::from_rotation_y(0.3), |m| m.tent(0.0, 0.0, 0.0, 0.6, true));
    // The campfire, and logs to sit on.
    let (fx, fz) = (0.82, 0.62);
    m.stone(SLATE);
    m.with(shift(fx, 0.0, fz), |m| m.round(7, |m, _| m.ball(0.2, y + 0.03, 0.0, 0.07, 0.05, 0.07, 5, 0.0)));
    m.planks(TIMBER);
    for a in [0.3f32, 1.4, 2.5] {
        m.tube(v(fx - a.cos() * 0.15, y + 0.03, fz - a.sin() * 0.15), v(fx + a.cos() * 0.15, y + 0.12, fz + a.sin() * 0.15), 0.035, 0.035, 5);
    }
    m.glow(LAVA, BREATHE);
    m.ball(fx, y + 0.1, fz, 0.1, 0.08, 0.1, 6, 0.0);
    m.flame(fx, y + 0.08, fz, 0.13, 0.5, 1.0);
    m.halo(fx, y + 0.2, fz, 0.8, 0.5);
    m.planks(WOOD);
    m.with(shift(fx + 0.46, y + 0.07, fz) * forward(), |m| m.lathe(0.0, -0.22, 0.0, &[(0.0, 0.0), (0.07, 0.0), (0.07, 0.44), (0.0, 0.44)], 7));
    m.with(shift(fx, y + 0.07, fz + 0.44) * Mat4::from_rotation_z(FRAC_PI_2), |m| m.lathe(0.0, -0.2, 0.0, &[(0.0, 0.0), (0.07, 0.0), (0.07, 0.4), (0.0, 0.4)], 7));
    // The lookout.
    let (tx, tz) = (-1.22, 0.78);
    m.planks(TIMBER);
    for (px, pz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.tube(v(tx + px * 0.3, y, tz + pz * 0.3), v(tx + px * 0.24, y + 1.5, tz + pz * 0.24), 0.04, 0.035, 5);
        m.chip(tx + px * 0.27, y + 1.56, tz + pz * 0.27, 0.04, 0.5, 0.04);
    }
    m.with(shift(tx, 0.0, tz), |m| {
        m.round(4, |m, k| {
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            m.rod(v(-0.28 * s, y + 0.3, 0.28), v(0.26 * s, y + 1.2, 0.26), 0.02);
            m.rod(v(-0.27, y + 1.8, 0.27), v(0.27, y + 1.8, 0.27), 0.02);
        })
    });
    m.slab(tx, y + 1.5, tz, 0.72, 0.07, 0.72);
    m.roof(tx, y + 2.06, tz, 0.7, 0.7, 0.4, 0.1, |m| m.tiles(TILE));
    m.glow(WARM, BREATHE + 0.3);
    m.ball(tx, y + 1.94, tz, 0.06, 0.07, 0.06, 6, 0.0);
    m.halo(tx, y + 1.9, tz, 0.5, 0.5);
    // The colours, a target to shoot at, and stores.
    m.planks(TIMBER);
    m.tube(v(0.1, y, 1.02), v(0.1, y + 2.0, 1.02), 0.03, 0.02, 5);
    m.metal(GOLD);
    m.ball(0.1, y + 2.02, 1.02, 0.04, 0.04, 0.04, 6, 0.0);
    m.team(1.0);
    m.wing(v(0.12, y + 1.95, 1.02), v(0.12, y + 1.5, 1.02), v(0.76, y + 1.88, 1.12), v(0.76, y + 1.56, 1.12), 0.03);
    m.planks(TIMBER);
    m.tube(v(1.42, y, 0.1), v(1.42, y + 0.5, 0.1), 0.025, 0.02, 4);
    m.with(shift(1.4, y + 0.58, 0.1) * Mat4::from_rotation_z(FRAC_PI_2), |m| {
        m.thatch(STRAW);
        m.lathe(0.0, -0.03, 0.0, &[(0.0, 0.0), (0.22, 0.0), (0.22, 0.06), (0.0, 0.06)], 12);
        m.paint(BERRY);
        m.lathe(0.0, 0.0, 0.0, &[(0.14, 0.035), (0.0, 0.035)], 12);
        m.paint(BONE);
        m.lathe(0.0, 0.0, 0.0, &[(0.07, 0.04), (0.0, 0.04)], 12);
    });
    m.cask(-0.3, y, 0.95, 0.26);
    m.chest(-0.62, y, 1.0, 0.26, None);
    m.bush(1.42, y, 1.1, 0.16, true);
}
