//! The interface layer: where you are, what you point at, what you picked.

use crate::cam::{Cam, View};
use crate::pick::Picks;
use crate::ui;
use crate::universe::{Focus, Universe, GALAXY, PLANET, POINT, STAR};
use crate::UI;
use cosmos_core::units::{M_PER_AU, M_PER_KLY, M_PER_LY};
use fowlr::prelude::*;

#[derive(Component, Default)]
#[fowlr(default)]
pub struct Hud {
    pub fullscreen: bool,
    /// The selection card's entrance, 0 hidden to 1 shown.
    pub card: f32,
    #[fowlr(skip)]
    pub card_for: Option<Focus>,
    #[fowlr(skip)]
    pub fonts: Option<(Font, Font)>,
}

/// The view the scene was drawn with this frame.
#[derive(Component, Default)]
pub struct Frame {
    #[fowlr(skip)]
    pub view: Option<View>,
}

const WHITE: Color = Color { r: 0.96, g: 0.97, b: 1.0, a: 0.96 };
const DIM: Color = Color { r: 0.70, g: 0.78, b: 0.92, a: 0.62 };
const FAINT: Color = Color { r: 0.70, g: 0.78, b: 0.92, a: 0.34 };
const ACCENT: Color = Color { r: 0.48, g: 0.78, b: 1.0, a: 1.0 };
const GLASS: Color = Color { r: 0.035, g: 0.05, b: 0.085, a: 0.66 };
const EDGE: Color = Color { r: 0.62, g: 0.74, b: 1.0, a: 0.16 };

pub fn distance(m: f64) -> String {
    if m < 1.0e9 {
        let km = (m / 1000.0).round() as u64;
        let (hi, lo) = (km / 1000, km % 1000);
        if hi > 0 { format!("{hi},{lo:03} km") } else { format!("{lo} km") }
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

fn duration(s: f64) -> String {
    let h = s / 3600.0;
    if h < 48.0 {
        format!("{h:.1} hours")
    } else if h < 24.0 * 400.0 {
        format!("{:.0} days", h / 24.0)
    } else {
        format!("{:.1} years", h / (24.0 * 365.25))
    }
}

/// A name and a one-line description.
pub fn describe(uni: &mut Universe, f: &Focus) -> (String, String) {
    match f.kind {
        GALAXY => ("The Galaxy".into(), "Barred spiral  ·  100,000 light years across".into()),
        POINT => ("Deep space".into(), String::new()),
        STAR => match uni.system(f.star_id()) {
            Some(s) => {
                let worlds = match s.planets.len() {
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

/// Facts for the selection card: label, value, and an optional live progress.
fn facts(uni: &mut Universe, f: &Focus, t: f64) -> Vec<(&'static str, String, Option<f32>)> {
    match f.kind {
        STAR => match uni.system(f.star_id()) {
            Some(s) => {
                let st = &s.star;
                vec![
                    ("Surface", format!("{:.0} K", st.temp_k), None),
                    ("Radius", format!("{:.2} suns", st.radius_m / cosmos_core::units::SUN_RADIUS_M), None),
                    ("Luminosity", format!("{:.3} suns", st.lum), None),
                ]
            }
            None => Vec::new(),
        },
        PLANET => match uni.system(f.star_id()).and_then(|s| s.planets.get(f.planet as usize)) {
            Some(p) => {
                let year = ((t / p.period_s + p.phase as f64).rem_euclid(1.0)) as f32;
                let day = ((t / p.day_s).rem_euclid(1.0)) as f32;
                vec![
                    ("Radius", format!("{:.0} km", p.radius_m / 1000.0), None),
                    ("Orbit", distance(p.orbit_m), None),
                    ("Year", duration(p.period_s), Some(year)),
                    ("Day", duration(p.day_s), Some(day)),
                ]
            }
            None => Vec::new(),
        },
        GALAXY => vec![("Stars", "about 200 billion".into(), None)],
        _ => Vec::new(),
    }
}

fn ui_point(ctx: &Ctx, canvas: Vec2) -> Vec2 {
    ctx.input
        .layers
        .iter()
        .find(|l| l.id == UI)
        .map_or(canvas, |l| l.to_layer(canvas))
}

/// A length of canvas pixels at `at`, in interface units.
fn ui_len(ctx: &Ctx, at: Vec2, len: f32) -> f32 {
    ui_point(ctx, at + vec2(len, 0.0)).x - ui_point(ctx, at).x
}

fn fade(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

fn width(ctx: &mut Ctx, text: &str, font: Font, size: f32) -> f32 {
    ctx.text_size(UI, &TextBlock::new(text, font, size, WHITE), f32::INFINITY).x
}

/// A key cap followed by what it does; returns the x after it.
fn hint(ctx: &mut Ctx, bold: Font, reg: Font, x: f32, y: f32, key: &str, action: &str) -> f32 {
    let kw = width(ctx, key, bold, 12.0) + 14.0;
    ui::panel(ctx, Rect::new(x, y, kw, 22.0), 5.0, Color::rgba(1.0, 1.0, 1.0, 0.06), Color::rgba(1.0, 1.0, 1.0, 0.18));
    ctx.draw.text(UI, vec2(x + 7.0, y + 4.0), 12.0, DIM, key).font(bold);
    ctx.draw.text(UI, vec2(x + kw + 8.0, y + 4.0), 13.0, FAINT, action).font(reg);
    x + kw + 8.0 + width(ctx, action, reg, 13.0) + 22.0
}

pub fn draw(ctx: &mut Ctx) {
    let loaded = ctx.world.res::<Hud>().fonts;
    let (reg, bold) = match loaded {
        Some(f) => f,
        None => {
            let f = (ctx.font("fonts/Inter-Regular.ttf"), ctx.font("fonts/Inter-SemiBold.ttf"));
            ctx.world.res_mut::<Hud>().fonts = Some(f);
            f
        }
    };
    let view_ui = ctx.view(UI);
    let left = (1920.0 - view_ui.x) * 0.5 + 44.0;
    let top = (1080.0 - view_ui.y) * 0.5 + 38.0;
    let right = left + view_ui.x - 88.0;
    let bottom = top + view_ui.y - 76.0;
    let Some(view) = ctx.world.res::<Frame>().view else {
        return;
    };
    let (focus, travelling) = {
        let c = ctx.world.res::<Cam>();
        (c.focus, c.pivot_on)
    };
    let (hover, hover_at, hover_r, selected, items) = {
        let p = ctx.world.res::<Picks>();
        (p.hover, p.hover_at, p.hover_radius, p.selected, p.items.clone())
    };
    let time = ctx.time as f32;
    let dt = ctx.dt.min(0.1);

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
    // Planets in view get a marker and a name while they are too small to see.
    let markers: Vec<(Focus, Vec2, f32, String)> = if focus.kind >= STAR {
        items
            .iter()
            .filter(|p| p.focus.kind == PLANET && p.radius <= 7.5)
            .map(|p| (p.focus, p.at, p.radius, describe(&mut uni, &p.focus).0))
            .collect()
    } else {
        Vec::new()
    };
    let card_for = ctx.world.res::<Hud>().card_for;
    let card_focus = selected.or(card_for);
    let card = card_focus.map(|s| {
        let (name, sub) = describe(&mut uni, &s);
        let d = uni.place(&s, view.t).minus(&view.eye).length();
        (s, name, sub, d, facts(&mut uni, &s, view.t))
    });
    drop(uni);

    // Card entrance: eases in when something is selected, out when it is cleared.
    {
        let mut hud = ctx.world.res_mut::<Hud>();
        if selected.is_some() && hud.card_for != selected {
            hud.card_for = selected;
            hud.card = 0.0;
        }
        let goal = if selected.is_some() { 1.0 } else { 0.0 };
        hud.card += (goal - hud.card) * (1.0 - (-dt * 10.0).exp());
        if selected.is_none() && hud.card < 0.01 {
            hud.card_for = None;
        }
    }
    let card_t = ctx.world.res::<Hud>().card;

    // Title and breadcrumb.
    ctx.draw.text(UI, vec2(left, top), 20.0, WHITE, "C O S M O S").font(bold);
    let mut x = left;
    for (i, c) in crumbs.iter().enumerate() {
        let last = i + 1 == crumbs.len();
        let color = if last { DIM } else { FAINT };
        ctx.draw.text(UI, vec2(x, top + 34.0), 14.0, color, c.as_str()).font(reg);
        x += width(ctx, c, reg, 14.0);
        if !last {
            ctx.draw.text(UI, vec2(x + 9.0, top + 34.0), 14.0, FAINT, "›").font(reg);
            x += 26.0;
        }
    }

    // Planet markers.
    for (f, at, _, name) in &markers {
        let at = ui_point(ctx, *at);
        let lit = Some(*f) == hover || Some(*f) == selected;
        let a = if lit { 0.95 } else { 0.5 };
        ui::ring(ctx, at, 9.0, 1.2, fade(ACCENT, a), fade(ACCENT, 0.05));
        if !lit {
            ctx.draw.text(UI, at + vec2(15.0, -8.0), 13.0, fade(DIM, 0.9), name.as_str()).font(reg);
        }
    }

    // Selection ring, breathing slowly.
    if let Some(s) = selected.filter(|s| *s != focus) {
        if let Some(p) = items.iter().find(|p| p.focus == s) {
            let at = ui_point(ctx, p.at);
            let r = ui_len(ctx, p.at, p.radius).max(9.0) + 6.0 + (time * 2.2).sin() * 1.5;
            ui::ring(ctx, at, r, 1.5, ACCENT, Color::rgba(0.0, 0.0, 0.0, 0.0));
        }
    }

    // Hover: a ring and a label pill beside the thing under the pointer.
    if let (Some((name, sub)), Some(h)) = (hover_text, hover.filter(|h| *h != focus)) {
        let at = ui_point(ctx, hover_at);
        let hover_r = ui_len(ctx, hover_at, hover_r);
        if Some(h) != selected {
            ui::ring(ctx, at, hover_r.max(8.0) + 5.0, 1.2, fade(WHITE, 0.8), Color::rgba(1.0, 1.0, 1.0, 0.04));
        }
        let pos = at + vec2(hover_r.max(8.0) + 18.0, -22.0);
        let w = width(ctx, &name, bold, 16.0).max(width(ctx, &sub, reg, 12.0)) + 24.0;
        let h = if sub.is_empty() { 32.0 } else { 50.0 };
        ui::panel(ctx, Rect::new(pos.x, pos.y, w, h), 8.0, GLASS, EDGE);
        ctx.draw.text(UI, pos + vec2(12.0, 7.0), 16.0, WHITE, name).font(bold);
        if !sub.is_empty() {
            ctx.draw.text(UI, pos + vec2(12.0, 28.0), 12.0, DIM, sub).font(reg);
        }
    }

    // Selection card, sliding in from the right.
    if let Some((s, name, sub, d, facts)) = card {
        let ease = 1.0 - (1.0 - card_t).powi(3);
        let w = 360.0;
        let rows = facts.len() as f32;
        let travel_row = s != focus;
        let h = 112.0 + rows * 30.0 + if travel_row { 48.0 } else { 0.0 };
        let x = right - w + (1.0 - ease) * 40.0;
        let y = top;
        let a = card_t;
        ui::panel(ctx, Rect::new(x, y, w, h), 14.0, fade(GLASS, a), fade(EDGE, a));
        ui::panel(ctx, Rect::new(x + 20.0, y + 24.0, 3.0, 30.0), 1.5, fade(ACCENT, a), Color::rgba(0.0, 0.0, 0.0, 0.0));
        ctx.draw.text(UI, vec2(x + 34.0, y + 20.0), 24.0, fade(WHITE, a), name).font(bold);
        ctx.draw.text(UI, vec2(x + 34.0, y + 52.0), 13.0, fade(DIM, a), sub).font(reg);
        let mut ry = y + 88.0;
        let mut row = |ctx: &mut Ctx, label: &str, value: String, progress: Option<f32>| {
            ctx.draw.text(UI, vec2(x + 24.0, ry), 13.0, fade(FAINT, a), label).font(reg);
            ctx.draw.text(UI, vec2(x + w - 24.0, ry), 13.0, fade(WHITE, a), value).align(1.0).font(reg);
            if let Some(p) = progress {
                ui::bar(ctx, Rect::new(x + 120.0, ry + 7.0, 90.0, 3.0), p, fade(Color::rgba(1.0, 1.0, 1.0, 0.1), a), fade(ACCENT, a));
            }
            ry += 30.0;
        };
        row(ctx, "Distance", distance(d), None);
        for (label, value, progress) in facts {
            row(ctx, label, value, progress);
        }
        if travel_row {
            let by = y + h - 46.0;
            ui::panel(ctx, Rect::new(x + 16.0, by, w - 32.0, 32.0), 8.0, fade(Color::rgba(0.48, 0.78, 1.0, 0.12), a), fade(Color::rgba(0.48, 0.78, 1.0, 0.35), a));
            ctx.draw.text(UI, vec2(x + w * 0.5, by + 8.0), 13.0, fade(ACCENT, a), "Enter  ·  double-click to travel").align(0.5).font(bold);
        }
    }

    // Travelling: a pulsing dot under the breadcrumb.
    if travelling {
        let pulse = 0.5 + 0.5 * (time * 5.0).sin();
        ui::dot(ctx, vec2(left + 5.0, top + 68.0), 7.0, fade(ACCENT, 0.5 + 0.5 * pulse));
        ctx.draw.text(UI, vec2(left + 18.0, top + 61.0), 13.0, ACCENT, "Travelling").font(reg);
    }

    // Scale and hints along the bottom.
    let mut hx = left;
    for (key, action) in [("Drag", "orbit"), ("Scroll", "zoom to pointer"), ("Click", "select"), ("Esc", "back"), ("M", "sound"), ("F11", "fullscreen")] {
        hx = hint(ctx, bold, reg, hx, bottom, key, action);
    }
    ctx.draw.text(UI, vec2(right, bottom + 4.0), 13.0, FAINT, format!("View  {}", distance(view.dist))).align(1.0).font(reg);
}
