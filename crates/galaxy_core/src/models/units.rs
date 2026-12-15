//! Troops, machines and ships.

use super::*;

pub(super) fn build(m: &mut Kit, u: usize) {
    match u {
        0 => trooper(m),
        1 => lancer(m),
        2 => medic(m),
        3 => mortar(m),
        4 => sapper(m),
        5 => walker(m),
        6 => breaker(m),
        7 => ranger(m),
        8 => leviathan(m),
        9 => strider(m),
        10 => frost_guard(m),
        11 => titan(m),
        12 => reaver(m),
        13 => sentinel(m),
        14 => dart(m),
        15 => hauler(m),
        16 => corvette(m),
        17 => bomber(m),
        18 => carrier(m),
        19 => jammer(m),
        20 => cruiser(m),
        21 => dreadnought(m),
        22 => seeder(m),
        23 => stormwing(m),
        _ => phantom(m),
    }
}

/// A soldier `s` times the usual size, in armour of one colour with a lit visor, caught in
/// mid stride with both hands held forward at (0.16, 0.37, 0.17) times `s`.
fn figure(m: &mut Kit, s: f32, armour: u32, visor: u32) {
    m.bevel = 0.012;
    m.with(Mat4::from_scale(Vec3::splat(s)), |m| {
        for (side, step) in [(1.0f32, 0.055f32), (-1.0, -0.05)] {
            let (hip, knee, ankle) = (v(0.075 * side, 0.335, 0.0), v(0.09 * side, 0.195, step + 0.03), v(0.09 * side, 0.065, step - 0.015));
            m.metal(IRON);
            m.limb(hip, knee, 0.054, 0.042);
            m.limb(knee, ankle, 0.04, 0.032);
            m.paint(armour);
            let thigh = (hip + knee) * 0.5;
            m.ball(thigh.x, thigh.y, thigh.z + 0.004, 0.066, 0.068, 0.068, 10, 0.0);
            m.ball(knee.x, knee.y, knee.z + 0.018, 0.05, 0.046, 0.044, 8, 0.0);
            m.taper(knee.x, 0.07, step + 0.01, 0.086, 0.1, 0.088, 1.1, 1.1);
            m.slab(knee.x, 0.052, step - 0.006, 0.096, 0.028, 0.1);
            m.metal(DARK);
            m.taper(knee.x, 0.0, step + 0.018, 0.088, 0.062, 0.18, 0.86, 0.62);
        }
        m.metal(IRON);
        m.taper(0.0, 0.295, 0.0, 0.19, 0.07, 0.12, 0.92, 0.95);
        m.ball(0.0, 0.4, 0.0, 0.084, 0.075, 0.064, 10, 0.0);
        m.metal(DARK);
        m.slab(0.0, 0.345, 0.0, 0.2, 0.03, 0.132);
        m.slab(0.0, 0.38, -0.115, 0.17, 0.2, 0.08);
        m.prism(0.0, 0.53, 0.0, 0.042, 0.038, 0.05, 8);
        m.torus(0.0, 0.552, 0.0, 0.056, 0.02, 10, 6);
        m.taper(0.0, 0.575, 0.045, 0.085, 0.036, 0.07, 1.15, 1.0);
        m.metal(GOLD);
        m.chip(0.0, 0.347, 0.066, 0.045, 0.028, 0.012);
        m.paint(armour);
        m.ball(0.0, 0.475, 0.004, 0.118, 0.086, 0.086, 12, 0.0);
        m.ball(0.0, 0.63, 0.0, 0.08, 0.085, 0.09, 12, 0.0);
        m.taper(0.0, 0.66, -0.012, 0.034, 0.062, 0.15, 0.7, 0.8);
        m.team(1.0);
        m.taper(0.0, 0.43, 0.068, 0.12, 0.095, 0.052, 1.28, 0.85);
        m.wing(v(0.0, 0.71, 0.06), v(0.0, 0.7, -0.08), v(0.0, 0.765, 0.0), v(0.0, 0.755, -0.1), 0.025);
        m.glow(visor, BREATHE);
        m.chip(0.0, 0.49, 0.092, 0.036, 0.022, 0.008);
        m.glow(visor, STEADY);
        m.ball(0.0, 0.63, 0.03, 0.075, 0.027, 0.068, 10, 0.0);
        m.both(|m| {
            let (shoulder, elbow, hand) = (v(0.15, 0.5, 0.0), v(0.19, 0.385, -0.025), v(0.16, 0.37, 0.17));
            m.metal(IRON);
            m.limb(shoulder, elbow, 0.042, 0.036);
            m.limb(elbow, hand, 0.036, 0.03);
            m.team(1.0);
            m.ball(0.168, 0.505, 0.0, 0.075, 0.064, 0.08, 10, 0.45);
            m.taper(0.105, 0.265, 0.0, 0.03, 0.085, 0.1, 1.0, 0.9);
            m.paint(armour);
            m.span(elbow, hand, |m, len| m.taper(0.0, len * 0.28, 0.0, 0.084, len * 0.52, 0.084, 0.9, 0.9));
            m.ball(elbow.x, elbow.y, elbow.z, 0.046, 0.046, 0.046, 8, 0.0);
            m.slab(0.085, 0.305, 0.058, 0.05, 0.05, 0.03);
            m.metal(DARK);
            m.ball(0.16, 0.37, 0.165, 0.034, 0.034, 0.038, 6, 0.0);
            m.tube(v(0.072, 0.625, -0.01), v(0.088, 0.625, -0.01), 0.024, 0.018, 8);
            m.tube(v(0.05, 0.4, -0.15), v(0.05, 0.57, -0.15), 0.028, 0.028, 8);
            m.glow(visor, BREATHE);
            m.chip(0.05, 0.36, -0.153, 0.03, 0.03, 0.01);
        });
    });
    m.bevel = 0.03;
}

/// The red and green lamps at a ship's sides.
fn nav(m: &mut Kit, x: f32, y: f32, z: f32, r: f32) {
    m.glow(RED, BLINK);
    m.lamp(-x, y, z, r);
    m.glow(GREEN, BLINK + 0.5);
    m.lamp(x, y, z, r);
}

/// A lit muzzle.
fn muzzle(m: &mut Kit, x: f32, y: f32, z: f32, r: f32, hex: u32) {
    m.glow(hex, BREATHE);
    m.ball(x, y, z, r, r, r, 6, 0.0);
    m.halo(x, y, z, r * 3.5, 0.45);
}

fn trooper(m: &mut Kit) {
    figure(m, 1.0, HULL, CYAN);
    m.bevel = 0.008;
    m.metal(DARK);
    m.zbox(0.16, 0.4, -0.04, 0.04, 0.075, 0.34, 1.0, 0.75);
    m.slab(0.16, 0.26, 0.13, 0.03, 0.1, 0.05);
    m.metal(STEEL);
    m.tube(v(0.16, 0.4, 0.3), v(0.16, 0.4, 0.5), 0.016, 0.013, 6);
    m.tube(v(0.16, 0.4, 0.44), v(0.16, 0.4, 0.5), 0.022, 0.022, 6);
    m.metal(IRON);
    m.tube(v(0.16, 0.46, 0.02), v(0.16, 0.46, 0.16), 0.016, 0.016, 6);
    m.glow(CYAN, STEADY);
    m.chip(0.16, 0.425, 0.19, 0.045, 0.014, 0.09);
    m.ball(0.16, 0.46, 0.165, 0.014, 0.014, 0.008, 5, 0.0);
    m.metal(IRON);
    m.rod(v(-0.07, 0.54, -0.15), v(-0.09, 0.86, -0.18), 0.005);
    m.glow(RED, BLINK);
    m.ball(-0.09, 0.87, -0.18, 0.01, 0.01, 0.01, 5, 0.0);
}

/// Lancer: a launcher on the shoulder, spare rockets on the back.
fn lancer(m: &mut Kit) {
    figure(m, 1.0, OLIVE, WARM);
    m.metal(STEEL);
    m.tube(v(0.19, 0.61, -0.22), v(0.19, 0.61, 0.3), 0.042, 0.042, 8);
    m.metal(IRON);
    m.tube(v(0.19, 0.61, -0.28), v(0.19, 0.61, -0.2), 0.062, 0.046, 8);
    m.tube(v(0.19, 0.61, 0.24), v(0.19, 0.61, 0.32), 0.05, 0.056, 8);
    m.paint(HAZARD);
    m.tube(v(0.19, 0.61, 0.12), v(0.19, 0.61, 0.17), 0.047, 0.047, 8);
    m.paint(RED);
    m.with(shift(0.19, 0.61, 0.3) * forward(), |m| m.dome(0.0, 0.0, 0.0, &[(0.036, 0.0), (0.026, 0.05), (0.0, 0.09)], 8));
    m.bevel = 0.006;
    m.metal(DARK);
    m.slab(0.25, 0.61, 0.08, 0.035, 0.06, 0.08);
    m.slab(0.19, 0.5, 0.14, 0.03, 0.08, 0.035);
    m.glow(WARM, STEADY);
    m.chip(0.25, 0.63, 0.122, 0.022, 0.025, 0.006);
    for x in [-0.07, 0.0] {
        m.paint(BONE);
        m.tube(v(x, 0.4, -0.2), v(x, 0.56, -0.2), 0.02, 0.02, 6);
        m.paint(RED);
        m.dome(x, 0.56, -0.2, &[(0.02, 0.0), (0.0, 0.045)], 6);
    }
    m.bevel = 0.03;
}

/// Walker: a cabin on two back-bent legs, guns under its chin.
fn walker(m: &mut Kit) {
    m.bevel = 0.015;
    m.both(|m| {
        m.metal(IRON);
        m.ball(0.21, 0.58, 0.0, 0.07, 0.07, 0.07, 8, 0.0);
        m.metal(STEEL);
        m.pipe(&[v(0.22, 0.58, 0.0), v(0.25, 0.36, -0.17), v(0.25, 0.09, 0.02)], 0.055, 0.04);
        m.team(0.95);
        m.slab(0.29, 0.38, -0.1, 0.04, 0.2, 0.15);
        m.metal(DARK);
        m.taper(0.25, 0.0, 0.06, 0.15, 0.08, 0.32, 0.8, 0.7);
        m.barrel(v(0.12, 0.6, 0.2), v(0.12, 0.6, 0.66), 0.025);
        muzzle(m, 0.12, 0.6, 0.68, 0.018, WARM);
        m.metal(DARK);
        m.tube(v(0.1, 0.8, -0.3), v(0.1, 0.94, -0.36), 0.03, 0.025, 6);
    });
    m.with(shift(0.0, 0.72, 0.0), |m| {
        m.paint(HULL);
        m.loft(&[[-0.3, 0.2, 0.16, 0.14], [0.1, 0.22, 0.18, 0.15], [0.36, 0.14, 0.1, 0.12]], 0.6);
        m.glow(CYAN, STEADY);
        m.chip(0.0, -0.02, 0.362, 0.2, 0.08, 0.01);
        m.team(1.0);
        m.slab(0.0, 0.17, -0.08, 0.3, 0.04, 0.34);
        m.metal(IRON);
        m.slab(-0.27, 0.04, -0.06, 0.1, 0.15, 0.26);
        m.paint(HAZARD);
        for (x, y) in [(-0.29, 0.07), (-0.25, 0.07), (-0.29, 0.14), (-0.25, 0.14)] {
            m.chip(x, y, 0.07, 0.025, 0.035, 0.01);
        }
    });
    m.metal(IRON);
    m.rod(v(0.12, 0.9, -0.2), v(0.14, 1.2, -0.26), 0.008);
    m.glow(RED, BLINK);
    m.lamp(0.14, 1.21, -0.26, 0.015);
}

/// Breaker: a tracked ram with a drill turning on its nose.
fn breaker(m: &mut Kit) {
    m.bevel = 0.02;
    m.both(|m| {
        m.metal(DARK);
        m.with(shift(0.3, 0.14, 0.0), |m| m.loft(&[[-0.54, 0.09, 0.06, 0.06], [-0.44, 0.09, 0.14, 0.14], [0.36, 0.09, 0.14, 0.14], [0.48, 0.09, 0.06, 0.06]], 0.6));
        m.metal(STEEL);
        for z in [-0.38, -0.13, 0.12, 0.34] {
            m.with(shift(0.39, 0.13, z) * Mat4::from_rotation_z(-FRAC_PI_2), |m| m.lathe(0.0, 0.0, 0.0, &[(0.09, 0.0), (0.09, 0.02), (0.0, 0.02)], 8));
        }
        m.metal(DARK);
        m.tube(v(0.14, 0.5, -0.4), v(0.14, 0.72, -0.46), 0.03, 0.025, 6);
        m.glow(WARM, BREATHE);
        m.ball(0.14, 0.73, -0.46, 0.02, 0.02, 0.02, 5, 0.0);
    });
    m.metal(STEEL);
    m.zbox(0.0, 0.26, -0.46, 0.46, 0.22, 0.82, 0.9, 0.7);
    m.team(1.0);
    m.zbox(0.0, 0.44, -0.42, 0.34, 0.16, 0.42, 0.85, 0.8);
    m.glow(CYAN, STEADY);
    m.chip(0.0, 0.45, 0.002, 0.24, 0.05, 0.01);
    m.metal(IRON);
    m.zbox(0.0, 0.25, 0.34, 0.3, 0.2, 0.2, 0.8, 0.8);
    m.turning(v(0.0, 0.25, 0.5), Vec3::Z, 9.0, 0.0);
    m.with(shift(0.0, 0.25, 0.52) * forward(), |m| {
        m.metal(IRON);
        m.lathe(0.0, 0.0, 0.0, &[(0.0, 0.0), (0.27, 0.0), (0.27, 0.04)], 10);
        m.paint(HAZARD);
        m.lathe(0.0, 0.04, 0.0, &[(0.25, 0.0), (0.18, 0.2), (0.04, 0.48), (0.0, 0.5)], 10);
        m.metal(STEEL);
        for k in 0..9 {
            let r = 0.25 - 0.024 * k as f32;
            m.with(shift(0.0, 0.07 + 0.05 * k as f32, 0.0) * turn(k, 7), |m| m.chip(r, 0.0, 0.0, 0.07, 0.04, 0.06));
        }
    });
    m.still();
}

/// Ranger: hooded and cloaked, with a long rifle.
fn ranger(m: &mut Kit) {
    let s = 1.15;
    figure(m, s, SLATE, GREEN);
    m.with(Mat4::from_scale(Vec3::splat(s)), |m| {
        m.team(0.75);
        m.lathe(0.0, 0.56, -0.02, &[(0.12, 0.0), (0.115, 0.1), (0.07, 0.17), (0.0, 0.19)], 8);
        for (x, low, back) in [(-0.13, 0.16, -0.25), (0.0, 0.08, -0.3), (0.13, 0.2, -0.24)] {
            m.team(if x == 0.0 { 0.85 } else { 0.65 });
            m.wing(v(x - 0.07, 0.54, -0.14), v(x + 0.07, 0.54, -0.14), v(x - 0.09, low, back), v(x + 0.09, low, back), 0.025);
        }
    });
    m.bevel = 0.008;
    m.metal(DARK);
    m.zbox(0.185, 0.45, -0.1, 0.04, 0.065, 0.4, 1.0, 0.7);
    m.metal(STEEL);
    m.tube(v(0.185, 0.45, 0.3), v(0.185, 0.45, 0.82), 0.013, 0.01, 6);
    m.metal(IRON);
    m.tube(v(0.185, 0.45, 0.74), v(0.185, 0.45, 0.84), 0.02, 0.02, 6);
    m.tube(v(0.185, 0.51, 0.0), v(0.185, 0.51, 0.22), 0.022, 0.026, 6);
    m.rod(v(0.185, 0.44, 0.5), v(0.13, 0.26, 0.56), 0.006);
    m.rod(v(0.185, 0.44, 0.5), v(0.24, 0.26, 0.56), 0.006);
    m.glow(GREEN, STEADY);
    m.ball(0.185, 0.51, 0.225, 0.02, 0.02, 0.008, 6, 0.0);
    m.bevel = 0.03;
}

/// Leviathan: a great four-legged hull with a gun on its back.
fn leviathan(m: &mut Kit) {
    m.bevel = 0.02;
    m.paint(TEAL);
    m.ball(0.0, 0.8, 0.0, 0.5, 0.34, 0.8, 14, 0.0);
    m.pipe(&[v(0.0, 0.76, -0.72), v(0.0, 0.62, -1.02), v(0.0, 0.5, -1.25)], 0.13, 0.03);
    m.paint(0x2C5159);
    m.ball(0.0, 0.84, -0.05, 0.42, 0.34, 0.66, 12, 0.5);
    for k in 0..4 {
        let z = 0.5 - 0.33 * k as f32;
        m.team(1.0);
        m.wing(v(0.0, 1.08, z), v(0.0, 1.08, z - 0.26), v(0.0, 1.36 - 0.03 * k as f32, z - 0.16), v(0.0, 1.36 - 0.03 * k as f32, z - 0.28), 0.05);
    }
    m.both(|m| {
        for z in [-0.45f32, 0.45] {
            m.metal(IRON);
            m.pipe(&[v(0.36, 0.72, z), v(0.68, 0.64, z * 1.15), v(0.62, 0.08, z * 1.25)], 0.11, 0.07);
            m.paint(HULL);
            m.ball(0.68, 0.64, z * 1.15, 0.13, 0.13, 0.13, 8, 0.0);
            m.metal(DARK);
            m.taper(0.62, 0.0, z * 1.25, 0.26, 0.1, 0.3, 0.7, 0.7);
        }
        m.glow(CYAN, BREATHE);
        m.ball(0.13, 0.78, 1.03, 0.035, 0.035, 0.02, 6, 0.0);
        for z in [-0.25, 0.05, 0.35] {
            m.ball(0.475, 0.78, z, 0.04, 0.05, 0.07, 6, 0.0);
        }
    });
    m.with(shift(0.0, 0.72, 0.7), |m| {
        m.paint(HULL);
        m.loft(&[[0.0, 0.22, 0.17, 0.15], [0.26, 0.17, 0.13, 0.13], [0.42, 0.07, 0.05, 0.07]], 0.6);
    });
    m.glow(CYAN, BREATHE);
    m.halo(0.0, 0.78, 1.08, 0.3, 0.3);
    m.metal(IRON);
    m.prism(0.0, 1.1, -0.05, 0.2, 0.17, 0.12, 8);
    m.paint(HULL);
    m.zbox(0.0, 1.29, -0.25, 0.26, 0.15, 0.38, 0.8, 0.8);
    m.barrel(v(0.0, 1.3, 0.1), v(0.0, 1.34, 1.0), 0.045);
    muzzle(m, 0.0, 1.342, 1.03, 0.03, CYAN);
}

/// Strider: a pod on three stilts.
fn strider(m: &mut Kit) {
    for a in [FRAC_PI_2, FRAC_PI_2 + TAU / 3.0, FRAC_PI_2 - TAU / 3.0] {
        let (c, s) = (a.cos(), a.sin());
        m.metal(STEEL);
        m.pipe(&[v(0.1 * c, 0.68, 0.1 * s), v(0.36 * c, 0.9, 0.36 * s), v(0.44 * c, 0.02, 0.44 * s)], 0.035, 0.02);
        m.metal(DARK);
        m.prism(0.44 * c, 0.0, 0.44 * s, 0.07, 0.04, 0.03, 6);
    }
    m.paint(SAND);
    m.lathe(0.0, 0.6, 0.0, &[(0.0, 0.0), (0.14, 0.0), (0.25, 0.1), (0.25, 0.2), (0.17, 0.3)], 10);
    m.team(1.0);
    m.band(0.0, 0.72, 0.0, 0.245, 0.265, 0.06, 10);
    m.gloss(NAVY);
    m.dome(0.0, 0.9, 0.0, &[(0.17, 0.0), (0.12, 0.09), (0.0, 0.13)], 10);
    m.glow(WARM, BREATHE);
    m.lamp(0.0, 0.74, 0.26, 0.035);
    m.barrel(v(0.0, 0.6, 0.05), v(0.0, 0.52, 0.42), 0.02);
    m.metal(IRON);
    m.rod(v(-0.08, 1.0, -0.05), v(-0.1, 1.3, -0.08), 0.007);
}

/// Frost Guard: heavy armour behind a tower shield, a cold cannon for an arm.
fn frost_guard(m: &mut Kit) {
    let s = 1.4;
    figure(m, s, ICE, CYAN);
    m.bevel = 0.02;
    m.metal(ICE);
    m.taper(-0.22, 0.05, 0.31, 0.46, 0.5, 0.05, 1.1, 1.0);
    m.taper(-0.22, 0.55, 0.31, 0.506, 0.26, 0.05, 0.7, 1.0);
    m.metal(STEEL);
    m.taper(-0.22, 0.08, 0.335, 0.36, 0.44, 0.02, 1.1, 1.0);
    m.glow(CYAN, BREATHE);
    m.chip(-0.22, 0.14, 0.346, 0.05, 0.56, 0.01);
    m.chip(-0.22, 0.52, 0.346, 0.3, 0.05, 0.01);
    m.gloss(ICE);
    for (x, h) in [(-0.36, 0.13), (-0.22, 0.2), (-0.08, 0.13)] {
        m.prism(x, 0.8, 0.31, 0.04, 0.0, h, 4);
    }
    for (x, lean) in [(-0.27f32, 0.3f32), (0.27, -0.3)] {
        m.with(shift(x, 0.78, -0.02) * Mat4::from_rotation_z(lean), |m| {
            m.prism(0.0, 0.0, 0.0, 0.05, 0.0, 0.24, 5);
            m.prism(0.04, 0.0, 0.04, 0.03, 0.0, 0.13, 4);
        });
    }
    m.metal(IRON);
    m.tube(v(0.23, 0.52, 0.06), v(0.23, 0.52, 0.56), 0.055, 0.05, 8);
    m.metal(STEEL);
    m.tube(v(0.23, 0.52, 0.44), v(0.23, 0.52, 0.52), 0.07, 0.07, 8);
    m.gloss(ICE);
    m.tube(v(0.23, 0.58, 0.1), v(0.23, 0.58, 0.36), 0.03, 0.03, 6);
    m.glow(CYAN, RUN);
    m.tube(v(0.23, 0.52, 0.2), v(0.23, 0.52, 0.24), 0.06, 0.06, 8);
    m.glow(CYAN, RUN + 0.3);
    m.tube(v(0.23, 0.52, 0.3), v(0.23, 0.52, 0.34), 0.06, 0.06, 8);
    muzzle(m, 0.23, 0.52, 0.58, 0.035, CYAN);
    m.bevel = 0.03;
}

/// Titan: a siege mech with a furnace in its chest and guns for arms.
fn titan(m: &mut Kit) {
    m.bevel = 0.02;
    m.both(|m| {
        m.metal(DARK);
        m.slab(0.24, 0.0, 0.06, 0.28, 0.09, 0.42);
        m.paint(HULL);
        m.taper(0.24, 0.08, 0.02, 0.24, 0.36, 0.3, 0.8, 0.8);
        m.metal(IRON);
        m.slab(0.24, 0.42, 0.0, 0.2, 0.34, 0.24);
        m.team(0.95);
        m.slab(0.24, 0.38, 0.14, 0.17, 0.13, 0.06);
        m.team(1.0);
        m.slab(0.53, 1.14, 0.0, 0.3, 0.27, 0.4);
        m.metal(IRON);
        m.slab(0.53, 0.84, 0.04, 0.18, 0.32, 0.2);
        m.metal(DARK);
        m.zbox(0.53, 0.82, 0.1, 0.22, 0.22, 0.3, 1.0, 1.0);
        for (dx, dy) in [(-0.05, -0.04), (0.05, -0.04), (0.0, 0.05)] {
            m.barrel(v(0.53 + dx, 0.82 + dy, 0.4), v(0.53 + dx, 0.82 + dy, 0.86), 0.028);
        }
        muzzle(m, 0.53, 0.82, 0.88, 0.03, WARM);
        m.metal(DARK);
        m.tube(v(0.18, 1.38, -0.2), v(0.2, 1.78, -0.27), 0.05, 0.04, 6);
        m.glow(LAVA, BREATHE);
        m.lamp(0.2, 1.79, -0.27, 0.035);
    });
    m.metal(DARK);
    m.slab(0.0, 0.7, 0.0, 0.6, 0.15, 0.32);
    m.paint(HULL);
    m.taper(0.0, 0.84, 0.0, 0.56, 0.56, 0.44, 1.3, 1.1);
    m.metal(IRON);
    m.slab(0.0, 0.9, 0.2, 0.34, 0.36, 0.08);
    m.glow(LAVA, BREATHE);
    m.ball(0.0, 1.08, 0.25, 0.12, 0.12, 0.06, 8, 0.0);
    m.halo(0.0, 1.08, 0.32, 0.45, 0.55);
    m.metal(IRON);
    m.slab(0.0, 1.4, 0.04, 0.24, 0.15, 0.24);
    m.glow(LAVA, STEADY);
    m.chip(0.0, 1.46, 0.166, 0.17, 0.04, 0.01);
    m.metal(DARK);
    m.slab(0.0, 0.95, -0.28, 0.4, 0.4, 0.14);
}

/// Reaver: low, spined, six-legged.
fn reaver(m: &mut Kit) {
    m.paint(0x4B5A3A);
    m.ball(0.0, 0.17, -0.12, 0.15, 0.11, 0.18, 8, 0.0);
    m.ball(0.0, 0.19, 0.1, 0.12, 0.1, 0.14, 8, 0.0);
    m.ball(0.0, 0.17, 0.27, 0.08, 0.07, 0.09, 6, 0.0);
    m.team(1.0);
    m.taper(0.0, 0.25, -0.02, 0.08, 0.05, 0.4, 0.5, 0.6);
    m.both(|m| {
        for z in [-0.2f32, 0.0, 0.18] {
            m.metal(DARK);
            m.pipe(&[v(0.1, 0.16, z), v(0.25, 0.27, z * 1.2), v(0.31, 0.0, z * 1.4)], 0.025, 0.01);
        }
        m.paint(BONE);
        m.pipe(&[v(0.04, 0.15, 0.33), v(0.1, 0.13, 0.43), v(0.03, 0.12, 0.5)], 0.02, 0.006);
        m.glow(ACID, STEADY);
        m.ball(0.045, 0.2, 0.33, 0.018, 0.018, 0.018, 5, 0.0);
    });
    m.paint(BONE);
    for (k, z) in [0.12, 0.0, -0.1, -0.2].into_iter().enumerate() {
        m.prism(0.0, 0.27, z, 0.025, 0.0, 0.1 + 0.03 * k as f32, 4);
    }
    m.glow(ACID, BREATHE);
    m.ball(0.0, 0.24, -0.26, 0.09, 0.09, 0.1, 8, 0.0);
    m.halo(0.0, 0.26, -0.26, 0.26, 0.5);
}

/// Sentinel: a drone on a jet of light, a ring turning round it.
fn sentinel(m: &mut Kit) {
    m.paint(HULL);
    m.ball(0.0, 0.58, 0.0, 0.2, 0.17, 0.2, 12, 0.0);
    m.metal(IRON);
    m.lathe(0.0, 0.38, 0.0, &[(0.06, 0.0), (0.12, 0.08), (0.1, 0.1)], 8);
    m.glow(CYAN, BREATHE);
    m.ball(0.0, 0.58, 0.17, 0.07, 0.07, 0.05, 8, 0.0);
    m.halo(0.0, 0.58, 0.22, 0.24, 0.5);
    m.lathe(0.0, 0.385, 0.0, &[(0.0, 0.0), (0.06, 0.0)], 8);
    m.with(shift(0.0, 0.38, 0.0) * Mat4::from_rotation_x(PI), |m| m.flame(0.0, 0.0, 0.0, 0.09, 0.36, 0.8));
    m.round(3, |m, _| {
        m.metal(STEEL);
        m.wing(v(0.15, 0.56, -0.05), v(0.15, 0.56, 0.05), v(0.24, 0.26, -0.02), v(0.24, 0.26, 0.02), 0.03);
    });
    m.barrel(v(0.0, 0.46, 0.08), v(0.0, 0.44, 0.42), 0.022);
    m.metal(IRON);
    m.rod(v(0.0, 0.74, -0.05), v(0.0, 0.98, -0.08), 0.007);
    m.turning(Vec3::ZERO, Vec3::Y, 2.0, 0.0);
    m.team(1.0);
    m.band(0.0, 0.56, 0.0, 0.27, 0.3, 0.035, 20);
    m.round(4, |m, _| {
        m.team_glow(STEADY);
        m.chip(0.305, 0.56, 0.0, 0.01, 0.035, 0.07);
    });
    m.still();
}

/// Dart: a small fighter.
fn dart(m: &mut Kit) {
    m.bevel = 0.012;
    m.paint(HULL);
    m.loft(&[[-0.5, 0.1, 0.09, 0.08], [-0.3, 0.15, 0.13, 0.1], [0.1, 0.13, 0.11, 0.09], [0.45, 0.06, 0.05, 0.05], [0.68, 0.0, 0.01, 0.01]], 0.5);
    m.gloss(NAVY);
    m.loft(&[[-0.14, 0.07, 0.17, -0.06], [0.05, 0.08, 0.19, -0.07], [0.3, 0.04, 0.11, -0.04]], 0.5);
    m.both(|m| {
        m.paint(HULL);
        m.wing(v(0.12, 0.0, 0.15), v(0.12, 0.0, -0.42), v(0.62, -0.03, -0.3), v(0.62, -0.03, -0.5), 0.05);
        m.team(1.0);
        m.wing(v(0.36, -0.012, -0.08), v(0.36, -0.012, -0.46), v(0.635, -0.03, -0.29), v(0.635, -0.03, -0.51), 0.07);
        m.barrel(v(0.62, -0.03, -0.42), v(0.62, -0.03, 0.12), 0.018);
        m.team(0.9);
        m.wing(v(0.09, 0.08, -0.2), v(0.09, 0.08, -0.5), v(0.2, 0.3, -0.42), v(0.2, 0.3, -0.55), 0.03);
    });
    m.engine(0.0, 0.0, -0.5, 0.1, CYAN);
    nav(m, 0.64, -0.03, -0.4, 0.014);
}

/// Hauler: a cab, a spine hung with containers, and two engines.
fn hauler(m: &mut Kit) {
    m.bevel = 0.02;
    m.paint(HULL);
    m.loft(&[[0.42, 0.3, 0.26, 0.22], [0.75, 0.26, 0.22, 0.2], [1.0, 0.12, 0.1, 0.12]], 0.6);
    m.gloss(NAVY);
    m.loft(&[[0.6, 0.2, 0.27, -0.1], [0.78, 0.19, 0.23, -0.08], [0.94, 0.1, 0.13, -0.04]], 0.6);
    m.metal(IRON);
    m.zbox(0.0, 0.0, -0.78, 0.16, 0.16, 1.24, 1.0, 1.0);
    m.zbox(0.0, 0.0, -1.02, 0.34, 0.3, 0.26, 1.0, 1.0);
    let loads = [[None, Some(RUST), Some(TEAL)], [Some(HAZARD), None, Some(STEEL)]];
    for (side, row) in loads.iter().enumerate() {
        for (k, hex) in row.iter().enumerate() {
            let (x, z) = (if side == 0 { 0.25 } else { -0.25 }, -0.56 + 0.37 * k as f32);
            match hex {
                Some(hex) => m.paint(*hex),
                None => m.team(0.95),
            }
            m.slab(x, -0.17, z, 0.3, 0.34, 0.33);
            m.metal(IRON);
            m.chip(x, -0.15, z - 0.08, 0.31, 0.3, 0.02);
            m.chip(x, -0.15, z + 0.08, 0.31, 0.3, 0.02);
        }
    }
    m.team(1.0);
    m.zbox(0.0, 0.2, -0.7, 0.2, 0.05, 1.05, 1.0, 1.0);
    m.both(|m| {
        m.metal(STEEL);
        m.wing(v(0.1, 0.03, -0.55), v(0.1, 0.03, -0.95), v(0.5, 0.07, -0.68), v(0.5, 0.07, -0.95), 0.07);
        m.with(shift(0.54, 0.07, 0.0), |m| {
            m.paint(HULL);
            m.loft(&[[-1.0, 0.13, 0.13, 0.13], [-0.55, 0.15, 0.15, 0.15], [-0.32, 0.06, 0.06, 0.06]], 0.6);
            m.team(1.0);
            m.loft(&[[-0.8, 0.155, 0.155, 0.155], [-0.7, 0.16, 0.16, 0.16]], 0.6);
        });
        m.engine(0.54, 0.07, -1.0, 0.12, CYAN);
    });
    m.metal(IRON);
    m.rod(v(0.0, 0.25, 0.6), v(0.0, 0.52, 0.5), 0.008);
    nav(m, 0.32, 0.0, 0.5, 0.02);
}

/// Corvette: a lean gunship.
fn corvette(m: &mut Kit) {
    m.bevel = 0.015;
    m.paint(HULL);
    m.loft(&[[-0.9, 0.2, 0.16, 0.14], [-0.5, 0.24, 0.2, 0.16], [0.2, 0.2, 0.17, 0.14], [0.75, 0.1, 0.09, 0.09], [1.12, 0.0, 0.02, 0.02]], 0.5);
    m.team(1.0);
    m.zbox(0.0, 0.2, -0.75, 0.1, 0.03, 1.3, 0.5, 1.0);
    m.metal(STEEL);
    m.zbox(0.0, 0.26, -0.6, 0.22, 0.14, 0.42, 0.7, 0.7);
    m.glow(CYAN, STEADY);
    m.chip(0.0, 0.27, -0.172, 0.13, 0.05, 0.01);
    m.both(|m| {
        m.with(shift(0.3, -0.04, 0.0), |m| {
            m.metal(STEEL);
            m.loft(&[[-0.8, 0.09, 0.09, 0.09], [-0.2, 0.11, 0.1, 0.1], [0.2, 0.05, 0.05, 0.05]], 0.6);
            m.team(0.9);
            m.loft(&[[-0.5, 0.115, 0.105, 0.105], [-0.34, 0.118, 0.108, 0.108]], 0.6);
        });
        m.barrel(v(0.3, -0.04, 0.15), v(0.3, -0.04, 0.9), 0.028);
        muzzle(m, 0.3, -0.04, 0.92, 0.02, WARM);
        m.team(1.0);
        m.wing(v(0.2, 0.05, -0.45), v(0.2, 0.05, -0.9), v(0.52, 0.17, -0.8), v(0.52, 0.17, -0.98), 0.04);
        m.barrel(v(0.03, 0.29, 0.25), v(0.03, 0.3, 0.62), 0.015);
        m.engine(0.11, 0.0, -0.9, 0.095, CYAN);
    });
    m.metal(IRON);
    m.prism(0.0, 0.2, 0.2, 0.1, 0.08, 0.09, 8);
    m.metal(STEEL);
    m.wing(v(0.0, -0.1, -0.3), v(0.0, -0.1, -0.85), v(0.0, -0.36, -0.7), v(0.0, -0.36, -0.88), 0.04);
    nav(m, 0.53, 0.17, -0.9, 0.018);
}

/// Bomber: a broad wing hung with ordnance.
fn bomber(m: &mut Kit) {
    m.bevel = 0.015;
    m.paint(HULL);
    m.loft(&[[-0.55, 0.2, 0.16, 0.14], [0.0, 0.24, 0.2, 0.15], [0.5, 0.16, 0.14, 0.12], [0.86, 0.0, 0.03, 0.03]], 0.5);
    m.gloss(NAVY);
    m.loft(&[[0.2, 0.12, 0.22, -0.1], [0.4, 0.11, 0.2, -0.08], [0.62, 0.05, 0.1, -0.05]], 0.5);
    m.both(|m| {
        m.metal(STEEL);
        m.wing(v(0.18, 0.0, 0.45), v(0.18, 0.0, -0.5), v(1.3, 0.04, -0.25), v(1.3, 0.04, -0.6), 0.1);
        m.team(1.0);
        m.wing(v(1.02, 0.036, -0.14), v(1.02, 0.036, -0.58), v(1.32, 0.042, -0.24), v(1.32, 0.042, -0.61), 0.075);
        m.wing(v(1.3, 0.04, -0.3), v(1.3, 0.04, -0.6), v(1.37, 0.32, -0.46), v(1.37, 0.32, -0.63), 0.03);
        for x in [0.45, 0.72, 0.98] {
            m.metal(IRON);
            m.chip(x, -0.1, -0.2, 0.03, 0.08, 0.2);
            m.with(shift(x, -0.15, -0.2) * forward(), |m| {
                m.metal(DARK);
                m.dome(0.0, 0.0, 0.0, &[(0.0, -0.2), (0.05, -0.15), (0.06, 0.08), (0.04, 0.16), (0.0, 0.2)], 8);
                m.paint(HAZARD);
                m.band(0.0, 0.04, 0.0, 0.058, 0.064, 0.04, 8);
            });
        }
        m.engine(0.42, 0.03, -0.5, 0.085, CYAN);
        m.engine(0.75, 0.036, -0.5, 0.065, CYAN);
        m.team(0.9);
        m.wing(v(0.1, 0.12, -0.25), v(0.1, 0.12, -0.55), v(0.24, 0.4, -0.45), v(0.24, 0.4, -0.6), 0.03);
    });
    nav(m, 1.38, 0.32, -0.55, 0.02);
}

/// A pair of guns in a low round house at (x, y, z), firing forward.
fn guns(m: &mut Kit, x: f32, y: f32, z: f32, s: f32) {
    m.metal(IRON);
    m.prism(x, y, z, 0.13 * s, 0.11 * s, 0.09 * s, 8);
    for dx in [-0.05 * s, 0.05 * s] {
        m.barrel(v(x + dx, y + 0.06 * s, z + 0.05 * s), v(x + dx, y + 0.075 * s, z + 0.52 * s), 0.02 * s);
    }
}

/// Cruiser: a ship of the line, with a bridge, a turning aerial and guns along her back.
fn cruiser(m: &mut Kit) {
    m.bevel = 0.02;
    m.paint(HULL);
    m.loft(&[[-1.5, 0.3, 0.22, 0.22], [-1.0, 0.36, 0.26, 0.26], [0.2, 0.32, 0.24, 0.24], [1.0, 0.18, 0.16, 0.18], [1.7, 0.0, 0.03, 0.06]], 0.55);
    m.metal(IRON);
    m.loft(&[[-1.2, 0.14, -0.2, 0.42], [0.0, 0.16, -0.2, 0.46], [0.9, 0.05, -0.14, 0.3]], 0.6);
    m.metal(STEEL);
    m.zbox(0.0, 0.34, -0.95, 0.36, 0.2, 0.9, 0.8, 0.8);
    m.paint(HULL);
    m.zbox(0.0, 0.5, -0.8, 0.26, 0.16, 0.5, 0.8, 0.8);
    m.metal(STEEL);
    m.zbox(0.0, 0.64, -0.65, 0.32, 0.1, 0.26, 0.9, 0.8);
    m.glow(CYAN, STEADY);
    m.chip(0.0, 0.64, -0.384, 0.25, 0.05, 0.01);
    m.team(1.0);
    m.zbox(0.0, 0.262, 0.0, 0.12, 0.03, 1.2, 0.3, 1.0);
    m.both(|m| {
        m.team(0.95);
        m.zbox(0.35, 0.0, -1.0, 0.06, 0.22, 1.3, 0.8, 0.8);
        m.wing(v(0.3, 0.05, -0.9), v(0.3, 0.05, -1.45), v(0.64, 0.1, -1.25), v(0.64, 0.1, -1.5), 0.05);
        m.glow(WARM, STEADY);
        for k in 0..4 {
            m.chip(0.183, 0.35, -0.82 + 0.17 * k as f32, 0.006, 0.05, 0.08);
        }
        for z in [-0.35f32, 0.05, 0.45] {
            m.metal(DARK);
            m.tube(v(0.3, -0.06, z), v(0.52, -0.06, z + 0.1), 0.03, 0.022, 6);
        }
        m.engine(0.18, 0.0, -1.5, 0.11, CYAN);
    });
    m.engine(0.0, 0.05, -1.5, 0.12, CYAN);
    guns(m, 0.0, 0.24, 0.15, 1.0);
    guns(m, 0.0, 0.21, 0.62, 0.9);
    m.team(1.0);
    m.wing(v(0.0, 0.14, 1.0), v(0.0, -0.2, 1.0), v(0.0, 0.04, 1.74), v(0.0, -0.07, 1.74), 0.035);
    m.both(|m| {
        guns(m, 0.2, 0.42, -1.25, 0.45);
        m.metal(DARK);
        m.zbox(0.25, 0.235, -0.9, 0.025, 0.02, 1.5, 1.0, 1.0);
        m.glow(WARM, STEADY);
        for k in 0..5 {
            let z = 0.3 + 0.13 * k as f32;
            m.chip(0.345 - 0.175 * z, 0.0, z, 0.02, 0.035, 0.05);
        }
        m.glow(CYAN, RUN);
        m.chip(0.383, 0.0, -0.6, 0.008, 0.03, 0.7);
    });
    m.metal(IRON);
    m.tube(v(0.0, 0.69, -0.85), v(0.0, 0.98, -0.85), 0.02, 0.012, 5);
    m.turning(v(0.0, 0.0, -0.85), Vec3::Y, 2.0, 0.0);
    m.metal(STEEL);
    m.slab(0.0, 0.94, -0.85, 0.3, 0.07, 0.03);
    m.still();
    m.glow(RED, BLINK);
    m.lamp(0.0, 1.03, -0.85, 0.02);
    nav(m, 0.65, 0.1, -1.4, 0.022);
}

/// Dreadnought: the flagship, a great gun along her spine.
fn dreadnought(m: &mut Kit) {
    m.bevel = 0.025;
    m.paint(HULL);
    m.loft(&[[-2.4, 0.5, 0.3, 0.3], [-1.6, 0.62, 0.36, 0.34], [0.0, 0.56, 0.32, 0.32], [1.4, 0.3, 0.2, 0.24], [2.6, 0.0, 0.04, 0.08]], 0.5);
    m.metal(IRON);
    m.loft(&[[-2.0, 0.3, -0.26, 0.62], [-0.6, 0.34, -0.26, 0.7], [1.0, 0.14, -0.2, 0.46], [1.8, 0.0, -0.18, 0.3]], 0.6);
    // The city on her back.
    m.metal(STEEL);
    m.zbox(0.0, 0.44, -1.75, 0.7, 0.2, 1.75, 0.8, 0.8);
    m.paint(HULL);
    m.zbox(0.0, 0.62, -1.55, 0.5, 0.18, 1.15, 0.8, 0.8);
    m.metal(STEEL);
    m.zbox(0.0, 0.8, -1.35, 0.32, 0.2, 0.6, 0.8, 0.8);
    m.paint(HULL);
    m.zbox(0.0, 0.97, -1.2, 0.46, 0.12, 0.3, 0.9, 0.8);
    m.glow(CYAN, STEADY);
    m.chip(0.0, 0.97, -0.894, 0.37, 0.06, 0.01);
    m.mast(0.0, 1.03, -1.3, 0.6, RED, 0.0);
    m.metal(IRON);
    m.tube(v(0.0, 0.9, -0.95), v(0.0, 1.12, -0.95), 0.02, 0.014, 5);
    m.turning(v(0.0, 0.0, -0.95), Vec3::Y, 1.6, 0.0);
    m.metal(STEEL);
    m.slab(0.0, 1.1, -0.95, 0.4, 0.08, 0.04);
    m.still();
    // The spinal gun.
    m.metal(IRON);
    m.zbox(0.0, 0.32, 0.1, 0.26, 0.2, 1.3, 0.7, 0.8);
    m.barrel(v(0.0, 0.36, 1.3), v(0.0, 0.36, 2.55), 0.065);
    for k in 0..3 {
        m.glow(WARM, RUN + k as f32 * 0.3);
        m.with(shift(0.0, 0.36, 1.55 + 0.3 * k as f32) * forward(), |m| m.band(0.0, 0.0, 0.0, 0.07, 0.1, 0.05, 10));
    }
    muzzle(m, 0.0, 0.36, 2.6, 0.06, WARM);
    m.both(|m| {
        m.team(1.0);
        m.zbox(0.6, 0.02, -1.8, 0.08, 0.3, 2.2, 0.7, 0.7);
        m.wing(v(0.3, 0.4, -1.9), v(0.3, 0.4, -2.4), v(0.52, 0.88, -2.25), v(0.52, 0.88, -2.46), 0.05);
        m.metal(STEEL);
        m.wing(v(0.55, 0.0, -0.9), v(0.55, 0.0, -2.1), v(1.05, 0.0, -1.5), v(1.05, 0.0, -2.2), 0.12);
        m.with(shift(1.08, 0.0, 0.0), |m| {
            m.paint(HULL);
            m.loft(&[[-2.4, 0.16, 0.18, 0.18], [-1.5, 0.2, 0.22, 0.22], [-1.0, 0.07, 0.08, 0.08]], 0.6);
            m.team(1.0);
            m.loft(&[[-1.95, 0.2, 0.22, 0.22], [-1.8, 0.21, 0.23, 0.23]], 0.6);
        });
        m.engine(1.08, 0.0, -2.4, 0.15, CYAN);
        m.engine(0.3, 0.0, -2.4, 0.17, CYAN);
        m.engine(0.16, -0.42, -2.0, 0.11, CYAN);
        for (k, z) in [-0.3f32, 0.4, 1.0].into_iter().enumerate() {
            guns(m, 0.32 - 0.08 * k as f32, 0.3 - 0.05 * k as f32, z, 0.9);
        }
        m.glow(WARM, STEADY);
        for k in 0..8 {
            m.chip(0.353, 0.44, -1.6 + 0.19 * k as f32, 0.006, 0.05, 0.08);
        }
        for k in 0..5 {
            m.chip(0.253, 0.62, -1.42 + 0.19 * k as f32, 0.006, 0.05, 0.08);
        }
        m.glow(WARM, BREATHE);
        m.chip(0.575, -0.08, 0.3, 0.01, 0.08, 0.5);
    });
    m.engine(0.0, 0.0, -2.4, 0.17, CYAN);
    m.team(1.0);
    m.wing(v(0.0, 0.2, 1.5), v(0.0, -0.3, 1.5), v(0.0, 0.05, 2.66), v(0.0, -0.1, 2.66), 0.05);
    m.both(|m| {
        guns(m, 0.36, 0.53, -1.6, 0.5);
        guns(m, 0.26, 0.7, -0.75, 0.5);
        m.metal(DARK);
        m.zbox(0.44, 0.325, -2.3, 0.03, 0.02, 2.4, 1.0, 1.0);
        for k in 0..5 {
            m.metal(STEEL);
            m.wing(v(0.62, 0.12, -2.25 + 0.16 * k as f32), v(0.62, 0.12, -2.35 + 0.16 * k as f32), v(0.86, 0.42, -2.3 + 0.16 * k as f32), v(0.86, 0.42, -2.36 + 0.16 * k as f32), 0.02);
        }
        m.glow(WARM, STEADY);
        for k in 0..7 {
            let z = 0.45 + 0.13 * k as f32;
            m.chip(0.556 - 0.186 * z, 0.0, z, 0.02, 0.04, 0.06);
        }
        m.glow(CYAN, RUN);
        m.chip(0.642, 0.02, -0.7, 0.008, 0.04, 1.4);
        m.metal(IRON);
        m.rod(v(0.2, 0.9, -1.5), v(0.26, 1.3, -1.62), 0.008);
        m.paint(HAZARD);
        m.chip(0.3, 0.325, 1.2, 0.1, 0.012, 0.04);
        m.chip(0.26, 0.325, 1.32, 0.1, 0.012, 0.04);
    });
    nav(m, 1.3, 0.0, -1.9, 0.03);
}

/// Seeder: a habitat globe, a ring turning behind it, sails and a cluster of engines.
fn seeder(m: &mut Kit) {
    m.paint(HULL);
    m.ball(0.0, 0.0, 0.35, 0.42, 0.42, 0.42, 14, 0.0);
    m.with(shift(0.0, 0.0, 0.35) * forward(), |m| {
        m.glow(CYAN, STEADY);
        m.band(0.0, 0.16, 0.0, 0.36, 0.385, 0.06, 14);
        m.team(1.0);
        m.band(0.0, -0.06, 0.0, 0.4, 0.435, 0.1, 14);
        m.metal(IRON);
        m.tube(v(0.0, 0.4, 0.0), v(0.0, 0.7, 0.0), 0.02, 0.008, 5);
    });
    m.glow(WHITE, BLINK);
    m.lamp(0.0, 0.0, 1.06, 0.02);
    m.metal(IRON);
    m.truss(v(0.0, 0.0, -0.05), v(0.0, 0.0, -0.85), 0.2, 0.2, 4);
    m.metal(STEEL);
    m.zbox(0.0, 0.0, -1.15, 0.36, 0.36, 0.34, 1.0, 1.0);
    for (x, y) in [(-0.09, -0.09), (0.09, -0.09), (-0.09, 0.09), (0.09, 0.09)] {
        m.engine(x, y, -1.15, 0.075, CYAN);
    }
    m.both(|m| {
        m.paint(HULL);
        m.with(shift(0.2, 0.0, -0.55) * forward(), |m| m.dome(0.0, 0.0, 0.0, &[(0.0, -0.24), (0.08, -0.18), (0.08, 0.18), (0.0, 0.24)], 8));
        m.metal(IRON);
        m.rod(v(0.1, 0.0, -0.7), v(1.12, 0.0, -0.7), 0.015);
        for x in [0.46, 0.88] {
            m.gloss(NAVY);
            m.slab(x, -0.01, -0.7, 0.36, 0.02, 0.52);
            m.metal(STEEL);
            m.chip(x, 0.011, -0.7, 0.36, 0.004, 0.02);
            m.chip(x, 0.011, -0.7, 0.02, 0.004, 0.52);
        }
    });
    m.turning(v(0.0, 0.0, -0.3), Vec3::Z, 0.6, 0.0);
    m.with(shift(0.0, 0.0, -0.3) * forward(), |m| {
        m.paint(HULL);
        m.torus(0.0, 0.0, 0.0, 0.62, 0.07, 28, 6);
        m.metal(IRON);
        m.round(4, |m, _| m.rod(v(0.1, 0.0, 0.0), v(0.58, 0.0, 0.0), 0.02));
        m.round(12, |m, k| {
            if k % 3 == 0 {
                m.team(1.0);
                m.slab(0.62, -0.08, 0.0, 0.17, 0.16, 0.12);
            } else {
                m.glow(WARM, STEADY);
                m.chip(0.693, -0.02, 0.0, 0.006, 0.04, 0.06);
            }
        });
    });
    m.still();
}

/// Stormwing: twin hulls under forward-swept wings.
fn stormwing(m: &mut Kit) {
    m.bevel = 0.012;
    m.both(|m| {
        m.with(shift(0.3, 0.0, 0.0), |m| {
            m.paint(HULL);
            m.loft(&[[-0.6, 0.09, 0.09, 0.08], [0.0, 0.11, 0.1, 0.09], [0.6, 0.07, 0.06, 0.06], [0.95, 0.0, 0.01, 0.01]], 0.5);
        });
        m.engine(0.3, 0.0, -0.6, 0.085, CYAN);
        m.team(1.0);
        m.wing(v(0.38, 0.0, 0.0), v(0.38, 0.0, -0.42), v(1.0, 0.04, 0.46), v(1.0, 0.04, 0.2), 0.06);
        m.barrel(v(1.0, 0.04, 0.2), v(1.0, 0.04, 0.8), 0.02);
        m.glow(CYAN, BREATHE);
        m.rod(v(0.4, 0.035, 0.02), v(1.0, 0.065, 0.47), 0.012);
        m.team(0.9);
        m.wing(v(0.3, 0.09, -0.3), v(0.3, 0.09, -0.6), v(0.37, 0.35, -0.5), v(0.37, 0.35, -0.64), 0.03);
        m.paint(HAZARD);
        m.zbox(0.3, -0.13, -0.25, 0.09, 0.09, 0.5, 0.4, 0.4);
    });
    m.metal(STEEL);
    m.loft(&[[-0.4, 0.16, 0.1, 0.1], [0.0, 0.18, 0.13, 0.11], [0.45, 0.08, 0.07, 0.07], [0.62, 0.0, 0.01, 0.01]], 0.5);
    m.gloss(NAVY);
    m.loft(&[[0.02, 0.09, 0.18, -0.07], [0.2, 0.08, 0.16, -0.06], [0.4, 0.04, 0.09, -0.04]], 0.5);
    m.metal(STEEL);
    m.slab(0.0, -0.03, -0.3, 0.6, 0.05, 0.4);
    m.team(0.9);
    m.slab(0.0, 0.33, -0.57, 0.76, 0.025, 0.14);
    nav(m, 1.02, 0.05, 0.3, 0.016);
}

/// Phantom: a dark blade edged with light.
fn phantom(m: &mut Kit) {
    m.bevel = 0.008;
    m.both(|m| {
        m.metal(DARK);
        m.wing(v(0.0, 0.0, 0.72), v(0.0, 0.0, -0.5), v(0.64, -0.02, -0.45), v(0.5, -0.02, -0.64), 0.13);
        m.metal(IRON);
        m.wing(v(0.0, 0.05, 0.4), v(0.0, 0.05, -0.42), v(0.3, 0.015, -0.3), v(0.24, 0.015, -0.46), 0.09);
        m.metal(DARK);
        m.wing(v(0.2, 0.03, -0.3), v(0.2, 0.03, -0.56), v(0.31, 0.21, -0.5), v(0.31, 0.21, -0.63), 0.025);
        m.glow(VIOLET, BREATHE);
        m.rod(v(0.02, 0.0, 0.72), v(0.645, -0.02, -0.45), 0.012);
        m.chip(0.17, 0.0, -0.515, 0.2, 0.035, 0.01);
        m.with(shift(0.17, 0.0, -0.52) * backward(), |m| m.flame(0.0, 0.0, 0.0, 0.07, 0.6, 0.9));
    });
    m.gloss(0x3A2A5C);
    m.loft(&[[-0.1, 0.06, 0.12, -0.05], [0.15, 0.07, 0.13, -0.05], [0.4, 0.02, 0.08, -0.05]], 0.5);
    m.team(1.0);
    m.zbox(0.0, 0.098, -0.42, 0.06, 0.02, 0.3, 1.0, 1.0);
    m.glow(VIOLET, BREATHE);
    m.halo(0.0, 0.0, -0.6, 0.4, 0.35);
}

/// Medic: a pack with a lit cross and a mending tool.
fn medic(m: &mut Kit) {
    figure(m, 1.0, BONE, GREEN);
    m.bevel = 0.008;
    m.paint(BONE);
    m.slab(0.0, 0.36, -0.2, 0.2, 0.2, 0.08);
    m.glow(GREEN, BREATHE);
    m.chip(0.0, 0.4, -0.245, 0.04, 0.12, 0.01);
    m.chip(0.0, 0.44, -0.245, 0.12, 0.04, 0.01);
    m.metal(IRON);
    m.zbox(0.16, 0.39, 0.1, 0.035, 0.05, 0.16, 1.0, 0.8);
    m.glow(GREEN, BREATHE);
    m.lamp(0.16, 0.39, 0.28, 0.022);
    m.bevel = 0.03;
}

/// Sapper: charges on the back and a cutter that eats shields.
fn sapper(m: &mut Kit) {
    figure(m, 1.05, RUST, VIOLET);
    m.bevel = 0.008;
    m.metal(DARK);
    m.tube(v(0.17, 0.4, 0.05), v(0.17, 0.4, 0.4), 0.03, 0.03, 6);
    m.metal(STEEL);
    for dx in [-0.035, 0.035] {
        m.rod(v(0.17 + dx, 0.4, 0.4), v(0.17 + dx * 1.6, 0.4, 0.56), 0.008);
    }
    m.glow(VIOLET, BLINK);
    m.lamp(0.17, 0.4, 0.55, 0.02);
    m.paint(HAZARD);
    for x in [-0.06, 0.06] {
        m.tube(v(x, 0.38, -0.21), v(x, 0.58, -0.21), 0.035, 0.035, 6);
    }
    m.glow(RED, BLINK + 0.5);
    m.chip(0.0, 0.59, -0.21, 0.03, 0.02, 0.03);
    m.bevel = 0.03;
}

/// Mortar: a stubby tube on a small tracked carriage.
fn mortar(m: &mut Kit) {
    m.bevel = 0.015;
    m.both(|m| {
        m.metal(DARK);
        m.with(shift(0.2, 0.1, 0.0), |m| m.loft(&[[-0.3, 0.06, 0.04, 0.04], [-0.24, 0.06, 0.1, 0.1], [0.24, 0.06, 0.1, 0.1], [0.3, 0.06, 0.04, 0.04]], 0.6));
    });
    m.paint(OLIVE);
    m.zbox(0.0, 0.2, -0.26, 0.3, 0.14, 0.52, 0.9, 0.9);
    m.team(1.0);
    m.slab(0.0, 0.27, -0.12, 0.2, 0.03, 0.2);
    m.metal(IRON);
    m.prism(0.0, 0.27, 0.05, 0.1, 0.09, 0.06, 8);
    m.with(shift(0.0, 0.3, 0.05) * Mat4::from_rotation_x(0.6), |m| {
        m.metal(DARK);
        m.lathe(0.0, 0.0, 0.0, &[(0.0, 0.0), (0.07, 0.0), (0.06, 0.42), (0.075, 0.42), (0.075, 0.46), (0.05, 0.46)], 8);
        m.glow(WARM, BREATHE);
        m.lathe(0.0, 0.44, 0.0, &[(0.05, 0.0), (0.0, 0.0)], 8);
    });
    m.paint(HAZARD);
    for z in [-0.2, -0.12] {
        m.dome(0.1, 0.27, z, &[(0.025, 0.0), (0.025, 0.07), (0.0, 0.11)], 6);
    }
    m.bevel = 0.03;
}

/// Carrier: a flight deck with an island, fighters parked on it, and lit bays in her flanks.
fn carrier(m: &mut Kit) {
    m.bevel = 0.02;
    m.paint(HULL);
    m.loft(&[[-1.5, 0.5, 0.16, 0.2], [-0.8, 0.56, 0.18, 0.24], [0.6, 0.5, 0.16, 0.22], [1.4, 0.26, 0.1, 0.14], [1.75, 0.0, 0.03, 0.05]], 0.6);
    m.paint(SLATE);
    m.zbox(0.0, 0.2, -1.4, 0.8, 0.04, 2.7, 0.7, 1.0);
    for k in 0..7 {
        m.glow(CYAN, RUN + k as f32 * 0.13);
        m.chip(0.0, 0.222, -1.1 + 0.34 * k as f32, 0.05, 0.006, 0.16);
    }
    m.metal(STEEL);
    m.zbox(0.52, 0.34, -0.7, 0.2, 0.24, 0.7, 1.0, 0.8);
    m.paint(HULL);
    m.zbox(0.52, 0.5, -0.55, 0.24, 0.1, 0.36, 1.0, 0.8);
    m.glow(CYAN, STEADY);
    m.chip(0.52, 0.47, -0.186, 0.18, 0.05, 0.01);
    m.mast(0.52, 0.55, -0.5, 0.45, RED, 0.2);
    m.both(|m| {
        m.glow(GREEN, BREATHE);
        m.chip(0.565, -0.08, -0.2, 0.012, 0.12, 0.6);
        m.team(1.0);
        m.zbox(0.56, 0.02, -1.4, 0.06, 0.08, 1.0, 1.0, 1.0);
        m.engine(0.3, 0.0, -1.5, 0.12, CYAN);
        m.with(shift(0.2, 0.26, 0.5), |m| {
            m.paint(BONE);
            m.loft(&[[-0.14, 0.05, 0.03, 0.03], [0.0, 0.06, 0.04, 0.03], [0.2, 0.0, 0.01, 0.01]], 0.5);
            m.team(0.9);
            m.wing(v(0.04, 0.0, 0.02), v(0.04, 0.0, -0.14), v(0.2, 0.0, -0.1), v(0.2, 0.0, -0.16), 0.02);
        });
    });
    m.engine(0.0, 0.0, -1.5, 0.14, CYAN);
    nav(m, 0.6, 0.0, -1.3, 0.022);
}

/// Jammer: a turning dish and long aerials on a small hull.
fn jammer(m: &mut Kit) {
    m.bevel = 0.012;
    m.paint(HULL);
    m.loft(&[[-0.6, 0.14, 0.12, 0.12], [-0.2, 0.18, 0.15, 0.14], [0.4, 0.12, 0.1, 0.1], [0.75, 0.0, 0.02, 0.02]], 0.5);
    m.gloss(NAVY);
    m.loft(&[[0.1, 0.08, 0.16, -0.06], [0.3, 0.07, 0.14, -0.05], [0.5, 0.03, 0.08, -0.04]], 0.5);
    m.both(|m| {
        m.team(1.0);
        m.wing(v(0.14, 0.0, 0.0), v(0.14, 0.0, -0.5), v(0.5, 0.0, -0.3), v(0.5, 0.0, -0.55), 0.05);
        m.metal(IRON);
        m.rod(v(0.5, 0.0, -0.42), v(0.5, 0.0, 0.5), 0.012);
        m.glow(VIOLET, BLINK);
        m.lamp(0.5, 0.0, 0.52, 0.02);
        m.engine(0.1, 0.0, -0.6, 0.075, CYAN);
    });
    m.metal(IRON);
    m.tube(v(0.0, 0.14, -0.25), v(0.0, 0.34, -0.25), 0.03, 0.02, 6);
    m.glow(VIOLET, BREATHE);
    m.halo(0.0, 0.45, -0.25, 0.7, 0.25);
    m.turning(v(0.0, 0.0, -0.25), Vec3::Y, 1.5, 0.0);
    m.with(shift(0.0, 0.42, -0.25) * Mat4::from_rotation_x(0.9), |m| {
        m.metal(STEEL);
        m.dome(0.0, 0.0, 0.0, &[(0.0, -0.06), (0.2, -0.02), (0.34, 0.08)], 12);
        m.paint(BONE);
        m.dome(0.0, 0.01, 0.0, &[(0.34, 0.08), (0.2, -0.02), (0.0, -0.06)], 12);
        m.metal(IRON);
        m.rod(v(0.0, -0.05, 0.0), v(0.0, 0.22, 0.0), 0.01);
        m.glow(VIOLET, BREATHE);
        m.lamp(0.0, 0.24, 0.0, 0.03);
    });
    m.still();
}
