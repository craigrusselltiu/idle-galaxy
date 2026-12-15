//! Stars near the eye, the rings of the cluster map, and the system the camera is in: its star
//! as a burning sphere with a corona, its planets, and their orbits.

use crate::cam::View;
use crate::pick::{Pick, Picks};
use crate::state::Sim;
use crate::universe::{Focus, Universe, PLANET, POINT, STAR};
use crate::{gfx, hud, SCENE};
use fowlr::glam::{DQuat, DVec3, Mat4};
use fowlr::prelude::*;
use fowlr::{Cull, Mesh, MeshBlend, MeshCmd, View3};
use galaxy_core::billboard;
use galaxy_core::galaxy::GalaxyStar;
use galaxy_core::geometry;
use galaxy_core::lines;
use galaxy_core::star::{sector_of, sector_origin, StarClass};
use galaxy_core::system::{PlanetKind, System};
use galaxy_core::units::{Place, M_PER_KLY, M_PER_LY};

/// Outer edge of a planet's rings in planet radii; twin of `shaders/lib/rings.wgsl`.
const RING_OUTER: f32 = 2.45;

/// Meshes made once per run, and the neighbouring stars last gathered.
#[derive(Component, Default)]
pub struct Bodies {
    /// How far the clouds have parted for a building in hand, 0 to 0.85.
    #[fowlr(skip)]
    pub clear: f32,
    #[fowlr(skip)]
    pub sphere: Mesh,
    #[fowlr(skip)]
    pub ring: Mesh,
    #[fowlr(skip)]
    pub points: Vec<GalaxyStar>,
    #[fowlr(skip)]
    pub verts: Vec<[f32; 12]>,
    /// The sector and reach `points` was gathered for, and the game's seed (its charted stars
    /// are drawn brighter).
    #[fowlr(skip)]
    pub gathered: Option<([i32; 3], i32, u64)>,
}

/// The system in view this frame, as `base` and the corona need it.
pub struct SystemView {
    pub sys: System,
    /// Its number on the cluster map, if charted.
    pub index: Option<usize>,
    /// The star and each planet, metres from the eye.
    pub star_rel: DVec3,
    pub planets: Vec<DVec3>,
    pub vp: Mat4,
    pub rows: Vec<[f32; 4]>,
}

fn ensure(ctx: &mut Ctx) {
    if ctx.world.res::<Bodies>().sphere != Mesh::NONE {
        return;
    }
    let (v, i) = geometry::sphere(96, 48);
    let sphere = ctx.host.make_mesh("ig/sphere", gfx::as_vertices(&v), &i);
    // Rings span 1.3 to 2.45 planet radii (shaders/lib/rings.wgsl); the mesh is a little wider.
    let (v, i) = geometry::ring(1.25 / RING_OUTER, 256);
    let ring = ctx.host.make_mesh("ig/ring", gfx::as_vertices(&v), &i);
    let mut b = ctx.world.res_mut::<Bodies>();
    b.sphere = sphere;
    b.ring = ring;
}

pub fn draw(ctx: &mut Ctx, view: &View, exposure: f32) -> Option<SystemView> {
    ensure(ctx);
    let world = ctx.world;
    let focus = world.res::<crate::cam::Cam>().focus;
    let mut picks = Vec::new();
    let eye_kly = view.eye.galaxy();
    let dist_kly = view.dist / M_PER_KLY;
    let fade = 1.0 - galaxy_core::galaxy::smoothstep(1.2, 4.0, dist_kly as f32);

    // Neighbour stars as points. Gathering them is the slow part, so it is done only when the
    // eye crosses into another sector.
    if fade > 0.01 {
        let centre = sector_of(eye_kly);
        let reach = if dist_kly > 0.1 { 3 } else { 1 };
        let origin = sector_origin(centre);
        let sim = world.res::<Sim>();
        let map = &sim.game().map;
        let mut bodies = world.res_mut::<Bodies>();
        if bodies.gathered != Some((centre, reach, map.seed)) {
            let mut uni = world.res_mut::<Universe>();
            bodies.points.clear();
            for dx in -reach..=reach {
                for dy in -1..=1 {
                    for dz in -reach..=reach {
                        for star in uni.sector([centre[0] + dx, centre[1] + dy, centre[2] + dz]) {
                            let p = star.pos_kly - origin;
                            // Charted stars stand out from the field.
                            let bright = if map.find(star.id).is_some() { star.bright.max(0.6) * 5.0 } else { star.bright };
                            bodies.points.push(GalaxyStar { pos: [p.x as f32, p.y as f32, p.z as f32], color: star.color, bright });
                        }
                    }
                }
            }
            uni.trim(centre);
            bodies.gathered = Some((centre, reach, map.seed));
        }
        let settings = billboard::Settings {
            eye: (eye_kly - origin).to_array(),
            view_projection: view.view_projection(1e-12).to_cols_array(),
            px: [view.px.x, view.px.y],
            reference: (dist_kly as f32 * 0.25).clamp(0.015, 0.2),
            gain: fade,
            // The star the eye is beside is drawn as a sphere instead.
            near_fade: 0.0003,
        };
        let Bodies { points, verts, .. } = &mut *bodies;
        verts.clear();
        let quads = billboard::build(points, &settings, verts);
        let verts = std::mem::take(&mut bodies.verts);
        drop(bodies);
        let mesh = ctx.host.make_mesh("ig/neighbours", gfx::as_vertices(&verts), &billboard::indices(quads));
        world.res_mut::<Bodies>().verts = verts;
        let mut v = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
        v.keep_depth = true;
        let mut cmd = gfx::fullscreen_cmd(mesh, Material::new(ctx.shader("shaders/points.wgsl")));
        cmd.blend = MeshBlend::Additive;
        v.meshes.push(cmd);
        ctx.draw.view3(v);

        // Every charted system can be picked from the map.
        if focus.kind <= POINT {
            for s in &map.systems {
                let star = Focus::star(s.star);
                let place = world.res_mut::<Universe>().place(&star, view.t);
                if let Some(at) = view.to_screen(place.minus(&view.eye)) {
                    picks.push(Pick { focus: star, at, radius: 22.0 });
                }
            }
        }
    }
    if focus.kind == POINT {
        chart(ctx, view, &focus);
    }

    // The system: the focus's star, once the eye is within a couple of light years of it.
    let system = if focus.kind >= STAR { world.res_mut::<Universe>().system(focus.star_id()).cloned() } else { None };
    let system = system.filter(|s| (s.star.pos_kly - eye_kly).length() < 0.002);
    let out = system.map(|sys| draw_system(ctx, view, exposure, sys, &focus, &mut picks));
    world.res_mut::<Picks>().items = picks;
    out
}

/// Range rings on the cluster map: 40, 80 and 120 light years from home.
fn chart(ctx: &mut Ctx, view: &View, focus: &Focus) {
    let centre = Place::at_kly(DVec3::from_array(focus.point)).minus(&view.eye);
    let vp = view.view_projection((view.dist * 0.01) as f32);
    let (mut verts, mut indices) = (Vec::new(), Vec::new());
    for ring in 1..=3 {
        let r = ring as f64 * 40.0 * M_PER_LY;
        let pts: Vec<[f32; 3]> = (0..=180)
            .map(|k| {
                let a = std::f64::consts::TAU * k as f64 / 180.0;
                (centre + DVec3::new(r * a.cos(), 0.0, r * a.sin())).as_vec3().to_array()
            })
            .collect();
        lines::ribbon(&pts, [0.3, 0.5, 0.6, 1.0], |_| 0.22, &vp.to_cols_array(), [view.px.x, view.px.y], 0.8, &mut verts, &mut indices);
    }
    let mesh = ctx.host.make_mesh("ig/chart", gfx::as_vertices(&verts), &indices);
    let mut v = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    v.keep_depth = true;
    let mut cmd = gfx::fullscreen_cmd(mesh, Material::new(ctx.shader("shaders/line.wgsl")));
    cmd.blend = MeshBlend::Additive;
    v.meshes.push(cmd);
    ctx.draw.view3(v);
}

fn draw_system(ctx: &mut Ctx, view: &View, exposure: f32, sys: System, focus: &Focus, picks: &mut Vec<Pick>) -> SystemView {
    let t = view.t;
    let star_rel = Place::at_kly(sys.star.pos_kly).minus(&view.eye);
    let sphere = ctx.world.res::<Bodies>().sphere;
    let time = ctx.time % 10_000.0;
    let star_r = sys.star.radius_m as f32;
    let planets: Vec<DVec3> = (0..sys.planets.len()).map(|i| star_rel + sys.planet_pos(i, t)).collect();

    // Who holds each world, for the colour of its orbit.
    let (index, owners) = {
        let sim = ctx.world.res::<Sim>();
        let game = sim.game();
        let index = game.map.find(sys.star.id);
        let owners: Vec<Option<u8>> = (0..planets.len())
            .map(|p| index.and_then(|s| game.colony(galaxy_sim::Pid::new(s, p))).map(|c| c.owner))
            .collect();
        (index, owners)
    };
    // The clouds part over a world while a building is being carried to its place.
    let clear = {
        let carrying = ctx.world.res::<hud::Hud>().placing.as_ref().is_some_and(|p| Some(p.at.sys as usize) == index);
        let mut bodies = ctx.world.res_mut::<Bodies>();
        bodies.clear += (carrying as u8 as f32 * 0.85 - bodies.clear) * (ctx.dt * 7.0).min(1.0);
        bodies.clear.clamp(0.0, 0.85)
    };

    // The nearest surface sets the near plane; down at a colony that is the ground below.
    let mut nearest = (star_rel.length() - sys.star.radius_m).max(1.0);
    for (i, rel) in planets.iter().enumerate() {
        nearest = nearest.min((rel.length() - sys.planets[i].radius_m).max(1.0));
    }
    let vp = view.view_projection((nearest * 0.05).max(1.0e3) as f32);

    let power = match sys.star.class {
        StarClass::BlackHole => 0.3,
        _ => (sys.star.lum.powf(0.25) as f32).clamp(0.6, 1.6),
    };
    let mut rows = gfx::camera_rows(view, time, exposure);
    rows.push([star_rel.x as f32, star_rel.y as f32, star_rel.z as f32, star_r]);
    rows.push([sys.star.color[0], sys.star.color[1], sys.star.color[2], power]);
    rows.push([0.0; 4]);

    let mut scene = View3::new(SCENE, vp, Vec3::ZERO);
    scene.keep_depth = false;
    scene.numbers = rows.clone();

    // Orbits: brighter just behind each planet, in the colour of whoever holds it.
    let (mut verts, mut indices) = (Vec::new(), Vec::new());
    for (i, p) in sys.planets.iter().enumerate() {
        // Orbits fade away as the eye comes down to a planet, where they would cut the view.
        let near = galaxy_core::galaxy::smoothstep(0.02, 0.12, (view.dist / p.orbit_m) as f32);
        if near <= 0.0 {
            continue;
        }
        let selected = focus.kind == PLANET && focus.planet as usize == i;
        let current = std::f64::consts::TAU * (t / p.period_s).fract() + p.phase;
        let n = 192;
        let pts: Vec<[f32; 3]> = (0..=n)
            .map(|k| {
                let a = current - std::f64::consts::TAU * k as f64 / n as f64;
                (star_rel + sys.plane * DVec3::new(p.orbit_m * a.cos(), 0.0, p.orbit_m * a.sin())).as_vec3().to_array()
            })
            .collect();
        let c = owners[i].map_or([0.42, 0.55, 0.75], hud::faction_light);
        let base = if selected { 0.8 } else if owners[i].is_some() { 0.5 } else { 0.28 } * near;
        lines::ribbon(
            &pts,
            [c[0], c[1], c[2], 1.0],
            |k| base * (1.0 - k as f32 / n as f32).powf(1.5) + 0.07 * near,
            &vp.to_cols_array(),
            [view.px.x, view.px.y],
            if selected { 1.4 } else { 1.0 },
            &mut verts,
            &mut indices,
        );
    }

    // The star.
    let mut cmd = MeshCmd::new(sphere, gfx::placed(star_rel, DQuat::IDENTITY, sys.star.radius_m));
    let mut m = Material::new(ctx.shader("shaders/star.wgsl"));
    m.params[0] = [star_rel.x as f32, star_rel.y as f32, star_rel.z as f32, star_r];
    m.params[1] = [sys.star.color[0], sys.star.color[1], sys.star.color[2], (sys.star.temp_k / 10_000.0).min(5.0)];
    m.params[2] = [(sys.star.seed % 1000) as f32, time, sys.star.class as u32 as f32, power];
    cmd.material = m;
    cmd.cull = Cull::None;
    if sys.star.class != StarClass::BlackHole {
        scene.meshes.push(cmd);
    }
    if let Some(at) = view.to_screen(star_rel) {
        let radius = (star_r / star_rel.length() as f32 * view.px_per_rad()).max(8.0);
        picks.push(Pick { focus: Focus::star(sys.star.id), at, radius });
    }

    // Planets.
    let planet_shader = ctx.shader("shaders/planet.wgsl");
    let atmo_shader = ctx.shader("shaders/atmo.wgsl");
    let ring_shader = ctx.shader("shaders/ring.wgsl");
    let ring_mesh = ctx.world.res::<Bodies>().ring;
    let (mut shells, mut rings) = (Vec::new(), Vec::new());
    for (i, rel) in planets.iter().enumerate() {
        let p = &sys.planets[i];
        let r = p.radius_m as f32;
        let frame = sys.planet_frame(i, t);
        let q = frame.inverse().as_quat();
        let on_screen = r / rel.length() as f32 * view.px_per_rad();
        let at = [rel.x as f32, rel.y as f32, rel.z as f32, r];
        // An eye coming down to the ground passes under the clouds.
        let under = 1.0 - galaxy_core::galaxy::smoothstep(0.1, 0.7, (rel.length() / p.radius_m - 1.0) as f32);
        let clear = clear.max(under);
        let mut cmd = MeshCmd::new(sphere, gfx::placed(*rel, frame, p.radius_m));
        let mut m = Material::new(planet_shader);
        m.params[0] = at;
        m.params[1] = [q.x, q.y, q.z, q.w];
        m.params[2] = [p.kind.index() as f32 + if p.rings { 16.0 } else { 0.0 } + if owners[i].is_some() { 32.0 } else { 0.0 } + 0.9 * clear, (p.seed % 9973) as f32, p.sea, p.atmosphere];
        m.params[3] = [p.sky[0], p.sky[1], p.sky[2], on_screen];
        cmd.material = m;
        scene.meshes.push(cmd);
        if p.atmosphere > 0.02 {
            // Its far side is what is drawn, so the air is there from inside as well.
            let mut shell = MeshCmd::new(sphere, gfx::placed(*rel, DQuat::IDENTITY, p.radius_m * 1.6));
            let mut m = Material::new(atmo_shader);
            m.params[0] = at;
            m.params[1] = [p.sky[0], p.sky[1], p.sky[2], p.atmosphere];
            shell.material = m;
            shell.blend = MeshBlend::Premultiplied;
            shell.depth_write = false;
            shell.cull = Cull::Front;
            shells.push((rel.length(), shell));
        }
        if p.rings {
            let mut cmd = MeshCmd::new(ring_mesh, gfx::placed(*rel, frame, p.radius_m * RING_OUTER as f64));
            let mut m = Material::new(ring_shader);
            m.params[0] = at;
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
            picks.push(Pick { focus: Focus::planet(sys.star.id, i), at, radius: on_screen.max(14.0) });
        }
    }
    // The nearest world's air goes on last: from inside, its sky is in front of all the rest.
    shells.sort_by(|a, b| b.0.total_cmp(&a.0));
    scene.meshes.extend(rings);
    scene.meshes.extend(shells.into_iter().map(|s| s.1));
    ctx.draw.view3(scene);

    let orbit_mesh = ctx.host.make_mesh("ig/orbits", gfx::as_vertices(&verts), &indices);
    let mut lines_view = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    lines_view.keep_depth = true;
    let mut orbit_cmd = gfx::fullscreen_cmd(orbit_mesh, Material::new(ctx.shader("shaders/line.wgsl")));
    orbit_cmd.blend = MeshBlend::Additive;
    orbit_cmd.depth_test = true;
    lines_view.meshes.push(orbit_cmd);
    ctx.draw.view3(lines_view);

    SystemView { sys, index, star_rel, planets, vp, rows }
}

/// The star's corona and glare: a screen-facing quad at its true depth, drawn last so the
/// depth test hides it behind planets and buildings.
pub fn corona(ctx: &mut Ctx, view: &View, sv: &SystemView) {
    let star = &sv.sys.star;
    let rel = sv.star_rel.as_vec3();
    let clip = sv.vp * rel.extend(1.0);
    if clip.w <= 1e-6 {
        return;
    }
    let power = sv.rows[6][3];
    let ndc = clip.truncate() / clip.w;
    let apparent = star.radius_m as f32 / rel.length() * view.px_per_rad();
    let scale = if star.class == StarClass::BlackHole { 14.0 } else { 5.0 };
    let half_px = (apparent * scale).max(70.0 * power.sqrt()).min(view.px.y * 2.5);
    let (hx, hy) = (half_px * 2.0 / view.px.x, half_px * 2.0 / view.px.y);
    let z = ndc.z.clamp(0.0, 1.0);
    let corner = |ox: f32, oy: f32, u: f32, v: f32| [ndc.x + ox * hx, ndc.y + oy * hy, z, 0.0, 0.0, 1.0, u, v, half_px, 0.0, 0.0, 1.0];
    let glow = [corner(-1.0, -1.0, 0.0, 1.0), corner(1.0, -1.0, 1.0, 1.0), corner(1.0, 1.0, 1.0, 0.0), corner(-1.0, 1.0, 0.0, 0.0)];
    let mesh = ctx.host.make_mesh("ig/corona", gfx::as_vertices(&glow), &[0, 1, 2, 0, 2, 3]);
    let mut gv = View3::new(SCENE, Mat4::IDENTITY, Vec3::ZERO);
    gv.keep_depth = true;
    gv.numbers = sv.rows.clone();
    let mut m = Material::new(ctx.shader("shaders/corona.wgsl"));
    m.params[0] = [star.color[0], star.color[1], star.color[2], apparent.max(0.5)];
    m.params[1] = [ctx.time % 10_000.0, star.class as u32 as f32, power * 0.36, (star.seed % 997) as f32];
    let mut cmd = gfx::fullscreen_cmd(mesh, m);
    cmd.blend = MeshBlend::Additive;
    cmd.depth_test = true;
    gv.meshes.push(cmd);
    ctx.draw.view3(gv);
}
