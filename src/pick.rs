//! Pointing at things: hover, selection, and the clicks and keys that travel.

use crate::cam::{Cam, View};
use crate::frontier::{address, Frontier};
use cosmos_core::address::Address;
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
    /// The address last put in the page's link.
    #[fowlr(skip)]
    pub shown: Option<String>,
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
    // Esc closes the help card first (the interface handles that).
    let help = ctx.world.res::<crate::hud::Hud>().help;
    let back = (ctx.input.pressed(Key::Escape) || ctx.input.pressed(Key::Backspace)) && !typing && !help;
    let key = |k: Key| ctx.input.pressed(k) && !typing;
    let (galaxy, copy, paste, home) = (key(Key::G), key(Key::C), key(Key::V), key(Key::H));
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
    if galaxy && focus.kind != GALAXY {
        go = Some((Focus::galaxy(), true));
    }
    // Addresses: C copies the selected place's (or the one you are at), V flies to one.
    let time = now as f32;
    if copy {
        if let Some(addr) = selected.or(Some(focus)).as_ref().and_then(address) {
            let text = crate::platform::share(&addr);
            ctx.host.set_clipboard(&text);
            let what = if text == addr { "" } else { "a link to " };
            ctx.world.res_mut::<Frontier>().say(format!("Copied {what}{addr}"), true, time);
        }
    }
    if paste {
        match ctx.host.clipboard().and_then(|text| resolve(&mut ctx.world.res_mut::<Universe>(), &text)) {
            Some(to) => go = Some((to, true)),
            None => ctx.world.res_mut::<Frontier>().say("No address on the clipboard", false, time),
        }
    }
    // Home: the first planet you claimed.
    if home {
        let first = {
            let fr = ctx.world.res::<Frontier>();
            fr.places.values().filter(|p| fr.mine(p)).map(|p| p.addr.clone()).min()
        };
        match first.and_then(|a| resolve(&mut ctx.world.res_mut::<Universe>(), &a)) {
            Some(to) => go = Some((to, true)),
            None => ctx.world.res_mut::<Frontier>().say("No home yet: claim a planet first", false, time),
        }
    }
    // The page's link: one that names somewhere else (at the start, or pasted into the
    // address bar) flies there; otherwise it follows where you are.
    let link = crate::platform::link();
    let shown = ctx.world.res::<Picks>().shown.clone();
    if link.is_some() && link != shown {
        if let Some(to) = link.as_deref().and_then(|l| resolve(&mut ctx.world.res_mut::<Universe>(), l)) {
            go = Some((to, true));
        }
        ctx.world.res_mut::<Picks>().shown = link;
    } else {
        let here = address(&focus);
        if here != shown {
            crate::platform::show(here.as_deref());
            ctx.world.res_mut::<Picks>().shown = here;
        }
    }
    if let Some((to, arrive)) = go {
        travel(ctx, to, arrive);
    }
}

/// A pasted address (or a link ending in one) as a place, if it names a star or planet that
/// exists.
fn resolve(uni: &mut Universe, text: &str) -> Option<Focus> {
    let a = Address::decode(text.rsplit('#').next()?.trim())?;
    uni.star(a.star)?;
    match a.planet {
        Some(p) => (p < uni.system(a.star)?.planets.len() as u32).then(|| Focus::planet(a.star, p as usize)),
        None => Some(Focus::star(a.star)),
    }
}

/// Flies to `to`; with `arrive`, all the way in, facing its lit side, and selects it.
pub fn travel(ctx: &mut Ctx, to: Focus, arrive: bool) {
    let t = crate::universe::game_time();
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
