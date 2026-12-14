//! The interface layer: where you are, what you point at, what you picked.

use crate::cam::{Cam, View};
use crate::frontier::Frontier;
use crate::pick::Picks;
use crate::ui;
use crate::universe::{Focus, Universe, GALAXY, PLANET, POINT, STAR};
use crate::UI;
use cosmos_core::units::{M_PER_AU, M_PER_KLY, M_PER_LY};
use fowlr::prelude::*;
use fowlr::Ui;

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
    /// The name typed so far for a world you discovered.
    #[fowlr(skip)]
    pub draft: String,
    /// The help card (F1), and whether it opened by itself on a first run.
    pub help: bool,
    #[fowlr(skip)]
    pub help_checked: bool,
    /// Photo mode (P): no interface at all, and when it began.
    pub photo: bool,
    #[fowlr(skip)]
    pub photo_at: f32,
    /// The call sign being typed, while its editor is open.
    #[fowlr(skip)]
    pub callsign: Option<String>,
}

/// The view the scene was drawn with this frame.
#[derive(Component, Default)]
pub struct Frame {
    #[fowlr(skip)]
    pub view: Option<View>,
}

pub const WHITE: Color = Color { r: 0.96, g: 0.97, b: 1.0, a: 0.96 };
pub const DIM: Color = Color { r: 0.70, g: 0.78, b: 0.92, a: 0.62 };
pub const FAINT: Color = Color { r: 0.70, g: 0.78, b: 0.92, a: 0.34 };
pub const ACCENT: Color = Color { r: 0.48, g: 0.78, b: 1.0, a: 1.0 };
pub const GLASS: Color = Color { r: 0.035, g: 0.05, b: 0.085, a: 0.66 };
pub const EDGE: Color = Color { r: 0.62, g: 0.74, b: 1.0, a: 0.16 };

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

pub fn ui_point(ctx: &Ctx, canvas: Vec2) -> Vec2 {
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

pub fn text_width(ctx: &mut Ctx, text: &str, font: Font, size: f32) -> f32 {
    ctx.text_size(UI, &TextBlock::new(text, font, size, WHITE), f32::INFINITY).x
}

/// A discoverer's name, when it has one, over the catalogue name (kept in the subtitle).
pub fn named(fr: &Frontier, f: &Focus, (name, sub): (String, String)) -> (String, String) {
    match fr.place(f).and_then(|p| p.name.clone()) {
        Some(given) => (given, if sub.is_empty() { name } else { format!("{name}  ·  {sub}") }),
        None => (name, sub),
    }
}

/// The pilot and their bank at the top right; a toast above the hints.
fn frontier_bar(ctx: &mut Ctx, (reg, bold): (Font, Font), right: f32, top: f32, time: f32) {
    let (online, callsign, colour, bank, others, toast, relays) = {
        let f = ctx.world.res::<Frontier>();
        (f.online && f.pilot != 0, f.callsign.clone(), f.colour, f.bank, f.pilots.len(), f.toast.clone(), f.relays)
    };
    if !online {
        ui::dot(ctx, vec2(right - 6.0, top + 12.0), 6.0, Color::rgba(0.7, 0.75, 0.85, 0.35));
        ctx.draw.text(UI, vec2(right - 18.0, top + 4.0), 13.0, FAINT, "Frontier offline").align(1.0).font(reg);
    } else {
        // Resources, right to left, then the pilot.
        let mut x = right;
        for i in (0..5).rev() {
            let text = format!("{:.0}", bank[i].floor());
            let tw = text_width(ctx, &text, bold, 14.0);
            ctx.draw.text(UI, vec2(x - tw, top + 3.0), 14.0, WHITE, text).font(bold);
            ui::dot(ctx, vec2(x - tw - 11.0, top + 12.0), 6.0, crate::inspector::RES_COLOURS[i]);
            x -= tw + 34.0;
        }
        let pulse = 0.75 + 0.25 * (time * 2.0).sin();
        // In a browser, how the line to other pilots is doing.
        let who = match relays {
            (_, 0) => callsign.clone(),
            (0, _) => format!("{callsign}   ·   linking"),
            _ if others > 0 => format!("{callsign}   ·   {others} online"),
            _ => format!("{callsign}   ·   linked"),
        };
        let ww = text_width(ctx, &who, reg, 14.0);
        // Your call sign: click it to change it.
        let hit = ctx.ui.hit(ctx.input, Ui::id("callsign"), UI, Rect::new(x - ww - 30.0, top - 4.0, ww + 30.0, 28.0), 1.0);
        ctx.draw.text(UI, vec2(x - 6.0, top + 3.0), 14.0, if hit.hovered { WHITE } else { DIM }, who.as_str()).align(1.0).font(reg);
        ui::dot(ctx, vec2(x - ww - 18.0, top + 12.0), 7.0, Color::rgba(colour[0], colour[1], colour[2], pulse));
        if hit.clicked {
            let mut hud = ctx.world.res_mut::<Hud>();
            hud.callsign = if hud.callsign.is_some() { None } else { Some(callsign.clone()) };
        }
    }
    // A toast, fading after a few seconds.
    if let Some((text, at, good)) = toast {
        let age = time - at;
        if age < 3.5 {
            let a = (age / 0.15).min(1.0) * (1.0 - ((age - 2.8) / 0.7).clamp(0.0, 1.0));
            let view_ui = ctx.view(UI);
            let cx = 960.0;
            let y = (1080.0 + view_ui.y) * 0.5 - 140.0 + (1.0 - a) * 8.0;
            let w = text_width(ctx, &text, bold, 15.0) + 48.0;
            let tint = if good { ACCENT } else { Color::rgba(1.0, 0.55, 0.45, 1.0) };
            ui::panel(ctx, Rect::new(cx - w * 0.5, y, w, 38.0), 19.0, fade(GLASS, a), fade(tint, 0.5 * a));
            ctx.draw.text(UI, vec2(cx, y + 10.0), 15.0, fade(WHITE, a), text).align(0.5).font(bold);
        }
    }
}

/// A small card under the call sign for typing a new one.
fn callsign_editor(ctx: &mut Ctx, (reg, bold): (Font, Font), r: Rect, mut draft: String) {
    ui::block(ctx, r);
    ui::panel(ctx, r, 12.0, Color::rgba(0.05, 0.07, 0.11, 0.96), EDGE);
    ctx.draw.text(UI, vec2(r.x + 18.0, r.y + 16.0), 12.0, FAINT, "Your call sign  ·  3 to 16 letters, digits, hyphens").font(reg);
    let field = Rect::new(r.x + 14.0, r.y + 40.0, r.w - 28.0, 32.0);
    ui::panel(ctx, field, 8.0, Color::rgba(0.0, 0.0, 0.0, 0.35), fade(ACCENT, 0.6));
    let resp = ctx.text_field("callsign field", UI, Rect::new(field.x + 8.0, field.y + 5.0, field.w - 16.0, 22.0), &mut draft);
    let submitted = resp.finished.last().map(|f| f.value.clone());
    let save = ui::button(ctx, "callsign save", Rect::new(r.x + r.w - 110.0, r.y + 84.0, 96.0, 30.0), "Save", bold, !draft.trim().is_empty(), 1.0).clicked;
    let cancel = ui::button(ctx, "callsign cancel", Rect::new(r.x + r.w - 214.0, r.y + 84.0, 96.0, 30.0), "Cancel", reg, true, 1.0).clicked;
    let chosen = submitted.filter(|v| !v.trim().is_empty()).or(save.then(|| draft.clone()));
    let mut hud = ctx.world.res_mut::<Hud>();
    hud.callsign = if cancel || chosen.is_some() { None } else { Some(draft) };
    drop(hud);
    if let Some(c) = chosen {
        ctx.world.res_mut::<Frontier>().pending_callsign = Some(c.clone());
        crate::frontier::send(ctx, cosmos_proto::Request::Callsign { callsign: c });
    }
}

/// A key cap followed by what it does; returns the x after it.
fn hint(ctx: &mut Ctx, bold: Font, reg: Font, x: f32, y: f32, key: &str, action: &str) -> f32 {
    let kw = text_width(ctx, key, bold, 12.0) + 14.0;
    ui::panel(ctx, Rect::new(x, y, kw, 22.0), 5.0, Color::rgba(1.0, 1.0, 1.0, 0.06), Color::rgba(1.0, 1.0, 1.0, 0.18));
    ctx.draw.text(UI, vec2(x + 7.0, y + 4.0), 12.0, DIM, key).font(bold);
    ctx.draw.text(UI, vec2(x + kw + 8.0, y + 4.0), 13.0, FAINT, action).font(reg);
    x + kw + 8.0 + text_width(ctx, action, reg, 13.0) + 22.0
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
    let typing = ctx.ui.keyboard_owned();
    let time = ctx.time as f32;
    {
        let mut hud = ctx.world.res_mut::<Hud>();
        // A first run (no pilot yet) opens the help by itself.
        if !hud.help_checked {
            hud.help_checked = true;
            hud.help = ctx.world.res::<crate::frontier::Frontier>().first_run && std::env::var_os("COSMOS_SCRIPTED").is_none();
        }
        if ctx.input.pressed(Key::F1) && !typing {
            hud.help = !hud.help;
        }
        if ctx.input.pressed(Key::P) && !typing {
            hud.photo = !hud.photo;
            hud.photo_at = time;
            hud.help = false;
        }
        if hud.help && ctx.input.pressed(Key::Escape) && !typing {
            hud.help = false;
        }
    }
    let (photo, photo_at) = {
        let hud = ctx.world.res::<Hud>();
        (hud.photo, hud.photo_at)
    };
    if photo {
        // Nothing but a reminder that fades away.
        let a = 1.0 - ((time - photo_at - 1.5) / 0.8).clamp(0.0, 1.0);
        if a > 0.0 {
            let view_ui = ctx.view(UI);
            let y = (1080.0 + view_ui.y) * 0.5 - 70.0;
            ctx.draw.text(UI, vec2(960.0, y), 13.0, fade(DIM, a * 0.8), "Photo mode  ·  P to return").align(0.5).font(reg);
        }
        return;
    }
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
    let dt = ctx.dt.min(0.1);

    let fr = ctx.world.res::<Frontier>();
    let mut uni = ctx.world.res_mut::<Universe>();
    let mut crumbs = vec![("Galaxy".to_string(), Focus::galaxy())];
    if focus.kind == POINT {
        crumbs.push(("Deep space".into(), focus));
    }
    if focus.kind >= STAR {
        let star = Focus::star(focus.star_id());
        crumbs.push((named(&fr, &star, describe(&mut uni, &star)).0, star));
    }
    if focus.kind == PLANET {
        crumbs.push((named(&fr, &focus, describe(&mut uni, &focus)).0, focus));
    }
    let hover_text = hover.map(|h| named(&fr, &h, describe(&mut uni, &h)));
    // Planets in view get a marker and a name while they are too small to see; claimed ones
    // wear their owner's colour.
    let markers: Vec<(Focus, Vec2, f32, String, Option<[f32; 3]>)> = if focus.kind >= STAR {
        items
            .iter()
            .filter(|p| p.focus.kind == PLANET && p.radius <= 7.5)
            .map(|p| {
                let owner = fr.place(&p.focus).and_then(|pl| pl.owner.as_ref()).map(|o| o.colour);
                (p.focus, p.at, p.radius, named(&fr, &p.focus, describe(&mut uni, &p.focus)).0, owner)
            })
            .collect()
    } else {
        Vec::new()
    };
    let card_for = ctx.world.res::<Hud>().card_for;
    let card_focus = selected.or(card_for);
    let card = card_focus.map(|s| {
        let (name, sub) = named(&fr, &s, describe(&mut uni, &s));
        let d = uni.place(&s, view.t).minus(&view.eye).length();
        (s, name, sub, d, facts(&mut uni, &s, view.t))
    });
    drop(uni);
    drop(fr);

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
    // Every crumb but the last flies back up to it.
    let mut x = left;
    for (i, (c, f)) in crumbs.iter().enumerate() {
        let last = i + 1 == crumbs.len();
        let cw = text_width(ctx, c, reg, 14.0);
        let hit = if last { Default::default() } else { ctx.ui.hit(ctx.input, Ui::id(("crumb", i)), UI, Rect::new(x - 4.0, top + 30.0, cw + 8.0, 24.0), 1.0) };
        let color = if last { DIM } else if hit.hovered { WHITE } else { FAINT };
        ctx.draw.text(UI, vec2(x, top + 34.0), 14.0, color, c.as_str()).font(reg);
        if hit.clicked {
            crate::pick::travel(ctx, *f, true);
        }
        x += cw;
        if !last {
            ctx.draw.text(UI, vec2(x + 9.0, top + 34.0), 14.0, FAINT, "›").font(reg);
            x += 26.0;
        }
    }

    let pilot_labels = crate::presence::draw(ctx, (reg, bold), &view, &focus);

    // Planet markers. Seen from far off they bunch up around their star: a marker that would
    // sit on another is left out, and so is a label that would overlap another.
    let mut rings: Vec<Vec2> = Vec::new();
    let mut labels = pilot_labels;
    for (f, at, _, name, owner) in &markers {
        let at = ui_point(ctx, *at);
        let lit = Some(*f) == hover || Some(*f) == selected;
        if !lit && rings.iter().any(|r| r.distance(at) < 14.0) {
            continue;
        }
        rings.push(at);
        let a = if lit { 0.95 } else { 0.5 };
        let tint = owner.map_or(ACCENT, |c| Color::rgba(c[0], c[1], c[2], 1.0));
        ui::ring(ctx, at, 9.0, if owner.is_some() { 1.8 } else { 1.2 }, fade(tint, a), fade(tint, 0.05));
        let rect = Rect::new(at.x + 15.0, at.y - 8.0, text_width(ctx, name, reg, 13.0), 16.0);
        if !lit && !labels.iter().any(|l| !l.intersection(rect).is_empty()) {
            labels.push(rect);
            ctx.draw.text(UI, rect.pos(), 13.0, fade(DIM, 0.9), name.as_str()).font(reg);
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
        let w = text_width(ctx, &name, bold, 16.0).max(text_width(ctx, &sub, reg, 12.0)) + 24.0;
        let h = if sub.is_empty() { 32.0 } else { 50.0 };
        ui::panel(ctx, Rect::new(pos.x, pos.y, w, h), 8.0, GLASS, EDGE);
        ctx.draw.text(UI, pos + vec2(12.0, 7.0), 16.0, WHITE, name).font(bold);
        if !sub.is_empty() {
            ctx.draw.text(UI, pos + vec2(12.0, 28.0), 12.0, DIM, sub).font(reg);
        }
    }

    // The inspector, sliding in from the right; it makes way for the call-sign editor.
    let editing = ctx.world.res::<Hud>().callsign.is_some();
    if let Some((s, name, sub, d, facts)) = card.filter(|_| !editing) {
        crate::inspector::draw(ctx, (reg, bold), s, name, sub, d, facts, focus, right, top + 64.0, card_t);
    }

    frontier_bar(ctx, (reg, bold), right, top, time);

    // Travelling: a pulsing dot under the breadcrumb.
    if travelling {
        let pulse = 0.5 + 0.5 * (time * 5.0).sin();
        ui::dot(ctx, vec2(left + 5.0, top + 68.0), 7.0, fade(ACCENT, 0.5 + 0.5 * pulse));
        ctx.draw.text(UI, vec2(left + 18.0, top + 61.0), 13.0, ACCENT, "Travelling").font(reg);
    }

    // Scale and hints along the bottom.
    let mut hx = left;
    for (key, action) in [("Drag", "orbit"), ("Scroll", "zoom"), ("Click", "select"), ("Esc", "back"), ("G", "galaxy"), ("C", "copy address"), ("V", "go to address"), ("P", "photo"), ("F1", "help")] {
        hx = hint(ctx, bold, reg, hx, bottom, key, action);
    }
    ctx.draw.text(UI, vec2(right, bottom + 4.0), 13.0, FAINT, format!("View  {}", distance(view.dist))).align(1.0).font(reg);

    // The call-sign editor sits over everything but the help.
    let editing = ctx.world.res::<Hud>().callsign.clone();
    if let Some(draft) = editing {
        callsign_editor(ctx, (reg, bold), Rect::new(right - 340.0, top + 34.0, 340.0, 128.0), draft);
    }
    let show_help = ctx.world.res::<Hud>().help;
    if show_help {
        help(ctx, (reg, bold));
    }
}

/// The help card: the controls and how the Frontier works. Any click closes it.
fn help(ctx: &mut Ctx, (reg, bold): (Font, Font)) {
    let (w, h) = (760.0, 630.0);
    let (x, y) = (960.0 - w * 0.5, 540.0 - h * 0.5);
    let view_ui = ctx.view(UI);
    let screen = Rect::new((1920.0 - view_ui.x) * 0.5, (1080.0 - view_ui.y) * 0.5, view_ui.x, view_ui.y);
    if ctx.ui.hit(ctx.input, Ui::id("help"), UI, screen, 5.0).clicked {
        ctx.world.res_mut::<Hud>().help = false;
    }
    ui::panel(ctx, screen, 0.0, Color::rgba(0.0, 0.0, 0.0, 0.45), Color::rgba(0.0, 0.0, 0.0, 0.0));
    ui::panel(ctx, Rect::new(x, y, w, h), 18.0, Color::rgba(0.05, 0.07, 0.11, 0.92), EDGE);
    ctx.draw.text(UI, vec2(x + 40.0, y + 34.0), 13.0, ACCENT, "C O S M O S").font(bold);
    ctx.draw.text(UI, vec2(x + 40.0, y + 58.0), 24.0, WHITE, "A whole galaxy, from one seed").font(bold);
    ctx.draw.text(UI, vec2(x + 40.0, y + 94.0), 14.0, DIM, "Every star and world is generated and stays where it is, for everyone.").font(reg);

    let keys = [
        ("Drag", "orbit the view"),
        ("Scroll", "zoom toward the pointer"),
        ("Click", "select"),
        ("Enter", "travel to the selection"),
        ("Esc", "back out a level"),
        ("G", "the whole galaxy"),
        ("H", "home: a planet you hold"),
        ("C", "copy an address to share"),
        ("V", "fly to a copied address"),
        ("P", "photo mode"),
        ("M", "sound on or off"),
        ("F11", "fullscreen"),
    ];
    let mut ky = y + 144.0;
    ctx.draw.text(UI, vec2(x + 40.0, ky), 11.0, FAINT, "CONTROLS").font(bold);
    ky += 26.0;
    for (k, what) in keys {
        hint(ctx, bold, reg, x + 40.0, ky, k, what);
        ky += 33.0;
    }

    let fx = x + 400.0;
    let mut fy = y + 144.0;
    ctx.draw.text(UI, vec2(fx, fy), 11.0, FAINT, "THE FRONTIER").font(bold);
    fy += 26.0;
    let steps = [
        ("Discover", "Be the first to reach a star or planet and your call sign is on it for good. Name it while you are there."),
        ("Claim", "Claim a planet you are orbiting. The first is free; the next must lie within jump range of one you hold."),
        ("Build", "Extractors mine what the world yields, solar arrays make energy. Silos hold more, habitats add slots, beacons reach further."),
        ("Collect", "Bases work while you are away. Come back, collect, and build up."),
    ];
    for (i, (title, text)) in steps.iter().enumerate() {
        ui::dot(ctx, vec2(fx + 6.0, fy + 9.0), 6.0, crate::inspector::RES_COLOURS[i]);
        ctx.draw.text(UI, vec2(fx + 20.0, fy), 15.0, WHITE, *title).font(bold);
        ctx.draw.text(UI, vec2(fx + 20.0, fy + 22.0), 13.0, DIM, *text).wrap(300.0).font(reg);
        fy += 92.0;
    }
    ctx.draw.text(UI, vec2(960.0, y + h - 40.0), 12.0, FAINT, "F1 or click anywhere to close").align(0.5).font(reg);
}
