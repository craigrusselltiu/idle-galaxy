//! The inspector: the card on the right for what is selected. Facts from the seed, then the
//! Frontier: who found it, who holds it, and for your own worlds the base, its timers and its
//! stores. Rows are laid out first, so the card knows its height before it is drawn.

use crate::frontier::{self, base_now, Frontier};
use crate::hud::{distance, Hud, ACCENT, DIM, EDGE, FAINT, GLASS, WHITE};
use crate::ui;
use crate::universe::{Focus, Universe, PLANET, STAR};
use crate::UI;
use cosmos_proto::{build_secs, capacity, claim_cost, cost, planet_resource, rates, slots, Amounts, ModuleKind, Request, MAX_LEVEL, MODULES, RESOURCES};
use fowlr::prelude::*;

/// Resource colours, in `RESOURCES` order.
pub const RES_COLOURS: [Color; 5] = [
    Color { r: 0.86, g: 0.62, b: 0.42, a: 1.0 },
    Color { r: 0.42, g: 0.72, b: 1.0, a: 1.0 },
    Color { r: 0.52, g: 0.86, b: 0.46, a: 1.0 },
    Color { r: 0.86, g: 0.56, b: 1.0, a: 1.0 },
    Color { r: 1.0, g: 0.86, b: 0.38, a: 1.0 },
];

enum Action {
    Claim(String),
    Build(String, usize, ModuleKind),
    Collect(String),
}

enum Row {
    Fact(&'static str, String, Option<f32>),
    Divider(&'static str),
    Note(String, Color),
    Person(&'static str, String, [f32; 3]),
    Button(String, String, bool, Option<Action>),
    Module { label: String, level: u32, progress: Option<f32>, remaining: String, upgrade: Option<(String, bool, Action)> },
    Stores { stored: Amounts, cap: f64, rates: Amounts, idle: bool, collect: Action },
    BuildMenu(String, Vec<(ModuleKind, bool)>, usize),
    Naming(String),
}

impl Row {
    fn height(&self) -> f32 {
        match self {
            Row::Fact(..) | Row::Person(..) => 28.0,
            Row::Divider(_) => 34.0,
            Row::Note(..) => 24.0,
            Row::Button(..) => 46.0,
            Row::Module { progress, .. } => if progress.is_some() { 50.0 } else { 38.0 },
            Row::Stores { stored, rates, .. } => {
                let shown = (0..5).filter(|&i| stored[i] >= 0.5 || rates[i] > 0.0).count().clamp(1, 3);
                34.0 + 20.0 * shown as f32 + 8.0
            }
            Row::BuildMenu(..) => 118.0,
            Row::Naming(_) => 46.0,
        }
    }
}

fn short_time(secs: i64) -> String {
    let s = secs.max(0);
    if s < 60 {
        format!("{s}s")
    } else if s < 3600 {
        format!("{}m {:02}s", s / 60, s % 60)
    } else {
        format!("{}h {:02}m", s / 3600, (s % 3600) / 60)
    }
}

fn cost_text(c: &Amounts) -> String {
    let parts: Vec<String> = RESOURCES.iter().zip(c).filter(|(_, v)| **v > 0.0).map(|(r, v)| format!("{v:.0} {}", r.label())).collect();
    if parts.is_empty() { "free".into() } else { parts.join(", ") }
}

fn rows_for(fr: &Frontier, uni: &mut Universe, s: &Focus, focus: &Focus) -> Vec<Row> {
    let mut rows = Vec::new();
    if s.kind != STAR && s.kind != PLANET {
        return rows;
    }
    rows.push(Row::Divider("FRONTIER"));
    if !fr.online {
        rows.push(Row::Note("Offline: names and claims are out of reach".into(), FAINT));
        return rows;
    }
    let addr = frontier::address(s).unwrap_or_default();
    let place = fr.places.get(&addr);
    match place.and_then(|p| p.discoverer.clone()) {
        Some(d) if d == fr.callsign => rows.push(Row::Fact("Discovered by", "you".into(), None)),
        Some(d) => rows.push(Row::Fact("Discovered by", d, None)),
        None => rows.push(Row::Fact("Discovered by", "nobody yet".into(), None)),
    }
    // The discoverer names it, once.
    if place.is_some_and(|p| p.discoverer.as_deref() == Some(fr.callsign.as_str()) && p.name.is_none()) {
        rows.push(Row::Naming(addr.clone()));
    }
    if s.kind != PLANET {
        return rows;
    }
    let Some(sys) = uni.system(s.star_id()) else {
        return rows;
    };
    let Some(planet) = sys.planets.get(s.planet as usize) else {
        return rows;
    };
    let (kind, class) = (planet.kind, sys.star.class);
    let (res, rich) = planet_resource(kind);
    rows.push(Row::Fact("Yields", format!("{}  ×{rich:.1}", res.label()), None));
    match place.and_then(|p| p.owner.as_ref()) {
        Some(o) if o.pilot == fr.pilot => rows.push(Row::Person("Held by", "you".into(), o.colour)),
        Some(o) => {
            rows.push(Row::Person("Held by", o.callsign.clone(), o.colour));
            return rows;
        }
        None => {
            let c = claim_cost(fr.claims());
            let here = s == focus;
            let label = if here { format!("Claim  ·  {}", cost_text(&c)) } else { "Travel here to claim it".into() };
            let enabled = here && cosmos_proto::affordable(&fr.bank, &c);
            rows.push(Row::Button(format!("claim {addr}"), label, enabled, here.then(|| Action::Claim(addr.clone()))));
            return rows;
        }
    }
    // Your base.
    let Some(base) = place.and_then(|p| p.base.as_ref()) else {
        return rows;
    };
    let now = fr.now();
    let b = base_now(base, kind, class, now);
    let free = slots(&b, now).saturating_sub(b.modules.len());
    rows.push(Row::Divider("BASE"));
    for (i, m) in b.modules.iter().enumerate() {
        let building = now < m.ready_at;
        let total = build_secs(m.kind, m.level) as f32;
        let progress = building.then(|| 1.0 - (m.ready_at - now) as f32 / total);
        let upgrade = (!building && m.level < MAX_LEVEL).then(|| {
            let c = cost(m.kind, m.level + 1);
            (format!("Upgrade  ·  {}", cost_text(&c)), cosmos_proto::affordable(&fr.bank, &c), Action::Build(addr.clone(), i, m.kind))
        });
        rows.push(Row::Module { label: m.kind.label().into(), level: m.level, progress, remaining: short_time(m.ready_at - now), upgrade });
    }
    let idle = !b.modules.iter().any(|m| matches!(m.kind, ModuleKind::Extractor | ModuleKind::Solar));
    rows.push(Row::Stores { stored: b.stored, cap: capacity(&b, now), rates: rates(&b, kind, class, now), idle, collect: Action::Collect(addr.clone()) });
    if free > 0 {
        let menu = MODULES.iter().map(|k| (*k, cosmos_proto::affordable(&fr.bank, &cost(*k, 1)))).collect();
        rows.push(Row::BuildMenu(addr.clone(), menu, free));
    } else {
        rows.push(Row::Note("No free slots: a Habitat adds two".into(), FAINT));
    }
    rows
}

fn fade(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

/// Draws the card at the top right. Returns nothing; actions go to the server.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    ctx: &mut Ctx,
    fonts: (Font, Font),
    s: Focus,
    name: String,
    sub: String,
    d: f64,
    facts: Vec<(&'static str, String, Option<f32>)>,
    focus: Focus,
    right: f32,
    top: f32,
    card_t: f32,
) {
    let (reg, bold) = fonts;
    let rows = {
        let fr = ctx.world.res::<Frontier>();
        let mut uni = ctx.world.res_mut::<Universe>();
        rows_for(&fr, &mut uni, &s, &focus)
    };
    let ease = 1.0 - (1.0 - card_t).powi(3);
    let w = 380.0;
    let travel_row = s != focus;
    let fact_h = 28.0 * (facts.len() + 1 + frontier::address(&s).is_some() as usize) as f32;
    let h = 96.0 + fact_h + rows.iter().map(Row::height).sum::<f32>() + if travel_row { 52.0 } else { 8.0 };
    let x = right - w + (1.0 - ease) * 40.0;
    let y = top;
    let a = card_t;
    ui::block(ctx, Rect::new(x, y, w, h));
    ui::panel(ctx, Rect::new(x, y, w, h), 14.0, fade(GLASS, a), fade(EDGE, a));
    ui::panel(ctx, Rect::new(x + 20.0, y + 24.0, 3.0, 30.0), 1.5, fade(ACCENT, a), Color::rgba(0.0, 0.0, 0.0, 0.0));
    ctx.draw.text(UI, vec2(x + 34.0, y + 20.0), 24.0, fade(WHITE, a), name).font(bold);
    ctx.draw.text(UI, vec2(x + 34.0, y + 52.0), 13.0, fade(DIM, a), sub).font(reg);

    let lx = x + 24.0;
    let rx = x + w - 24.0;
    let mut ry = y + 88.0;
    let fact = |ctx: &mut Ctx, ry: f32, label: &str, value: String, progress: Option<f32>| {
        ctx.draw.text(UI, vec2(lx, ry), 13.0, fade(FAINT, a), label).font(reg);
        ctx.draw.text(UI, vec2(rx, ry), 13.0, fade(WHITE, a), value).align(1.0).font(reg);
        if let Some(p) = progress {
            ui::bar(ctx, Rect::new(lx + 100.0, ry + 7.0, 100.0, 3.0), p, fade(Color::rgba(1.0, 1.0, 1.0, 0.1), a), fade(ACCENT, a));
        }
    };
    fact(ctx, ry, "Distance", distance(d), None);
    ry += 28.0;
    // The address, to share: a click copies it.
    if let Some(addr) = frontier::address(&s) {
        ctx.draw.text(UI, vec2(lx, ry), 13.0, fade(FAINT, a), "Address").font(reg);
        let hit = ui::button(ctx, "copy address", Rect::new(rx - 54.0, ry - 3.0, 54.0, 22.0), "Copy", reg, true, a);
        ctx.draw.text(UI, vec2(rx - 64.0, ry), 13.0, fade(if hit.hovered { WHITE } else { DIM }, a), addr.as_str()).align(1.0).font(bold);
        if hit.clicked {
            let text = crate::platform::share(&addr);
            ctx.host.set_clipboard(&text);
            let what = if text == addr { "" } else { "a link to " };
            ctx.world.res_mut::<Frontier>().say(format!("Copied {what}{addr}"), true, ctx.time as f32);
        }
        ry += 28.0;
    }
    for (label, value, progress) in facts {
        fact(ctx, ry, label, value, progress);
        ry += 28.0;
    }

    let mut act: Option<Action> = None;
    for row in rows {
        let rh = row.height();
        match row {
            Row::Fact(label, value, progress) => fact(ctx, ry, label, value, progress),
            Row::Divider(title) => {
                let tw = crate::hud::text_width(ctx, title, bold, 11.0) + 10.0;
                ui::panel(ctx, Rect::new(lx + tw, ry + 12.0, w - 48.0 - tw, 1.0), 0.5, fade(Color::rgba(1.0, 1.0, 1.0, 0.1), a), Color::rgba(0.0, 0.0, 0.0, 0.0));
                ctx.draw.text(UI, vec2(lx, ry + 5.0), 11.0, fade(ACCENT, a * 0.8), title).font(bold);
            }
            Row::Note(text, color) => {
                ctx.draw.text(UI, vec2(lx, ry + 2.0), 12.0, fade(color, a), text).font(reg);
            }
            Row::Person(label, who, colour) => {
                ctx.draw.text(UI, vec2(lx, ry), 13.0, fade(FAINT, a), label).font(reg);
                ctx.draw.text(UI, vec2(rx, ry), 13.0, fade(WHITE, a), who.as_str()).align(1.0).font(bold);
                let tw = crate::hud::text_width(ctx, &who, bold, 13.0);
                ui::dot(ctx, vec2(rx - tw - 12.0, ry + 8.0), 6.0, Color::rgba(colour[0], colour[1], colour[2], a));
            }
            Row::Button(key, label, enabled, action) => {
                let hit = ui::button(ctx, &key, Rect::new(lx - 4.0, ry + 4.0, w - 40.0, 32.0), &label, bold, enabled && action.is_some(), a);
                if hit.clicked {
                    act = action;
                }
            }
            Row::Module { label, level, progress, remaining, upgrade } => {
                ctx.draw.text(UI, vec2(lx, ry + 2.0), 14.0, fade(WHITE, a), label.as_str()).font(bold);
                let lw = crate::hud::text_width(ctx, &label, bold, 14.0);
                ctx.draw.text(UI, vec2(lx + lw + 8.0, ry + 4.0), 11.0, fade(ACCENT, a), format!("L{level}")).font(bold);
                if let Some(p) = progress {
                    ui::bar(ctx, Rect::new(lx, ry + 28.0, w - 140.0, 4.0), p, fade(Color::rgba(1.0, 1.0, 1.0, 0.1), a), fade(ACCENT, a));
                    ctx.draw.text(UI, vec2(rx, ry + 20.0), 12.0, fade(DIM, a), remaining).align(1.0).font(reg);
                } else if let Some((label, enabled, action)) = upgrade {
                    let key = format!("up {label} {ry}");
                    let hit = ui::button(ctx, &key, Rect::new(rx - 88.0, ry, 88.0, 26.0), "Upgrade", reg, enabled, a);
                    if hit.hovered {
                        ctx.draw.text(UI, vec2(lx, ry + 21.0), 11.0, fade(FAINT, a), label).font(reg);
                    }
                    if hit.clicked {
                        act = Some(action);
                    }
                }
            }
            Row::Stores { stored, cap, rates, idle, collect } => {
                ctx.draw.text(UI, vec2(lx, ry + 6.0), 12.0, fade(FAINT, a), format!("Stores  ·  up to {cap:.0} each")).font(reg);
                let any = stored.iter().any(|v| *v >= 1.0);
                if ui::button(ctx, "collect", Rect::new(rx - 96.0, ry, 96.0, 26.0), "Collect", bold, any, a).clicked {
                    act = Some(collect);
                }
                let mut cy = ry + 34.0;
                let shown: Vec<usize> = (0..5).filter(|&i| stored[i] >= 0.5 || rates[i] > 0.0).collect();
                for &i in shown.iter().take(3) {
                    ui::dot(ctx, vec2(lx + 4.0, cy + 7.0), 5.0, fade(RES_COLOURS[i], a));
                    ctx.draw.text(UI, vec2(lx + 16.0, cy), 12.0, fade(DIM, a), RESOURCES[i].label()).font(reg);
                    ui::bar(ctx, Rect::new(lx + 90.0, cy + 6.0, 120.0, 3.0), (stored[i] / cap) as f32, fade(Color::rgba(1.0, 1.0, 1.0, 0.1), a), fade(RES_COLOURS[i], a));
                    let rate = if rates[i] > 0.0 { format!("  +{:.0}/h", rates[i]) } else { String::new() };
                    ctx.draw.text(UI, vec2(lx + 220.0, cy), 12.0, fade(WHITE, a), format!("{:.0}{rate}", stored[i].floor())).font(reg);
                    cy += 20.0;
                }
                if shown.is_empty() {
                    let note = if idle { "Build an Extractor or Solar array to produce" } else { "Production starts when building finishes" };
                    ctx.draw.text(UI, vec2(lx, cy), 12.0, fade(FAINT, a), note).font(reg);
                }
            }
            Row::BuildMenu(addr, menu, free) => {
                ctx.draw.text(UI, vec2(lx, ry + 2.0), 12.0, fade(FAINT, a), "Build").font(reg);
                let bw = (w - 48.0 - 8.0 * 2.0) / 3.0;
                let mut hovered: Option<ModuleKind> = None;
                for (i, (kind, enabled)) in menu.iter().enumerate() {
                    let bx = lx + (i % 3) as f32 * (bw + 8.0);
                    let by = ry + 20.0 + (i / 3) as f32 * 32.0;
                    let hit = ui::button(ctx, &format!("build {addr} {i}"), Rect::new(bx, by, bw, 26.0), kind.label(), reg, *enabled, a);
                    if hit.hovered {
                        hovered = Some(*kind);
                    }
                    if hit.clicked {
                        act = Some(Action::Build(addr.clone(), usize::MAX, *kind));
                    }
                }
                // The line under the menu explains what the pointer is on, else counts free slots.
                let ty = ry + 88.0;
                if let Some(k) = hovered {
                    ctx.draw.text(UI, vec2(lx, ty), 12.0, fade(DIM, a), k.purpose()).font(reg);
                    let detail = format!("Costs {}  ·  builds in {}", cost_text(&cost(k, 1)), short_time(build_secs(k, 1)));
                    ctx.draw.text(UI, vec2(lx, ty + 16.0), 11.0, fade(FAINT, a), detail).font(reg);
                } else {
                    let text = format!("{free} free slot{}", if free == 1 { "" } else { "s" });
                    ctx.draw.text(UI, vec2(lx, ty), 12.0, fade(FAINT, a), text).font(reg);
                }
            }
            Row::Naming(addr) => {
                let mut draft = ctx.world.res::<Hud>().draft.clone();
                let rect = Rect::new(lx - 4.0, ry + 4.0, w - 140.0, 32.0);
                ui::panel(ctx, rect, 8.0, fade(Color::rgba(0.0, 0.0, 0.0, 0.35), a), fade(ACCENT, a * 0.6));
                let resp = ctx.text_field(("naming", &addr), UI, Rect::new(rect.x + 8.0, rect.y + 5.0, rect.w - 16.0, 22.0), &mut draft);
                if draft.is_empty() && !resp.focused {
                    ctx.draw.text(UI, vec2(rect.x + 12.0, rect.y + 9.0), 13.0, fade(FAINT, a), "You found it: give it a name").font(reg);
                }
                let submitted = resp.finished.last().map(|f| f.value.clone());
                let hit = ui::button(ctx, "name ok", Rect::new(rx - 92.0, ry + 4.0, 92.0, 32.0), "Save name", bold, !draft.trim().is_empty(), a);
                ctx.world.res_mut::<Hud>().draft = draft.clone();
                if let Some(v) = submitted.filter(|v| !v.trim().is_empty()).or(hit.clicked.then_some(draft)) {
                    frontier::send(ctx, Request::Name { addr: addr.clone(), name: v });
                    ctx.world.res_mut::<Hud>().draft.clear();
                }
            }
        }
        ry += rh;
    }

    if travel_row {
        let by = y + h - 46.0;
        ui::panel(ctx, Rect::new(x + 16.0, by, w - 32.0, 32.0), 8.0, fade(Color::rgba(0.48, 0.78, 1.0, 0.12), a), fade(Color::rgba(0.48, 0.78, 1.0, 0.35), a));
        ctx.draw.text(UI, vec2(x + w * 0.5, by + 8.0), 13.0, fade(ACCENT, a), "Enter  ·  double-click to travel").align(0.5).font(bold);
    }

    if a < 0.5 {
        return;
    }
    match act {
        Some(Action::Claim(addr)) => {
            frontier::send(ctx, Request::Claim { addr });
        }
        Some(Action::Build(addr, slot, module)) => {
            // A new module goes in the next slot.
            let slot = if slot == usize::MAX {
                let fr = ctx.world.res::<Frontier>();
                fr.places.get(&addr).and_then(|p| p.base.as_ref()).map_or(0, |b| b.modules.len())
            } else {
                slot
            };
            frontier::send(ctx, Request::Build { addr, slot, module });
        }
        Some(Action::Collect(addr)) => {
            frontier::send(ctx, Request::Collect { addr });
        }
        None => {}
    }
}
