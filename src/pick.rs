//! What the pointer is over in the scene (a charted system, a star, a planet), and going there
//! on a click. A click on the ground of the world in focus turns the camera to land there.

use crate::cam::{Cam, View};
use crate::universe::{Focus, Universe};
use fowlr::prelude::*;

/// Something that can be pointed at, as it lies on the canvas this frame.
pub struct Pick {
    pub focus: Focus,
    /// Canvas pixels.
    pub at: Vec2,
    pub radius: f32,
}

#[derive(Component, Default)]
pub struct Picks {
    #[fowlr(skip)]
    pub items: Vec<Pick>,
    pub hover: Option<Focus>,
}

/// Finds what the pointer is over, from where things lay last frame.
pub fn hover(ctx: &mut Ctx, _view: &View) {
    let cursor = ctx.input.cursor;
    let free = !ctx.ui.busy() && !ctx.input.cursor_left;
    let mut picks = ctx.world.res_mut::<Picks>();
    let mut best: Option<(f32, Focus)> = None;
    if free {
        for p in &picks.items {
            let d = (p.at - cursor).length() / (p.radius + 6.0);
            if d < 1.0 && best.is_none_or(|b| d < b.0) {
                best = Some((d, p.focus));
            }
        }
    }
    picks.hover = best.map(|b| b.1);
}

/// Sends the camera to `to`, to settle at a good distance from it.
pub fn go(ctx: &mut Ctx, to: Focus) {
    let mut uni = ctx.world.res_mut::<Universe>();
    let arrive = uni.arrival_distance(&to);
    ctx.world.res_mut::<Cam>().travel(to, Some(arrive), &mut uni, crate::universe::game_time());
}

/// A click (not the end of a drag) on what the pointer is over goes there.
pub fn update(ctx: &mut Ctx) {
    if !ctx.input.mouse_released(Mouse::Left) || ctx.ui.busy() {
        return;
    }
    let (dragged, focus) = {
        let cam = ctx.world.res::<Cam>();
        (cam.drag_travel > 4.0, cam.focus)
    };
    let hover = ctx.world.res::<Picks>().hover;
    if dragged || ctx.world.res::<crate::hud::Hud>().placing.is_some() {
        return;
    }
    if let Some(to) = hover.filter(|to| *to != focus) {
        go(ctx, to);
    } else if let Some((_, on)) = ctx.world.res::<crate::base::Base>().ground.filter(|g| focus.kind == crate::universe::PLANET && g.0 == focus.planet) {
        let mut uni = ctx.world.res_mut::<Universe>();
        ctx.world.res_mut::<Cam>().look(fowlr::glam::DVec3::new(on[0] as f64, on[1] as f64, on[2] as f64), &mut uni, crate::universe::game_time());
    }
}
