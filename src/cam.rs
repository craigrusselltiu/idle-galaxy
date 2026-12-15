//! The camera orbits a focus (the galaxy, the cluster map, a star or a planet) at a distance
//! kept on a logarithmic scale. Travel changes the focus without moving the eye, then lets the
//! pivot glide to the new focus in log space, so a trip of a hundred light years and a hop
//! between worlds feel the same. Every motion runs through critically damped springs.
//!
//! Its angles are measured in the focus's own frame: a system's orbital plane, or the ground
//! at a planet's colony. Coming in close to a planet, the pivot sinks from the planet's centre
//! to the colony, so the same orbit that showed the globe now circles the base.

use crate::pick::Picks;
use crate::state::Sim;
use crate::universe::{Focus, Universe, CLUSTER_VIEW, GALAXY, PLANET, POINT, STAR};
use crate::UI;
use fowlr::glam::{DVec3, Mat4};
use fowlr::prelude::*;
use galaxy_core::galaxy::smoothstep;
use galaxy_core::units::{Place, M_PER_KLY};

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
    /// How hard the view is shaking, 0 to 1. Dies away by itself.
    pub shake: f32,
    /// How far the view is still turned about its own line of sight after `look` changed which
    /// way is up: it eases to nothing, so the horizon swings round instead of jumping.
    pub roll: f32,
    pub v_roll: f32,
    /// The system last looked at: where zooming in from the map lands.
    pub last_system: Focus,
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
            roll: 0.0,
            v_roll: 0.0,
            yaw: 0.6,
            pitch: 0.62,
            ln_dist: ln,
            goal_yaw: 0.6,
            goal_pitch: 0.62,
            goal_ln_dist: ln,
            v_yaw: 0.0,
            v_pitch: 0.0,
            v_ln: 0.0,
            min_ln: (6.0 * M_PER_KLY).ln(),
            drag_from: None,
            drag_travel: 0.0,
            idle: 0.0,
            shake: 0.0,
            last_system: Focus::galaxy(),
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
        GALAXY => (6.0 * M_PER_KLY).ln(),
        POINT => (CLUSTER_VIEW * 0.3).ln(),
        STAR => (uni.arrival_distance(focus) * 0.4).ln(),
        // Eight of a colony's units: one building fills the view.
        _ => (uni.radius(focus) * crate::base::PAD * 0.8).ln(),
    }
}

/// The unit direction from the pivot to the eye for a yaw and pitch.
fn orbit(yaw: f32, pitch: f32) -> DVec3 {
    let (sy, cy) = (yaw as f64).sin_cos();
    let (sp, cp) = (pitch as f64).sin_cos();
    DVec3::new(cp * sy, sp, cp * cy)
}

fn angles(d: DVec3) -> (f32, f32) {
    (d.x.atan2(d.z) as f32, d.y.clamp(-1.0, 1.0).asin() as f32)
}

impl Cam {
    /// How far the pivot has sunk from a planet's centre toward its colony: 0 with the globe
    /// in view, 1 down among the buildings.
    pub fn landing(&self, radius: f64) -> f64 {
        if self.focus.kind != PLANET {
            return 0.0;
        }
        1.0 - smoothstep((radius * 0.75).ln() as f32, (radius * 2.6).ln() as f32, self.ln_dist as f32) as f64
    }

    /// How much of its pitch the camera keeps: coming right down to the ground it swings
    /// toward the horizon, so the closest view is across the colony with its sky behind.
    pub fn lean(&self) -> f32 {
        if self.focus.kind != PLANET {
            return 1.0;
        }
        0.5 + 0.5 * smoothstep(self.min_ln as f32 + 0.1, self.min_ln as f32 + 1.3, self.ln_dist as f32)
    }

    /// How far down among a world's buildings the camera is, 0 to 1: what the finishing pass
    /// narrows its focus by.
    pub fn close(&self) -> f32 {
        if self.focus.kind != PLANET {
            return 0.0;
        }
        1.0 - smoothstep(self.min_ln as f32 + 0.9, self.min_ln as f32 + 2.3, self.ln_dist as f32)
    }

    /// The unit direction from the pivot to the eye, in the focus's frame.
    fn out(&self) -> DVec3 {
        orbit(self.yaw, self.pitch * self.lean())
    }

    /// The pivot's place at time `t`.
    pub fn pivot(&self, uni: &mut Universe, t: f64) -> Place {
        let mut base = uni.place(&self.focus, t);
        if self.focus.kind == PLANET {
            let r = uni.radius(&self.focus);
            // Right down, it looks at the buildings' middles, not their feet.
            let lift = crate::base::PAD * 0.3 * (1.0 - self.lean() as f64);
            base = base.plus(uni.frame(&self.focus, t) * DVec3::Y * (r * (self.landing(r) + lift)));
        }
        if self.pivot_on {
            base.plus(DVec3::from_array(self.pivot_dir) * self.pivot_ln.exp())
        } else {
            base
        }
    }

    /// Turns the world in focus so that the camera lands on `dir` (a direction in the planet's
    /// own frame) instead of where it did. The eye stays put and the pivot glides over.
    pub fn look(&mut self, dir: DVec3, uni: &mut Universe, t: f64) {
        if self.focus.kind != PLANET {
            return;
        }
        let (old, from) = (self.pivot(uni, t), uni.frame(&self.focus, t));
        uni.looks.insert((self.focus.star_id(), self.focus.planet), dir);
        let into = uni.frame(&self.focus, t).inverse();
        let turn = self.goal_yaw - self.yaw;
        (self.yaw, self.pitch) = angles(into * (from * self.out()));
        self.pitch /= self.lean();
        self.goal_yaw = self.yaw + turn;
        // Up was the old frame's; keep it on screen for now and let it ease round to the new.
        let fwd = -(into.inverse() * self.out());
        let across = |up: DVec3| (up - fwd * up.dot(fwd)).normalize_or_zero();
        let (was, is) = (across(from * DVec3::Y), across(into.inverse() * DVec3::Y));
        self.roll += fwd.dot(is.cross(was)).atan2(is.dot(was)) as f32;
        // Then fly round to stand over the spot, turned so that what was up stays up.
        let flat = into * was;
        let flat = DVec3::new(-flat.x, 0.0, -flat.z).normalize_or(DVec3::Z);
        let (over, _) = angles(flat * 0.62 + DVec3::Y * 0.78);
        let tau = std::f32::consts::TAU;
        self.goal_yaw = self.yaw + (over - self.yaw + tau * 0.5).rem_euclid(tau) - tau * 0.5;
        self.goal_pitch = 0.9;
        self.pivot_on = false;
        let offset = old.minus(&self.pivot(uni, t));
        let (len, snap) = (offset.length(), (uni.radius(&self.focus) * 0.002).max(1.0));
        if len > snap {
            self.pivot_dir = (offset / len).to_array();
            (self.pivot_ln, self.pivot_v, self.pivot_end, self.pivot_on) = (len.ln(), 0.0, snap.ln(), true);
        }
    }

    /// Changes focus without moving the eye; the pivot then glides to the new focus and the
    /// view turns to a good angle on it. `arrive` sets the distance to settle at (metres);
    /// `None` keeps the current goal.
    pub fn travel(&mut self, to: Focus, arrive: Option<f64>, uni: &mut Universe, t: f64) {
        if to == self.focus {
            if let Some(d) = arrive {
                self.goal_ln_dist = d.ln().max(self.min_ln);
            }
            return;
        }
        let old = self.pivot(uni, t);
        uni.looks.clear();
        // The same view, in the new focus's frame.
        let (from, into) = (uni.frame(&self.focus, t), uni.frame(&to, t).inverse());
        let turn = self.goal_yaw - self.yaw;
        (self.yaw, self.pitch) = angles(into * (from * self.out()));
        self.goal_yaw = self.yaw + turn;
        self.focus = to;
        if to.kind >= STAR {
            self.last_system = Focus::star(to.star_id());
        }
        let target = uni.place(&to, t);
        let offset = old.minus(&target);
        let len = offset.length();
        self.min_ln = min_ln_for(&to, uni);
        self.pitch /= self.lean();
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
        self.goal_pitch = match to.kind {
            GALAXY => 0.62,
            POINT => 0.85,
            STAR => 0.95,
            _ => 0.7,
        };
        if to.kind == PLANET {
            // Come in with the star over the camera's shoulder, so the colony is lit.
            let sun = into * (uni.place(&Focus::star(to.star_id()), t).minus(&target));
            let yaw = sun.x.atan2(sun.z) as f32 + 0.75;
            let tau = std::f32::consts::TAU;
            self.goal_yaw = yaw + ((self.goal_yaw - yaw) / tau).round() * tau;
        }
        self.idle = 0.0;
    }

    /// Puts the camera at its goal at once (the first frame of a game, captures).
    pub fn snap(&mut self) {
        self.yaw = self.goal_yaw;
        self.pitch = self.goal_pitch;
        self.ln_dist = self.goal_ln_dist;
        self.pivot_on = false;
    }
}

/// Orbit and zoom input, the handover between scales as the wheel turns, and the springs.
pub fn update(ctx: &mut Ctx) {
    let dt = (ctx.dt as f64).min(0.1);
    let cursor = ctx.cursor(UI);
    let busy = ctx.ui.busy();
    let scroll = if busy { 0.0 } else { ctx.input.scroll };
    // A building being carried takes the drag.
    let held = ctx.input.mouse_down(Mouse::Left) && !busy && ctx.world.res::<crate::hud::Hud>().placing.is_none();
    let t = crate::universe::game_time();
    let world = ctx.world;

    let mut cam = world.res_mut::<Cam>();
    let mut uni = world.res_mut::<Universe>();
    if world.res::<Sim>().opened {
        // A game opens on your world, coming in from the cluster.
        let sim = world.res::<Sim>();
        let home = sim.focus(sim.game().mine().next().map_or(sim.game().map.home, |c| c.id));
        *cam = Cam::default();
        let arrive = uni.arrival_distance(&home);
        cam.travel(home, Some(arrive), &mut uni, t);
        cam.snap();
        cam.ln_dist += 2.2;
    }
    if held {
        if let Some(from) = cam.drag_from {
            let d = cursor - from;
            cam.drag_travel += d.length();
            if cam.drag_travel > 4.0 {
                cam.goal_yaw -= d.x * 0.0042;
                cam.goal_pitch += d.y * 0.0042;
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
        cam.goal_ln_dist -= scroll as f64 * 0.2;
        cam.idle = 0.0;
    }

    // Turning the wheel past the end of one scale carries on into the next.
    let focus = cam.focus;
    let goal = cam.goal_ln_dist;
    let next = match focus.kind {
        PLANET if scroll < 0.0 && goal > (uni.radius(&focus) * 11.0).ln() => Some(Focus::star(focus.star_id())),
        STAR if scroll < 0.0 && goal > (uni.arrival_distance(&focus) * 1.5).ln() => {
            let sim = world.res::<Sim>();
            Some(sim.system_focus(0)).map(|home| Focus::point(uni.place(&home, t).galaxy()))
        }
        STAR if scroll > 0.0 && goal < (uni.arrival_distance(&focus) * 0.62).ln() => {
            world.res::<Picks>().hover.filter(|h| h.kind == PLANET && h.star_id() == focus.star_id())
        }
        POINT if scroll < 0.0 && goal > (CLUSTER_VIEW * 2.6).ln() => Some(Focus::galaxy()),
        POINT if scroll > 0.0 && goal < (CLUSTER_VIEW * 0.45).ln() => {
            let hover = world.res::<Picks>().hover.filter(|h| h.kind >= STAR);
            Some(hover.unwrap_or(cam.last_system)).filter(|f| f.kind >= STAR)
        }
        GALAXY if scroll > 0.0 && goal < (9.0 * M_PER_KLY).ln() => {
            let sim = world.res::<Sim>();
            Some(Focus::point(uni.place(&sim.system_focus(0), t).galaxy()))
        }
        _ => None,
    };
    if let Some(to) = next {
        let arrive = uni.arrival_distance(&to);
        cam.travel(to, Some(arrive), &mut uni, t);
    }
    let min_ln = cam.min_ln;
    cam.goal_ln_dist = cam.goal_ln_dist.clamp(min_ln, MAX_DIST.ln());

    // Down at a colony the camera stays above the ground.
    let floor = match cam.focus.kind {
        PLANET => -1.3 + 1.52 * cam.landing(uni.radius(&cam.focus)) as f32,
        _ => -1.5,
    };
    cam.goal_pitch = cam.goal_pitch.clamp(floor, 1.5);

    cam.idle += dt as f32;
    if cam.idle > 8.0 && cam.focus.kind == GALAXY {
        let ease = ((cam.idle - 8.0) / 4.0).min(1.0);
        cam.goal_yaw += 0.03 * ease * dt as f32;
    }
    cam.shake = (cam.shake - dt as f32 * 1.8).max(0.0);
    {
        let Cam { roll, v_roll, .. } = &mut *cam;
        spring32(roll, v_roll, 0.0, 4.5, dt);
    }

    // Pivot glide: shrink its offset in log space, then let go.
    if cam.pivot_on {
        let end = cam.pivot_end;
        let Cam { pivot_ln, pivot_v, .. } = &mut *cam;
        spring(pivot_ln, pivot_v, end - 1.0, 2.6, dt);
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
}

/// The camera's view this frame.
pub fn view(ctx: &mut Ctx) -> View {
    let t = crate::universe::game_time();
    let px = ctx.input.window.max(Vec2::ONE);
    let cam = ctx.world.res::<Cam>();
    let mut uni = ctx.world.res_mut::<Universe>();
    let pivot = cam.pivot(&mut uni, t);
    let frame = uni.frame(&cam.focus, t);
    let d = cam.ln_dist.exp();
    let mut offset = frame * cam.out() * d;
    if cam.focus.kind == PLANET {
        // Never inside the planet, whatever the springs are doing.
        let centre = uni.place(&cam.focus, t).minus(&pivot);
        let r = uni.radius(&cam.focus) * 1.012;
        let from = offset - centre;
        if from.length() < r {
            offset = centre + from.normalize_or(frame * DVec3::Y) * r;
        }
    }
    let fwd = (-offset).normalize().as_vec3();
    let right = fwd.cross((frame * DVec3::Y).as_vec3()).normalize_or(Vec3::X);
    let up = right.cross(fwd);
    let (sin, cos) = cam.roll.sin_cos();
    let (right, up) = (right * cos - up * sin, up * cos + right * sin);
    if cam.shake > 0.0 {
        let k = (cam.shake * cam.shake) as f64 * d * 0.012;
        let (a, b) = ((ctx.time * 61.0).sin() as f64, (ctx.time * 47.0 + 1.3).sin() as f64);
        offset += (right.as_dvec3() * a + up.as_dvec3() * b) * k;
    }
    let eye = pivot.plus(offset);
    let aspect = px.x / px.y;
    let tan_y = (FOV_Y * 0.5).tan();
    View { eye, right, up, fwd, tan_x: tan_y * aspect, tan_y, aspect, px, dist: d, t }
}
