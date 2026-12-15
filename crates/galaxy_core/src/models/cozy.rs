//! Homely things every building borrows: tiled roofs, chimneys, lit windows and doors, trees,
//! fences, lanterns, bunting and whatever is left standing about a yard.

use super::*;

const BLOOMS: [u32; 5] = [PINK, BONE, HAZARD, BERRY, 0xB79CFF];

impl Kit {
    /// Stone, laid in courses.
    pub(super) fn stone(&mut self, hex: u32) {
        self.colour(hex, 1.0, 0.1, 0, 2.0);
    }

    /// Leaves and turf.
    pub(super) fn leaf(&mut self, hex: u32) {
        self.colour(hex, 1.0, 0.1, 0, 4.0);
    }

    /// Roof tiles, laid in courses down the slope.
    pub(super) fn tiles(&mut self, hex: u32) {
        self.colour(hex, 1.0, 0.3, 0, 5.0);
    }

    /// Roof tiles in the owner's colour.
    pub(super) fn team_tiles(&mut self) {
        self.team(1.0);
        self.surf = 5.0;
    }

    /// Boards.
    pub(super) fn planks(&mut self, hex: u32) {
        self.colour(hex, 1.0, 0.14, 0, 6.0);
    }

    pub(super) fn bricks(&mut self, hex: u32) {
        self.colour(hex, 1.0, 0.1, 0, 7.0);
    }

    pub(super) fn thatch(&mut self, hex: u32) {
        self.colour(hex, 1.0, 0.06, 0, 8.0);
    }

    /// A flat polygon seen from both sides.
    pub(super) fn leafed(&mut self, pts: &[Vec3]) {
        let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or(Vec3::Y);
        self.face(pts, pts[0] - n);
        self.face(pts, pts[0] + n);
    }

    /// A pitched roof on a block `w` by `d` whose top is at `y`: its ridge runs along z, `h`
    /// up, and it overhangs by `o`. The gable ends are filled in the colour set; `lay` says
    /// what the roof itself is made of.
    pub(super) fn roof(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32, h: f32, o: f32, lay: impl FnOnce(&mut Kit)) {
        let (half, deep) = (w * 0.5, d * 0.5);
        for s in [-1.0, 1.0] {
            self.face(&[v(x - half, y, z + s * deep), v(x + half, y, z + s * deep), v(x, y + h, z + s * deep)], v(x, y, z));
        }
        lay(self);
        let (k, t) = (h / half, 0.07);
        let (z0, z1) = (z - deep - o, z + deep + o);
        let keep = std::mem::replace(&mut self.bevel, 0.012);
        for s in [-1.0f32, 1.0] {
            let n = v(s * h, half, 0.0).normalize() * t;
            let (ridge, eave) = (v(x, y + h, 0.0), v(x + s * (half + o), y - o * k, 0.0));
            let a = [ridge + v(0.0, 0.0, z0), eave + v(0.0, 0.0, z0), eave + v(0.0, 0.0, z1), ridge + v(0.0, 0.0, z1)];
            self.hexa(a, a.map(|p| p + n));
        }
        self.bevel = keep;
        self.tube(v(x, y + h + t * 0.75, z0 - 0.02), v(x, y + h + t * 0.75, z1 + 0.02), t * 0.8, t * 0.8, 6);
    }

    /// A round pointed roof whose eaves are `r` out at height `y`, `h` to its tip, with a
    /// gilt ball on top.
    pub(super) fn spire(&mut self, x: f32, y: f32, z: f32, r: f32, h: f32) {
        self.lathe(x, y, z, &[(r * 0.6, 0.02), (r, -0.07 * r), (r, 0.0), (r * 0.5, h * 0.5), (r * 0.15, h * 0.9), (0.0, h)], 16);
        self.metal(GOLD);
        self.ball(x, y + h + r * 0.06, z, r * 0.11, r * 0.11, r * 0.11, 6, 0.0);
    }

    /// A brick chimney `h` tall with a pot on it. The game draws its smoke (`models::smoke`).
    pub(super) fn chimney(&mut self, x: f32, y: f32, z: f32, h: f32) {
        self.bricks(BRICK);
        self.slab(x, y, z, 0.24, h, 0.24);
        self.stone(CONCRETE);
        self.slab(x, y + h, z, 0.3, 0.06, 0.3);
        self.metal(DARK);
        self.lathe(x, y + h + 0.06, z, &[(0.08, 0.0), (0.065, 0.12), (0.045, 0.12), (0.045, 0.0)], 8);
        self.glow(LAVA, BREATHE + 0.4);
        self.lathe(x, y + h + 0.1, z, &[(0.045, 0.0), (0.0, 0.0)], 8);
    }

    /// A lit window on a wall facing +z at depth `z`, `w` by `h` about (x, y): framed in
    /// timber, with a sill, and a box of flowers under it when `flowers` is set.
    pub(super) fn window(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, flowers: bool) {
        let (hw, hh) = (w * 0.5, h * 0.5);
        self.glow(WARM, BREATHE + (x * 3.1 + y * 1.7 + z).abs().fract() * 0.9);
        self.face(&[v(x - hw, y - hh, z + 0.012), v(x + hw, y - hh, z + 0.012), v(x + hw, y + hh, z + 0.012), v(x - hw, y + hh, z + 0.012)], v(x, y, z - 1.0));
        self.planks(TIMBER);
        self.chip(x, y - hh - 0.03, z + 0.02, w + 0.1, 0.03, 0.07);
        self.chip(x, y + hh, z + 0.012, w + 0.07, 0.03, 0.045);
        for s in [-1.0, 1.0] {
            self.chip(x + s * (hw + 0.012), y - hh, z + 0.012, 0.028, h, 0.04);
        }
        self.chip(x, y - hh, z + 0.014, 0.016, h, 0.014);
        self.chip(x, y - 0.008, z + 0.014, w, 0.016, 0.014);
        if flowers {
            self.planks(WOOD);
            self.chip(x, y - hh - 0.1, z + 0.06, w + 0.04, 0.07, 0.08);
            self.leaf(LEAF);
            self.ball(x, y - hh - 0.03, z + 0.06, hw, 0.035, 0.04, 6, 0.0);
            for k in 0..3 {
                self.paint(BLOOMS[(k + (x * 7.0).abs() as usize) % 5]);
                self.ball(x + (k as f32 - 1.0) * hw * 0.62, y - hh + 0.005, z + 0.065, 0.034, 0.034, 0.034, 5, 0.0);
            }
        }
    }

    /// A door on a wall facing +z at depth `z`, standing on `y`: boards under a round head,
    /// a stone step, a brass knob and a lamp over it.
    pub(super) fn door(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32) {
        self.stone(CONCRETE);
        self.slab(x, y, z + 0.1, w + 0.2, 0.05, 0.24);
        self.chip(x, y, z, w + 0.1, h + 0.03, 0.05);
        self.ball(x, y + h, z, w * 0.5 + 0.05, w * 0.5 + 0.05, 0.025, 10, 0.0);
        self.planks(WOOD);
        self.chip(x, y + 0.05, z + 0.012, w, h - 0.05, 0.04);
        self.ball(x, y + h, z + 0.012, w * 0.5, w * 0.5, 0.02, 10, 0.0);
        self.metal(GOLD);
        self.ball(x + w * 0.3, y + h * 0.5, z + 0.04, 0.022, 0.022, 0.022, 5, 0.0);
        self.glow(WARM, BREATHE + 0.2);
        self.ball(x, y + h * 0.82, z + 0.03, w * 0.16, w * 0.16, 0.012, 8, 0.0);
        self.ball(x, y + h + w * 0.5 + 0.14, z + 0.07, 0.04, 0.05, 0.04, 6, 0.0);
        self.halo(x, y + h + w * 0.5 + 0.12, z + 0.1, 0.34, 0.45);
    }

    /// A round tree `s` tall or so, its crown in `hex`.
    pub(super) fn tree(&mut self, x: f32, y: f32, z: f32, s: f32, hex: u32) {
        self.planks(TIMBER);
        self.tube(v(x, y, z), v(x, y + 0.55 * s, z), 0.07 * s, 0.045 * s, 6);
        self.leaf(hex);
        self.ball(x, y + 0.78 * s, z, 0.36 * s, 0.32 * s, 0.36 * s, 8, 0.0);
        self.ball(x + 0.22 * s, y + 0.58 * s, z + 0.1 * s, 0.23 * s, 0.2 * s, 0.23 * s, 7, 0.0);
        self.ball(x - 0.18 * s, y + 0.63 * s, z - 0.15 * s, 0.25 * s, 0.21 * s, 0.25 * s, 7, 0.0);
    }

    /// A pine: three skirts on a short trunk.
    pub(super) fn pine(&mut self, x: f32, y: f32, z: f32, s: f32) {
        self.planks(TIMBER);
        self.tube(v(x, y, z), v(x, y + 0.3 * s, z), 0.05 * s, 0.04 * s, 6);
        self.leaf(MOSS);
        for (k, (r, h)) in [(0.3, 0.42), (0.23, 0.38), (0.15, 0.34)].into_iter().enumerate() {
            self.lathe(x, y + (0.2 + 0.25 * k as f32) * s, z, &[(0.0, 0.0), (r * s, 0.0), (0.0, h * s)], 8);
        }
    }

    /// A bush, in flower if `bloom` is set.
    pub(super) fn bush(&mut self, x: f32, y: f32, z: f32, r: f32, bloom: bool) {
        self.leaf(LEAF);
        self.ball(x, y + r * 0.45, z, r, r * 0.72, r, 7, 0.0);
        self.leaf(MOSS);
        self.ball(x + r * 0.7, y + r * 0.3, z + r * 0.3, r * 0.6, r * 0.5, r * 0.6, 6, 0.0);
        if bloom {
            for k in 0..4 {
                let a = k as f32 * 1.9 + x * 5.0;
                self.paint(BLOOMS[(k + (z * 9.0).abs() as usize) % 5]);
                self.ball(x + a.cos() * r * 0.6, y + r * (0.7 + 0.2 * (k % 2) as f32), z + a.sin() * r * 0.6, 0.04, 0.04, 0.04, 5, 0.0);
            }
        }
    }

    /// A handful of flowers in the grass about (x, y, z).
    pub(super) fn flowers(&mut self, x: f32, y: f32, z: f32, n: u32) {
        for k in 0..n {
            let a = k as f32 * 2.4 + x * 3.0 + z;
            let r = 0.05 + 0.05 * (k % 3) as f32;
            self.paint(BLOOMS[(k as usize + (x * 5.0 + z * 3.0).abs() as usize) % 5]);
            self.ball(x + a.cos() * r, y + 0.04, z + a.sin() * r, 0.035, 0.035, 0.035, 5, 0.0);
        }
    }

    /// A lantern on a wooden post `h` tall.
    pub(super) fn lantern(&mut self, x: f32, y: f32, z: f32, h: f32, phase: f32) {
        self.planks(TIMBER);
        self.tube(v(x, y, z), v(x, y + h, z), 0.035, 0.025, 5);
        self.metal(DARK);
        self.chip(x, y + h, z, 0.11, 0.02, 0.11);
        self.glow(WARM, BREATHE + phase);
        self.chip(x, y + h + 0.02, z, 0.08, 0.1, 0.08);
        self.halo(x, y + h + 0.07, z, 0.46, 0.5);
        self.metal(DARK);
        let keep = std::mem::replace(&mut self.bevel, 0.0);
        self.taper(x, y + h + 0.12, z, 0.14, 0.06, 0.14, 0.15, 0.15);
        self.bevel = keep;
    }

    /// A white picket fence from `a` to `b`.
    pub(super) fn fence(&mut self, a: Vec3, b: Vec3) {
        let n = ((b - a).length() / 0.2).round().max(1.0);
        self.planks(BONE);
        for k in 0..=n as u32 {
            let p = a.lerp(b, k as f32 / n);
            self.chip(p.x, p.y, p.z, 0.04, 0.2, 0.04);
        }
        for h in [0.07, 0.15] {
            self.rod(a + Vec3::Y * h, b + Vec3::Y * h, 0.013);
        }
    }

    /// A line sagging from `a` to `b`, hung with `n` pennants, every other one in the owner's
    /// colour, and a small light between each pair.
    pub(super) fn bunting(&mut self, a: Vec3, b: Vec3, n: u32) {
        let sag = (b - a).length() * 0.13;
        let at = |t: f32| a.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
        let along = (b - a).normalize_or(Vec3::X) * 0.055;
        self.metal(DARK);
        for k in 0..n {
            self.rod(at(k as f32 / n as f32), at((k + 1) as f32 / n as f32), 0.006);
        }
        for k in 0..n {
            let p = at((k as f32 + 0.5) / n as f32);
            if k % 2 == 0 { self.team(1.0) } else { self.paint(BONE) }
            self.leafed(&[p - along, p + along, p - Vec3::Y * 0.14]);
            if k > 0 {
                let p = at(k as f32 / n as f32);
                self.glow(WARM, RUN + k as f32 / n as f32 * 0.95);
                self.ball(p.x, p.y - 0.02, p.z, 0.022, 0.022, 0.022, 5, 0.0);
            }
        }
    }

    /// A barrel `s` tall.
    pub(super) fn cask(&mut self, x: f32, y: f32, z: f32, s: f32) {
        self.planks(WOOD);
        self.lathe(x, y, z, &[(0.0, 0.0), (0.3 * s, 0.0), (0.38 * s, 0.5 * s), (0.3 * s, s), (0.0, s)], 10);
        self.metal(DARK);
        self.band(x, y + 0.2 * s, z, 0.33 * s, 0.36 * s, 0.06 * s, 10);
        self.band(x, y + 0.74 * s, z, 0.33 * s, 0.36 * s, 0.06 * s, 10);
    }

    /// A crate `s` across: boards, or the owner's colour when `hex` is none.
    pub(super) fn chest(&mut self, x: f32, y: f32, z: f32, s: f32, hex: Option<u32>) {
        match hex {
            Some(hex) => self.planks(hex),
            None => self.team(0.95),
        }
        self.slab(x, y, z, s, s, s);
        self.planks(TIMBER);
        self.chip(x, y + s * 0.42, z, s * 1.05, s * 0.14, s * 1.05);
    }

    /// A sack of something, slumped.
    pub(super) fn sack(&mut self, x: f32, y: f32, z: f32, s: f32) {
        self.paint(CANVAS);
        self.ball(x, y + s * 0.42, z, s * 0.5, s * 0.55, s * 0.42, 7, 0.0);
        self.paint(WOOD);
        self.ball(x, y + s * 0.95, z, s * 0.14, s * 0.1, s * 0.14, 5, 0.0);
    }

    /// A bale of hay lying along x.
    pub(super) fn bale(&mut self, x: f32, y: f32, z: f32, s: f32) {
        self.thatch(STRAW);
        self.slab(x, y, z, s * 1.5, s * 0.8, s);
        self.planks(TIMBER);
        for k in [-0.4, 0.4] {
            self.chip(x + k * s, y, z, s * 0.06, s * 0.82, s * 1.03);
        }
    }

    /// A tent pitched along z, its mouth dark, in canvas or the owner's colour.
    pub(super) fn tent(&mut self, x: f32, y: f32, z: f32, s: f32, own: bool) {
        self.paint(DARK);
        self.roof(x, y, z, 0.8 * s, s, 0.62 * s, 0.0, |m| if own { m.team(1.0) } else { m.paint(CANVAS) });
        self.planks(TIMBER);
        self.tube(v(x, y, z + s * 0.5 + 0.02), v(x, y + 0.76 * s, z + s * 0.5 + 0.02), 0.02, 0.02, 4);
    }
}
