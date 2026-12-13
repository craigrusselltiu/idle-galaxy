//! Stars near the eye, and the system the camera is in: its star as a burning sphere with a
//! corona, its planets, and their orbits.

use crate::cam::View;
use crate::pick::{Pick, Picks};
use crate::universe::{Focus, Universe, PLANET, STAR};
use crate::{gfx, SCENE};
use cosmos_core::billboard;
use cosmos_core::galaxy::GalaxyStar;
use cosmos_core::geometry;
use cosmos_core::lines;
use cosmos_core::star::{sector_of, sector_origin, StarClass};
use cosmos_core::system::PlanetKind;
use cosmos_core::units::{Place, M_PER_KLY};
use fowlr::glam::{DQuat, DVec3, Mat4, Quat};
use fowlr::prelude::*;
use fowlr::{Cull, Mesh, MeshBlend, MeshCmd, View3};

/// Outer edge of a planet's rings in planet radii; twin of `shaders/lib/rings.wgsl`.
const RING_OUTER: f32 = 2.45;

/// Meshes made once per run.
#[derive(Component, Default)]
pub struct Bodies {
    #[fowlr(skip)]
    pub sphere: Mesh,
    #[fowlr(skip)]
    pub ring: Mesh,
    #[fowlr(skip)]
    pub points: Vec<GalaxyStar>,
    #[fowlr(skip)]
    pub verts: Vec<[f32; 12]>,
}

fn ensure(ctx: &mut Ctx) {
    if ctx.world.res::<Bodies>().sphere != Mesh::NONE {
        return;
    }
    let (v, i) = geometry::sphere(128, 64);
    let sphere = ctx.host.make_mesh("cosmos/sphere", gfx::as_vertices(&v), &i);
    // Rings span 1.3 to 2.45 planet radii (shaders/lib/rings.wgsl); the mesh is a little wider.
    let (v, i) = geometry::ring(1.25 / RING_OUTER, 256);
    let ring = ctx.host.make_mesh("cosmos/ring", gfx::as_vertices(&v), &i);
    let mut b = ctx.world.res_mut::<Bodies>();
    b.sphere = sphere;
    b.ring = ring;
}

/// How visible individual neighbour stars are, from the camera's distance to its pivot.
pub fn neighbour_fade(view: &View) -> f32 {
    let d = (view.dist / M_PER_KLY) as f32;
    1.0 - cosmos_core::galaxy::smoothstep(1.2, 4.0, d)
}

/// Rows 5 and 6 of the view numbers: the system's star (eye-relative centre and radius, colour
/// and strength), read by planet shaders.
struct Sun {
    rel: DVec3,
    radius: f32,
    color: [f32; 3],
    power: f32,
}

pub fn draw(ctx: &mut Ctx, view: &View, exposure: f32) {
    ensure(ctx);
    let focus = ctx.world.res::<crate::cam::Cam>().focus;
    let mut picks = Vec::new();
    let eye_kly = view.eye.galaxy();
    let fade = neighbour_fade(view);
    let vp_kly = view.view_projection(1e-12);

    // The system: the focus's star, when the eye is within a light year of it.
    let mut uni = ctx.world.res_mut::<Universe>();
    let system = if focus.kind >= STAR { uni.system(focus.star_id()).cloned() } else { None };
    drop(uni);
    let system = system.filter(|s| (s.star.pos_kly - eye_kly).length() < 0.002);
    let own_star = system.as_ref().map(|s| s.star.id);

    // Neighbour stars as points, with picking.
    if fade > 0.01 {
        let centre = sector_of(eye_kly);
        let reach = if view.dist / M_PER_KLY > 0.25 { 2 } else { 1 };
        let origin = sector_origin(centre);
        let mut uni = ctx.world.res_mut::<Universe>();
        let mut bodies = ctx.world.res_mut::<Bodies>();
        bodies.points.clear();
        let eye_rel = eye_kly - origin;
        for dx in -reach..=reach {
            for dy in -1..=1 {
                for dz in -reach..=reach {
                    let s = [centre[0] + dx, centre[1] + dy, centre[2] + dz];
                    for star in uni.sector(s) {
                        if Some(star.id) == own_star {
                            continue;
                        }
                        let p = star.pos_kly - origin;
                        bodies.points.push(GalaxyStar {
                            pos: [p.x as f32, p.y as f32, p.z as f32],
                            color: star.color,
                            bright: star.bright * fade,
                        });
                        let rel = (star.pos_kly - eye_kly) * M_PER_KLY;
                        if let Some(at) = view.to_screen(rel) {
                            let d = rel.length();
                            picks.push(Pick {
                                focus: Focus::star(star.id),
                                at,
                                radius: 3.0,
                                dist: d,
                                weight: star.bright,
                            });
                        }
                    }
                }
            }
        }
        uni.trim(centre);
        drop(uni);
        let settings = billboard::Settings {
            eye: eye_rel.to_array(),
            view_projection: vp_kly.to_cols_array(),
            px: [view.px.x, view.px.y],
            reference: 0.015,
            gain: 1.0,
            near_fade: 0.0,
        };
        let Bodies { points, verts, .. } = &mut *bodies;
        verts.clear();
        let quads = billboard::build(points, &settings, verts);
        let verts = std::mem::take(&mut bodies.verts);
        drop(bodies);
        let indices = billboard::indices(quads);
        let mesh = ctx.host.make_mesh("cosmos/neighbours", gfx::as_vertices(&verts), &indices);
        ctx.world.res_mut::<Bodies>().verts = verts;
        let mut v = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
        v.keep_depth = true;
        let mut cmd = gfx::fullscreen_cmd(mesh, Material::new(ctx.shader("shaders/points.wgsl")));
        cmd.blend = MeshBlend::Additive;
        v.meshes.push(cmd);
        ctx.draw.view3(v);
    }

    if let Some(sys) = system {
        draw_system(ctx, view, exposure, &sys, &focus, &mut picks);
    }
    ctx.world.res_mut::<Picks>().items = picks;
}

fn draw_system(
    ctx: &mut Ctx,
    view: &View,
    exposure: f32,
    sys: &cosmos_core::system::System,
    focus: &Focus,
    picks: &mut Vec<Pick>,
) {
    let t = view.t;
    let star_place = Place::at_kly(sys.star.pos_kly);
    let star_rel = star_place.minus(&view.eye);
    let sphere = ctx.world.res::<Bodies>().sphere;
    let time = (ctx.time % 10_000.0) as f32;

    // Nearest surface sets the near plane: tight enough to keep depth precise.
    let mut nearest = (star_rel.length() - sys.star.radius_m).max(1.0);
    let planets: Vec<(usize, DVec3)> = (0..sys.planets.len())
        .map(|i| (i, star_rel + sys.planet_pos(i, t)))
        .collect();
    for (i, rel) in &planets {
        nearest = nearest.min((rel.length() - sys.planets[*i].radius_m).max(1.0));
    }
    let near = (nearest * 0.4) as f32;
    let vp = view.view_projection(near);

    let sun = Sun {
        rel: star_rel,
        radius: sys.star.radius_m as f32,
        color: sys.star.color,
        power: match sys.star.class {
            StarClass::BlackHole => 0.3,
            _ => (sys.star.lum.powf(0.25) as f32).clamp(0.3, 3.0),
        },
    };
    let mut rows = gfx::camera_rows(view, time, exposure);
    rows.push([sun.rel.x as f32, sun.rel.y as f32, sun.rel.z as f32, sun.radius]);
    rows.push([sun.color[0], sun.color[1], sun.color[2], sun.power]);

    let mut scene = View3::new(SCENE, vp, Vec3::ZERO);
    scene.numbers = rows.clone();

    // Orbits, faint, brighter ahead of and behind each planet.
    let mut verts = Vec::new();
    let mut indices = Vec::new();
    let plane = sys.plane;
    for (i, p) in sys.planets.iter().enumerate() {
        let selected = focus.kind == PLANET && focus.planet as usize == i;
        let current = std::f64::consts::TAU * (t / p.period_s).fract() + p.phase;
        let n = 256;
        let pts: Vec<[f32; 3]> = (0..=n)
            .map(|k| {
                let a = current - std::f64::consts::TAU * k as f64 / n as f64;
                let local = plane * DVec3::new(p.orbit_m * a.cos(), 0.0, p.orbit_m * a.sin());
                (star_rel + local).as_vec3().to_array()
            })
            .collect();
        // Orbits fade away as the eye comes down to a planet, where they would cut the view.
        let near = cosmos_core::galaxy::smoothstep(0.004, 0.04, (view.dist / p.orbit_m) as f32);
        if near <= 0.0 {
            continue;
        }
        let base = if selected { 0.55 } else { 0.22 } * near;
        let color = [0.55, 0.72, 1.0, 1.0];
        lines::ribbon(
            &pts,
            color,
            |k| base * (1.0 - k as f32 / n as f32).powf(1.6) + 0.04 * near,
            &vp.to_cols_array(),
            [view.px.x, view.px.y],
            if selected { 1.1 } else { 0.8 },
            &mut verts,
            &mut indices,
        );
    }
    let orbit_mesh = ctx.host.make_mesh("cosmos/orbits", gfx::as_vertices(&verts), &indices);
    let mut lines_view = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    lines_view.keep_depth = true;

    // The star.
    let star_shader = ctx.shader("shaders/star.wgsl");
    let mut cmd = MeshCmd::new(sphere, Mat4::from_translation(star_rel.as_vec3()) * Mat4::from_scale(Vec3::splat(sun.radius)));
    let mut m = Material::new(star_shader);
    m.params[0] = [star_rel.x as f32, star_rel.y as f32, star_rel.z as f32, sun.radius];
    m.params[1] = [sun.color[0], sun.color[1], sun.color[2], (sys.star.temp_k / 10_000.0).min(5.0)];
    m.params[2] = [(sys.star.seed % 1000) as f32, time, sys.star.class as u32 as f32, sun.power];
    cmd.material = m;
    cmd.cull = Cull::None;
    if sys.star.class != StarClass::BlackHole {
        scene.meshes.push(cmd);
    }
    if let Some(at) = view.to_screen(star_rel) {
        picks.push(Pick {
            focus: Focus::star(sys.star.id),
            at,
            radius: (sun.radius / star_rel.length() as f32 * view.px_per_rad()).max(6.0),
            dist: star_rel.length(),
            weight: 100.0,
        });
    }

    // Planets.
    let planet_shader = ctx.shader("shaders/planet.wgsl");
    let atmo_shader = ctx.shader("shaders/atmo.wgsl");
    let ring_shader = ctx.shader("shaders/ring.wgsl");
    let ring_mesh = ctx.world.res::<Bodies>().ring;
    let mut shells = Vec::new();
    let mut rings = Vec::new();
    for (i, rel) in &planets {
        let p = &sys.planets[*i];
        let r = p.radius_m as f32;
        let spin = sys.planet_spin(*i, t);
        let inv = spin.inverse();
        let mut cmd = MeshCmd::new(
            sphere,
            Mat4::from_translation(rel.as_vec3()) * Mat4::from_quat(quat(spin)) * Mat4::from_scale(Vec3::splat(r)),
        );
        let mut m = Material::new(planet_shader);
        m.params[0] = [rel.x as f32, rel.y as f32, rel.z as f32, r];
        let q = quat(inv);
        m.params[1] = [q.x, q.y, q.z, q.w];
        let ringed = if p.rings { 16.0 } else { 0.0 };
        m.params[2] = [p.kind.index() as f32 + ringed, (p.seed % 9973) as f32, p.sea, p.atmosphere];
        m.params[3] = [p.sky[0], p.sky[1], p.sky[2], p.temp_k];
        cmd.material = m;
        cmd.cull = Cull::None;
        scene.meshes.push(cmd);
        // Its air beyond the edge, on a slightly larger sphere, added over the sky.
        if p.atmosphere > 0.02 {
            let mut shell = MeshCmd::new(sphere, Mat4::from_translation(rel.as_vec3()) * Mat4::from_scale(Vec3::splat(r * 1.065)));
            let mut m = Material::new(atmo_shader);
            m.params[0] = [rel.x as f32, rel.y as f32, rel.z as f32, r];
            m.params[1] = [p.sky[0], p.sky[1], p.sky[2], p.atmosphere];
            m.params[2] = [p.kind.index() as f32, 0.0, 0.0, 0.0];
            shell.material = m;
            shell.blend = MeshBlend::Premultiplied;
            shell.depth_write = false;
            shells.push(shell);
        }
        if p.rings {
            let mut cmd = MeshCmd::new(
                ring_mesh,
                Mat4::from_translation(rel.as_vec3()) * Mat4::from_quat(quat(spin)) * Mat4::from_scale(Vec3::splat(r * RING_OUTER)),
            );
            let mut m = Material::new(ring_shader);
            m.params[0] = [rel.x as f32, rel.y as f32, rel.z as f32, r];
            m.params[1] = [q.x, q.y, q.z, q.w];
            let tint = match p.kind {
                PlanetKind::GasGiant => [0.86, 0.76, 0.62],
                PlanetKind::IceGiant => [0.7, 0.78, 0.86],
                _ => [0.62, 0.6, 0.57],
            };
            m.params[2] = [tint[0], tint[1], tint[2], (p.seed % 9973) as f32];
            cmd.material = m;
            cmd.cull = Cull::None;
            cmd.blend = MeshBlend::Alpha;
            cmd.depth_write = false;
            rings.push(cmd);
        }
        if let Some(at) = view.to_screen(*rel) {
            let px = r / rel.length() as f32 * view.px_per_rad();
            picks.push(Pick {
                focus: Focus::planet(sys.star.id, *i),
                at,
                radius: px.max(7.0),
                dist: rel.length(),
                weight: 50.0,
            });
        }
    }
    scene.meshes.extend(shells);
    scene.meshes.extend(rings);
    ctx.draw.view3(scene);

    let mut orbit_cmd = gfx::fullscreen_cmd(orbit_mesh, Material::new(ctx.shader("shaders/line.wgsl")));
    orbit_cmd.blend = MeshBlend::Additive;
    orbit_cmd.depth_test = true;
    lines_view.meshes.push(orbit_cmd);
    ctx.draw.view3(lines_view);

    // Corona and glare, drawn last, hidden behind planets by the depth test.
    if let Some(glow) = corona(view, &sun, &vp, sys.star.class) {
        let mesh = ctx.host.make_mesh("cosmos/corona", gfx::as_vertices(&glow), &[0, 1, 2, 0, 2, 3]);
        let mut gv = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
        gv.keep_depth = true;
        gv.numbers = rows;
        let mut m = Material::new(ctx.shader("shaders/corona.wgsl"));
        let apparent = sun.radius / star_rel.length() as f32 * view.px_per_rad();
        m.params[0] = [sun.color[0], sun.color[1], sun.color[2], apparent.max(0.5)];
        m.params[1] = [time, sys.star.class as u32 as f32, sun.power, (sys.star.seed % 997) as f32];
        let mut cmd = gfx::fullscreen_cmd(mesh, m);
        cmd.blend = MeshBlend::Additive;
        cmd.depth_test = true;
        gv.meshes.push(cmd);
        ctx.draw.view3(gv);
    }
}

/// A screen-facing quad around the star at its true depth, sized to hold its glare.
fn corona(view: &View, sun: &Sun, vp: &Mat4, class: StarClass) -> Option<Vec<[f32; 12]>> {
    let rel = sun.rel.as_vec3();
    let clip = *vp * rel.extend(1.0);
    if clip.w <= 1e-6 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    let apparent = sun.radius / rel.length() * view.px_per_rad();
    let scale = if class == StarClass::BlackHole { 14.0 } else { 9.0 };
    let half_px = (apparent * scale).max(90.0 * sun.power.sqrt()).min(view.px.y * 2.5);
    let (hx, hy) = (half_px * 2.0 / view.px.x, half_px * 2.0 / view.px.y);
    let z = ndc.z.clamp(0.0, 1.0);
    let corner = |ox: f32, oy: f32, u: f32, v: f32| {
        [ndc.x + ox * hx, ndc.y + oy * hy, z, 0.0, 0.0, 1.0, u, v, half_px, 0.0, 0.0, 1.0]
    };
    Some(vec![
        corner(-1.0, -1.0, 0.0, 1.0),
        corner(1.0, -1.0, 1.0, 1.0),
        corner(1.0, 1.0, 1.0, 0.0),
        corner(-1.0, 1.0, 0.0, 0.0),
    ])
}

fn quat(q: DQuat) -> Quat {
    Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32)
}
