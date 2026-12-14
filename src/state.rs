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
    /// A new game started this frame: the camera goes home.
    pub fresh: bool,
}

pub enum Order {
    Build(Pid, B),
    Train(Pid, U, u32),
    Untrain(Pid, U),
    Launch { from: Pid, to: Pid, force: Force, mission: Mission },
    Recall(u32),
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
    if sim.game.is_none() {
        let loaded = load();
        sim.fresh = loaded.is_none();
        sim.game = Some(loaded.unwrap_or_else(|| Game::new(seed())));
    }
    let orders = std::mem::take(&mut sim.orders);
    let mut important = false;
    for order in orders {
        let game = sim.game.as_mut().unwrap();
        let result = match order {
            Order::Build(at, b) => game.build(at, b),
            Order::Train(at, u, n) => game.train(at, u, n).map(|_| ()),
            Order::Untrain(at, u) => {
                game.untrain(at, u);
                Ok(())
            }
            Order::Launch { from, to, force, mission } => game.launch(from, to, force, mission).map(|_| ()),
            Order::Recall(id) => {
                game.recall(id);
                Ok(())
            }
            Order::NewGame => {
                *game = Game::new(seed());
                sim.fresh = true;
                Ok(())
            }
        };
        important = true;
        if let Err(why) = result {
            sim.refused = Some(why);
        }
    }
    // A long gap (a hidden tab, a stalled window) is time away, not one enormous step.
    let dt = ctx.dt as f64;
    let game = sim.game.as_mut().unwrap();
    if dt > 2.0 {
        game.catch_up(dt);
    } else {
        game.tick(dt);
    }
    let events = std::mem::take(&mut game.events);
    important |= events.iter().any(|e| !matches!(e, Event::Fell { .. } | Event::Trained { .. }));
    sim.events = events;
    if important || ctx.time - sim.saved_at > 10.0 {
        sim.saved_at = ctx.time;
        save(sim.game());
    }
}
