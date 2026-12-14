//! The interface: where you are, what you have, what you can order, and what just happened.
//! Plates are drawn on the layer below, thumbnails of the models over them, text and controls
//! over those, and tips, notices and dialogs on top of everything.

use crate::audio::Audio;
use crate::base::{Base, Thumb};
use crate::cam::{Cam, View};
use crate::pick::Picks;
use crate::state::{Order, Sim};
use crate::ui::{self, icons, ACCENT, BAD, DIM, FAINT, LINE, LIT, PLATE, RAISED, TEXT, WARN};
use crate::universe::{Focus, Universe, GALAXY, PLANET, POINT, STAR};
use crate::{BACK, TOP, UI};
use fowlr::prelude::*;
use galaxy_sim::*;

/// The view the scene was drawn with this frame.
#[derive(Component, Default)]
pub struct Frame {
    #[fowlr(skip)]
    pub view: Option<View>,
}

/// An attack, a colony ship or reinforcements being put together.
pub struct Plan {
    pub to: Pid,
    pub from: Pid,
    pub force: Force,
    pub mission: Mission,
}

struct Toast {
    text: String,
    icon: u32,
    tone: Color,
    age: f32,
}

/// A resource icon on its way from where it was won to the bank.
struct Flyer {
    res: usize,
    from: Vec2,
    age: f32,
}

struct Tip {
    title: String,
    lines: Vec<(String, Color)>,
    cost: Option<(Amounts, f64)>,
    /// The top middle of what it is about; the tip sits above it.
    at: Vec2,
}

#[derive(Component, Default)]
#[fowlr(default)]
pub struct Hud {
    pub fullscreen: bool,
    /// The command deck's tab: 0 build, 1 troops, 2 ships.
    pub tab: u8,
    /// Photo mode (P): no interface at all.
    pub photo: bool,
    /// Seconds left to press New Game again and mean it.
    pub confirm: f32,
    /// The victory card has been dismissed.
    pub carried_on: bool,
    /// The bank as shown, counting up to the bank as it is.
    #[fowlr(skip)]
    shown: [f64; 4],
    /// Each resource's flash as loot lands in it.
    #[fowlr(skip)]
    pulse: [f32; 4],
    #[fowlr(skip)]
    pub plan: Option<Plan>,
    #[fowlr(skip)]
    toasts: Vec<Toast>,
    #[fowlr(skip)]
    flyers: Vec<Flyer>,
    #[fowlr(skip)]
    thumbs: Vec<Thumb>,
    #[fowlr(skip)]
    tip: Option<Tip>,
}

pub fn faction_color(owner: u8) -> Color {
    let c = FACTIONS[owner as usize].colour;
    Color { r: c[0], g: c[1], b: c[2], a: 1.0 }
}

/// A faction's colour in linear light, for shaders.
pub fn faction_light(owner: u8) -> [f32; 3] {
    let c = ui::linear(faction_color(owner));
    [c[0], c[1], c[2]]
}

const KIND_COLORS: [[f32; 3]; KINDS] = [
    [0.36, 0.74, 0.55],
    [0.27, 0.56, 0.92],
    [0.87, 0.63, 0.36],
    [0.76, 0.89, 0.96],
    [0.96, 0.42, 0.2],
    [0.62, 0.8, 0.26],
    [0.62, 0.6, 0.58],
    [0.86, 0.71, 0.5],
    [0.4, 0.76, 0.86],
];

fn kind_color(kind: u8) -> Color {
    let c = KIND_COLORS[kind as usize];
    Color { r: c[0], g: c[1], b: c[2], a: 1.0 }
}

/// Everything a part of the interface needs besides the engine.
struct Cx<'a> {
    game: &'a Game,
    hud: &'a mut Hud,
    base: &'a Base,
    /// The left and right edges of the screen in interface units.
    l: f32,
    r: f32,
    focus: Focus,
    /// The cluster map.
    cluster: Focus,
    /// The charted planet in focus.
    here: Option<Pid>,
    time: f32,
    orders: Vec<Order>,
    go: Option<Focus>,
    cues: Vec<&'static str>,
}

impl Cx<'_> {
    fn toast(&mut self, icon: u32, tone: Color, text: String) {
        self.hud.toasts.push(Toast { text, icon, tone, age: 0.0 });
        if self.hud.toasts.len() > 5 {
            self.hud.toasts.remove(0);
        }
    }

    fn tip(&mut self, title: &str, line: &str, tone: Color, at: Vec2) {
        self.hud.tip = Some(Tip { title: title.to_string(), lines: vec![(line.to_string(), tone)], cost: None, at });
    }

    fn planet_focus(&self, at: Pid) -> Focus {
        Focus::planet(self.game.map.systems[at.sys as usize].star, at.planet as usize)
    }

    /// The best of your colonies to send ships from: the strongest that has any.
    fn staging(&self, not: Pid) -> Option<Pid> {
        self.game
            .mine()
            .filter(|c| c.id != not && force_count(&c.force, false) > 0)
            .max_by(|a, b| force_power(&a.force).total_cmp(&force_power(&b.force)))
            .map(|c| c.id)
    }
}

/// What to send by default: every warship and as many troops as they carry, or one Seeder.
fn suggest(c: &Colony, mission: Mission) -> Force {
    let mut f = NO_FORCE;
    if mission == Mission::Colonize {
        f[U::Seeder as usize] = c.force[U::Seeder as usize].min(1);
        return f;
    }
    for u in UNITS.into_iter().filter(|u| !u.def().ground && *u != U::Seeder) {
        f[u as usize] = c.force[u as usize];
    }
    let mut room = capacity(&f);
    for u in UNITS.into_iter().filter(|u| u.def().ground).rev() {
        let n = c.force[u as usize].min(room);
        f[u as usize] = n;
        room -= n;
    }
    f
}

pub fn draw(ctx: &mut Ctx) {
    let world = ctx.world;
    let Some(view) = world.res::<Frame>().view else { return };
    let refused = world.res_mut::<Sim>().refused.take();
    let sim = world.res::<Sim>();
    let base = world.res::<Base>();
    let mut hud = world.res_mut::<Hud>();
    let focus = world.res::<Cam>().focus;
    let cluster = Focus::point(world.res_mut::<Universe>().place(&sim.system_focus(0), crate::universe::game_time()).galaxy());
    let w = ctx.view(UI).x;
    let l = (1920.0 - w) * 0.5;
    let to_ui = |p: Vec2| vec2(l + p.x * w / view.px.x, p.y * 1080.0 / view.px.y);
    let dt = ctx.dt.min(0.1);
    if ctx.input.pressed(Key::P) && !ctx.ui.keyboard_owned() {
        hud.photo = !hud.photo;
    }
    hud.tip = None;
    hud.thumbs.clear();
    let mut cx = Cx { game: sim.game(), here: sim.pid(&focus), hud: &mut hud, base: &base, l, r: l + w, focus, cluster, time: ctx.time, orders: Vec::new(), go: None, cues: Vec::new() };
    if let Some(why) = refused {
        cx.toast(icons::WARN, WARN, why.to_string());
        cx.cues.push("refused");
    }
    // A plan is for the world in view; leaving it puts the plan away.
    if cx.hud.plan.as_ref().is_some_and(|p| Some(p.to) != cx.here) {
        cx.hud.plan = None;
    }
    keys(ctx, &mut cx);
    events(&mut cx, &sim.events, world, &to_ui);
    if !cx.hud.photo {
        labels(ctx, &mut cx, world, &to_ui);
        corner(ctx, &mut cx);
        bank(ctx, &mut cx, dt);
        buttons(ctx, &mut cx, world);
        rail(ctx, &mut cx);
        inspector(ctx, &mut cx);
        if cx.hud.plan.is_some() {
            planner(ctx, &mut cx);
        } else {
            deck(ctx, &mut cx);
        }
        banners(ctx, &mut cx);
        notices(ctx, &mut cx, dt);
        tip(ctx, &mut cx);
        if cx.game.won && !cx.hud.carried_on {
            victory(ctx, &mut cx);
        }
    }
    let Cx { orders, go, cues, .. } = cx;
    let thumbs = std::mem::take(&mut hud.thumbs);
    drop(hud);
    drop(base);
    drop(sim);
    crate::base::thumbs(ctx, &thumbs);
    world.res_mut::<Hud>().thumbs = thumbs;
    world.res_mut::<Sim>().orders.extend(orders);
    world.res_mut::<Audio>().cues.extend(cues);
    if let Some(to) = go {
        crate::pick::go(ctx, to);
    }
}

/// H home, Tab the next colony, M the map, Escape back out, 1 to 3 the deck's tabs.
fn keys(ctx: &mut Ctx, cx: &mut Cx) {
    if ctx.ui.keyboard_owned() {
        return;
    }
    let mine: Vec<Pid> = cx.game.mine().map(|c| c.id).collect();
    if ctx.input.pressed(Key::H) {
        cx.go = mine.first().map(|&p| cx.planet_focus(p));
    }
    if ctx.input.pressed(Key::Tab) && !mine.is_empty() {
        let next = cx.here.and_then(|h| mine.iter().position(|&p| p == h)).map_or(0, |i| (i + 1) % mine.len());
        cx.go = Some(cx.planet_focus(mine[next]));
    }
    if ctx.input.pressed(Key::M) {
        cx.go = Some(cx.cluster);
    }
    if ctx.input.pressed(Key::Escape) && cx.hud.plan.take().is_none() {
        cx.go = match cx.focus.kind {
            PLANET => Some(Focus::star(cx.focus.star_id())),
            STAR => Some(cx.cluster),
            _ => None,
        };
    }
    for (i, key) in [Key::Digit1, Key::Digit2, Key::Digit3].into_iter().enumerate() {
        if ctx.input.pressed(key) {
            cx.hud.tab = i as u8;
        }
    }
}

/// Turns what happened this frame into notices, sounds and loot on its way to the bank.
fn events(cx: &mut Cx, events: &[Event], world: &World, to_ui: &impl Fn(Vec2) -> Vec2) {
    let game = cx.game;
    for e in events {
        match *e {
            Event::Built { at, b, level } => {
                if game.colony(at).is_some_and(|c| c.owner == PLAYER) {
                    cx.toast(icons::BUILD, ACCENT, format!("{} {}", b.name(game.map.kind(at)), level));
                    cx.cues.push("ready");
                }
            }
            Event::Launched { fleet } => {
                if game.fleet(fleet).is_some_and(|f| f.owner == PLAYER) {
                    cx.cues.push("launch");
                }
            }
            Event::RaidIncoming { at, from, .. } => {
                cx.toast(icons::WARN, BAD, format!("{} inbound to {}", FACTIONS[from as usize].name, game.map.planet_name(at)));
                cx.cues.push("alarm");
            }
            Event::BattleBegan { at, .. } | Event::Landing { at } => {
                if cx.here == Some(at) || game.battle_at(at).is_some_and(|b| b.attacker == PLAYER || b.defender == PLAYER) {
                    cx.cues.push("laser");
                }
            }
            Event::Fell { at, .. } => {
                if cx.here == Some(at) {
                    cx.cues.push("boom");
                }
            }
            Event::BattleEnded { at, attacker, defender, outcome, .. } => {
                let name = game.map.planet_name(at);
                let (icon, tone, text, cue) = match (attacker == PLAYER, defender == PLAYER, outcome) {
                    (true, _, Outcome::Conquered) => (icons::FLAG, ACCENT, format!("{name} is yours"), "victory"),
                    (true, _, Outcome::Raided) => (icons::LOOT, ACCENT, format!("Raided {name}"), "collect"),
                    (true, _, Outcome::Struck) => (icons::ATTACK, ACCENT, format!("Struck {name}"), "collect"),
                    (true, _, Outcome::Repelled) => (icons::WARN, BAD, format!("Beaten off at {name}"), "refused"),
                    (true, _, Outcome::Destroyed) => (icons::WARN, BAD, format!("Fleet lost at {name}"), "refused"),
                    (true, _, Outcome::Withdrew) => (icons::BACK, DIM, format!("Withdrew from {name}"), "back"),
                    (_, true, Outcome::Conquered) => (icons::WARN, BAD, format!("{name} has fallen"), "refused"),
                    (_, true, Outcome::Raided | Outcome::Struck) => (icons::WARN, BAD, format!("{name} was raided"), "refused"),
                    (_, true, _) => (icons::SHIELD, ACCENT, format!("{name} held"), "claim"),
                    _ => continue,
                };
                cx.toast(icon, tone, text);
                cx.cues.push(cue);
            }
            Event::Gained { amounts, at } => {
                // Loot flies from the world it came from, if that is on screen.
                let from = at
                    .map(|p| cx.planet_focus(p))
                    .and_then(|f| world.res::<Picks>().items.iter().find(|p| p.focus == f).map(|p| to_ui(p.at)))
                    .unwrap_or(vec2(960.0, 520.0));
                for r in 0..RES {
                    for k in 0..((amounts[r] / 80.0).ceil() as usize).min(6) {
                        let spread = vec2(((k * 37 + r * 11) % 60) as f32 - 30.0, ((k * 53 + r * 29) % 50) as f32 - 25.0);
                        cx.hud.flyers.push(Flyer { res: r, from: from + spread, age: -(k as f32) * 0.07 - r as f32 * 0.05 });
                    }
                }
                cx.cues.push("collect");
            }
            Event::Founded { at } => {
                cx.toast(icons::FLAG, ACCENT, format!("Colony founded on {}", game.map.planet_name(at)));
                cx.cues.push("claim");
            }
            Event::Goal { index } => {
                cx.toast(icons::STAR, ACCENT, format!("Done · {}", GOALS[index].text));
                cx.cues.push("discover");
            }
            Event::Victory => cx.cues.push("victory"),
            _ => {}
        }
    }
}

/// Names and markers on the scene itself: systems on the map, worlds in a system, fleets.
fn labels(ctx: &mut Ctx, cx: &mut Cx, world: &World, to_ui: &impl Fn(Vec2) -> Vec2) {
    let game = cx.game;
    let picks = world.res::<Picks>();
    let pulse = 0.5 + 0.5 * (cx.time * 5.0).sin();
    // Names are written for the hovered system first, then yours, then capitals, then the
    // rest, and one that would run into another already written is left for hovering.
    let holder = |sys: usize| {
        let mut held = game.colonies.iter().filter(|c| c.id.sys as usize == sys).map(|c| c.owner);
        held.clone().find(|o| *o == PLAYER).or(held.next())
    };
    let mut order: Vec<(u8, &crate::pick::Pick, usize)> = Vec::new();
    for p in &picks.items {
        let Some(sys) = game.map.find(p.focus.star_id()) else { continue };
        let rank = if picks.hover == Some(p.focus) { 0 } else if holder(sys) == Some(PLAYER) { 1 } else if game.map.systems[sys].capital { 2 } else { 3 };
        order.push((rank, p, sys));
    }
    order.sort_by_key(|o| o.0);
    let mut written: Vec<Rect> = Vec::new();
    for (_, p, sys) in order {
        let at = to_ui(p.at);
        let hovered = picks.hover == Some(p.focus);
        let info = &game.map.systems[sys];
        if p.focus.kind == STAR && cx.focus.kind <= POINT {
            // The cluster map: a diamond in the colour of whoever holds the system.
            let owner = holder(sys);
            let tone = owner.map_or(FAINT, faction_color);
            if game.battles.iter().any(|b| b.at.sys as usize == sys) {
                ui::arc(ctx, UI, at, 15.0 + 4.0 * pulse, 1.5, BAD.alpha(1.0 - pulse * 0.6), 1.0);
            }
            ui::diamond(ctx, UI, at, if hovered { 10.0 } else { 8.0 }, tone.alpha(if owner.is_some() { 0.85 } else { 0.25 }), if hovered { Color::WHITE } else { tone });
            let ink = if hovered { Color::WHITE } else if owner == Some(PLAYER) { ACCENT } else { DIM };
            let name = info.name.to_uppercase();
            let room = Rect::new(at.x - 12.0, at.y - 11.0, ui::width(ctx, UI, 15.0, true, &name) + 34.0, 22.0);
            if !written.iter().any(|w| w.x < room.x + room.w && room.x < w.x + w.w && w.y < room.y + room.h && room.y < w.y + w.h) {
                ui::label(ctx, UI, at.x + 16.0, at.y, 15.0, ink, true, 0.0, &name);
                written.push(room);
            }
            if info.capital && owner.is_some_and(|o| o != PLAYER) {
                ui::icon(ctx, UI, vec2(at.x, at.y - 19.0), 13.0, icons::STAR, tone);
            }
            if hovered {
                let who = owner.map_or("Unclaimed", |o| FACTIONS[o as usize].name);
                ui::label(ctx, UI, at.x + 16.0, at.y + 17.0, 13.0, DIM, false, 0.0, &format!("{who} · {} worlds", info.planets.len()));
            }
        } else if p.focus.kind == PLANET && p.radius < 90.0 {
            let id = Pid::new(sys, p.focus.planet as usize);
            let owner = game.colony(id).map(|c| c.owner);
            if hovered || cx.here == Some(id) {
                ui::arc(ctx, UI, at, p.radius + 7.0, 1.2, if hovered { Color::WHITE.alpha(0.7) } else { ACCENT.alpha(0.5) }, 1.0);
            }
            if game.battle_at(id).is_some() {
                ui::arc(ctx, UI, at, p.radius + 12.0 + 5.0 * pulse, 1.6, BAD.alpha(1.0 - pulse * 0.6), 1.0);
            }
            let y = at.y + p.radius + 16.0;
            let ink = if hovered { Color::WHITE } else { owner.map_or(DIM, faction_color) };
            ui::label(ctx, UI, at.x, y, 14.0, ink, true, 0.5, &game.map.planet_name(id).to_uppercase());
            if hovered {
                let kind = KIND_NAMES[game.map.kind(id) as usize];
                let who = owner.map_or("Unclaimed", |o| FACTIONS[o as usize].name);
                ui::label(ctx, UI, at.x, y + 16.0, 13.0, DIM, false, 0.5, &format!("{kind} · {who}"));
            }
        }
    }
    for &(id, px) in &cx.base.fleets {
        let Some(f) = game.fleet(id) else { continue };
        let at = to_ui(px);
        ui::label(ctx, UI, at.x + 14.0, at.y - 12.0, 13.0, faction_color(f.owner), true, 0.0, &ui::clock(f.left));
    }
}

/// Top left: the name, where you are, the worlds of the system in view, and the goal.
fn corner(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let x = cx.l + 28.0;
    ui::diamond(ctx, UI, vec2(x + 8.0, 38.0), 8.0, ACCENT, ACCENT);
    ui::label(ctx, UI, x + 26.0, 38.0, 24.0, TEXT, true, 0.0, "IDLE GALAXY");

    // Where you are, each step back a click away.
    let sys = game.map.find(cx.focus.star_id()).filter(|_| cx.focus.kind >= STAR);
    let mut crumbs: Vec<(String, Focus)> = Vec::new();
    if cx.focus.kind == GALAXY {
        crumbs.push(("GALAXY".into(), Focus::galaxy()));
    }
    crumbs.push(("CLUSTER".into(), cx.cluster));
    if let Some(s) = sys {
        crumbs.push((game.map.systems[s].name.to_uppercase(), Focus::star(cx.focus.star_id())));
        if let Some(p) = cx.here {
            crumbs.push((game.map.planet_name(p).to_uppercase(), cx.focus));
        }
    }
    let mut at = x;
    let last = crumbs.len() - 1;
    for (i, (text, to)) in crumbs.iter().enumerate() {
        let wide = ui::width(ctx, UI, 16.0, true, text);
        let h = ui::hit(ctx, UI, ("crumb", i), Rect::new(at - 4.0, 60.0, wide + 8.0, 24.0));
        let here = *to == cx.focus;
        ui::label(ctx, UI, at, 72.0, 16.0, if here { TEXT } else if h.hovered { ACCENT } else { DIM }, true, 0.0, text);
        if h.clicked && !here {
            cx.go = Some(*to);
        }
        at += wide + 8.0;
        if i != last {
            ui::icon(ctx, UI, vec2(at + 5.0, 72.0), 10.0, icons::NEXT, FAINT);
            at += 20.0;
        }
    }

    // The worlds of the system in view.
    let mut y = 96.0;
    if let Some(s) = sys {
        for (i, planet) in game.map.systems[s].planets.iter().enumerate() {
            let id = Pid::new(s, i);
            let rect = Rect::new(x + i as f32 * 40.0, y, 36.0, 36.0);
            let h = ui::hit(ctx, UI, ("world", i), rect);
            let owner = game.colony(id).map(|c| c.owner);
            ui::plate(ctx, BACK, rect, 6.0, if h.hovered { LIT } else { PLATE }, if cx.here == Some(id) { ACCENT } else { LINE });
            ui::dot(ctx, UI, rect.center(), if planet.kind >= GAS_GIANT { 11.0 } else { 8.0 }, kind_color(planet.kind));
            if let Some(o) = owner {
                ui::diamond(ctx, UI, vec2(rect.x + 29.0, rect.y + 7.0), 4.0, faction_color(o), faction_color(o));
            }
            if h.hovered {
                let who = owner.map_or("Unclaimed", |o| FACTIONS[o as usize].name);
                cx.tip(&planet.name, &format!("{} · {who}", KIND_NAMES[planet.kind as usize]), DIM, vec2(rect.x + 60.0, rect.y + 150.0));
            }
            if h.clicked {
                cx.go = Some(cx.planet_focus(id));
            }
        }
        y += 46.0;
    }

    // The goal.
    let rect = Rect::new(x, y, 300.0, 46.0);
    ui::plate(ctx, BACK, rect, 10.0, PLATE, LINE);
    ui::block(ctx, UI, rect);
    ui::icon(ctx, UI, vec2(x + 22.0, y + 21.0), 18.0, icons::STAR, ACCENT);
    if game.goal < GOALS.len() {
        let goal = &GOALS[game.goal];
        let have = game.goal_progress(game.goal).min(goal.need);
        ui::label(ctx, UI, x + 42.0, y + 21.0, 17.0, TEXT, false, 0.0, goal.text);
        ui::label(ctx, UI, x + 286.0, y + 21.0, 15.0, DIM, true, 1.0, &format!("{have}/{}", goal.need));
        ui::bar(ctx, UI, Rect::new(x + 12.0, y + 39.0, 276.0, 2.0), have as f32 / goal.need as f32, LINE, ACCENT);
    } else {
        ui::label(ctx, UI, x + 42.0, y + 21.0, 17.0, TEXT, false, 0.0, "The cluster is yours");
    }
}

const BANK_X: f32 = 960.0 - 316.0;

/// Top centre: the bank, counting up, with what each resource gains a second.
fn bank(ctx: &mut Ctx, cx: &mut Cx, dt: f32) {
    let (income, cap) = (cx.game.income(), cx.game.storage());
    let rect = Rect::new(BANK_X, 16.0, 632.0, 50.0);
    ui::plate(ctx, BACK, rect, 12.0, PLATE, LINE);
    ui::block(ctx, UI, rect);
    for r in 0..RES {
        let have = cx.game.bank[r];
        let mut shown = cx.hud.shown[r];
        shown += (have - shown) * (1.0 - (-dt as f64 * 9.0).exp());
        if (have - shown).abs() < 0.6 {
            shown = have;
        }
        cx.hud.shown[r] = shown;
        let pulse = (cx.hud.pulse[r] - dt * 2.5).max(0.0);
        cx.hud.pulse[r] = pulse;
        let x = rect.x + 12.0 + r as f32 * 154.0;
        if pulse > 0.0 {
            ui::fill(ctx, BACK, Rect::new(x + 2.0, rect.y + 4.0, 146.0, 36.0), ui::RES[r].alpha(pulse * 0.25));
        }
        ui::icon(ctx, UI, vec2(x + 20.0, rect.y + 23.0), 21.0 + pulse * 7.0, r as u32, ui::RES[r]);
        ui::label(ctx, UI, x + 38.0, rect.y + 23.0, 22.0, TEXT, true, 0.0, &ui::num(shown));
        ui::label(ctx, UI, x + 142.0, rect.y + 24.0, 14.0, DIM, false, 1.0, &format!("+{:.1}", income[r]));
        let full = (have / cap) as f32;
        ui::bar(ctx, UI, Rect::new(x + 8.0, rect.y + 42.0, 136.0, 2.0), full, LINE, if full > 0.985 { WARN } else { ui::RES[r].alpha(0.75) });
        if ui::hit(ctx, UI, ("res", r), Rect::new(x, rect.y, 150.0, rect.h)).hovered {
            cx.tip(RES_NAMES[r], &format!("{} of {}", ui::num(have), ui::num(cap)), DIM, vec2(x + 75.0, rect.y + 150.0));
        }
    }
}

/// Top right: sound, full screen, a new game.
fn buttons(ctx: &mut Ctx, cx: &mut Cx, world: &World) {
    let right = cx.r;
    let at = move |k: f32| Rect::new(right - 28.0 - 38.0 - k * 46.0, 22.0, 38.0, 38.0);
    let silenced = world.res::<Audio>().silenced;
    if ui::icon_button(ctx, UI, "sound", at(0.0), if silenced { icons::MUTED } else { icons::SOUND }, DIM).clicked {
        world.res_mut::<Audio>().silenced = !silenced;
    }
    if ui::icon_button(ctx, UI, "full", at(1.0), icons::FULL, DIM).clicked {
        cx.hud.fullscreen = !cx.hud.fullscreen;
        ctx.host.set_fullscreen(cx.hud.fullscreen);
    }
    // Set a little apart: the map, and home.
    for (k, key, glyph, title, to) in [(3.4, "map", icons::MAP, "Map · M", Some(cx.cluster)), (4.4, "home", icons::HOME, "Home · H", cx.game.mine().next().map(|c| cx.planet_focus(c.id)))] {
        let h = ui::icon_button(ctx, UI, key, at(k), glyph, ACCENT);
        if h.hovered {
            cx.hud.tip = Some(Tip { title: title.to_string(), lines: Vec::new(), cost: None, at: vec2(at(k).x + 19.0, 150.0) });
        }
        if h.clicked {
            cx.go = to;
        }
    }
    cx.hud.confirm = (cx.hud.confirm - ctx.dt).max(0.0);
    let armed = cx.hud.confirm > 0.0;
    let h = ui::icon_button(ctx, UI, "new", at(2.0), icons::BACK, if armed { BAD } else { DIM });
    if h.hovered {
        let line = if armed { "Click again to abandon this game" } else { "Start over in a new cluster" };
        cx.tip("New game", line, if armed { BAD } else { DIM }, vec2(at(2.0).x - 40.0, 170.0));
    }
    if h.clicked {
        if armed {
            cx.orders.push(Order::NewGame);
            cx.hud.carried_on = false;
        }
        cx.hud.confirm = if armed { 0.0 } else { 3.0 };
    }
}

/// Left: your worlds, then every fleet in flight that concerns you.
fn rail(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let x = cx.l + 28.0;
    let mut y = 214.0;
    ui::label(ctx, UI, x, y, 13.0, FAINT, true, 0.0, "WORLDS");
    y += 14.0;
    for (i, c) in game.mine().take(9).enumerate() {
        let rect = Rect::new(x, y, 226.0, 36.0);
        let h = ui::hit(ctx, UI, ("mine", i), rect);
        let current = cx.here == Some(c.id);
        ui::plate(ctx, BACK, rect, 6.0, if h.hovered { LIT } else if current { RAISED } else { PLATE }, if current { ACCENT.alpha(0.6) } else { LINE });
        ui::block(ctx, UI, rect);
        ui::dot(ctx, UI, vec2(x + 18.0, y + 18.0), 7.0, kind_color(c.kind));
        ui::label(ctx, UI, x + 34.0, y + 18.0, 17.0, if current { Color::WHITE } else { TEXT }, false, 0.0, game.map.planet_name(c.id));
        let mark = vec2(x + 206.0, y + 18.0);
        if game.battle_at(c.id).is_some() {
            ui::icon(ctx, UI, mark, 18.0, icons::WARN, BAD.alpha(0.5 + 0.5 * (cx.time * 6.0).sin().abs()));
        } else if let Some(w) = &c.work {
            ui::arc(ctx, UI, mark, 8.0, 2.0, LINE, 1.0);
            ui::arc(ctx, UI, mark, 8.0, 2.0, ACCENT, 1.0 - (w.left / w.total) as f32);
        } else if !c.queue[0].is_empty() || !c.queue[1].is_empty() {
            ui::icon(ctx, UI, mark, 14.0, if c.queue[0].is_empty() { icons::SHIPS } else { icons::TROOPS }, DIM);
        }
        if h.clicked {
            cx.go = Some(cx.planet_focus(c.id));
        }
        y += 40.0;
    }

    // On the map: who holds how much of the cluster.
    if cx.focus.kind <= POINT {
        let mut row = 1080.0 - 36.0;
        for owner in (1..FACTIONS.len() as u8).rev() {
            let worlds = game.colonies.iter().filter(|c| c.owner == owner).count();
            if worlds == 0 {
                continue;
            }
            ui::diamond(ctx, UI, vec2(x + 8.0, row), 6.0, faction_color(owner), faction_color(owner));
            ui::label(ctx, UI, x + 24.0, row, 15.0, DIM, false, 0.0, FACTIONS[owner as usize].name);
            ui::label(ctx, UI, x + 200.0, row, 15.0, TEXT, true, 1.0, &format!("{worlds}"));
            row -= 24.0;
        }
    }

    let fleets: Vec<&Fleet> = game.fleets.iter().filter(|f| f.owner == PLAYER || game.colony(f.to).is_some_and(|c| c.owner == PLAYER)).collect();
    if !fleets.is_empty() {
        y += 22.0;
        ui::label(ctx, UI, x, y, 13.0, FAINT, true, 0.0, "FLEETS");
        y += 14.0;
    }
    for f in fleets.iter().take(7) {
        let rect = Rect::new(x, y, 226.0, 32.0);
        let h = ui::hit(ctx, UI, ("fleet", f.id), rect);
        let hostile = f.owner != PLAYER;
        ui::plate(ctx, BACK, rect, 6.0, if h.hovered { LIT } else { PLATE }, if hostile { BAD.alpha(0.5) } else { LINE });
        ui::block(ctx, UI, rect);
        let glyph = match f.mission {
            Mission::Raid | Mission::Invade => icons::ATTACK,
            Mission::Colonize => icons::FLAG,
            Mission::Return => icons::BACK,
            Mission::Reinforce => icons::SHIPS,
        };
        ui::icon(ctx, UI, vec2(x + 18.0, y + 16.0), 16.0, glyph, if hostile { BAD } else { ACCENT });
        ui::label(ctx, UI, x + 34.0, y + 16.0, 16.0, TEXT, false, 0.0, game.map.planet_name(f.to));
        // Your own fleets on their way out can be called back.
        if h.hovered && !hostile && f.mission != Mission::Return && !f.fighting {
            if ui::icon_button(ctx, UI, ("recall", f.id), Rect::new(x + 196.0, y + 4.0, 24.0, 24.0), icons::BACK, WARN).clicked {
                cx.orders.push(Order::Recall(f.id));
                cx.cues.push("back");
            }
        } else {
            let eta = if f.fighting { "IN BATTLE".to_string() } else { ui::clock(f.left) };
            ui::label(ctx, UI, x + 216.0, y + 16.0, 14.0, if hostile { BAD } else { DIM }, true, 1.0, &eta);
            if h.clicked {
                cx.go = Some(cx.planet_focus(f.to));
            }
        }
        y += 36.0;
    }
}

/// Right: the world in view. Yours shows what it makes and holds; another's what it would
/// take to beat and what there is to carry off; an empty one what it is good for.
fn inspector(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let Some(id) = cx.here else { return };
    let (x, y, w) = (cx.r - 28.0 - 300.0, 84.0, 300.0);
    let kind = game.map.kind(id);
    let colony = game.colony(id);
    let rect = Rect::new(x, y, w, if colony.is_some() { 262.0 } else { 236.0 });
    ui::plate(ctx, BACK, rect, 14.0, PLATE, LINE);
    ui::block(ctx, UI, rect);
    ui::label(ctx, UI, x + 20.0, y + 30.0, 28.0, TEXT, true, 0.0, game.map.planet_name(id));
    let owner = colony.map(|c| c.owner);
    let who = owner.map_or("UNCLAIMED".to_string(), |o| FACTIONS[o as usize].name.to_uppercase());
    ui::dot(ctx, UI, vec2(x + 27.0, y + 58.0), 6.0, kind_color(kind));
    ui::label(ctx, UI, x + 40.0, y + 58.0, 14.0, DIM, true, 0.0, &KIND_NAMES[kind as usize].to_uppercase());
    ui::label(ctx, UI, x + w - 20.0, y + 58.0, 14.0, owner.map_or(FAINT, faction_color), true, 1.0, &who);
    ui::fill(ctx, UI, Rect::new(x + 20.0, y + 74.0, w - 40.0, 1.0), LINE);
    let head = |ctx: &mut Ctx, row: f32, s: &str| ui::label(ctx, UI, x + 20.0, y + row, 13.0, FAINT, true, 0.0, s);
    let can_stage = cx.staging(id).is_some();
    let mut open = None;
    match colony {
        Some(c) => {
            let own = c.owner == PLAYER;
            head(ctx, 92.0, if own { "YIELD A SECOND" } else { "STOCK" });
            let v = if own { c.income().map(|v| format!("{v:.1}")) } else { c.stock.map(ui::num) };
            for (r, s) in v.iter().enumerate() {
                let at = x + 20.0 + r as f32 * 67.0;
                ui::icon(ctx, UI, vec2(at + 8.0, y + 114.0), 16.0, r as u32, ui::RES[r]);
                ui::label(ctx, UI, at + 20.0, y + 114.0, 16.0, TEXT, false, 0.0, s);
            }
            head(ctx, 142.0, "GARRISON");
            ui::icon(ctx, UI, vec2(x + 28.0, y + 164.0), 16.0, icons::TROOPS, DIM);
            ui::label(ctx, UI, x + 42.0, y + 164.0, 16.0, TEXT, false, 0.0, &format!("{}", force_count(&c.force, true)));
            ui::icon(ctx, UI, vec2(x + 108.0, y + 164.0), 16.0, icons::SHIPS, DIM);
            ui::label(ctx, UI, x + 122.0, y + 164.0, 16.0, TEXT, false, 0.0, &format!("{}", force_count(&c.force, false)));
            if c.shield_max() > 0.0 {
                ui::icon(ctx, UI, vec2(x + 188.0, y + 164.0), 16.0, icons::SHIELD, DIM);
                ui::bar(ctx, UI, Rect::new(x + 202.0, y + 162.0, 78.0, 4.0), (c.shield / c.shield_max()) as f32, LINE, faction_color(c.owner));
            }
            // Guns, one pip a level.
            head(ctx, 192.0, "DEFENSES");
            let mut at = x + 100.0;
            for b in [B::Turret, B::Battery, B::Shield, B::Bastion] {
                let level = c.level(b);
                if level == 0 {
                    continue;
                }
                let hit = ui::hit(ctx, UI, ("gun", b), Rect::new(at - 4.0, y + 182.0, level as f32 * 6.0 + 8.0, 20.0));
                for k in 0..level {
                    ui::fill(ctx, UI, Rect::new(at + k as f32 * 6.0, y + 187.0, 4.0, 10.0), if b == B::Shield { ACCENT } else { WARN });
                }
                if hit.hovered {
                    cx.tip(&format!("{} {level}", b.name(c.kind)), b.what(c.kind), DIM, vec2(at, y + 182.0));
                }
                at += level as f32 * 6.0 + 10.0;
            }
            if at == x + 100.0 {
                ui::label(ctx, UI, at, y + 192.0, 15.0, DIM, false, 0.0, "None");
            }
            let row = Rect::new(x + 20.0, y + 212.0, w - 40.0, 34.0);
            if own {
                if ui::button(ctx, UI, "reinforce", row, "REINFORCE", ACCENT, can_stage).clicked {
                    open = Some(Mission::Reinforce);
                }
            } else {
                let half = (row.w - 8.0) * 0.5;
                let raid = ui::button(ctx, UI, "raid", Rect::new(row.x, row.y, half, row.h), "RAID", WARN, can_stage);
                let invade = ui::button(ctx, UI, "invade", Rect::new(row.x + half + 8.0, row.y, half, row.h), "INVADE", BAD, can_stage);
                if raid.clicked {
                    open = Some(Mission::Raid);
                }
                if invade.clicked {
                    open = Some(Mission::Invade);
                }
                if (raid.hovered || invade.hovered) && !can_stage {
                    cx.tip("No ships", "Build some at a Shipyard", DIM, vec2(row.x + row.w * 0.5, row.y));
                }
            }
        }
        None => {
            // An empty world: how well it yields, and what only it can build.
            head(ctx, 92.0, "YIELDS");
            for r in 0..RES {
                let at = x + 20.0 + r as f32 * 67.0;
                ui::icon(ctx, UI, vec2(at + 8.0, y + 114.0), 16.0, r as u32, ui::RES[r]);
                let pips = (YIELDS[kind as usize][r] * 2.0).round() as usize;
                for k in 0..5 {
                    ui::fill(ctx, UI, Rect::new(at + 20.0 + k as f32 * 7.0, y + 109.0, 5.0, 10.0), if k < pips { ui::RES[r] } else { LINE });
                }
            }
            let sp = &SPECIALS[kind as usize];
            head(ctx, 146.0, &sp.name.to_uppercase());
            ui::label(ctx, UI, x + 20.0, y + 168.0, 15.0, DIM, false, 0.0, &format!("{} · {}", sp.perk, sp.unit.def().name));
            let seeder = game.mine().any(|c| c.force[U::Seeder as usize] > 0);
            let row = Rect::new(x + 20.0, y + 188.0, w - 40.0, 34.0);
            let h = ui::button(ctx, UI, "colonize", row, "COLONIZE", ACCENT, seeder);
            if h.clicked {
                open = Some(Mission::Colonize);
            }
            if h.hovered && !seeder {
                cx.tip("Needs a Seeder", "Built at a Shipyard", DIM, vec2(row.x + row.w * 0.5, row.y));
            }
        }
    }
    if let Some(mission) = open {
        let from = match mission {
            Mission::Colonize => game.mine().find(|c| c.force[U::Seeder as usize] > 0).map(|c| c.id),
            _ => cx.staging(id),
        };
        if let Some(from) = from {
            let force = suggest(game.colony(from).unwrap(), mission);
            cx.hud.plan = Some(Plan { to: id, from, force, mission });
            cx.cues.push("select");
        }
    }
}

/// Reasons a thing cannot be had yet that waiting or saving will not fix.
fn locked(why: &str) -> bool {
    !matches!(why, "Not enough resources" | "Builders are busy" | "Under attack" | "Fully upgraded" | "Queue is full" | "Under repair")
}

/// Bottom centre, at a colony of yours: what to build and train.
fn deck(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let base = cx.base;
    let Some(c) = cx.here.and_then(|id| game.colony(id)).filter(|c| c.owner == PLAYER) else { return };
    let tab = cx.hud.tab.min(2) as usize;
    let units: Vec<U> = UNITS.into_iter().filter(|u| u.def().ground == (tab == 1) && u.def().world.is_none_or(|k| k == c.kind)).collect();
    let builds: Vec<B> = BUILDINGS.into_iter().filter(|b| b.fits(c.kind)).collect();
    let count = if tab == 0 { builds.len() } else { units.len() };
    let (tw, th) = (88.0, 108.0);
    let w = (count as f32 * (tw + 6.0) + 18.0).max(600.0);
    let rect = Rect::new(960.0 - w * 0.5, 1080.0 - 22.0 - th - 24.0, w, th + 24.0);
    ui::plate(ctx, BACK, rect, 14.0, PLATE, LINE);
    ui::block(ctx, UI, rect);

    // Tabs sit on the deck's top edge.
    for (i, (name, glyph)) in [("BUILD", icons::BUILD), ("TROOPS", icons::TROOPS), ("SHIPS", icons::SHIPS)].into_iter().enumerate() {
        let t = Rect::new(rect.x + i as f32 * 112.0, rect.y - 32.0, 108.0, 28.0);
        let h = ui::hit(ctx, UI, ("tab", i), t);
        let on = tab == i;
        ui::plate(ctx, BACK, t, 6.0, if on { RAISED } else if h.hovered { LIT } else { PLATE }, if on { ACCENT.alpha(0.7) } else { LINE });
        ui::block(ctx, UI, t);
        let ink = if on { ACCENT } else if h.hovered { TEXT } else { DIM };
        ui::icon(ctx, UI, vec2(t.x + 20.0, t.y + 14.0), 14.0, glyph, ink);
        ui::label(ctx, UI, t.x + 36.0, t.y + 14.0, 15.0, ink, true, 0.0, name);
        if h.clicked && !on {
            cx.hud.tab = i as u8;
            cx.cues.push("select");
        }
    }

    // What the barracks or the yard is working on.
    if tab > 0 {
        let q = &c.queue[tab - 1];
        if let Some(first) = q.first() {
            let (qx, qy) = (rect.x + rect.w - 250.0, rect.y - 32.0);
            ui::plate(ctx, BACK, Rect::new(qx, qy, 250.0, 28.0), 6.0, PLATE, LINE);
            ui::label(ctx, UI, qx + 12.0, qy + 12.0, 15.0, TEXT, false, 0.0, first.def().name);
            ui::label(ctx, UI, qx + 238.0, qy + 12.0, 14.0, DIM, true, 1.0, &format!("{} QUEUED", q.len()));
            ui::bar(ctx, UI, Rect::new(qx + 10.0, qy + 23.0, 230.0, 2.0), (c.progress[tab - 1] / first.def().secs) as f32, LINE, ACCENT);
        }
    }

    let shift = ctx.input.down(Key::Shift);
    for i in 0..count {
        let tile = Rect::new(960.0 - (count as f32 * (tw + 6.0) - 6.0) * 0.5 + i as f32 * (tw + 6.0), rect.y + 12.0, tw, th);
        let h = ui::hit(ctx, UI, ("tile", tab, i), tile);
        let art = Rect::new(tile.x + 6.0, tile.y + 4.0, tw - 12.0, 64.0);
        let middle = tile.x + tw * 0.5;
        let turn = if h.hovered { cx.time * 0.8 } else { 0.0 };
        let refusal = if tab == 0 {
            let b = builds[i];
            let level = c.level(b);
            let can = game.can_build(c.id, b);
            let work = c.work.as_ref().filter(|w| w.b == b);
            let shut = matches!(can, Err(why) if locked(why));
            ui::plate(ctx, BACK, tile, 8.0, if h.hovered { LIT } else { RAISED }, if work.is_some() { ACCENT } else if h.hovered { ACCENT.alpha(0.6) } else { LINE });
            cx.hud.thumbs.push(Thumb { model: base.building(b, c.kind), rect: art, owner: PLAYER, dim: if shut || (level == 0 && work.is_none()) { 0.45 } else { 1.0 }, turn: 0.6 + turn });
            ui::label(ctx, UI, middle, tile.y + 78.0, 14.0, if shut { FAINT } else { TEXT }, true, 0.5, &b.name(c.kind).to_uppercase());
            match work {
                Some(w) => {
                    ui::label(ctx, UI, middle, tile.y + 94.0, 13.0, ACCENT, true, 0.5, &ui::clock(w.left));
                    ui::bar(ctx, UI, Rect::new(tile.x + 8.0, tile.y + th - 5.0, tw - 16.0, 2.0), 1.0 - (w.left / w.total) as f32, LINE, ACCENT);
                }
                None => {
                    // One pip a level, up to what Command allows here now.
                    let cap = c.cap(b).max(level) as usize;
                    let x0 = middle - cap as f32 * 4.0 + 1.0;
                    for k in 0..cap {
                        ui::fill(ctx, UI, Rect::new(x0 + k as f32 * 8.0, tile.y + 92.0, 6.0, 4.0), if k < level as usize { ACCENT } else { LINE });
                    }
                }
            }
            if h.hovered {
                let next = level + 1;
                let more = next <= b.max_level();
                let mut lines = vec![(b.what(c.kind).to_string(), DIM)];
                if let (Some(r), true) = (b.output(), more) {
                    let k = YIELDS[c.kind as usize][r];
                    lines[0] = (format!("{} +{:.1} to +{:.1} a second", RES_NAMES[r], output_rate(level) * k, output_rate(next) * k), DIM);
                }
                if let Err(why) = can {
                    lines.push((why.to_string(), WARN));
                }
                let title = if more { format!("{} {next}", b.name(c.kind)) } else { b.name(c.kind).to_string() };
                cx.hud.tip = Some(Tip { title, lines, cost: more.then(|| (b.cost(next), b.secs(next))), at: vec2(middle, tile.y) });
            }
            if h.clicked && can.is_ok() {
                cx.orders.push(Order::Build(c.id, b));
            }
            can.err()
        } else {
            let u = units[i];
            let d = u.def();
            let can = c.can_make(u).and(game.can_train(c.id, u));
            let shut = c.can_make(u).is_err_and(locked);
            let queued = c.queue[tab - 1].iter().filter(|x| **x == u).count();
            ui::plate(ctx, BACK, tile, 8.0, if h.hovered { LIT } else { RAISED }, if queued > 0 { ACCENT.alpha(0.7) } else if h.hovered { ACCENT.alpha(0.6) } else { LINE });
            cx.hud.thumbs.push(Thumb { model: base.unit(u), rect: art, owner: PLAYER, dim: if shut { 0.4 } else { 1.0 }, turn: 0.7 + turn });
            ui::label(ctx, UI, middle, tile.y + 78.0, 14.0, if shut { FAINT } else { TEXT }, true, 0.5, &d.name.to_uppercase());
            let have = c.force[u as usize];
            ui::label(ctx, UI, middle, tile.y + 94.0, 14.0, if have > 0 { TEXT } else { FAINT }, true, 0.5, &format!("{have}"));
            if queued > 0 {
                ui::label(ctx, UI, tile.x + tw - 8.0, tile.y + 14.0, 14.0, ACCENT, true, 1.0, &format!("+{queued}"));
            }
            if h.hovered {
                let mut stats = format!("{} HP · {} DMG", d.hp, d.dmg);
                if d.bonus.1 > 1.0 {
                    stats += &format!(" · x{} vs {:?}", d.bonus.1, d.bonus.0);
                }
                if d.carry > 0 {
                    stats += &format!(" · carries {}", d.carry);
                }
                let mut lines = vec![(d.what.to_string(), DIM), (stats, TEXT)];
                if let Err(why) = can {
                    lines.push((why.to_string(), WARN));
                }
                cx.hud.tip = Some(Tip { title: d.name.to_string(), lines, cost: Some((d.cost, d.secs)), at: vec2(middle, tile.y) });
                if ctx.input.mouse_pressed(Mouse::Right) && queued > 0 {
                    cx.orders.push(Order::Untrain(c.id, u));
                    cx.cues.push("back");
                }
            }
            if h.clicked && can.is_ok() {
                cx.orders.push(Order::Train(c.id, u, if shift { 5 } else { 1 }));
            }
            can.err()
        };
        if h.clicked {
            match refusal {
                None => cx.cues.push("build"),
                Some(why) => {
                    cx.toast(icons::WARN, WARN, why.to_string());
                    cx.cues.push("refused");
                }
            }
        }
    }
}

/// Bottom centre, with a plan open: pick who goes, see the odds, launch.
fn planner(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let base = cx.base;
    let Some(Plan { to, mut from, mut force, mission }) = cx.hud.plan.take() else { return };
    let Some(mut source) = game.colony(from).filter(|c| c.owner == PLAYER) else { return };
    let (title, tone) = match mission {
        Mission::Raid => ("RAID", WARN),
        Mission::Invade => ("INVADE", BAD),
        Mission::Colonize => ("COLONIZE", ACCENT),
        _ => ("REINFORCE", ACCENT),
    };
    let (tw, th) = (88.0, 124.0);
    let side = 250.0;
    let shown = UNITS.into_iter().filter(|u| source.force[*u as usize] > 0).count();
    let w = (shown.max(4) as f32 * (tw + 6.0) + 40.0 + side).max(640.0);
    let rect = Rect::new(960.0 - w * 0.5, 1080.0 - 22.0 - th - 62.0, w, th + 62.0);
    ui::plate(ctx, BACK, rect, 14.0, PLATE, tone.alpha(0.4));
    ui::block(ctx, UI, rect);
    ui::label(ctx, UI, rect.x + 20.0, rect.y + 24.0, 20.0, tone, true, 0.0, title);
    let wide = ui::width(ctx, UI, 20.0, true, title);
    ui::label(ctx, UI, rect.x + 30.0 + wide, rect.y + 24.0, 20.0, TEXT, true, 0.0, &game.map.planet_name(to).to_uppercase());

    // Which of your worlds the fleet leaves from.
    let stages: Vec<Pid> = game.mine().filter(|c| c.id != to && force_count(&c.force, false) > 0).map(|c| c.id).collect();
    let pick = Rect::new(rect.x + rect.w - 50.0 - 190.0, rect.y + 10.0, 190.0, 28.0);
    ui::label(ctx, UI, pick.x - 10.0, rect.y + 24.0, 13.0, FAINT, true, 1.0, "FROM");
    if ui::button(ctx, UI, "from", pick, game.map.planet_name(from), ACCENT, stages.len() > 1).clicked {
        from = stages[stages.iter().position(|p| *p == from).map_or(0, |i| (i + 1) % stages.len())];
        source = game.colony(from).unwrap();
        force = suggest(source, mission);
        cx.cues.push("select");
    }
    if ui::icon_button(ctx, UI, "close", Rect::new(rect.x + rect.w - 40.0, rect.y + 10.0, 28.0, 28.0), icons::CLOSE, DIM).clicked {
        cx.cues.push("back");
        return;
    }

    let step = if ctx.input.down(Key::Shift) { 5 } else { 1 };
    for (i, u) in UNITS.into_iter().filter(|u| source.force[*u as usize] > 0).enumerate() {
        let tile = Rect::new(rect.x + 14.0 + i as f32 * (tw + 6.0), rect.y + 48.0, tw, th);
        let have = source.force[u as usize];
        let n = &mut force[u as usize];
        *n = (*n).min(have);
        ui::plate(ctx, BACK, tile, 8.0, RAISED, if *n > 0 { ACCENT.alpha(0.6) } else { LINE });
        cx.hud.thumbs.push(Thumb { model: base.unit(u), rect: Rect::new(tile.x + 6.0, tile.y + 2.0, tw - 12.0, 54.0), owner: PLAYER, dim: if *n > 0 { 1.0 } else { 0.4 }, turn: 0.7 });
        ui::label(ctx, UI, tile.x + tw * 0.5, tile.y + 66.0, 13.0, TEXT, true, 0.5, &u.def().name.to_uppercase());
        ui::label(ctx, UI, tile.x + tw * 0.5, tile.y + 83.0, 15.0, if *n > 0 { ACCENT } else { DIM }, true, 0.5, &format!("{n} / {have}"));
        if ui::icon_button(ctx, UI, ("less", i), Rect::new(tile.x + 6.0, tile.y + 96.0, 32.0, 22.0), icons::MINUS, DIM).clicked {
            *n = n.saturating_sub(step);
        }
        if ui::icon_button(ctx, UI, ("more", i), Rect::new(tile.x + tw - 38.0, tile.y + 96.0, 32.0, 22.0), icons::PLUS, DIM).clicked {
            *n = (*n + step).min(have);
        }
    }

    // The odds: your fleet against what waits in orbit, your troops against what waits below.
    let sx = rect.x + rect.w - side;
    ui::fill(ctx, UI, Rect::new(sx - 12.0, rect.y + 52.0, 1.0, th - 8.0), LINE);
    let mut row = rect.y + 60.0;
    if let Some(t) = game.colony(to).filter(|c| c.owner != PLAYER) {
        for (name, ours, theirs) in [("ORBIT", side_power(&force, false), t.orbit_power()), ("GROUND", side_power(&force, true), t.ground_power())] {
            ui::label(ctx, UI, sx, row, 13.0, FAINT, true, 0.0, name);
            let share = if ours + theirs > 0.0 { (ours / (ours + theirs)) as f32 } else { 0.5 };
            ui::bar(ctx, UI, Rect::new(sx + 62.0, row - 3.0, side - 82.0, 6.0), share, faction_color(t.owner).alpha(0.8), ACCENT);
            row += 20.0;
        }
    }
    let (troops, room) = (force_count(&force, true), capacity(&force));
    ui::icon(ctx, UI, vec2(sx + 8.0, row + 4.0), 15.0, icons::TROOPS, DIM);
    ui::label(ctx, UI, sx + 22.0, row + 4.0, 15.0, if troops > room { BAD } else { TEXT }, true, 0.0, &format!("{troops} / {room}"));
    ui::icon(ctx, UI, vec2(sx + 108.0, row + 4.0), 15.0, icons::CLOCK, DIM);
    ui::label(ctx, UI, sx + 122.0, row + 4.0, 15.0, TEXT, true, 0.0, &ui::clock(game.travel_secs(from, to, &force)));
    let can = game.can_launch(from, to, &force, mission);
    let go = Rect::new(sx, rect.y + rect.h - 50.0, side - 20.0, 36.0);
    let h = ui::button(ctx, UI, "launch", go, "LAUNCH", tone, can.is_ok());
    if let (Err(why), true) = (can, h.hovered) {
        cx.hud.tip = Some(Tip { title: why.to_string(), lines: Vec::new(), cost: None, at: vec2(go.x + go.w * 0.5, go.y) });
    }
    if h.clicked {
        cx.orders.push(Order::Launch { from, to, force, mission });
        return;
    }
    cx.hud.plan = Some(Plan { to, from, force, mission });
}

/// Under the bank: each battle of yours, how the two sides stand, and a way out.
fn banners(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let share = |hp: &[f64; N_U], start: &Force| {
        let (mut now, mut all) = (0.0, 0.0);
        for u in UNITS {
            now += hp[u as usize];
            all += start[u as usize] as f64 * u.def().hp;
        }
        (now / all.max(1.0)) as f32
    };
    let mut y = 78.0;
    for b in game.battles.iter().filter(|b| b.attacker == PLAYER || b.defender == PLAYER).take(3) {
        let rect = Rect::new(960.0 - 250.0, y, 500.0, 50.0);
        let h = ui::hit(ctx, UI, ("battle", b.fleet), rect);
        let ours = b.attacker == PLAYER;
        ui::plate(ctx, BACK, rect, 10.0, if h.hovered { LIT } else { PLATE }, BAD.alpha(0.45 + 0.25 * (cx.time * 4.0).sin()));
        ui::block(ctx, UI, rect);
        let space = b.phase == Phase::Space;
        ui::icon(ctx, UI, vec2(rect.x + 22.0, rect.y + 25.0), 20.0, if space { icons::SHIPS } else { icons::TROOPS }, BAD);
        ui::label(ctx, UI, rect.x + 42.0, rect.y + 17.0, 17.0, TEXT, true, 0.0, &game.map.planet_name(b.at).to_uppercase());
        ui::label(ctx, UI, rect.x + 42.0, rect.y + 35.0, 13.0, DIM, true, 0.0, if space { "IN ORBIT" } else { "ON THE GROUND" });
        let bars = Rect::new(rect.x + 200.0, rect.y + 16.0, if ours { 190.0 } else { 284.0 }, 6.0);
        ui::bar(ctx, UI, bars, share(&b.atk_hp, &b.atk_start), LINE, faction_color(b.attacker));
        // The defender's troops and ships, or its guns and shield when it has none.
        let guns = (b.structs.iter().sum::<f64>() + b.shield) / (b.structs_start.iter().sum::<f64>() + b.shield_start).max(1.0);
        let held = if b.def_start.iter().any(|n| *n > 0) { share(&b.def_hp, &b.def_start) } else { guns as f32 };
        ui::bar(ctx, UI, Rect::new(bars.x, bars.y + 14.0, bars.w, 6.0), held, LINE, faction_color(b.defender));
        if ours && ui::button(ctx, UI, ("retreat", b.fleet), Rect::new(rect.x + 400.0, rect.y + 10.0, 88.0, 30.0), if b.retreat { "LEAVING" } else { "RETREAT" }, WARN, !b.retreat).clicked {
            cx.orders.push(Order::Recall(b.fleet));
            cx.cues.push("back");
        } else if h.clicked {
            cx.go = Some(cx.planet_focus(b.at));
        }
        y += 56.0;
    }
}

/// Notices stacked down the right edge, and loot flying to the bank.
fn notices(ctx: &mut Ctx, cx: &mut Cx, dt: f32) {
    for t in &mut cx.hud.toasts {
        t.age += dt;
    }
    cx.hud.toasts.retain(|t| t.age < 4.5);
    let mut y = if cx.here.is_some() { 362.0 } else { 84.0 };
    for t in cx.hud.toasts.iter().rev() {
        let show = (t.age / 0.18).min(1.0) * ((4.5 - t.age) / 0.4).min(1.0);
        let rect = Rect::new(cx.r - 28.0 - 300.0 + (1.0 - show) * 40.0, y, 300.0, 36.0);
        ui::plate(ctx, TOP, rect, 8.0, PLATE.alpha(0.92 * show), t.tone.alpha(0.5 * show));
        ui::icon(ctx, TOP, vec2(rect.x + 20.0, rect.y + 18.0), 16.0, t.icon, t.tone.alpha(show));
        ui::label(ctx, TOP, rect.x + 38.0, rect.y + 18.0, 16.0, TEXT.alpha(show), false, 0.0, &t.text);
        y += 42.0;
    }

    const FLIGHT: f32 = 0.75;
    for f in &mut cx.hud.flyers {
        f.age += dt;
    }
    for i in 0..cx.hud.flyers.len() {
        if cx.hud.flyers[i].age >= FLIGHT {
            cx.hud.pulse[cx.hud.flyers[i].res] = 1.0;
        }
    }
    cx.hud.flyers.retain(|f| f.age < FLIGHT);
    for f in cx.hud.flyers.iter().filter(|f| f.age >= 0.0) {
        let k = f.age / FLIGHT;
        let to = vec2(BANK_X + 32.0 + f.res as f32 * 154.0, 39.0);
        // Up and out first, then home.
        let at = f.from.lerp(to, k * k * (3.0 - 2.0 * k)) + vec2(0.0, -90.0) * (std::f32::consts::PI * k).sin();
        ui::dot(ctx, TOP, at, 13.0, ui::RES[f.res].alpha(0.35));
        ui::icon(ctx, TOP, at, 18.0, f.res as u32, ui::RES[f.res]);
    }
}

/// The tip for whatever is under the pointer.
fn tip(ctx: &mut Ctx, cx: &mut Cx) {
    let Some(t) = cx.hud.tip.take() else { return };
    let mut w = ui::width(ctx, TOP, 18.0, true, &t.title);
    for (line, _) in &t.lines {
        w = w.max(ui::width(ctx, TOP, 15.0, false, line));
    }
    let w = (w + 32.0).max(if t.cost.is_some() { 260.0 } else { 0.0 });
    let h = 40.0 + t.lines.len() as f32 * 20.0 + if t.cost.is_some() { 30.0 } else { 0.0 };
    let x = (t.at.x - w * 0.5).clamp(cx.l + 12.0, cx.r - 12.0 - w);
    let y = (t.at.y - h - 44.0).max(12.0);
    ui::plate(ctx, TOP, Rect::new(x, y, w, h), 9.0, PLATE.alpha(0.97), ACCENT.alpha(0.35));
    ui::label(ctx, TOP, x + 16.0, y + 21.0, 18.0, TEXT, true, 0.0, &t.title);
    let mut row = y + 44.0;
    for (line, tone) in &t.lines {
        ui::label(ctx, TOP, x + 16.0, row, 15.0, *tone, false, 0.0, line);
        row += 20.0;
    }
    if let Some((cost, secs)) = t.cost {
        ui::fill(ctx, TOP, Rect::new(x + 16.0, row - 8.0, w - 32.0, 1.0), LINE);
        let mut at = x + 16.0;
        for r in 0..RES {
            if cost[r] < 0.5 {
                continue;
            }
            let text = ui::num(cost[r]);
            ui::icon(ctx, TOP, vec2(at + 7.0, row + 9.0), 14.0, r as u32, ui::RES[r]);
            ui::label(ctx, TOP, at + 17.0, row + 9.0, 15.0, if cx.game.bank[r] + 1e-6 >= cost[r] { TEXT } else { BAD }, true, 0.0, &text);
            at += 26.0 + ui::width(ctx, TOP, 15.0, true, &text);
        }
        ui::label(ctx, TOP, x + w - 16.0, row + 9.0, 15.0, DIM, true, 1.0, &ui::clock(secs));
    }
}

/// The game is won: say so once, and offer to carry on.
fn victory(ctx: &mut Ctx, cx: &mut Cx) {
    let rect = Rect::new(960.0 - 240.0, 400.0, 480.0, 210.0);
    ui::plate(ctx, TOP, rect, 18.0, PLATE.alpha(0.96), ACCENT);
    ui::block(ctx, TOP, rect);
    ui::label(ctx, TOP, 960.0, rect.y + 56.0, 44.0, ACCENT, true, 0.5, "THE CLUSTER IS YOURS");
    let line = format!("{} worlds · {} raids · {}", cx.game.mine().count(), cx.game.stats.raids, ui::clock(cx.game.t));
    ui::label(ctx, TOP, 960.0, rect.y + 104.0, 18.0, DIM, false, 0.5, &line);
    if ui::button(ctx, TOP, "carry on", Rect::new(rect.x + 30.0, rect.y + 142.0, 200.0, 40.0), "CARRY ON", ACCENT, true).clicked {
        cx.hud.carried_on = true;
    }
    if ui::button(ctx, TOP, "again", Rect::new(rect.x + 250.0, rect.y + 142.0, 200.0, 40.0), "NEW GAME", DIM, true).clicked {
        cx.orders.push(Order::NewGame);
        cx.hud.carried_on = false;
    }
}
