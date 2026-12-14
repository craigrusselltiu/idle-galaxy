//! Sparks, blasts, shock rings and beams. Each lives at a colony, in that colony's own units
//! (the pad is ten across), so it moves with its world; `base` draws the ones at the colony in
//! view. Everything is light added over the scene.

use crate::cam::View;
use crate::{gfx, SCENE};
use fowlr::glam::Mat4;
use fowlr::prelude::*;
use fowlr::{MeshBlend, View3};
use galaxy_core::billboard;
use galaxy_core::lines;
use galaxy_sim::Pid;

pub const DOT: f32 = 0.0;
pub const RING: f32 = 1.0;
pub const SPARK: f32 = 2.0;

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

    pub fn sparks(&mut self, at: Pid, pos: Vec3, color: [f32; 3], count: u32, speed: f32) {
        for _ in 0..count {
            let vel = (self.spray() + Vec3::Y * 0.6) * speed * (0.4 + self.rand());
            let life = 0.35 + self.rand() * 0.6;
            self.particles.push(Particle { at, pos, vel, age: 0.0, life, size: 0.07, grow: 0.0, color, shape: SPARK, gravity: 4.0, drag: 1.2 });
        }
    }

    /// A soft glow that swells and fades: a flash, a puff of dust, exhaust.
    pub fn puff(&mut self, at: Pid, pos: Vec3, vel: Vec3, color: [f32; 3], size: f32, life: f32) {
        self.particles.push(Particle { at, pos, vel, age: 0.0, life, size, grow: 1.6, color, shape: DOT, gravity: 0.0, drag: 1.5 });
    }

    pub fn ring(&mut self, at: Pid, pos: Vec3, color: [f32; 3], size: f32, life: f32) {
        self.particles.push(Particle { at, pos, vel: Vec3::ZERO, age: 0.0, life, size, grow: 5.0, color, shape: RING, gravity: 0.0, drag: 0.0 });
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
    for p in &mut fx.particles {
        p.age += dt;
        p.vel.y -= p.gravity * dt;
        p.vel *= (-p.drag * dt).exp();
        p.pos += p.vel * dt;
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
    let extra = fx.particles.len().saturating_sub(3000);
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
    for p in fx.particles.iter().filter(|p| p.at == at) {
        let e = to_eye.transform_point3(p.pos);
        let clip = *vp * e.extend(1.0);
        if clip.w <= 1e-6 {
            continue;
        }
        let f = p.age / p.life;
        let radius = (p.size * (1.0 + p.grow * f) * k / e.length()).max(1.0);
        let fade = (1.0 - f).powf(1.5);
        let (cx, cy, cz) = (clip.x / clip.w, clip.y / clip.w, (clip.z / clip.w).clamp(0.0, 1.0));
        let (rx, ry) = (radius * hx, radius * hy);
        for (ox, oy, u, v) in [(-1.0, -1.0, 0.0, 1.0), (1.0, -1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 0.0), (-1.0, 1.0, 0.0, 0.0)] {
            verts.push([cx + ox * rx, cy + oy * ry, cz, p.shape, 0.0, 1.0, u, v, p.color[0] * fade, p.color[1] * fade, p.color[2] * fade, 1.0]);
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
