//! The interface layer: where you are, what you point at, what you picked.

use crate::cam::{Cam, View};
use crate::pick::Picks;
use crate::universe::{Focus, Universe, GALAXY, PLANET, POINT, STAR};
use crate::UI;
use cosmos_core::units::{M_PER_AU, M_PER_KLY, M_PER_LY};
use fowlr::prelude::*;

#[derive(Component, Default)]
#[fowlr(default)]
pub struct Hud {
    pub fullscreen: bool,
}

/// The view the scene was drawn with this frame.
#[derive(Component, Default)]
pub struct Frame {
    #[fowlr(skip)]
    pub view: Option<View>,
}

const DIM: Color = Color { r: 0.72, g: 0.8, b: 1.0, a: 0.55 };
const ACCENT: Color = Color { r: 0.55, g: 0.78, b: 1.0, a: 1.0 };

pub fn distance(m: f64) -> String {
    if m < 1.0e7 {
        format!("{:.0} km", m / 1000.0)
    } else if m < 0.05 * M_PER_AU {
        format!("{:.1} million km", m / 1.0e9)
    } else if m < 0.05 * M_PER_LY {
        format!("{:.2} AU", m / M_PER_AU)
    } else if m < 1000.0 * M_PER_LY {
        format!("{:.1} ly", m / M_PER_LY)
    } else {
        format!("{:.1} kly", m / M_PER_KLY)
    }
}

/// A name and a one-line description.
pub fn describe(uni: &mut Universe, f: &Focus) -> (String, String) {
    match f.kind {
        GALAXY => ("The Galaxy".into(), "Barred spiral, 100,000 light years across".into()),
        POINT => ("Deep space".into(), String::new()),
        STAR => match uni.system(f.star_id()) {
            Some(s) => {
                let n = s.planets.len();
                let worlds = match n {
                    0 => "no planets".to_string(),
                    1 => "1 planet".to_string(),
                    n => format!("{n} planets"),
                };
                (s.star.name.clone(), format!("{}  ·  {worlds}", s.star.class.label()))
            }
            None => ("Unknown star".into(), String::new()),
        },
        PLANET => match uni.system(f.star_id()).and_then(|s| s.planets.get(f.planet as usize)) {
            Some(p) => (p.name.clone(), format!("{}  ·  {:.0} °C", p.kind.label(), p.temp_k - 273.15)),
            None => ("Unknown world".into(), String::new()),
        },
        _ => (String::new(), String::new()),
    }
}

fn ui_point(ctx: &Ctx, canvas: Vec2) -> Vec2 {
    ctx.input
        .layers
        .iter()
        .find(|l| l.id == UI)
        .map_or(canvas, |l| l.to_layer(canvas))
}

pub fn draw(ctx: &mut Ctx) {
    let view_ui = ctx.view(UI);
    let left = (1920.0 - view_ui.x) * 0.5 + 48.0;
    let top = (1080.0 - view_ui.y) * 0.5 + 40.0;
    let right = left + view_ui.x - 96.0;
    let Some(view) = ctx.world.res::<Frame>().view else {
        return;
    };
    let focus = ctx.world.res::<Cam>().focus;
    let (hover, hover_at, hover_r, selected) = {
        let p = ctx.world.res::<Picks>();
        (p.hover, p.hover_at, p.hover_radius, p.selected)
    };

    // Breadcrumb: where the camera is.
    let mut uni = ctx.world.res_mut::<Universe>();
    let mut crumbs = vec!["Galaxy".to_string()];
    if focus.kind == POINT {
        crumbs.push("Deep space".into());
    }
    if focus.kind >= STAR {
        crumbs.push(describe(&mut uni, &Focus::star(focus.star_id())).0);
    }
    if focus.kind == PLANET {
        crumbs.push(describe(&mut uni, &focus).0);
    }
    let hover_text = hover.map(|h| describe(&mut uni, &h));
    let selected_text = selected.map(|s| describe(&mut uni, &s));
    let selected_dist = selected.map(|s| uni.place(&s, view.t).minus(&view.eye).length());
    drop(uni);

    ctx.draw.text(UI, vec2(left, top), 26.0, Color::rgba(1.0, 1.0, 1.0, 0.92), "C O S M O S");
    ctx.draw.text(UI, vec2(left, top + 36.0), 16.0, DIM, crumbs.join("   ›   "));

    // Hover label beside the thing under the pointer.
    if let (Some((name, sub)), Some(h)) = (hover_text, hover) {
        if Some(h) != selected {
            let at = ui_point(ctx, hover_at + vec2(hover_r + 14.0, -14.0));
            ctx.draw.text(UI, at, 19.0, Color::rgba(1.0, 1.0, 1.0, 0.95), name);
            ctx.draw.text(UI, at + vec2(0.0, 24.0), 14.0, DIM, sub);
        }
    }

    // Selection card.
    if let (Some((name, sub)), Some(d)) = (selected_text, selected_dist) {
        let x = right - 380.0;
        let y = top;
        ctx.draw.rect(UI, Rect::new(x, y, 380.0, 132.0), Color::rgba(0.03, 0.05, 0.09, 0.62));
        ctx.draw.rect(UI, Rect::new(x, y, 3.0, 132.0), ACCENT);
        ctx.draw.text(UI, vec2(x + 24.0, y + 20.0), 26.0, Color::WHITE, name);
        ctx.draw.text(UI, vec2(x + 24.0, y + 56.0), 15.0, DIM, sub);
        ctx.draw.text(UI, vec2(x + 24.0, y + 84.0), 15.0, DIM, format!("Distance  {}", distance(d)));
        if selected != Some(focus) {
            ctx.draw.text(UI, vec2(x + 24.0, y + 106.0), 14.0, ACCENT, "Enter or double-click to travel");
        }
    }

    // Help line.
    let bottom = top + view_ui.y - 104.0;
    ctx.draw.text(
        UI,
        vec2(left, bottom),
        15.0,
        DIM,
        "Drag to orbit    Scroll to zoom toward the pointer    Click to select    Esc to go back    F11 fullscreen",
    );
    let _ = view;
}
