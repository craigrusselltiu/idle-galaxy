//! The camera orbits a focus (the galaxy, a point, a star or a planet) at a distance kept on a
//! logarithmic scale. Travel changes the focus without moving the eye, then lets the pivot
//! glide to the new focus in log space, so a trip of a thousand light years and a hop between
//! moons feel the same. Every motion runs through critically damped springs.

use crate::universe::{Focus, Universe, GALAXY, PLANET, POINT, STAR};
use crate::UI;
use cosmos_core::units::{Place, M_PER_KLY, M_PER_LY};
use fowlr::glam::{DVec3, Mat4};
use fowlr::prelude::*;

pub const FOV_Y: f32 = 55.0 * std::f32::consts::PI / 180.0;
const MAX_DIST: f64 = 420.0 * M_PER_KLY;

#[derive(Component)]
#[fowlr(default)]
pub struct Cam {
    pub focus: Focus,
    /// The pivot sits `exp(pivot_ln)` metres from the focus along `pivot_dir` while travelling.
    pub pivot_dir: [f64; 3],
    pub pivot_ln: f64,
    pub pivot_v: f64,
    pub pivot_on: bool,
    /// Where the pivot glide stops (log metres).
    pub pivot_end: f64,
    pub yaw: f32,
    pub pitch: f32,
    pub ln_dist: f64,
    pub goal_yaw: f32,
    pub goal_pitch: f32,
    pub goal_ln_dist: f64,
    pub v_yaw: f32,
    pub v_pitch: f32,
    pub v_ln: f64,
    pub min_ln: f64,
    pub drag_from: Option<Vec2>,
    pub drag_travel: f32,
    pub idle: f32,
}

impl Default for Cam {
    fn default() -> Cam {
        let ln = (92.0 * M_PER_KLY).ln();
        Cam {
            focus: Focus::galaxy(),
            pivot_dir: [1.0, 0.0, 0.0],
            pivot_ln: 0.0,
            pivot_v: 0.0,
            pivot_on: false,
            pivot_end: 0.0,
            yaw: 0.6,
            pitch: 0.62,
            ln_dist: ln + 0.7,
            goal_yaw: 0.6,
            goal_pitch: 0.62,
            goal_ln_dist: ln,
            v_yaw: 0.0,
            v_pitch: 0.0,
            v_ln: 0.0,
            min_ln: (3.0 * M_PER_KLY).ln(),
            drag_from: None,
            drag_travel: 0.0,
            idle: 10.0,
        }
    }
}

/// What the renderer needs from the camera this frame.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: Place,
    pub right: Vec3,
    pub up: Vec3,
    pub fwd: Vec3,
    pub tan_x: f32,
    pub tan_y: f32,
    pub aspect: f32,
    /// Canvas size in pixels.
    pub px: Vec2,
    /// Distance from the eye to the pivot, metres.
    pub dist: f64,
    /// Game time, seconds.
    pub t: f64,
}

impl View {
    /// World to clip for points relative to the eye, in metres, reversed depth.
    pub fn view_projection(&self, near: f32) -> Mat4 {
        let view = fowlr::glam::camera::rh::view::look_to_mat4(Vec3::ZERO, self.fwd, self.up);
        let proj = fowlr::glam::camera::rh::proj::directx::perspective_infinite_reverse(FOV_Y, self.aspect, near);
        proj * view
    }

    /// Where a point `rel` metres from the eye lands, in canvas pixels, if in front.
    pub fn to_screen(&self, rel: DVec3) -> Option<Vec2> {
        let r = rel.as_vec3();
        let z = r.dot(self.fwd);
        if z <= 0.0 {
            return None;
        }
        let x = r.dot(self.right) / (z * self.tan_x);
        let y = r.dot(self.up) / (z * self.tan_y);
        Some(vec2((x * 0.5 + 0.5) * self.px.x, (0.5 - y * 0.5) * self.px.y))
    }

    /// The direction through a canvas pixel.
    pub fn ray(&self, px: Vec2) -> DVec3 {
        let nx = px.x / self.px.x * 2.0 - 1.0;
        let ny = 1.0 - px.y / self.px.y * 2.0;
        (self.fwd + self.right * nx * self.tan_x + self.up * ny * self.tan_y).normalize().as_dvec3()
    }

    /// Pixels per radian at the centre of the view.
    pub fn px_per_rad(&self) -> f32 {
        self.px.y * 0.5 / self.tan_y
    }
}

/// Critically damped spring step (implicit, stable at any frame time).
pub fn spring(x: &mut f64, v: &mut f64, goal: f64, omega: f64, dt: f64) {
    let f = 1.0 + 2.0 * dt * omega;
    let oo = omega * omega;
    let hoo = dt * oo;
    let hhoo = dt * hoo;
    let det = 1.0 / (f + hhoo);
    let nx = (f * *x + dt * *v + hhoo * goal) * det;
    let nv = (*v + hoo * (goal - *x)) * det;
    *x = nx;
    *v = nv;
}

fn spring32(x: &mut f32, v: &mut f32, goal: f32, omega: f64, dt: f64) {
    let (mut xd, mut vd) = (*x as f64, *v as f64);
    spring(&mut xd, &mut vd, goal as f64, omega, dt);
    *x = xd as f32;
    *v = vd as f32;
}

/// The smallest log distance allowed for a focus.
fn min_ln_for(focus: &Focus, uni: &mut Universe) -> f64 {
    match focus.kind {
        GALAXY => (3.0 * M_PER_KLY).ln(),
        POINT => (0.5 * M_PER_LY).ln(),
        STAR => (uni.radius(focus) * 1.4).ln(),
        PLANET => (uni.radius(focus) * 1.12).ln(),
        _ => 1.0,
    }
}

impl Cam {
    /// Turns the camera (through its springs) to look at the pivot from direction `dir`,
    /// taking the short way round.
    pub fn face(&mut self, dir: DVec3) {
        let d = dir.normalize_or(DVec3::Z);
        let yaw = d.x.atan2(d.z) as f32;
        let pitch = (d.y.clamp(-1.0, 1.0).asin() as f32).clamp(-1.3, 1.3);
        let tau = std::f32::consts::TAU;
        let k = ((self.goal_yaw - yaw) / tau).round();
        self.goal_yaw = yaw + k * tau;
        self.goal_pitch = pitch;
    }

    /// A good angle to arrive at a planet from: the terminator in view, a little above.
    pub fn face_lit(&mut self, uni: &mut Universe, planet: &Focus, t: f64) {
        if planet.kind != PLANET {
            return;
        }
        let p = uni.place(planet, t);
        let star = uni.place(&Focus::star(planet.star_id()), t);
        let sun = star.minus(&p).normalize_or(DVec3::Z);
        let side = DVec3::Y.cross(sun).normalize_or(DVec3::X);
        self.face(sun * 0.42 + side * 0.86 + DVec3::Y * 0.28);
    }

    /// The pivot's place at time `t`.
    pub fn pivot(&self, uni: &mut Universe, t: f64) -> Place {
        let base = uni.place(&self.focus, t);
        if self.pivot_on {
            base.plus(DVec3::from_array(self.pivot_dir) * self.pivot_ln.exp())
        } else {
            base
        }
    }

    /// Changes focus without moving the eye; the pivot then glides to the new focus.
    /// `arrive` sets the distance to settle at (metres); `None` keeps the current goal.
    pub fn travel(&mut self, to: Focus, arrive: Option<f64>, uni: &mut Universe, t: f64) {
        if to == self.focus && !self.pivot_on {
            if let Some(d) = arrive {
                self.goal_ln_dist = d.ln().max(self.min_ln);
            }
            return;
        }
        let old = self.pivot(uni, t);
        let target = uni.place(&to, t);
        let offset = old.minus(&target);
        let len = offset.length();
        self.focus = to;
        self.min_ln = min_ln_for(&to, uni);
        let snap = (uni.radius(&to) * 0.002).max(1.0);
        if len > snap {
            self.pivot_dir = (offset / len).to_array();
            self.pivot_ln = len.ln();
            self.pivot_v = 0.0;
            self.pivot_end = snap.ln();
            self.pivot_on = true;
        } else {
            self.pivot_on = false;
        }
        if let Some(d) = arrive {
            self.goal_ln_dist = d.ln().max(self.min_ln);
        }
        self.idle = 0.0;
    }
}

/// Orbit and zoom input, the zoom-out handover to parent focuses, and the springs.
pub fn update(ctx: &mut Ctx) {
    let dt = (ctx.dt as f64).min(0.1);
    let cursor = ctx.cursor(UI);
    let busy = ctx.ui.busy();
    let scroll = if busy { 0.0 } else { ctx.input.scroll };
    let held = ctx.input.mouse_down(Mouse::Left) && !busy;
    let t = crate::universe::game_time();

    let mut cam = ctx.world.res_mut::<Cam>();
    if held {
        if let Some(from) = cam.drag_from {
            let d = cursor - from;
            cam.drag_travel += d.length();
            if cam.drag_travel > 4.0 {
                cam.goal_yaw -= d.x * 0.0042;
                cam.goal_pitch = (cam.goal_pitch + d.y * 0.0042).clamp(-1.52, 1.52);
                cam.idle = 0.0;
            }
        } else {
            cam.drag_travel = 0.0;
        }
        cam.drag_from = Some(cursor);
    } else {
        cam.drag_from = None;
    }
    if scroll != 0.0 {
        cam.goal_ln_dist -= scroll as f64 * 0.18;
        cam.idle = 0.0;
    }
    let min_ln = cam.min_ln;
    cam.goal_ln_dist = cam.goal_ln_dist.clamp(min_ln, MAX_DIST.ln());

    cam.idle += dt as f32;
    if cam.idle > 8.0 && cam.focus.kind == GALAXY {
        let ease = ((cam.idle - 8.0) / 4.0).min(1.0);
        cam.goal_yaw += 0.03 * ease * dt as f32;
    }

    // Pivot glide: shrink its offset in log space, then let go.
    if cam.pivot_on {
        let end = cam.pivot_end;
        let Cam { pivot_ln, pivot_v, .. } = &mut *cam;
        spring(pivot_ln, pivot_v, end - 1.0, 2.4, dt);
        if cam.pivot_ln <= end {
            cam.pivot_on = false;
        }
    }

    // While the pivot is far, stay pulled back far enough to see where it is going.
    let mut goal = cam.goal_ln_dist;
    if cam.pivot_on {
        goal = goal.max(cam.pivot_ln + 0.25);
    }
    let (gy, gp) = (cam.goal_yaw, cam.goal_pitch);
    let Cam { yaw, v_yaw, pitch, v_pitch, ln_dist, v_ln, .. } = &mut *cam;
    spring32(yaw, v_yaw, gy, 9.0, dt);
    spring32(pitch, v_pitch, gp, 9.0, dt);
    spring(ln_dist, v_ln, goal, 4.0, dt);
    let ln_dist = cam.ln_dist;
    let focus = cam.focus;
    drop(cam);

    // Zooming far out of a focus hands the camera to its parent, so one scroll can go from a
    // planet to the whole galaxy. Only while zooming out: zooming in toward a far target must
    // not bounce back.
    if scroll >= 0.0 {
        return;
    }
    let mut uni = ctx.world.res_mut::<Universe>();
    let parent = match focus.kind {
        PLANET if ln_dist > (uni.arrival_distance(&focus.parent()) * 1.1).ln() => Some(focus.parent()),
        STAR if ln_dist > (0.02 * M_PER_KLY).ln() => {
            let p = uni.place(&focus, t).galaxy();
            Some(Focus::point(p))
        }
        POINT if ln_dist > (14.0 * M_PER_KLY).ln() => Some(Focus::galaxy()),
        _ => None,
    };
    if let Some(p) = parent {
        let mut cam = ctx.world.res_mut::<Cam>();
        cam.travel(p, None, &mut uni, t);
    }
}

/// The camera's view this frame.
pub fn view(ctx: &mut Ctx) -> View {
    let t = crate::universe::game_time();
    let px = ctx.input.window.max(Vec2::ONE);
    let cam = ctx.world.res::<Cam>();
    let mut uni = ctx.world.res_mut::<Universe>();
    let pivot = cam.pivot(&mut uni, t);
    let d = cam.ln_dist.exp();
    let (sy, cy) = (cam.yaw as f64).sin_cos();
    let (sp, cp) = (cam.pitch as f64).sin_cos();
    let offset = DVec3::new(d * cp * sy, d * sp, d * cp * cy);
    let eye = pivot.plus(offset);
    let fwd = (-offset).normalize().as_vec3();
    let right = fwd.cross(Vec3::Y).normalize();
    let up = right.cross(fwd);
    let aspect = px.x / px.y;
    let tan_y = (FOV_Y * 0.5).tan();
    View { eye, right, up, fwd, tan_x: tan_y * aspect, tan_y, aspect, px, dist: d, t }
}
