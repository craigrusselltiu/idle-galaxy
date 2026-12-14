//! The Frontier: the requests the interface makes, the state that answers them, and the rules
//! (costs, build times, production, storage) the interface shows ahead of time.

use cosmos_core::star::StarClass;
use cosmos_core::system::PlanetKind;
use serde::{Deserialize, Serialize};

pub mod state;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Resource {
    Ore,
    Water,
    Biomass,
    Helium3,
    Energy,
}

pub const RESOURCES: [Resource; 5] = [Resource::Ore, Resource::Water, Resource::Biomass, Resource::Helium3, Resource::Energy];

impl Resource {
    pub fn label(self) -> &'static str {
        match self {
            Resource::Ore => "Ore",
            Resource::Water => "Water",
            Resource::Biomass => "Biomass",
            Resource::Helium3 => "Helium-3",
            Resource::Energy => "Energy",
        }
    }
}

/// One amount per resource, in `RESOURCES` order.
pub type Amounts = [f64; 5];

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModuleKind {
    Extractor,
    Solar,
    Silo,
    Habitat,
    Beacon,
}

pub const MODULES: [ModuleKind; 5] = [ModuleKind::Extractor, ModuleKind::Solar, ModuleKind::Silo, ModuleKind::Habitat, ModuleKind::Beacon];

impl ModuleKind {
    pub fn label(self) -> &'static str {
        match self {
            ModuleKind::Extractor => "Extractor",
            ModuleKind::Solar => "Solar array",
            ModuleKind::Silo => "Silo",
            ModuleKind::Habitat => "Habitat",
            ModuleKind::Beacon => "Beacon",
        }
    }

    pub fn purpose(self) -> &'static str {
        match self {
            ModuleKind::Extractor => "Mines the planet's resource",
            ModuleKind::Solar => "Makes energy; stronger near hot stars",
            ModuleKind::Silo => "Holds more of everything",
            ModuleKind::Habitat => "Two more module slots",
            ModuleKind::Beacon => "Reaches further for new claims",
        }
    }
}

/// A module of a base. It works at `level` once `ready_at` has passed, at `level - 1` before.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Module {
    pub kind: ModuleKind,
    pub level: u32,
    pub ready_at: i64,
}

impl Module {
    pub fn level_at(&self, now: i64) -> u32 {
        if now >= self.ready_at { self.level } else { self.level - 1 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Base {
    pub modules: Vec<Module>,
    /// What the base holds, as of `stamp` (unix seconds).
    pub stored: Amounts,
    pub stamp: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Owner {
    pub pilot: u32,
    pub callsign: String,
    pub colour: [f32; 3],
    /// When the claim was made (unix seconds): the earliest claim wins.
    #[serde(default)]
    pub since: i64,
}

/// What the Frontier knows about one star or planet.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Place {
    pub addr: String,
    pub name: Option<String>,
    pub discoverer: Option<String>,
    /// The discoverer's pilot id and when they arrived (unix seconds).
    #[serde(default)]
    pub found_by: u32,
    #[serde(default)]
    pub found_at: i64,
    pub owner: Option<Owner>,
    pub base: Option<Base>,
    /// Where the place sits in the galaxy (kly), for the map.
    pub pos: [f64; 3],
    pub version: u64,
}

/// Another pilot, as of the last sync.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Presence {
    pub pilot: u32,
    pub callsign: String,
    pub colour: [f32; 3],
    /// The pilot's eye, galaxy kly.
    pub pos: [f64; 3],
    /// The address of what they are looking at, if anything.
    pub at: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Request {
    /// Starts a session as the pilot holding `token`, making them (as `pilot`) if new.
    Hello { token: String, callsign: Option<String>, pilot: u32 },
    /// Reports where the pilot is; answered with everything that changed since `since`.
    Sync { pos: [f64; 3], at: Option<String>, since: u64 },
    /// The pilot reached a star or planet: the first visitor discovers it.
    Visit { addr: String },
    Name { addr: String, name: String },
    Callsign { callsign: String },
    Claim { addr: String },
    /// Builds a new module (`slot` = the number of modules) or upgrades the one in `slot`.
    Build { addr: String, slot: usize, module: ModuleKind },
    /// Moves what a base holds into the pilot's bank.
    Collect { addr: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Reply {
    Welcome { token: String, pilot: u32, callsign: String, colour: [f32; 3] },
    World { now: i64, version: u64, pilots: Vec<Presence>, bank: Amounts, places: Vec<Place> },
    Done { message: String },
    Refused { reason: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Envelope<T> {
    pub id: u64,
    pub body: T,
}

// ------------------------------------------------------------------ rules

pub const START_BANK: Amounts = [150.0, 60.0, 60.0, 0.0, 100.0];
pub const MAX_LEVEL: u32 = 5;

/// What a planet yields, and how richly.
pub fn planet_resource(kind: PlanetKind) -> (Resource, f64) {
    match kind {
        PlanetKind::Terran => (Resource::Biomass, 1.2),
        PlanetKind::Ocean => (Resource::Water, 1.5),
        PlanetKind::Desert => (Resource::Ore, 1.0),
        PlanetKind::Arctic => (Resource::Water, 1.0),
        PlanetKind::Lava => (Resource::Ore, 1.6),
        PlanetKind::Toxic => (Resource::Helium3, 0.6),
        PlanetKind::Barren => (Resource::Ore, 1.2),
        PlanetKind::GasGiant => (Resource::Helium3, 1.0),
        PlanetKind::IceGiant => (Resource::Water, 1.3),
    }
}

/// How much a solar array makes around this kind of star.
pub fn star_light(class: StarClass) -> f64 {
    match class {
        StarClass::O | StarClass::B => 2.2,
        StarClass::A => 1.7,
        StarClass::F => 1.3,
        StarClass::G => 1.0,
        StarClass::K => 0.8,
        StarClass::M => 0.55,
        StarClass::Giant => 1.5,
        StarClass::WhiteDwarf => 0.4,
        StarClass::Neutron | StarClass::BlackHole => 0.15,
    }
}

/// The cost of building a module up to `level` (1 for a new one).
pub fn cost(kind: ModuleKind, level: u32) -> Amounts {
    let base: Amounts = match kind {
        ModuleKind::Extractor => [40.0, 0.0, 0.0, 0.0, 20.0],
        ModuleKind::Solar => [50.0, 0.0, 0.0, 0.0, 0.0],
        ModuleKind::Silo => [80.0, 20.0, 0.0, 0.0, 0.0],
        ModuleKind::Habitat => [150.0, 40.0, 80.0, 0.0, 40.0],
        ModuleKind::Beacon => [200.0, 0.0, 0.0, 30.0, 100.0],
    };
    let scale = 1.8f64.powi(level as i32 - 1);
    base.map(|v| (v * scale).round())
}

/// Seconds to build a module up to `level`: minutes at first, hours later.
pub fn build_secs(kind: ModuleKind, level: u32) -> i64 {
    let base = match kind {
        ModuleKind::Extractor => 60,
        ModuleKind::Solar => 45,
        ModuleKind::Silo => 120,
        ModuleKind::Habitat => 300,
        ModuleKind::Beacon => 600,
    };
    base * 3i64.pow(level - 1)
}

/// The cost of a pilot's next claim, given how many they hold.
pub fn claim_cost(held: usize) -> Amounts {
    if held == 0 {
        return [0.0; 5];
    }
    let n = held as f64;
    [300.0 * n, 0.0, 0.0, 40.0 * (n - 1.0), 150.0 * n]
}

fn level_of(base: &Base, kind: ModuleKind, now: i64) -> u32 {
    base.modules.iter().filter(|m| m.kind == kind).map(|m| m.level_at(now)).sum()
}

pub fn slots(base: &Base, now: i64) -> usize {
    3 + 2 * level_of(base, ModuleKind::Habitat, now) as usize
}

/// How much of each resource a base can hold.
pub fn capacity(base: &Base, now: i64) -> f64 {
    300.0 + 500.0 * level_of(base, ModuleKind::Silo, now) as f64
}

/// Beacon levels add reach for new claims, in light years.
pub fn jump_range_ly(beacon_levels: u32) -> f64 {
    80.0 + 50.0 * beacon_levels as f64
}

pub fn beacon_levels(base: &Base, now: i64) -> u32 {
    level_of(base, ModuleKind::Beacon, now)
}

/// Production per hour at `now`.
pub fn rates(base: &Base, kind: PlanetKind, class: StarClass, now: i64) -> Amounts {
    let mut r = [0.0; 5];
    let (res, rich) = planet_resource(kind);
    r[res as usize] += 90.0 * rich * level_of(base, ModuleKind::Extractor, now) as f64;
    r[Resource::Energy as usize] += 60.0 * star_light(class) * level_of(base, ModuleKind::Solar, now) as f64;
    r
}

/// Brings what a base holds up to `now`, up to its capacity, with modules switching on as
/// they finish along the way.
pub fn advance(base: &mut Base, kind: PlanetKind, class: StarClass, now: i64) {
    if now <= base.stamp {
        return;
    }
    let mut marks: Vec<i64> = base.modules.iter().map(|m| m.ready_at).filter(|&t| t > base.stamp && t < now).collect();
    marks.push(now);
    marks.sort_unstable();
    let mut t = base.stamp;
    for next in marks {
        let r = rates(base, kind, class, t);
        let cap = capacity(base, t);
        let hours = (next - t) as f64 / 3600.0;
        for i in 0..5 {
            if r[i] > 0.0 {
                base.stored[i] = (base.stored[i] + r[i] * hours).min(cap.max(base.stored[i]));
            }
        }
        t = next;
    }
    base.stamp = now;
}

pub fn affordable(bank: &Amounts, cost: &Amounts) -> bool {
    bank.iter().zip(cost).all(|(have, need)| have + 1e-9 >= *need)
}

/// A discovery's name: 3 to 24 letters, digits, spaces and hyphens, tidied.
pub fn clean_name(name: &str) -> Option<String> {
    let tidy = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let ok = (3..=24).contains(&tidy.chars().count()) && tidy.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '-');
    ok.then_some(tidy)
}

/// A call sign: 3 to 16 letters, digits and hyphens.
pub fn clean_callsign(name: &str) -> Option<String> {
    let tidy = name.trim().to_string();
    let ok = (3..=16).contains(&tidy.chars().count()) && tidy.chars().all(|c| c.is_alphanumeric() || c == '-');
    ok.then_some(tidy)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base(modules: Vec<Module>) -> Base {
        Base { modules, stored: [0.0; 5], stamp: 0 }
    }

    #[test]
    fn production_waits_for_the_build_and_stops_at_capacity() {
        let mut b = base(vec![Module { kind: ModuleKind::Extractor, level: 1, ready_at: 3600 }]);
        advance(&mut b, PlanetKind::Desert, StarClass::G, 3600);
        assert_eq!(b.stored[0], 0.0, "nothing before the extractor finishes");
        advance(&mut b, PlanetKind::Desert, StarClass::G, 7200);
        assert!((b.stored[0] - 90.0).abs() < 1e-9);
        advance(&mut b, PlanetKind::Desert, StarClass::G, 3600 * 100);
        assert_eq!(b.stored[0], 300.0, "full silo");
    }

    #[test]
    fn a_silo_finishing_midway_raises_the_cap_from_then_on() {
        let mut b = base(vec![
            Module { kind: ModuleKind::Extractor, level: 3, ready_at: 0 },
            Module { kind: ModuleKind::Silo, level: 1, ready_at: 7200 },
        ]);
        advance(&mut b, PlanetKind::Desert, StarClass::G, 3600 * 10);
        assert_eq!(b.stored[0], 800.0);
    }

    #[test]
    fn costs_and_times_grow_with_level() {
        assert_eq!(cost(ModuleKind::Extractor, 1), [40.0, 0.0, 0.0, 0.0, 20.0]);
        assert!(cost(ModuleKind::Extractor, 3)[0] > 120.0);
        assert_eq!(build_secs(ModuleKind::Habitat, 5), 300 * 81);
        assert_eq!(claim_cost(0), [0.0; 5]);
    }

    #[test]
    fn names_are_tidied_and_bounded() {
        assert_eq!(clean_name("  New   Eden "), Some("New Eden".into()));
        assert_eq!(clean_name("ab"), None);
        assert_eq!(clean_name("Bad;name"), None);
        assert_eq!(clean_callsign("Vega-7"), Some("Vega-7".into()));
        assert_eq!(clean_callsign("no spaces"), None);
    }

    #[test]
    fn messages_round_trip_as_json_lines() {
        let e = Envelope { id: 7, body: Request::Build { addr: "0000-0000-00-1".into(), slot: 0, module: ModuleKind::Solar } };
        let line = serde_json::to_string(&e).unwrap();
        assert!(!line.contains('\n'));
        assert_eq!(serde_json::from_str::<Envelope<Request>>(&line).unwrap(), e);
    }
}
