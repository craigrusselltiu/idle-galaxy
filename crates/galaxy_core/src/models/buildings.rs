//! The buildings every world can raise.

use super::*;

pub(super) fn build(m: &mut Kit, b: usize, kind: usize) {
    match b {
        0 => homes::command(m),
        1 => homes::mine(m),
        2 => homes::farm(m),
        3 => homes::reactor(m),
        4 => homes::depot(m),
        5 => homes::market(m),
        6 => homes::barracks(m),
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

/// A round terrace walled in stone and turfed over, small lamps in its owner's colour glowing
/// round the wall; returns the height of its top. `n` is how many lamps.
pub(super) fn plinth(m: &mut Kit, r: f32, n: u32) -> f32 {
    m.stone(CONCRETE);
    m.lathe(0.0, 0.0, 0.0, &[(0.0, 0.0), (r, 0.0), (r * 0.985, 0.17), (r * 0.93, 0.21), (r * 0.9, 0.21)], 28);
    m.leaf(GRASS);
    m.lathe(0.0, 0.0, 0.0, &[(r * 0.91, 0.2), (r * 0.6, 0.22), (0.0, 0.22)], 28);
    m.round(n, |m, k| {
        m.with(Mat4::from_rotation_y(PI / n as f32), |m| {
            m.stone(SLATE);
            m.ball(r * 0.955, 0.19, 0.0, 0.075, 0.06, 0.075, 6, 0.0);
            m.team_glow(BREATHE + k as f32 / n as f32 * 0.95);
            m.ball(r * 0.955, 0.27, 0.0, 0.045, 0.045, 0.045, 6, 0.0);
        });
    });
    0.22
}

/// A lawn `w` by `d` edged in stone, a lamp in its owner's colour at each corner, a picket
/// fence round the back and flowers at the front; returns the height of its top.
pub(super) fn yard(m: &mut Kit, w: f32, d: f32) -> f32 {
    let keep = std::mem::replace(&mut m.bevel, 0.09);
    m.stone(CONCRETE);
    m.slab(0.0, 0.0, 0.0, w, 0.13, d);
    m.leaf(GRASS);
    m.slab(0.0, 0.1, 0.0, w - 0.14, 0.07, d - 0.14);
    m.bevel = keep;
    let (hw, hd) = (w * 0.5 - 0.09, d * 0.5 - 0.09);
    for (k, (sx, sz)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].into_iter().enumerate() {
        m.stone(SLATE);
        m.ball(sx * hw, 0.16, sz * hd, 0.08, 0.07, 0.08, 6, 0.0);
        m.team_glow(BREATHE + k as f32 * 0.24);
        m.ball(sx * hw, 0.25, sz * hd, 0.048, 0.048, 0.048, 6, 0.0);
    }
    for sx in [-1.0, 1.0] {
        m.fence(v(sx * hw, 0.17, -hd + 0.2), v(sx * hw, 0.17, -hd + 0.2 + d * 0.3));
        m.flowers(sx * (hw - 0.12), 0.17, hd - 0.1, 3);
    }
    m.fence(v(-hw + 0.2, 0.17, -hd), v(hw - 0.2, 0.17, -hd));
    0.17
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
    m.roof(-0.45, y + 0.7, -0.3, 1.3, 1.4, 0.66, 0.11, |m| m.tiles(TILE));
    m.glow(GREEN, BREATHE);
    m.chip(-0.45, y + 0.8, 0.405, 0.1, 0.34, 0.02);
    m.chip(-0.45, y + 0.92, 0.405, 0.34, 0.1, 0.02);
    m.door(-0.45, y, 0.4, 0.34, 0.46);
    m.window(-0.9, y + 0.4, 0.4, 0.2, 0.2, true);
    m.window(0.0, y + 0.4, 0.4, 0.2, 0.2, true);
    m.chimney(-0.82, y + 0.84, -0.6, 0.66);
    m.cask(-0.9, y, 0.9, 0.26);
    m.chest(-0.5, y, 0.95, 0.28, None);
    m.lantern(-1.12, y, 1.02, 0.6, 0.4);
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
            m.planks(TIMBER);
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
    m.planks(TIMBER);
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
    m.planks(TIMBER);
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
    m.team_tiles();
    m.spire(-1.35, y + 1.56, 1.15, 0.52, 0.6);
    m.with(shift(-1.35, 0.0, 1.15), |m| m.door(0.0, y, 0.25, 0.2, 0.34));
    m.bunting(v(-1.35, y + 2.14, 1.15), v(-1.4, y + 2.6, 0.1), 5);
    m.lantern(1.45, y, 1.3, 0.66, 0.7);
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
