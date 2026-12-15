//! Seeded generation and per-frame number crunching shared by the game and its rules. Nothing
//! here touches the engine, the disk or the network. Built optimised even in development.

pub mod billboard;
pub mod galaxy;
pub mod geometry;
pub mod hash;
pub mod lines;
pub mod models;
pub mod names;
pub mod noise;
pub mod star;
pub mod system;
pub mod terrain;
pub mod units;

/// The one seed the universe is grown from.
pub const UNIVERSE_SEED: u64 = 0xC05_305_0001;
