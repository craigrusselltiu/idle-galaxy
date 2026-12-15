//! The rules of Idle Galaxy. `data` holds every table (buildings, units, planets, factions),
//! `map` charts the home cluster from the seed, `game` is the state and what changes it, and
//! `battle` resolves fights. Nothing here touches the engine, the disk or the clock.

pub mod battle;
pub mod data;
pub mod game;
pub mod map;

pub use data::*;
pub use game::{Battle, Colony, Event, Fleet, Game, Mission, Outcome, Phase, Prize, Salvage, Work, GOALS};
pub use map::{Map, Pid, SysInfo};
