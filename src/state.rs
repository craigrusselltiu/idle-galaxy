//! The game in play: loaded when the run starts, moved on every frame, saved as it goes. The
//! rules themselves are `galaxy_sim`; this keeps one game of them and passes what happened
//! each frame on to whoever shows it (effects, sound, the interface).

use crate::platform;
use crate::universe::{wall_seconds, Focus, PLANET};
use fowlr::prelude::*;
use galaxy_sim::{Event, Force, Game, Mission, Pid, B, U};

const SAVE: &str = "save.json";

#[derive(Component, Default)]
pub struct Sim {
    #[fowlr(skip)]
    pub game: Option<Game>,
    /// What happened this frame.
    #[fowlr(skip)]
    pub events: Vec<Event>,
    /// What the interface asked for this frame, carried out at the start of the next.
    #[fowlr(skip)]
    pub orders: Vec<Order>,
    /// What an order came to, for the interface to say: the reason it was refused.
    #[fowlr(skip)]
    pub refused: Option<&'static str>,
    pub saved_at: f32,
    /// A new game started this frame.
    pub fresh: bool,
    /// A game started or was loaded this frame: the camera goes home.
    pub opened: bool,
}

pub enum Order {
    /// Raise a building a level; a new one at `spot` on the globe, or near the Command.
    Build { at: Pid, b: B, spot: Option<[f32; 3]> },
    Train(Pid, U, u32),
    Untrain(Pid, U),
    Launch { from: Pid, to: Pid, force: Force, mission: Mission },
    Recall(u32),
    SkipTutorial,
    /// Bank what was made while away.
    Collect,
    /// Open the salvage lying on a world.
    Claim,
    /// Leave for a new cluster, stars carried.
    NewGame,
}

impl Sim {
    pub fn game(&self) -> &Game {
        self.game.as_ref().expect("the game is loaded before anything reads it")
    }

    pub fn focus(&self, at: Pid) -> Focus {
        Focus::planet(self.game().map.systems[at.sys as usize].star, at.planet as usize)
    }

    pub fn system_focus(&self, sys: usize) -> Focus {
        Focus::star(self.game().map.systems[sys].star)
    }

    /// The charted system a focus is in.
    pub fn system_of(&self, f: &Focus) -> Option<usize> {
        if f.kind < crate::universe::STAR {
            return None;
        }
        self.game().map.find(f.star_id())
    }

    pub fn pid(&self, f: &Focus) -> Option<Pid> {
        if f.kind != PLANET {
            return None;
        }
        self.system_of(f).map(|s| Pid::new(s, f.planet as usize))
    }
}

fn seed() -> u64 {
    match std::env::var("GALAXY_SEED").ok().and_then(|s| s.parse().ok()) {
        Some(s) => s,
        None => (wall_seconds() * 1000.0) as u64,
    }
}

fn load() -> Option<Game> {
    if std::env::var_os("GALAXY_FRESH").is_some() {
        return None;
    }
    let text = platform::load(SAVE)?;
    let (wall, game): (f64, Game) = serde_json::from_str(&text).ok()?;
    let mut game = game.restore();
    game.catch_up(wall_seconds() - wall);
    Some(game)
}

fn save(game: &Game) {
    if let Ok(text) = serde_json::to_string(&(wall_seconds(), game)) {
        platform::save(SAVE, &text);
    }
}

pub fn update(ctx: &mut Ctx) {
    let mut sim = ctx.world.res_mut::<Sim>();
    sim.fresh = false;
    sim.opened = false;
    if sim.game.is_none() {
        let loaded = load();
        sim.fresh = loaded.is_none();
        sim.opened = true;
        sim.game = Some(loaded.unwrap_or_else(|| Game::new(seed())));
    }
    let orders = std::mem::take(&mut sim.orders);
    let mut important = false;
    for order in orders {
        let game = sim.game.as_mut().unwrap();
        let result = match order {
            Order::Build { at, b, spot } => game.build(at, b, spot),
            Order::Train(at, u, n) => game.train(at, u, n).map(|_| ()),
            Order::Untrain(at, u) => {
                game.untrain(at, u);
                Ok(())
            }
            Order::Launch { from, to, force, mission } => game.launch(from, to, force, mission).map(|_| ()),
            Order::SkipTutorial => {
                game.tutorial = false;
                Ok(())
            }
            Order::Recall(id) => {
                game.recall(id);
                Ok(())
            }
            Order::Collect => {
                game.collect();
                Ok(())
            }
            Order::Claim => {
                game.claim();
                Ok(())
            }
            Order::NewGame => {
                *game = game.ascend(seed());
                (sim.fresh, sim.opened) = (true, true);
                Ok(())
            }
        };
        important = true;
        if let Err(why) = result {
            sim.refused = Some(why);
        }
    }
    // Salvage comes down where you are looking, on a world of yours.
    let focus = ctx.world.res::<crate::cam::Cam>().focus;
    let looked = ctx.world.res::<crate::base::Base>().looked.filter(|l| l.0 == focus.planet);
    let here = sim.pid(&focus);
    // A long gap (a hidden tab, a stalled window) is time away, not one enormous step.
    let dt = ctx.dt as f64;
    let game = sim.game.as_mut().unwrap();
    if let (Some(at), Some((_, near))) = (here, looked) {
        game.drop_salvage(at, near);
    }
    if dt > 2.0 {
        game.catch_up(dt);
    } else {
        game.tick(dt);
    }
    let events = std::mem::take(&mut game.events);
    important |= events.iter().any(|e| !matches!(e, Event::Fell { .. } | Event::Trained { .. }));
    sim.events = events;
    // Where each colony stands is where the camera looks when it looks at its world.
    let game = sim.game();
    let mut uni = ctx.world.res_mut::<crate::universe::Universe>();
    uni.sites.clear();
    for c in &game.colonies {
        let site = fowlr::glam::DVec3::new(c.site[0] as f64, c.site[1] as f64, c.site[2] as f64);
        uni.sites.insert((game.map.systems[c.id.sys as usize].star, c.id.planet as u32), site);
    }
    drop(uni);
    if important || ctx.time - sim.saved_at > 10.0 {
        sim.saved_at = ctx.time;
        save(sim.game());
    }
}
