//! The camera: a focus, a distance on a logarithmic scale, and an orbit around the focus.
//! Every motion runs through critically damped springs, so nothing snaps or overshoots.

use crate::UI;
use fowlr::prelude::*;
use fowlr::glam::Mat4;

/// Vertical field of view.
pub const FOV_Y: f32 = 55.0 * std::f32::consts::PI / 180.0;

#[derive(Component)]
#[fowlr(default)]
pub struct Cam {
    /// Point the camera orbits, in kly from the galaxy centre.
    pub focus: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// Natural log of the distance to the focus, in kly.
    pub ln_dist: f64,
    pub goal_yaw: f32,
    pub goal_pitch: f32,
    pub goal_ln_dist: f64,
    pub v_yaw: f32,
    pub v_pitch: f32,
    pub v_ln: f64,
    /// Where a drag was last seen, in UI units.
    pub drag_from: Option<Vec2>,
    /// Seconds since the last input; after a while the view drifts on its own.
    pub idle: f32,
}

impl Default for Cam {
    fn default() -> Cam {
        let ln = (92.0f64).ln();
        Cam {
            focus: [0.0; 3],
            yaw: 0.6,
            pitch: 0.62,
            ln_dist: ln + 0.6,
            goal_yaw: 0.6,
            goal_pitch: 0.62,
            goal_ln_dist: ln,
            v_yaw: 0.0,
            v_pitch: 0.0,
            v_ln: 0.0,
            drag_from: None,
            idle: 10.0,
        }
    }
}

/// What the renderer needs from the camera this frame.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// Eye position in kly from the galaxy centre.
    pub eye: [f64; 3],
    pub right: Vec3,
    pub up: Vec3,
    pub fwd: Vec3,
    pub tan_x: f32,
    pub tan_y: f32,
    pub aspect: f32,
    /// Window size in pixels.
    pub px: Vec2,
}

impl View {
    /// World to clip space for points given relative to the eye, reversed depth.
    pub fn view_projection(&self, near: f32) -> Mat4 {
        let view = fowlr::glam::camera::rh::view::look_to_mat4(Vec3::ZERO, self.fwd, self.up);
        let proj = fowlr::glam::camera::rh::proj::directx::perspective_infinite_reverse(FOV_Y, self.aspect, near);
        proj * view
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

/// Reads orbit and zoom input and advances the springs.
pub fn update(ctx: &mut Ctx) {
    let dt = (ctx.dt as f64).min(0.1);
    let cursor = ctx.cursor(UI);
    let busy = ctx.ui.busy();
    let scroll = ctx.input.scroll;
    let held = ctx.input.mouse_down(Mouse::Left);
    let mut cam = ctx.world.res_mut::<Cam>();

    if held && !busy {
        if let Some(from) = cam.drag_from {
            let d = cursor - from;
            cam.goal_yaw -= d.x * 0.0042;
            cam.goal_pitch = (cam.goal_pitch + d.y * 0.0042).clamp(-1.52, 1.52);
            if d.length_squared() > 0.0 {
                cam.idle = 0.0;
            }
        }
        cam.drag_from = Some(cursor);
    } else {
        cam.drag_from = None;
    }
    if scroll != 0.0 && !busy {
        cam.goal_ln_dist = (cam.goal_ln_dist - scroll as f64 * 0.16).clamp((0.002f64).ln(), (420.0f64).ln());
        cam.idle = 0.0;
    }

    cam.idle += dt as f32;
    if cam.idle > 6.0 {
        // Attract mode: a slow turn that eases in.
        let ease = ((cam.idle - 6.0) / 4.0).min(1.0);
        cam.goal_yaw += 0.035 * ease * dt as f32;
    }

    let (gy, gp, gl) = (cam.goal_yaw, cam.goal_pitch, cam.goal_ln_dist);
    let Cam { yaw, v_yaw, pitch, v_pitch, ln_dist, v_ln, .. } = &mut *cam;
    spring32(yaw, v_yaw, gy, 9.0, dt);
    spring32(pitch, v_pitch, gp, 9.0, dt);
    spring(ln_dist, v_ln, gl, 6.0, dt);
}

/// The camera's view this frame.
pub fn view(ctx: &Ctx) -> View {
    let cam = ctx.world.res::<Cam>();
    let px = ctx.input.window.max(Vec2::ONE);
    let aspect = px.x / px.y;
    let d = cam.ln_dist.exp();
    let (sy, cy) = (cam.yaw as f64).sin_cos();
    let (sp, cp) = (cam.pitch as f64).sin_cos();
    let offset = [d * cp * sy, d * sp, d * cp * cy];
    let eye = [cam.focus[0] + offset[0], cam.focus[1] + offset[1], cam.focus[2] + offset[2]];
    let fwd = -Vec3::new(offset[0] as f32, offset[1] as f32, offset[2] as f32).normalize();
    let right = fwd.cross(Vec3::Y).normalize();
    let up = right.cross(fwd);
    let tan_y = (FOV_Y * 0.5).tan();
    View { eye, right, up, fwd, tan_x: tan_y * aspect, tan_y, aspect, px }
}
