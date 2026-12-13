//! The final pass over the 3D picture: lens fringing, vignette and film grain. The interface
//! draws after it, untouched.

use crate::SCENE;
use fowlr::prelude::*;

pub fn draw(ctx: &mut Ctx) {
    let mut m = Material::new(ctx.shader("shaders/final.wgsl"));
    // x: chromatic fringe, y: vignette, z: grain, w: time.
    m.params[0] = [0.0012, 0.32, 0.03, ctx.time % 1000.0];
    ctx.draw.post_through(m, SCENE);
}
