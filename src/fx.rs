//! Sparks, smoke, blasts, shock rings, beams, and the gentler things: twinkles, petals,
//! hearts, fireflies and fireworks. Each lives at a colony, in that colony's own units (the
//! pad is ten across), so it moves with its world; `base` draws the ones at the colony in
//! view. Everything is light added over the scene.

use crate::cam::View;
use crate::{gfx, SCENE};
use fowlr::glam::Mat4;
use fowlr::prelude::*;
use fowlr::{MeshBlend, View3};
use galaxy_core::billboard;
use galaxy_core::lines;
use galaxy_sim::Pid;
use std::f32::consts::{PI, TAU};

pub const DOT: f32 = 0.0;
pub const RING: f32 = 1.0;
pub const SPARK: f32 = 2.0;
/// A four-pointed glint.
pub const STAR: f32 = 3.0;
pub const PETAL: f32 = 4.0;
pub const HEART: f32 = 5.0;

/// Pastels for confetti and fireworks.
const PARTY: [[f32; 3]; 6] = [[2.6, 0.9, 1.3], [2.6, 1.9, 0.6], [0.8, 2.3, 1.2], [0.7, 1.7, 2.8], [2.0, 1.1, 2.6], [2.6, 2.4, 1.8]];

pub struct Particle {
    pub at: Pid,
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: f32,
    pub life: f32,
    /// Radius in colony units, and how many times over it grows in its life.
    pub size: f32,
    pub grow: f32,
    pub color: [f32; 3],
    pub shape: f32,
    pub gravity: f32,
    pub drag: f32,
    /// How it is turned, and how fast it turns, radians a second.
    pub spin: f32,
    pub turn: f32,
    /// How far it wanders from side to side as it goes.
    pub sway: f32,
    /// It swells out of nothing as well as fading away.
    pub soft: bool,
}

pub struct Beam {
    pub at: Pid,
    pub a: Vec3,
    pub b: Vec3,
    pub age: f32,
    pub life: f32,
    pub color: [f32; 3],
    pub width: f32,
}

#[derive(Component, Default)]
pub struct Fx {
    #[fowlr(skip)]
    pub particles: Vec<Particle>,
    #[fowlr(skip)]
    pub beams: Vec<Beam>,
    pub seed: u32,
    /// Fireworks still to go off: seconds left, where, and how big.
    #[fowlr(skip)]
    later: Vec<(f32, Pid, Vec3, f32)>,
    #[fowlr(skip)]
    verts: Vec<[f32; 12]>,
}

impl Fx {
    /// A number from 0 to 1.
    pub fn rand(&mut self) -> f32 {
        self.seed = galaxy_core::noise::pcg(self.seed.wrapping_add(0x9E37_79B9));
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    /// A direction, any direction.
    pub fn spray(&mut self) -> Vec3 {
        loop {
            let v = vec3(self.rand() * 2.0 - 1.0, self.rand() * 2.0 - 1.0, self.rand() * 2.0 - 1.0);
            if v.length_squared() < 1.0 && v.length_squared() > 0.01 {
                return v.normalize();
            }
        }
    }

    /// One more particle, still and plain until whoever asked for it says otherwise.
    fn add(&mut self, at: Pid, pos: Vec3, vel: Vec3, color: [f32; 3], shape: f32, size: f32, life: f32) -> &mut Particle {
        let spin = self.rand() * TAU;
        self.particles.push(Particle { at, pos, vel, age: 0.0, life, size, grow: 0.0, color, shape, gravity: 0.0, drag: 0.0, spin, turn: 0.0, sway: 0.0, soft: false });
        self.particles.last_mut().unwrap()
    }

    pub fn sparks(&mut self, at: Pid, pos: Vec3, color: [f32; 3], count: u32, speed: f32) {
        for _ in 0..count {
            let vel = (self.spray() + Vec3::Y * 0.6) * speed * (0.4 + self.rand());
            let life = 0.35 + self.rand() * 0.6;
            let p = self.add(at, pos, vel, color, SPARK, 0.07, life);
            (p.gravity, p.drag) = (4.0, 1.2);
        }
    }

    /// A soft glow that swells and fades: a flash, a puff of dust, exhaust.
    pub fn puff(&mut self, at: Pid, pos: Vec3, vel: Vec3, color: [f32; 3], size: f32, life: f32) {
        let p = self.add(at, pos, vel, color, DOT, size, life);
        (p.grow, p.drag) = (1.6, 1.5);
    }

    pub fn ring(&mut self, at: Pid, pos: Vec3, color: [f32; 3], size: f32, life: f32) {
        self.add(at, pos, Vec3::ZERO, color, RING, size, life).grow = 5.0;
    }

    /// Smoke from a chimney, or steam: it rises along `up`, spreads and thins.
    pub fn smoke(&mut self, at: Pid, pos: Vec3, up: Vec3, size: f32) {
        let (drift, life, k) = (self.spray() * 0.12, 2.2 + self.rand() * 1.4, 0.75 + 0.5 * self.rand());
        let p = self.add(at, pos, (up + drift) * 0.55, [0.36 * k, 0.33 * k, 0.31 * k], DOT, size, life);
        (p.grow, p.drag, p.sway, p.soft) = (2.6, 0.25, 0.1, true);
    }

    /// An ember off a fire, wandering up.
    pub fn ember(&mut self, at: Pid, pos: Vec3, up: Vec3) {
        let (drift, life) = (self.spray() * 0.25, 0.8 + self.rand() * 0.9);
        let p = self.add(at, pos, (up + drift) * 0.9, [3.0, 1.3, 0.3], DOT, 0.035, life);
        (p.drag, p.sway) = (0.6, 0.35);
    }

    /// A glint that turns as it comes and goes.
    pub fn twinkle(&mut self, at: Pid, pos: Vec3, vel: Vec3, color: [f32; 3], size: f32, life: f32) {
        let turn = self.rand() * 3.0 - 1.5;
        let p = self.add(at, pos, vel, color, STAR, size, life);
        (p.turn, p.soft, p.drag) = (turn, true, 1.0);
    }

    /// A firefly, a mote, a flake: something small adrift for a few seconds. `fall` is how
    /// fast it sinks.
    pub fn mote(&mut self, at: Pid, pos: Vec3, vel: Vec3, color: [f32; 3], size: f32, fall: f32, shape: f32) {
        let (life, turn) = (3.0 + self.rand() * 3.0, self.rand() * 4.0 - 2.0);
        let p = self.add(at, pos, vel, color, shape, size, life);
        (p.gravity, p.drag, p.sway, p.soft, p.turn) = (fall, if fall > 0.0 { 2.5 } else { 0.3 }, 0.5, true, turn);
    }

    /// Hearts floating up from somewhere something good has happened.
    pub fn hearts(&mut self, at: Pid, pos: Vec3, up: Vec3, count: u32) {
        for k in 0..count {
            let (out, rise, life) = (self.spray() * 0.5, 0.9 + self.rand() * 0.6, 1.3 + self.rand() * 0.7);
            let p = self.add(at, pos + out * 0.6, up * rise + out * 0.3, [2.8, 0.7, 1.1], HEART, 0.16, life);
            (p.sway, p.soft, p.spin, p.drag, p.age) = (0.5, true, 0.0, 0.5, -(k as f32) * 0.12);
        }
    }

    /// A shower of bright paper, thrown up along `up` and fluttering down.
    pub fn confetti(&mut self, at: Pid, pos: Vec3, up: Vec3, count: u32) {
        for _ in 0..count {
            let vel = (self.spray() * 1.2 + up * 2.2) * (1.0 + self.rand());
            let (color, life, turn) = (PARTY[(self.rand() * 6.0) as usize % 6], 1.5 + self.rand() * 1.2, 6.0 + self.rand() * 10.0);
            let p = self.add(at, pos, vel, color, PETAL, 0.09, life);
            (p.gravity, p.drag, p.sway, p.turn) = (2.2, 1.6, 0.8, turn);
        }
    }

    /// A firework going off at `pos`: a flash, a ball of stars that droop, and glints left
    /// hanging where it was.
    pub fn firework(&mut self, at: Pid, pos: Vec3, color: [f32; 3], scale: f32) {
        self.puff(at, pos, Vec3::ZERO, [color[0] + 1.5, color[1] + 1.5, color[2] + 1.5], scale * 0.5, 0.25);
        self.ring(at, pos, color, scale * 0.12, 0.5);
        for _ in 0..34 {
            let (dir, speed, life) = (self.spray(), 2.2 + self.rand() * 0.8, 0.8 + self.rand() * 0.6);
            let p = self.add(at, pos, dir * speed * scale, color, SPARK, 0.075 * scale, life);
            (p.gravity, p.drag) = (1.2, 2.2);
        }
        for _ in 0..10 {
            let (out, life) = (self.spray() * (0.5 + self.rand()) * scale, 0.7 + self.rand() * 0.9);
            let p = self.add(at, pos + out, Vec3::ZERO, [color[0] + 0.8, color[1] + 0.8, color[2] + 0.8], STAR, 0.16 * scale, life);
            (p.soft, p.turn, p.gravity, p.age) = (true, 2.0, 0.3, -0.25);
        }
    }

    /// `count` fireworks over `pos`, one after another.
    pub fn fireworks(&mut self, at: Pid, pos: Vec3, up: Vec3, count: u32) {
        for k in 0..count {
            let out = self.spray() * 1.8 + up * (1.2 + 1.6 * self.rand());
            let (wait, scale) = (k as f32 * 0.2 + self.rand() * 0.1, 0.8 + 0.5 * self.rand());
            self.later.push((wait, at, pos + out, scale));
        }
    }

    /// A firework in a colour of its own choosing.
    pub fn party(&mut self, at: Pid, pos: Vec3, scale: f32) {
        let color = PARTY[(self.rand() * 6.0) as usize % 6];
        self.firework(at, pos, color, scale);
    }

    /// An explosion `scale` units across.
    pub fn blast(&mut self, at: Pid, pos: Vec3, color: [f32; 3], scale: f32) {
        let hot = [3.0, 2.2, 1.2];
        self.puff(at, pos, Vec3::ZERO, hot, scale * 0.8, 0.22);
        self.puff(at, pos, Vec3::Y * scale * 0.6, [color[0] * 1.5 + 0.6, color[1] * 1.5 + 0.3, color[2] * 1.5 + 0.1], scale * 0.5, 0.6);
        self.ring(at, pos, [color[0] + 0.5, color[1] + 0.5, color[2] + 0.5], scale * 0.3, 0.45);
        self.sparks(at, pos, [2.5, 1.6, 0.7], (10.0 * scale).clamp(6.0, 40.0) as u32, 4.0 * scale.sqrt());
    }

    pub fn beam(&mut self, at: Pid, a: Vec3, b: Vec3, color: [f32; 3], width: f32, life: f32) {
        self.beams.push(Beam { at, a, b, age: 0.0, life, color, width });
    }
}

pub fn update(ctx: &mut Ctx) {
    let dt = ctx.dt.min(0.05);
    let mut fx = ctx.world.res_mut::<Fx>();
    for f in &mut fx.later {
        f.0 -= dt;
    }
    let due: Vec<_> = fx.later.iter().filter(|f| f.0 <= 0.0).copied().collect();
    fx.later.retain(|f| f.0 > 0.0);
    for (_, at, pos, scale) in due {
        fx.party(at, pos, scale);
    }
    for p in &mut fx.particles {
        p.age += dt;
        // One that is not out yet waits where it is.
        if p.age < 0.0 {
            continue;
        }
        // Down is toward the middle of the world, wherever on it this is.
        p.vel -= (p.pos + Vec3::Y * crate::base::GLOBE).normalize() * (p.gravity * dt);
        p.vel *= (-p.drag * dt).exp();
        p.pos += p.vel * dt;
        if p.sway > 0.0 {
            p.pos += vec3((p.spin * 13.0).cos(), 0.0, (p.spin * 13.0).sin()) * ((p.age * 2.6 + p.spin * 7.0).sin() * p.sway * dt);
        }
        // Sparks bounce off the pad.
        if p.shape == SPARK && p.pos.y < 0.02 && p.vel.y < 0.0 && p.pos.length() < 10.0 {
            p.vel.y *= -0.35;
        }
    }
    fx.particles.retain(|p| p.age < p.life);
    for b in &mut fx.beams {
        b.age += dt;
    }
    fx.beams.retain(|b| b.age < b.life);
    let extra = fx.particles.len().saturating_sub(4000);
    fx.particles.drain(..extra);
}

/// Draws what is happening at colony `at`. `to_eye` takes its units to metres from the eye,
/// `vp` those to clip space; a unit is `unit_m` metres.
pub fn draw(ctx: &mut Ctx, view: &View, at: Pid, to_eye: &Mat4, vp: &Mat4, unit_m: f32) {
    let mut fx = ctx.world.res_mut::<Fx>();
    let mut verts = std::mem::take(&mut fx.verts);
    verts.clear();
    let (hx, hy) = (2.0 / view.px.x, 2.0 / view.px.y);
    let k = unit_m * view.px_per_rad();
    for p in fx.particles.iter().filter(|p| p.at == at && p.age >= 0.0) {
        let e = to_eye.transform_point3(p.pos);
        let clip = *vp * e.extend(1.0);
        if clip.w <= 1e-6 {
            continue;
        }
        let f = p.age / p.life;
        let radius = (p.size * (1.0 + p.grow * f) * k / e.length()).max(1.0);
        let fade = if p.soft { (f * PI).sin().max(0.0).powf(0.7) } else { (1.0 - f).powf(1.5) };
        let turned = p.spin + p.turn * p.age;
        let (cx, cy, cz) = (clip.x / clip.w, clip.y / clip.w, (clip.z / clip.w).clamp(0.0, 1.0));
        let (rx, ry) = (radius * hx, radius * hy);
        for (ox, oy, u, v) in [(-1.0, -1.0, 0.0, 1.0), (1.0, -1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 0.0), (-1.0, 1.0, 0.0, 0.0)] {
            verts.push([cx + ox * rx, cy + oy * ry, cz, p.shape, turned, 1.0, u, v, p.color[0] * fade, p.color[1] * fade, p.color[2] * fade, 1.0]);
        }
    }
    let mut lines_v = Vec::new();
    let mut lines_i = Vec::new();
    let m = vp.to_cols_array();
    for b in fx.beams.iter().filter(|b| b.at == at) {
        let fade = 1.0 - b.age / b.life;
        let pts = [to_eye.transform_point3(b.a).to_array(), to_eye.transform_point3(b.b).to_array()];
        let c = [b.color[0] * fade * 2.5, b.color[1] * fade * 2.5, b.color[2] * fade * 2.5, 1.0];
        lines::ribbon(&pts, c, |_| 1.0, &m, [view.px.x, view.px.y], b.width, &mut lines_v, &mut lines_i);
    }
    drop(fx);
    if verts.is_empty() && lines_i.is_empty() {
        ctx.world.res_mut::<Fx>().verts = verts;
        return;
    }
    let mut v = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    v.keep_depth = true;
    if !verts.is_empty() {
        let mesh = ctx.host.make_mesh("ig/fx", gfx::as_vertices(&verts), &billboard::indices(verts.len() / 4));
        let mut cmd = gfx::fullscreen_cmd(mesh, Material::new(ctx.shader("shaders/fx.wgsl")));
        cmd.blend = MeshBlend::Additive;
        cmd.depth_test = true;
        v.meshes.push(cmd);
    }
    if !lines_i.is_empty() {
        let mesh = ctx.host.make_mesh("ig/beams", gfx::as_vertices(&lines_v), &lines_i);
        let mut cmd = gfx::fullscreen_cmd(mesh, Material::new(ctx.shader("shaders/line.wgsl")));
        cmd.blend = MeshBlend::Additive;
        cmd.depth_test = true;
        v.meshes.push(cmd);
    }
    ctx.draw.view3(v);
    ctx.world.res_mut::<Fx>().verts = verts;
}
