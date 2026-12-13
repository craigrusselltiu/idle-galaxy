//! Seeded generation shared by the game and the Frontier server. Nothing here touches the
//! engine, the disk or the network.

pub mod address;
pub mod billboard;
pub mod galaxy;
pub mod geometry;
pub mod hash;
pub mod lines;
pub mod names;
pub mod noise;
pub mod star;
pub mod system;
pub mod units;

/// The one seed every Cosmos universe is grown from.
pub const UNIVERSE_SEED: u64 = 0xC05_305_0001;
