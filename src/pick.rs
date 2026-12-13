//! Pointing at things: hover, selection, and the clicks and keys that travel.

use crate::cam::{Cam, View};
use crate::universe::{Focus, Universe, GALAXY, PLANET, POINT, STAR};
use cosmos_core::units::M_PER_KLY;
use fowlr::glam::DVec3;
use fowlr::prelude::*;

/// Something drawn this frame that the pointer can land on.
#[derive(Clone, Copy, Debug)]
pub struct Pick {
    pub focus: Focus,
    /// Canvas pixels.
    pub at: Vec2,
    /// Its drawn radius in pixels.
    pub radius: f32,
    /// Metres from the eye.
    pub dist: f64,
    /// Preference when several are under the pointer.
    pub weight: f32,
}

#[derive(Component, Default)]
#[fowlr(default)]
pub struct Picks {
    #[fowlr(skip)]
    pub items: Vec<Pick>,
    pub hover: Option<Focus>,
    /// Where the hovered thing is, canvas pixels.
    pub hover_at: Vec2,
    pub hover_radius: f32,
    pub selected: Option<Focus>,
    /// The point of the galaxy's disc under the pointer, kly.
    pub disc: Option<[f64; 3]>,
    pub last_click: f32,
}

/// Finds what is under the pointer, from the picks the last frame drew.
pub fn hover(ctx: &mut Ctx, view: &View) {
    let cursor = ctx.input.cursor;
    // A scripted run (tools/capture/journey.py) moves the pointer by events alone, which the
    // engine never counts as the pointer entering the window.
    let scripted = std::env::var_os("COSMOS_SCRIPTED").is_some();
    let outside = (ctx.input.cursor_left && !scripted) || ctx.ui.busy();
    let mut picks = ctx.world.res_mut::<Picks>();
    let mut best: Option<(f32, Pick)> = None;
    if !outside {
        for p in &picks.items {
            let d = p.at.distance(cursor);
            let reach = p.radius + 10.0;
            if d > reach {
                continue;
            }
            // Inside a drawn disc beats near it; nearer to the eye beats farther; then weight.
            let inside = d <= p.radius;
            let score = if inside { 1000.0 - (p.dist.log10() as f32) * 10.0 } else { 0.0 } + p.weight.ln_1p() * 4.0 - d;
            if best.is_none_or(|(s, _)| score > s) {
                best = Some((score, *p));
            }
        }
    }
    picks.hover = best.map(|(_, p)| p.focus);
    if let Some((_, p)) = best {
        picks.hover_at = p.at;
        picks.hover_radius = p.radius;
    }
    // The disc under the pointer, for zooming into empty regions.
    picks.disc = None;
    if !outside {
        let eye = view.eye.galaxy();
        let ray = view.ray(cursor);
        if ray.y.abs() > 1e-6 {
            let s = -eye.y / ray.y;
            if s > 0.0 {
                let hit = eye + ray * s;
                if DVec3::new(hit.x, 0.0, hit.z).length() < 60.0 {
                    picks.disc = Some(hit.to_array());
                }
            }
        }
    }
}

/// Clicks, keys and wheel targeting.
pub fn update(ctx: &mut Ctx) {
    let t = crate::universe::game_time();
    let released = ctx.input.mouse_released(Mouse::Left) && !ctx.ui.busy();
    let dragged = ctx.world.res::<Cam>().drag_travel > 4.0;
    let scroll_in = ctx.input.scroll > 0.0 && !ctx.ui.busy();
    let typing = ctx.ui.keyboard_owned();
    let enter = ctx.input.pressed(Key::Enter) && !typing;
    let back = ctx.input.pressed(Key::Escape) && !typing;
    let now = ctx.time;
    let (hover, selected, disc, last_click) = {
        let p = ctx.world.res::<Picks>();
        (p.hover, p.selected, p.disc, p.last_click)
    };
    let focus = ctx.world.res::<Cam>().focus;
    let mut go: Option<(Focus, bool)> = None;
    if released && !dragged {
        match hover {
            Some(h) => {
                let double = selected == Some(h) && now - last_click < 0.4;
                ctx.world.res_mut::<Picks>().selected = Some(h);
                if double {
                    go = Some((h, true));
                }
            }
            None => {
                ctx.world.res_mut::<Picks>().selected = None;
                if matches!(focus.kind, GALAXY | POINT) {
                    if let Some(d) = disc {
                        go = Some((Focus::point(DVec3::from_array(d)), true));
                    }
                }
            }
        }
        ctx.world.res_mut::<Picks>().last_click = now;
    }
    if enter {
        if let Some(s) = selected {
            go = Some((s, true));
        }
    }
    if scroll_in {
        // The wheel zooms toward what the pointer is on.
        if let Some(h) = hover {
            if h != focus {
                go = Some((h, false));
            }
        } else if matches!(focus.kind, GALAXY | POINT) {
            if let Some(d) = disc {
                let d = DVec3::from_array(d);
                let current = if focus.kind == POINT { DVec3::from_array(focus.point) } else { DVec3::ZERO };
                let dist_kly = ctx.world.res::<Cam>().ln_dist.exp() / M_PER_KLY;
                if (d - current).length() > dist_kly * 0.04 {
                    go = Some((Focus::point(d), false));
                }
            }
        }
    }
    if back {
        if selected.is_some() {
            ctx.world.res_mut::<Picks>().selected = None;
        } else if focus.kind != GALAXY {
            let parent = match focus.kind {
                PLANET => focus.parent(),
                STAR => {
                    let mut uni = ctx.world.res_mut::<Universe>();
                    Focus::point(uni.place(&focus, t).galaxy())
                }
                _ => Focus::galaxy(),
            };
            go = Some((parent, true));
        }
    }
    if let Some((to, arrive)) = go {
        let mut uni = ctx.world.res_mut::<Universe>();
        let d = if arrive { Some(uni.arrival_distance(&to)) } else { None };
        let mut cam = ctx.world.res_mut::<Cam>();
        cam.travel(to, d, &mut uni, t);
        if arrive {
            cam.face_lit(&mut uni, &to, t);
            drop(cam);
            drop(uni);
            ctx.world.res_mut::<Picks>().selected = if matches!(to.kind, STAR | PLANET) { Some(to) } else { None };
        }
    }
}
