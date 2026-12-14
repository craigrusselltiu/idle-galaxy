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
}

impl Colony {
    fn new(id: Pid, owner: u8, kind: u8) -> Colony {
        let mut levels = [0; N_B];
        levels[B::Command as usize] = 1;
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
        }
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
        for b in [B::Mine, B::Biodome, B::Skimmer, B::Reactor] {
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

    /// How hard it is to take: its garrison and its guns.
    pub fn defense_power(&self) -> f64 {
        force_power(&self.force)
            + self.working(B::Turret) as f64 * (TURRET.hp * TURRET.dmg).sqrt()
            + self.working(B::Battery) as f64 * (BATTERY.hp * BATTERY.dmg).sqrt()
            + self.working(B::Bastion) as f64 * (BASTION.hp * BASTION.dmg).sqrt()
            + self.shield / 12.0
    }

    /// What an attacker must beat in orbit, and then on the ground.
    pub fn orbit_power(&self) -> f64 {
        side_power(&self.force, false) + self.working(B::Bastion) as f64 * (BASTION.hp * BASTION.dmg).sqrt() + self.working(B::Battery) as f64 * (BATTERY.hp * BATTERY.dmg).sqrt() * 0.5
    }

    pub fn ground_power(&self) -> f64 {
        side_power(&self.force, true)
            + self.working(B::Turret) as f64 * (TURRET.hp * TURRET.dmg).sqrt()
            + self.working(B::Battery) as f64 * (BATTERY.hp * BATTERY.dmg).sqrt() * 0.5
            + self.shield / 12.0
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
    /// Health left in the turrets, batteries and bastions.
    pub structs: [f64; 3],
    pub structs_start: [f64; 3],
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
    Founded { at: Pid },
    Captured { at: Pid, from: u8 },
    RaidIncoming { fleet: u32, at: Pid, from: u8 },
    Goal { index: usize },
    Victory,
}

pub struct GoalDef {
    pub text: &'static str,
    pub need: u32,
    pub reward: Amounts,
}

pub const GOALS: [GoalDef; 14] = [
    GoalDef { text: "Raise a Mine", need: 1, reward: [80.0, 60.0, 0.0, 40.0] },
    GoalDef { text: "Raise a Biodome", need: 1, reward: [120.0, 40.0, 0.0, 40.0] },
    GoalDef { text: "Raise a Barracks", need: 1, reward: [60.0, 160.0, 0.0, 0.0] },
    GoalDef { text: "Train 6 Troopers", need: 6, reward: [260.0, 0.0, 70.0, 100.0] },
    GoalDef { text: "Raise a Shipyard", need: 1, reward: [200.0, 0.0, 80.0, 40.0] },
    GoalDef { text: "Build a Hauler and 2 Darts", need: 3, reward: [100.0, 120.0, 40.0, 0.0] },
    GoalDef { text: "Raid a Drifter camp", need: 1, reward: [300.0, 200.0, 100.0, 150.0] },
    GoalDef { text: "Command to level 2", need: 2, reward: [200.0, 100.0, 60.0, 100.0] },
    GoalDef { text: "Raise a Turret", need: 1, reward: [150.0, 0.0, 40.0, 120.0] },
    GoalDef { text: "Take a second world", need: 2, reward: [500.0, 300.0, 150.0, 250.0] },
    GoalDef { text: "Raise a world's special building", need: 1, reward: [400.0, 300.0, 200.0, 300.0] },
    GoalDef { text: "Hold 4 worlds", need: 4, reward: [900.0, 600.0, 400.0, 500.0] },
    GoalDef { text: "Take a capital", need: 1, reward: [2500.0, 1500.0, 1000.0, 1500.0] },
    GoalDef { text: "Take all three capitals", need: 3, reward: [0.0; RES] },
];

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Stats {
    pub raids: u32,
    pub captures: u32,
    pub capitals: u32,
    pub held: u32,
    pub lost: u32,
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
        U::Bomber => 4,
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
        let map = Map::build(seed);
        let mut g = Game { seed, bank: START_BANK, raid_at: 420.0, rng: seed | 1, next_id: 1, ..Default::default() };
        let mut home = Colony::new(map.home, PLAYER, map.kind(map.home));
        home.capital = true;
        g.colonies.push(home);
        for (i, sys) in map.systems.iter().enumerate() {
            let Some(owner) = sys.owner else { continue };
            for (n, planet) in held_planets(sys, i, seed).into_iter().enumerate() {
                // A capital's own world is its fortress; its other worlds are a step weaker.
                let tier = if n == 0 { sys.tier } else { sys.tier.saturating_sub(2).max(1) };
                let pid = Pid::new(i, planet);
                g.colonies.push(rival(pid, owner, sys.planets[planet].kind, tier, sys.capital && n == 0));
            }
        }
        g.map = map;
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

    pub fn battle_at(&self, at: Pid) -> Option<&Battle> {
        self.battles.iter().find(|b| b.at == at)
    }

    pub fn income(&self) -> Amounts {
        let mut out = [0.0; RES];
        for c in self.mine() {
            let i = c.income();
            for r in 0..RES {
                out[r] += i[r];
            }
        }
        out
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

    pub fn build(&mut self, at: Pid, b: B) -> Result<(), &'static str> {
        let (cost, secs) = self.can_build(at, b)?;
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

    pub fn launch(&mut self, from: Pid, to: Pid, force: Force, mission: Mission) -> Result<u32, &'static str> {
        let mission = self.can_launch(from, to, &force, mission)?;
        let secs = self.travel_secs(from, to, &force);
        let c = self.colony_mut(from).unwrap();
        for u in 0..N_U {
            c.force[u] -= force[u];
        }
        let id = self.next_id;
        self.next_id += 1;
        self.fleets.push(Fleet { id, owner: PLAYER, force, from, to, home: from, mission, left: secs, total: secs, cargo: [0.0; RES], fighting: false });
        self.events.push(Event::Launched { fleet: id });
        Ok(id)
    }

    /// Turns a fleet of yours around, or pulls it out of a fight.
    pub fn recall(&mut self, id: u32) -> bool {
        if let Some(b) = self.battles.iter_mut().find(|b| b.fleet == id && b.attacker == PLAYER) {
            b.retreat = true;
            return true;
        }
        let Some(f) = self.fleets.iter_mut().find(|f| f.id == id && f.owner == PLAYER && f.mission != Mission::Return) else { return false };
        let done = f.total - f.left;
        (f.from, f.to) = (f.to, f.home);
        f.mission = Mission::Return;
        f.left = done;
        true
    }

    // ------------------------------------------------------------------------------ time

    /// Moves the game on by `dt` seconds of play.
    pub fn tick(&mut self, dt: f64) {
        self.t += dt;
        let (income, cap) = (self.income(), self.storage());
        for r in 0..RES {
            if self.bank[r] < cap {
                self.bank[r] = (self.bank[r] + income[r] * dt).min(cap);
            }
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

    /// What a return after `secs` away is worth: production (up to storage) and finished work.
    /// Fleets, battles and raiders wait for you.
    pub fn catch_up(&mut self, secs: f64) {
        let secs = secs.clamp(0.0, 8.0 * 3600.0);
        let (income, cap) = (self.income(), self.storage());
        for r in 0..RES {
            if self.bank[r] < cap {
                self.bank[r] = (self.bank[r] + income[r] * secs).min(cap);
            }
        }
        // In steps, so a queue's builder can finish and its trainees follow.
        let mut left = secs.min(3600.0);
        while left > 0.0 {
            self.work(left.min(5.0));
            left -= 5.0;
        }
        self.events.clear();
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
                }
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
                let mut c = Colony::new(f.to, f.owner, self.map.kind(f.to));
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
        let structs = [
            c.working(B::Turret) as f64 * TURRET.hp,
            c.working(B::Battery) as f64 * BATTERY.hp,
            c.working(B::Bastion) as f64 * BASTION.hp,
        ];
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
            for (i, building) in [B::Turret, B::Battery, B::Bastion].into_iter().enumerate() {
                if b.structs_start[i] > 0.0 && b.structs[i] <= 0.0 {
                    c.offline[building as usize] = 45.0;
                }
            }
        }
        let room: f64 = UNITS.iter().map(|&u| atk[u as usize] as f64 * u.def().cargo * if u == U::Strider { 3.0 } else { 1.0 }).sum();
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
            .filter(|c| c.owner != PLAYER && (c.owner != DRIFTERS || minutes < 14.0))
            .min_by(|a, b| self.map.distance(a.id.sys, target.sys).total_cmp(&self.map.distance(b.id.sys, target.sys)))
            .map(|c| (c.id, c.owner, self.map.systems[c.id.sys as usize].tier));
        let Some((from, owner, tier)) = source else { return };
        let defense = self.colony(target).map_or(0.0, Colony::defense_power);
        let budget = (36.0 + 0.55 * defense + minutes * 7.0) * (0.8 + 0.4 * self.roll()) * (0.7 + tier as f64 * 0.08);
        let force = compose(owner, budget, tier.max((minutes / 6.0) as u8).min(8), true);
        let secs = if from.sys == target.sys { 28.0 } else { 30.0 + 0.5 * self.map.distance(from.sys, target.sys) };
        let id = self.next_id;
        self.next_id += 1;
        self.fleets.push(Fleet { id, owner, force, from, to: target, home: from, mission: Mission::Raid, left: secs, total: secs, cargo: [0.0; RES], fighting: false });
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
            1 => any(B::Biodome),
            2 => any(B::Barracks),
            3 => have(U::Trooper),
            4 => any(B::Shipyard),
            5 => have(U::Hauler).min(1) + have(U::Dart).min(2),
            6 => self.stats.raids + self.stats.captures,
            7 => any(B::Command),
            8 => any(B::Turret),
            9 | 11 => worlds,
            10 => any(B::Special),
            12 | 13 => self.stats.capitals,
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
fn rival(id: Pid, owner: u8, kind: u8, tier: u8, capital: bool) -> Colony {
    let mut c = Colony::new(id, owner, kind);
    let t = tier as i32;
    let extra = capital as i32;
    let set = |c: &mut Colony, b: B, level: i32| {
        if b.fits(kind) {
            c.levels[b as usize] = level.clamp(0, b.max_level() as i32) as u8;
        }
    };
    set(&mut c, B::Command, 1 + t / 2);
    for b in [B::Mine, B::Biodome, B::Skimmer, B::Reactor] {
        set(&mut c, b, 1 + t / 2);
    }
    set(&mut c, B::Depot, t / 3);
    set(&mut c, B::Barracks, 1 + t / 3);
    set(&mut c, B::Shipyard, (t + 1) / 3);
    set(&mut c, B::Turret, t / 2 + extra);
    set(&mut c, B::Battery, (t - 1) / 3 + extra);
    set(&mut c, B::Shield, (t - 3) / 2);
    set(&mut c, B::Bastion, (t - 4) / 2 + extra);
    set(&mut c, B::Special, (t >= 4) as i32);
    let budget = 50.0 * 1.5f64.powi(t) * if capital { 1.5 } else { 1.0 };
    c.design = compose(owner, budget, tier, false);
    c.force = c.design;
    c.design_stock = scaled(&[340.0, 240.0, 100.0, 170.0], 1.42f64.powi(t) * if capital { 1.6 } else { 1.0 });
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
                while g.build(home, b).is_err() {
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
    }

    #[test]
    fn saving_and_loading_keeps_the_game() {
        let mut g = Game::new(5);
        let home = g.map.home;
        g.build(home, B::Mine).unwrap();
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
        let order = [B::Mine, B::Biodome, B::Reactor, B::Barracks, B::Mine, B::Shipyard, B::Skimmer, B::Biodome, B::Command, B::Turret, B::Mine, B::Barracks, B::Shipyard, B::Depot, B::Reactor, B::Command];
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
            if next < order.len() && g.build(home, order[next]).is_ok() {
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
        assert!(raided < 300.0, "first raid at {raided:.0} s");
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
}
