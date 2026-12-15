//! A game in progress: the bank, every colony in the cluster (yours and your rivals'), fleets
//! in flight and battles being fought, and the orders a player gives. `tick` moves it all on.

use crate::battle;
use crate::data::*;
use crate::map::{held_planets, Map, Pid};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Work {
    pub b: B,
    pub left: f64,
    pub total: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Colony {
    pub id: Pid,
    pub owner: u8,
    pub kind: u8,
    pub levels: [u8; N_B],
    /// The one thing being raised or upgraded.
    pub work: Option<Work>,
    /// Seconds each building stays knocked out.
    pub offline: [f32; N_B],
    /// Units stationed here.
    pub force: Force,
    /// Troops and ships waiting to be made, and seconds done on the first of each.
    pub queue: [Vec<U>; 2],
    pub progress: [f64; 2],
    /// A rival's stores, there for the taking.
    pub stock: Amounts,
    /// What a rival's garrison and stores grow back to.
    pub design: Force,
    pub design_stock: Amounts,
    pub shield: f64,
    pub capital: bool,
    /// Seconds since a rival's garrison last grew.
    pub regroup: f64,
    /// Where on the world its Command stands: a direction in the planet's own frame.
    pub site: [f32; 3],
    /// Where each building stands, likewise. All zero until it is placed.
    pub spots: [[f32; 3]; N_B],
}

impl Colony {
    fn new(id: Pid, owner: u8, kind: u8, site: [f32; 3]) -> Colony {
        let mut levels = [0; N_B];
        levels[B::Command as usize] = 1;
        let mut spots = [[0.0; 3]; N_B];
        spots[B::Command as usize] = site;
        Colony {
            id,
            owner,
            kind,
            levels,
            work: None,
            offline: [0.0; N_B],
            force: NO_FORCE,
            queue: [Vec::new(), Vec::new()],
            progress: [0.0; 2],
            stock: [0.0; RES],
            design: NO_FORCE,
            design_stock: [0.0; RES],
            shield: 0.0,
            capital: false,
            regroup: 0.0,
            site,
            spots,
        }
    }

    /// Whether `b` stands here, built or being built.
    pub fn placed(&self, b: B) -> bool {
        self.level(b) > 0 || self.work.as_ref().is_some_and(|w| w.b == b)
    }

    pub fn level(&self, b: B) -> u8 {
        self.levels[b as usize]
    }

    /// Its level if it is standing and working.
    pub fn working(&self, b: B) -> u8 {
        if self.offline[b as usize] > 0.0 { 0 } else { self.levels[b as usize] }
    }

    /// The highest level `b` may reach here now.
    pub fn cap(&self, b: B) -> u8 {
        if b == B::Command { MAX_COMMAND } else { b.max_level().min(self.level(B::Command) + 2) }
    }

    pub fn special(&self) -> &'static Special {
        &SPECIALS[self.kind as usize]
    }

    /// How far its special building multiplies something that is `full` at level one.
    fn boost(&self, full: f64) -> f64 {
        match self.working(B::Special) {
            0 => 1.0,
            l => 1.0 + (full - 1.0) * (0.75 + 0.25 * l as f64),
        }
    }

    /// What it makes each second.
    pub fn income(&self) -> Amounts {
        let mut out = command_trickle(self.level(B::Command));
        let yields = &YIELDS[self.kind as usize];
        let sp = self.special();
        for b in [B::Mine, B::Farm, B::Reactor] {
            let r = b.output().unwrap();
            out[r] += output_rate(self.working(b)) * yields[r];
        }
        for r in 0..RES {
            out[r] *= self.boost(sp.boost[r]);
        }
        out
    }

    pub fn storage(&self) -> f64 {
        self.level(B::Depot) as f64 * DEPOT_STORAGE + self.special().storage * self.level(B::Special).min(1) as f64
    }

    pub fn shield_max(&self) -> f64 {
        self.working(B::Shield) as f64 * SHIELD_PER_LEVEL
    }

    /// The fight in its towers, each counted `share(tower)` of its worth.
    fn towers(&self, share: impl Fn(usize) -> f64) -> f64 {
        (0..N_D).map(|d| self.working(TOWERS[d].b) as f64 * tower_power(d) * share(d)).sum()
    }

    /// How hard it is to take: its garrison and its towers.
    pub fn defense_power(&self) -> f64 {
        force_power(&self.force) + self.towers(|_| 1.0) + self.shield / 12.0
    }

    /// What an attacker must beat in orbit, and then on the ground.
    pub fn orbit_power(&self) -> f64 {
        side_power(&self.force, false)
            + self.towers(|d| match d {
                BASTION => 1.0,
                BATTERY | RAIL => 0.5,
                _ => 0.0,
            })
    }

    pub fn ground_power(&self) -> f64 {
        side_power(&self.force, true)
            + self.towers(|d| match d {
                BASTION => 0.0,
                BATTERY => 0.5,
                _ => 1.0,
            })
            + self.shield / 12.0
    }

    /// Whether `b` is on offer here yet: hidden until Command reaches its level.
    pub fn offers(&self, b: B) -> bool {
        b.fits(self.kind) && self.level(B::Command) >= b.def().command
    }

    /// Whether `u` is on offer here yet: its maker is high enough and, for a world's own
    /// unit, the special building stands.
    pub fn fields(&self, u: U) -> bool {
        let d = u.def();
        self.level(if d.ground { B::Barracks } else { B::Shipyard }) >= d.tier && d.world.is_none_or(|k| k == self.kind && self.level(B::Special) > 0)
    }

    /// Whether a unit can be made here, and why not.
    pub fn can_make(&self, u: U) -> Result<(), &'static str> {
        let d = u.def();
        let maker = if d.ground { B::Barracks } else { B::Shipyard };
        if self.level(maker) == 0 {
            return Err(if d.ground { "Needs a Barracks" } else { "Needs a Shipyard" });
        }
        if let Some(world) = d.world {
            if world != self.kind {
                return Err("Another kind of world makes these");
            }
            if self.level(B::Special) == 0 {
                return Err("Needs this world's special building");
            }
        }
        if self.level(maker) < d.tier {
            return Err(if d.ground { "Barracks level too low" } else { "Shipyard level too low" });
        }
        if self.offline[maker as usize] > 0.0 {
            return Err("Under repair");
        }
        Ok(())
    }

    /// Seconds of work a second gives the troop or ship queue.
    fn make_rate(&self, ships: bool) -> f64 {
        let (maker, perk) = if ships { (B::Shipyard, self.special().yard) } else { (B::Barracks, self.special().train) };
        match self.working(maker) {
            0 => 0.0,
            l => (0.7 + 0.3 * l as f64) * self.boost(perk),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission {
    /// Fight, take what the ships can carry, come home.
    Raid,
    /// Fight and keep the world.
    Invade,
    /// Found a colony on an empty world (needs a Seeder).
    Colonize,
    /// Move units to a world you hold.
    Reinforce,
    /// Fetch goods from a friendly port, again and again until called back.
    Trade,
    /// Going home.
    Return,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Fleet {
    pub id: u32,
    pub owner: u8,
    pub force: Force,
    pub from: Pid,
    pub to: Pid,
    /// Where it goes back to.
    pub home: Pid,
    pub mission: Mission,
    pub left: f64,
    pub total: f64,
    pub cargo: Amounts,
    pub fighting: bool,
    /// A trade route: home and out again.
    pub route: bool,
}

impl Fleet {
    /// How far along its flight it is, 0 to 1.
    pub fn progress(&self) -> f64 {
        if self.total <= 0.0 { 1.0 } else { (1.0 - self.left / self.total).clamp(0.0, 1.0) }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Space,
    Ground,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Battle {
    pub at: Pid,
    pub fleet: u32,
    pub attacker: u8,
    pub defender: u8,
    pub phase: Phase,
    pub t: f64,
    /// Health left in each stack of units, both sides.
    pub atk_hp: [f64; N_U],
    pub def_hp: [f64; N_U],
    /// Health left in each kind of tower (`data::TOWERS`).
    pub structs: [f64; N_D],
    pub structs_start: [f64; N_D],
    pub shield: f64,
    pub shield_start: f64,
    pub atk_start: Force,
    pub def_start: Force,
    /// The attacker has been told to break off.
    pub retreat: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// The attacker took the world.
    Conquered,
    /// The attacker won and carried off loot.
    Raided,
    /// The attacker won in orbit but had nobody to land.
    Struck,
    /// The attacker's troops died; its ships left.
    Repelled,
    /// Nothing of the attacker is left.
    Destroyed,
    /// The attacker broke off.
    Withdrew,
}

/// Something fallen from the sky onto a world of yours, there for a click.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Salvage {
    pub at: Pid,
    /// Where it lies: a direction in the planet's own frame.
    pub spot: [f32; 3],
    pub left: f64,
}

/// What a piece of salvage turns out to hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prize {
    Goods(Amounts),
    /// Everything you make is doubled for a while.
    Surge,
    /// Whatever that colony was building is finished.
    Rush(B),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Built { at: Pid, b: B, level: u8 },
    Trained { at: Pid, u: U },
    Launched { fleet: u32 },
    Arrived { at: Pid, owner: u8 },
    BattleBegan { at: Pid, attacker: u8 },
    Landing { at: Pid },
    /// Something died: one of the attacker's or the defender's.
    Fell { at: Pid, attacker: bool, unit: Option<U>, structure: Option<B> },
    BattleEnded { at: Pid, attacker: u8, defender: u8, outcome: Outcome, loot: Amounts },
    /// Resources banked from a raid, a conquest, salvage or a goal.
    Gained { amounts: Amounts, at: Option<Pid> },
    /// Resources carried off by raiders.
    Lost { amounts: Amounts, at: Pid },
    /// A new building was set down at its place.
    Placed { at: Pid, b: B },
    Founded { at: Pid },
    Captured { at: Pid, from: u8 },
    RaidIncoming { fleet: u32, at: Pid, from: u8 },
    /// A faction you attacked will trade no more, and raids you now.
    Angered { who: u8 },
    Goal { index: usize },
    SalvageFell { at: Pid },
    Salvaged { at: Pid, prize: Prize },
    Victory,
}

pub struct GoalDef {
    pub text: &'static str,
    pub need: u32,
    pub reward: Amounts,
}

pub const GOALS: [GoalDef; 15] = [
    GoalDef { text: "Build a Mine", need: 1, reward: [80.0, 60.0, 40.0] },
    GoalDef { text: "Build a Farm", need: 1, reward: [120.0, 40.0, 40.0] },
    GoalDef { text: "Build a Reactor", need: 1, reward: [100.0, 60.0, 0.0] },
    GoalDef { text: "Build a Barracks", need: 1, reward: [60.0, 160.0, 0.0] },
    GoalDef { text: "Train 6 Troopers", need: 6, reward: [300.0, 120.0, 160.0] },
    GoalDef { text: "Upgrade Command", need: 2, reward: [260.0, 0.0, 140.0] },
    GoalDef { text: "Build a Shipyard", need: 1, reward: [200.0, 60.0, 80.0] },
    GoalDef { text: "Build a Hauler and 2 Darts", need: 3, reward: [100.0, 120.0, 40.0] },
    GoalDef { text: "Raid a Drifter camp", need: 1, reward: [300.0, 200.0, 200.0] },
    GoalDef { text: "Build a Market", need: 1, reward: [150.0, 0.0, 120.0] },
    GoalDef { text: "Trade with a friendly port", need: 1, reward: [200.0, 200.0, 200.0] },
    GoalDef { text: "Take a second world", need: 2, reward: [500.0, 300.0, 300.0] },
    GoalDef { text: "Hold 4 worlds", need: 4, reward: [900.0, 600.0, 600.0] },
    GoalDef { text: "Take a capital", need: 1, reward: [2500.0, 1500.0, 1500.0] },
    GoalDef { text: "Take every hostile capital", need: 1, reward: [0.0; RES] },
];

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Stats {
    pub raids: u32,
    pub captures: u32,
    pub capitals: u32,
    pub held: u32,
    pub lost: u32,
    pub trades: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Game {
    pub seed: u64,
    /// Seconds played.
    pub t: f64,
    pub bank: Amounts,
    pub colonies: Vec<Colony>,
    pub fleets: Vec<Fleet>,
    pub battles: Vec<Battle>,
    pub next_id: u32,
    pub goal: usize,
    pub raid_at: f64,
    pub stats: Stats,
    pub won: bool,
    pub rng: u64,
    /// Which factions are out to get you (`data::FACTIONS` order).
    pub hostile: Vec<bool>,
    /// The first steps are still being pointed out.
    pub tutorial: bool,
    /// What the colonies made while the game was closed, waiting to be collected, and the
    /// seconds away that it took.
    #[serde(default)]
    pub haul: Amounts,
    #[serde(default)]
    pub away: f64,
    #[serde(default)]
    pub salvage: Option<Salvage>,
    /// Seconds until the next salvage falls.
    #[serde(default)]
    pub salvage_in: f64,
    /// Seconds of doubled output left.
    #[serde(default)]
    pub surge: f64,
    /// Stars carried from the clusters before this one.
    #[serde(default)]
    pub stars: u32,
    #[serde(skip)]
    pub map: Map,
    #[serde(skip)]
    pub events: Vec<Event>,
}

/// Which units a rival of strength `tier` fields.
fn fielded(u: U, tier: u8) -> bool {
    let need = match u {
        U::Trooper | U::Dart => 1,
        U::Lancer => 2,
        U::Corvette | U::Walker => 3,
        U::Bomber | U::Mortar => 4,
        U::Cruiser => 5,
        U::Breaker => 6,
        _ => 9,
    };
    tier >= need
}

/// A rival's force worth about `budget` of power: its troops, its ships and haulers enough to
/// carry the troops.
pub fn compose(owner: u8, budget: f64, tier: u8, with_haulers: bool) -> Force {
    let f = &FACTIONS[owner as usize];
    let mut out = NO_FORCE;
    for (list, part, basic) in [(&f.troops, 0.55, U::Trooper), (&f.ships, 0.45, U::Dart)] {
        for &(u, share) in list.iter() {
            let u = if fielded(u, tier) { u } else { basic };
            out[u as usize] += (budget * part * share / unit_power(u)).round() as u32;
        }
    }
    if with_haulers {
        out[U::Hauler as usize] = force_count(&out, true).div_ceil(U::Hauler.def().carry);
    }
    out
}

impl Game {
    pub fn new(seed: u64) -> Game {
        Game::among(seed, 0)
    }

    /// A new game in a new cluster, with `stars` carried into it: you make more, and your
    /// rivals are stronger.
    pub fn among(seed: u64, stars: u32) -> Game {
        let map = Map::build(seed);
        let hostile = FACTIONS.iter().map(|f| f.hostile).collect();
        let mut g = Game { seed, bank: START_BANK, raid_at: 420.0, rng: seed | 1, next_id: 1, hostile, tutorial: stars == 0, salvage_in: 100.0, stars, ..Default::default() };
        let site = |p: Pid| map.planet(p).map_or([0.0, 1.0, 0.0], |i| i.site);
        let mut home = Colony::new(map.home, PLAYER, map.kind(map.home), site(map.home));
        home.capital = true;
        g.colonies.push(home);
        for (i, sys) in map.systems.iter().enumerate() {
            let Some(owner) = sys.owner else { continue };
            for (n, planet) in held_planets(sys, i, seed).into_iter().enumerate() {
                // A capital's own world is its fortress; its other worlds are a step weaker.
                let tier = if n == 0 { sys.tier } else { sys.tier.saturating_sub(2).max(1) };
                let pid = Pid::new(i, planet);
                g.colonies.push(rival(pid, owner, sys.planets[planet].kind, site(pid), tier, sys.capital && n == 0, 1.0 + STAR_THREAT * stars as f64));
            }
        }
        g.map = map;
        g.find_places();
        g
    }

    /// A saved game, with its cluster charted again from the seed.
    pub fn restore(mut self) -> Game {
        self.map = Map::build(self.seed);
        self
    }

    pub fn colony(&self, at: Pid) -> Option<&Colony> {
        self.colonies.iter().find(|c| c.id == at)
    }

    fn colony_mut(&mut self, at: Pid) -> Option<&mut Colony> {
        self.colonies.iter_mut().find(|c| c.id == at)
    }

    pub fn mine(&self) -> impl Iterator<Item = &Colony> {
        self.colonies.iter().filter(|c| c.owner == PLAYER)
    }

    pub fn fleet(&self, id: u32) -> Option<&Fleet> {
        self.fleets.iter().find(|f| f.id == id)
    }

    /// Whether `owner` is out to get you. The rest will trade.
    pub fn hostile(&self, owner: u8) -> bool {
        self.hostile.get(owner as usize).copied().unwrap_or(true)
    }

    pub fn battle_at(&self, at: Pid) -> Option<&Battle> {
        self.battles.iter().find(|b| b.at == at)
    }

    /// What your colonies make each second, stars and a surge counted.
    pub fn income(&self) -> Amounts {
        scaled(&self.steady(), if self.surge > 0.0 { 2.0 } else { 1.0 })
    }

    /// The same without a surge.
    fn steady(&self) -> Amounts {
        let mut out = [0.0; RES];
        for c in self.mine() {
            let i = c.income();
            for r in 0..RES {
                out[r] += i[r] * (1.0 + STAR_BOOST * self.stars as f64);
            }
        }
        out
    }

    /// The stars this cluster has earned you so far: two for a capital taken, one for every
    /// three worlds held beyond the first.
    pub fn stars_won(&self) -> u32 {
        self.stats.capitals * 2 + (self.mine().count() as u32).saturating_sub(1) / 3
    }

    /// Leaves this cluster for a new one, with every star carried and won.
    pub fn ascend(&self, seed: u64) -> Game {
        Game::among(seed, self.stars + self.stars_won())
    }

    pub fn storage(&self) -> f64 {
        BASE_STORAGE + self.mine().map(Colony::storage).sum::<f64>()
    }

    fn roll(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }

    fn pay(&mut self, cost: &Amounts) {
        for r in 0..RES {
            self.bank[r] = (self.bank[r] - cost[r]).max(0.0);
        }
    }

    fn gain(&mut self, amounts: Amounts, at: Option<Pid>) {
        if amounts.iter().all(|a| *a < 0.5) {
            return;
        }
        for r in 0..RES {
            self.bank[r] += amounts[r];
        }
        self.events.push(Event::Gained { amounts, at });
    }

    // ---------------------------------------------------------------------------- orders

    /// What raising or upgrading `b` at `at` would cost and take, or why it cannot be done.
    pub fn can_build(&self, at: Pid, b: B) -> Result<(Amounts, f64), &'static str> {
        let c = self.colony(at).filter(|c| c.owner == PLAYER).ok_or("Not your world")?;
        if !b.fits(c.kind) {
            return Err("Nothing to extract here");
        }
        let next = c.level(b) + 1;
        if next > b.max_level() {
            return Err("Fully upgraded");
        }
        if c.level(B::Command) < b.def().command {
            return Err("Command level too low");
        }
        if next > c.cap(b) {
            return Err("Upgrade Command first");
        }
        if c.work.is_some() {
            return Err("Builders are busy");
        }
        if self.battle_at(at).is_some() {
            return Err("Under attack");
        }
        let cost = b.cost(next);
        if !affordable(&self.bank, &cost) {
            return Err("Not enough resources");
        }
        Ok((cost, b.secs(next)))
    }

    /// Whether a new building can be set down at `spot` on world `at`, and why not.
    pub fn can_place(&self, at: Pid, spot: [f32; 3]) -> Result<(), &'static str> {
        let c = self.colony(at).ok_or("Not your world")?;
        if !self.map.bears(at, spot) {
            return Err("Wrong ground");
        }
        let near = |o: &[f32; 3]| o[0] * spot[0] + o[1] * spot[1] + o[2] * spot[2] > SPACING.cos();
        if BUILDINGS.iter().any(|&o| o != B::Bastion && c.placed(o) && near(&c.spots[o as usize])) {
            return Err("Too close to another building");
        }
        Ok(())
    }

    /// A free spot near the colony's heart, for a building nobody chose a place for.
    fn free_spot(&self, at: Pid) -> [f32; 3] {
        let Some(c) = self.colony(at) else { return [0.0, 1.0, 0.0] };
        let up = glam::Vec3::from(c.site).normalize_or(glam::Vec3::Y);
        let side = up.any_orthonormal_vector();
        let other = up.cross(side);
        (1..600)
            .map(|k| {
                let (a, r) = (k as f32 * 2.399_963, SPACING * 0.8 * (k as f32).sqrt());
                (up * r.cos() + (side * a.cos() + other * a.sin()) * r.sin()).to_array()
            })
            .find(|p| self.can_place(at, *p).is_ok())
            .unwrap_or(c.site)
    }

    /// Gives a place to every building that stands without one: a rival's, or one built
    /// without choosing. The Bastion hangs over the Command.
    fn find_places(&mut self) {
        for i in 0..self.colonies.len() {
            for b in BUILDINGS {
                let c = &self.colonies[i];
                if c.placed(b) && c.spots[b as usize] == [0.0; 3] {
                    let spot = if b == B::Bastion { c.site } else { self.free_spot(c.id) };
                    self.colonies[i].spots[b as usize] = spot;
                }
            }
        }
    }

    /// Starts a building or its next level. A new building goes at `spot`, or near the
    /// Command when none is given.
    pub fn build(&mut self, at: Pid, b: B, spot: Option<[f32; 3]>) -> Result<(), &'static str> {
        let (cost, secs) = self.can_build(at, b)?;
        if self.colony(at).is_some_and(|c| c.level(b) == 0) && b != B::Bastion {
            if let Some(spot) = spot {
                self.can_place(at, spot)?;
            }
            let spot = spot.unwrap_or_else(|| self.free_spot(at));
            self.colony_mut(at).unwrap().spots[b as usize] = spot;
            self.events.push(Event::Placed { at, b });
        }
        self.pay(&cost);
        self.colony_mut(at).unwrap().work = Some(Work { b, left: secs, total: secs });
        Ok(())
    }

    pub fn can_train(&self, at: Pid, u: U) -> Result<(), &'static str> {
        let c = self.colony(at).filter(|c| c.owner == PLAYER).ok_or("Not your world")?;
        c.can_make(u)?;
        if c.queue[!u.def().ground as usize].len() >= 40 {
            return Err("Queue is full");
        }
        if !affordable(&self.bank, &u.def().cost) {
            return Err("Not enough resources");
        }
        Ok(())
    }

    /// Queues up to `count`, as many as the bank covers. Returns how many.
    pub fn train(&mut self, at: Pid, u: U, count: u32) -> Result<u32, &'static str> {
        let mut made = 0;
        for _ in 0..count {
            if let Err(e) = self.can_train(at, u) {
                if made == 0 {
                    return Err(e);
                }
                break;
            }
            self.pay(&u.def().cost);
            self.colony_mut(at).unwrap().queue[!u.def().ground as usize].push(u);
            made += 1;
        }
        Ok(made)
    }

    /// Takes the last queued `u` back out, for a full refund.
    pub fn untrain(&mut self, at: Pid, u: U) -> bool {
        let Some(c) = self.colony_mut(at).filter(|c| c.owner == PLAYER) else { return false };
        let q = !u.def().ground as usize;
        let Some(i) = c.queue[q].iter().rposition(|x| *x == u) else { return false };
        c.queue[q].remove(i);
        if i == 0 {
            c.progress[q] = 0.0;
        }
        for r in 0..RES {
            self.bank[r] += u.def().cost[r];
        }
        true
    }

    /// Seconds a force takes between two worlds.
    pub fn travel_secs(&self, from: Pid, to: Pid, force: &Force) -> f64 {
        let base = if from.sys == to.sys {
            7.0 + 2.0 * (from.planet as f64 - to.planet as f64).abs()
        } else {
            12.0 + 0.6 * self.map.distance(from.sys, to.sys)
        };
        let slowest = UNITS.iter().filter(|u| !u.def().ground && force[**u as usize] > 0).map(|u| u.def().speed).fold(1.4, f64::min);
        let drive = self.colony(from).map_or(1.0, |c| c.boost(c.special().drive));
        base / (slowest * drive)
    }

    /// What sending `force` from `from` to `to` would be, or why it cannot go.
    pub fn can_launch(&self, from: Pid, to: Pid, force: &Force, mission: Mission) -> Result<Mission, &'static str> {
        let c = self.colony(from).filter(|c| c.owner == PLAYER).ok_or("Not your world")?;
        if from == to {
            return Err("Already there");
        }
        if self.map.planet(to).is_none() {
            return Err("No such world");
        }
        if UNITS.iter().any(|&u| force[u as usize] > c.force[u as usize]) {
            return Err("Those units are not here");
        }
        if force_count(force, false) == 0 {
            return Err("Needs a ship");
        }
        if force_count(force, true) > capacity(force) {
            return Err("Not enough room for the troops");
        }
        if self.battle_at(from).is_some() {
            return Err("Under attack");
        }
        match self.colony(to) {
            Some(t) if t.owner == PLAYER => Ok(Mission::Reinforce),
            Some(t) if mission == Mission::Trade => {
                if self.hostile(t.owner) {
                    return Err("They are hostile");
                }
                if c.level(B::Market) == 0 {
                    return Err("Needs a Market");
                }
                if hold(force) <= 0.0 {
                    return Err("Needs cargo ships");
                }
                Ok(Mission::Trade)
            }
            Some(_) => {
                if force_power(force) <= 0.0 {
                    return Err("Nothing that can fight");
                }
                Ok(if mission == Mission::Invade { Mission::Invade } else { Mission::Raid })
            }
            None => {
                if force[U::Seeder as usize] == 0 {
                    return Err("Needs a Seeder");
                }
                Ok(Mission::Colonize)
            }
        }
    }

    /// What a trade run from `from` to the port `to` with `force` brings home: more for a
    /// longer way, a bigger hold and a higher Market, but never more than the port has.
    pub fn trade_goods(&self, from: Pid, to: Pid, force: &Force) -> Amounts {
        let (Some(c), Some(port)) = (self.colony(from), self.colony(to)) else { return [0.0; RES] };
        let secs = self.travel_secs(from, to, force);
        let want = hold(force) * 0.05 * (1.0 + secs / 20.0) * (1.0 + 0.25 * (c.level(B::Market).max(1) - 1) as f64);
        let total: f64 = port.stock.iter().sum();
        let k = (want / total.max(1.0)).min(0.5);
        port.stock.map(|s| s * k)
    }

    pub fn launch(&mut self, from: Pid, to: Pid, force: Force, mission: Mission) -> Result<u32, &'static str> {
        let mission = self.can_launch(from, to, &force, mission)?;
        // Strike a faction that was trading with you and it trades no more.
        if let Some(who) = self.colony(to).map(|t| t.owner).filter(|o| matches!(mission, Mission::Raid | Mission::Invade) && !self.hostile(*o)) {
            self.hostile[who as usize] = true;
            let theirs: Vec<Pid> = self.colonies.iter().filter(|c| c.owner == who).map(|c| c.id).collect();
            for f in self.fleets.iter_mut().filter(|f| f.route && (theirs.contains(&f.to) || theirs.contains(&f.from))) {
                f.route = false;
                if f.mission == Mission::Trade {
                    (f.from, f.to, f.mission, f.left) = (f.to, f.home, Mission::Return, f.total - f.left);
                }
            }
            self.events.push(Event::Angered { who });
        }
        let secs = self.travel_secs(from, to, &force);
        let c = self.colony_mut(from).unwrap();
        for u in 0..N_U {
            c.force[u] -= force[u];
        }
        let id = self.next_id;
        self.next_id += 1;
        self.fleets.push(Fleet { id, owner: PLAYER, force, from, to, home: from, mission, left: secs, total: secs, cargo: [0.0; RES], fighting: false, route: mission == Mission::Trade });
        self.events.push(Event::Launched { fleet: id });
        Ok(id)
    }

    /// Turns a fleet of yours around, or pulls it out of a fight.
    pub fn recall(&mut self, id: u32) -> bool {
        if let Some(b) = self.battles.iter_mut().find(|b| b.fleet == id && b.attacker == PLAYER) {
            b.retreat = true;
            return true;
        }
        let Some(f) = self.fleets.iter_mut().find(|f| f.id == id && f.owner == PLAYER && (f.mission != Mission::Return || f.route)) else { return false };
        // A trade route on its way home just does not go out again.
        if f.mission == Mission::Return {
            f.route = false;
            return true;
        }
        let done = f.total - f.left;
        (f.from, f.to) = (f.to, f.home);
        f.mission = Mission::Return;
        f.left = done;
        f.route = false;
        true
    }

    // ------------------------------------------------------------------------------ time

    /// Moves the game on by `dt` seconds of play.
    pub fn tick(&mut self, dt: f64) {
        self.t += dt;
        self.find_places();
        let (income, cap) = (self.income(), self.storage());
        for r in 0..RES {
            if self.bank[r] < cap {
                self.bank[r] = (self.bank[r] + income[r] * dt).min(cap);
            }
        }
        self.surge = (self.surge - dt).max(0.0);
        match &mut self.salvage {
            Some(s) => {
                s.left -= dt;
                if s.left <= 0.0 {
                    self.salvage = None;
                    self.salvage_in = 60.0 + 60.0 * self.roll();
                }
            }
            None => self.salvage_in -= dt,
        }
        self.work(dt);
        self.fly(dt);
        let mut i = 0;
        while i < self.battles.len() {
            match battle::step(self, i, dt) {
                Some(outcome) => self.settle(i, outcome),
                None => i += 1,
            }
        }
        if self.t >= self.raid_at {
            self.raid();
        }
        self.goals();
    }

    /// What a return after `secs` away is worth. For up to a day, colonies went on building
    /// and training, and made resources at half pace; what they made waits in `haul` to be
    /// collected, and is at most ten times what your stores hold. A stall of under a minute
    /// is not an absence and is simply made up. Fleets, battles and raiders wait for you.
    pub fn catch_up(&mut self, secs: f64) {
        let secs = secs.max(0.0);
        let worked = secs.min(AWAY_SECS);
        let income = self.steady();
        if secs < 60.0 {
            let cap = self.storage();
            for r in 0..RES {
                if self.bank[r] < cap {
                    self.bank[r] = (self.bank[r] + income[r] * secs).min(cap);
                }
            }
        } else {
            let most = self.away_room();
            for r in 0..RES {
                self.haul[r] = (self.haul[r] + income[r] * AWAY_RATE * worked).min(most);
            }
            self.away += secs;
        }
        // In steps, so a queue's builder can finish and its trainees follow.
        let mut left = worked;
        while left > 0.0 {
            self.work(left.min(30.0));
            left -= 30.0;
        }
        self.events.clear();
    }

    /// The most of any one resource that can be put by while away.
    pub fn away_room(&self) -> f64 {
        self.storage() * AWAY_STORES
    }

    /// Banks what was made while away. It may overfill the stores.
    pub fn collect(&mut self) {
        let haul = std::mem::take(&mut self.haul);
        self.away = 0.0;
        self.gain(haul, None);
    }

    /// Salvage comes down on your world `at`, close to `near` and clear of its buildings.
    /// Nothing falls until the last piece is gone and its time has come.
    pub fn drop_salvage(&mut self, at: Pid, near: [f32; 3]) {
        if self.salvage.is_some() || self.salvage_in > 0.0 || self.battle_at(at).is_some() {
            return;
        }
        let Some(c) = self.colony(at).filter(|c| c.owner == PLAYER) else { return };
        let spots = c.spots;
        let up = glam::Vec3::from(near).normalize_or(glam::Vec3::Y);
        let side = up.any_orthonormal_vector();
        let mut spot = up;
        for _ in 0..8 {
            let (a, r) = (self.roll() as f32 * std::f32::consts::TAU, 0.03 + 0.04 * self.roll() as f32);
            spot = up * r.cos() + (side * a.cos() + up.cross(side) * a.sin()) * r.sin();
            if spots.iter().all(|o| glam::Vec3::from(*o).dot(spot) < SPACING.cos()) {
                break;
            }
        }
        self.salvage = Some(Salvage { at, spot: spot.to_array(), left: SALVAGE_SECS });
        self.events.push(Event::SalvageFell { at });
    }

    /// Opens the salvage lying on one of your worlds. Most hold a minute or two's worth of
    /// goods; some finish what that colony is building, some double your output for a while.
    pub fn claim(&mut self) {
        let Some(s) = self.salvage.take() else { return };
        self.salvage_in = 80.0 + 100.0 * self.roll();
        let (luck, size) = (self.roll(), self.roll());
        let building = self.colony(s.at).and_then(|c| c.work.as_ref()).map(|w| w.b);
        let prize = match building {
            _ if luck < 0.18 => {
                self.surge += SURGE_SECS;
                Prize::Surge
            }
            Some(b) if luck < 0.4 => {
                let at = s.at;
                self.colony_mut(at).unwrap().work.as_mut().unwrap().left = 0.0;
                Prize::Rush(b)
            }
            _ => {
                let goods = self.steady().map(|i| (i * (45.0 + 75.0 * size)).max(40.0));
                for r in 0..RES {
                    self.bank[r] += goods[r];
                }
                Prize::Goods(goods)
            }
        };
        self.events.push(Event::Salvaged { at: s.at, prize });
    }

    fn work(&mut self, dt: f64) {
        let fought: Vec<Pid> = self.battles.iter().map(|b| b.at).collect();
        for c in &mut self.colonies {
            for o in &mut c.offline {
                *o = (*o - dt as f32).max(0.0);
            }
            if fought.contains(&c.id) {
                continue;
            }
            c.shield = (c.shield + c.shield_max() * dt / 40.0).min(c.shield_max());
            if c.owner != PLAYER {
                // Rivals regroup and restock in a few minutes.
                c.regroup += dt;
                if c.regroup >= 6.0 {
                    c.regroup = 0.0;
                    for u in 0..N_U {
                        c.force[u] = (c.force[u] + (c.design[u] / 20).max(1)).min(c.design[u].max(c.force[u]));
                    }
                }
                for r in 0..RES {
                    c.stock[r] = (c.stock[r] + c.design_stock[r] * dt / 400.0).min(c.design_stock[r]);
                }
                continue;
            }
            if let Some(w) = &mut c.work {
                w.left -= dt;
                if w.left <= 0.0 {
                    let b = w.b;
                    c.work = None;
                    c.levels[b as usize] += 1;
                    self.events.push(Event::Built { at: c.id, b, level: c.levels[b as usize] });
                }
            }
            for q in 0..2 {
                let rate = c.make_rate(q == 1);
                let mut time = dt * rate;
                while time > 0.0 && !c.queue[q].is_empty() {
                    let u = c.queue[q][0];
                    let need = u.def().secs - c.progress[q];
                    if time < need {
                        c.progress[q] += time;
                        break;
                    }
                    time -= need;
                    c.progress[q] = 0.0;
                    c.queue[q].remove(0);
                    c.force[u as usize] += 1;
                    self.events.push(Event::Trained { at: c.id, u });
                }
            }
        }
    }

    fn fly(&mut self, dt: f64) {
        let mut landed = Vec::new();
        for f in &mut self.fleets {
            if f.fighting {
                continue;
            }
            f.left -= dt;
            if f.left <= 0.0 {
                landed.push(f.id);
            }
        }
        for id in landed {
            self.arrive(id);
        }
    }

    fn arrive(&mut self, id: u32) {
        let Some(i) = self.fleets.iter().position(|f| f.id == id) else { return };
        let f = self.fleets[i].clone();
        self.events.push(Event::Arrived { at: f.to, owner: f.owner });
        let target = self.colony(f.to).map(|c| c.owner);
        match (f.mission, target) {
            // Home again, or joining a garrison: units land, cargo is banked.
            (Mission::Return | Mission::Reinforce, Some(owner)) if owner == f.owner => {
                self.fleets.remove(i);
                if f.owner == PLAYER {
                    let c = self.colony_mut(f.to).unwrap();
                    for u in 0..N_U {
                        c.force[u] += f.force[u];
                    }
                    self.gain(f.cargo, Some(f.to));
                    // A trade route turns round and goes out again.
                    if f.route {
                        self.stats.trades += 1;
                        let _ = self.launch(f.to, f.from, f.force, Mission::Trade);
                    }
                }
            }
            // At a friendly port: load up and head home.
            (Mission::Trade, Some(owner)) if !self.hostile(owner) => {
                let goods = self.trade_goods(f.home, f.to, &f.force);
                let port = self.colony_mut(f.to).unwrap();
                for r in 0..RES {
                    port.stock[r] -= goods[r];
                }
                let fl = &mut self.fleets[i];
                (fl.from, fl.to, fl.mission, fl.left, fl.cargo) = (f.to, f.home, Mission::Return, f.total, goods);
            }
            (Mission::Trade, _) => {
                let fl = &mut self.fleets[i];
                (fl.from, fl.to, fl.mission, fl.left, fl.route) = (f.to, f.home, Mission::Return, f.total, false);
            }
            (Mission::Return | Mission::Reinforce, _) => {
                // Its world changed hands on the way: make for home instead, or scatter.
                let home = self.map.home;
                if f.owner == PLAYER && f.to != home && self.colony(home).is_some_and(|c| c.owner == PLAYER) {
                    let secs = self.travel_secs(f.to, home, &f.force);
                    let fl = &mut self.fleets[i];
                    (fl.from, fl.to, fl.left, fl.total) = (f.to, home, secs, secs);
                } else {
                    self.fleets.remove(i);
                }
            }
            (Mission::Colonize, None) => {
                self.fleets.remove(i);
                let site = self.map.planet(f.to).map_or([0.0, 1.0, 0.0], |p| p.site);
                let mut c = Colony::new(f.to, f.owner, self.map.kind(f.to), site);
                c.force = f.force;
                c.force[U::Seeder as usize] -= 1;
                self.colonies.push(c);
                self.events.push(Event::Founded { at: f.to });
            }
            (_, Some(owner)) if owner != f.owner => self.engage(i),
            // Someone settled it first: go home.
            _ => {
                let secs = f.total;
                let fl = &mut self.fleets[i];
                (fl.from, fl.to, fl.mission, fl.left, fl.total) = (f.to, f.home, Mission::Return, secs, secs);
            }
        }
    }

    fn engage(&mut self, fleet: usize) {
        let f = &mut self.fleets[fleet];
        let at = f.to;
        // One battle at a world at a time: a second fleet waits in orbit.
        if self.battles.iter().any(|b| b.at == at) {
            f.left = 1.0;
            return;
        }
        f.fighting = true;
        let (id, attacker, force) = (f.id, f.owner, f.force);
        let c = self.colony(at).unwrap();
        let hp = |force: &Force| {
            let mut out = [0.0; N_U];
            for &u in &UNITS {
                out[u as usize] = force[u as usize] as f64 * u.def().hp;
            }
            out
        };
        let structs: [f64; N_D] = std::array::from_fn(|d| c.working(TOWERS[d].b) as f64 * TOWERS[d].hp);
        let battle = Battle {
            at,
            fleet: id,
            attacker,
            defender: c.owner,
            phase: Phase::Space,
            t: 0.0,
            atk_hp: hp(&force),
            def_hp: hp(&c.force),
            structs,
            structs_start: structs,
            shield: c.shield,
            shield_start: c.shield,
            atk_start: force,
            def_start: c.force,
            retreat: false,
        };
        self.battles.push(battle);
        self.events.push(Event::BattleBegan { at, attacker });
    }

    /// Ends a battle: survivors, spoils and who holds the world.
    fn settle(&mut self, index: usize, outcome: Outcome) {
        let b = self.battles.remove(index);
        let survivors = |hp: &[f64; N_U]| {
            let mut out = NO_FORCE;
            for &u in &UNITS {
                out[u as usize] = (hp[u as usize] / u.def().hp).ceil() as u32;
            }
            out
        };
        let (atk, def) = (survivors(&b.atk_hp), survivors(&b.def_hp));
        let Some(fi) = self.fleets.iter().position(|f| f.id == b.fleet) else { return };
        let mission = self.fleets[fi].mission;
        let won = matches!(outcome, Outcome::Conquered | Outcome::Raided | Outcome::Struck);
        let mut loot = [0.0; RES];
        {
            let c = self.colony_mut(b.at).unwrap();
            c.force = def;
            c.shield = b.shield;
            // Guns that were silenced need repairs.
            for d in 0..N_D {
                if b.structs_start[d] > 0.0 && b.structs[d] <= 0.0 {
                    c.offline[TOWERS[d].b as usize] = 45.0;
                }
            }
        }
        let room: f64 = UNITS.iter().map(|&u| atk[u as usize] as f64 * u.def().cargo * if let Trait::Loot(k) = u.def().does { k } else { 1.0 }).sum();
        if b.attacker == PLAYER {
            self.fleets[fi].force = atk;
            if won {
                let c = self.colony_mut(b.at).unwrap();
                let share = match outcome {
                    Outcome::Conquered => 1.0,
                    Outcome::Raided => 0.75,
                    _ => 0.2,
                };
                let total: f64 = c.stock.iter().sum::<f64>() * share;
                let fit = if outcome == Outcome::Conquered || total <= room { 1.0 } else { room / total };
                for r in 0..RES {
                    loot[r] = c.stock[r] * share * fit;
                    c.stock[r] -= loot[r];
                }
            }
            match outcome {
                Outcome::Conquered => {
                    let from = b.defender;
                    let f = self.fleets.remove(fi);
                    let c = self.colony_mut(b.at).unwrap();
                    c.owner = PLAYER;
                    c.force = f.force;
                    c.design = NO_FORCE;
                    c.design_stock = [0.0; RES];
                    c.queue = [Vec::new(), Vec::new()];
                    c.work = None;
                    let capital = c.capital;
                    self.stats.captures += 1;
                    self.stats.capitals += capital as u32;
                    self.gain(loot, Some(b.at));
                    self.events.push(Event::Captured { at: b.at, from });
                }
                Outcome::Destroyed => {
                    self.fleets.remove(fi);
                }
                _ => {
                    if outcome == Outcome::Raided {
                        self.stats.raids += 1;
                        // Word gets around: the first raid brings raiders sooner.
                        self.raid_at = self.raid_at.min(self.t + 150.0);
                    }
                    let secs = self.travel_secs(b.at, self.fleets[fi].home, &atk).max(4.0);
                    let f = &mut self.fleets[fi];
                    (f.from, f.to, f.mission, f.left, f.total, f.fighting, f.cargo) = (b.at, f.home, Mission::Return, secs, secs, false, loot);
                }
            }
        } else {
            // Raiders at one of your worlds.
            let _ = mission;
            if won {
                self.stats.lost += 1;
                let share = if outcome == Outcome::Struck { 0.08 } else { 0.22 };
                let total: f64 = self.bank.iter().sum::<f64>() * share;
                let fit = if total <= room { 1.0 } else { room / total.max(1.0) };
                for r in 0..RES {
                    loot[r] = self.bank[r] * share * fit;
                    self.bank[r] -= loot[r];
                }
                self.events.push(Event::Lost { amounts: loot, at: b.at });
                let picks = [self.roll(), self.roll(), self.roll()];
                let c = self.colony_mut(b.at).unwrap();
                for p in picks {
                    let building = BUILDINGS[1 + (p * (N_B - 1) as f64) as usize % (N_B - 1)];
                    if c.level(building) > 0 {
                        c.offline[building as usize] = 50.0;
                    }
                }
            } else {
                self.stats.held += 1;
                // Wreckage is worth something.
                let mut salvage = [0.0; RES];
                for &u in &UNITS {
                    let dead = b.atk_start[u as usize].saturating_sub(atk[u as usize]) as f64;
                    for r in 0..RES {
                        salvage[r] += dead * u.def().cost[r] * 0.3;
                    }
                }
                self.gain(salvage, Some(b.at));
            }
            // What is left of them flies off.
            let f = &mut self.fleets[fi];
            if force_count(&atk, false) == 0 {
                self.fleets.remove(fi);
            } else {
                f.force = atk;
                (f.from, f.to, f.mission, f.left, f.fighting) = (b.at, f.home, Mission::Return, f.total.max(6.0), false);
            }
        }
        self.events.push(Event::BattleEnded { at: b.at, attacker: b.attacker, defender: b.defender, outcome, loot });
    }

    /// A rival sends raiders at one of your worlds.
    fn raid(&mut self) {
        let minutes = self.t / 60.0;
        self.raid_at = self.t + 170.0 + 110.0 * self.roll() - (minutes * 1.5).min(60.0);
        let mine: Vec<Pid> = self.mine().map(|c| c.id).collect();
        if mine.is_empty() || !self.battles.is_empty() && self.roll() < 0.5 {
            return;
        }
        let target = mine[(self.roll() * mine.len() as f64) as usize % mine.len()];
        if self.fleets.iter().any(|f| f.owner != PLAYER && f.to == target) {
            return;
        }
        // The nearest rival sends them; the Drifters only while the game is young.
        let source = self
            .colonies
            .iter()
            .filter(|c| c.owner != PLAYER && self.hostile(c.owner) && (c.owner != DRIFTERS || minutes < 14.0))
            .min_by(|a, b| self.map.distance(a.id.sys, target.sys).total_cmp(&self.map.distance(b.id.sys, target.sys)))
            .map(|c| (c.id, c.owner, self.map.systems[c.id.sys as usize].tier));
        let Some((from, owner, tier)) = source else { return };
        let defense = self.colony(target).map_or(0.0, Colony::defense_power);
        let budget = (36.0 + 0.55 * defense + minutes * 7.0) * (0.8 + 0.4 * self.roll()) * (0.7 + tier as f64 * 0.08);
        let force = compose(owner, budget, tier.max((minutes / 6.0) as u8).min(8), true);
        let secs = if from.sys == target.sys { 28.0 } else { 30.0 + 0.5 * self.map.distance(from.sys, target.sys) };
        let id = self.next_id;
        self.next_id += 1;
        self.fleets.push(Fleet { id, owner, force, from, to: target, home: from, mission: Mission::Raid, left: secs, total: secs, cargo: [0.0; RES], fighting: false, route: false });
        self.events.push(Event::RaidIncoming { fleet: id, at: target, from: owner });
    }

    /// How far along goal `i` is.
    pub fn goal_progress(&self, i: usize) -> u32 {
        let any = |b: B| self.mine().map(|c| c.level(b)).max().unwrap_or(0) as u32;
        let have = |u: U| {
            self.mine().map(|c| c.force[u as usize]).sum::<u32>() + self.fleets.iter().filter(|f| f.owner == PLAYER).map(|f| f.force[u as usize]).sum::<u32>()
        };
        let worlds = self.mine().count() as u32;
        match i {
            0 => any(B::Mine),
            1 => any(B::Farm),
            2 => any(B::Reactor),
            3 => any(B::Barracks),
            4 => have(U::Trooper),
            5 => any(B::Command),
            6 => any(B::Shipyard),
            7 => have(U::Hauler).min(1) + have(U::Dart).min(2),
            8 => self.stats.raids + self.stats.captures,
            9 => any(B::Market),
            10 => self.stats.trades,
            11 | 12 => worlds,
            13 => self.stats.capitals,
            // Won when no faction that is against you still holds its capital.
            14 => (self.stats.capitals > 0 && !self.colonies.iter().any(|c| c.capital && c.owner != PLAYER && self.hostile(c.owner))) as u32,
            _ => 0,
        }
    }

    fn goals(&mut self) {
        while self.goal < GOALS.len() && self.goal_progress(self.goal) >= GOALS[self.goal].need {
            let i = self.goal;
            self.goal += 1;
            self.events.push(Event::Goal { index: i });
            self.gain(GOALS[i].reward, None);
        }
        if self.goal >= GOALS.len() && !self.won {
            self.won = true;
            self.events.push(Event::Victory);
        }
    }
}

/// A rival's colony of strength `tier`.
fn rival(id: Pid, owner: u8, kind: u8, site: [f32; 3], tier: u8, capital: bool, threat: f64) -> Colony {
    let mut c = Colony::new(id, owner, kind, site);
    let t = tier as i32;
    let extra = capital as i32;
    let set = |c: &mut Colony, b: B, level: i32| {
        if b.fits(kind) {
            c.levels[b as usize] = level.clamp(0, b.max_level() as i32) as u8;
        }
    };
    set(&mut c, B::Command, 1 + t / 2);
    for b in [B::Mine, B::Farm, B::Reactor] {
        set(&mut c, b, 1 + t / 2);
    }
    set(&mut c, B::Market, t / 3);
    set(&mut c, B::Arc, (t - 2) / 3);
    set(&mut c, B::Rail, (t - 4) / 2);
    set(&mut c, B::Frost, (t - 5) / 2);
    set(&mut c, B::Repair, (t - 5) / 2 + extra);
    set(&mut c, B::Depot, t / 3);
    set(&mut c, B::Barracks, 1 + t / 3);
    set(&mut c, B::Shipyard, (t + 1) / 3);
    set(&mut c, B::Turret, t / 2 + extra);
    set(&mut c, B::Battery, (t - 1) / 3 + extra);
    set(&mut c, B::Shield, (t - 3) / 2);
    set(&mut c, B::Bastion, (t - 4) / 2 + extra);
    set(&mut c, B::Special, (t >= 4) as i32);
    let budget = 50.0 * 1.5f64.powi(t) * threat * if capital { 1.5 } else { 1.0 };
    c.design = compose(owner, budget, tier, false);
    c.force = c.design;
    c.design_stock = scaled(&[340.0, 240.0, 220.0], 1.42f64.powi(t) * if capital { 1.6 } else { 1.0 });
    c.stock = c.design_stock;
    c.shield = c.shield_max();
    c.capital = capital;
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(g: &mut Game, secs: f64) {
        let mut left = secs;
        while left > 0.0 {
            g.tick(0.25);
            left -= 0.25;
        }
    }

    /// The old game could strand a player on a world that yielded nothing they could build
    /// with. Here a colony with an empty bank and no buildings can still raise anything.
    #[test]
    fn no_world_can_strand_its_colony() {
        for kind in 0..KINDS as u8 {
            let mut g = Game::new(3);
            g.raid_at = f64::MAX;
            g.bank = [0.0; RES];
            g.colonies[0].kind = kind;
            let home = g.colonies[0].id;
            let wanted: Vec<B> = BUILDINGS.iter().copied().filter(|b| b.fits(kind) && *b != B::Command && b.def().command <= 1).collect();
            let mut waited = 0.0;
            for b in wanted {
                while g.build(home, b, None).is_err() {
                    run(&mut g, 1.0);
                    waited += 1.0;
                    assert!(waited < 1800.0, "{} cannot afford {:?}", KIND_NAMES[kind as usize], b);
                }
                while g.colony(home).unwrap().work.is_some() {
                    run(&mut g, 1.0);
                }
            }
            assert!(g.colony(home).unwrap().level(B::Barracks) == 1);
        }
    }

    #[test]
    fn a_game_starts_on_a_terran_world_with_rivals_around() {
        let g = Game::new(11);
        assert_eq!(g.colonies[0].owner, PLAYER);
        assert_eq!(g.colonies[0].kind, TERRAN);
        assert!(g.colonies.iter().filter(|c| c.capital && c.owner != PLAYER).count() == 3);
        assert!(g.colonies.iter().any(|c| c.owner == DRIFTERS));
        assert!(g.hostile(DRIFTERS) && !g.hostile(TRADERS));
    }

    #[test]
    fn a_trade_route_pays_until_you_turn_on_the_port() {
        let mut g = Game::new(4);
        g.raid_at = f64::MAX;
        let home = g.map.home;
        let port = g.colonies.iter().find(|c| c.owner == TRADERS).unwrap().id;
        let mut force = NO_FORCE;
        force[U::Hauler as usize] = 2;
        g.colonies[0].force = force;
        g.colonies[0].force[U::Dart as usize] = 4;
        assert_eq!(g.launch(home, port, force, Mission::Trade), Err("Needs a Market"));
        g.colonies[0].levels[B::Market as usize] = 1;
        g.launch(home, port, force, Mission::Trade).unwrap();
        let before = g.bank;
        run(&mut g, 400.0);
        assert!(g.stats.trades >= 2, "{} runs", g.stats.trades);
        assert!(g.bank.iter().sum::<f64>() > before.iter().sum::<f64>() + 50.0);
        assert_eq!(g.fleets.iter().filter(|f| f.route).count(), 1, "the route is still running");
        // Raiding the port ends the trade and makes an enemy.
        let mut darts = NO_FORCE;
        darts[U::Dart as usize] = 4;
        g.launch(home, port, darts, Mission::Raid).unwrap();
        assert!(g.hostile(TRADERS));
        assert!(!g.fleets.iter().any(|f| f.route));
        assert!(g.events.iter().any(|e| matches!(e, Event::Angered { who: TRADERS })));
    }

    #[test]
    fn a_colony_ship_sets_down_only_on_ground_that_bears_it() {
        let mut g = Game::new(6);
        g.raid_at = f64::MAX;
        let home = g.map.home;
        // A colony ship founds a colony on an empty world of the home system.
        let empty = (0..g.map.systems[0].planets.len()).map(|p| Pid::new(0, p)).find(|p| g.colony(*p).is_none()).unwrap();
        let mut force = NO_FORCE;
        force[U::Seeder as usize] = 1;
        g.colonies[0].force = force;
        g.launch(home, empty, force, Mission::Colonize).unwrap();
        run(&mut g, 120.0);
        assert_eq!(g.colony(empty).map(|c| c.owner), Some(PLAYER));

        // A building goes where it is put, if the ground will bear it and nothing is in the way.
        g.bank = [1e6; RES];
        let site = g.colonies[0].site;
        assert_eq!(g.build(home, B::Mine, Some(site)), Err("Too close to another building"));
        let bad = (0..400).map(|i| { let a = i as f32 * 0.7; [a.cos() * 0.8, 0.6 * (i as f32 * 0.31).sin(), a.sin() * 0.8] }).find(|s| !g.map.bears(home, *s));
        if let Some(bad) = bad {
            assert_eq!(g.build(home, B::Mine, Some(bad)), Err("Wrong ground"));
        }
        let good = (0..4000).map(|i| { let a = i as f32 * 0.7; [a.cos() * 0.8, 0.6 * (i as f32 * 0.31).sin(), a.sin() * 0.8] }).find(|s| g.can_place(home, *s).is_ok()).unwrap();
        g.build(home, B::Mine, Some(good)).unwrap();
        assert_eq!(g.colonies[0].spots[B::Mine as usize], good);
        // Left to itself, a building finds free ground near the Command.
        run(&mut g, 60.0);
        g.build(home, B::Farm, None).unwrap();
        let farm = g.colonies[0].spots[B::Farm as usize];
        assert!(g.map.bears(home, farm) && farm != site && farm != good);
    }

    #[test]
    fn saving_and_loading_keeps_the_game() {
        let mut g = Game::new(5);
        let home = g.map.home;
        g.build(home, B::Mine, None).unwrap();
        run(&mut g, 30.0);
        let text = serde_json::to_string(&g).unwrap();
        let back: Game = serde_json::from_str::<Game>(&text).unwrap().restore();
        assert_eq!(back.colonies[0].level(B::Mine), 1);
        assert_eq!(back.map.systems.len(), g.map.systems.len());
        assert!((back.bank[ORE] - g.bank[ORE]).abs() < 1e-9);
    }

    /// Plays the opening the way the goals suggest and checks it is winnable at a fair pace:
    /// a first raid within five minutes, a second world within fifteen.
    #[test]
    fn the_opening_can_be_played_through() {
        let mut g = Game::new(21);
        let home = g.map.home;
        let order = [B::Mine, B::Farm, B::Reactor, B::Barracks, B::Mine, B::Command, B::Shipyard, B::Farm, B::Reactor, B::Turret, B::Mine, B::Barracks, B::Shipyard, B::Depot, B::Reactor, B::Command];
        let mut next = 0;
        let camp = g.colonies.iter().filter(|c| c.owner == DRIFTERS).min_by(|a, b| g.map.distance(a.id.sys, 0).total_cmp(&g.map.distance(b.id.sys, 0))).unwrap().id;
        let (mut raided_at, mut second_at) = (None, None);
        while g.t < 1800.0 && second_at.is_none() {
            run(&mut g, 1.0);
            g.events.clear();
            if raided_at.is_none() && g.stats.raids > 0 {
                raided_at = Some(g.t);
            }
            if g.mine().count() >= 2 {
                second_at = Some(g.t);
            }
            if next < order.len() && g.build(home, order[next], None).is_ok() {
                next += 1;
            }
            let c = g.colony(home).unwrap().clone();
            let away = g.fleets.iter().any(|f| f.owner == PLAYER);
            if c.level(B::Barracks) > 0 && c.queue[0].len() < 3 {
                let u = if c.level(B::Barracks) >= 2 && g.t as u32 % 3 == 0 { U::Lancer } else { U::Trooper };
                let _ = g.train(home, u, 1);
            }
            if c.level(B::Shipyard) > 0 && c.queue[1].is_empty() {
                let want = if c.force[U::Hauler as usize] * 12 < force_count(&c.force, true) + 6 { U::Hauler } else if c.level(B::Shipyard) >= 2 { U::Corvette } else { U::Dart };
                let _ = g.train(home, want, 1);
            }
            if away || g.battle_at(home).is_some() {
                continue;
            }
            let target = g.colony(camp).unwrap();
            let mut send = c.force;
            let room = capacity(&send);
            let mut troops = force_count(&send, true);
            for &u in UNITS.iter().filter(|u| u.def().ground) {
                while troops > room && send[u as usize] > 0 {
                    send[u as usize] -= 1;
                    troops -= 1;
                }
            }
            if troops >= 6 && side_power(&send, false) > target.orbit_power() * 1.5 + 30.0 && side_power(&send, true) > target.ground_power() * 1.5 {
                let mission = if raided_at.is_some() && target.owner != PLAYER { Mission::Invade } else { Mission::Raid };
                if target.owner != PLAYER && g.launch(home, camp, send, mission).is_ok() {
                    continue;
                }
            }
        }
        let raided = raided_at.expect("a first raid");
        assert!(raided < 360.0, "first raid at {raided:.0} s");
        let second = second_at.expect("a second world");
        assert!(second < 900.0, "second world at {second:.0} s");
        println!("first raid {raided:.0} s, second world {second:.0} s");
        assert!(g.colony(home).unwrap().owner == PLAYER, "home is never lost");
    }

    #[test]
    fn raiders_come_and_a_defended_home_holds() {
        let mut g = Game::new(8);
        let home = g.map.home;
        g.colonies[0].levels[B::Turret as usize] = 3;
        g.colonies[0].force[U::Trooper as usize] = 30;
        g.colonies[0].force[U::Dart as usize] = 12;
        g.raid_at = 1.0;
        let mut seen = false;
        for _ in 0..4000 {
            g.tick(0.25);
            seen |= g.events.iter().any(|e| matches!(e, Event::RaidIncoming { .. }));
            if g.stats.held + g.stats.lost > 0 {
                break;
            }
        }
        assert!(seen, "a raid was announced");
        assert_eq!((g.stats.held, g.stats.lost), (1, 0));
        assert_eq!(g.colony(home).unwrap().owner, PLAYER);
    }

    #[test]
    fn colonies_work_at_half_pace_while_away_and_put_by_only_so_much() {
        let mut g = Game::new(3);
        let home = g.colonies[0].id;
        g.build(home, B::Mine, None).unwrap();
        let (bank, income) = (g.bank, g.income());
        // A stall is made up in full and is no absence.
        g.catch_up(30.0);
        assert!(g.haul == [0.0; RES] && g.bank[ORE] > bank[ORE]);
        // An hour away: half an hour's worth waits, the bank is untouched, the Mine is built.
        let bank = g.bank;
        g.catch_up(3600.0);
        assert_eq!(g.colony(home).unwrap().level(B::Mine), 1);
        assert!((g.haul[FOOD] - income[FOOD] * 1800.0).abs() < 1.0 && g.bank == bank);
        // A week away: ten stores of each, not a week's worth, and no more with another week.
        g.catch_up(7.0 * 86400.0);
        assert!(g.haul == [g.storage() * 10.0; RES] && g.away == 3600.0 + 7.0 * 86400.0);
        g.catch_up(7.0 * 86400.0);
        assert_eq!(g.haul[ORE], g.storage() * 10.0);
        // Collected, it is banked whole, over the top of the stores.
        let haul = g.haul;
        g.collect();
        assert!(g.haul == [0.0; RES] && g.bank[FOOD] == bank[FOOD] + haul[FOOD] && g.bank[FOOD] > g.storage());
        // A Depot makes room for more.
        let room = g.away_room();
        g.colonies[0].levels[B::Depot as usize] = 1;
        assert!(g.away_room() > room * 2.0);
    }

    #[test]
    fn salvage_falls_only_in_its_time_and_always_pays() {
        let mut g = Game::new(3);
        g.raid_at = f64::MAX;
        let home = g.colonies[0].id;
        g.drop_salvage(home, g.colonies[0].site);
        assert!(g.salvage.is_none(), "nothing falls before its time");
        let (mut goods, mut surges, mut rushes) = (0, 0, 0);
        for _ in 0..60 {
            g.salvage_in = 0.0;
            g.colonies[0].work = Some(Work { b: B::Mine, left: 50.0, total: 50.0 });
            g.drop_salvage(home, g.colonies[0].site);
            let s = g.salvage.clone().expect("it fell");
            assert!((glam::Vec3::from(s.spot).length() - 1.0).abs() < 1e-3);
            let bank = g.bank;
            g.claim();
            assert!(g.salvage.is_none() && g.salvage_in >= 80.0);
            match g.events.iter().rev().find_map(|e| if let Event::Salvaged { prize, .. } = e { Some(*prize) } else { None }).unwrap() {
                Prize::Goods(a) => {
                    goods += 1;
                    assert!(a.iter().all(|v| *v >= 40.0) && g.bank[ORE] == bank[ORE] + a[ORE]);
                }
                Prize::Surge => surges += 1,
                Prize::Rush(b) => {
                    rushes += 1;
                    run(&mut g, 0.5);
                    assert!(g.colony(home).unwrap().work.is_none() && b == B::Mine);
                }
            }
        }
        assert!(goods > surges && surges > 0 && rushes > 0, "{goods} {surges} {rushes}");
        // A surge doubles what is made and runs out.
        g.surge = 0.0;
        g.colonies[0].work = None;
        let steady = g.income();
        g.surge = SURGE_SECS;
        assert_eq!(g.income()[ORE], steady[ORE] * 2.0);
        run(&mut g, SURGE_SECS + 1.0);
        assert_eq!(g.income()[ORE], steady[ORE]);
        // Left lying, salvage is gone in time.
        g.salvage_in = 0.0;
        g.drop_salvage(home, g.colonies[0].site);
        run(&mut g, SALVAGE_SECS + 1.0);
        assert!(g.salvage.is_none());
    }

    #[test]
    fn stars_are_carried_into_the_next_cluster() {
        let mut g = Game::new(3);
        assert_eq!(g.stars_won(), 0);
        g.stats.capitals = 1;
        let power = |g: &Game| g.colonies.iter().filter(|c| c.owner != PLAYER).map(|c| force_power(&c.design)).sum::<f64>();
        let next = g.ascend(3);
        assert!(next.stars == 2 && !next.tutorial && next.colonies.iter().filter(|c| c.owner == PLAYER).count() == 1);
        assert_eq!(next.income()[ORE], g.income()[ORE] * 1.5);
        assert!(power(&next) > power(&g) * 1.2);
        assert_eq!(next.ascend(4).stars, 2);
    }
}
