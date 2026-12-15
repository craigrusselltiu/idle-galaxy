//! The finished 3D picture. The scene is drawn off screen; what is bright in it is spread
//! into a glow at a quarter of its size, in three steps; then the two are put together with
//! a vignette and film grain, and with the camera down among a world's buildings a focus
//! narrowed to a band across the middle. The interface draws after it, untouched.

use crate::{gfx, GLOW, SCENE, SHOW};
use fowlr::prelude::*;
use fowlr::glam::Mat4;
use fowlr::{MeshImage, View3};

fn pass(ctx: &mut Ctx, layer: Layer, material: Material, images: [Option<Layer>; 2]) {
    let mesh = ctx.world.res::<crate::sky::Sky>().fullscreen;
    let mut cmd = gfx::fullscreen_cmd(mesh, material);
    for (slot, from) in images.into_iter().enumerate() {
        cmd.images[slot] = MeshImage { layer: from, smooth: true, ..Default::default() };
    }
    let mut v = View3::new(layer, Mat4::IDENTITY, Vec3::ZERO);
    v.clear = Some(Color::BLACK);
    v.meshes.push(cmd);
    ctx.draw.view3(v);
}

/// `px` is the canvas in pixels; `tilt` how narrow the focus is, 0 to 1.
pub fn draw(ctx: &mut Ctx, px: Vec2, tilt: f32) {
    let size = [px.x.max(4.0) as u32, px.y.max(4.0) as u32];
    let small = [size[0] / 4, size[1] / 4];
    ctx.draw.offscreen_raw(SCENE, size);
    let glow = ctx.shader("shaders/glow.wgsl");
    let (mut from, mut texel) = (SCENE, [1.0 / size[0] as f32, 1.0 / size[1] as f32]);
    for (step, layer) in GLOW.into_iter().enumerate() {
        ctx.draw.offscreen_raw(layer, small);
        let mut m = Material::new(glow);
        m.params[0] = [step as f32, texel[0], texel[1], 0.0];
        pass(ctx, layer, m, [Some(from), None]);
        (from, texel) = (layer, [1.0 / small[0] as f32, 1.0 / small[1] as f32]);
    }
    let mut m = Material::new(ctx.shader("shaders/show.wgsl"));
    // x: glow, y: vignette, z: grain, w: time.
    m.params[0] = [0.85, 0.34, 0.025, ctx.time % 1000.0];
    // The widest blur is 0.75% of the picture's height.
    m.params[1] = [tilt, 0.0075 * px.y / px.x.max(1.0), 0.0075, 0.54];
    pass(ctx, SHOW, m, [Some(SCENE), Some(GLOW[2])]);
}
