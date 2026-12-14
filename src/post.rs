//! The final pass over the 3D picture: vignette and film grain. The interface draws after it,
//! untouched.

use crate::SCENE;
use fowlr::prelude::*;

pub fn draw(ctx: &mut Ctx) {
    let mut m = Material::new(ctx.shader("shaders/final.wgsl"));
    // y: vignette, z: grain, w: time.
    m.params[0] = [0.0, 0.34, 0.025, ctx.time % 1000.0];
    ctx.draw.post_through(m, SCENE);
}
