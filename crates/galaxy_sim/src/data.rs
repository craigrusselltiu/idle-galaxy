//! Every table in the game: resources, buildings, units, what each kind of planet offers, and
//! the rival factions. Balance lives here and nowhere else.

use serde::{Deserialize, Serialize};

// ------------------------------------------------------------------------------ resources

pub const RES: usize = 3;
pub type Amounts = [f64; RES];
pub const ORE: usize = 0;
pub const FOOD: usize = 1;
pub const ENERGY: usize = 2;
pub const RES_NAMES: [&str; RES] = ["Ore", "Food", "Energy"];

pub fn affordable(bank: &Amounts, cost: &Amounts) -> bool {
    (0..RES).all(|i| bank[i] + 1e-6 >= cost[i])
}

pub fn scaled(a: &Amounts, k: f64) -> Amounts {
    a.map(|v| v * k)
}

// -------------------------------------------------------------------------------- planets

/// Planet kinds, in `galaxy_core::system::PlanetKind` order.
pub const KINDS: usize = 9;
pub const TERRAN: u8 = 0;
pub const GAS_GIANT: u8 = 7;
pub const ICE_GIANT: u8 = 8;
pub const KIND_NAMES: [&str; KINDS] = ["Terran", "Ocean", "Desert", "Frozen", "Lava", "Toxic", "Barren", "Gas giant", "Ice giant"];

/// How well each kind of world yields ore, food and energy.
pub const YIELDS: [Amounts; KINDS] = [
    [1.0, 1.5, 1.0],
    [0.5, 1.9, 1.0],
    [1.2, 0.4, 1.9],
    [0.9, 0.6, 0.9],
    [2.1, 0.0, 1.5],
    [0.9, 1.2, 1.2],
    [1.6, 0.0, 1.2],
    [0.0, 0.0, 2.6],
    [0.0, 0.0, 2.1],
];

/// The building only one kind of world can raise, the unit it unlocks and what it adds.
pub struct Special {
    pub name: &'static str,
    pub unit: U,
    /// Multiplies this colony's yields.
    pub boost: Amounts,
    pub storage: f64,
    /// Multiplies training, ship building and fleet speed from here.
    pub train: f64,
    pub yard: f64,
    pub drive: f64,
    pub perk: &'static str,
}

pub const SPECIALS: [Special; KINDS] = [
    Special { name: "Academy", unit: U::Ranger, boost: [1.0; 3], storage: 0.0, train: 1.4, yard: 1.0, drive: 1.0, perk: "Troops train 40% faster" },
    Special { name: "Tidal Works", unit: U::Leviathan, boost: [1.0, 1.6, 1.0], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+60% food" },
    Special { name: "Sun Spire", unit: U::Strider, boost: [1.0, 1.0, 1.8], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+80% energy" },
    Special { name: "Cryo Vault", unit: U::FrostGuard, boost: [1.0; 3], storage: 4000.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+4000 storage" },
    Special { name: "Deep Forge", unit: U::Titan, boost: [1.6, 1.0, 1.0], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+60% ore" },
    Special { name: "Brood Vat", unit: U::Reaver, boost: [1.0, 1.5, 1.0], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+50% food" },
    Special { name: "Mass Driver", unit: U::Sentinel, boost: [1.0; 3], storage: 0.0, train: 1.0, yard: 1.4, drive: 1.0, perk: "Ships build 40% faster" },
    Special { name: "Sky Harbor", unit: U::Stormwing, boost: [1.0, 1.0, 1.7], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+70% energy" },
    Special { name: "Phase Lab", unit: U::Phantom, boost: [1.0; 3], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.5, perk: "Fleets fly 50% faster" },
];

// ------------------------------------------------------------------------------ buildings

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum B {
    Command,
    Mine,
    Farm,
    Reactor,
    Depot,
    Market,
    Barracks,
    Shipyard,
    Turret,
    Battery,
    Shield,
    Bastion,
    Arc,
    Rail,
    Frost,
    Repair,
    Special,
}

pub const N_B: usize = 17;
pub const BUILDINGS: [B; N_B] = [
    B::Command, B::Mine, B::Farm, B::Reactor, B::Depot, B::Market, B::Barracks, B::Shipyard, B::Turret, B::Battery, B::Shield, B::Bastion, B::Arc, B::Rail, B::Frost,
    B::Repair, B::Special,
];
/// The least angle on the globe between two buildings' middles.
pub const SPACING: f32 = 0.09;
pub const MAX_LEVEL: u8 = 8;
pub const MAX_COMMAND: u8 = 6;

pub struct BuildingDef {
    pub name: &'static str,
    pub cost: Amounts,
    pub secs: f64,
    /// The Command level a colony needs before it can raise this. Until then it is not offered.
    pub command: u8,
    pub what: &'static str,
}

const fn building(name: &'static str, cost: Amounts, secs: f64, command: u8, what: &'static str) -> BuildingDef {
    BuildingDef { name, cost, secs, command, what }
}

pub const BUILDING_DEFS: [BuildingDef; N_B] = [
    building("Command", [280.0, 140.0, 140.0], 22.0, 0, "Unlocks buildings and levels"),
    building("Mine", [60.0, 0.0, 20.0], 6.0, 1, "Digs ore"),
    building("Farm", [50.0, 20.0, 20.0], 6.0, 1, "Grows food"),
    building("Reactor", [70.0, 0.0, 0.0], 7.0, 1, "Makes energy"),
    building("Depot", [120.0, 0.0, 30.0], 9.0, 2, "Stores more, and more while you are away"),
    building("Market", [160.0, 40.0, 60.0], 12.0, 2, "Opens trade routes"),
    building("Barracks", [110.0, 60.0, 30.0], 10.0, 1, "Trains troops"),
    building("Shipyard", [220.0, 0.0, 110.0], 16.0, 2, "Builds ships"),
    building("Turret", [130.0, 0.0, 60.0], 9.0, 2, "Shoots troops"),
    building("Battery", [190.0, 0.0, 110.0], 13.0, 3, "Shoots ships"),
    building("Shield", [240.0, 0.0, 260.0], 18.0, 3, "Soaks damage first"),
    building("Bastion", [560.0, 0.0, 360.0], 26.0, 4, "Guards the orbit"),
    building("Arc Tower", [220.0, 0.0, 180.0], 14.0, 3, "Zaps every squad at once"),
    building("Railgun", [320.0, 0.0, 220.0], 18.0, 4, "Cracks armor and big ships"),
    building("Frost Tower", [260.0, 60.0, 200.0], 16.0, 4, "Weakens attackers"),
    building("Repair Bay", [240.0, 160.0, 120.0], 16.0, 4, "Mends troops and towers"),
    building("Special", [420.0, 200.0, 280.0], 30.0, 3, ""),
];

impl B {
    pub fn def(self) -> &'static BuildingDef {
        &BUILDING_DEFS[self as usize]
    }

    /// Its name on a world of `kind` (the special building's differs by world).
    pub fn name(self, kind: u8) -> &'static str {
        if self == B::Special { SPECIALS[kind as usize].name } else { self.def().name }
    }

    pub fn what(self, kind: u8) -> &'static str {
        if self == B::Special { SPECIALS[kind as usize].perk } else { self.def().what }
    }

    /// The resource a producer makes.
    pub fn output(self) -> Option<usize> {
        match self {
            B::Mine => Some(ORE),
            B::Farm => Some(FOOD),
            B::Reactor => Some(ENERGY),
            _ => None,
        }
    }

    /// Whether a world of `kind` has any use for it: a mine on a gas giant has none.
    pub fn fits(self, kind: u8) -> bool {
        self.output().is_none_or(|r| YIELDS[kind as usize][r] > 0.0)
    }

    pub fn max_level(self) -> u8 {
        match self {
            B::Command => MAX_COMMAND,
            B::Special => 3,
            _ => MAX_LEVEL,
        }
    }

    /// Cost and seconds to reach `level` (from the one below).
    pub fn cost(self, level: u8) -> Amounts {
        scaled(&self.def().cost, 1.58f64.powi(level as i32 - 1))
    }

    pub fn secs(self, level: u8) -> f64 {
        self.def().secs * 1.42f64.powi(level as i32 - 1)
    }
}

/// What a producer at `level` makes each second on a world with yield 1.
pub fn output_rate(level: u8) -> f64 {
    let l = level as f64;
    1.6 * l * (1.0 + 0.12 * (l - 1.0))
}

/// What a Command makes each second by itself, on any world: enough to raise anything from
/// nothing, so no colony can be stuck.
pub fn command_trickle(level: u8) -> Amounts {
    let k = 0.7 + 0.3 * level as f64;
    [1.0 * k, 0.7 * k, 0.7 * k]
}

pub const BASE_STORAGE: f64 = 1200.0;
pub const DEPOT_STORAGE: f64 = 1600.0;
pub const START_BANK: Amounts = [320.0, 200.0, 180.0];

/// With the game closed, colonies make this much of what they would, for this many seconds
/// at most, and put by no more of anything than this many times what your stores hold.
pub const AWAY_RATE: f64 = 0.5;
pub const AWAY_SECS: f64 = 86400.0;
pub const AWAY_STORES: f64 = 10.0;

/// Seconds salvage lies on the ground before it is gone, and a surge of doubled output lasts.
pub const SALVAGE_SECS: f64 = 45.0;
pub const SURGE_SECS: f64 = 60.0;
/// Each star carried from an earlier cluster adds this much to everything you make, and to
/// your rivals' strength.
pub const STAR_BOOST: f64 = 0.25;
pub const STAR_THREAT: f64 = 0.15;

// ---------------------------------------------------------------------------------- units

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum U {
    Trooper,
    Lancer,
    Medic,
    Mortar,
    Sapper,
    Walker,
    Breaker,
    Ranger,
    Leviathan,
    Strider,
    FrostGuard,
    Titan,
    Reaver,
    Sentinel,
    Dart,
    Hauler,
    Corvette,
    Bomber,
    Carrier,
    Jammer,
    Cruiser,
    Dreadnought,
    Seeder,
    Stormwing,
    Phantom,
}

pub const N_U: usize = 25;
pub const UNITS: [U; N_U] = [
    U::Trooper, U::Lancer, U::Medic, U::Mortar, U::Sapper, U::Walker, U::Breaker, U::Ranger, U::Leviathan, U::Strider, U::FrostGuard, U::Titan, U::Reaver,
    U::Sentinel, U::Dart, U::Hauler, U::Corvette, U::Bomber, U::Carrier, U::Jammer, U::Cruiser, U::Dreadnought, U::Seeder, U::Stormwing, U::Phantom,
];
/// Units by kind, counted.
pub type Force = [u32; N_U];
pub const NO_FORCE: Force = [0; N_U];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Infantry,
    Armor,
    Structure,
    Light,
    Heavy,
    Station,
}

/// What a unit does that the others do not.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trait {
    None,
    /// Mends this much health a second in the troops beside it.
    Heal(f64),
    /// Its fire lands on every enemy squad and tower in full, not shared out.
    Splash,
    /// Enemies aim at it first.
    Guard,
    /// Cannot be fired on for this many seconds of a battle.
    Stealth(f64),
    /// Turrets cannot reach it.
    Outrange,
    /// Its fire counts this many times over against a shield.
    Breach(f64),
    /// While one lives, the defender's towers fire this much as hard.
    Jam(f64),
    /// Mends this much health a second in the ships beside it.
    Mend(f64),
    /// Carries this many times its share of loot.
    Loot(f64),
}

pub struct UnitDef {
    pub name: &'static str,
    pub ground: bool,
    pub class: Class,
    pub hp: f64,
    pub dmg: f64,
    /// Deals this many times its damage to that class.
    pub bonus: (Class, f64),
    pub cost: Amounts,
    pub secs: f64,
    /// Barracks level (troops) or Shipyard level (ships) needed. Until then it is not offered.
    pub tier: u8,
    /// The kind of world whose special building unlocks it.
    pub world: Option<u8>,
    /// Troops a ship carries, and loot it hauls.
    pub carry: u32,
    pub cargo: f64,
    /// Ships that can fire on ground defenses from orbit.
    pub bombard: bool,
    pub speed: f64,
    pub does: Trait,
    pub what: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn troop(name: &'static str, class: Class, hp: f64, dmg: f64, bonus: (Class, f64), cost: Amounts, secs: f64, tier: u8, world: Option<u8>, does: Trait, what: &'static str) -> UnitDef {
    UnitDef { name, ground: true, class, hp, dmg, bonus, cost, secs, tier, world, carry: 0, cargo: 6.0, bombard: false, speed: 1.0, does, what }
}

#[allow(clippy::too_many_arguments)]
const fn ship(name: &'static str, class: Class, hp: f64, dmg: f64, bonus: (Class, f64), cost: Amounts, secs: f64, tier: u8, world: Option<u8>, carry: u32, cargo: f64, bombard: bool, speed: f64, does: Trait, what: &'static str) -> UnitDef {
    UnitDef { name, ground: false, class, hp, dmg, bonus, cost, secs, tier, world, carry, cargo, bombard, speed, does, what }
}

use Class::*;

pub const UNIT_DEFS: [UnitDef; N_U] = [
    troop("Trooper", Infantry, 34.0, 6.0, (Infantry, 1.0), [12.0, 22.0, 0.0], 2.5, 1, None, Trait::None, "Cheap and steady"),
    troop("Lancer", Infantry, 38.0, 9.0, (Armor, 2.6), [30.0, 30.0, 6.0], 4.5, 2, None, Trait::None, "Cracks armor"),
    troop("Medic", Infantry, 30.0, 2.0, (Infantry, 1.0), [20.0, 40.0, 10.0], 4.0, 2, None, Trait::Heal(5.0), "Heals troops in battle"),
    troop("Mortar", Armor, 60.0, 5.0, (Infantry, 1.3), [90.0, 20.0, 30.0], 7.0, 3, None, Trait::Splash, "Hits every squad at once"),
    troop("Sapper", Infantry, 44.0, 6.0, (Structure, 1.5), [50.0, 30.0, 40.0], 6.0, 4, None, Trait::Breach(12.0), "Tears down shields"),
    troop("Walker", Armor, 190.0, 18.0, (Infantry, 1.7), [130.0, 30.0, 40.0], 9.0, 3, None, Trait::None, "Mows down infantry"),
    troop("Breaker", Armor, 150.0, 30.0, (Structure, 3.2), [210.0, 0.0, 120.0], 14.0, 5, None, Trait::None, "Levels towers"),
    troop("Ranger", Infantry, 70.0, 15.0, (Infantry, 1.4), [20.0, 40.0, 4.0], 3.5, 1, Some(0), Trait::Outrange, "Turrets can't reach it"),
    troop("Leviathan", Armor, 560.0, 44.0, (Armor, 1.5), [320.0, 260.0, 100.0], 20.0, 2, Some(1), Trait::None, "Walking fortress"),
    troop("Strider", Armor, 90.0, 17.0, (Infantry, 1.3), [70.0, 10.0, 60.0], 5.0, 1, Some(2), Trait::Loot(3.0), "Hauls triple loot"),
    troop("Frost Guard", Armor, 260.0, 11.0, (Infantry, 1.2), [90.0, 60.0, 15.0], 7.0, 1, Some(3), Trait::Guard, "Draws enemy fire"),
    troop("Titan", Armor, 460.0, 62.0, (Structure, 1.8), [520.0, 0.0, 260.0], 24.0, 2, Some(4), Trait::None, "Siege mech"),
    troop("Reaver", Infantry, 24.0, 9.0, (Infantry, 1.0), [0.0, 18.0, 0.0], 1.3, 1, Some(5), Trait::None, "Cheap swarm"),
    troop("Sentinel", Armor, 100.0, 21.0, (Armor, 1.4), [80.0, 0.0, 70.0], 5.0, 1, Some(6), Trait::None, "Drone, needs no food"),
    ship("Dart", Light, 46.0, 8.0, (Light, 1.5), [40.0, 0.0, 16.0], 4.0, 1, None, 0, 20.0, false, 1.3, Trait::None, "Fighter"),
    ship("Hauler", Light, 130.0, 2.0, (Light, 1.0), [70.0, 0.0, 12.0], 6.0, 1, None, 12, 420.0, false, 1.0, Trait::None, "Carries 12 troops, trades"),
    ship("Corvette", Light, 170.0, 20.0, (Light, 1.8), [140.0, 0.0, 70.0], 10.0, 2, None, 0, 60.0, false, 1.1, Trait::None, "Hunts fighters"),
    ship("Bomber", Light, 100.0, 26.0, (Station, 2.8), [150.0, 0.0, 100.0], 11.0, 3, None, 0, 40.0, true, 0.9, Trait::None, "Bombs towers from orbit"),
    ship("Carrier", Heavy, 520.0, 12.0, (Light, 1.2), [360.0, 60.0, 160.0], 20.0, 4, None, 24, 300.0, false, 0.85, Trait::Mend(10.0), "Carries 24, mends ships"),
    ship("Jammer", Light, 120.0, 4.0, (Light, 1.0), [160.0, 0.0, 140.0], 12.0, 3, None, 0, 20.0, false, 1.0, Trait::Jam(0.5), "Halves tower fire"),
    ship("Cruiser", Heavy, 700.0, 58.0, (Heavy, 1.4), [480.0, 0.0, 300.0], 24.0, 4, None, 6, 200.0, false, 0.9, Trait::None, "Ship of the line"),
    ship("Dreadnought", Heavy, 3200.0, 210.0, (Station, 1.6), [2200.0, 0.0, 1500.0], 70.0, 6, None, 40, 900.0, true, 0.7, Trait::None, "Flagship, carries 40"),
    ship("Seeder", Light, 240.0, 0.0, (Light, 1.0), [380.0, 220.0, 220.0], 22.0, 2, None, 0, 0.0, false, 0.8, Trait::None, "Founds a colony"),
    ship("Stormwing", Light, 150.0, 40.0, (Station, 2.4), [190.0, 0.0, 170.0], 12.0, 1, Some(7), 0, 60.0, true, 1.3, Trait::None, "Fast heavy bomber"),
    ship("Phantom", Light, 210.0, 36.0, (Heavy, 2.2), [210.0, 0.0, 200.0], 13.0, 1, Some(8), 0, 80.0, false, 1.4, Trait::Stealth(10.0), "Unseen at first"),
];

impl U {
    pub fn def(self) -> &'static UnitDef {
        &UNIT_DEFS[self as usize]
    }
}

/// A rough measure of how much fight a unit has, for comparing forces.
pub fn unit_power(u: U) -> f64 {
    let d = u.def();
    (d.hp * (d.dmg + 1.0)).sqrt()
}

pub fn force_power(f: &Force) -> f64 {
    UNITS.iter().map(|&u| f[u as usize] as f64 * unit_power(u)).sum()
}

/// The fight a force has in orbit (`ground` false) or on the surface.
pub fn side_power(f: &Force, ground: bool) -> f64 {
    UNITS.iter().filter(|u| u.def().ground == ground).map(|&u| f[u as usize] as f64 * unit_power(u)).sum()
}

pub fn force_count(f: &Force, ground: bool) -> u32 {
    UNITS.iter().filter(|u| u.def().ground == ground).map(|&u| f[u as usize]).sum()
}

pub fn force_empty(f: &Force) -> bool {
    f.iter().all(|&n| n == 0)
}

/// Troops the ships of a force can carry.
pub fn capacity(f: &Force) -> u32 {
    UNITS.iter().map(|&u| f[u as usize] * u.def().carry).sum()
}

/// Goods the ships of a force can hold.
pub fn hold(f: &Force) -> f64 {
    UNITS.iter().filter(|u| !u.def().ground).map(|&u| f[u as usize] as f64 * u.def().cargo).sum()
}

// --------------------------------------------------------------------------------- towers

/// One emplacement per level of a defensive building. Each kind fights its own way
/// (`battle.rs`).
pub struct DefenseDef {
    pub b: B,
    pub hp: f64,
    pub dmg: f64,
    pub bonus: (Class, f64),
}

pub const N_D: usize = 7;
pub const TURRET: usize = 0;
pub const BATTERY: usize = 1;
pub const BASTION: usize = 2;
pub const ARC: usize = 3;
pub const RAIL: usize = 4;
pub const FROST: usize = 5;
pub const REPAIR: usize = 6;

pub const TOWERS: [DefenseDef; N_D] = [
    DefenseDef { b: B::Turret, hp: 190.0, dmg: 17.0, bonus: (Infantry, 1.6) },
    DefenseDef { b: B::Battery, hp: 240.0, dmg: 24.0, bonus: (Light, 1.5) },
    DefenseDef { b: B::Bastion, hp: 950.0, dmg: 46.0, bonus: (Heavy, 1.4) },
    DefenseDef { b: B::Arc, hp: 160.0, dmg: 12.0, bonus: (Infantry, 1.3) },
    DefenseDef { b: B::Rail, hp: 220.0, dmg: 30.0, bonus: (Armor, 2.5) },
    DefenseDef { b: B::Frost, hp: 200.0, dmg: 0.0, bonus: (Infantry, 1.0) },
    DefenseDef { b: B::Repair, hp: 180.0, dmg: 0.0, bonus: (Infantry, 1.0) },
];
/// How much weaker attacking troops hit for each level of Frost Tower, and its limit.
pub const FROST_PER_LEVEL: f64 = 0.1;
pub const FROST_MOST: f64 = 0.6;
/// Health a Repair Bay mends each second, for each level.
pub const REPAIR_PER_LEVEL: f64 = 9.0;
pub const SHIELD_PER_LEVEL: f64 = 750.0;

/// How much fight one level of tower `d` adds to a colony.
pub fn tower_power(d: usize) -> f64 {
    let t = &TOWERS[d];
    (t.hp * (t.dmg + 8.0)).sqrt()
}

// -------------------------------------------------------------------------------- factions

pub const PLAYER: u8 = 0;
pub const DRIFTERS: u8 = 4;
pub const TRADERS: u8 = 5;

pub struct Faction {
    pub name: &'static str,
    /// sRGB.
    pub colour: [f32; 3],
    /// Out to raid you from the start. The others trade until you attack them.
    pub hostile: bool,
    /// What it fields, by share of its strength.
    pub troops: [(U, f64); 3],
    pub ships: [(U, f64); 3],
}

pub const FACTIONS: [Faction; 6] = [
    Faction { name: "You", colour: [0.33, 0.68, 1.0], hostile: false, troops: [(U::Trooper, 1.0), (U::Lancer, 0.0), (U::Walker, 0.0)], ships: [(U::Dart, 1.0), (U::Hauler, 0.0), (U::Corvette, 0.0)] },
    Faction { name: "Vorn Hegemony", colour: [0.94, 0.3, 0.27], hostile: true, troops: [(U::Walker, 0.5), (U::Trooper, 0.3), (U::Breaker, 0.2)], ships: [(U::Cruiser, 0.5), (U::Corvette, 0.3), (U::Dart, 0.2)] },
    Faction { name: "Aurel Combine", colour: [0.96, 0.74, 0.3], hostile: false, troops: [(U::Lancer, 0.45), (U::Trooper, 0.35), (U::Walker, 0.2)], ships: [(U::Corvette, 0.45), (U::Bomber, 0.3), (U::Dart, 0.25)] },
    Faction { name: "Nyx Syndicate", colour: [0.68, 0.48, 0.96], hostile: true, troops: [(U::Trooper, 0.5), (U::Mortar, 0.3), (U::Walker, 0.2)], ships: [(U::Dart, 0.55), (U::Bomber, 0.25), (U::Cruiser, 0.2)] },
    Faction { name: "Drifters", colour: [0.72, 0.68, 0.6], hostile: true, troops: [(U::Trooper, 0.85), (U::Lancer, 0.15), (U::Walker, 0.0)], ships: [(U::Dart, 0.8), (U::Corvette, 0.2), (U::Cruiser, 0.0)] },
    Faction { name: "Free Ports", colour: [0.42, 0.82, 0.6], hostile: false, troops: [(U::Trooper, 0.7), (U::Lancer, 0.3), (U::Walker, 0.0)], ships: [(U::Dart, 0.6), (U::Corvette, 0.4), (U::Cruiser, 0.0)] },
];
