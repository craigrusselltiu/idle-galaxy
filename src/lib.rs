//! Cosmos: a whole galaxy, from its spiral arms down to the grass. See SPEC.md.

use fowlr::prelude::*;

mod audio;
mod bodies;
mod cam;
mod frontier;
mod gfx;
mod hud;
mod inspector;
mod net;
mod pick;
mod post;
mod presence;
#[cfg(debug_assertions)]
#[doc(hidden)]
pub mod shaderpp;
mod sky;
mod ui;
mod universe;

#[derive(Reflect, Clone, Copy)]
enum Scene {
    Space,
}

/// The 3D picture, drawn at the window's resolution.
pub const SCENE: Layer = Layer(10);
/// The interface, drawn after the final pass so it stays crisp.
pub const UI: Layer = Layer(30);

/// Height of the interface layer in its own units.
pub const UI_HEIGHT: f32 = 1080.0;

fn init(app: &mut App) {
    app.window("Cosmos", 1600, 900);
    app.window_minimum(960, 540);
    app.linear_blending();
    app.layer(SCENE, "scene", 1080.0);
    app.layer(UI, "ui", UI_HEIGHT);
    app.resource(cam::Cam::default());
    app.resource(sky::Sky::default());
    app.resource(universe::Universe::default());
    app.resource(bodies::Bodies::default());
    app.resource(pick::Picks::default());
    app.resource(hud::Hud::default());
    app.resource(audio::Audio::default());
    app.resource(frontier::Frontier::default());
    app.startup(startup);
    app.update(dev_tools);
    app.screen(Scene::Space).update(cam::update).update(render).update(pick::update).update(frontier::update).update(audio::update).update(hud::draw);
    app.start(Scene::Space);
}

fn startup(ctx: &mut Ctx) {
    rebuild_shaders(ctx);
    // `COSMOS_CAM=yaw,pitch,distance` places the camera and stills it (captures and tests).
    if let Ok(spec) = std::env::var("COSMOS_CAM") {
        let v: Vec<f64> = spec.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        if v.len() == 3 {
            let mut cam = ctx.world.res_mut::<cam::Cam>();
            cam.yaw = v[0] as f32;
            cam.goal_yaw = v[0] as f32;
            cam.pitch = v[1] as f32;
            cam.goal_pitch = v[1] as f32;
            cam.ln_dist = (v[2] * cosmos_core::units::M_PER_KLY).ln();
            cam.goal_ln_dist = cam.ln_dist;
            cam.idle = f32::MIN;
        }
    }
    // `COSMOS_GOTO=x,z[,planet[,distance factor]]` starts at the first star with three or more
    // planets in the sector at (x, 0, z) kly, or at one of its planets.
    if let Ok(spec) = std::env::var("COSMOS_GOTO") {
        let v: Vec<f64> = spec.split(',').filter_map(|s| s.trim().parse().ok()).collect();
        if v.len() >= 2 {
            let sector = cosmos_core::star::sector_of(fowlr::glam::DVec3::new(v[0], 0.0, v[1]));
            let mut uni = ctx.world.res_mut::<universe::Universe>();
            let ids: Vec<_> = uni.sector(sector).iter().map(|s| s.id).collect();
            let found = ids.into_iter().find(|id| uni.system(*id).is_some_and(|s| s.planets.len() >= 3));
            if let Some(id) = found {
                let focus = match v.get(2) {
                    Some(p) if *p >= 0.0 => universe::Focus::planet(id, *p as usize),
                    _ => universe::Focus::star(id),
                };
                let d = uni.arrival_distance(&focus) * v.get(3).copied().unwrap_or(1.0);
                let r = uni.radius(&focus);
                let mut cam = ctx.world.res_mut::<cam::Cam>();
                cam.face_lit(&mut uni, &focus, universe::game_time());
                cam.yaw = cam.goal_yaw;
                cam.pitch = cam.goal_pitch;
                cam.focus = focus;
                cam.pivot_on = false;
                cam.ln_dist = d.ln();
                cam.goal_ln_dist = d.ln();
                cam.min_ln = (r * 1.12).max(1.0).ln();
                cam.idle = f32::MIN;
            }
        }
    }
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
    bodies::draw(ctx, &view, exposure);
    post::draw(ctx);
    ctx.world.set(hud::Frame { view: Some(view) });
}

fowlr::module!(init);
