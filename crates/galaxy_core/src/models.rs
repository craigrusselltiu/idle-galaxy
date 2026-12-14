//! Little low-poly models of every building, troop and ship, put together from boxes, prisms
//! and balls. Faces are flat shaded. A vertex is the twelve floats of a Fowlr `MeshVertex`;
//! its colour's alpha tells `shaders/model.wgsl` what the face is made of (1 plain, 0.75 the
//! owner's colour, 0.5 glowing, 0.25 glowing in the owner's colour) and `uv.y` is its height
//! from 0 to 1, which construction rises along.
//!
//! Models stand on y = 0 and are a unit or two across; ships fly nose first along +z.

use glam::{Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub type Mesh = (Vec<[f32; 12]>, Vec<u32>);

const HULL: u32 = 0xC9D2DC;
const STEEL: u32 = 0x8E9AA8;
const IRON: u32 = 0x4A5562;
const DARK: u32 = 0x262C35;
const CONCRETE: u32 = 0x6E7781;
const GLASS: u32 = 0x8FD8EA;
const LEAF: u32 = 0x58B368;
const RUST: u32 = 0xB5623C;
const HAZARD: u32 = 0xE8B339;
const SAND: u32 = 0xD9B98A;
const ICE: u32 = 0xDDF1FA;
const WARM: u32 = 0xFFB347;
const CYAN: u32 = 0x6FE6FF;
const ACID: u32 = 0x9BE564;
const VIOLET: u32 = 0xB48CFF;
const LAVA: u32 = 0xFF6A2B;

struct Build {
    v: Vec<[f32; 12]>,
    i: Vec<u32>,
    m: Mat4,
    c: [f32; 4],
}

fn linear(hex: u32) -> [f32; 3] {
    let f = |v: u32| {
        let v = (v & 255) as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    [f(hex >> 16), f(hex >> 8), f(hex)]
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

impl Build {
    fn new() -> Build {
        Build { v: Vec::new(), i: Vec::new(), m: Mat4::IDENTITY, c: [1.0; 4] }
    }

    fn paint(&mut self, hex: u32) {
        let c = linear(hex);
        self.c = [c[0], c[1], c[2], 1.0];
    }

    fn glow(&mut self, hex: u32) {
        let c = linear(hex);
        self.c = [c[0], c[1], c[2], 0.5];
    }

    /// The owner's colour, at brightness `k`.
    fn team(&mut self, k: f32) {
        self.c = [k, k, k, 0.75];
    }

    fn team_glow(&mut self) {
        self.c = [1.0, 1.0, 1.0, 0.25];
    }

    /// Places what follows.
    fn at(&mut self, m: Mat4) {
        self.m = m;
    }

    fn home(&mut self) {
        self.m = Mat4::IDENTITY;
    }

    /// A flat polygon, turned to face away from `inside`.
    fn face(&mut self, pts: &[Vec3], inside: Vec3) {
        let n = pts.len();
        // Newell's method: sound even when corners coincide (a pyramid's tip).
        let mut normal = Vec3::ZERO;
        let mut centre = Vec3::ZERO;
        for k in 0..n {
            let (a, b) = (pts[k], pts[(k + 1) % n]);
            normal += v((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y));
            centre += a / n as f32;
        }
        if normal.length_squared() < 1e-12 {
            return;
        }
        let flip = normal.dot(centre - inside) < 0.0;
        let normal = self.m.transform_vector3(if flip { -normal } else { normal }).normalize();
        let base = self.v.len() as u32;
        for k in 0..n {
            let p = self.m.transform_point3(pts[if flip { n - 1 - k } else { k }]);
            self.v.push([p.x, p.y, p.z, normal.x, normal.y, normal.z, 0.0, 0.0, self.c[0], self.c[1], self.c[2], self.c[3]]);
        }
        for k in 1..n as u32 - 1 {
            self.i.extend_from_slice(&[base, base + k, base + k + 1]);
        }
    }

    /// A six-sided solid from two rings of four corners.
    fn hexa(&mut self, a: [Vec3; 4], b: [Vec3; 4]) {
        let inside = (a.iter().sum::<Vec3>() + b.iter().sum::<Vec3>()) / 8.0;
        self.face(&a, inside);
        self.face(&b, inside);
        for k in 0..4 {
            let j = (k + 1) % 4;
            self.face(&[a[k], a[j], b[j], b[k]], inside);
        }
    }

    /// A box standing on (x, y, z), its top scaled by (tx, tz).
    fn taper(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, tx: f32, tz: f32) {
        let ring = |y: f32, w: f32, d: f32| [v(x - w, y, z - d), v(x + w, y, z - d), v(x + w, y, z + d), v(x - w, y, z + d)];
        self.hexa(ring(y, w * 0.5, d * 0.5), ring(y + h, w * 0.5 * tx, d * 0.5 * tz));
    }

    fn slab(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) {
        self.taper(x, y, z, w, h, d, 1.0, 1.0);
    }

    /// A box centred on (x, y) running forward from z, its far end scaled by (tx, ty).
    fn zbox(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, len: f32, tx: f32, ty: f32) {
        let ring = |z: f32, w: f32, h: f32| [v(x - w, y - h, z), v(x + w, y - h, z), v(x + w, y + h, z), v(x - w, y + h, z)];
        self.hexa(ring(z, w * 0.5, h * 0.5), ring(z + len, w * 0.5 * tx, h * 0.5 * ty));
    }

    /// An n-sided prism standing on (x, y, z), radius `r0` at the foot and `r1` at the top.
    fn prism(&mut self, x: f32, y: f32, z: f32, r0: f32, r1: f32, h: f32, n: u32) {
        let ring = |y: f32, r: f32| -> Vec<Vec3> {
            (0..n).map(|k| { let a = (k as f32 + 0.5) / n as f32 * TAU; v(x + r * a.cos(), y, z + r * a.sin()) }).collect()
        };
        let (a, b) = (ring(y, r0), ring(y + h, r1));
        let inside = v(x, y + h * 0.5, z);
        self.face(&a, inside);
        self.face(&b, inside);
        for k in 0..n as usize {
            let j = (k + 1) % n as usize;
            self.face(&[a[k], a[j], b[j], b[k]], inside);
        }
    }

    /// A flat ring facing up.
    fn annulus(&mut self, y: f32, r0: f32, r1: f32, n: u32) {
        for k in 0..n {
            let (a, b) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
            let p = |r: f32, a: f32| v(r * a.cos(), y, r * a.sin());
            self.face(&[p(r0, a), p(r1, a), p(r1, b), p(r0, b)], v(0.0, y - 1.0, 0.0));
        }
    }

    /// An ellipsoid about (x, y, z) with `n` sides; `cut` of it is left off the bottom (0.5
    /// leaves a dome).
    fn ball(&mut self, x: f32, y: f32, z: f32, rx: f32, ry: f32, rz: f32, n: u32, cut: f32) {
        let lat = (n / 2).max(3);
        let at = |i: u32, j: u32| {
            let theta = std::f32::consts::PI * (1.0 - cut) * j as f32 / lat as f32;
            let phi = TAU * i as f32 / n as f32;
            v(x + rx * theta.sin() * phi.cos(), y + ry * theta.cos(), z + rz * theta.sin() * phi.sin())
        };
        for j in 0..lat {
            for i in 0..n {
                self.face(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], v(x, y, z));
            }
        }
    }

    fn done(mut self) -> Mesh {
        let (lo, hi) = self.v.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
        for p in &mut self.v {
            p[7] = (p[1] - lo) / (hi - lo).max(1e-6);
        }
        (self.v, self.i)
    }
}

fn turn(k: u32, of: u32) -> Mat4 {
    Mat4::from_rotation_y(k as f32 / of as f32 * TAU)
}

fn shift(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(v(x, y, z))
}

/// Lays what follows along +z instead of +y.
fn forward() -> Mat4 {
    Mat4::from_rotation_x(FRAC_PI_2)
}

/// Building `b` (in `galaxy_sim::B` order) as raised on a world of `kind`.
pub fn building(b: usize, kind: usize) -> Mesh {
    let mut m = Build::new();
    match b {
        0 => {
            // Command: a stepped tower with a lit band and a beacon.
            m.paint(CONCRETE);
            m.prism(0.0, 0.0, 0.0, 1.25, 1.1, 0.35, 8);
            m.paint(HULL);
            m.prism(0.0, 0.35, 0.0, 0.8, 0.62, 0.9, 8);
            m.team(1.0);
            m.prism(0.0, 1.25, 0.0, 0.7, 0.7, 0.14, 8);
            m.paint(STEEL);
            m.prism(0.0, 1.39, 0.0, 0.5, 0.38, 0.75, 6);
            m.glow(CYAN);
            m.prism(0.0, 2.14, 0.0, 0.42, 0.42, 0.1, 6);
            m.paint(HULL);
            m.prism(0.0, 2.24, 0.0, 0.46, 0.2, 0.3, 6);
            m.paint(IRON);
            m.prism(0.0, 2.54, 0.0, 0.04, 0.02, 0.9, 4);
            m.team_glow();
            m.ball(0.0, 3.5, 0.0, 0.1, 0.1, 0.1, 6, 0.0);
            for s in [-1.0, 1.0] {
                m.paint(STEEL);
                m.slab(s * 1.0, 0.35, 0.0, 0.5, 0.4, 0.7);
                m.glow(WARM);
                m.slab(s * 1.26, 0.48, 0.0, 0.02, 0.14, 0.4);
            }
        }
        1 => {
            // Mine: a derrick, a conveyor and a heap of ore.
            m.paint(CONCRETE);
            m.slab(0.0, 0.0, 0.0, 2.1, 0.2, 1.6);
            m.paint(IRON);
            m.taper(-0.45, 0.2, 0.0, 0.9, 1.7, 0.9, 0.3, 0.3);
            m.paint(HAZARD);
            m.slab(-0.45, 1.9, 0.0, 0.5, 0.12, 0.5);
            m.glow(WARM);
            m.ball(-0.45, 2.12, 0.0, 0.1, 0.1, 0.1, 6, 0.0);
            m.paint(STEEL);
            m.at(shift(0.2, 0.85, 0.0) * Mat4::from_rotation_z(-0.5));
            m.slab(0.0, 0.0, 0.0, 1.5, 0.12, 0.34);
            m.home();
            m.team(0.9);
            m.slab(-0.45, 0.2, 0.52, 0.5, 0.5, 0.12);
            m.paint(RUST);
            m.ball(0.75, 0.2, 0.15, 0.45, 0.36, 0.4, 6, 0.5);
            m.ball(0.5, 0.2, -0.45, 0.3, 0.22, 0.3, 6, 0.5);
        }
        2 => {
            // Biodome: glass over green, with an airlock.
            m.paint(CONCRETE);
            m.prism(0.0, 0.0, 0.0, 1.15, 1.05, 0.22, 10);
            m.paint(GLASS);
            m.ball(0.0, 0.22, 0.0, 0.95, 0.85, 0.95, 10, 0.5);
            m.team(1.0);
            m.prism(0.0, 0.2, 0.0, 1.0, 1.0, 0.09, 10);
            m.paint(LEAF);
            for k in 0..5 {
                m.at(turn(k, 5) * shift(1.02, 0.22, 0.0));
                m.prism(0.0, 0.0, 0.0, 0.11, 0.0, 0.42, 5);
            }
            m.home();
            m.paint(HULL);
            m.slab(0.0, 0.22, 1.0, 0.5, 0.45, 0.3);
            m.glow(WARM);
            m.slab(0.0, 0.3, 1.16, 0.2, 0.25, 0.02);
        }
        3 => {
            // Skimmer: tanks and a tall intake funnel.
            m.paint(CONCRETE);
            m.prism(0.0, 0.0, 0.0, 1.0, 0.9, 0.2, 6);
            m.paint(HULL);
            m.prism(-0.4, 0.2, 0.0, 0.32, 0.32, 1.3, 8);
            m.ball(-0.4, 1.5, 0.0, 0.32, 0.2, 0.32, 8, 0.5);
            m.prism(0.4, 0.2, 0.15, 0.26, 0.26, 1.0, 8);
            m.ball(0.4, 1.2, 0.15, 0.26, 0.17, 0.26, 8, 0.5);
            m.team(1.0);
            m.prism(-0.4, 0.9, 0.0, 0.34, 0.34, 0.12, 8);
            m.paint(STEEL);
            m.prism(0.1, 0.2, -0.5, 0.08, 0.08, 1.9, 6);
            m.paint(IRON);
            m.prism(0.1, 2.1, -0.5, 0.1, 0.55, 0.45, 8);
            m.glow(CYAN);
            m.prism(0.1, 2.5, -0.5, 0.45, 0.45, 0.05, 8);
        }
        4 => {
            // Reactor: a glowing core between cooling fins.
            m.paint(CONCRETE);
            m.prism(0.0, 0.0, 0.0, 1.15, 1.05, 0.2, 8);
            m.paint(IRON);
            m.prism(0.0, 0.2, 0.0, 0.9, 0.75, 0.55, 8);
            m.glow(CYAN);
            m.prism(0.0, 0.75, 0.0, 0.5, 0.5, 0.5, 8);
            m.paint(HULL);
            m.prism(0.0, 1.25, 0.0, 0.62, 0.4, 0.25, 8);
            m.team(1.0);
            m.prism(0.0, 0.68, 0.0, 0.8, 0.8, 0.07, 8);
            m.paint(STEEL);
            for k in 0..4 {
                m.at(turn(k, 4) * Mat4::from_rotation_y(0.785));
                m.taper(0.85, 0.2, 0.0, 0.16, 1.2, 0.5, 1.0, 0.5);
            }
        }
        5 => {
            // Depot: stacked containers under a crane.
            m.paint(CONCRETE);
            m.slab(0.0, 0.0, 0.0, 2.1, 0.15, 1.7);
            m.paint(STEEL);
            m.slab(-0.5, 0.15, -0.3, 0.9, 0.7, 0.9);
            m.team(0.9);
            m.slab(-0.5, 0.85, -0.3, 0.86, 0.45, 0.86);
            m.paint(HULL);
            m.slab(0.5, 0.15, -0.3, 0.9, 0.9, 0.9);
            m.paint(RUST);
            m.slab(0.5, 0.15, 0.55, 0.7, 0.5, 0.5);
            m.paint(HAZARD);
            m.slab(-0.45, 0.15, 0.55, 0.6, 0.4, 0.5);
            m.paint(IRON);
            m.prism(0.95, 0.15, 0.62, 0.06, 0.06, 1.8, 4);
            m.slab(0.45, 1.9, 0.62, 1.2, 0.08, 0.1);
        }
        6 => {
            // Barracks: a bunker with a pitched roof and a flag.
            m.paint(CONCRETE);
            m.slab(0.0, 0.0, 0.0, 2.2, 0.15, 1.5);
            m.paint(IRON);
            m.slab(0.0, 0.15, 0.0, 1.9, 0.55, 1.2);
            m.paint(STEEL);
            m.taper(0.0, 0.7, 0.0, 1.9, 0.4, 1.2, 1.0, 0.45);
            m.glow(WARM);
            for x in [-0.6, 0.0, 0.6] {
                m.slab(x, 0.36, 0.61, 0.26, 0.18, 0.02);
            }
            m.paint(IRON);
            m.prism(0.92, 0.15, 0.66, 0.035, 0.035, 1.6, 4);
            m.team(1.0);
            m.slab(1.14, 1.42, 0.66, 0.4, 0.28, 0.03);
        }
        7 => {
            // Shipyard: a landing deck under a gantry, with a hull on the slip.
            m.paint(CONCRETE);
            m.slab(0.0, 0.0, 0.0, 2.4, 0.18, 2.0);
            m.paint(DARK);
            m.slab(0.0, 0.18, 0.0, 1.6, 0.04, 1.3);
            m.glow(CYAN);
            for (x, z) in [(-0.9, -0.75), (0.9, -0.75), (-0.9, 0.75), (0.9, 0.75)] {
                m.slab(x, 0.18, z, 0.1, 0.07, 0.1);
            }
            m.paint(STEEL);
            m.slab(-1.02, 0.18, 0.0, 0.2, 1.5, 0.3);
            m.slab(1.02, 0.18, 0.0, 0.2, 1.5, 0.3);
            m.slab(0.0, 1.6, 0.0, 2.24, 0.15, 0.25);
            m.team(1.0);
            m.slab(0.0, 1.75, 0.0, 0.7, 0.12, 0.3);
            m.paint(HULL);
            m.at(shift(0.0, 0.62, 0.0) * forward());
            m.prism(0.0, -0.6, 0.0, 0.26, 0.26, 0.85, 6);
            m.prism(0.0, 0.25, 0.0, 0.26, 0.0, 0.45, 6);
        }
        8 => {
            // Turret: twin barrels on a swivel.
            m.paint(CONCRETE);
            m.prism(0.0, 0.0, 0.0, 0.75, 0.65, 0.3, 6);
            m.paint(IRON);
            m.prism(0.0, 0.3, 0.0, 0.4, 0.34, 0.45, 6);
            m.paint(HULL);
            m.taper(0.0, 0.75, 0.0, 0.72, 0.34, 0.85, 0.8, 0.8);
            m.team(1.0);
            m.slab(0.0, 1.09, 0.0, 0.3, 0.05, 0.6);
            for s in [-0.18, 0.18] {
                m.paint(DARK);
                m.zbox(s, 0.92, 0.4, 0.11, 0.11, 0.8, 1.0, 1.0);
                m.glow(WARM);
                m.zbox(s, 0.92, 1.2, 0.07, 0.07, 0.03, 1.0, 1.0);
            }
        }
        9 => {
            // Battery: a tilted missile rack and its radar.
            m.paint(CONCRETE);
            m.prism(0.0, 0.0, 0.0, 0.95, 0.85, 0.3, 8);
            m.paint(IRON);
            m.prism(0.0, 0.3, 0.0, 0.5, 0.45, 0.5, 8);
            m.at(shift(0.0, 1.05, 0.0) * Mat4::from_rotation_x(-0.6));
            m.paint(HULL);
            m.slab(0.0, -0.25, 0.0, 1.0, 0.5, 1.1);
            m.team(1.0);
            m.slab(0.0, 0.25, 0.0, 1.0, 0.06, 1.1);
            m.paint(DARK);
            for (x, y) in [(-0.25, -0.2), (0.25, -0.2), (-0.25, 0.02), (0.25, 0.02)] {
                m.slab(x, y, 0.56, 0.3, 0.17, 0.02);
            }
            m.home();
            m.paint(STEEL);
            m.prism(-0.7, 0.3, -0.5, 0.04, 0.04, 0.95, 4);
            m.ball(-0.7, 1.3, -0.5, 0.26, 0.08, 0.26, 8, 0.0);
        }
        10 => {
            // Shield: a pylon ringed with light, an emitter floating over it.
            m.paint(CONCRETE);
            m.prism(0.0, 0.0, 0.0, 0.8, 0.7, 0.25, 6);
            m.paint(HULL);
            m.prism(0.0, 0.25, 0.0, 0.45, 0.2, 1.5, 6);
            m.team_glow();
            m.prism(0.0, 0.7, 0.0, 0.43, 0.43, 0.07, 6);
            m.prism(0.0, 1.15, 0.0, 0.35, 0.35, 0.07, 6);
            m.ball(0.0, 2.3, 0.0, 0.27, 0.27, 0.27, 8, 0.0);
            m.paint(STEEL);
            for k in 0..3 {
                m.at(turn(k, 3));
                m.taper(0.3, 1.7, 0.0, 0.1, 0.55, 0.1, 0.4, 0.4);
            }
        }
        11 => {
            // Bastion: a gun platform that hangs over the colony.
            m.paint(STEEL);
            m.prism(0.0, -0.15, 0.0, 1.3, 1.3, 0.3, 8);
            m.paint(HULL);
            m.prism(0.0, 0.15, 0.0, 0.6, 0.4, 0.7, 8);
            m.paint(IRON);
            m.prism(0.0, -0.9, 0.0, 0.25, 0.5, 0.75, 8);
            m.team(1.0);
            m.prism(0.0, 0.15, 0.0, 1.32, 1.32, 0.08, 8);
            m.glow(CYAN);
            m.prism(0.0, -0.95, 0.0, 0.2, 0.2, 0.05, 8);
            m.glow(WARM);
            m.ball(0.0, 0.97, 0.0, 0.14, 0.14, 0.14, 6, 0.0);
            for k in 0..4 {
                m.at(turn(k, 4));
                m.paint(DARK);
                m.slab(1.0, 0.15, 0.0, 0.35, 0.25, 0.35);
                m.at(turn(k, 4) * shift(1.15, 0.28, 0.0) * Mat4::from_rotation_z(-FRAC_PI_2));
                m.prism(0.0, 0.0, 0.0, 0.05, 0.05, 0.6, 6);
            }
        }
        _ => special(&mut m, kind),
    }
    m.done()
}

/// The building only a world of `kind` can raise.
fn special(m: &mut Build, kind: usize) {
    match kind {
        0 => {
            // Academy: a columned hall.
            m.paint(CONCRETE);
            m.slab(0.0, 0.0, 0.0, 2.3, 0.15, 1.8);
            m.slab(0.0, 0.15, 0.0, 2.0, 0.12, 1.5);
            m.paint(HULL);
            for x in [-0.75, -0.25, 0.25, 0.75] {
                m.prism(x, 0.27, 0.6, 0.09, 0.09, 1.0, 6);
            }
            m.slab(0.0, 0.27, -0.15, 1.7, 1.0, 0.9);
            m.paint(STEEL);
            m.taper(0.0, 1.27, 0.0, 2.0, 0.5, 1.5, 1.0, 0.0);
            m.team(1.0);
            m.slab(0.0, 0.75, 0.31, 0.5, 0.4, 0.03);
            m.glow(WARM);
            m.slab(0.0, 0.27, 0.31, 0.3, 0.42, 0.04);
        }
        1 => {
            // Tidal Works: a turbine drum between two piers.
            m.paint(CONCRETE);
            m.slab(0.0, 0.0, 0.0, 2.2, 0.25, 1.4);
            m.paint(STEEL);
            m.taper(-0.85, 0.25, 0.0, 0.3, 1.0, 0.9, 0.6, 0.6);
            m.taper(0.85, 0.25, 0.0, 0.3, 1.0, 0.9, 0.6, 0.6);
            m.at(shift(0.0, 1.15, 0.0) * Mat4::from_rotation_z(FRAC_PI_2));
            m.paint(HULL);
            m.prism(0.0, -0.6, 0.0, 0.85, 0.85, 1.2, 10);
            m.glow(CYAN);
            m.prism(0.0, -0.63, 0.0, 0.5, 0.5, 1.26, 10);
            m.team(1.0);
            m.prism(0.0, -0.1, 0.0, 0.89, 0.89, 0.2, 10);
        }
        2 => {
            // Sun Spire: mirrors around a needle with a burning tip.
            m.paint(SAND);
            m.prism(0.0, 0.0, 0.0, 1.0, 0.8, 0.3, 6);
            m.paint(HULL);
            m.prism(0.0, 0.3, 0.0, 0.3, 0.08, 3.0, 6);
            m.team(1.0);
            m.prism(0.0, 1.6, 0.0, 0.25, 0.25, 0.1, 6);
            m.glow(WARM);
            m.ball(0.0, 3.45, 0.0, 0.22, 0.22, 0.22, 6, 0.0);
            m.paint(GLASS);
            for k in 0..4 {
                m.at(turn(k, 4) * shift(0.5, 0.75, 0.0) * Mat4::from_rotation_z(-0.6));
                m.slab(0.0, 0.0, 0.0, 0.07, 0.95, 0.6);
            }
        }
        3 => {
            // Cryo Vault: a frosted dome with a cold door.
            m.paint(ICE);
            m.ball(0.0, 0.0, 0.0, 1.15, 0.9, 1.15, 10, 0.5);
            m.team(1.0);
            m.prism(0.0, 0.0, 0.0, 1.2, 1.2, 0.12, 10);
            m.paint(STEEL);
            m.slab(0.0, 0.0, 0.95, 0.7, 0.7, 0.5);
            m.glow(CYAN);
            m.slab(0.0, 0.1, 1.21, 0.35, 0.45, 0.02);
            m.paint(IRON);
            m.prism(0.5, 0.7, -0.2, 0.1, 0.1, 0.5, 6);
            m.prism(-0.45, 0.7, -0.35, 0.1, 0.1, 0.4, 6);
        }
        4 => {
            // Deep Forge: a furnace with two burning stacks.
            m.paint(DARK);
            m.slab(0.0, 0.0, 0.0, 2.1, 0.3, 1.7);
            m.paint(IRON);
            m.taper(0.0, 0.3, 0.0, 1.7, 0.9, 1.3, 0.8, 0.8);
            m.prism(-0.5, 1.2, -0.3, 0.22, 0.16, 1.2, 6);
            m.prism(0.45, 1.2, -0.2, 0.18, 0.13, 0.9, 6);
            m.team(1.0);
            m.slab(0.0, 1.2, 0.0, 1.38, 0.06, 1.06);
            m.glow(LAVA);
            m.prism(-0.5, 2.4, -0.3, 0.14, 0.14, 0.04, 6);
            m.prism(0.45, 2.1, -0.2, 0.11, 0.11, 0.04, 6);
            m.slab(0.0, 0.42, 0.62, 0.9, 0.34, 0.06);
            m.slab(0.0, 0.3, 0.95, 0.3, 0.03, 0.5);
        }
        5 => {
            // Brood Vat: swollen sacs on stalks.
            m.paint(IRON);
            m.prism(0.0, 0.0, 0.0, 1.1, 0.95, 0.2, 7);
            m.team(1.0);
            m.prism(0.0, 0.2, 0.0, 0.98, 0.98, 0.06, 7);
            for (x, z, h, r) in [(-0.45, 0.2, 0.7, 0.5), (0.45, -0.1, 1.1, 0.42), (0.05, 0.6, 0.4, 0.32)] {
                m.paint(0x5B4A6B);
                m.prism(x, 0.2, z, 0.13, 0.09, h, 6);
                m.glow(ACID);
                m.ball(x, 0.2 + h + r * 0.75, z, r, r * 1.1, r, 8, 0.0);
            }
        }
        6 => {
            // Mass Driver: a long rail on a turntable.
            m.paint(CONCRETE);
            m.prism(0.0, 0.0, 0.0, 1.1, 1.0, 0.25, 8);
            m.paint(IRON);
            m.prism(0.0, 0.25, 0.0, 0.6, 0.5, 0.45, 8);
            m.at(shift(0.0, 0.95, -0.2) * Mat4::from_rotation_x(-0.5));
            m.paint(HULL);
            m.zbox(0.0, 0.0, -0.9, 0.34, 0.3, 2.6, 1.0, 1.0);
            m.team(1.0);
            for z in [-0.5, 0.2, 0.9] {
                m.zbox(0.0, 0.0, z, 0.52, 0.46, 0.12, 1.0, 1.0);
            }
            m.glow(CYAN);
            m.zbox(0.0, 0.0, 1.7, 0.2, 0.16, 0.03, 1.0, 1.0);
        }
        7 => {
            // Sky Harbor: a mooring mast with docking arms under a gas cell.
            m.paint(STEEL);
            m.prism(0.0, 0.0, 0.0, 1.0, 0.9, 0.2, 8);
            m.paint(HULL);
            m.prism(0.0, 0.2, 0.0, 0.3, 0.22, 1.6, 6);
            m.paint(SAND);
            m.ball(0.0, 2.3, 0.0, 0.62, 0.5, 0.62, 8, 0.0);
            m.team(1.0);
            m.prism(0.0, 2.25, 0.0, 0.64, 0.64, 0.1, 8);
            for k in 0..3 {
                m.at(turn(k, 3));
                m.paint(STEEL);
                m.slab(0.75, 1.2, 0.0, 1.0, 0.08, 0.22);
                m.glow(CYAN);
                m.slab(1.25, 1.28, 0.0, 0.12, 0.04, 0.22);
            }
        }
        _ => {
            // Phase Lab: a crystal held in three claws.
            m.paint(STEEL);
            m.prism(0.0, 0.0, 0.0, 1.0, 0.9, 0.2, 6);
            m.team(1.0);
            m.prism(0.0, 0.2, 0.0, 0.75, 0.75, 0.07, 6);
            m.glow(VIOLET);
            m.prism(0.0, 1.0, 0.0, 0.0, 0.5, 0.7, 4);
            m.prism(0.0, 1.7, 0.0, 0.5, 0.0, 0.9, 4);
            m.paint(IRON);
            for k in 0..3 {
                m.at(turn(k, 3));
                m.taper(0.7, 0.2, 0.0, 0.2, 1.0, 0.25, 0.4, 0.4);
            }
        }
    }
    m.home();
}

/// A soldier `s` times the usual size: legs, a torso in the owner's colour, arms and a head.
fn figure(m: &mut Build, s: f32) {
    m.paint(DARK);
    m.slab(-0.07 * s, 0.0, 0.0, 0.09 * s, 0.26 * s, 0.1 * s);
    m.slab(0.07 * s, 0.0, 0.0, 0.09 * s, 0.26 * s, 0.1 * s);
    m.team(1.0);
    m.slab(0.0, 0.26 * s, 0.0, 0.26 * s, 0.26 * s, 0.15 * s);
    m.paint(IRON);
    m.slab(-0.17 * s, 0.3 * s, 0.0, 0.07 * s, 0.2 * s, 0.08 * s);
    m.slab(0.17 * s, 0.3 * s, 0.0, 0.07 * s, 0.2 * s, 0.08 * s);
    m.paint(HULL);
    m.prism(0.0, 0.53 * s, 0.0, 0.085 * s, 0.085 * s, 0.13 * s, 6);
}

/// Unit `u` (in `galaxy_sim::U` order).
pub fn unit(u: usize) -> Mesh {
    let mut m = Build::new();
    match u {
        0 => {
            // Trooper.
            figure(&mut m, 1.0);
            m.paint(DARK);
            m.zbox(0.17, 0.4, 0.0, 0.045, 0.05, 0.32, 1.0, 1.0);
        }
        1 => {
            // Lancer: a launcher over the shoulder.
            figure(&mut m, 1.0);
            m.paint(STEEL);
            m.zbox(0.15, 0.58, -0.25, 0.09, 0.09, 0.6, 1.0, 1.0);
            m.paint(HAZARD);
            m.zbox(0.15, 0.58, 0.35, 0.12, 0.12, 0.08, 1.0, 1.0);
        }
        2 => {
            // Walker: a cabin on two bent legs.
            for s in [-0.22, 0.22] {
                m.paint(IRON);
                m.taper(s, 0.0, 0.05, 0.14, 0.3, 0.3, 1.0, 0.6);
                m.slab(s, 0.3, -0.05, 0.1, 0.25, 0.12);
                m.paint(DARK);
                m.zbox(s * 1.4, 0.62, 0.25, 0.08, 0.08, 0.4, 1.0, 1.0);
            }
            m.paint(HULL);
            m.slab(0.0, 0.5, 0.0, 0.5, 0.3, 0.6);
            m.team(1.0);
            m.slab(0.0, 0.8, -0.05, 0.4, 0.08, 0.4);
            m.glow(CYAN);
            m.slab(0.0, 0.6, 0.31, 0.3, 0.1, 0.02);
        }
        3 => {
            // Breaker: a tracked ram.
            m.paint(DARK);
            m.slab(-0.3, 0.0, 0.0, 0.16, 0.22, 0.9);
            m.slab(0.3, 0.0, 0.0, 0.16, 0.22, 0.9);
            m.paint(STEEL);
            m.taper(0.0, 0.12, 0.0, 0.5, 0.3, 0.85, 0.9, 0.8);
            m.team(1.0);
            m.slab(0.0, 0.42, -0.1, 0.36, 0.14, 0.4);
            m.paint(HAZARD);
            m.at(shift(0.0, 0.25, 0.42) * forward());
            m.prism(0.0, 0.0, 0.0, 0.26, 0.04, 0.42, 6);
        }
        4 => {
            // Ranger: taller, a pack and a long rifle.
            figure(&mut m, 1.2);
            m.paint(IRON);
            m.slab(0.0, 0.34, -0.14, 0.22, 0.26, 0.1);
            m.prism(0.08, 0.6, -0.14, 0.012, 0.012, 0.4, 4);
            m.team_glow();
            m.slab(0.0, 0.69, 0.1, 0.14, 0.04, 0.02);
            m.paint(DARK);
            m.zbox(0.2, 0.48, -0.05, 0.045, 0.05, 0.5, 1.0, 1.0);
        }
        5 => {
            // Leviathan: a great four-legged hull with a gun on its back.
            m.paint(0x3F6F78);
            m.ball(0.0, 0.8, 0.0, 0.55, 0.4, 0.82, 8, 0.0);
            m.paint(IRON);
            for (x, z) in [(-0.4, -0.45), (0.4, -0.45), (-0.4, 0.45), (0.4, 0.45)] {
                m.taper(x, 0.0, z, 0.22, 0.65, 0.22, 0.7, 0.7);
            }
            m.paint(HULL);
            m.slab(0.0, 0.72, 0.75, 0.36, 0.26, 0.36);
            m.glow(CYAN);
            m.slab(0.0, 0.85, 0.93, 0.26, 0.06, 0.02);
            m.team(1.0);
            m.slab(0.0, 1.14, -0.1, 0.5, 0.1, 0.8);
            m.paint(DARK);
            m.zbox(0.0, 1.3, -0.1, 0.11, 0.11, 0.7, 1.0, 1.0);
        }
        6 => {
            // Strider: three stilts under a cargo pod.
            m.paint(STEEL);
            for (x, z) in [(0.0, 0.3), (-0.26, -0.16), (0.26, -0.16)] {
                m.taper(x, 0.0, z, 0.07, 0.72, 0.07, 0.5, 0.5);
            }
            m.team(1.0);
            m.slab(0.0, 0.58, 0.0, 0.26, 0.16, 0.26);
            m.paint(SAND);
            m.prism(0.0, 0.74, 0.0, 0.26, 0.2, 0.2, 6);
            m.glow(WARM);
            m.slab(0.0, 0.8, 0.22, 0.1, 0.05, 0.02);
        }
        7 => {
            // Frost Guard: heavy armour behind a tower shield.
            figure(&mut m, 1.5);
            m.paint(ICE);
            m.slab(-0.14, 0.08, 0.2, 0.42, 0.66, 0.05);
            m.glow(CYAN);
            m.slab(-0.14, 0.5, 0.23, 0.3, 0.05, 0.02);
        }
        8 => {
            // Titan: a siege mech, cannon for each arm.
            m.paint(IRON);
            m.slab(-0.25, 0.0, 0.0, 0.22, 0.6, 0.3);
            m.slab(0.25, 0.0, 0.0, 0.22, 0.6, 0.3);
            m.paint(DARK);
            m.slab(0.0, 0.6, 0.0, 0.6, 0.15, 0.35);
            m.paint(HULL);
            m.taper(0.0, 0.75, 0.0, 0.6, 0.6, 0.45, 1.3, 1.1);
            m.glow(LAVA);
            m.slab(0.0, 0.98, 0.25, 0.18, 0.18, 0.02);
            m.slab(0.0, 1.38, 0.2, 0.2, 0.07, 0.1);
            for s in [-0.54, 0.54] {
                m.team(1.0);
                m.slab(s, 1.15, 0.0, 0.3, 0.25, 0.4);
                m.paint(DARK);
                m.slab(s, 0.75, 0.1, 0.16, 0.4, 0.18);
                m.zbox(s, 0.8, 0.19, 0.1, 0.1, 0.55, 1.0, 1.0);
            }
        }
        9 => {
            // Reaver: low, spined, many of them.
            m.paint(0x4B5A3A);
            m.ball(0.0, 0.16, 0.0, 0.17, 0.12, 0.27, 6, 0.0);
            m.team(1.0);
            m.taper(0.0, 0.24, -0.05, 0.08, 0.18, 0.3, 0.3, 0.2);
            m.paint(DARK);
            for (x, z) in [(-0.2, -0.12), (0.2, -0.12), (-0.2, 0.14), (0.2, 0.14)] {
                m.taper(x, 0.0, z, 0.05, 0.2, 0.05, 2.0, 1.0);
            }
            m.glow(ACID);
            m.ball(0.0, 0.2, 0.25, 0.07, 0.06, 0.06, 6, 0.0);
        }
        10 => {
            // Sentinel: a hovering drone.
            m.paint(HULL);
            m.ball(0.0, 0.5, 0.0, 0.2, 0.16, 0.2, 8, 0.0);
            m.team(1.0);
            m.prism(0.0, 0.47, 0.0, 0.3, 0.3, 0.05, 8);
            m.glow(CYAN);
            m.prism(0.0, 0.26, 0.0, 0.05, 0.12, 0.08, 6);
            m.paint(DARK);
            m.zbox(0.0, 0.46, 0.18, 0.05, 0.05, 0.24, 1.0, 1.0);
        }
        11 => {
            // Dart: a small arrowhead.
            m.paint(HULL);
            m.zbox(0.0, 0.0, -0.35, 0.22, 0.16, 0.4, 1.0, 1.0);
            m.zbox(0.0, 0.0, 0.05, 0.22, 0.16, 0.6, 0.1, 0.2);
            m.paint(GLASS);
            m.zbox(0.0, 0.09, -0.05, 0.12, 0.08, 0.3, 0.5, 0.3);
            m.team(1.0);
            for s in [-1.0, 1.0] {
                m.at(shift(s * 0.3, 0.0, -0.2) * Mat4::from_rotation_y(s * 0.5));
                m.slab(0.0, -0.02, 0.0, 0.5, 0.04, 0.26);
            }
            m.home();
            m.glow(CYAN);
            m.zbox(0.0, 0.0, -0.38, 0.16, 0.11, 0.03, 1.0, 1.0);
        }
        12 => {
            // Hauler: a fat hold between two engine pods.
            m.paint(STEEL);
            m.zbox(0.0, 0.0, -0.7, 0.6, 0.5, 1.1, 1.0, 1.0);
            m.paint(HULL);
            m.zbox(0.0, 0.0, 0.4, 0.6, 0.5, 0.36, 0.6, 0.5);
            m.glow(CYAN);
            m.zbox(0.0, 0.1, 0.72, 0.26, 0.08, 0.06, 1.0, 1.0);
            m.team(1.0);
            m.slab(0.0, 0.25, -0.15, 0.62, 0.05, 0.7);
            for s in [-0.42, 0.42] {
                m.paint(IRON);
                m.zbox(s, -0.08, -0.85, 0.22, 0.24, 0.55, 1.0, 1.0);
                m.glow(CYAN);
                m.zbox(s, -0.08, -0.88, 0.15, 0.16, 0.03, 1.0, 1.0);
            }
        }
        13 => {
            // Corvette: a lean gunship.
            m.paint(HULL);
            m.zbox(0.0, 0.0, -0.9, 0.36, 0.3, 1.3, 1.0, 1.0);
            m.zbox(0.0, 0.0, 0.4, 0.36, 0.3, 0.7, 0.2, 0.3);
            m.paint(GLASS);
            m.zbox(0.0, 0.18, -0.1, 0.2, 0.1, 0.36, 0.6, 0.4);
            m.team(1.0);
            m.slab(0.0, 0.15, -0.7, 0.05, 0.34, 0.5);
            for s in [-0.28, 0.28] {
                m.paint(STEEL);
                m.zbox(s, -0.03, -0.8, 0.2, 0.13, 0.9, 0.6, 0.6);
                m.paint(DARK);
                m.zbox(s, -0.03, 0.1, 0.06, 0.06, 0.5, 1.0, 1.0);
            }
            m.glow(CYAN);
            m.zbox(0.0, 0.0, -0.93, 0.26, 0.2, 0.03, 1.0, 1.0);
        }
        14 => {
            // Bomber: a broad wing hung with ordnance.
            m.paint(STEEL);
            m.zbox(0.0, 0.0, -0.5, 0.4, 0.26, 1.0, 1.0, 1.0);
            m.zbox(0.0, 0.0, 0.5, 0.4, 0.26, 0.4, 0.4, 0.5);
            for s in [-1.0, 1.0] {
                m.paint(IRON);
                m.slab(s * 0.7, -0.05, -0.1, 1.0, 0.08, 0.7);
                m.team(1.0);
                m.slab(s * 1.22, -0.07, -0.1, 0.1, 0.12, 0.8);
                m.paint(HAZARD);
                m.zbox(s * 0.45, -0.15, -0.3, 0.14, 0.14, 0.5, 0.3, 0.3);
                m.zbox(s * 0.85, -0.15, -0.3, 0.14, 0.14, 0.5, 0.3, 0.3);
                m.glow(CYAN);
                m.zbox(s * 0.11, 0.0, -0.53, 0.15, 0.17, 0.03, 1.0, 1.0);
            }
        }
        15 => {
            // Cruiser: a ship of the line with a bridge and turrets.
            m.paint(HULL);
            m.zbox(0.0, 0.0, -1.4, 0.6, 0.45, 2.0, 1.0, 1.0);
            m.zbox(0.0, 0.0, 0.6, 0.6, 0.45, 1.1, 0.25, 0.35);
            m.paint(STEEL);
            m.slab(0.0, 0.22, -0.9, 0.4, 0.3, 0.7);
            m.glow(CYAN);
            m.slab(0.0, 0.4, -0.54, 0.3, 0.07, 0.02);
            m.team(1.0);
            m.slab(0.0, 0.225, 0.15, 0.25, 0.03, 0.9);
            for s in [-1.0, 1.0] {
                m.team(0.9);
                m.zbox(s * 0.36, 0.0, -1.0, 0.14, 0.3, 1.2, 1.0, 0.6);
                m.paint(IRON);
                m.zbox(s * 0.2, 0.0, -1.62, 0.26, 0.32, 0.25, 1.0, 1.0);
                m.glow(CYAN);
                m.zbox(s * 0.2, 0.0, -1.65, 0.18, 0.22, 0.03, 1.0, 1.0);
            }
            for z in [0.0, 0.45] {
                m.paint(DARK);
                m.prism(0.0, 0.225, z, 0.13, 0.11, 0.1, 6);
                m.zbox(0.0, 0.29, z, 0.05, 0.05, 0.34, 1.0, 1.0);
            }
        }
        16 => {
            // Dreadnought: the flagship.
            m.paint(STEEL);
            m.zbox(0.0, 0.0, -2.2, 1.1, 0.6, 3.0, 1.0, 1.0);
            m.paint(HULL);
            m.zbox(0.0, 0.0, 0.8, 1.1, 0.6, 1.8, 0.15, 0.3);
            m.slab(0.0, 0.3, -1.6, 0.7, 0.3, 1.6);
            m.paint(STEEL);
            m.slab(0.0, 0.6, -1.4, 0.4, 0.35, 0.8);
            m.glow(CYAN);
            m.slab(0.0, 0.8, -0.99, 0.3, 0.08, 0.02);
            m.team(1.0);
            m.slab(0.0, 0.3, 0.0, 0.3, 0.04, 1.6);
            m.paint(IRON);
            m.zbox(0.0, -0.4, -1.6, 0.4, 0.3, 2.2, 0.5, 0.4);
            for s in [-1.0, 1.0] {
                m.team(0.9);
                m.zbox(s * 0.62, 0.0, -1.8, 0.16, 0.4, 2.4, 1.0, 0.5);
                m.glow(WARM);
                m.zbox(s * 0.71, 0.08, -1.4, 0.02, 0.05, 1.4, 1.0, 1.0);
                for z in [-0.4, 0.1, 0.6] {
                    m.paint(DARK);
                    m.prism(s * 0.32, 0.3, z, 0.14, 0.12, 0.12, 6);
                    m.zbox(s * 0.32, 0.38, z, 0.05, 0.05, 0.36, 1.0, 1.0);
                }
            }
            for x in [-0.36, 0.0, 0.36] {
                m.paint(IRON);
                m.zbox(x, 0.0, -2.5, 0.3, 0.4, 0.32, 1.0, 1.0);
                m.glow(CYAN);
                m.zbox(x, 0.0, -2.53, 0.22, 0.28, 0.03, 1.0, 1.0);
            }
        }
        17 => {
            // Seeder: a habitat globe in a ring, with sails.
            m.paint(HULL);
            m.ball(0.0, 0.0, 0.3, 0.5, 0.5, 0.5, 8, 0.0);
            m.paint(STEEL);
            m.zbox(0.0, 0.0, -0.9, 0.3, 0.3, 1.0, 1.0, 1.0);
            m.paint(IRON);
            m.zbox(0.0, 0.0, -1.15, 0.3, 0.3, 0.25, 1.5, 1.5);
            m.glow(CYAN);
            m.zbox(0.0, 0.0, -1.18, 0.22, 0.22, 0.03, 1.0, 1.0);
            m.paint(GLASS);
            m.slab(-0.75, -0.02, -0.5, 0.8, 0.03, 0.4);
            m.slab(0.75, -0.02, -0.5, 0.8, 0.03, 0.4);
            m.team(1.0);
            m.at(shift(0.0, 0.0, 0.3) * forward());
            m.prism(0.0, -0.06, 0.0, 0.68, 0.68, 0.12, 10);
        }
        18 => {
            // Stormwing: twin hulls and forward-swept wings.
            for s in [-1.0, 1.0] {
                m.home();
                m.paint(HULL);
                m.zbox(s * 0.25, 0.0, -0.6, 0.18, 0.18, 1.2, 1.0, 1.0);
                m.zbox(s * 0.25, 0.0, 0.6, 0.18, 0.18, 0.5, 0.2, 0.2);
                m.glow(CYAN);
                m.zbox(s * 0.25, 0.0, -0.63, 0.13, 0.13, 0.03, 1.0, 1.0);
                m.paint(HAZARD);
                m.zbox(s * 0.25, -0.14, -0.2, 0.1, 0.1, 0.5, 0.3, 0.3);
                m.team(1.0);
                m.at(shift(s * 0.62, 0.0, -0.1) * Mat4::from_rotation_y(-s * 0.45));
                m.slab(0.0, -0.03, 0.0, 0.7, 0.06, 0.34);
            }
            m.home();
            m.paint(STEEL);
            m.slab(0.0, -0.05, -0.3, 0.5, 0.1, 0.6);
        }
        _ => {
            // Phantom: a dark blade edged with light.
            m.paint(DARK);
            m.zbox(0.0, 0.0, -0.2, 1.0, 0.14, 1.2, 0.05, 0.4);
            m.zbox(0.0, 0.0, -0.6, 0.6, 0.14, 0.4, 1.67, 1.0);
            m.paint(IRON);
            m.zbox(0.0, 0.1, -0.4, 0.22, 0.12, 0.8, 0.3, 0.4);
            m.team(1.0);
            m.zbox(0.0, 0.17, -0.3, 0.07, 0.03, 0.45, 1.0, 1.0);
            m.glow(VIOLET);
            m.zbox(0.0, 0.0, -0.63, 0.44, 0.09, 0.03, 1.0, 1.0);
            m.slab(-0.3, 0.07, -0.25, 0.04, 0.012, 0.4);
            m.slab(0.3, 0.07, -0.25, 0.04, 0.012, 0.4);
        }
    }
    m.done()
}

/// The foundation a colony stands on: ten units across its top, which sits at y = 0.
pub fn pad() -> Mesh {
    let mut m = Build::new();
    m.paint(CONCRETE);
    m.prism(0.0, -3.0, 0.0, 9.0, 10.2, 3.0, 28);
    m.paint(0x39424D);
    m.annulus(0.01, 0.0, 9.9, 28);
    m.paint(0x4C5663);
    m.annulus(0.02, 3.3, 3.42, 28);
    m.annulus(0.02, 6.6, 6.72, 28);
    m.team(0.85);
    m.annulus(0.02, 9.25, 9.6, 28);
    m.glow(CYAN);
    for k in 0..14 {
        m.at(turn(k, 14));
        m.slab(9.95, -0.05, 0.0, 0.16, 0.12, 0.3);
    }
    m.done()
}

/// A drop pod, falling foot first.
pub fn pod() -> Mesh {
    let mut m = Build::new();
    m.paint(IRON);
    m.prism(0.0, 0.0, 0.0, 0.2, 0.3, 0.5, 6);
    m.team(1.0);
    m.prism(0.0, 0.5, 0.0, 0.3, 0.1, 0.25, 6);
    m.glow(WARM);
    m.prism(0.0, -0.06, 0.0, 0.15, 0.15, 0.06, 6);
    m.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_a_sound_mesh() {
        let mut all: Vec<Mesh> = (0..13).map(|b| building(b, 0)).collect();
        all.extend((0..9).map(|k| building(12, k)));
        all.extend((0..20).map(unit));
        all.push(pad());
        all.push(pod());
        for (v, i) in &all {
            assert!(v.len() > 20 && i.len() % 3 == 0);
            assert!(i.iter().all(|&k| (k as usize) < v.len()));
            for p in v {
                assert!(p.iter().all(|f| f.is_finite()));
                let n = (p[3] * p[3] + p[4] * p[4] + p[5] * p[5]).sqrt();
                assert!((n - 1.0).abs() < 1e-3);
            }
        }
    }
}
