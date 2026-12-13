//! Cosmos: a whole galaxy, from its spiral arms down to the grass. See SPEC.md.

use fowlr::prelude::*;

mod cam;
mod gfx;
mod hud;
mod post;
#[cfg(debug_assertions)]
#[doc(hidden)]
pub mod shaderpp;
mod sky;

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
    app.resource(hud::Hud::default());
    app.startup(startup);
    app.update(dev_tools);
    app.screen(Scene::Space).update(cam::update).update(render).update(hud::draw);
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
            cam.ln_dist = v[2].ln();
            cam.goal_ln_dist = v[2].ln();
            cam.idle = f32::MIN;
        }
    }
}

/// Development conveniences: shader assembly and fullscreen.
fn dev_tools(ctx: &mut Ctx) {
    if ctx.frame % 30 == 0 {
        rebuild_shaders(ctx);
    }
    if ctx.input.pressed(Key::F11) {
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
    let exposure = 1.0;
    sky::draw(ctx, &view, exposure);
    post::draw(ctx);
}

fowlr::module!(init);
