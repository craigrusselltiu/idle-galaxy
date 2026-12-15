//! Colonies as you see them: each building on its own ground wherever on the world it was
//! put, the garrison round the Barracks, ships circling over the Command, and whatever battle
//! is being fought there. A building being carried to its place is drawn here too, as are
//! fleets in flight and the thumbnails the interface shows of every model.
//!
//! How much of a colony is drawn follows how large it is on screen: from far off nothing,
//! nearer its buildings, and close in its people, ships and sparks.

use crate::bodies::{Bodies, SystemView};
use crate::cam::{Cam, View};
use crate::fx::Fx;
use crate::state::Sim;
use crate::universe::{Focus, Universe, PLANET};
use crate::{gfx, hud, SCENE, SHADOW, UI};
use fowlr::glam::camera::rh::{proj::directx::orthographic, view::look_to_mat4};
use fowlr::glam::{DQuat, DVec3, Mat4, Quat};
use fowlr::prelude::*;
use fowlr::{Cull, Mesh, MeshBlend, MeshCmd, MeshImage, View3};
use galaxy_core::galaxy::smoothstep;
use galaxy_core::lines;
use galaxy_core::models;
use galaxy_core::system::UNIT_M;
use galaxy_core::units::M_PER_LY;
use galaxy_sim::{Battle, Colony, Event, Fleet, Mission, Outcome, Phase, Pid, ARC, B, BUILDINGS, FROST, N_B, N_U, PLAYER, RAIL, REPAIR, U, UNITS};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Ten units of a colony's own measure are this fraction of its planet's radius.
pub const PAD: f64 = 0.2;
/// The planet's radius in those units.
pub const GLOBE: f32 = (10.0 / PAD) as f32;
/// Seconds a building takes to fall to its ground when it is let go.
const FALL: f32 = 0.14;
const SHADOW_SIZE: u32 = 2048;
const SHADOW_SPAN: f32 = 30.0;
/// The side of the pad attackers come in over, radians round it.
const ASSAULT: f32 = 3.3;

/// A made model: which of `Base::pieces` are its parts, and its size, for fitting it in a
/// thumbnail and for the shadow it throws.
#[derive(Clone, Copy, Default)]
pub struct Model {
    first: u16,
    count: u16,
    pub lo: f32,
    pub hi: f32,
    pub radius: f32,
}

/// One part of a model (`models::Part`), made.
#[derive(Clone, Copy)]
struct Piece {
    mesh: Mesh,
    skin: models::Skin,
    pivot: Vec3,
    axis: Vec3,
    rate: f32,
    swing: f32,
}

/// What a view is to draw, in the order it must be drawn: surfaces, then glass, then light.
#[derive(Default)]
struct Queue {
    solid: Vec<MeshCmd>,
    glass: Vec<MeshCmd>,
    glow: Vec<MeshCmd>,
    /// Set where the view turns things inside out (the interface's, whose y runs down), so
    /// that the faces kept are still the ones seen from outside.
    mirrored: bool,
}

impl Queue {
    /// Every part of `model` placed by `matrix`, each turned to where it is at time `t`.
    /// `m` is the material of its surfaces.
    fn model(&mut self, base: &Base, model: Model, matrix: Mat4, m: Material, t: f32) {
        let up = matrix.y_axis.truncate().normalize_or_zero();
        for piece in &base.pieces[model.first as usize..(model.first + model.count) as usize] {
            let mut at = matrix;
            if piece.rate != 0.0 {
                let angle = if piece.swing != 0.0 { piece.swing * (t * piece.rate).sin() } else { t * piece.rate };
                at = matrix * Mat4::from_translation(piece.pivot) * Mat4::from_axis_angle(piece.axis, angle) * Mat4::from_translation(-piece.pivot);
            }
            let mut cmd = MeshCmd::new(piece.mesh, at);
            cmd.material = m;
            cmd.material.params[1][3] = piece.skin as u8 as f32;
            cmd.material.params[2] = [up.x, up.y, up.z, m.params[2][3]];
            if self.mirrored {
                cmd.cull = Cull::Front;
            }
            match piece.skin {
                models::Skin::Solid => self.solid.push(cmd),
                models::Skin::Glass => {
                    cmd.blend = MeshBlend::Alpha;
                    cmd.depth_write = false;
                    self.glass.push(cmd);
                }
                // Lights are out on anything unfinished or shut down.
                models::Skin::Glow if m.params[1][0] >= 1.0 && m.params[1][2] >= 1.0 => {
                    cmd.blend = MeshBlend::Additive;
                    cmd.depth_write = false;
                    cmd.cull = Cull::None;
                    self.glow.push(cmd);
                }
                models::Skin::Glow => {}
            }
        }
    }

    fn into(self, view: &mut View3) {
        view.meshes.extend(self.solid);
        view.meshes.extend(self.glass);
        view.meshes.extend(self.glow);
    }
}

struct Pod {
    at: Pid,
    from: Vec3,
    to: Vec3,
    age: f32,
    owner: u8,
}

#[derive(Component, Default)]
pub struct Base {
    #[fowlr(skip)]
    buildings: Vec<Model>,
    #[fowlr(skip)]
    units: Vec<Model>,
    #[fowlr(skip)]
    pieces: Vec<Piece>,
    #[fowlr(skip)]
    plot: Model,
    #[fowlr(skip)]
    pod: Model,
    #[fowlr(skip)]
    cache: Model,
    /// The ground at the middle of the picture, on the planet in focus, in its own frame.
    #[fowlr(skip)]
    pub looked: Option<(u32, [f32; 3])>,
    /// Where salvage lies: on the canvas (pixels) when it can be seen, and in its colony.
    #[fowlr(skip)]
    pub salvage: Option<Vec2>,
    #[fowlr(skip)]
    salvage_at: Vec3,
    /// Buildings just set down, landing: how long ago.
    #[fowlr(skip)]
    drops: Vec<(Pid, B, f32)>,
    /// A building being carried: where it is and how fast it moves, on a spring behind the
    /// pointer.
    #[fowlr(skip)]
    carry: Option<(Vec3, Vec3)>,
    /// The planet of the system in view that the pointer is over, and the point of its
    /// ground there, in the planet's own frame.
    #[fowlr(skip)]
    pub ground: Option<(u32, [f32; 3])>,
    /// Buildings just finished, flashing: how long ago.
    #[fowlr(skip)]
    pops: Vec<(Pid, B, f32)>,
    /// Each shield's strength last frame and how brightly it flares.
    #[fowlr(skip)]
    shields: HashMap<Pid, (f64, f32)>,
    #[fowlr(skip)]
    pods: Vec<Pod>,
    /// Where each fleet in flight is on screen (pixels), for the interface.
    #[fowlr(skip)]
    pub fleets: Vec<(u32, Vec2)>,
    /// Counts down to the next sparks of work and shots of battle.
    pub work: f32,
    pub fire: f32,
}

impl Base {
    pub fn building(&self, b: B, kind: u8) -> Model {
        let i = if b == B::Special { N_B - 1 + kind as usize } else { b as usize };
        self.buildings.get(i).copied().unwrap_or_default()
    }

    pub fn unit(&self, u: U) -> Model {
        self.units.get(u as usize).copied().unwrap_or_default()
    }
}

fn ensure(ctx: &mut Ctx) {
    if !ctx.world.res::<Base>().buildings.is_empty() {
        return;
    }
    let mut pieces = Vec::new();
    let mut make = |name: String, parts: models::Model| {
        let (mut lo, mut hi, mut radius) = (f32::MAX, f32::MIN, 0.0f32);
        let first = pieces.len() as u16;
        for (k, part) in parts.iter().enumerate() {
            let (v, i) = &part.mesh;
            for p in v.iter().filter(|_| part.skin != models::Skin::Glow) {
                lo = lo.min(p[1]);
                hi = hi.max(p[1]);
                radius = radius.max(p[0].hypot(p[2]));
            }
            let mesh = ctx.host.make_mesh(&format!("{name}-{k}"), gfx::as_vertices(v), i);
            pieces.push(Piece { mesh, skin: part.skin, pivot: Vec3::from(part.pivot), axis: Vec3::from(part.axis), rate: part.rate, swing: part.swing });
        }
        Model { first, count: parts.len() as u16, lo, hi, radius }
    };
    let mut buildings: Vec<Model> = (0..N_B - 1).map(|b| make(format!("ig/building-{b}"), models::building(b, 0))).collect();
    buildings.extend((0..galaxy_sim::KINDS).map(|k| make(format!("ig/special-{k}"), models::building(N_B - 1, k))));
    let units = (0..N_U).map(|u| make(format!("ig/unit-{u}"), models::unit(u))).collect();
    let plot = make("ig/plot".into(), models::plot());
    let pod = make("ig/pod".into(), models::pod());
    let cache = make("ig/cache".into(), models::cache());
    let mut base = ctx.world.res_mut::<Base>();
    base.buildings = buildings;
    base.units = units;
    base.pieces = pieces;
    base.plot = plot;
    base.pod = pod;
    base.cache = cache;
}

fn round(r: f32, a: f32) -> Vec3 {
    vec3(r * a.cos(), 0.0, r * a.sin())
}

/// A point laid out on a colony's ground as if it were level, wrapped onto the curve of the
/// world: as far round the globe as it was from the middle.
fn ground(p: Vec3) -> Vec3 {
    let r = p.x.hypot(p.z);
    if r < 1e-4 {
        return p;
    }
    let (sin, cos) = (r / GLOBE).sin_cos();
    let high = GLOBE + p.y;
    vec3(p.x / r * high * sin, high * cos - GLOBE, p.z / r * high * sin)
}

/// How something at `spot` on the globe stands in the frame of a colony whose Command is at
/// `site` (both directions in the planet's own frame): its ground, with its own up as y.
fn stand(site: [f32; 3], spot: [f32; 3]) -> Mat4 {
    let site = Vec3::from(site).normalize_or(Vec3::Y);
    let up = Quat::from_rotation_arc(site, Vec3::Y) * Vec3::from(spot).normalize_or(site);
    Mat4::from_translation((up - Vec3::Y) * GLOBE) * Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, up))
}

/// Where building `b` of colony `c` stands. The Bastion hangs over the Command.
fn place(c: &Colony, b: B) -> Mat4 {
    if b == B::Bastion {
        return Mat4::from_translation(Vec3::Y * 9.5);
    }
    stand(c.site, c.spots[b as usize])
}

/// The point `h` above the ground of building `b`.
fn above(c: &Colony, b: B, h: f32) -> Vec3 {
    place(c, b).transform_point3(Vec3::Y * h)
}

/// Where the ray through canvas pixel `at` first meets a globe, from the eye.
fn globe(view: &View, at: Vec2, centre: DVec3, radius: f64) -> Option<DVec3> {
    let ndc = vec2(at.x / view.px.x * 2.0 - 1.0, 1.0 - at.y / view.px.y * 2.0);
    let ray = (view.fwd + view.right * (ndc.x * view.tan_x) + view.up * (ndc.y * view.tan_y)).normalize().as_dvec3();
    let along = ray.dot(centre);
    let inside = radius * radius - (centre.length_squared() - along * along);
    (inside > 0.0 && along > 0.0).then(|| ray * (along - inside.sqrt()))
}

/// Turns a model at `p` on a colony's ground to face outward (or inward).
fn facing(p: Vec3, inward: bool) -> Mat4 {
    let a = FRAC_PI_2 - p.z.atan2(p.x) + if inward { std::f32::consts::PI } else { 0.0 };
    let up = (p + Vec3::Y * GLOBE).normalize_or(Vec3::Y);
    Mat4::from_translation(p) * Mat4::from_quat(Quat::from_rotation_arc(Vec3::Y, up)) * Mat4::from_rotation_y(a)
}

/// Which units to show for a force: one figure each while they are few, a fair sample when
/// they are many.
fn shown(count: impl Fn(U) -> u32, ground: bool, cap: usize) -> Vec<U> {
    let of: Vec<(U, u32)> = UNITS.iter().filter(|u| u.def().ground == ground).map(|&u| (u, count(u))).filter(|x| x.1 > 0).collect();
    let total: u32 = of.iter().map(|x| x.1).sum();
    let scale = (cap as f32 / total.max(1) as f32).min(1.0);
    let mut out = Vec::new();
    for (u, n) in of {
        for _ in 0..(n as f32 * scale).ceil() as usize {
            out.push(u);
        }
    }
    out.truncate(cap);
    out
}

fn alive(hp: &[f64; N_U]) -> impl Fn(U) -> u32 + '_ {
    |u| (hp[u as usize] / u.def().hp).ceil() as u32
}

/// The building the garrison musters round.
fn muster(c: &Colony) -> B {
    if c.level(B::Barracks) > 0 { B::Barracks } else { B::Command }
}

/// Where the garrison's `i`th soldier stands: in two rings round the Barracks.
fn parade(c: &Colony, i: usize) -> Mat4 {
    let (r, n, k) = if i < 12 { (2.2, 12.0, i as f32) } else { (2.85, 16.0, i as f32 - 11.5) };
    place(c, muster(c)) * facing(ground(round(r, k / n * TAU)), false)
}

/// Where the garrison's `i`th ship flies at time `t`: (position, heading).
fn patrol(u: U, i: usize, t: f32) -> (Vec3, f32) {
    let big = matches!(u, U::Cruiser | U::Dreadnought | U::Carrier);
    let (r, h, speed) = if big {
        (12.5 + (i % 2) as f32 * 1.8, 8.5 + (i % 3) as f32, 0.1)
    } else {
        (7.2 + (i % 4) as f32 * 0.9, 6.0 + (i % 3) as f32 * 0.8, 0.32 + (i % 5) as f32 * 0.03)
    };
    let a = t * speed + i as f32 * 2.399;
    (vec3(r * a.cos(), h, r * a.sin()), -a)
}

/// Where the attacker's `i`th ship of `n` holds station.
fn station(i: usize, n: usize, t: f32) -> (Vec3, f32) {
    let a = ASSAULT + (i as f32 - (n as f32 - 1.0) * 0.5) * 0.16;
    let p = round(14.5 + (i % 2) as f32 * 1.8, a) + Vec3::Y * (6.0 + (i % 3) as f32 * 1.1 + (t * 0.9 + i as f32).sin() * 0.25);
    (p, (-a.cos()).atan2(-a.sin()))
}

/// Where the attacker's `i`th soldier of `n` fights from.
fn beachhead(i: usize, n: usize) -> Vec3 {
    let per_row = n.div_ceil(2).max(1);
    let a = ASSAULT + ((i % per_row) as f32 - (per_row as f32 - 1.0) * 0.5) * 0.075;
    ground(round(8.9 - (i / per_row) as f32 * 0.7, a))
}

fn ship_matrix(p: Vec3, heading: f32, bank: f32, scale: f32) -> Mat4 {
    Mat4::from_translation(p) * Mat4::from_rotation_y(heading) * Mat4::from_rotation_z(bank) * Mat4::from_scale(Vec3::splat(scale))
}

/// The material of a model's surfaces: `stands` is 1 for what stands on a colony, whose sun
/// sets, and 0 for what flies free.
fn material(shader: Shader, owner: u8, flash: f32, rise: f32, dim: f32, stands: f32) -> Material {
    let c = hud::faction_light(owner);
    let mut m = Material::new(shader);
    m.params[0] = [c[0], c[1], c[2], flash];
    m.params[1] = [rise, 1.0, dim, 0.0];
    m.params[2] = [0.0, 0.0, 0.0, stands];
    m
}

/// The colony whose shadows are drawn: how large it is in view, which run of the queue is
/// its own, where the map is centred and how big a unit is, and the way to its sun in the
/// world and in its own frame.
struct Shaded {
    size: f32,
    run: usize,
    centre: Vec3,
    unit: f32,
    to_sun: Vec3,
    sun: Vec3,
}

/// Where a colony stands on its world, as a direction in the planet's frame.
fn site(s: [f32; 3]) -> DVec3 {
    DVec3::new(s[0] as f64, s[1] as f64, s[2] as f64)
}

pub fn draw(ctx: &mut Ctx, view: &View, sv: &SystemView) {
    ensure(ctx);
    let world = ctx.world;
    let cursor = ctx.input.cursor;
    let depth_shader = ctx.shader("shaders/depth.wgsl");
    let dt = ctx.dt.min(0.05);
    let now = ctx.time;
    let shader = ctx.shader("shaders/model.wgsl");
    let shield_shader = ctx.shader("shaders/shield.wgsl");
    let sphere = world.res::<Bodies>().sphere;
    let sim = world.res::<Sim>();
    let game = sim.game();
    let mut base = world.res_mut::<Base>();
    let mut fx = world.res_mut::<Fx>();

    let base_mut = &mut *base;
    for p in base_mut.pops.iter_mut().chain(base_mut.drops.iter_mut()) {
        p.2 += dt;
    }
    base.pops.retain(|p| p.2 < 0.6);
    base.drops.retain(|p| p.2 < 1.1);
    base.work -= dt;
    base.fire -= dt;
    let (working, firing) = (base.work <= 0.0, base.fire <= 0.0);
    if working {
        base.work = 0.12;
    }
    if firing {
        base.fire = 0.07 + fx.rand() * 0.08;
    }

    base.salvage = None;
    let mut scene = View3::new(SCENE, sv.vp, Vec3::ZERO);
    scene.keep_depth = true;
    scene.numbers = sv.rows.clone();
    let mut queue = Queue::default();
    let mut domes = Vec::new();
    let mut near: Option<(Pid, Mat4, f32)> = None;
    // The colony largest in view is the one under the shadow map.
    let mut shaded: Option<Shaded> = None;
    // Where each colony's run of the queue starts.
    let mut runs = Vec::new();

    for c in game.colonies.iter().filter(|c| Some(c.id.sys as usize) == sv.index) {
        let i = c.id.planet as usize;
        let Some(planet) = sv.sys.planets.get(i) else { continue };
        let frame = sv.sys.planet_frame(i, view.t) * DQuat::from_rotation_arc(DVec3::Y, site(c.site));
        let at = sv.planets[i] + frame * DVec3::Y * planet.radius_m;
        let unit = planet.radius_m * PAD / 10.0;
        let on_screen = (unit * 10.0 / at.length()) as f32 * view.px_per_rad();
        if on_screen < 2.0 {
            continue;
        }
        if on_screen < 12.0 {
            continue;
        }
        runs.push(queue.solid.len());
        let to_eye = gfx::placed(at, frame, unit);
        let battle = game.battle_at(c.id);
        // The shield: a bubble over every building, flaring when it soaks a hit.
        let strength = battle.map_or(c.shield, |b| b.shield);
        let entry = base.shields.entry(c.id).or_insert((strength, 0.0));
        if strength < entry.0 - 0.5 {
            entry.1 = 1.0;
        }
        *entry = (strength, (entry.1 - dt * 3.0).max(0.0));
        let flare = entry.1;
        let shielded = c.shield_max() > 0.0 && strength > 0.0;

        for b in BUILDINGS {
            let level = c.level(b);
            let work = c.work.as_ref().filter(|w| w.b == b);
            if level == 0 && work.is_none() {
                continue;
            }
            let model = base.building(b, c.kind);
            let grown = 1.0 + 0.05 * level.saturating_sub(1) as f32;
            let pop = base.pops.iter().find(|p| p.0 == c.id && p.1 == b).map(|p| p.2);
            let punch = pop.map_or(1.0, |age| 1.0 + 0.28 * (1.0 - age / 0.6).powi(2) * (age * 30.0).cos());
            let stands = place(c, b);
            // Just set down, it falls the last of the way, lands flat and springs back.
            let drop = base.drops.iter().find(|p| p.0 == c.id && p.1 == b).map(|p| p.2);
            let (fall, squash, whole) = drop.map_or((0.0, Vec3::ONE, 0.0), |age| {
                if age < FALL {
                    return ((1.0 - (age / FALL).powi(2)) * 0.8, vec3(0.9, 1.14, 0.9), 1.0);
                }
                let t = age - FALL;
                let k = (-7.5 * t).exp() * (t * 21.0).cos();
                (0.0, vec3(1.0 + 0.26 * k, 1.0 - 0.4 * k, 1.0 + 0.26 * k), 1.0 - smoothstep(0.55, 1.0, age))
            });
            let float = if b == B::Bastion { Mat4::from_translation(Vec3::Y * (now * 0.7).sin() * 0.15) * Mat4::from_rotation_y(now * 0.15) } else { Mat4::from_translation(Vec3::Y * fall) };
            let local = stands * float * Mat4::from_scale(squash * grown * punch);
            // A new building rises from the ground; an upgrade is rebuilt from the waist up.
            let rise = work.map_or(1.0, |w| {
                let done = 1.0 - (w.left / w.total) as f32;
                if level == 0 { done.max(whole) } else { 0.35 + 0.65 * done }
            });
            let dim = if c.offline[b as usize] > 0.0 { 0.3 } else { 1.0 };
            queue.model(&base, model, to_eye * local, material(shader, c.owner, pop.map_or(0.0, |age| (1.0 - age / 0.25).max(0.0)), rise, dim, 1.0), now);
            if b != B::Bastion {
                queue.model(&base, base.plot, to_eye * stands, material(shader, c.owner, 0.0, 1.0, 1.0, 1.0), now);
            }
            if shielded && b != B::Bastion && on_screen > 30.0 {
                let reach = (model.radius * 1.15).max(model.hi * grown * 0.85).max(2.0);
                let dome = to_eye * stands;
                let mut cmd = MeshCmd::new(sphere, dome * Mat4::from_scale(Vec3::splat(reach)));
                let colour = hud::faction_light(c.owner);
                let mut m = Material::new(shield_shader);
                m.params[0] = [colour[0], colour[1], colour[2], (strength / c.shield_max()) as f32];
                // Seen from inside, its cells would hide the building: they fade as the eye comes in.
                let out = ((dome.inverse().transform_point3(Vec3::ZERO).length() - reach) / 3.0).clamp(0.0, 1.0);
                m.params[1] = [flare, now, out, 0.0];
                cmd.material = m;
                cmd.blend = MeshBlend::Premultiplied;
                cmd.depth_write = false;
                cmd.cull = Cull::None;
                domes.push(cmd);
            }
            if drop.is_some_and(|age| age >= FALL && age - dt < FALL) {
                // It lands: a ring of dust, a shower of sparks and paper, and a thump.
                let glint = hud::faction_light(c.owner);
                fx.confetti(c.id, stands.transform_point3(Vec3::Y * 0.4), stands.transform_vector3(Vec3::Y), 16);
                fx.ring(c.id, stands.transform_point3(Vec3::Y * 0.08), [1.1, 1.0, 0.85], 0.8, 0.55);
                fx.sparks(c.id, stands.transform_point3(Vec3::Y * 0.2), [glint[0] * 3.0, glint[1] * 3.0, glint[2] * 3.0], 18, 3.2);
                for k in 0..12 {
                    let out = round(1.0, k as f32 / 12.0 * TAU + fx.rand());
                    let speed = 1.4 + fx.rand();
                    fx.puff(c.id, stands.transform_point3(out * 1.2 + Vec3::Y * 0.1), stands.transform_vector3(out * speed + Vec3::Y * 0.5), [0.5, 0.46, 0.4], 0.34, 0.7);
                }
                world.res_mut::<Cam>().shake = 0.2;
                world.res_mut::<crate::audio::Audio>().cues.push("drop");
            }
            if work.is_some() && working && on_screen > 55.0 {
                let edge = Vec3::Y * (model.lo + (model.hi - model.lo) * rise) * grown;
                let a = fx.rand() * TAU;
                let glint = hud::faction_light(c.owner);
                let out = model.radius * 0.6 * fx.rand();
                fx.sparks(c.id, stands.transform_point3(edge + round(out, a)), [glint[0] * 3.0, glint[1] * 3.0, glint[2] * 3.0], 2, 1.6);
            }
            // Chimneys smoke, fires throw embers, and whatever makes something glints as it
            // does.
            if working && on_screen > 55.0 && level > 0 && dim >= 1.0 && battle.is_none() {
                let up = stands.transform_vector3(Vec3::Y);
                for &(p, fire) in models::smoke(b as usize) {
                    let p = stands.transform_point3(Vec3::from(p) * grown);
                    if fire {
                        fx.ember(c.id, p, up);
                    } else if fx.rand() < 0.4 {
                        fx.smoke(c.id, p, up, 0.11);
                    }
                }
                let glint = match b {
                    B::Mine => Some([2.6, 1.5, 0.6]),
                    B::Farm => Some([1.0, 2.4, 0.8]),
                    B::Reactor => Some([2.8, 2.1, 0.6]),
                    _ => None,
                };
                if let (Some(glint), true) = (glint, fx.rand() < 0.07) {
                    let a = fx.rand() * TAU;
                    let p = stands.transform_point3((Vec3::Y * model.hi * 0.7 + round(model.radius * 0.4, a)) * grown);
                    fx.twinkle(c.id, p, up * 0.7, glint, 0.2, 1.1);
                }
            }
        }

        if shaded.as_ref().is_none_or(|s| s.size < on_screen) {
            let to_sun = (sv.star_rel - at).normalize();
            // The map is laid where the camera looks, so shadows follow it round the world.
            let centre = globe(view, view.px * 0.5, sv.planets[i], planet.radius_m).unwrap_or(at);
            shaded = Some(Shaded { size: on_screen, run: runs.len() - 1, centre: centre.as_vec3(), unit: unit as f32, to_sun: to_sun.as_vec3(), sun: (frame.inverse() * to_sun).as_vec3() });
        }
        if on_screen < 55.0 {
            continue;
        }
        near = Some((c.id, to_eye, unit as f32));

        // The garrison: troops on the parade ground, ships overhead. In a battle, the
        // defenders still standing.
        let troops = match battle {
            Some(b) => shown(alive(&b.def_hp), true, 28),
            None => shown(|u| c.force[u as usize], true, 28),
        };
        for (k, &u) in troops.iter().enumerate() {
            queue.model(&base, base.unit(u), to_eye * parade(c, k), material(shader, c.owner, 0.0, 1.0, 1.0, 1.0), now + k as f32);
        }
        let ships = match battle {
            Some(b) => shown(alive(&b.def_hp), false, 14),
            None => shown(|u| c.force[u as usize], false, 14),
        };
        for (k, &u) in ships.iter().enumerate() {
            let (p, heading) = patrol(u, k, now);
            queue.model(&base, base.unit(u), to_eye * ship_matrix(p, heading, -0.3, 0.8), material(shader, c.owner, 0.0, 1.0, 1.0, 0.0), now);
            if working && k % 3 == (now * 8.0) as usize % 3 {
                let back = p - vec3(heading.sin(), 0.0, heading.cos()) * 0.6;
                fx.puff(c.id, back, Vec3::ZERO, [0.25, 0.7, 1.0], 0.12, 0.35);
            }
        }

        // Salvage: it streaks down, thumps in, then lies there under a pillar of light,
        // flickering as its time runs out.
        if let Some(s) = game.salvage.as_ref().filter(|s| s.at == c.id) {
            const DOWN: f32 = 0.9;
            let gold = [3.2, 2.0, 0.5];
            let stands = stand(c.site, s.spot);
            let age = (galaxy_sim::SALVAGE_SECS - s.left) as f32;
            base.salvage_at = stands.transform_point3(Vec3::Y * 0.5);
            if age < DOWN {
                let p = vec3(7.0, 16.0, 3.0) * (1.0 - (age / DOWN).powi(2));
                queue.model(&base, base.cache, to_eye * stands * Mat4::from_translation(p) * Mat4::from_scale(Vec3::splat(1.5)), material(shader, PLAYER, 0.0, 1.0, 1.0, 0.0), now);
                fx.puff(c.id, stands.transform_point3(p + Vec3::Y * 0.5), Vec3::ZERO, gold, 0.5, 0.45);
            } else {
                if age - dt < DOWN {
                    fx.blast(c.id, base.salvage_at, [1.0, 0.7, 0.2], 1.6);
                    for k in 0..12 {
                        let out = round(1.0, k as f32 / 12.0 * TAU + fx.rand());
                        let speed = 1.6 + fx.rand();
                        fx.puff(c.id, stands.transform_point3(out + Vec3::Y * 0.1), stands.transform_vector3(out * speed + Vec3::Y * 0.5), [0.5, 0.46, 0.4], 0.4, 0.8);
                    }
                    world.res_mut::<Cam>().shake = 0.35;
                    world.res_mut::<crate::audio::Audio>().cues.push("drop");
                }
                let t = age - DOWN;
                let settle = 1.0 + 0.3 * (-6.0 * t).exp() * (t * 20.0).cos();
                let going = s.left < 8.0 && (now * 10.0).sin() < 0.0;
                let lies = stands * Mat4::from_scale(vec3(1.5, 1.5 * settle, 1.5));
                queue.model(&base, base.cache, to_eye * lies, material(shader, PLAYER, 0.0, 1.0, if going { 0.5 } else { 1.0 }, 1.0), now * 3.0);
                if working && !going {
                    fx.beam(c.id, base.salvage_at, stands.transform_point3(Vec3::Y * 11.0), gold, 5.0, 0.24);
                    let out = round(0.5 * fx.rand(), fx.rand() * TAU);
                    fx.sparks(c.id, stands.transform_point3(out + Vec3::Y * 0.8), gold, 1, 1.4);
                }
                if (now % 1.3) < dt {
                    fx.ring(c.id, stands.transform_point3(Vec3::Y * 0.08), gold, 0.5, 0.9);
                }
            }
            // Where it is in the picture, if it is on this side of the world.
            let (e, up) = ((to_eye * stands).transform_point3(Vec3::Y * 0.6), (to_eye * stands).transform_vector3(Vec3::Y));
            let clip = sv.vp * e.extend(1.0);
            if clip.w > 1e-6 && up.dot(-e) > 0.0 {
                base.salvage = Some(vec2((clip.x / clip.w * 0.5 + 0.5) * view.px.x, (0.5 - clip.y / clip.w * 0.5) * view.px.y));
            }
        }

        // The air of the place, round whatever has been built: petals by day and fireflies
        // by night on a green world, spray on an ocean, snow, embers, spores, dust.
        if working && battle.is_none() {
            if c.working(B::Special) > 0 && c.kind == 4 && fx.rand() < 0.5 {
                fx.sparks(c.id, place(c, B::Special).transform_point3(vec3(-0.5, 2.5, -0.3)), [3.0, 1.0, 0.2], 1, 1.0);
            }
            let lit = (frame * DVec3::Y).dot((sv.star_rel - at).normalize()) > 0.05;
            let built: Vec<B> = BUILDINGS.into_iter().filter(|b| c.level(*b) > 0 && *b != B::Bastion).collect();
            for _ in 0..3 {
                let Some(&b) = built.get((fx.rand() * built.len() as f32) as usize) else { break };
                let stands = place(c, b);
                let (a, r, h) = (fx.rand() * TAU, 0.4 + 2.8 * fx.rand(), 0.15 + 2.4 * fx.rand());
                let p = stands.transform_point3(round(r, a) + Vec3::Y * h);
                let (up, wind) = (stands.transform_vector3(Vec3::Y), stands.transform_vector3(vec3(0.25, 0.0, 0.1)));
                match (c.kind, lit) {
                    (0, true) => fx.mote(c.id, p, wind, [2.2, 1.1, 1.5], 0.06, 0.12, crate::fx::PETAL),
                    (0 | 1, false) => fx.mote(c.id, p, up * 0.05, [1.5, 2.0, 0.5], 0.04, 0.0, crate::fx::DOT),
                    (1, true) => fx.mote(c.id, p, wind + up * 0.1, [0.9, 1.5, 2.0], 0.035, 0.0, crate::fx::DOT),
                    (2, _) => fx.mote(c.id, p, wind * 2.0, [1.6, 1.1, 0.5], 0.035, 0.0, crate::fx::DOT),
                    (3, _) => fx.mote(c.id, p + up, wind, [1.6, 1.8, 2.0], 0.04, 0.5, crate::fx::DOT),
                    (4, _) => fx.ember(c.id, p - up * (h * 0.8), up),
                    (5, _) => fx.mote(c.id, p, up * 0.15, [0.9, 2.2, 0.6], 0.045, 0.0, crate::fx::DOT),
                    _ => fx.twinkle(c.id, p, Vec3::ZERO, [1.2, 1.3, 1.6], 0.12, 1.4),
                }
            }
        }

        if let Some(b) = battle {
            fight(&mut fx, &mut queue, &base, shader, to_eye, c, b, now, firing);
        }
        react(&mut fx, &mut base, world, c, battle, &sim.events, now);
    }

    let colonies_end = queue.solid.len();

    // What the pointer is over on the world in focus.
    let focus = world.res::<Cam>().focus;
    let pointed = (focus.kind == PLANET).then_some(focus.planet as usize).filter(|i| *i < sv.planets.len()).and_then(|i| {
        let hit = globe(view, cursor, sv.planets[i], sv.sys.planets[i].radius_m)?;
        let on = sv.sys.planet_frame(i, view.t).inverse() * (hit - sv.planets[i]).normalize();
        Some((i, [on.x as f32, on.y as f32, on.z as f32]))
    });
    base.ground = pointed.map(|(i, on)| (i as u32, on));
    base.looked = (focus.kind == PLANET).then_some(focus.planet as usize).filter(|i| *i < sv.planets.len()).and_then(|i| {
        let hit = globe(view, view.px * 0.5, sv.planets[i], sv.sys.planets[i].radius_m)?;
        let on = sv.sys.planet_frame(i, view.t).inverse() * (hit - sv.planets[i]).normalize();
        Some((i as u32, [on.x as f32, on.y as f32, on.z as f32]))
    });

    // A building being carried to its place hangs over the ground under the pointer. It
    // swings after the pointer on a spring and leans into its own speed.
    let mut hud_state = world.res_mut::<hud::Hud>();
    let mut carried = false;
    if let Some(p) = hud_state.placing.as_mut() {
        p.spot = None;
        let colony = game.colony(p.at).filter(|c| Some(c.id.sys as usize) == sv.index);
        if let (Some(c), Some((i, on))) = (colony, pointed.filter(|x| x.0 == p.at.planet as usize)) {
            let ok = game.can_place(p.at, on);
            p.spot = Some((on, ok));
            carried = true;
            let planet = &sv.sys.planets[i];
            let frame = sv.sys.planet_frame(i, view.t) * DQuat::from_rotation_arc(DVec3::Y, site(c.site));
            let to_eye = gfx::placed(sv.planets[i] + frame * DVec3::Y * planet.radius_m, frame, planet.radius_m * PAD / 10.0);
            let goal = stand(c.site, on);
            let (to, up) = (goal.w_axis.truncate(), goal.y_axis.truncate());
            let (mut at, mut vel) = base.carry.unwrap_or((to, Vec3::ZERO));
            vel += ((to - at) * 260.0 - vel * 19.0) * dt;
            at += vel * dt;
            base.carry = Some((at, vel));
            let lean = Quat::from_axis_angle(up.cross(vel).normalize_or(Vec3::X), (vel.length() * 0.045).min(0.55));
            let hover = 0.8 + 0.1 * (now * 5.0).sin();
            let held = Mat4::from_translation(at + up * hover) * Mat4::from_quat(lean * Quat::from_rotation_arc(Vec3::Y, up));
            let dim = if ok.is_ok() { 1.0 } else { 0.3 };
            queue.model(&base, base.building(p.b, c.kind), to_eye * held, material(shader, PLAYER, 0.0, 1.0, dim, 1.0), now);
            queue.model(&base, base.plot, to_eye * goal, material(shader, PLAYER, 0.0, 1.0, dim, 1.0), now);
            // The ground it would take: green where it can stand, red where it cannot.
            let mut cmd = MeshCmd::new(sphere, to_eye * goal * Mat4::from_scale(vec3(2.1, 0.06, 2.1)));
            let mut m = Material::new(shield_shader);
            m.params[0] = if ok.is_ok() { [0.25, 1.0, 0.45, 1.0] } else { [1.0, 0.2, 0.16, 1.0] };
            m.params[1] = [0.55 + 0.25 * (now * 5.0).sin(), now, 1.0, 0.0];
            cmd.material = m;
            cmd.blend = MeshBlend::Premultiplied;
            cmd.depth_write = false;
            cmd.cull = Cull::None;
            domes.push(cmd);
        }
    }
    if !carried {
        base.carry = None;
    }
    drop(hud_state);

    // Drop pods on their way down.
    for pod in &mut base.pods {
        pod.age += dt;
    }
    let mut landed = Vec::new();
    base.pods.retain(|p| {
        if p.age >= 0.8 {
            landed.push((p.at, p.to));
        }
        p.age < 0.8
    });
    for (at, to) in landed {
        fx.ring(at, to + Vec3::Y * 0.05, [1.2, 0.9, 0.6], 0.25, 0.5);
        fx.sparks(at, to, [2.0, 1.4, 0.7], 5, 2.0);
    }
    if let Some((id, to_eye, _)) = near {
        for pod in base.pods.iter().filter(|p| p.at == id) {
            let k = pod.age / 0.8;
            let p = pod.from.lerp(pod.to, k * k);
            queue.model(&base, base.pod, to_eye * Mat4::from_translation(p) * Mat4::from_scale(Vec3::splat(1.2)), material(shader, pod.owner, 0.0, 1.0, 1.0, 0.0), now);
            if working {
                fx.puff(id, p + Vec3::Y * 0.5, Vec3::Y, [2.0, 1.1, 0.4], 0.2, 0.3);
            }
        }
    }

    let (trail, marks) = fleets(&mut queue, &base, game, world, view, &sv.vp, sv.sys.plane * DVec3::Y, 3.0 * M_PER_LY, shader, now);
    base.fleets = marks;
    // The shadow map: everything of that colony again, as its sun sees it, depth alone.
    let mut sun_view = None;
    if let Some(s) = shaded {
        let run = runs[s.run]..runs.get(s.run + 1).copied().unwrap_or(colonies_end);
        let reach = SHADOW_SPAN * 0.5 * s.unit;
        let up = if s.to_sun.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let to_map = orthographic(-reach, reach, -reach, reach, 4.0 * reach, 0.0) * look_to_mat4(s.centre + s.to_sun * 2.0 * reach, -s.to_sun, up);
        let mut v = View3::new(SHADOW, to_map, Vec3::ZERO);
        for k in run {
            let cmd = &mut queue.solid[k];
            if cmd.material.params[2][3] == 1.0 {
                cmd.material.params[2][3] = 2.0;
            }
            let mut thrown = cmd.clone();
            thrown.material = Material::new(depth_shader);
            thrown.material.params = cmd.material.params;
            thrown.color_write = false;
            v.meshes.push(thrown);
        }
        sun_view = Some(v);
        scene.numbers.resize(8, [0.0; 4]);
        scene.numbers[7] = [0.0, SHADOW_SIZE as f32, SHADOW_SPAN * s.unit / SHADOW_SIZE as f32, 0.0];
        scene.numbers.push([s.sun.x, s.sun.y, s.sun.z, 0.0]);
        scene.numbers.extend(to_map.to_cols_array_2d());
        scene.image = MeshImage { layer: Some(SHADOW), depth: true, ..Default::default() };
    }
    queue.into(&mut scene);
    scene.meshes.extend(domes);
    drop(fx);
    drop(base);
    drop(sim);
    if let Some(v) = sun_view {
        ctx.draw.offscreen(SHADOW, [SHADOW_SIZE; 2]);
        ctx.draw.view3(v);
    }
    ctx.draw.view3(scene);
    trails(ctx, trail);
    if let Some((id, to_eye, unit)) = near {
        crate::fx::draw(ctx, view, id, &to_eye, &sv.vp, unit);
    }
}

/// A battle at colony `c`: the attackers on station or ashore, and the shots between the
/// two sides.
#[allow(clippy::too_many_arguments)]
fn fight(fx: &mut Fx, queue: &mut Queue, base: &Base, shader: Shader, to_eye: Mat4, c: &Colony, b: &Battle, now: f32, firing: bool) {
    let ships = shown(alive(&b.atk_hp), false, 14);
    let mut muzzles = Vec::new();
    for (k, &u) in ships.iter().enumerate() {
        let (p, heading) = station(k, ships.len(), now);
        queue.model(base, base.unit(u), to_eye * ship_matrix(p, heading, 0.0, 0.8), material(shader, b.attacker, 0.0, 1.0, 1.0, 0.0), now);
        muzzles.push(p);
    }
    let ashore = if b.phase == Phase::Ground { shown(alive(&b.atk_hp), true, 24) } else { Vec::new() };
    for (k, &u) in ashore.iter().enumerate() {
        let p = beachhead(k, ashore.len());
        queue.model(base, base.unit(u), to_eye * facing(p, true), material(shader, b.attacker, 0.0, 1.0, 1.0, 1.0), now + k as f32);
    }
    if !firing {
        return;
    }
    let (theirs, ours) = (hud::faction_light(b.attacker), hud::faction_light(c.owner));
    let lit = |c: [f32; 3]| [c[0] * 1.6 + 0.2, c[1] * 1.6 + 0.2, c[2] * 1.6 + 0.2];
    let pick = |fx: &mut Fx, n: usize| (fx.rand() * n as f32) as usize % n.max(1);
    if b.phase == Phase::Space {
        // Ships trade fire with the ships, the Bastion and the Battery; a shield takes it all.
        let defenders = shown(alive(&b.def_hp), false, 14);
        let mut targets: Vec<Vec3> = defenders.iter().enumerate().map(|(k, &u)| patrol(u, k, now).0).collect();
        if b.structs[2] > 0.0 {
            targets.push(above(c, B::Bastion, 0.0));
        }
        if b.structs[1] > 0.0 {
            targets.push(above(c, B::Battery, 1.0));
        }
        if muzzles.is_empty() || targets.is_empty() {
            return;
        }
        let from = muzzles[pick(fx, muzzles.len())];
        let mut to = targets[pick(fx, targets.len())];
        if b.shield > 0.0 {
            to = from + (to - from) * ((from.length() - 10.8) / (from - to).length()).clamp(0.2, 1.0);
        }
        fx.beam(c.id, from, to, lit(theirs), 2.6, 0.16);
        fx.sparks(c.id, to, lit(theirs), 4, 1.8);
        let back = muzzles[pick(fx, muzzles.len())];
        let hit = targets[pick(fx, targets.len())];
        fx.beam(c.id, hit, back, lit(ours), 2.6, 0.16);
        fx.sparks(c.id, back, lit(ours), 4, 1.8);
        // The Railgun: one heavy shot now and then that goes clean through.
        if b.structs[RAIL] > 0.0 && fx.rand() < 0.22 {
            let from = above(c, B::Rail, 1.2);
            let to = from + (back - from) * 1.5;
            fx.beam(c.id, from, to, [1.4, 3.4, 4.6], 7.0, 0.32);
            fx.ring(c.id, back, [1.0, 2.6, 3.4], 0.7, 0.45);
            fx.sparks(c.id, back, [1.4, 3.4, 4.6], 12, 3.2);
        }
    } else {
        // Troops against the garrison and the Turret; bombers overhead join in.
        let defenders = shown(alive(&b.def_hp), true, 28);
        let mut targets: Vec<Vec3> = (0..defenders.len()).map(|k| parade(c, k).transform_point3(Vec3::Y * 0.3)).collect();
        if b.structs[0] > 0.0 {
            targets.push(above(c, B::Turret, 0.9));
        }
        if targets.is_empty() {
            targets.push(Vec3::Y * 1.2);
        }
        if ashore.is_empty() {
            return;
        }
        for _ in 0..2 {
            let from = beachhead(pick(fx, ashore.len()), ashore.len()) + Vec3::Y * 0.35;
            let to = targets[pick(fx, targets.len())];
            fx.beam(c.id, from, to, lit(theirs), 2.0, 0.12);
            let (hit, back) = (targets[pick(fx, targets.len())], beachhead(pick(fx, ashore.len()), ashore.len()) + Vec3::Y * 0.35);
            fx.beam(c.id, hit, back, lit(ours), 2.0, 0.12);
            fx.sparks(c.id, to, [2.0, 1.4, 0.8], 3, 1.4);
            fx.sparks(c.id, back, [2.0, 1.4, 0.8], 2, 1.4);
        }
        // The Arc Tower: lightning that forks to the squads ashore.
        if b.structs[ARC] > 0.0 {
            let mut a = above(c, B::Arc, 2.4);
            let to = beachhead(pick(fx, ashore.len()), ashore.len()) + Vec3::Y * 0.3;
            let from = a;
            for k in 1..=5 {
                let mut p = from.lerp(to, k as f32 / 5.0);
                if k < 5 {
                    p += vec3(fx.rand() - 0.5, fx.rand() - 0.5, fx.rand() - 0.5) * 0.9;
                }
                fx.beam(c.id, a, p, [2.4, 1.5, 4.4], 3.2, 0.1);
                a = p;
            }
            fx.sparks(c.id, to, [2.4, 1.5, 4.4], 5, 2.0);
        }
        // The Frost Tower: a cold mist over the beachhead.
        if b.structs[FROST] > 0.0 {
            let p = beachhead(pick(fx, ashore.len()), ashore.len()) + Vec3::Y * 0.4;
            fx.puff(c.id, p, Vec3::Y * 0.25, [0.5, 1.5, 2.2], 0.55, 1.0);
        }
        // The Repair Bay: a green beam to whoever it is mending.
        if b.structs[REPAIR] > 0.0 && fx.rand() < 0.3 {
            let to = targets[pick(fx, targets.len())];
            fx.beam(c.id, above(c, B::Repair, 1.2), to, [0.4, 2.6, 1.0], 1.8, 0.28);
            fx.ring(c.id, to, [0.3, 2.0, 0.8], 0.3, 0.5);
        }
    }
}

/// What this frame's events look like at colony `c`.
fn react(fx: &mut Fx, base: &mut Base, world: &World, c: &Colony, battle: Option<&Battle>, events: &[Event], now: f32) {
    let colour = hud::faction_light(c.owner);
    let bright = [colour[0] * 2.0 + 0.3, colour[1] * 2.0 + 0.3, colour[2] * 2.0 + 0.3];
    let mut shake = 0.0f32;
    for e in events {
        match *e {
            Event::Placed { at, b } if at == c.id => base.drops.push((at, b, 0.0)),
            Event::Salvaged { at, .. } if at == c.id => {
                let gold = [3.2, 2.0, 0.5];
                fx.ring(at, base.salvage_at, gold, 0.6, 0.5);
                fx.sparks(at, base.salvage_at, gold, 46, 5.0);
                fx.puff(at, base.salvage_at, Vec3::Y, [3.0, 2.4, 1.2], 1.4, 0.3);
                fx.confetti(at, base.salvage_at, Vec3::Y, 24);
                for _ in 0..3 {
                    let out = fx.spray() * 1.5 + Vec3::Y * 2.5;
                    fx.firework(at, base.salvage_at + out, gold, 0.9);
                }
            }
            Event::Built { at, b, .. } if at == c.id => {
                // Done: it flashes, and the colony lets off fireworks over it.
                base.pops.push((at, b, 0.0));
                let up = place(c, b).transform_vector3(Vec3::Y);
                fx.ring(at, above(c, b, 0.1), bright, 0.5, 0.6);
                fx.sparks(at, above(c, b, 1.2), bright, 16, 3.0);
                fx.confetti(at, above(c, b, 1.6), up, 30);
                fx.hearts(at, above(c, b, 1.8), up, 3);
                fx.fireworks(at, above(c, b, 2.4), up, 4);
            }
            Event::Trained { at, u } if at == c.id => {
                let p = if u.def().ground { above(c, muster(c), 0.0) + Vec3::Y * 0.1 } else { above(c, B::Shipyard, 1.0) };
                fx.ring(at, p + Vec3::Y * 0.1, bright, 0.25, 0.4);
                for _ in 0..5 {
                    let out = fx.spray() * 0.5;
                    fx.twinkle(at, p + out + Vec3::Y * 0.5, Vec3::Y * 0.5, bright, 0.18, 0.9);
                }
            }
            Event::Goal { .. } | Event::Victory if c.owner == PLAYER && c.level(B::Command) > 0 => {
                let up = place(c, B::Command).transform_vector3(Vec3::Y);
                fx.fireworks(c.id, above(c, B::Command, 4.0), up, if matches!(e, Event::Victory) { 14 } else { 6 });
                fx.confetti(c.id, above(c, B::Command, 3.0), up, 40);
            }
            Event::Landing { at } if at == c.id => {
                let Some(b) = battle else { continue };
                let ashore = shown(alive(&b.atk_hp), true, 24);
                let ships = shown(alive(&b.atk_hp), false, 14).len().max(1);
                for k in 0..ashore.len().min(10) {
                    let from = station(k % ships, ships, now).0;
                    base.pods.push(Pod { at, from, to: beachhead(k, ashore.len()), age: -(k as f32) * 0.06, owner: b.attacker });
                }
                shake = shake.max(0.25);
            }
            Event::Fell { at, attacker, unit, structure } if at == c.id => {
                let side = if attacker { battle.map_or(c.owner, |b| b.attacker) } else { c.owner };
                let colour = hud::faction_light(side);
                if let Some(b) = structure {
                    fx.blast(at, above(c, b, 0.8), colour, 2.6);
                    shake = shake.max(0.7);
                } else if let Some(u) = unit {
                    let k = (fx.rand() * 12.0) as usize;
                    let p = match (attacker, u.def().ground) {
                        (true, true) => beachhead(k, 12) + Vec3::Y * 0.3,
                        (true, false) => station(k, 12, now).0,
                        (false, true) => parade(c, k).transform_point3(Vec3::Y * 0.3),
                        (false, false) => patrol(u, k, now).0,
                    };
                    let size = (u.def().hp as f32 / 120.0).sqrt().clamp(0.5, 3.0);
                    fx.blast(at, p, colour, size);
                    shake = shake.max(0.12 * size);
                }
            }
            Event::BattleEnded { at, attacker, outcome, .. } if at == c.id => {
                if outcome == Outcome::Conquered {
                    // The new colours go up over the colony.
                    let colour = hud::faction_light(attacker);
                    for k in 0..7 {
                        let p = round(3.0 + 3.5 * fx.rand(), k as f32) + Vec3::Y * (3.0 + 4.0 * fx.rand());
                        fx.blast(at, p, colour, 1.4);
                    }
                    fx.fireworks(at, Vec3::Y * 3.0, Vec3::Y, 8);
                    fx.ring(at, Vec3::Y * 0.2, [colour[0] * 3.0, colour[1] * 3.0, colour[2] * 3.0], 2.0, 1.2);
                    shake = shake.max(0.5);
                }
            }
            Event::Launched { fleet } => {
                if world.res::<Sim>().game().fleet(fleet).is_some_and(|f| f.from == c.id) {
                    fx.ring(c.id, above(c, B::Shipyard, 0.3), bright, 0.6, 0.7);
                    fx.sparks(c.id, above(c, B::Shipyard, 1.0), [0.5, 1.6, 2.4], 14, 3.0);
                    fx.confetti(c.id, above(c, B::Shipyard, 1.2), place(c, B::Shipyard).transform_vector3(Vec3::Y), 18);
                }
            }
            _ => {}
        }
    }
    if shake > 0.0 {
        let mut cam = world.res_mut::<Cam>();
        cam.shake = cam.shake.max(shake);
    }
}

/// Where a fleet is when it has flown `k` of its way, as metres from the eye.
fn on_route(f: &Fleet, k: f64, a: DVec3, b: DVec3, lift: DVec3) -> DVec3 {
    let leg = b - a;
    let total = leg.length();
    if f.from.sys == f.to.sys {
        let s = k * k * (3.0 - 2.0 * k);
        return a + leg * s + lift * ((std::f64::consts::PI * s).sin() * 0.14 * total);
    }
    // Between systems: ease out of the one and into the other, cruise between.
    let edge = (12.0 * UNIT_M).min(total * 0.2);
    let ramp = 0.14;
    let d = if k < ramp {
        edge * (k / ramp).powi(2)
    } else if k > 1.0 - ramp {
        total - edge * ((1.0 - k) / ramp).powi(2)
    } else {
        edge + (total - 2.0 * edge) * (k - ramp) / (1.0 - 2.0 * ramp)
    };
    a + leg / total.max(1.0) * d
}

/// Fleets in flight within `reach` metres: a few of each fleet's ships in formation, never
/// smaller than a few pixels, with a trail behind. Returns the trails and where each fleet is
/// on screen.
#[allow(clippy::too_many_arguments)]
fn fleets(
    queue: &mut Queue,
    base: &Base,
    game: &galaxy_sim::Game,
    world: &World,
    view: &View,
    vp: &Mat4,
    lift: DVec3,
    reach: f64,
    shader: Shader,
    now: f32,
) -> (Trail, Vec<(u32, Vec2)>) {
    let (mut verts, mut indices, mut marks) = (Vec::new(), Vec::new(), Vec::new());
    let mut uni = world.res_mut::<Universe>();
    for f in game.fleets.iter().filter(|f| !f.fighting) {
        let place = |uni: &mut Universe, p: Pid| uni.place(&Focus::planet(game.map.systems[p.sys as usize].star, p.planet as usize), view.t).minus(&view.eye);
        let (a, b) = (place(&mut uni, f.from), place(&mut uni, f.to));
        let k = f.progress();
        let at = on_route(f, k, a, b, lift);
        if at.length() > reach {
            continue;
        }
        if let Some(px) = view.to_screen(at) {
            marks.push((f.id, px));
        }
        let ahead = (on_route(f, (k + 0.01).min(1.0), a, b, lift) - on_route(f, (k - 0.01).max(0.0), a, b, lift)).normalize_or(DVec3::Z);
        // A ship is about a hundredth of the orrery's unit long, and never under a few pixels.
        let scale = (0.012 * UNIT_M).max(at.length() * 7.0 / view.px_per_rad() as f64);
        let turn = DQuat::from_rotation_arc(DVec3::Z, ahead);
        let ships = shown(|u| f.force[u as usize], false, 5);
        for (i, &u) in ships.iter().enumerate() {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let row = i.div_ceil(2) as f64;
            let wobble = ((now + i as f32) * 1.3).sin() as f64 * 0.08;
            let local = DVec3::new(side * row * 1.5, wobble, -row * 1.3);
            queue.model(base, base.unit(u), gfx::placed(at + turn * local * scale, turn, scale), material(shader, f.owner, 0.0, 1.0, 1.0, 0.0), now);
        }
        let tail: Vec<[f32; 3]> = (0..=14).map(|s| on_route(f, (k - 0.22 * s as f64 / 14.0).max(0.0), a, b, lift).as_vec3().to_array()).collect();
        let c = hud::faction_light(f.owner);
        let glow = if f.mission == Mission::Return { 0.5 } else { 1.0 };
        lines::ribbon(&tail, [c[0], c[1], c[2], 1.0], |s| glow * (1.0 - s as f32 / 14.0).powi(2), &vp.to_cols_array(), [view.px.x, view.px.y], 1.6, &mut verts, &mut indices);
    }
    ((verts, indices), marks)
}

type Trail = (Vec<[f32; 12]>, Vec<u32>);

fn trails(ctx: &mut Ctx, (verts, indices): Trail) {
    if indices.is_empty() {
        return;
    }
    let mesh = ctx.host.make_mesh("ig/trails", gfx::as_vertices(&verts), &indices);
    let mut v = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    v.keep_depth = true;
    let mut cmd = gfx::fullscreen_cmd(mesh, Material::new(ctx.shader("shaders/line.wgsl")));
    cmd.blend = MeshBlend::Additive;
    cmd.depth_test = true;
    v.meshes.push(cmd);
    ctx.draw.view3(v);
}

/// Fleets alone, for the cluster map, where no system is in view.
pub fn far(ctx: &mut Ctx, view: &View) {
    ensure(ctx);
    let world = ctx.world;
    let shader = ctx.shader("shaders/model.wgsl");
    let vp = view.view_projection((view.dist * 0.01) as f32);
    let mut scene = View3::new(SCENE, vp, Vec3::ZERO);
    scene.keep_depth = true;
    // Lit from over the camera's shoulder, by a light far enough off to be the same everywhere.
    let light = (view.up - view.right * 0.6 - view.fwd * 0.5) * 3.0e18;
    scene.numbers = gfx::camera_rows(view, ctx.time, 1.0);
    scene.numbers.extend([[light.x, light.y, light.z, 0.0], [1.0; 4], [0.0; 4]]);
    let sim = world.res::<Sim>();
    let mut base = world.res_mut::<Base>();
    let mut queue = Queue::default();
    let (trail, marks) = fleets(&mut queue, &base, sim.game(), world, view, &vp, DVec3::Y, f64::MAX, shader, ctx.time);
    queue.into(&mut scene);
    base.fleets = marks;
    drop(base);
    drop(sim);
    ctx.draw.view3(scene);
    trails(ctx, trail);
}

/// A model to show in the interface, fitted to `rect`.
pub struct Thumb {
    pub model: Model,
    pub rect: Rect,
    pub owner: u8,
    /// 1 full colour; less for something not yet available.
    pub dim: f32,
    /// Turned this far round, radians.
    pub turn: f32,
}

/// Draws thumbnails on the interface layer, under its text.
pub fn thumbs(ctx: &mut Ctx, list: &[Thumb]) {
    if list.is_empty() {
        return;
    }
    let shader = ctx.shader("shaders/model.wgsl");
    let w = ctx.view(UI).x;
    let x0 = (1920.0 - w) * 0.5;
    // Interface units straight to clip space, nearer the viewer for larger z.
    let ortho = Mat4::from_cols_array(&[2.0 / w, 0.0, 0.0, 0.0, 0.0, -2.0 / 1080.0, 0.0, 0.0, 0.0, 0.0, 1.0 / 4000.0, 0.0, -1.0 - 2.0 * x0 / w, 1.0, 0.5, 1.0]);
    let mut v = View3::new(UI, ortho, Vec3::ZERO);
    v.numbers = vec![[0.0, 0.0, 0.0, ctx.time], [0.0; 4], [0.0; 4], [0.0, 0.0, 0.0, 1.0], [0.0; 4], [-0.5, -0.75, 0.6, 0.0], [1.0; 4], [1.0, 0.0, 0.0, 0.0]];
    let base = ctx.world.res::<Base>();
    let mut queue = Queue { mirrored: true, ..Queue::default() };
    for t in list {
        let m = t.model;
        let height = (m.hi - m.lo).max(0.1);
        let fit = (t.rect.h * 0.78 / height).min(t.rect.w * 0.42 / m.radius.max(0.1));
        let c = t.rect.center();
        // Seen from a little above; the model's up is the screen's, which runs the other way.
        let local = Mat4::from_translation(vec3(c.x, c.y + t.rect.h * 0.06, 0.0))
            * Mat4::from_scale(vec3(fit, -fit, fit))
            * Mat4::from_rotation_x(0.42)
            * Mat4::from_rotation_y(t.turn)
            * Mat4::from_translation(vec3(0.0, -(m.lo + m.hi) * 0.5, 0.0));
        queue.model(&base, m, local, material(shader, t.owner, 0.0, 1.0, t.dim, 0.0), ctx.time);
    }
    drop(base);
    queue.into(&mut v);
    ctx.draw.view3(v);
}
