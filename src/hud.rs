//! The interface layer.

use crate::UI;
use fowlr::prelude::*;

#[derive(Component, Default)]
#[fowlr(default)]
pub struct Hud {
    pub fullscreen: bool,
}

pub fn draw(ctx: &mut Ctx) {
    let view = ctx.view(UI);
    // The layer's origin is the top-left of its 16:9 view; wider or taller windows show more
    // around it, so anchor to the visible edges.
    let left = (1920.0 - view.x) * 0.5 + 48.0;
    let top = (1080.0 - view.y) * 0.5 + 40.0;
    ctx.draw.text(UI, vec2(left, top), 30.0, Color::rgba(1.0, 1.0, 1.0, 0.92), "C O S M O S");
    ctx.draw.text(
        UI,
        vec2(left, top + 38.0),
        16.0,
        Color::rgba(0.75, 0.82, 1.0, 0.55),
        "Drag to orbit    Scroll to zoom    F11 fullscreen",
    );
}
