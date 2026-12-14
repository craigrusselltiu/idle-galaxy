//! Idle Galaxy: a cluster of worlds to build on, raid and take. See SPEC.md.

use fowlr::prelude::*;

mod audio;
mod base;
mod bodies;
mod cam;
mod fx;
mod gfx;
mod hud;
mod pick;
mod platform;
mod post;
#[cfg(debug_assertions)]
#[doc(hidden)]
pub mod shaderpp;
mod sky;
mod state;
mod ui;
mod universe;

#[derive(Reflect, Clone, Copy)]
enum Scene {
    Space,
}

/// The galaxy as seen from where you are, baked now and then and reused as the backdrop.
pub const PANO: Layer = Layer(5);
/// The 3D picture, drawn at the window's resolution.
pub const SCENE: Layer = Layer(10);
/// The interface, drawn after the final pass so it stays crisp: plates, then models with
/// text and controls over them, then tips, notices and dialogs.
pub const BACK: Layer = Layer(20);
pub const UI: Layer = Layer(30);
pub const TOP: Layer = Layer(40);

fn init(app: &mut App) {
    app.window("Idle Galaxy", 1600, 900);
    app.window_minimum(960, 540);
    app.linear_blending();
    app.layer(PANO, "pano", 1080.0);
    app.layer(SCENE, "scene", 1080.0);
    app.layer(BACK, "back", 1080.0);
    app.layer(UI, "ui", 1080.0);
    app.layer(TOP, "top", 1080.0);
    app.resource(cam::Cam::default());
    app.resource(sky::Sky::default());
    app.resource(universe::Universe::default());
    app.resource(bodies::Bodies::default());
    app.resource(base::Base::default());
    app.resource(fx::Fx::default());
    app.resource(pick::Picks::default());
    app.resource(hud::Hud::default());
    app.resource(hud::Frame::default());
    app.resource(audio::Audio::default());
    app.resource(state::Sim::default());
    app.startup(rebuild_shaders);
    app.update(dev_tools);
    app.screen(Scene::Space)
        .update(state::update)
        .update(cam::update)
        .update(staging)
        .update(render)
        .update(fx::update)
        .update(pick::update)
        .update(hud::draw)
        .update(audio::update);
    app.start(Scene::Space);
}

/// For captures and tests, once, as the game starts. `GALAXY_STAGE=1` gives the home world
/// every building, a garrison and a full bank; `2` also sends its fleet at the nearest
/// faction's world. `GALAXY_GOTO=galaxy|cluster|system|home|enemy[,distance factor]` and
/// `GALAXY_CAM=yaw,pitch` place the camera. `GALAXY_PHOTO` hides the interface.
fn staging(ctx: &mut Ctx) {
    use galaxy_sim::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::Relaxed) {
        return;
    }
    let var = |name: &str| std::env::var(name).ok();
    let world = ctx.world;
    let mut sim = world.res_mut::<state::Sim>();
    let game = sim.game.as_mut().unwrap();
    let home = game.map.home;
    let enemy = game.colonies.iter().filter(|c| c.owner != PLAYER && c.owner != DRIFTERS).min_by(|a, b| game.map.distance(home.sys, a.id.sys).total_cmp(&game.map.distance(home.sys, b.id.sys))).map(|c| c.id);
    if let Some(stage) = var("GALAXY_STAGE").and_then(|s| s.parse::<u32>().ok()) {
        game.bank = [game.storage(); RES];
        let c = game.colonies.iter_mut().find(|c| c.id == home).unwrap();
        for b in BUILDINGS.into_iter().filter(|b| b.fits(c.kind)) {
            c.levels[b as usize] = b.max_level().min(3);
        }
        let mut force = NO_FORCE;
        for u in UNITS.into_iter().filter(|u| u.def().world.is_none_or(|k| k == c.kind)) {
            force[u as usize] = if u.def().ground { 6 } else { 3 };
        }
        c.force = force;
        force[U::Seeder as usize] = 0;
        if let (true, Some(to)) = (stage >= 2, enemy) {
            if let Ok(id) = game.launch(home, to, force, Mission::Invade) {
                game.fleets.iter_mut().find(|f| f.id == id).unwrap().left = 6.0;
            }
        }
    }
    world.res_mut::<hud::Hud>().photo = var("GALAXY_PHOTO").is_some();
    let Some(spec) = var("GALAXY_GOTO") else { return };
    let (name, factor) = spec.split_once(',').map_or((spec.as_str(), 1.0), |(a, b)| (a, b.parse().unwrap_or(1.0)));
    let t = universe::game_time();
    let mut uni = world.res_mut::<universe::Universe>();
    let to = match name {
        "galaxy" => universe::Focus::galaxy(),
        "cluster" => universe::Focus::point(uni.place(&sim.system_focus(0), t).galaxy()),
        "system" => sim.system_focus(home.sys as usize),
        "enemy" => sim.focus(enemy.unwrap_or(home)),
        _ => sim.focus(home),
    };
    let mut cam = world.res_mut::<cam::Cam>();
    let d = uni.arrival_distance(&to) * factor;
    cam.travel(to, Some(d), &mut uni, t);
    let angles: Vec<f32> = var("GALAXY_CAM").unwrap_or_default().split(',').filter_map(|s| s.trim().parse().ok()).collect();
    if let [yaw, pitch] = angles[..] {
        (cam.goal_yaw, cam.goal_pitch) = (yaw, pitch);
    }
    cam.snap();
}

/// Development conveniences: shader assembly and fullscreen.
fn dev_tools(ctx: &mut Ctx) {
    if ctx.frame % 30 == 0 {
        rebuild_shaders(ctx);
    }
    if ctx.input.pressed(Key::F11) && !ctx.ui.keyboard_owned() {
        let mut hud = ctx.world.res_mut::<hud::Hud>();
        hud.fullscreen = !hud.fullscreen;
        let on = hud.fullscreen;
        drop(hud);
        ctx.host.set_fullscreen(on);
    }
}

#[cfg(debug_assertions)]
fn rebuild_shaders(ctx: &mut Ctx) {
    for name in shaderpp::build_changed() {
        ctx.host.log(&format!("shader assembled: {name}"));
    }
}

#[cfg(not(debug_assertions))]
fn rebuild_shaders(_ctx: &mut Ctx) {}

fn render(ctx: &mut Ctx) {
    let view = cam::view(ctx);
    pick::hover(ctx, &view);
    let exposure = 1.0;
    sky::draw(ctx, &view, exposure);
    match bodies::draw(ctx, &view, exposure) {
        Some(system) => {
            base::draw(ctx, &view, &system);
            bodies::corona(ctx, &view, &system);
        }
        // Fleets crossing the cluster map.
        None if view.dist < 2.0 * galaxy_core::units::M_PER_KLY => base::far(ctx, &view),
        None => {}
    }
    post::draw(ctx);
    ctx.world.set(hud::Frame { view: Some(view) });
}

fowlr::module!(init);
