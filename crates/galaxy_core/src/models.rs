//! Models of every building, troop and ship, put together in code from bevelled blocks, turned
//! profiles, lofted hulls, lattice girders, pipes and panes. A model is a handful of parts:
//! its surfaces, its glass, its light (halos and exhaust, drawn added over the rest), and
//! whatever turns on it, each of those a part of its own that the game spins.
//!
//! A vertex is the twelve floats of a Fowlr `MeshVertex`, read by `shaders/model.wgsl`. `uv`
//! is where the vertex lies on its face in the model's own units, for the texture. The colour
//! holds four numbers: its paint, packed into one (seven bits a channel, see `pack`); its
//! height in the model from 0 to 1, which construction rises along, or for light how strong
//! it is there; what the face is (whole part: 0 plain, 1 the owner's colour, 2 glowing,
//! 3 glowing in the owner's colour; fraction: how glossy); and what it is made of (0 paint,
//! 1 metal, 2 concrete, 3 glass, 4 living things; fraction: how shaded by the ground it stands
//! on), or for a glowing face how its light plays
//! (whole part: 0 steady, 1 breathing, 2 blinking, 3 running; fraction: where in the cycle).
//!
//! Models stand on y = 0 and are a few units across; ships fly nose first along +z.

use glam::{Mat3, Mat4, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod buildings;
mod cozy;
mod homes;
mod specials;
mod units;

pub type Mesh = (Vec<[f32; 12]>, Vec<u32>);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skin {
    Solid,
    /// Seen through.
    Glass,
    /// Light, added over what is behind it.
    Glow,
}

pub struct Part {
    pub mesh: Mesh,
    pub skin: Skin,
    /// The part turns about `axis` through `pivot`: `rate` radians a second, or when `swing`
    /// is not zero, back and forth by `swing` radians.
    pub pivot: [f32; 3],
    pub axis: [f32; 3],
    pub rate: f32,
    pub swing: f32,
}

pub type Model = Vec<Part>;

// Plaster, whitewash, pewter and old iron: a colony is a village, not a works.
const HULL: u32 = 0xEFE2C8;
const BONE: u32 = 0xF7EFDF;
const STEEL: u32 = 0xA89C8D;
const IRON: u32 = 0x5E514A;
const OLIVE: u32 = 0x7E8F5C;
const DARK: u32 = 0x2C2523;
const CONCRETE: u32 = 0xA89E8E;
const SLATE: u32 = 0x6F665E;
const GLASS: u32 = 0xA8DDE0;
const NAVY: u32 = 0x2B2A42;
const LEAF: u32 = 0x6FB550;
const MOSS: u32 = 0x3F8C4B;
const GRASS: u32 = 0x7CB45E;
const WOOD: u32 = 0x8C5C3B;
const TIMBER: u32 = 0x6B4631;
const RUST: u32 = 0xB9583B;
const TILE: u32 = 0xCB6240;
const BRICK: u32 = 0xA85742;
const BARN: u32 = 0xB44E3C;
const STRAW: u32 = 0xE6C870;
const CANVAS: u32 = 0xEADFC6;
const COPPER: u32 = 0xC97C4C;
const HAZARD: u32 = 0xF0B03C;
const GOLD: u32 = 0xDBA640;
const SAND: u32 = 0xC8AD84;
const ICE: u32 = 0xD0E4EE;
const TEAL: u32 = 0x4F9C9B;
const CHITIN: u32 = 0x55475F;
const PINK: u32 = 0xFF9CB8;
const BERRY: u32 = 0xE2504C;
const PUMPKIN: u32 = 0xEE8A30;
const WARM: u32 = 0xFFB95A;
const CYAN: u32 = 0x82ECE2;
const ACID: u32 = 0x9BE564;
const VIOLET: u32 = 0xB48CFF;
const LAVA: u32 = 0xFF6A2B;
const RED: u32 = 0xFF4A3A;
const GREEN: u32 = 0x5CFF8A;
const WHITE: u32 = 0xFFFFFF;

/// How a light plays: add where in its cycle (0 to 0.95) it starts.
const STEADY: f32 = 0.0;
const BREATHE: f32 = 1.0;
const BLINK: f32 = 2.0;
const RUN: f32 = 3.0;

#[derive(Default)]
struct Group {
    /// Surfaces, glass and light.
    skins: [Mesh; 3],
    pivot: Vec3,
    axis: Vec3,
    rate: f32,
    swing: f32,
}

struct Kit {
    groups: Vec<Group>,
    /// The group and skin being added to.
    g: usize,
    s: usize,
    m: Mat4,
    normals: Mat3,
    mirrored: bool,
    c: [f32; 4],
    /// uv.x of what follows.
    x: f32,
    /// How far corners of blocks are cut back.
    bevel: f32,
    /// How far flat faces differ in shade from one to the next, for plated hulls.
    vary: f32,
    /// What what follows is made of, for its texture.
    surf: f32,
    /// The axis the face being made is flattened along for its texture.
    flat: usize,
    /// Which way the face being made looks, for laying tiles down its slope.
    lie: Vec3,
}

/// A colour in one float: seven bits a channel of its square root.
fn pack(c: [f32; 4]) -> f32 {
    let q = |v: f32| (v.clamp(0.0, 1.0).sqrt() * 127.0).round();
    q(c[0]) + q(c[1]) * 128.0 + q(c[2]) * 16384.0
}

/// The axis a face with normal `n` is most square to.
fn flat(n: Vec3) -> usize {
    let a = n.abs();
    if a.x > a.y && a.x > a.z { 0 } else if a.y > a.z { 1 } else { 2 }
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

/// Lays what follows along -z instead of +y.
fn backward() -> Mat4 {
    Mat4::from_rotation_x(-FRAC_PI_2)
}

/// The other side of a model that is the same left and right.
fn mirror() -> Mat4 {
    Mat4::from_scale(v(-1.0, 1.0, 1.0))
}

impl Kit {
    fn new() -> Kit {
        Kit { groups: vec![Group::default()], g: 0, s: 0, m: Mat4::IDENTITY, normals: Mat3::IDENTITY, mirrored: false, c: [1.0; 4], x: 0.0, bevel: 0.05, vary: 0.0, surf: 0.0, flat: 1, lie: Vec3::Y }
    }

    fn colour(&mut self, hex: u32, flag: f32, x: f32, skin: usize, surf: f32) {
        let c = linear(hex);
        self.c = [c[0], c[1], c[2], flag];
        self.x = x;
        self.s = skin;
        self.surf = surf;
    }

    /// Matt paint.
    fn paint(&mut self, hex: u32) {
        let surf = match hex {
            CONCRETE | SLATE => 2.0,
            LEAF | MOSS | GRASS => 4.0,
            WOOD | TIMBER => 6.0,
            _ => 0.0,
        };
        self.colour(hex, 1.0, 0.18, 0, surf);
    }

    /// Bare or polished metal.
    fn metal(&mut self, hex: u32) {
        self.colour(hex, 1.0, 0.62, 0, 1.0);
    }

    /// A pane that shines but is not seen through.
    fn gloss(&mut self, hex: u32) {
        self.colour(hex, 1.0, 0.96, 0, 3.0);
    }

    /// Glass that is seen through.
    fn glass(&mut self, hex: u32) {
        self.colour(hex, 1.0, 0.96, 1, 3.0);
    }

    /// The owner's colour, at brightness `k`.
    fn team(&mut self, k: f32) {
        self.c = [k, k, k, 0.75];
        self.x = 0.45;
        self.s = 0;
        self.surf = 0.0;
    }

    /// A face that gives light, playing as `play` says.
    fn glow(&mut self, hex: u32, play: f32) {
        self.colour(hex, 0.5, play + 0.02, 0, 0.0);
    }

    fn team_glow(&mut self, play: f32) {
        self.c = [1.0, 1.0, 1.0, 0.25];
        self.x = play + 0.02;
        self.s = 0;
    }

    /// Places what follows.
    fn at(&mut self, m: Mat4) {
        self.m = m;
        self.normals = Mat3::from_mat4(m).inverse().transpose();
        self.mirrored = m.determinant() < 0.0;
    }

    /// Builds `f` moved by `m` from where things are being placed now.
    fn with(&mut self, m: Mat4, f: impl FnOnce(&mut Kit)) {
        let keep = self.m;
        self.at(keep * m);
        f(self);
        self.at(keep);
    }

    /// Builds `f` on both sides of the model.
    fn both(&mut self, f: impl Fn(&mut Kit)) {
        f(self);
        self.with(mirror(), f);
    }

    /// Builds `f` `n` times round the upright axis.
    fn round(&mut self, n: u32, f: impl Fn(&mut Kit, u32)) {
        for k in 0..n {
            self.with(turn(k, n), |m| f(m, k));
        }
    }

    /// What follows turns about `axis` through `pivot` (see `Part`), until `still`.
    fn turning(&mut self, pivot: Vec3, axis: Vec3, rate: f32, swing: f32) {
        let (pivot, axis) = (self.m.transform_point3(pivot), self.m.transform_vector3(axis).normalize());
        self.groups.push(Group { pivot, axis, rate, swing, ..Group::default() });
        self.g = self.groups.len() - 1;
    }

    fn still(&mut self) {
        self.g = 0;
    }

    fn vert(&mut self, p: Vec3, n: Vec3, k: f32) -> u32 {
        let p = self.m.transform_point3(p);
        let n = (self.normals * n).normalize_or(Vec3::Y);
        let (tu, tv) = match self.flat {
            // Roof tiles run in level courses, as far apart down a shallow slope as a steep one.
            _ if self.surf == 5.0 && self.lie.y.abs() < 0.98 => (if self.lie.x.abs() > self.lie.z.abs() { p.z } else { p.x }, p.y / (1.0 - self.lie.y * self.lie.y).sqrt().max(0.25)),
            0 => (p.z, p.y),
            1 => (p.x, p.z),
            _ => (p.x, p.y),
        };
        // A lit face says how its light plays where another says what it is made of.
        let what = ((1.0 - self.c[3]) * 4.0).round();
        let (code, last) = if what >= 2.0 { (what, self.x) } else { (what + self.x.min(0.99), self.surf + 0.05) };
        let buf = &mut self.groups[self.g].skins[self.s].0;
        buf.push([p.x, p.y, p.z, n.x, n.y, n.z, tu, tv, pack(self.c), k, code, last]);
        buf.len() as u32 - 1
    }

    fn tri(&mut self, a: u32, b: u32, c: u32) {
        let order = if self.mirrored { [a, c, b] } else { [a, b, c] };
        self.groups[self.g].skins[self.s].1.extend_from_slice(&order);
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
        if normal.length_squared() < 1e-14 {
            return;
        }
        let flip = normal.dot(centre - inside) < 0.0;
        let normal = if flip { -normal } else { normal };
        self.lie = (self.normals * normal).normalize_or(Vec3::Y);
        self.flat = flat(self.lie);
        let keep = self.c;
        if self.vary > 0.0 {
            // The same shade on both sides of a mirrored model.
            let p = self.m.transform_point3(centre);
            let shade = 1.0 + self.vary * (((p.x.abs() * 12.9898 + p.y * 78.233 + p.z * 37.719).sin() * 43758.547).fract().abs() - 0.5);
            for c in &mut self.c[..3] {
                *c *= shade;
            }
        }
        let base = self.vert(pts[if flip { n - 1 } else { 0 }], normal, 0.0);
        for k in 1..n {
            self.vert(pts[if flip { n - 1 - k } else { k }], normal, 0.0);
        }
        self.c = keep;
        for k in 1..n as u32 - 1 {
            self.tri(base, base + k, base + k + 1);
        }
    }

    /// A quad with a normal of its own at each corner, for rounded things; `k` is the strength
    /// of light at each corner.
    fn soft(&mut self, p: [Vec3; 4], n: [Vec3; 4], k: [f32; 4]) {
        let lie = (p[1] - p[0]).cross(p[2] - p[0]) + (p[2] - p[0]).cross(p[3] - p[0]);
        let flip = lie.dot(n[0] + n[1] + n[2] + n[3]) < 0.0;
        self.lie = (self.normals * (n[0] + n[1] + n[2] + n[3])).normalize_or(Vec3::Y);
        self.flat = flat(self.lie);
        let i = [0, 1, 2, 3].map(|c| self.vert(p[c], n[c], k[c]));
        for t in [[0, 1, 2], [0, 2, 3]] {
            if (p[t[1]] - p[t[0]]).cross(p[t[2]] - p[t[0]]).length_squared() > 1e-14 {
                if flip { self.tri(i[t[0]], i[t[2]], i[t[1]]) } else { self.tri(i[t[0]], i[t[1]], i[t[2]]) }
            }
        }
    }

    /// A six-sided solid from two rings of four corners, its edges cut back by `bevel`.
    fn hexa(&mut self, a: [Vec3; 4], b: [Vec3; 4]) {
        let inside = (a.iter().sum::<Vec3>() + b.iter().sum::<Vec3>()) / 8.0;
        let e = self.bevel;
        if e <= 0.0 {
            self.face(&a, inside);
            self.face(&b, inside);
            for k in 0..4 {
                let j = (k + 1) % 4;
                self.face(&[a[k], a[j], b[j], b[k]], inside);
            }
            return;
        }
        // A corner drawn back along two of its edges is where it sits on the face between them.
        let pull = |c: Vec3, p: Vec3, q: Vec3| {
            let d = |t: Vec3| {
                let l = (t - c).length();
                if l < 1e-5 { Vec3::ZERO } else { (t - c) * (e / l).min(0.3) }
            };
            c + d(p) + d(q)
        };
        let z = [Vec3::ZERO; 4];
        let (mut bot, mut top, mut sa, mut sa2, mut sb, mut sb2) = (z, z, z, z, z, z);
        for k in 0..4 {
            let (i, j) = ((k + 3) % 4, (k + 1) % 4);
            bot[k] = pull(a[k], a[i], a[j]);
            top[k] = pull(b[k], b[i], b[j]);
            sa[k] = pull(a[k], a[j], b[k]);
            sa2[k] = pull(a[j], a[k], b[j]);
            sb[k] = pull(b[k], b[j], a[k]);
            sb2[k] = pull(b[j], b[k], a[j]);
        }
        self.face(&bot, inside);
        self.face(&top, inside);
        for k in 0..4 {
            let (i, j) = ((k + 3) % 4, (k + 1) % 4);
            self.face(&[sa[k], sa2[k], sb2[k], sb[k]], inside);
            self.face(&[bot[k], bot[j], sa2[k], sa[k]], inside);
            self.face(&[top[k], top[j], sb2[k], sb[k]], inside);
            self.face(&[sa[k], sb[k], sb2[i], sa2[i]], inside);
            self.face(&[bot[k], sa[k], sa2[i]], inside);
            self.face(&[top[k], sb[k], sb2[i]], inside);
        }
    }

    /// A block standing on (x, y, z), its top scaled by (tx, tz).
    fn taper(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, tx: f32, tz: f32) {
        let ring = |y: f32, w: f32, d: f32| [v(x - w, y, z - d), v(x + w, y, z - d), v(x + w, y, z + d), v(x - w, y, z + d)];
        self.hexa(ring(y, w * 0.5, d * 0.5), ring(y + h, w * 0.5 * tx, d * 0.5 * tz));
    }

    fn slab(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) {
        self.taper(x, y, z, w, h, d, 1.0, 1.0);
    }

    /// A small block with sharp corners.
    fn chip(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) {
        let keep = std::mem::replace(&mut self.bevel, 0.0);
        self.slab(x, y, z, w, h, d);
        self.bevel = keep;
    }

    /// A block centred on (x, y) running forward from z, its far end scaled by (tx, ty).
    fn zbox(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, len: f32, tx: f32, ty: f32) {
        let ring = |z: f32, w: f32, h: f32| [v(x - w, y - h, z), v(x + w, y - h, z), v(x + w, y + h, z), v(x - w, y + h, z)];
        self.hexa(ring(z, w * 0.5, h * 0.5), ring(z + len, w * 0.5 * tx, h * 0.5 * ty));
    }

    /// A wing or fin: a flat panel `t` thick whose root runs from `a0` back to `a1` and whose
    /// tip runs from `b0` back to `b1`, a third as thick.
    fn wing(&mut self, a0: Vec3, a1: Vec3, b0: Vec3, b1: Vec3, t: f32) {
        let up = (a1 - a0).cross(b0 - a0).normalize_or(Vec3::Y);
        let (u, w) = (up * t * 0.5, up * t * 0.17);
        self.hexa([a0 - u, a1 - u, b1 - w, b0 - w], [a0 + u, a1 + u, b1 + w, b0 + w]);
    }

    /// An n-sided prism with flat sides standing on (x, y, z), radius `r0` at the foot and
    /// `r1` at the top.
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

    /// A profile of (radius, height) points turned round the upright through (x, y, z), `n`
    /// sides: smooth round the turn, creased where the profile bends. Run the profile
    /// anticlockwise (out along the bottom, up the outside, back along the top) for a solid.
    fn lathe(&mut self, x: f32, y: f32, z: f32, profile: &[(f32, f32)], n: u32) {
        self.turned(x, y, z, profile, n, false, [1.0, 1.0]);
    }

    /// A turned profile with no creases, for domes and bowls.
    fn dome(&mut self, x: f32, y: f32, z: f32, profile: &[(f32, f32)], n: u32) {
        self.turned(x, y, z, profile, n, true, [1.0, 1.0]);
    }

    fn turned(&mut self, x: f32, y: f32, z: f32, profile: &[(f32, f32)], n: u32, smooth: bool, k: [f32; 2]) {
        let out = |a: (f32, f32), b: (f32, f32)| glam::Vec2::new(b.1 - a.1, a.0 - b.0).normalize_or_zero();
        let last = profile.len() - 1;
        for s in 0..last {
            let (p0, p1) = (profile[s], profile[s + 1]);
            let flat = out(p0, p1);
            if flat == glam::Vec2::ZERO {
                continue;
            }
            // The profile's own normal at each end: shared with its neighbours when smooth.
            let (mut n0, mut n1) = (flat, flat);
            if smooth {
                if s > 0 {
                    n0 = (flat + out(profile[s - 1], p0)).normalize_or(flat);
                }
                if s + 1 < last {
                    n1 = (flat + out(p1, profile[s + 2])).normalize_or(flat);
                }
            }
            let (k0, k1) = (k[0] + (k[1] - k[0]) * s as f32 / last as f32, k[0] + (k[1] - k[0]) * (s + 1) as f32 / last as f32);
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
                let at = |p: (f32, f32), a: f32| v(x + p.0 * a.cos(), y + p.1, z + p.0 * a.sin());
                let to = |m: glam::Vec2, a: f32| v(m.x * a.cos(), m.y, m.x * a.sin());
                self.soft([at(p0, a), at(p0, b), at(p1, b), at(p1, a)], [to(n0, a), to(n0, b), to(n1, b), to(n1, a)], [k0, k0, k1, k1]);
            }
        }
    }

    /// A band round the upright through (x, y, z): from radius `r0` to `r1`, `h` tall.
    fn band(&mut self, x: f32, y: f32, z: f32, r0: f32, r1: f32, h: f32, n: u32) {
        self.lathe(x, y, z, &[(r0, 0.0), (r1, 0.0), (r1, h), (r0, h), (r0, 0.0)], n);
    }

    /// An ellipsoid about (x, y, z) with `n` sides; `cut` of it is left off the bottom (0.5
    /// leaves a dome).
    fn ball(&mut self, x: f32, y: f32, z: f32, rx: f32, ry: f32, rz: f32, n: u32, cut: f32) {
        self.orb(v(x, y, z), v(rx, ry, rz), n, cut, 0.0);
    }

    fn orb(&mut self, c: Vec3, r: Vec3, n: u32, cut: f32, k: f32) {
        let lat = (n / 2).max(3);
        let at = |i: u32, j: u32| {
            let theta = PI * (1.0 - cut) * j as f32 / lat as f32;
            let phi = TAU * i as f32 / n as f32;
            let d = v(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin());
            (c + r * d, (d / r).normalize_or(Vec3::Y))
        };
        for j in 0..lat {
            for i in 0..n {
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                self.soft(q.map(|q| q.0), q.map(|q| q.1), [k; 4]);
            }
        }
    }

    /// A ring of round section about the upright through (x, y, z): radius `big`, thickness
    /// `small`, `n` sides round and `k` about.
    fn torus(&mut self, x: f32, y: f32, z: f32, big: f32, small: f32, n: u32, k: u32) {
        let at = |i: u32, j: u32| {
            let (a, b) = (TAU * i as f32 / n as f32, TAU * j as f32 / k as f32);
            let d = v(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
            (v(x + a.cos() * big, y, z + a.sin() * big) + d * small, d)
        };
        for i in 0..n {
            for j in 0..k {
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                self.soft(q.map(|q| q.0), q.map(|q| q.1), [0.0; 4]);
            }
        }
    }

    /// Places what follows standing on `a` and pointing at `b`; returns how far apart they are.
    fn along(&mut self, a: Vec3, b: Vec3) -> (Mat4, f32) {
        let keep = self.m;
        let d = b - a;
        self.at(keep * Mat4::from_translation(a) * Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y))));
        (keep, d.length())
    }

    /// A closed round bar from `a` to `b`, radius `r0` to `r1`.
    fn tube(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, n: u32) {
        let (keep, len) = self.along(a, b);
        self.lathe(0.0, 0.0, 0.0, &[(0.0, 0.0), (r0, 0.0), (r1, len), (0.0, len)], n);
        self.at(keep);
    }

    /// A rounded limb from `a` to `b`, radius `r0` to `r1`.
    fn limb(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32) {
        let (keep, len) = self.along(a, b);
        self.dome(0.0, 0.0, 0.0, &[(0.0, -r0), (r0 * 0.7, -r0 * 0.7), (r0, 0.0), (r1, len), (r1 * 0.7, len + r1 * 0.7), (0.0, len + r1)], 8);
        self.at(keep);
    }

    /// A thin open bar, for struts and wires.
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32) {
        let (keep, len) = self.along(a, b);
        self.lathe(0.0, 0.0, 0.0, &[(r, 0.0), (r, len)], 4);
        self.at(keep);
    }

    /// A pipe through `pts`, radius `r0` tapering to `r1`, with a knuckle at each bend.
    fn pipe(&mut self, pts: &[Vec3], r0: f32, r1: f32) {
        let last = (pts.len() - 1) as f32;
        for (k, w) in pts.windows(2).enumerate() {
            let (a, b) = (r0 + (r1 - r0) * k as f32 / last, r0 + (r1 - r0) * (k + 1) as f32 / last);
            let (keep, len) = self.along(w[0], w[1]);
            self.lathe(0.0, 0.0, 0.0, &[(a, 0.0), (b, len)], 6);
            self.at(keep);
            if k > 0 {
                self.ball(w[0].x, w[0].y, w[0].z, a * 1.25, a * 1.25, a * 1.25, 6, 0.0);
            }
        }
    }

    /// Builds `f` standing on `a` and pointing at `b`; it is told how far apart they are.
    fn span(&mut self, a: Vec3, b: Vec3, f: impl FnOnce(&mut Kit, f32)) {
        let (keep, len) = self.along(a, b);
        f(self, len);
        self.at(keep);
    }

    /// A thin curved bar through `pts`.
    fn arc(&mut self, pts: &[Vec3], r: f32) {
        for w in pts.windows(2) {
            let (keep, len) = self.along(w[0], w[1]);
            self.lathe(0.0, 0.0, 0.0, &[(r, -r * 0.5), (r, len + r * 0.5)], 5);
            self.at(keep);
        }
    }

    /// An upright tank with a domed top and two hoops.
    fn tank(&mut self, x: f32, y: f32, z: f32, r: f32, h: f32) {
        self.lathe(x, y, z, &[(0.0, 0.0), (r, 0.0), (r, h), (r * 0.8, h + r * 0.28), (r * 0.4, h + r * 0.42), (0.0, h + r * 0.45)], 12);
        self.metal(IRON);
        self.band(x, y + h * 0.25, z, r, r * 1.06, h * 0.06, 12);
        self.band(x, y + h * 0.75, z, r, r * 1.06, h * 0.06, 12);
    }

    /// An aerial `h` tall with crossbars and a blinking lamp.
    fn mast(&mut self, x: f32, y: f32, z: f32, h: f32, lamp: u32, phase: f32) {
        self.metal(IRON);
        self.tube(v(x, y, z), v(x, y + h, z), h * 0.03, h * 0.012, 5);
        for (k, w) in [(0.55, 0.16), (0.72, 0.11), (0.86, 0.07)] {
            self.rod(v(x - w * h, y + k * h, z), v(x + w * h, y + k * h, z), h * 0.008);
        }
        self.glow(lamp, BLINK + phase);
        self.lamp(x, y + h * 1.02, z, h * 0.03);
    }

    /// A shaft of light from (x, y, z) along +y, widening from `r0` to `r1` and fading out.
    fn beam(&mut self, x: f32, y: f32, z: f32, r0: f32, r1: f32, len: f32, k: f32) {
        let keep = std::mem::replace(&mut self.s, 2);
        self.turned(x, y, z, &[(r0, 0.0), ((r0 + r1) * 0.5, len * 0.5), (r1, len)], 12, true, [k, 0.0]);
        self.s = keep;
    }

    /// A lattice girder from `a` to `b`, `w0` square at `a` and `w1` at `b`, in `n` bays.
    fn truss(&mut self, a: Vec3, b: Vec3, w0: f32, w1: f32, n: u32) {
        let (keep, len) = self.along(a, b);
        let r = w0.max(w1) * 0.07;
        let corner = |k: u32, s: f32| {
            let w = (w0 + (w1 - w0) * s) * 0.5;
            let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][k as usize % 4];
            v(q.0 * w, s * len, q.1 * w)
        };
        for k in 0..4 {
            self.rod(corner(k, 0.0), corner(k, 1.0), r * 1.4);
            for bay in 0..n {
                let (s0, s1) = (bay as f32 / n as f32, (bay + 1) as f32 / n as f32);
                self.rod(corner(k, s1), corner(k + 1, s1), r);
                self.rod(corner(k + (bay + k) % 2, s0), corner(k + 1 - (bay + k) % 2, s1), r);
            }
        }
        self.at(keep);
    }

    /// A hull along z from cross-sections `[z, half-width, height above, depth below]`, each an
    /// octagon whose corners are cut by `c` (1 leaves a box), plated between in panels about as
    /// long as the hull is wide, each a shade of its own.
    fn loft(&mut self, sections: &[[f32; 4]], c: f32) {
        let ring = |q: &[f32; 4]| {
            let [z, w, u, d] = *q;
            // The side corners sit about the section's own middle, so a canopy or a keel that
            // stops short of the centre line is still convex.
            let (mid, half) = ((u - d) * 0.5, (u + d) * 0.5 * c);
            let (high, low) = (mid + half, mid - half);
            [v(w, high, z), v(w * c, u, z), v(-w * c, u, z), v(-w, high, z), v(-w, low, z), v(-w * c, -d, z), v(w * c, -d, z), v(w, low, z)]
        };
        let mid = |q: &[f32; 4]| v(0.0, (q[2] - q[3]) * 0.5, q[0]);
        let panel = sections.iter().fold(0.0f32, |w, q| w.max(q[1])) * 0.8;
        self.vary = 0.2;
        for pair in sections.windows(2) {
            let n = ((pair[1][0] - pair[0][0]).abs() / panel).round().max(1.0);
            for i in 0..n as u32 {
                let cut = |t: f32| [0, 1, 2, 3].map(|k| pair[0][k] + (pair[1][k] - pair[0][k]) * t);
                let (qa, qb) = (cut(i as f32 / n), cut((i + 1) as f32 / n));
                let (a, b) = (ring(&qa), ring(&qb));
                let inside = (mid(&qa) + mid(&qb)) * 0.5;
                for k in 0..8 {
                    let j = (k + 1) % 8;
                    self.face(&[a[k], a[j], b[j], b[k]], inside);
                }
            }
        }
        self.vary = 0.0;
        let n = sections.len();
        self.face(&ring(&sections[0]), mid(&sections[1]));
        self.face(&ring(&sections[n - 1]), mid(&sections[n - 2]));
    }

    /// Windows on a wall facing +z at depth `z`, centred on (x, y): `cols` by `rows` of them,
    /// each `w` by `h` and set `gx`, `gy` apart. A few are dark.
    fn windows(&mut self, x: f32, y: f32, z: f32, cols: u32, rows: u32, w: f32, h: f32, gx: f32, gy: f32) {
        let (lit, play) = (self.c, self.x);
        for r in 0..rows {
            for c in 0..cols {
                let (cx, cy) = (x + (c as f32 - (cols - 1) as f32 * 0.5) * gx, y + (r as f32 - (rows - 1) as f32 * 0.5) * gy);
                let dark = (c * 7 + r * 13 + cols * 3 + (x * 31.0 + y * 17.0) as u32) % 5 == 0;
                if dark {
                    self.gloss(NAVY);
                } else {
                    (self.c, self.x) = (lit, play);
                }
                self.face(&[v(cx - w * 0.5, cy - h * 0.5, z), v(cx + w * 0.5, cy - h * 0.5, z), v(cx + w * 0.5, cy + h * 0.5, z), v(cx - w * 0.5, cy + h * 0.5, z)], v(cx, cy, z - 1.0));
            }
        }
        (self.c, self.x, self.s) = (lit, play, 0);
    }

    /// A ball of light `r` across at (x, y, z), in the glow colour last set, `k` strong.
    fn halo(&mut self, x: f32, y: f32, z: f32, r: f32, k: f32) {
        let keep = std::mem::replace(&mut self.s, 2);
        self.orb(v(x, y, z), Vec3::splat(r), 10, 0.0, k);
        self.s = keep;
    }

    /// A lamp: a small bright ball with a halo round it.
    fn lamp(&mut self, x: f32, y: f32, z: f32, r: f32) {
        self.ball(x, y, z, r, r, r, 6, 0.0);
        self.halo(x, y, z, r * 4.5, 0.55);
    }

    /// A tongue of light from (x, y, z) running `len` along +y, `r` wide at its root: exhaust,
    /// or a beam. Turn it with `with`.
    fn flame(&mut self, x: f32, y: f32, z: f32, r: f32, len: f32, k: f32) {
        let keep = std::mem::replace(&mut self.s, 2);
        self.turned(x, y, z, &[(r, 0.0), (r * 0.72, len * 0.3), (r * 0.3, len * 0.7), (0.0, len)], 10, true, [k, 0.0]);
        self.turned(x, y, z, &[(r * 0.5, 0.0), (r * 0.2, len * 0.3), (0.0, len * 0.55)], 8, true, [k * 1.4, 0.0]);
        self.s = keep;
    }

    /// An engine at the back of a ship: a nozzle at (x, y, z) pointing back along -z, `r`
    /// across, lit inside, with its exhaust.
    fn engine(&mut self, x: f32, y: f32, z: f32, r: f32, hex: u32) {
        self.with(shift(x, y, z) * backward(), |m| {
            m.metal(IRON);
            m.lathe(0.0, 0.0, 0.0, &[(r * 0.75, -r * 0.9), (r * 0.95, -r * 0.2), (r, r * 0.5), (r * 0.82, r * 0.5), (r * 0.6, 0.0)], 12);
            m.metal(STEEL);
            m.band(0.0, -r * 0.35, 0.0, r * 0.9, r * 1.06, r * 0.16, 12);
            m.glow(hex, STEADY);
            m.lathe(0.0, 0.02, 0.0, &[(r * 0.62, 0.0), (0.0, 0.0)], 12);
            m.flame(0.0, r * 0.3, 0.0, r * 0.8, r * 4.2, 1.0);
            m.halo(0.0, r * 0.4, 0.0, r * 1.9, 0.5);
        });
    }

    /// A gun barrel from `a` to `b` with a sleeve and a muzzle.
    fn barrel(&mut self, a: Vec3, b: Vec3, r: f32) {
        let d = b - a;
        self.metal(DARK);
        self.tube(a, b, r, r * 0.85, 8);
        self.metal(IRON);
        self.tube(a, a + d * 0.35, r * 1.5, r * 1.4, 8);
        self.tube(a + d * 0.86, b + d * 0.02, r * 1.35, r * 1.35, 8);
    }

    /// The finished model. Things that stand on the ground are darkened toward their feet.
    fn done(mut self, grounded: bool) -> Model {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for p in self.groups.iter().flat_map(|g| g.skins[..2].iter()).flat_map(|s| s.0.iter()) {
            (lo, hi) = (lo.min(p[1]), hi.max(p[1]));
        }
        for p in self.groups.iter_mut().flat_map(|g| g.skins[..2].iter_mut()).flat_map(|s| s.0.iter_mut()) {
            p[9] = (p[1] - lo) / (hi - lo).max(1e-6);
            if grounded && p[10] < 2.0 {
                let k = ((p[1] - lo) / 0.5).clamp(0.0, 1.0);
                // Shade near the ground rides in the fraction, which blends across a face.
                p[11] += 0.9 * (1.0 - k * k * (3.0 - 2.0 * k));
            }
        }
        let mut parts = Vec::new();
        for g in self.groups {
            for (mesh, skin) in g.skins.into_iter().zip([Skin::Solid, Skin::Glass, Skin::Glow]) {
                if !mesh.1.is_empty() {
                    parts.push(Part { mesh, skin, pivot: g.pivot.to_array(), axis: g.axis.to_array(), rate: g.rate, swing: g.swing });
                }
            }
        }
        parts
    }
}

/// Building `b` (in `galaxy_sim::B` order) as raised on a world of `kind`.
pub fn building(b: usize, kind: usize) -> Model {
    let mut m = Kit::new();
    buildings::build(&mut m, b, kind);
    m.done(b != 11)
}

/// Unit `u` (in `galaxy_sim::U` order).
pub fn unit(u: usize) -> Model {
    let mut m = Kit::new();
    units::build(&mut m, u);
    m.done(u < 13)
}

/// The ground a building stands on: a round knoll of turf whose top sits at y = 0, walled in
/// stone with a ribbon in its owner's colour, small lamps glowing round it.
pub fn plot() -> Model {
    let mut m = Kit::new();
    m.paint(CONCRETE);
    m.lathe(0.0, 0.0, 0.0, &[(1.4, -0.6), (1.84, -0.16), (1.86, -0.03), (1.76, 0.0)], 32);
    m.paint(GRASS);
    m.lathe(0.0, 0.0, 0.0, &[(1.76, 0.0), (0.0, 0.0)], 32);
    m.team(0.9);
    m.band(0.0, -0.13, 0.0, 1.84, 1.88, 0.06, 32);
    m.round(8, |m, k| {
        m.paint(BONE);
        m.ball(1.8, 0.0, 0.0, 0.07, 0.05, 0.07, 6, 0.0);
        m.team_glow(BREATHE + k as f32 / 8.0 * 0.95);
        m.ball(1.8, 0.07, 0.0, 0.04, 0.04, 0.04, 6, 0.0);
    });
    m.done(false)
}

/// Where smoke or steam rises from building `b` (in `galaxy_sim::B` order), in its own units,
/// and whether it is the sparks of a fire.
pub fn smoke(b: usize) -> &'static [([f32; 3], bool)] {
    match b {
        0 => &[([-0.82, 2.56, -0.7], false)],
        1 => &[([0.42, 2.02, -0.86], false)],
        3 => &[([1.05, 1.5, 1.05], false), ([-1.05, 1.5, -1.05], false)],
        5 => &[([1.32, 1.86, -1.0], false)],
        6 => &[([0.2, 1.92, -0.66], false), ([0.82, 0.42, 0.62], true)],
        _ => &[],
    }
}

/// A drop pod, falling foot first.
pub fn pod() -> Model {
    let mut m = Kit::new();
    m.metal(IRON);
    m.lathe(0.0, 0.0, 0.0, &[(0.0, 0.0), (0.16, 0.0), (0.3, 0.22), (0.3, 0.6), (0.2, 0.86), (0.0, 0.92)], 8);
    m.team(1.0);
    m.band(0.0, 0.36, 0.0, 0.28, 0.32, 0.14, 8);
    m.paint(HAZARD);
    m.band(0.0, 0.6, 0.0, 0.26, 0.31, 0.04, 8);
    m.round(4, |m, _| {
        m.metal(STEEL);
        m.wing(v(0.28, 0.6, 0.0), v(0.28, 0.25, 0.0), v(0.5, 0.95, 0.0), v(0.46, 0.7, 0.0), 0.04);
        m.glow(WARM, STEADY);
        m.chip(0.2, -0.02, 0.0, 0.08, 0.03, 0.08);
    });
    m.glow(WARM, STEADY);
    m.with(Mat4::from_rotation_x(PI), |m| {
        m.flame(0.0, 0.0, 0.0, 0.2, 1.1, 1.0);
    });
    m.halo(0.0, -0.1, 0.0, 0.5, 0.6);
    m.done(false)
}

/// Salvage: a scorched capsule lying in the dent it made, its core alight.
pub fn cache() -> Model {
    let mut m = Kit::new();
    m.paint(DARK);
    m.torus(0.0, -0.02, 0.0, 0.66, 0.11, 14, 6);
    m.with(Mat4::from_rotation_z(0.42), |m| {
        m.metal(IRON);
        m.lathe(0.0, -0.12, 0.0, &[(0.0, 0.0), (0.26, 0.04), (0.4, 0.3), (0.4, 0.62), (0.3, 0.7), (0.0, 0.7)], 8);
        m.paint(HAZARD);
        m.band(0.0, 0.2, 0.0, 0.4, 0.44, 0.1, 8);
        m.metal(GOLD);
        m.band(0.0, 0.5, 0.0, 0.3, 0.43, 0.07, 8);
        m.glow(WARM, BREATHE);
        m.ball(0.0, 0.58, 0.0, 0.26, 0.2, 0.26, 10, 0.0);
        m.halo(0.0, 0.7, 0.0, 1.0, 0.8);
    });
    m.done(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_is_a_sound_mesh() {
        let mut all: Vec<Model> = (0..17).map(|b| building(b, 0)).collect();
        all.extend((0..9).map(|k| building(16, k)));
        all.extend((0..25).map(unit));
        all.push(plot());
        for (which, model) in all.iter().enumerate() {
            assert!(model.len() <= 8 && model[0].skin == Skin::Solid);
            for part in model {
                let (v, i) = &part.mesh;
                assert!(v.len() >= 3 && !i.is_empty() && i.len() % 3 == 0);
                assert!(i.iter().all(|&k| (k as usize) < v.len()));
                // Every face is wound to be seen from the side its normals point to.
                let at = |k: u32, o: usize| Vec3::from_slice(&v[k as usize][o..o + 3]);
                let wrong = i.chunks(3).filter(|t| (at(t[1], 0) - at(t[0], 0)).cross(at(t[2], 0) - at(t[0], 0)).dot(at(t[0], 3) + at(t[1], 3) + at(t[2], 3)) < -1e-5).count();
                assert!(part.skin == Skin::Glow || wrong == 0, "model {which}: {wrong} of {} faces inside out", i.len() / 3);
                for p in v {
                    assert!(p.iter().all(|f| f.is_finite()));
                    let n = (p[3] * p[3] + p[4] * p[4] + p[5] * p[5]).sqrt();
                    assert!((n - 1.0).abs() < 1e-3);
                }
            }
        }
    }
}
