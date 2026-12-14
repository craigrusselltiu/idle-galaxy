//! Colonies as you see them: a foundation on the planet with its buildings, its garrison on
//! the parade ground, its ships circling overhead, and whatever battle is being fought there.
//! Fleets in flight are drawn here too, and the thumbnails the interface shows of every model.
//!
//! How much of a colony is drawn follows how large it is on screen: from far off only its
//! foundation, nearer its buildings, and close in its people, ships and sparks.

use crate::bodies::{Bodies, SystemView};
use crate::cam::{Cam, View};
use crate::fx::Fx;
use crate::state::Sim;
use crate::universe::{Focus, Universe};
use crate::{gfx, hud, SCENE, UI};
use fowlr::glam::{DQuat, DVec3, Mat4};
use fowlr::prelude::*;
use fowlr::{Cull, Mesh, MeshBlend, MeshCmd, View3};
use galaxy_core::lines;
use galaxy_core::models;
use galaxy_core::system::UNIT_M;
use galaxy_core::units::M_PER_LY;
use galaxy_sim::{Battle, Colony, Event, Fleet, Mission, Outcome, Phase, Pid, B, BUILDINGS, N_B, N_U, U, UNITS};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A colony's foundation is this fraction of its planet's radius across, and ten units.
const PAD: f64 = 0.16;
/// The side of the pad attackers come in over, radians round it.
const ASSAULT: f32 = 3.3;

/// A made model and its size, for fitting it in a thumbnail.
#[derive(Clone, Copy, Default)]
pub struct Model {
    pub mesh: Mesh,
    pub lo: f32,
    pub hi: f32,
    pub radius: f32,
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
    pad: Mesh,
    #[fowlr(skip)]
    pod: Mesh,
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
    let mut make = |name: String, (v, i): models::Mesh| {
        let (mut lo, mut hi, mut radius) = (f32::MAX, f32::MIN, 0.0f32);
        for p in &v {
            lo = lo.min(p[1]);
            hi = hi.max(p[1]);
            radius = radius.max(p[0].hypot(p[2]));
        }
        Model { mesh: ctx.host.make_mesh(&name, gfx::as_vertices(&v), &i), lo, hi, radius }
    };
    let mut buildings: Vec<Model> = (0..N_B - 1).map(|b| make(format!("ig/building-{b}"), models::building(b, 0))).collect();
    buildings.extend((0..galaxy_sim::KINDS).map(|k| make(format!("ig/special-{k}"), models::building(N_B - 1, k))));
    let units = (0..N_U).map(|u| make(format!("ig/unit-{u}"), models::unit(u))).collect();
    let pad = make("ig/pad".into(), models::pad()).mesh;
    let pod = make("ig/pod".into(), models::pod()).mesh;
    let mut base = ctx.world.res_mut::<Base>();
    base.buildings = buildings;
    base.units = units;
    base.pad = pad;
    base.pod = pod;
}

fn round(r: f32, a: f32) -> Vec3 {
    vec3(r * a.cos(), 0.0, r * a.sin())
}

/// Where each building stands on the pad.
fn slot(b: B) -> Vec3 {
    let sixth = TAU / 6.0;
    match b {
        B::Command => Vec3::ZERO,
        B::Mine => round(4.0, 0.0),
        B::Biodome => round(4.0, sixth),
        B::Skimmer => round(4.0, 2.0 * sixth),
        B::Reactor => round(4.0, 3.0 * sixth),
        B::Depot => round(4.0, 4.0 * sixth),
        B::Special => round(4.0, 5.0 * sixth),
        B::Barracks => round(7.4, 0.5 * sixth),
        B::Shipyard => round(7.4, 1.5 * sixth),
        B::Turret => round(7.4, 2.5 * sixth),
        B::Shield => round(7.4, 3.5 * sixth),
        B::Battery => round(7.4, 4.5 * sixth),
        // The Bastion hangs over the colony.
        B::Bastion => vec3(0.0, 9.5, 0.0),
    }
}

/// Turns a model at `p` on the pad to face outward (or inward).
fn facing(p: Vec3, inward: bool) -> Mat4 {
    let a = FRAC_PI_2 - p.z.atan2(p.x) + if inward { std::f32::consts::PI } else { 0.0 };
    Mat4::from_translation(p) * Mat4::from_rotation_y(a)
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

/// Where the garrison's `i`th soldier stands.
fn parade(i: usize) -> Mat4 {
    let centre = round(7.3, 5.5 * TAU / 6.0);
    let (col, row) = ((i % 7) as f32 - 3.0, (i / 7) as f32 - 1.5);
    let out = centre.normalize();
    let side = vec3(-out.z, 0.0, out.x);
    facing(centre + side * col * 0.62 + out * row * 0.62, false)
}

/// Where the garrison's `i`th ship flies at time `t`: (position, heading).
fn patrol(u: U, i: usize, t: f32) -> (Vec3, f32) {
    let big = matches!(u, U::Cruiser | U::Dreadnought);
    let (r, h, speed) = if big {
        (12.0 + (i % 2) as f32 * 1.8, 7.5 + (i % 3) as f32, 0.1)
    } else {
        (6.0 + (i % 4) as f32 * 0.9, 3.8 + (i % 3) as f32 * 0.7, 0.32 + (i % 5) as f32 * 0.03)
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
    round(8.9 - (i / per_row) as f32 * 0.7, a)
}

fn ship_matrix(p: Vec3, heading: f32, bank: f32, scale: f32) -> Mat4 {
    Mat4::from_translation(p) * Mat4::from_rotation_y(heading) * Mat4::from_rotation_z(bank) * Mat4::from_scale(Vec3::splat(scale))
}

fn material(shader: Shader, owner: u8, flash: f32, rise: f32, dim: f32) -> Material {
    let c = hud::faction_light(owner);
    let mut m = Material::new(shader);
    m.params[0] = [c[0], c[1], c[2], flash];
    m.params[1] = [rise, 1.0, dim, 0.0];
    m
}

pub fn draw(ctx: &mut Ctx, view: &View, sv: &SystemView) {
    ensure(ctx);
    let world = ctx.world;
    let dt = ctx.dt.min(0.05);
    let now = ctx.time;
    let shader = ctx.shader("shaders/model.wgsl");
    let shield_shader = ctx.shader("shaders/shield.wgsl");
    let sphere = world.res::<Bodies>().sphere;
    let sim = world.res::<Sim>();
    let game = sim.game();
    let mut base = world.res_mut::<Base>();
    let mut fx = world.res_mut::<Fx>();

    for p in &mut base.pops {
        p.2 += dt;
    }
    base.pops.retain(|p| p.2 < 0.6);
    base.work -= dt;
    base.fire -= dt;
    let (working, firing) = (base.work <= 0.0, base.fire <= 0.0);
    if working {
        base.work = 0.12;
    }
    if firing {
        base.fire = 0.07 + fx.rand() * 0.08;
    }

    let mut scene = View3::new(SCENE, sv.vp, Vec3::ZERO);
    scene.keep_depth = true;
    scene.numbers = sv.rows.clone();
    let mut domes = Vec::new();
    let mut near: Option<(Pid, Mat4, f32)> = None;

    for c in game.colonies.iter().filter(|c| Some(c.id.sys as usize) == sv.index) {
        let i = c.id.planet as usize;
        let Some(planet) = sv.sys.planets.get(i) else { continue };
        let frame = sv.sys.planet_frame(i, view.t) * DQuat::from_rotation_arc(DVec3::Y, sv.sys.site(i));
        let at = sv.planets[i] + frame * DVec3::Y * planet.radius_m;
        let unit = planet.radius_m * PAD / 10.0;
        let on_screen = (unit * 10.0 / at.length()) as f32 * view.px_per_rad();
        if on_screen < 2.0 {
            continue;
        }
        let to_eye = gfx::placed(at, frame, unit);
        let mut put = |mesh: Mesh, local: Mat4, m: Material| {
            let mut cmd = MeshCmd::new(mesh, to_eye * local);
            cmd.material = m;
            scene.meshes.push(cmd);
        };
        put(base.pad, Mat4::IDENTITY, material(shader, c.owner, 0.0, 1.0, 1.0));
        if on_screen < 12.0 {
            continue;
        }
        let battle = game.battle_at(c.id);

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
            let place = slot(b) + if b == B::Bastion { Vec3::Y * (now * 0.7).sin() * 0.15 } else { Vec3::ZERO };
            let spin = if b == B::Bastion { Mat4::from_rotation_y(now * 0.15) } else { Mat4::IDENTITY };
            let local = facing(place, false) * spin * Mat4::from_scale(Vec3::splat(grown * punch));
            // A new building rises from the ground; an upgrade is rebuilt from the waist up.
            let rise = work.map_or(1.0, |w| {
                let done = 1.0 - (w.left / w.total) as f32;
                if level == 0 { done } else { 0.35 + 0.65 * done }
            });
            let dim = if c.offline[b as usize] > 0.0 { 0.3 } else { 1.0 };
            put(model.mesh, local, material(shader, c.owner, pop.map_or(0.0, |age| (1.0 - age / 0.25).max(0.0)), rise, dim));
            if work.is_some() && working && on_screen > 55.0 {
                let edge = place + Vec3::Y * (model.lo + (model.hi - model.lo) * rise) * grown;
                let a = fx.rand() * TAU;
                let glint = hud::faction_light(c.owner);
                let out = model.radius * 0.6 * fx.rand();
                fx.sparks(c.id, edge + round(out, a), [glint[0] * 3.0, glint[1] * 3.0, glint[2] * 3.0], 2, 1.6);
            }
        }

        // The shield: a dome over everything, flaring when it soaks a hit.
        let strength = battle.map_or(c.shield, |b| b.shield);
        let entry = base.shields.entry(c.id).or_insert((strength, 0.0));
        if strength < entry.0 - 0.5 {
            entry.1 = 1.0;
        }
        *entry = (strength, (entry.1 - dt * 3.0).max(0.0));
        if c.shield_max() > 0.0 && strength > 0.0 {
            let mut cmd = MeshCmd::new(sphere, to_eye * Mat4::from_scale(Vec3::splat(10.8)));
            let colour = hud::faction_light(c.owner);
            let mut m = Material::new(shield_shader);
            m.params[0] = [colour[0], colour[1], colour[2], (strength / c.shield_max()) as f32];
            m.params[1] = [entry.1, now, 0.0, 0.0];
            cmd.material = m;
            cmd.blend = MeshBlend::Premultiplied;
            cmd.depth_write = false;
            cmd.cull = Cull::None;
            domes.push(cmd);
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
            put(base.unit(u).mesh, parade(k), material(shader, c.owner, 0.0, 1.0, 1.0));
        }
        let ships = match battle {
            Some(b) => shown(alive(&b.def_hp), false, 14),
            None => shown(|u| c.force[u as usize], false, 14),
        };
        for (k, &u) in ships.iter().enumerate() {
            let (p, heading) = patrol(u, k, now);
            put(base.unit(u).mesh, ship_matrix(p, heading, -0.3, 0.8), material(shader, c.owner, 0.0, 1.0, 1.0));
            if working && k % 3 == (now * 8.0) as usize % 3 {
                let back = p - vec3(heading.sin(), 0.0, heading.cos()) * 0.6;
                fx.puff(c.id, back, Vec3::ZERO, [0.25, 0.7, 1.0], 0.12, 0.35);
            }
        }

        // Chimneys and diggings give off a little light while they work.
        if working && battle.is_none() {
            if c.working(B::Mine) > 0 && fx.rand() < 0.2 {
                fx.puff(c.id, slot(B::Mine) + vec3(-0.45, 2.2, 0.0), Vec3::Y * 0.5, [0.9, 0.55, 0.2], 0.16, 0.9);
            }
            if c.working(B::Reactor) > 0 && fx.rand() < 0.25 {
                let a = fx.rand() * TAU;
                fx.sparks(c.id, slot(B::Reactor) + Vec3::Y * 1.0 + round(0.5, a), [0.4, 1.4, 2.0], 1, 0.8);
            }
            if c.working(B::Special) > 0 && c.kind == 4 && fx.rand() < 0.5 {
                fx.sparks(c.id, slot(B::Special) + vec3(-0.5, 2.5, -0.3), [3.0, 1.0, 0.2], 1, 1.0);
            }
        }

        if let Some(b) = battle {
            fight(&mut fx, &mut scene, &base, shader, to_eye, c, b, now, firing);
        }
        react(&mut fx, &mut base, world, c, battle, &sim.events, now);
    }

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
            let mut cmd = MeshCmd::new(base.pod, to_eye * Mat4::from_translation(p) * Mat4::from_scale(Vec3::splat(1.2)));
            cmd.material = material(shader, pod.owner, 0.0, 1.0, 1.0);
            scene.meshes.push(cmd);
            if working {
                fx.puff(id, p + Vec3::Y * 0.5, Vec3::Y, [2.0, 1.1, 0.4], 0.2, 0.3);
            }
        }
    }

    let (trail, marks) = fleets(&mut scene, &base, game, world, view, &sv.vp, sv.sys.plane * DVec3::Y, 3.0 * M_PER_LY, shader, now);
    base.fleets = marks;
    scene.meshes.extend(domes);
    drop(fx);
    drop(base);
    drop(sim);
    ctx.draw.view3(scene);
    trails(ctx, trail);
    if let Some((id, to_eye, unit)) = near {
        crate::fx::draw(ctx, view, id, &to_eye, &sv.vp, unit);
    }
}

/// A battle at colony `c`: the attackers on station or ashore, and the shots between the
/// two sides.
#[allow(clippy::too_many_arguments)]
fn fight(fx: &mut Fx, scene: &mut View3, base: &Base, shader: Shader, to_eye: Mat4, c: &Colony, b: &Battle, now: f32, firing: bool) {
    let ships = shown(alive(&b.atk_hp), false, 14);
    let mut muzzles = Vec::new();
    for (k, &u) in ships.iter().enumerate() {
        let (p, heading) = station(k, ships.len(), now);
        let mut cmd = MeshCmd::new(base.unit(u).mesh, to_eye * ship_matrix(p, heading, 0.0, 0.8));
        cmd.material = material(shader, b.attacker, 0.0, 1.0, 1.0);
        scene.meshes.push(cmd);
        muzzles.push(p);
    }
    let ashore = if b.phase == Phase::Ground { shown(alive(&b.atk_hp), true, 24) } else { Vec::new() };
    for (k, &u) in ashore.iter().enumerate() {
        let p = beachhead(k, ashore.len());
        let mut cmd = MeshCmd::new(base.unit(u).mesh, to_eye * facing(p, true));
        cmd.material = material(shader, b.attacker, 0.0, 1.0, 1.0);
        scene.meshes.push(cmd);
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
            targets.push(slot(B::Bastion));
        }
        if b.structs[1] > 0.0 {
            targets.push(slot(B::Battery) + Vec3::Y);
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
    } else {
        // Troops against the garrison and the Turret; bombers overhead join in.
        let defenders = shown(alive(&b.def_hp), true, 28);
        let mut targets: Vec<Vec3> = (0..defenders.len()).map(|k| parade(k).transform_point3(Vec3::Y * 0.3)).collect();
        if b.structs[0] > 0.0 {
            targets.push(slot(B::Turret) + Vec3::Y * 0.9);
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
    }
}

/// What this frame's events look like at colony `c`.
fn react(fx: &mut Fx, base: &mut Base, world: &World, c: &Colony, battle: Option<&Battle>, events: &[Event], now: f32) {
    let colour = hud::faction_light(c.owner);
    let bright = [colour[0] * 2.0 + 0.3, colour[1] * 2.0 + 0.3, colour[2] * 2.0 + 0.3];
    let mut shake = 0.0f32;
    for e in events {
        match *e {
            Event::Built { at, b, .. } if at == c.id => {
                base.pops.push((at, b, 0.0));
                fx.ring(at, slot(b) + Vec3::Y * 0.1, bright, 0.5, 0.6);
                fx.sparks(at, slot(b) + Vec3::Y * 1.2, bright, 16, 3.0);
            }
            Event::Trained { at, u } if at == c.id => {
                let p = if u.def().ground { round(7.3, 5.5 * TAU / 6.0) } else { slot(B::Shipyard) + Vec3::Y };
                fx.ring(at, p + Vec3::Y * 0.1, bright, 0.25, 0.4);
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
                    fx.blast(at, slot(b) + Vec3::Y * 0.8, colour, 2.6);
                    shake = shake.max(0.7);
                } else if let Some(u) = unit {
                    let k = (fx.rand() * 12.0) as usize;
                    let p = match (attacker, u.def().ground) {
                        (true, true) => beachhead(k, 12) + Vec3::Y * 0.3,
                        (true, false) => station(k, 12, now).0,
                        (false, true) => parade(k).transform_point3(Vec3::Y * 0.3),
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
                    fx.ring(at, Vec3::Y * 0.2, [colour[0] * 3.0, colour[1] * 3.0, colour[2] * 3.0], 2.0, 1.2);
                    shake = shake.max(0.5);
                }
            }
            Event::Launched { fleet } => {
                if world.res::<Sim>().game().fleet(fleet).is_some_and(|f| f.from == c.id) {
                    fx.ring(c.id, slot(B::Shipyard) + Vec3::Y * 0.3, bright, 0.6, 0.7);
                    fx.sparks(c.id, slot(B::Shipyard) + Vec3::Y, [0.5, 1.6, 2.4], 14, 3.0);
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
    scene: &mut View3,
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
            let mut cmd = MeshCmd::new(base.unit(u).mesh, gfx::placed(at + turn * local * scale, turn, scale));
            cmd.material = material(shader, f.owner, 0.0, 1.0, 1.0);
            scene.meshes.push(cmd);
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
    let (trail, marks) = fleets(&mut scene, &base, sim.game(), world, view, &vp, DVec3::Y, f64::MAX, shader, ctx.time);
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
    v.numbers = vec![[0.0; 4], [0.0; 4], [0.0; 4], [0.0, 0.0, 0.0, 1.0], [0.0; 4], [-0.5, -0.75, 0.6, 0.0], [1.0; 4], [1.0, 0.0, 0.0, 0.0]];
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
        let mut cmd = MeshCmd::new(m.mesh, local);
        cmd.material = material(shader, t.owner, 0.0, 1.0, t.dim);
        v.meshes.push(cmd);
    }
    ctx.draw.view3(v);
}
