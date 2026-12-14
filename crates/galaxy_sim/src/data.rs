//! Every table in the game: resources, buildings, units, what each kind of planet offers, and
//! the rival factions. Balance lives here and nowhere else.

use serde::{Deserialize, Serialize};

// ------------------------------------------------------------------------------ resources

pub const RES: usize = 4;
pub type Amounts = [f64; RES];
pub const ORE: usize = 0;
pub const BIO: usize = 1;
pub const GAS: usize = 2;
pub const POWER: usize = 3;
pub const RES_NAMES: [&str; RES] = ["Ore", "Biomass", "Helium-3", "Energy"];

pub fn affordable(bank: &Amounts, cost: &Amounts) -> bool {
    (0..RES).all(|i| bank[i] + 1e-6 >= cost[i])
}

pub fn scaled(a: &Amounts, k: f64) -> Amounts {
    [a[0] * k, a[1] * k, a[2] * k, a[3] * k]
}

// -------------------------------------------------------------------------------- planets

/// Planet kinds, in `galaxy_core::system::PlanetKind` order.
pub const KINDS: usize = 9;
pub const TERRAN: u8 = 0;
pub const GAS_GIANT: u8 = 7;
pub const ICE_GIANT: u8 = 8;
pub const KIND_NAMES: [&str; KINDS] = ["Terran", "Ocean", "Desert", "Frozen", "Lava", "Toxic", "Barren", "Gas giant", "Ice giant"];

/// How well each kind of world yields ore, biomass, helium-3 and energy.
pub const YIELDS: [Amounts; KINDS] = [
    [1.0, 1.5, 0.5, 1.0],
    [0.5, 1.9, 0.8, 1.0],
    [1.2, 0.3, 0.6, 1.9],
    [0.9, 0.5, 1.3, 0.7],
    [2.1, 0.0, 0.6, 1.5],
    [0.8, 1.2, 1.6, 0.8],
    [1.6, 0.0, 0.8, 1.2],
    [0.0, 0.0, 2.6, 1.2],
    [0.0, 0.0, 2.1, 0.8],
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
    Special { name: "Academy", unit: U::Ranger, boost: [1.0; 4], storage: 0.0, train: 1.4, yard: 1.0, drive: 1.0, perk: "Troops train 40% faster" },
    Special { name: "Tidal Works", unit: U::Leviathan, boost: [1.0, 1.6, 1.0, 1.0], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+60% biomass" },
    Special { name: "Sun Spire", unit: U::Strider, boost: [1.0, 1.0, 1.0, 1.8], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+80% energy" },
    Special { name: "Cryo Vault", unit: U::FrostGuard, boost: [1.0; 4], storage: 4000.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+4000 storage" },
    Special { name: "Deep Forge", unit: U::Titan, boost: [1.6, 1.0, 1.0, 1.0], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+60% ore" },
    Special { name: "Brood Vat", unit: U::Reaver, boost: [1.0, 1.4, 1.3, 1.0], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+40% biomass, +30% helium" },
    Special { name: "Mass Driver", unit: U::Sentinel, boost: [1.0; 4], storage: 0.0, train: 1.0, yard: 1.4, drive: 1.0, perk: "Ships build 40% faster" },
    Special { name: "Sky Harbor", unit: U::Stormwing, boost: [1.0, 1.0, 1.7, 1.0], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.0, perk: "+70% helium" },
    Special { name: "Phase Lab", unit: U::Phantom, boost: [1.0; 4], storage: 0.0, train: 1.0, yard: 1.0, drive: 1.5, perk: "Fleets fly 50% faster" },
];

// ------------------------------------------------------------------------------ buildings

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum B {
    Command,
    Mine,
    Biodome,
    Skimmer,
    Reactor,
    Depot,
    Barracks,
    Shipyard,
    Turret,
    Battery,
    Shield,
    Bastion,
    Special,
}

pub const N_B: usize = 13;
pub const BUILDINGS: [B; N_B] = [
    B::Command, B::Mine, B::Biodome, B::Skimmer, B::Reactor, B::Depot, B::Barracks, B::Shipyard, B::Turret, B::Battery, B::Shield, B::Bastion, B::Special,
];
pub const MAX_LEVEL: u8 = 8;
pub const MAX_COMMAND: u8 = 6;

pub struct BuildingDef {
    pub name: &'static str,
    pub cost: Amounts,
    pub secs: f64,
    /// The Command level a colony needs before it can raise this.
    pub command: u8,
    pub what: &'static str,
}

pub const BUILDING_DEFS: [BuildingDef; N_B] = [
    BuildingDef { name: "Command", cost: [260.0, 120.0, 40.0, 120.0], secs: 22.0, command: 0, what: "Raises every level cap" },
    BuildingDef { name: "Mine", cost: [60.0, 0.0, 0.0, 20.0], secs: 6.0, command: 1, what: "Ore" },
    BuildingDef { name: "Biodome", cost: [50.0, 20.0, 0.0, 20.0], secs: 6.0, command: 1, what: "Biomass" },
    BuildingDef { name: "Skimmer", cost: [90.0, 0.0, 0.0, 50.0], secs: 9.0, command: 1, what: "Helium-3" },
    BuildingDef { name: "Reactor", cost: [70.0, 0.0, 10.0, 0.0], secs: 7.0, command: 1, what: "Energy" },
    BuildingDef { name: "Depot", cost: [120.0, 0.0, 0.0, 30.0], secs: 9.0, command: 1, what: "Storage" },
    BuildingDef { name: "Barracks", cost: [110.0, 60.0, 0.0, 30.0], secs: 10.0, command: 1, what: "Trains troops" },
    BuildingDef { name: "Shipyard", cost: [220.0, 0.0, 50.0, 90.0], secs: 16.0, command: 1, what: "Builds ships" },
    BuildingDef { name: "Turret", cost: [130.0, 0.0, 0.0, 60.0], secs: 9.0, command: 1, what: "Guns down troops" },
    BuildingDef { name: "Battery", cost: [190.0, 0.0, 40.0, 90.0], secs: 13.0, command: 2, what: "Fires on ships" },
    BuildingDef { name: "Shield", cost: [240.0, 0.0, 90.0, 200.0], secs: 18.0, command: 3, what: "Soaks damage first" },
    BuildingDef { name: "Bastion", cost: [520.0, 0.0, 160.0, 240.0], secs: 26.0, command: 3, what: "Orbital gun platform" },
    BuildingDef { name: "Special", cost: [420.0, 160.0, 120.0, 220.0], secs: 30.0, command: 2, what: "" },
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
            B::Biodome => Some(BIO),
            B::Skimmer => Some(GAS),
            B::Reactor => Some(POWER),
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
    [1.0 * k, 0.7 * k, 0.25 * k, 0.7 * k]
}

pub const BASE_STORAGE: f64 = 1200.0;
pub const DEPOT_STORAGE: f64 = 1600.0;
pub const START_BANK: Amounts = [320.0, 200.0, 60.0, 160.0];

// ---------------------------------------------------------------------------------- units

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum U {
    Trooper,
    Lancer,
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
    Cruiser,
    Dreadnought,
    Seeder,
    Stormwing,
    Phantom,
}

pub const N_U: usize = 20;
pub const UNITS: [U; N_U] = [
    U::Trooper, U::Lancer, U::Walker, U::Breaker, U::Ranger, U::Leviathan, U::Strider, U::FrostGuard, U::Titan, U::Reaver, U::Sentinel,
    U::Dart, U::Hauler, U::Corvette, U::Bomber, U::Cruiser, U::Dreadnought, U::Seeder, U::Stormwing, U::Phantom,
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
    /// Barracks level (troops) or Shipyard level (ships) needed.
    pub tier: u8,
    /// The kind of world whose special building unlocks it.
    pub world: Option<u8>,
    /// Troops a ship carries, and loot it hauls.
    pub carry: u32,
    pub cargo: f64,
    /// Ships that can fire on ground defenses from orbit.
    pub bombard: bool,
    pub speed: f64,
    pub what: &'static str,
}

const fn troop(name: &'static str, class: Class, hp: f64, dmg: f64, bonus: (Class, f64), cost: Amounts, secs: f64, tier: u8, world: Option<u8>, what: &'static str) -> UnitDef {
    UnitDef { name, ground: true, class, hp, dmg, bonus, cost, secs, tier, world, carry: 0, cargo: 6.0, bombard: false, speed: 1.0, what }
}

#[allow(clippy::too_many_arguments)]
const fn ship(name: &'static str, class: Class, hp: f64, dmg: f64, bonus: (Class, f64), cost: Amounts, secs: f64, tier: u8, world: Option<u8>, carry: u32, cargo: f64, bombard: bool, speed: f64, what: &'static str) -> UnitDef {
    UnitDef { name, ground: false, class, hp, dmg, bonus, cost, secs, tier, world, carry, cargo, bombard, speed, what }
}

use Class::*;

pub const UNIT_DEFS: [UnitDef; N_U] = [
    troop("Trooper", Infantry, 34.0, 6.0, (Infantry, 1.0), [12.0, 22.0, 0.0, 0.0], 2.5, 1, None, "Cheap line infantry"),
    troop("Lancer", Infantry, 38.0, 9.0, (Armor, 2.6), [30.0, 30.0, 6.0, 0.0], 4.5, 2, None, "Cracks armor"),
    troop("Walker", Armor, 190.0, 18.0, (Infantry, 1.7), [130.0, 30.0, 0.0, 40.0], 9.0, 3, None, "Mows down infantry"),
    troop("Breaker", Armor, 150.0, 30.0, (Structure, 3.2), [210.0, 0.0, 60.0, 90.0], 14.0, 5, None, "Levels defenses"),
    troop("Ranger", Infantry, 70.0, 15.0, (Infantry, 1.4), [20.0, 40.0, 4.0, 0.0], 3.5, 1, Some(0), "Elite infantry"),
    troop("Leviathan", Armor, 560.0, 44.0, (Armor, 1.5), [320.0, 260.0, 40.0, 80.0], 20.0, 2, Some(1), "Amphibious giant"),
    troop("Strider", Armor, 90.0, 17.0, (Infantry, 1.3), [70.0, 10.0, 10.0, 60.0], 5.0, 1, Some(2), "Fast, hauls triple loot"),
    troop("Frost Guard", Armor, 260.0, 11.0, (Infantry, 1.2), [90.0, 60.0, 10.0, 10.0], 7.0, 1, Some(3), "Soaks fire"),
    troop("Titan", Armor, 460.0, 62.0, (Structure, 1.8), [520.0, 0.0, 90.0, 200.0], 24.0, 2, Some(4), "Siege mech"),
    troop("Reaver", Infantry, 24.0, 9.0, (Infantry, 1.0), [0.0, 16.0, 2.0, 0.0], 1.3, 1, Some(5), "Swarm"),
    troop("Sentinel", Armor, 100.0, 21.0, (Armor, 1.4), [80.0, 0.0, 0.0, 70.0], 5.0, 1, Some(6), "Drone, needs no biomass"),
    ship("Dart", Light, 46.0, 8.0, (Light, 1.5), [40.0, 0.0, 10.0, 10.0], 4.0, 1, None, 0, 20.0, false, 1.3, "Fighter"),
    ship("Hauler", Light, 130.0, 2.0, (Light, 1.0), [70.0, 0.0, 16.0, 0.0], 6.0, 1, None, 12, 420.0, false, 1.0, "Carries 12 troops"),
    ship("Corvette", Light, 170.0, 20.0, (Light, 1.8), [140.0, 0.0, 40.0, 40.0], 10.0, 2, None, 0, 60.0, false, 1.1, "Fighter killer"),
    ship("Bomber", Light, 100.0, 26.0, (Station, 2.8), [150.0, 0.0, 60.0, 50.0], 11.0, 3, None, 0, 40.0, true, 0.9, "Hits defenses from orbit"),
    ship("Cruiser", Heavy, 700.0, 58.0, (Heavy, 1.4), [480.0, 0.0, 150.0, 180.0], 24.0, 4, None, 6, 200.0, false, 0.9, "Ship of the line"),
    ship("Dreadnought", Heavy, 3200.0, 210.0, (Station, 1.6), [2200.0, 0.0, 700.0, 900.0], 70.0, 6, None, 40, 900.0, true, 0.7, "Flagship, carries 40"),
    ship("Seeder", Light, 240.0, 0.0, (Light, 1.0), [380.0, 220.0, 80.0, 160.0], 22.0, 2, None, 0, 0.0, false, 0.8, "Founds a colony"),
    ship("Stormwing", Light, 150.0, 40.0, (Station, 2.4), [190.0, 0.0, 120.0, 60.0], 12.0, 1, Some(7), 0, 60.0, true, 1.3, "Fast heavy bomber"),
    ship("Phantom", Light, 210.0, 36.0, (Heavy, 2.2), [210.0, 0.0, 110.0, 110.0], 13.0, 1, Some(8), 0, 80.0, false, 1.4, "Capital-ship hunter"),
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

// -------------------------------------------------------------------------------- defenses

/// One emplacement per level of a defensive building.
pub struct DefenseDef {
    pub hp: f64,
    pub dmg: f64,
    pub bonus: (Class, f64),
}

pub const TURRET: DefenseDef = DefenseDef { hp: 190.0, dmg: 17.0, bonus: (Infantry, 1.6) };
pub const BATTERY: DefenseDef = DefenseDef { hp: 240.0, dmg: 24.0, bonus: (Light, 1.5) };
pub const BASTION: DefenseDef = DefenseDef { hp: 950.0, dmg: 46.0, bonus: (Heavy, 1.4) };
pub const SHIELD_PER_LEVEL: f64 = 750.0;

// -------------------------------------------------------------------------------- factions

pub const PLAYER: u8 = 0;
pub const DRIFTERS: u8 = 4;

pub struct Faction {
    pub name: &'static str,
    /// sRGB.
    pub colour: [f32; 3],
    /// What it fields, by share of its strength.
    pub troops: [(U, f64); 3],
    pub ships: [(U, f64); 3],
}

pub const FACTIONS: [Faction; 5] = [
    Faction { name: "You", colour: [0.25, 0.92, 0.78], troops: [(U::Trooper, 1.0), (U::Lancer, 0.0), (U::Walker, 0.0)], ships: [(U::Dart, 1.0), (U::Hauler, 0.0), (U::Corvette, 0.0)] },
    Faction { name: "Vorn Hegemony", colour: [1.0, 0.32, 0.36], troops: [(U::Walker, 0.5), (U::Trooper, 0.3), (U::Breaker, 0.2)], ships: [(U::Cruiser, 0.5), (U::Corvette, 0.3), (U::Dart, 0.2)] },
    Faction { name: "Aurel Combine", colour: [1.0, 0.72, 0.22], troops: [(U::Lancer, 0.45), (U::Trooper, 0.35), (U::Walker, 0.2)], ships: [(U::Corvette, 0.45), (U::Bomber, 0.3), (U::Dart, 0.25)] },
    Faction { name: "Nyx Syndicate", colour: [0.72, 0.45, 1.0], troops: [(U::Trooper, 0.6), (U::Lancer, 0.25), (U::Walker, 0.15)], ships: [(U::Dart, 0.55), (U::Bomber, 0.25), (U::Cruiser, 0.2)] },
    Faction { name: "Drifters", colour: [0.74, 0.70, 0.62], troops: [(U::Trooper, 0.85), (U::Lancer, 0.15), (U::Walker, 0.0)], ships: [(U::Dart, 0.8), (U::Corvette, 0.2), (U::Cruiser, 0.0)] },
];
