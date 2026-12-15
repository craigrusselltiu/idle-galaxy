//! The interface: where you are, what you have, what you can order, and what just happened.
//! It shows only what can be used now: a building or unit appears when it is unlocked, a tab
//! when there is something on it. Plates are drawn on the layer below, thumbnails of the
//! models over them, text and controls over those, and tips, notices and dialogs on top.

use crate::audio::Audio;
use crate::base::{Base, Thumb};
use crate::cam::{Cam, View};
use crate::pick::Picks;
use crate::state::{Order, Sim};
use crate::ui::{self, icons, ACCENT, BAD, DIM, FAINT, GOLD, GOOD, LINE, LIT, PLATE, RAISED, TEXT, WARN};
use crate::universe::{Focus, Universe, GALAXY, PLANET, POINT, STAR};
use crate::{BACK, TOP, UI};
use fowlr::prelude::*;
use galaxy_core::terrain::NEEDS;
use galaxy_sim::*;

/// The view the scene was drawn with this frame.
#[derive(Component, Default)]
pub struct Frame {
    #[fowlr(skip)]
    pub view: Option<View>,
}

/// An attack, a trade run, a colony ship or reinforcements being put together.
pub struct Plan {
    pub to: Pid,
    pub from: Pid,
    pub force: Force,
    pub mission: Mission,
}

/// A new building in hand, on its way to a place on the world `at`. `spot` is the ground
/// under the pointer this frame and whether it can stand there (src/base.rs).
pub struct Placing {
    pub at: Pid,
    pub b: B,
    pub spot: Option<([f32; 3], Result<(), &'static str>)>,
}

/// What the tutorial wants clicked next.
#[derive(Clone, Copy, PartialEq)]
enum Want {
    Nothing,
    Tab(u8),
    Build(B),
    Train(U),
    Button(&'static str),
    Map,
    Home,
    System(usize),
    World(Pid),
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

/// A sparkle thrown off by something good happening.
struct Spark {
    at: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    tone: Color,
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
    /// For captures: a page of models drawn large, or one of them alone, turned so far
    /// (GALAXY_GALLERY=page,which,turn). Page 9 is the icons.
    pub gallery: Option<(usize, Option<usize>, Option<f32>)>,
    /// Seconds left to press New Game again and mean it.
    pub confirm: f32,
    /// The victory card has been dismissed.
    pub carried_on: bool,
    /// The welcome card is up: a new game, until it is dismissed.
    pub welcome: bool,
    /// Where salvage was last seen, for what it held to fly from.
    #[fowlr(skip)]
    salvage: Vec2,
    /// The bank as shown, counting up to the bank as it is.
    #[fowlr(skip)]
    shown: [f64; RES],
    /// Each resource's flash as loot lands in it.
    #[fowlr(skip)]
    pulse: [f32; RES],
    #[fowlr(skip)]
    pub plan: Option<Plan>,
    #[fowlr(skip)]
    pub placing: Option<Placing>,
    /// Where the command deck's top edge was last drawn.
    #[fowlr(skip)]
    deck_top: f32,
    #[fowlr(skip)]
    toasts: Vec<Toast>,
    #[fowlr(skip)]
    flyers: Vec<Flyer>,
    #[fowlr(skip)]
    sparks: Vec<Spark>,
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

/// How another faction stands to you: a red skull for the hostile, a trade mark for the rest.
fn stance(game: &Game, owner: u8) -> Option<(u32, Color)> {
    (owner != PLAYER).then(|| if game.hostile(owner) { (icons::SKULL, BAD) } else { (icons::TRADE, GOOD) })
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
    /// The tutorial: what it wants clicked, how it says so, and where that is on screen.
    want: Want,
    hint: &'static str,
    target: Option<Rect>,
}

impl Cx<'_> {
    fn toast(&mut self, icon: u32, tone: Color, text: String) {
        self.hud.toasts.push(Toast { text, icon, tone, age: 0.0 });
        if self.hud.toasts.len() > 4 {
            self.hud.toasts.remove(0);
        }
    }

    /// Resources on their way to the bank from `from`: more of them for more.
    fn shower(&mut self, amounts: &Amounts, from: Vec2) {
        for r in 0..RES {
            for k in 0..((amounts[r] / 80.0).ceil() as usize).min(6) {
                let spread = vec2(((k * 37 + r * 11) % 60) as f32 - 30.0, ((k * 53 + r * 29) % 50) as f32 - 25.0);
                self.hud.flyers.push(Flyer { res: r, from: from + spread, age: -(k as f32) * 0.07 - r as f32 * 0.05 });
            }
        }
        self.cues.push("collect");
    }

    /// Sparkles thrown out from `at`.
    fn burst(&mut self, at: Vec2, tone: Color, count: usize) {
        for k in 0..count.min(400usize.saturating_sub(self.hud.sparks.len())) {
            let f = k as f32;
            let a = f * 2.399 + self.time * 9.0;
            let vel = vec2(a.cos(), a.sin()) * (60.0 + 170.0 * (f * 0.618).fract());
            self.hud.sparks.push(Spark { at, vel, age: 0.0, life: 0.45 + 0.45 * (f * 0.381).fract(), tone });
        }
    }

    /// Sparkles left behind by something on the move, thirty a second.
    fn trail(&mut self, at: Vec2, tone: Color, dt: f32) {
        if (self.time * 30.0) as u32 != ((self.time - dt) * 30.0) as u32 && self.hud.sparks.len() < 400 {
            let a = self.time * 37.0;
            self.hud.sparks.push(Spark { at: at + vec2(a.cos(), a.sin()) * 10.0, vel: vec2((a * 1.7).sin() * 30.0, -20.0), age: 0.0, life: 0.5, tone });
        }
    }

    fn tip(&mut self, title: &str, line: &str, tone: Color, at: Vec2) {
        let lines = if line.is_empty() { Vec::new() } else { vec![(line.to_string(), tone)] };
        self.hud.tip = Some(Tip { title: title.to_string(), lines, cost: None, at });
    }

    /// A control says where it is, in case it is the one the tutorial is pointing at.
    fn mark(&mut self, what: Want, rect: Rect) {
        if self.want == what {
            self.target = Some(rect);
        }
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

/// What to send by default: every warship and as many troops as they carry; the cargo ships
/// for a trade run; one Seeder for a colony.
fn suggest(c: &Colony, mission: Mission) -> Force {
    let mut f = NO_FORCE;
    if mission == Mission::Colonize {
        f[U::Seeder as usize] = c.force[U::Seeder as usize].min(1);
        return f;
    }
    if mission == Mission::Trade && c.force[U::Hauler as usize] > 0 {
        f[U::Hauler as usize] = c.force[U::Hauler as usize];
        return f;
    }
    for u in UNITS.into_iter().filter(|u| !u.def().ground && *u != U::Seeder) {
        f[u as usize] = c.force[u as usize];
    }
    if mission == Mission::Trade {
        return f;
    }
    let mut room = capacity(&f);
    for u in UNITS.into_iter().filter(|u| u.def().ground).rev() {
        let n = c.force[u as usize].min(room);
        f[u as usize] = n;
        room -= n;
    }
    f
}

/// The tutorial's next step: the first goals each teach one thing, and this is the one
/// control that moves the current goal on from where you are.
fn lesson(cx: &Cx) -> (Want, &'static str) {
    let game = cx.game;
    if !game.tutorial || game.goal > 10 || cx.hud.welcome {
        return (Want::Nothing, "");
    }
    if cx.hud.placing.is_some() {
        return (Want::Nothing, "Let go where the ring is green");
    }
    let at_home = cx.here.and_then(|p| game.colony(p)).is_some_and(|c| c.owner == PLAYER);
    let tab = cx.hud.tab;
    let build = |b: B| {
        if !at_home {
            (Want::Home, "Go back to your world")
        } else if tab != 0 {
            (Want::Tab(0), "Open the Build tab")
        } else {
            let c = cx.here.and_then(|p| game.colony(p));
            if c.is_some_and(|c| c.work.as_ref().is_some_and(|w| w.b == b)) {
                return (Want::Nothing, "It is being built");
            }
            (Want::Build(b), if c.is_some_and(|c| c.level(b) == 0) { "Drag it onto your world" } else { "Click it to upgrade" })
        }
    };
    let train = |t: u8, u: U| {
        if !at_home {
            (Want::Home, "Go back to your world")
        } else if tab != t {
            (Want::Tab(t), if t == 1 { "Open the Troops tab" } else { "Open the Ships tab" })
        } else {
            (Want::Train(u), "Click to train one")
        }
    };
    let trip = |owner: u8, button: &'static str, say: &'static str| {
        let home = game.map.home.sys;
        let Some(to) = game.colonies.iter().filter(|c| c.owner == owner).min_by(|a, b| game.map.distance(home, a.id.sys).total_cmp(&game.map.distance(home, b.id.sys))).map(|c| c.id) else {
            return (Want::Nothing, "");
        };
        if cx.hud.plan.is_some() {
            (Want::Button("launch"), "Send them")
        } else if cx.here == Some(to) {
            (Want::Button(button), say)
        } else if cx.focus.kind == STAR && game.map.find(cx.focus.star_id()) == Some(to.sys as usize) {
            (Want::World(to), "Click the marked world")
        } else if cx.focus.kind <= POINT {
            (Want::System(to.sys as usize), "Click the marked system")
        } else {
            (Want::Map, "Open the map")
        }
    };
    let haulers = game.mine().map(|c| c.force[U::Hauler as usize] + c.queue[1].iter().filter(|u| **u == U::Hauler).count() as u32).sum::<u32>();
    match game.goal {
        0 => build(B::Mine),
        1 => build(B::Farm),
        2 => build(B::Reactor),
        3 => build(B::Barracks),
        4 => train(1, U::Trooper),
        5 => build(B::Command),
        6 => build(B::Shipyard),
        7 => train(2, if haulers == 0 { U::Hauler } else { U::Dart }),
        8 => trip(DRIFTERS, "raid", "Raid it for loot"),
        9 => build(B::Market),
        _ => trip(TRADERS, "trade", "Open a trade route"),
    }
}

pub fn draw(ctx: &mut Ctx) {
    let world = ctx.world;
    if world.res::<Sim>().fresh {
        world.res_mut::<Hud>().welcome = true;
    }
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
    let mut cx = Cx { game: sim.game(), here: sim.pid(&focus), hud: &mut hud, base: &base, l, r: l + w, focus, cluster, time: ctx.time, orders: Vec::new(), go: None, cues: Vec::new(), want: Want::Nothing, hint: "", target: None };
    if let Some(why) = refused {
        cx.toast(icons::WARN, WARN, why.to_string());
        cx.cues.push("refused");
    }
    // A plan or a landing is for the world in view; leaving it puts it away.
    if cx.hud.plan.as_ref().is_some_and(|p| Some(p.to) != cx.here) {
        cx.hud.plan = None;
    }
    if cx.hud.placing.as_ref().is_some_and(|p| Some(p.at) != cx.here) {
        cx.hud.placing = None;
    }
    // A building in hand. Let go of it over ground that will bear it and it is built there;
    // let go over the deck and it stays in hand for a click on the world; right click drops it.
    if let Some(Placing { at, b, spot }) = cx.hud.placing.take() {
        let cursor = ctx.cursor(UI);
        let over_deck = cursor.y > cx.hud.deck_top;
        let spot = spot.filter(|_| !over_deck);
        let need = format!("Needs {}", NEEDS[cx.game.map.kind(at) as usize].to_lowercase());
        let why = |e: &'static str| if e == "Wrong ground" { need.clone() } else { e.to_string() };
        let mut keep = !ctx.input.mouse_pressed(Mouse::Right);
        if ctx.input.mouse_released(Mouse::Left) && !over_deck {
            keep = false;
            match spot {
                Some((spot, Ok(()))) => {
                    cx.orders.push(Order::Build { at, b, spot: Some(spot) });
                    cx.burst(cursor, GOLD, 16);
                }
                Some((_, Err(e))) => {
                    cx.toast(icons::WARN, WARN, why(e));
                    cx.cues.push("refused");
                    keep = true;
                }
                None => cx.cues.push("back"),
            }
        }
        if keep {
            cx.trail(cursor, GOLD, dt);
            match spot {
                Some((_, Err(e))) => cx.tip("Not here", &why(e), BAD, cursor - vec2(0.0, 56.0)),
                Some(_) => {}
                // Off the world, it rides on the pointer.
                None => {
                    let size = 104.0 + 6.0 * (cx.time * 6.0).sin();
                    let kind = cx.game.map.kind(at);
                    cx.hud.thumbs.push(Thumb { model: base.building(b, kind), rect: Rect::new(cursor.x - size * 0.5, cursor.y - size * 0.62, size, size), owner: PLAYER, dim: 1.0, turn: 0.6 + cx.time * 1.6 });
                }
            }
            cx.hud.placing = Some(Placing { at, b, spot });
        }
    }
    (cx.want, cx.hint) = lesson(&cx);
    keys(ctx, &mut cx);
    events(&mut cx, &sim.events, world, &to_ui);
    if !cx.hud.photo && cx.hud.gallery.is_none() {
        labels(ctx, &mut cx, world, &to_ui);
        if let Some(at) = base.salvage.map(&to_ui) {
            salvage(ctx, &mut cx, at);
        }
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
        sparks(ctx, &mut cx, dt);
        tip(ctx, &mut cx);
        coach(ctx, &mut cx);
        away(ctx, &mut cx);
        if cx.game.won && !cx.hud.carried_on {
            victory(ctx, &mut cx);
        }
    }
    if let Some((page, only, turn)) = cx.hud.gallery {
        gallery(&mut cx, page, only, turn);
        // Page 9: every icon, large and at the sizes it is used at.
        for i in (0..27u32).filter(|_| page == 9) {
            let at = vec2(l + 240.0 + (i % 9) as f32 * 180.0, 200.0 + (i / 9) as f32 * 290.0);
            ui::plate(ctx, BACK, Rect::new(at.x - 78.0, at.y - 78.0, 156.0, 236.0), 10.0, PLATE, LINE);
            ui::icon(ctx, UI, at, 124.0, i, [ACCENT, GOLD, GOOD, TEXT, WARN, BAD][i as usize % 6]);
            ui::icon(ctx, UI, at + vec2(-34.0, 116.0), 24.0, i, TEXT);
            ui::icon(ctx, UI, at + vec2(32.0, 116.0), 16.0, i, DIM);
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
    if ctx.input.pressed(Key::Escape) && cx.hud.placing.take().is_none() && cx.hud.plan.take().is_none() {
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
                let Some(c) = game.colony(at).filter(|c| c.owner == PLAYER) else { continue };
                cx.toast(icons::BUILD, ACCENT, format!("{} {}", b.name(c.kind), level));
                cx.cues.push("ready");
                // What that has just made possible.
                let new: Vec<&str> = match b {
                    B::Command => BUILDINGS.iter().filter(|n| n.fits(c.kind) && n.def().command == level).map(|n| n.name(c.kind)).collect(),
                    B::Barracks | B::Shipyard | B::Special => UNITS.iter().filter(|u| u.def().ground == (b == B::Barracks) || b == B::Special).filter(|u| c.fields(**u) && (u.def().tier == level || (b == B::Special && level == 1 && u.def().world.is_some()))).map(|u| u.def().name).collect(),
                    _ => Vec::new(),
                };
                if !new.is_empty() {
                    cx.toast(icons::STAR, GOOD, format!("New: {}", new.join(", ")));
                }
            }
            Event::Launched { fleet } => {
                if game.fleet(fleet).is_some_and(|f| f.owner == PLAYER) {
                    cx.cues.push("launch");
                }
            }
            Event::RaidIncoming { at, from, .. } => {
                cx.toast(icons::SKULL, BAD, format!("{} inbound to {}", FACTIONS[from as usize].name, game.map.planet_name(at)));
                cx.cues.push("alarm");
            }
            Event::Angered { who } => {
                cx.toast(icons::SKULL, BAD, format!("{} is now hostile", FACTIONS[who as usize].name));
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
                    (true, _, Outcome::Conquered) => (icons::FLAG, GOOD, format!("{name} is yours"), "victory"),
                    (true, _, Outcome::Raided) => (icons::LOOT, GOOD, format!("Raided {name}"), "collect"),
                    (true, _, Outcome::Struck) => (icons::ATTACK, GOOD, format!("Struck {name}"), "collect"),
                    (true, _, Outcome::Repelled) => (icons::WARN, BAD, format!("Beaten off at {name}"), "refused"),
                    (true, _, Outcome::Destroyed) => (icons::WARN, BAD, format!("Fleet lost at {name}"), "refused"),
                    (true, _, Outcome::Withdrew) => (icons::BACK, DIM, format!("Withdrew from {name}"), "back"),
                    (_, true, Outcome::Conquered) => (icons::WARN, BAD, format!("{name} has fallen"), "refused"),
                    (_, true, Outcome::Raided | Outcome::Struck) => (icons::WARN, BAD, format!("{name} was raided"), "refused"),
                    (_, true, _) => (icons::SHIELD, GOOD, format!("{name} held"), "claim"),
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
                cx.shower(&amounts, from);
            }
            Event::SalvageFell { .. } => cx.toast(icons::LOOT, GOLD, "Salvage has come down".to_string()),
            Event::Salvaged { at, prize } => match prize {
                Prize::Goods(amounts) => {
                    let from = cx.hud.salvage;
                    cx.shower(&amounts, from);
                }
                Prize::Surge => {
                    cx.toast(icons::STAR, GOLD, "Surge: double output for a minute".to_string());
                    cx.cues.push("discover");
                }
                Prize::Rush(b) => {
                    cx.toast(icons::BUILD, GOLD, format!("{} finished at once", b.name(game.map.kind(at))));
                    cx.cues.push("discover");
                }
            },
            Event::Founded { at } => {
                cx.toast(icons::FLAG, GOOD, format!("Colony founded on {}", game.map.planet_name(at)));
                cx.cues.push("claim");
            }
            Event::Goal { .. } => cx.cues.push("discover"),
            Event::Victory => cx.cues.push("victory"),
            _ => {}
        }
    }
}

/// Names and markers on the scene itself: systems on the map, worlds in a system, fleets.
/// The hostile wear a red skull; those who will trade, a trade mark.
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
            // The cluster map: a stud in the colour of whoever holds the system.
            cx.mark(Want::System(sys), Rect::new(at.x - 16.0, at.y - 16.0, 32.0, 32.0));
            let owner = holder(sys);
            let tone = owner.map_or(FAINT, faction_color);
            if game.battles.iter().any(|b| b.at.sys as usize == sys) {
                ui::arc(ctx, UI, at, 15.0 + 4.0 * pulse, 1.5, BAD.alpha(1.0 - pulse * 0.6), 1.0);
            }
            ui::stud(ctx, UI, at, if hovered { 11.0 } else { 9.0 }, tone.alpha(if owner.is_some() { 0.85 } else { 0.25 }), if hovered { Color::WHITE } else { tone });
            let ink = if hovered { Color::WHITE } else if owner == Some(PLAYER) { ACCENT } else { DIM };
            let name = info.name.clone();
            let room = Rect::new(at.x - 12.0, at.y - 11.0, ui::width(ctx, UI, 15.0, true, &name) + 34.0, 22.0);
            if !written.iter().any(|w| w.x < room.x + room.w && room.x < w.x + w.w && w.y < room.y + room.h && room.y < w.y + w.h) {
                ui::label(ctx, UI, at.x + 16.0, at.y, 15.0, ink, true, 0.0, &name);
                written.push(room);
            }
            // A capital's mark is the larger.
            if let Some((glyph, colour)) = owner.and_then(|o| stance(game, o)) {
                ui::icon(ctx, UI, vec2(at.x, at.y - 21.0), if info.capital { 22.0 } else { 16.0 }, glyph, colour);
            }
            if hovered {
                let who = owner.map_or("Unclaimed", |o| FACTIONS[o as usize].name);
                ui::label(ctx, UI, at.x + 16.0, at.y + 17.0, 13.0, DIM, false, 0.0, who);
            }
        } else if p.focus.kind == PLANET && p.radius < 90.0 {
            let id = Pid::new(sys, p.focus.planet as usize);
            cx.mark(Want::World(id), Rect::new(at.x - p.radius - 8.0, at.y - p.radius - 8.0, p.radius * 2.0 + 16.0, p.radius * 2.0 + 16.0));
            let owner = game.colony(id).map(|c| c.owner);
            if hovered || cx.here == Some(id) {
                ui::arc(ctx, UI, at, p.radius + 7.0, 1.2, if hovered { Color::WHITE.alpha(0.7) } else { ACCENT.alpha(0.5) }, 1.0);
            }
            if game.battle_at(id).is_some() {
                ui::arc(ctx, UI, at, p.radius + 12.0 + 5.0 * pulse, 1.6, BAD.alpha(1.0 - pulse * 0.6), 1.0);
            }
            let y = at.y + p.radius + 16.0;
            let ink = if hovered { Color::WHITE } else { owner.map_or(DIM, faction_color) };
            let name = game.map.planet_name(id).to_string();
            ui::label(ctx, UI, at.x, y, 14.0, ink, true, 0.5, &name);
            if let Some((glyph, colour)) = owner.and_then(|o| stance(game, o)) {
                let wide = ui::width(ctx, UI, 14.0, true, &name);
                ui::icon(ctx, UI, vec2(at.x - wide * 0.5 - 13.0, y), 16.0, glyph, colour);
            }
            if hovered {
                let who = owner.map_or("Unclaimed", |o| FACTIONS[o as usize].name);
                ui::label(ctx, UI, at.x, y + 16.0, 13.0, DIM, false, 0.5, &format!("{} · {who}", KIND_NAMES[game.map.kind(id) as usize]));
            }
        }
    }
    for &(id, px) in &cx.base.fleets {
        let Some(f) = game.fleet(id) else { continue };
        let at = to_ui(px);
        ui::label(ctx, UI, at.x + 14.0, at.y - 12.0, 13.0, faction_color(f.owner), true, 0.0, &ui::clock(f.left));
    }
}

/// Top left: where you are, the worlds of the system in view, and the goal.
fn corner(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let x = cx.l + 28.0;

    // Where you are, each step back a click away.
    let sys = game.map.find(cx.focus.star_id()).filter(|_| cx.focus.kind >= STAR);
    let mut crumbs: Vec<(String, Focus)> = Vec::new();
    if cx.focus.kind == GALAXY {
        crumbs.push(("Galaxy".into(), Focus::galaxy()));
    }
    crumbs.push(("Cluster".into(), cx.cluster));
    if let Some(s) = sys {
        crumbs.push((game.map.systems[s].name.clone(), Focus::star(cx.focus.star_id())));
        if let Some(p) = cx.here {
            crumbs.push((game.map.planet_name(p).to_string(), cx.focus));
        }
    }
    let mut at = x;
    let last = crumbs.len() - 1;
    for (i, (text, to)) in crumbs.iter().enumerate() {
        let wide = ui::width(ctx, UI, 17.0, true, text);
        let h = ui::hit(ctx, UI, ("crumb", i), Rect::new(at - 4.0, 26.0, wide + 8.0, 26.0));
        let here = *to == cx.focus;
        ui::label(ctx, UI, at, 39.0, 17.0, if here { TEXT } else if h.hovered { ACCENT } else { DIM }, true, 0.0, text);
        if h.clicked && !here {
            cx.go = Some(*to);
        }
        at += wide + 8.0;
        if i != last {
            ui::icon(ctx, UI, vec2(at + 5.0, 39.0), 10.0, icons::NEXT, FAINT);
            at += 20.0;
        }
    }

    // The worlds of the system in view.
    let mut y = 62.0;
    if let Some(s) = sys {
        for (i, planet) in game.map.systems[s].planets.iter().enumerate() {
            let id = Pid::new(s, i);
            let rect = Rect::new(x + i as f32 * 40.0, y, 36.0, 36.0);
            let h = ui::hit(ctx, UI, ("world", i), rect);
            let owner = game.colony(id).map(|c| c.owner);
            ui::plate(ctx, BACK, rect, 6.0, if h.hovered { LIT } else { PLATE }, if cx.here == Some(id) { ACCENT } else { LINE });
            ui::dot(ctx, UI, rect.center(), if planet.kind >= GAS_GIANT { 11.0 } else { 8.0 }, kind_color(planet.kind));
            match owner.and_then(|o| stance(game, o)) {
                Some((glyph, colour)) => ui::icon(ctx, UI, vec2(rect.x + 28.0, rect.y + 8.0), 12.0, glyph, colour),
                None if owner.is_some() => ui::stud(ctx, UI, vec2(rect.x + 29.0, rect.y + 7.0), 5.0, ACCENT, ACCENT),
                None => {}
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

    // The goal, and while the tutorial runs, the one thing to do about it.
    let taught = !cx.hint.is_empty();
    let rect = Rect::new(x, y, 300.0, if taught { 70.0 } else { 46.0 });
    ui::plate(ctx, BACK, rect, 10.0, PLATE, if taught { ACCENT.alpha(0.5) } else { LINE });
    ui::block(ctx, UI, rect);
    ui::icon(ctx, UI, vec2(x + 22.0, y + 20.0), 20.0, icons::STAR, GOLD);
    if game.goal < GOALS.len() {
        let goal = &GOALS[game.goal];
        let have = game.goal_progress(game.goal).min(goal.need);
        ui::label(ctx, UI, x + 42.0, y + 20.0, 18.0, TEXT, true, 0.0, goal.text);
        if goal.need > 1 {
            ui::label(ctx, UI, x + 284.0, y + 20.0, 15.0, DIM, true, 1.0, &format!("{have}/{}", goal.need));
        }
        ui::bar(ctx, UI, Rect::new(x + 14.0, y + 36.0, 272.0, 5.0), have as f32 / goal.need as f32, LINE, ACCENT);
    } else {
        ui::label(ctx, UI, x + 42.0, y + 22.0, 18.0, TEXT, true, 0.0, "The cluster is yours");
    }
    if taught {
        ui::icon(ctx, UI, vec2(x + 22.0, y + 55.0), 13.0, icons::NEXT, ACCENT);
        ui::label(ctx, UI, x + 42.0, y + 55.0, 16.0, ACCENT, false, 0.0, cx.hint);
        let skip = Rect::new(x + 246.0, y + 44.0, 46.0, 22.0);
        let h = ui::hit(ctx, UI, "skip", skip);
        ui::label(ctx, UI, x + 288.0, y + 55.0, 13.0, if h.hovered { TEXT } else { FAINT }, true, 1.0, "Skip");
        if h.clicked {
            cx.orders.push(Order::SkipTutorial);
        }
    }
}

const BANK_W: f32 = 132.0;
const BANK_X: f32 = 960.0 - (BANK_W * RES as f32 + 24.0) * 0.5;

/// Top centre: the bank, counting up. How fast it fills is a hover away.
fn bank(ctx: &mut Ctx, cx: &mut Cx, dt: f32) {
    let (income, cap) = (cx.game.income(), cx.game.storage());
    let rect = Rect::new(BANK_X, 16.0, BANK_W * RES as f32 + 24.0, 48.0);
    let surge = cx.game.surge as f32;
    let beat = 0.5 + 0.5 * (cx.time * 6.0).sin();
    ui::plate(ctx, BACK, rect, 12.0, PLATE, if surge > 0.0 { GOLD.alpha(0.55 + 0.45 * beat) } else { LINE });
    ui::block(ctx, UI, rect);
    // A surge, counting down beside it; on the other side, the stars you carry and have won.
    if surge > 0.0 {
        let tag = Rect::new(rect.x + rect.w + 8.0, rect.y + 6.0, 78.0, 36.0);
        ui::plate(ctx, BACK, tag, 8.0, GOLD.alpha(0.16 + 0.1 * beat), GOLD);
        ui::label(ctx, UI, tag.x + 14.0, tag.y + 18.0, 24.0, Color::WHITE, true, 0.0, "x2");
        ui::arc(ctx, UI, vec2(tag.x + 58.0, tag.y + 18.0), 10.0, 3.0, GOLD, surge / SURGE_SECS as f32);
    }
    let (stars, won) = (cx.game.stars, cx.game.stars_won());
    if stars + won > 0 {
        let text = if won > 0 { format!("{stars} +{won}") } else { stars.to_string() };
        let w = ui::width(ctx, UI, 22.0, true, &text) + 50.0;
        let tag = Rect::new(rect.x - 8.0 - w, rect.y + 6.0, w, 36.0);
        ui::plate(ctx, BACK, tag, 8.0, PLATE, LINE);
        ui::icon(ctx, UI, vec2(tag.x + 20.0, tag.y + 18.0), 20.0, icons::STAR, GOLD);
        ui::label(ctx, UI, tag.x + 38.0, tag.y + 18.0, 22.0, if won > 0 { GOOD } else { TEXT }, true, 0.0, &text);
        if ui::hit(ctx, UI, "stars", tag).hovered {
            let title = format!("Stars: +{}% to all you make", (stars as f64 * STAR_BOOST * 100.0) as u32);
            let line = if won > 0 { format!("{won} more won here, yours when you leave for a new cluster") } else { "Take capitals and hold worlds to win more".to_string() };
            cx.tip(&title, &line, DIM, vec2(tag.x + w * 0.5, rect.y + 150.0));
        }
    }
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
        let x = rect.x + 12.0 + r as f32 * BANK_W;
        if pulse > 0.0 {
            ui::fill(ctx, BACK, Rect::new(x + 2.0, rect.y + 5.0, BANK_W - 8.0, 30.0), ui::RES[r].alpha(pulse * 0.3));
        }
        let full = (have / cap) as f32;
        ui::icon(ctx, UI, vec2(x + 22.0, rect.y + 21.0), 23.0 + pulse * 9.0, ui::RES_ICON[r], ui::RES[r]);
        ui::label(ctx, UI, x + 42.0, rect.y + 21.0, 24.0, if full > 0.985 { WARN } else { TEXT }, true, 0.0, &ui::num(shown));
        ui::bar(ctx, UI, Rect::new(x + 8.0, rect.y + 37.0, BANK_W - 20.0, 5.0), full, LINE, if full > 0.985 { WARN } else { ui::RES[r] });
        if ui::hit(ctx, UI, ("res", r), Rect::new(x, rect.y, BANK_W - 4.0, rect.h)).hovered {
            let line = if have > cap { "Over the top. Nothing more is made until it is spent".to_string() } else if full > 0.985 { "Full. Build a Depot to hold more".to_string() } else { format!("+{:.1} a second", income[r]) };
            cx.tip(RES_NAMES[r], &line, DIM, vec2(x + BANK_W * 0.5, rect.y + 150.0));
        }
    }
}

/// Top right: sound, full screen, a new game, the map and home.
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
    for (k, key, glyph, title, to, what) in [(3.4, "map", icons::MAP, "Map · M", Some(cx.cluster), Want::Map), (4.4, "home", icons::HOME, "Home · H", cx.game.mine().next().map(|c| cx.planet_focus(c.id)), Want::Home)] {
        let h = ui::icon_button(ctx, UI, key, at(k), glyph, ACCENT);
        cx.mark(what, at(k));
        if h.hovered {
            cx.tip(title, "", DIM, vec2(at(k).x + 19.0, 150.0));
        }
        if h.clicked {
            cx.go = to;
        }
    }
    cx.hud.confirm = (cx.hud.confirm - ctx.dt).max(0.0);
    let armed = cx.hud.confirm > 0.0;
    let h = ui::icon_button(ctx, UI, "new", at(2.0), icons::BACK, if armed { BAD } else { DIM });
    if h.hovered {
        let won = cx.game.stars_won();
        let line = if armed { "Click again to leave this cluster".to_string() } else if won > 0 { format!("Start over in a new cluster with {won} more stars") } else { "Start over in a new cluster".to_string() };
        cx.tip("New cluster", &line, if armed { BAD } else { DIM }, vec2(at(2.0).x - 40.0, 170.0));
    }
    if h.clicked {
        if armed {
            cx.orders.push(Order::NewGame);
            cx.hud.carried_on = false;
        }
        cx.hud.confirm = if armed { 0.0 } else { 3.0 };
    }
}

/// Left: your worlds once there is more than one, then every fleet in flight that concerns you.
fn rail(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let x = cx.l + 28.0;
    let mut y = 214.0;
    if game.mine().count() > 1 {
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
            }
            if h.clicked {
                cx.go = Some(cx.planet_focus(c.id));
            }
            y += 40.0;
        }
        y += 12.0;
    }

    // On the map: who holds how much of the cluster, and how they stand to you.
    if cx.focus.kind <= POINT {
        let mut row = 1080.0 - 36.0;
        for owner in (1..FACTIONS.len() as u8).rev() {
            let worlds = game.colonies.iter().filter(|c| c.owner == owner).count();
            let Some((glyph, colour)) = stance(game, owner).filter(|_| worlds > 0) else { continue };
            ui::icon(ctx, UI, vec2(x + 9.0, row), 17.0, glyph, colour);
            ui::label(ctx, UI, x + 28.0, row, 15.0, faction_color(owner), true, 0.0, FACTIONS[owner as usize].name);
            ui::label(ctx, UI, x + 200.0, row, 15.0, DIM, true, 1.0, &format!("{worlds}"));
            row -= 24.0;
        }
    }

    let fleets: Vec<&Fleet> = game.fleets.iter().filter(|f| f.owner == PLAYER || game.colony(f.to).is_some_and(|c| c.owner == PLAYER)).collect();
    for f in fleets.iter().take(7) {
        let rect = Rect::new(x, y, 226.0, 32.0);
        let h = ui::hit(ctx, UI, ("fleet", f.id), rect);
        let hostile = f.owner != PLAYER && f.mission != Mission::Trade;
        ui::plate(ctx, BACK, rect, 6.0, if h.hovered { LIT } else { PLATE }, if hostile { BAD.alpha(0.5) } else { LINE });
        ui::block(ctx, UI, rect);
        let (glyph, tone) = match f.mission {
            _ if hostile => (icons::SKULL, BAD),
            Mission::Raid | Mission::Invade => (icons::ATTACK, WARN),
            Mission::Colonize => (icons::FLAG, ACCENT),
            Mission::Return => (icons::BACK, DIM),
            Mission::Reinforce => (icons::SHIPS, ACCENT),
            Mission::Trade => (icons::TRADE, GOOD),
        };
        ui::icon(ctx, UI, vec2(x + 18.0, y + 16.0), 16.0, glyph, tone);
        ui::label(ctx, UI, x + 34.0, y + 16.0, 16.0, TEXT, false, 0.0, game.map.planet_name(f.to));
        // Your own fleets can be called back, and a trade route stopped.
        let mine = f.owner == PLAYER && !f.fighting && (f.mission != Mission::Return || f.route);
        if h.hovered && mine {
            if ui::icon_button(ctx, UI, ("recall", f.id), Rect::new(x + 196.0, y + 4.0, 24.0, 24.0), icons::CLOSE, WARN).clicked {
                cx.orders.push(Order::Recall(f.id));
                cx.cues.push("back");
            }
        } else {
            let eta = if f.fighting { "In battle".to_string() } else { ui::clock(f.left) };
            ui::label(ctx, UI, x + 216.0, y + 16.0, 14.0, if hostile { BAD } else { DIM }, true, 1.0, &eta);
            if h.clicked {
                cx.go = Some(cx.planet_focus(f.to));
            }
        }
        y += 36.0;
    }
}

/// Right: the world in view, in a few lines. Yours shows who guards it; another's who
/// guards it, what there is to carry off and what you can do about it; an empty one what
/// ground a colony needs there.
fn inspector(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let Some(id) = cx.here else { return };
    let (x, y, w) = (cx.r - 28.0 - 280.0, 84.0, 280.0);
    let kind = game.map.kind(id);
    let colony = game.colony(id);
    let owner = colony.map(|c| c.owner);
    let friendly = owner.is_some_and(|o| o != PLAYER && !game.hostile(o));
    let several = game.mine().count() > 1;
    let tall = match owner {
        Some(PLAYER) => if several { 164.0 } else { 116.0 },
        Some(_) => if friendly { 240.0 } else { 198.0 },
        None => 176.0,
    };
    let rect = Rect::new(x, y, w, tall);
    ui::plate(ctx, BACK, rect, 14.0, PLATE, LINE);
    ui::block(ctx, UI, rect);
    ui::label(ctx, UI, x + 20.0, y + 30.0, 28.0, TEXT, true, 0.0, game.map.planet_name(id));
    ui::dot(ctx, UI, vec2(x + 27.0, y + 58.0), 6.0, kind_color(kind));
    ui::label(ctx, UI, x + 40.0, y + 58.0, 15.0, DIM, true, 0.0, KIND_NAMES[kind as usize]);
    let who = owner.map_or("Unclaimed", |o| FACTIONS[o as usize].name);
    let mark = owner.and_then(|o| stance(game, o));
    ui::label(ctx, UI, x + w - 20.0, y + 58.0, 15.0, mark.map_or(if owner.is_some() { ACCENT } else { FAINT }, |m| m.1), true, 1.0, who);
    if let Some((glyph, colour)) = mark {
        let wide = ui::width(ctx, UI, 15.0, true, who);
        ui::icon(ctx, UI, vec2(x + w - 34.0 - wide, y + 58.0), 17.0, glyph, colour);
    }
    ui::fill(ctx, UI, Rect::new(x + 20.0, y + 74.0, w - 40.0, 2.0), LINE);
    let can_stage = cx.staging(id).is_some();
    let mut open = None;
    match colony {
        Some(c) => {
            // Who guards it: troops, ships, towers, and the shield.
            let towers: u32 = TOWERS.iter().map(|t| c.level(t.b) as u32).sum();
            for (k, (glyph, n)) in [(icons::TROOPS, force_count(&c.force, true)), (icons::SHIPS, force_count(&c.force, false)), (icons::ATTACK, towers)].into_iter().enumerate() {
                let at = x + 28.0 + k as f32 * 62.0;
                ui::icon(ctx, UI, vec2(at, y + 96.0), 17.0, glyph, DIM);
                ui::label(ctx, UI, at + 14.0, y + 96.0, 18.0, if n > 0 { TEXT } else { FAINT }, true, 0.0, &format!("{n}"));
                if ui::hit(ctx, UI, ("guard", k), Rect::new(at - 12.0, y + 82.0, 58.0, 28.0)).hovered {
                    cx.tip(["Troops", "Ships", "Towers"][k], "", DIM, vec2(at + 16.0, y + 84.0));
                }
            }
            if c.shield_max() > 0.0 {
                ui::icon(ctx, UI, vec2(x + 214.0, y + 96.0), 17.0, icons::SHIELD, DIM);
                ui::bar(ctx, UI, Rect::new(x + 226.0, y + 93.0, 36.0, 6.0), (c.shield / c.shield_max()) as f32, LINE, faction_color(c.owner));
            }
            if c.owner == PLAYER {
                if several && ui::button(ctx, UI, "reinforce", Rect::new(x + 20.0, y + 116.0, w - 40.0, 34.0), "Reinforce", ACCENT, can_stage).clicked {
                    open = Some(Mission::Reinforce);
                }
            } else {
                // What there is to carry off.
                for r in 0..RES {
                    let at = x + 28.0 + r as f32 * 82.0;
                    ui::icon(ctx, UI, vec2(at, y + 128.0), 15.0, ui::RES_ICON[r], ui::RES[r]);
                    ui::label(ctx, UI, at + 13.0, y + 128.0, 16.0, DIM, false, 0.0, &ui::num(c.stock[r]));
                }
                let mut row = Rect::new(x + 20.0, y + 148.0, w - 40.0, 34.0);
                if friendly {
                    let h = ui::button(ctx, UI, "trade", row, "Trade", GOOD, can_stage);
                    cx.mark(Want::Button("trade"), row);
                    if h.clicked {
                        open = Some(Mission::Trade);
                    }
                    if h.hovered {
                        cx.tip("Trade route", "Cargo ships run goods home until you stop them", DIM, vec2(row.x + row.w * 0.5, row.y));
                    }
                    row.y += 42.0;
                }
                let half = (row.w - 8.0) * 0.5;
                let (left, right) = (Rect::new(row.x, row.y, half, row.h), Rect::new(row.x + half + 8.0, row.y, half, row.h));
                let raid = ui::button(ctx, UI, "raid", left, "Raid", WARN, can_stage);
                let invade = ui::button(ctx, UI, "invade", right, "Invade", BAD, can_stage);
                cx.mark(Want::Button("raid"), left);
                if raid.clicked {
                    open = Some(Mission::Raid);
                }
                if invade.clicked {
                    open = Some(Mission::Invade);
                }
                if raid.hovered || invade.hovered {
                    let at = vec2(row.x + row.w * 0.5, row.y);
                    if !can_stage {
                        cx.tip("No ships", "Build some at a Shipyard", DIM, at);
                    } else if friendly {
                        cx.tip(if raid.hovered { "Raid" } else { "Invade" }, "They will turn hostile", BAD, at);
                    } else if raid.hovered {
                        cx.tip("Raid", "Take what they have and come home", DIM, at);
                    } else {
                        cx.tip("Invade", "Take the world for yourself", DIM, at);
                    }
                }
            }
        }
        None => {
            // An empty world: what ground a colony needs, and what only it can build.
            ui::icon(ctx, UI, vec2(x + 28.0, y + 96.0), 16.0, icons::POINT, DIM);
            ui::label(ctx, UI, x + 42.0, y + 96.0, 16.0, TEXT, false, 0.0, &format!("Builds on {}", NEEDS[kind as usize].to_lowercase()));
            ui::icon(ctx, UI, vec2(x + 28.0, y + 120.0), 16.0, icons::BUILD, DIM);
            ui::label(ctx, UI, x + 42.0, y + 120.0, 16.0, DIM, false, 0.0, SPECIALS[kind as usize].name);
            let seeder = game.mine().find(|c| c.force[U::Seeder as usize] > 0).map(|c| c.id);
            let row = Rect::new(x + 20.0, y + 134.0, w - 40.0, 34.0);
            let h = ui::button(ctx, UI, "colonize", row, "Colonize", ACCENT, seeder.is_some());
            if let (true, Some(source)) = (h.clicked, seeder.and_then(|from| game.colony(from))) {
                cx.hud.plan = Some(Plan { to: id, from: source.id, force: suggest(source, Mission::Colonize), mission: Mission::Colonize });
                cx.cues.push("select");
            }
            if h.hovered && seeder.is_none() {
                cx.tip("Needs a Seeder", "Built at a Shipyard", DIM, vec2(row.x + row.w * 0.5, row.y));
            }
        }
    }
    if let Some(mission) = open {
        if let Some(from) = cx.staging(id) {
            let force = suggest(game.colony(from).unwrap(), mission);
            cx.hud.plan = Some(Plan { to: id, from, force, mission });
            cx.cues.push("select");
        }
    }
}

/// Bottom centre, at a colony of yours: what to build and train. Nothing is shown before it
/// can be had: buildings appear as Command rises, units as their makers do, and a tab once
/// there is a Barracks or a Shipyard to fill it.
fn deck(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let base = cx.base;
    let Some(c) = cx.here.and_then(|id| game.colony(id)).filter(|c| c.owner == PLAYER) else { return };
    let tabs = [("Build", icons::BUILD, true), ("Troops", icons::TROOPS, c.level(B::Barracks) > 0), ("Ships", icons::SHIPS, c.level(B::Shipyard) > 0)];
    let tab = Some(cx.hud.tab.min(2) as usize).filter(|t| tabs[*t].2).unwrap_or(0);
    let units: Vec<U> = UNITS.into_iter().filter(|u| u.def().ground == (tab == 1) && c.fields(*u)).collect();
    let builds: Vec<B> = BUILDINGS.into_iter().filter(|b| c.offers(*b)).collect();
    let count = if tab == 0 { builds.len() } else { units.len() };
    let th = 108.0;
    let tw = ((cx.r - cx.l - 80.0) / count.max(1) as f32 - 6.0).min(92.0);
    let w = (count as f32 * (tw + 6.0) + 18.0).max(360.0);
    let rect = Rect::new(960.0 - w * 0.5, 1080.0 - 22.0 - th - 24.0, w, th + 24.0);
    cx.hud.deck_top = rect.y - 34.0;
    ui::plate(ctx, BACK, rect, 14.0, PLATE, LINE);
    ui::block(ctx, UI, rect);

    // Tabs sit on the deck's top edge.
    let mut tx = rect.x;
    for (i, (name, glyph, there)) in tabs.into_iter().enumerate() {
        if !there || !(tabs[1].2 || tabs[2].2) {
            continue;
        }
        let t = Rect::new(tx, rect.y - 34.0, 112.0, 30.0);
        tx += 116.0;
        let h = ui::hit(ctx, UI, ("tab", i), t);
        cx.mark(Want::Tab(i as u8), t);
        let on = tab == i;
        ui::plate(ctx, BACK, t, 7.0, if on { ACCENT } else if h.hovered { LIT } else { PLATE }, if on { Color::WHITE.alpha(0.4) } else { LINE });
        ui::block(ctx, UI, t);
        let ink = if on { ui::INK } else if h.hovered { TEXT } else { DIM };
        ui::icon(ctx, UI, vec2(t.x + 20.0, t.y + 15.0), 15.0, glyph, ink);
        ui::label(ctx, UI, t.x + 36.0, t.y + 15.0, 16.0, ink, true, 0.0, name);
        if h.clicked && !on {
            cx.hud.tab = i as u8;
            cx.cues.push("select");
        }
    }

    // What the barracks or the yard is working on.
    if tab > 0 {
        let q = &c.queue[tab - 1];
        if let Some(first) = q.first() {
            let (qx, qy) = (rect.x + rect.w - 200.0, rect.y - 34.0);
            ui::plate(ctx, BACK, Rect::new(qx, qy, 200.0, 30.0), 6.0, PLATE, LINE);
            ui::label(ctx, UI, qx + 12.0, qy + 11.0, 15.0, TEXT, false, 0.0, first.def().name);
            if q.len() > 1 {
                ui::label(ctx, UI, qx + 188.0, qy + 11.0, 14.0, DIM, true, 1.0, &format!("+{}", q.len() - 1));
            }
            ui::bar(ctx, UI, Rect::new(qx + 10.0, qy + 22.0, 180.0, 4.0), (c.progress[tab - 1] / first.def().secs) as f32, LINE, ACCENT);
        }
    }

    let shift = ctx.input.down(Key::Shift);
    for i in 0..count {
        let tile = Rect::new(960.0 - (count as f32 * (tw + 6.0) - 6.0) * 0.5 + i as f32 * (tw + 6.0), rect.y + 12.0, tw, th);
        let h = ui::hit(ctx, UI, ("tile", tab, i), tile);
        let tile = Rect::new(tile.x, tile.y - if h.held { 0.0 } else if h.hovered { 5.0 } else { 0.0 }, tw, th);
        let art = Rect::new(tile.x + 6.0, tile.y + 5.0, tw - 12.0, 58.0);
        let middle = tile.x + tw * 0.5;
        let turn = if h.hovered { cx.time * 0.8 } else { 0.0 };
        let refusal = if tab == 0 {
            let b = builds[i];
            cx.mark(Want::Build(b), tile);
            let level = c.level(b);
            let can = game.can_build(c.id, b);
            let work = c.work.as_ref().filter(|w| w.b == b);
            let afford = !matches!(can, Err("Not enough resources"));
            let in_hand = cx.hud.placing.as_ref().is_some_and(|p| p.b == b);
            ui::plate(ctx, BACK, tile, 8.0, if h.hovered { LIT } else { RAISED }, if work.is_some() || in_hand { ACCENT } else if h.hovered { ACCENT.alpha(0.6) } else { LINE });
            if !in_hand {
                cx.hud.thumbs.push(Thumb { model: base.building(b, c.kind), rect: art, owner: PLAYER, dim: if level == 0 && work.is_none() { 0.55 } else { 1.0 }, turn: 0.6 + turn });
            }
            ui::label(ctx, UI, middle, tile.y + 76.0, 14.0, if afford { TEXT } else { DIM }, true, 0.5, b.name(c.kind));
            match work {
                Some(w) => {
                    ui::label(ctx, UI, middle, tile.y + 92.0, 13.0, ACCENT, true, 0.5, &ui::clock(w.left));
                    ui::bar(ctx, UI, Rect::new(tile.x + 8.0, tile.y + th - 9.0, tw - 16.0, 5.0), 1.0 - (w.left / w.total) as f32, LINE, ACCENT);
                }
                None => {
                    // One pip a level, up to what Command allows here now.
                    let cap = c.cap(b).max(level) as usize;
                    let x0 = middle - cap as f32 * 4.5 + 1.5;
                    for k in 0..cap {
                        ui::fill(ctx, UI, Rect::new(x0 + k as f32 * 9.0, tile.y + 91.0, 6.0, 6.0), if k < level as usize { ACCENT } else { LINE });
                    }
                }
            }
            if h.hovered {
                let next = level + 1;
                let more = next <= b.max_level();
                let mut lines = vec![(b.what(c.kind).to_string(), DIM)];
                if let Err(why) = can {
                    lines.push((why.to_string(), WARN));
                }
                let title = if level == 0 { b.name(c.kind).to_string() } else if more { format!("{} · level {next}", b.name(c.kind)) } else { b.name(c.kind).to_string() };
                cx.hud.tip = Some(Tip { title, lines, cost: more.then(|| (b.cost(next), b.secs(next))), at: vec2(middle, tile.y) });
            }
            // A new building is picked up to be put somewhere; one that stands is raised where it is.
            if level == 0 && work.is_none() && b != B::Bastion {
                if h.hovered && ctx.input.mouse_pressed(Mouse::Left) && can.is_ok() {
                    cx.hud.placing = Some(Placing { at: c.id, b, spot: None });
                    cx.cues.push("select");
                }
                if can.is_ok() {
                    continue;
                }
            } else if h.clicked && can.is_ok() {
                cx.orders.push(Order::Build { at: c.id, b, spot: None });
            }
            can.err()
        } else {
            let u = units[i];
            cx.mark(Want::Train(u), tile);
            let d = u.def();
            let can = c.can_make(u).and(game.can_train(c.id, u));
            let queued = c.queue[tab - 1].iter().filter(|x| **x == u).count();
            ui::plate(ctx, BACK, tile, 8.0, if h.hovered { LIT } else { RAISED }, if queued > 0 { ACCENT.alpha(0.7) } else if h.hovered { ACCENT.alpha(0.6) } else { LINE });
            cx.hud.thumbs.push(Thumb { model: base.unit(u), rect: art, owner: PLAYER, dim: 1.0, turn: 0.7 + turn });
            ui::label(ctx, UI, middle, tile.y + 76.0, 14.0, TEXT, true, 0.5, d.name);
            let have = c.force[u as usize];
            ui::label(ctx, UI, middle, tile.y + 95.0, 15.0, if have > 0 { TEXT } else { FAINT }, true, 0.5, &format!("{have}"));
            if queued > 0 {
                ui::label(ctx, UI, tile.x + tw - 8.0, tile.y + 14.0, 14.0, ACCENT, true, 1.0, &format!("+{queued}"));
            }
            if h.hovered {
                let mut lines = vec![(d.what.to_string(), DIM)];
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
                None => {
                    cx.cues.push("build");
                    cx.burst(vec2(middle, tile.y + 36.0), ACCENT, 9);
                }
                Some(why) => {
                    cx.toast(icons::WARN, WARN, why.to_string());
                    cx.cues.push("refused");
                }
            }
        }
    }
}

/// Bottom centre, with a plan open: pick who goes, see the odds or the goods, launch.
fn planner(ctx: &mut Ctx, cx: &mut Cx) {
    let game = cx.game;
    let base = cx.base;
    let Some(Plan { to, mut from, mut force, mission }) = cx.hud.plan.take() else { return };
    let Some(mut source) = game.colony(from).filter(|c| c.owner == PLAYER) else { return };
    let (title, tone) = match mission {
        Mission::Raid => ("Raid", WARN),
        Mission::Invade => ("Invade", BAD),
        Mission::Colonize => ("Colonize", ACCENT),
        Mission::Trade => ("Trade with", GOOD),
        _ => ("Reinforce", ACCENT),
    };
    // Troops stay home from a trade run or a colony ship.
    let goes = |u: &U, c: &Colony| c.force[*u as usize] > 0 && (!u.def().ground || !matches!(mission, Mission::Trade | Mission::Colonize));
    let side = 230.0;
    let shown = UNITS.into_iter().filter(|u| goes(u, source)).count();
    let (tw, th) = (((cx.r - cx.l - 120.0 - side) / shown.max(1) as f32 - 6.0).min(88.0), 124.0);
    let w = (shown.max(3) as f32 * (tw + 6.0) + 40.0 + side).max(600.0);
    let rect = Rect::new(960.0 - w * 0.5, 1080.0 - 22.0 - th - 62.0, w, th + 62.0);
    ui::plate(ctx, BACK, rect, 14.0, PLATE, tone.alpha(0.4));
    ui::block(ctx, UI, rect);
    ui::label(ctx, UI, rect.x + 20.0, rect.y + 24.0, 20.0, tone, true, 0.0, &format!("{title} {}", game.map.planet_name(to)));

    // Which of your worlds the fleet leaves from, when there is a choice.
    let stages: Vec<Pid> = game.mine().filter(|c| c.id != to && force_count(&c.force, false) > 0).map(|c| c.id).collect();
    if stages.len() > 1 {
        let pick = Rect::new(rect.x + rect.w - 50.0 - 190.0, rect.y + 10.0, 190.0, 28.0);
        ui::label(ctx, UI, pick.x - 10.0, rect.y + 24.0, 13.0, FAINT, true, 1.0, "From");
        if ui::button(ctx, UI, "from", pick, game.map.planet_name(from), ACCENT, true).clicked {
            from = stages[stages.iter().position(|p| *p == from).map_or(0, |i| (i + 1) % stages.len())];
            source = game.colony(from).unwrap();
            force = suggest(source, mission);
            cx.cues.push("select");
        }
    }
    if ui::icon_button(ctx, UI, "close", Rect::new(rect.x + rect.w - 40.0, rect.y + 10.0, 28.0, 28.0), icons::CLOSE, DIM).clicked {
        cx.cues.push("back");
        return;
    }

    let step = if ctx.input.down(Key::Shift) { 5 } else { 1 };
    for (i, u) in UNITS.into_iter().filter(|u| goes(u, source)).enumerate() {
        let tile = Rect::new(rect.x + 14.0 + i as f32 * (tw + 6.0), rect.y + 48.0, tw, th);
        let have = source.force[u as usize];
        let n = &mut force[u as usize];
        *n = (*n).min(have);
        ui::plate(ctx, BACK, tile, 8.0, RAISED, if *n > 0 { ACCENT.alpha(0.6) } else { LINE });
        cx.hud.thumbs.push(Thumb { model: base.unit(u), rect: Rect::new(tile.x + 6.0, tile.y + 2.0, tw - 12.0, 54.0), owner: PLAYER, dim: if *n > 0 { 1.0 } else { 0.4 }, turn: 0.7 });
        ui::label(ctx, UI, tile.x + tw * 0.5, tile.y + 66.0, 13.0, TEXT, true, 0.5, u.def().name);
        ui::label(ctx, UI, tile.x + tw * 0.5, tile.y + 83.0, 15.0, if *n > 0 { ACCENT } else { DIM }, true, 0.5, &format!("{n} / {have}"));
        let half = (tw - 16.0) * 0.5;
        if ui::icon_button(ctx, UI, ("less", i), Rect::new(tile.x + 6.0, tile.y + 96.0, half, 22.0), icons::MINUS, DIM).clicked {
            *n = n.saturating_sub(step);
        }
        if ui::icon_button(ctx, UI, ("more", i), Rect::new(tile.x + tw - 6.0 - half, tile.y + 96.0, half, 22.0), icons::PLUS, DIM).clicked {
            *n = (*n + step).min(have);
        }
    }

    let sx = rect.x + rect.w - side;
    ui::fill(ctx, UI, Rect::new(sx - 12.0, rect.y + 52.0, 2.0, th - 8.0), LINE);
    let mut row = rect.y + 62.0;
    if mission == Mission::Trade {
        // What each run brings home.
        let goods = game.trade_goods(from, to, &force);
        for r in 0..RES {
            let at = sx + r as f32 * 70.0;
            ui::icon(ctx, UI, vec2(at + 8.0, row), 16.0, ui::RES_ICON[r], ui::RES[r]);
            ui::label(ctx, UI, at + 20.0, row, 17.0, TEXT, true, 0.0, &format!("+{}", ui::num(goods[r])));
        }
        row += 24.0;
    } else if let Some(t) = game.colony(to).filter(|c| c.owner != PLAYER) {
        // The odds: your fleet against what waits in orbit, your troops against what waits below.
        for (glyph, ours, theirs) in [(icons::SHIPS, side_power(&force, false), t.orbit_power()), (icons::TROOPS, side_power(&force, true), t.ground_power())] {
            ui::icon(ctx, UI, vec2(sx + 8.0, row), 15.0, glyph, DIM);
            let share = if ours + theirs > 0.0 { (ours / (ours + theirs)) as f32 } else { 0.5 };
            ui::bar(ctx, UI, Rect::new(sx + 26.0, row - 4.0, side - 46.0, 8.0), share, BAD.alpha(0.8), ACCENT);
            row += 20.0;
        }
    }
    let (troops, room) = (force_count(&force, true), capacity(&force));
    if troops > 0 || room > 0 && mission != Mission::Trade {
        ui::icon(ctx, UI, vec2(sx + 8.0, row + 4.0), 15.0, icons::TROOPS, DIM);
        ui::label(ctx, UI, sx + 22.0, row + 4.0, 15.0, if troops > room { BAD } else { TEXT }, true, 0.0, &format!("{troops} / {room}"));
    }
    ui::icon(ctx, UI, vec2(sx + 108.0, row + 4.0), 15.0, icons::CLOCK, DIM);
    ui::label(ctx, UI, sx + 122.0, row + 4.0, 15.0, TEXT, true, 0.0, &ui::clock(game.travel_secs(from, to, &force)));
    let can = game.can_launch(from, to, &force, mission);
    let go = Rect::new(sx, rect.y + rect.h - 50.0, side - 20.0, 36.0);
    let h = ui::button(ctx, UI, "launch", go, "Launch", tone, can.is_ok());
    cx.mark(Want::Button("launch"), go);
    if let (Err(why), true) = (can, h.hovered) {
        cx.tip(why, "", WARN, vec2(go.x + go.w * 0.5, go.y));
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
        let rect = Rect::new(960.0 - 230.0, y, 460.0, 50.0);
        let h = ui::hit(ctx, UI, ("battle", b.fleet), rect);
        let ours = b.attacker == PLAYER;
        ui::plate(ctx, BACK, rect, 10.0, if h.hovered { LIT } else { PLATE }, BAD.alpha(0.45 + 0.25 * (cx.time * 4.0).sin()));
        ui::block(ctx, UI, rect);
        let space = b.phase == Phase::Space;
        ui::icon(ctx, UI, vec2(rect.x + 24.0, rect.y + 25.0), 22.0, if space { icons::SHIPS } else { icons::TROOPS }, BAD);
        ui::label(ctx, UI, rect.x + 46.0, rect.y + 25.0, 18.0, TEXT, true, 0.0, game.map.planet_name(b.at));
        let bars = Rect::new(rect.x + 180.0, rect.y + 14.0, if ours { 170.0 } else { 264.0 }, 8.0);
        ui::bar(ctx, UI, bars, share(&b.atk_hp, &b.atk_start), LINE, faction_color(b.attacker));
        // The defender's troops and ships, or its guns and shield when it has none.
        let guns = (b.structs.iter().sum::<f64>() + b.shield) / (b.structs_start.iter().sum::<f64>() + b.shield_start).max(1.0);
        let held = if b.def_start.iter().any(|n| *n > 0) { share(&b.def_hp, &b.def_start) } else { guns as f32 };
        ui::bar(ctx, UI, Rect::new(bars.x, bars.y + 14.0, bars.w, 8.0), held, LINE, faction_color(b.defender));
        if ours && ui::button(ctx, UI, ("retreat", b.fleet), Rect::new(rect.x + 360.0, rect.y + 10.0, 88.0, 30.0), if b.retreat { "Leaving" } else { "Retreat" }, WARN, !b.retreat).clicked {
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
    let mut y = if cx.here.is_some() { 340.0 } else { 84.0 };
    for t in cx.hud.toasts.iter().rev() {
        let show = (t.age / 0.18).min(1.0) * ((4.5 - t.age) / 0.4).min(1.0);
        let pop = 18.0 * (std::f32::consts::PI * (t.age / 0.32).min(1.0)).sin();
        let rect = Rect::new(cx.r - 28.0 - 280.0 + (1.0 - show) * 40.0 - pop, y, 280.0, 36.0);
        ui::plate(ctx, TOP, rect, 8.0, PLATE.alpha(0.94 * show), t.tone.alpha(0.6 * show));
        ui::icon(ctx, TOP, vec2(rect.x + 20.0, rect.y + 18.0), 16.0, t.icon, t.tone.alpha(show));
        ui::label(ctx, TOP, rect.x + 38.0, rect.y + 18.0, 16.0, TEXT.alpha(show), false, 0.0, &t.text);
        y += 42.0;
    }

    const FLIGHT: f32 = 0.75;
    for f in &mut cx.hud.flyers {
        f.age += dt;
    }
    let home = |res: usize| vec2(BANK_X + 34.0 + res as f32 * BANK_W, 37.0);
    for i in 0..cx.hud.flyers.len() {
        let (res, age) = (cx.hud.flyers[i].res, cx.hud.flyers[i].age);
        if age >= FLIGHT {
            cx.hud.pulse[res] = 1.0;
            cx.burst(home(res), ui::RES[res], 5);
        } else if age >= 0.0 {
            let k = age / FLIGHT;
            // Up and out first, then home, trailing sparkles.
            let at = cx.hud.flyers[i].from.lerp(home(res), k * k * (3.0 - 2.0 * k)) + vec2(0.0, -90.0) * (std::f32::consts::PI * k).sin();
            ui::dot(ctx, TOP, at, 15.0, ui::RES[res].alpha(0.4));
            ui::icon(ctx, TOP, at, 20.0, ui::RES_ICON[res], ui::RES[res]);
            if (age * 24.0) as u32 != ((age - dt) * 24.0) as u32 {
                cx.hud.sparks.push(Spark { at, vel: vec2(0.0, 30.0), age: 0.0, life: 0.35, tone: ui::RES[res] });
            }
        }
    }
    cx.hud.flyers.retain(|f| f.age < FLIGHT);
}

/// Sparkles: they fly out, slow, sink a little and wink away.
fn sparks(ctx: &mut Ctx, cx: &mut Cx, dt: f32) {
    for s in &mut cx.hud.sparks {
        s.age += dt;
        s.vel = s.vel * (1.0 - 3.0 * dt).max(0.0) + vec2(0.0, 150.0 * dt);
        s.at += s.vel * dt;
    }
    cx.hud.sparks.retain(|s| s.age < s.life);
    for s in &cx.hud.sparks {
        let k = 1.0 - s.age / s.life;
        ui::sparkle(ctx, TOP, s.at, 5.0 + 12.0 * k, s.tone.alpha(k.sqrt()), s.age * 4.0);
    }
}

/// A card in the middle of the screen: it bobs a little, and sparkles wink round its edge.
fn card(ctx: &mut Ctx, time: f32, rect: Rect, tone: Color) -> Rect {
    let rect = Rect::new(rect.x, rect.y + 4.0 * (time * 1.7).sin(), rect.w, rect.h);
    ui::plate(ctx, TOP, rect, 18.0, PLATE.alpha(0.97), tone);
    ui::block(ctx, TOP, rect);
    for k in 0..8 {
        let f = k as f32;
        let wink = (time * 1.9 + f * 1.7).sin().max(0.0).powi(3);
        let at = vec2(rect.x + rect.w * (f * 0.618 + 0.11).fract(), if k % 2 == 0 { rect.y } else { rect.y + rect.h }) + vec2((f * 2.4).sin(), (f * 1.3).cos()) * 14.0;
        ui::sparkle(ctx, TOP, at, 4.0 + 18.0 * wink, Color::WHITE.alpha(wink), time * 0.6 + f);
    }
    rect
}

/// The tip for whatever is under the pointer.
fn tip(ctx: &mut Ctx, cx: &mut Cx) {
    let Some(t) = cx.hud.tip.take() else { return };
    let mut w = ui::width(ctx, TOP, 18.0, true, &t.title);
    for (line, _) in &t.lines {
        w = w.max(ui::width(ctx, TOP, 15.0, false, line));
    }
    let w = (w + 32.0).max(if t.cost.is_some() { 240.0 } else { 0.0 });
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
        ui::fill(ctx, TOP, Rect::new(x + 16.0, row - 8.0, w - 32.0, 2.0), LINE);
        let mut at = x + 16.0;
        for r in 0..RES {
            if cost[r] < 0.5 {
                continue;
            }
            let text = ui::num(cost[r]);
            ui::icon(ctx, TOP, vec2(at + 7.0, row + 9.0), 14.0, ui::RES_ICON[r], ui::RES[r]);
            ui::label(ctx, TOP, at + 17.0, row + 9.0, 15.0, if cx.game.bank[r] + 1e-6 >= cost[r] { TEXT } else { BAD }, true, 0.0, &text);
            at += 26.0 + ui::width(ctx, TOP, 15.0, true, &text);
        }
        ui::label(ctx, TOP, x + w - 16.0, row + 9.0, 15.0, DIM, true, 1.0, &ui::clock(secs));
    }
}

/// The tutorial: a welcome once, then a marker on the one control that moves things on.
fn coach(ctx: &mut Ctx, cx: &mut Cx) {
    if !cx.game.tutorial {
        return;
    }
    if cx.hud.welcome {
        let rect = card(ctx, cx.time, Rect::new(960.0 - 270.0, 380.0, 540.0, 250.0), ACCENT.alpha(0.8));
        ui::label(ctx, TOP, 960.0, rect.y + 52.0, 40.0, TEXT, true, 0.5, "This world is yours");
        ui::label(ctx, TOP, 960.0, rect.y + 96.0, 19.0, DIM, false, 0.5, "Build it up. Raise an army. Take the cluster.");
        ui::label(ctx, TOP, 960.0, rect.y + 136.0, 17.0, ACCENT, true, 0.5, "Drag to look around   ·   Scroll to zoom");
        if ui::button(ctx, TOP, "begin", Rect::new(rect.x + 40.0, rect.y + 178.0, 280.0, 44.0), "Show me how", ACCENT, true).clicked {
            cx.hud.welcome = false;
            cx.cues.push("select");
        }
        if ui::button(ctx, TOP, "alone", Rect::new(rect.x + 336.0, rect.y + 178.0, 164.0, 44.0), "Skip", DIM, true).clicked {
            cx.hud.welcome = false;
            cx.orders.push(Order::SkipTutorial);
        }
        return;
    }
    let Some(r) = cx.target else { return };
    let beat = 0.5 + 0.5 * (cx.time * 4.5).sin();
    let grow = 4.0 + 5.0 * beat;
    ui::plate(ctx, TOP, Rect::new(r.x - grow, r.y - grow, r.w + grow * 2.0, r.h + grow * 2.0), 8.0, Color::CLEAR, ACCENT.alpha(1.0 - 0.5 * beat));
    ui::plate(ctx, TOP, Rect::new(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0), 8.0, ACCENT.alpha(0.1), ACCENT);
    // A pointer bobbing over it, or beside it when there is no room above.
    let above = r.y > 120.0;
    let at = if above { vec2(r.x + r.w * 0.5, r.y - 26.0 - 8.0 * beat) } else { vec2(r.x - 26.0 - 8.0 * beat, r.y + r.h * 0.5) };
    ui::dot(ctx, TOP, at, 20.0, ACCENT.alpha(0.3));
    ui::icon(ctx, TOP, at, 26.0, if above { icons::POINT } else { icons::NEXT }, Color::WHITE);
}

/// Salvage on the world in view: a ring that runs down with its time, and a pointer over it.
/// A click opens it.
fn salvage(ctx: &mut Ctx, cx: &mut Cx, at: Vec2) {
    let Some(s) = &cx.game.salvage else { return };
    cx.hud.salvage = at;
    let beat = 0.5 + 0.5 * (cx.time * 5.0).sin();
    let h = ui::hit(ctx, UI, "salvage", Rect::new(at.x - 36.0, at.y - 36.0, 72.0, 72.0));
    let r = if h.hovered { 34.0 } else { 28.0 + 3.0 * beat };
    ui::arc(ctx, UI, at, r, 3.0, GOLD.alpha(0.25), 1.0);
    ui::arc(ctx, UI, at, r, 3.0, if h.hovered { Color::WHITE } else { GOLD }, (s.left / SALVAGE_SECS) as f32);
    let over = at - vec2(0.0, r + 22.0 + 8.0 * beat);
    ui::dot(ctx, UI, over, 17.0, GOLD.alpha(0.3));
    ui::icon(ctx, UI, over, 24.0, icons::POINT, Color::WHITE);
    if h.hovered {
        cx.tip("Salvage", "Click to open it", GOLD, at - vec2(0.0, r + 6.0));
    }
    if h.clicked {
        cx.orders.push(Order::Claim);
        cx.burst(at, GOLD, 24);
    }
}

/// 2d 3h, 9h 12m, 42m.
fn span(secs: f64) -> String {
    let m = (secs / 60.0) as u64;
    match (m / 1440, m / 60 % 24, m % 60) {
        (0, 0, m) => format!("{m}m"),
        (0, h, 0) => format!("{h}h"),
        (0, h, m) => format!("{h}h {m}m"),
        (d, 0, _) => format!("{d}d"),
        (d, h, _) => format!("{d}d {h}h"),
    }
}

/// Back after a while: what the colonies made meanwhile, to collect.
fn away(ctx: &mut Ctx, cx: &mut Cx) {
    let (haul, gone) = (cx.game.haul, cx.game.away);
    if haul.iter().sum::<f64>() < 1.0 || (cx.game.tutorial && cx.hud.welcome) {
        return;
    }
    let rect = card(ctx, cx.time, Rect::new(960.0 - 270.0, 370.0, 540.0, 280.0), GOLD.alpha(0.85));
    ui::label(ctx, TOP, 960.0, rect.y + 50.0, 40.0, TEXT, true, 0.5, "Welcome back");
    let line = format!("Away {}. Your colonies kept working at half pace.", span(gone));
    ui::label(ctx, TOP, 960.0, rect.y + 92.0, 19.0, DIM, false, 0.5, &line);
    // Nothing more could be put by: say what would let more.
    let most = cx.game.away_room();
    if haul.iter().any(|h| *h >= most) {
        ui::label(ctx, TOP, 960.0, rect.y + 118.0, 16.0, ACCENT, true, 0.5, "They ran out of room  ·  Depots make more");
    }
    let beat = 0.5 + 0.5 * (cx.time * 3.0).sin();
    for r in 0..RES {
        let x = 960.0 + (r as f32 - 1.0) * 160.0;
        let text = format!("+{}", ui::num(haul[r]));
        let w = ui::width(ctx, TOP, 34.0, true, &text);
        ui::icon(ctx, TOP, vec2(x - w * 0.5 - 6.0, rect.y + 166.0), 28.0 + 3.0 * beat, ui::RES_ICON[r], ui::RES[r]);
        ui::label(ctx, TOP, x - w * 0.5 + 16.0, rect.y + 166.0, 34.0, if haul[r] >= most { WARN } else { TEXT }, true, 0.0, &text);
    }
    if ui::button(ctx, TOP, "collect", Rect::new(rect.x + 110.0, rect.y + 212.0, 320.0, 46.0), "Collect", GOLD, true).clicked {
        cx.orders.push(Order::Collect);
        cx.burst(vec2(960.0, rect.y + 235.0), GOLD, 30);
    }
}

/// The game is won: say so once, and offer to carry on.
fn victory(ctx: &mut Ctx, cx: &mut Cx) {
    let rect = card(ctx, cx.time, Rect::new(960.0 - 240.0, 400.0, 480.0, 210.0), ACCENT);
    ui::label(ctx, TOP, 960.0, rect.y + 56.0, 40.0, ACCENT, true, 0.5, "The cluster is yours");
    let line = format!("{} worlds · {} · {} stars won", cx.game.mine().count(), ui::clock(cx.game.t), cx.game.stars_won());
    ui::label(ctx, TOP, 960.0, rect.y + 104.0, 18.0, DIM, false, 0.5, &line);
    if ui::button(ctx, TOP, "carry on", Rect::new(rect.x + 30.0, rect.y + 142.0, 200.0, 40.0), "Carry on", ACCENT, true).clicked {
        cx.hud.carried_on = true;
    }
    if ui::button(ctx, TOP, "again", Rect::new(rect.x + 250.0, rect.y + 142.0, 200.0, 40.0), "New cluster", GOLD, true).clicked {
        cx.orders.push(Order::NewGame);
        cx.hud.carried_on = false;
    }
}

/// A page of models at a size to judge them by: 0 and 1 the buildings, 2 each world's own,
/// 3 on the units, ten to a page.
fn gallery(cx: &mut Cx, page: usize, only: Option<usize>, turn: Option<f32>) {
    let mut models: Vec<_> = match page {
        0 | 1 => BUILDINGS.iter().filter(|b| **b != B::Special).skip(page * 8).take(8).map(|&b| cx.base.building(b, 0)).collect(),
        2 => (0..KINDS as u8).map(|k| cx.base.building(B::Special, k)).collect(),
        _ => UNITS.iter().skip((page - 3) * 10).take(10).map(|&u| cx.base.unit(u)).collect(),
    };
    if let Some(i) = only {
        models = vec![models[i]];
    }
    let cols = match models.len() {
        1 => 1,
        2..=8 => 4,
        _ => 5,
    };
    let (w, h) = (1920.0 / cols as f32, 1080.0 / models.len().div_ceil(cols) as f32);
    for (i, model) in models.into_iter().enumerate() {
        let rect = Rect::new((i % cols) as f32 * w, (i / cols) as f32 * h, w, h);
        cx.hud.thumbs.push(Thumb { model, rect, owner: PLAYER, dim: 1.0, turn: turn.unwrap_or(0.6 + cx.time * 0.5) });
    }
}
