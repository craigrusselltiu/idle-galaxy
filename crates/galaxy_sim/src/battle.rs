//! How a battle goes. Each side is a set of stacks (a kind of unit or tower and the health left
//! in it). Every step each stack spreads its fire over what it can hit, weighted toward what
//! it is good against; then healers mend. First the fight in orbit, then the landing.

use crate::data::*;
use crate::game::{Battle, Event, Game, Mission, Outcome, Phase};

/// Scales all damage and mending: battles last long enough to watch.
const PACE: f64 = 0.3;
/// Seconds a battle may run before the attacker gives up.
const LIMIT: f64 = 240.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Who {
    Unit(U),
    Tower(usize),
}

#[derive(Clone, Copy)]
struct Stack {
    who: Who,
    hp: f64,
    each: f64,
    dmg: f64,
    class: Class,
    bonus: (Class, f64),
    /// Under the colony's shield.
    shielded: bool,
    does: Trait,
}

impl Stack {
    fn count(&self) -> f64 {
        (self.hp / self.each).ceil().max(0.0)
    }

    fn ground(&self) -> bool {
        matches!(self.who, Who::Unit(u) if u.def().ground)
    }

    fn ship(&self) -> bool {
        matches!(self.who, Who::Unit(u) if !u.def().ground)
    }

    /// A tower on the surface: every one but the Bastion.
    fn emplaced(&self) -> bool {
        matches!(self.who, Who::Tower(d) if d != BASTION)
    }
}

fn unit(u: U, hp: f64, shielded: bool) -> Stack {
    let d = u.def();
    Stack { who: Who::Unit(u), hp, each: d.hp, dmg: d.dmg, class: d.class, bonus: d.bonus, shielded, does: d.does }
}

fn tower(d: usize, hp: f64) -> Stack {
    let t = &TOWERS[d];
    let class = if d == BASTION { Class::Station } else { Class::Structure };
    Stack { who: Who::Tower(d), hp, each: t.hp, dmg: t.dmg, class, bonus: t.bonus, shielded: d != BASTION, does: if d == ARC { Trait::Splash } else { Trait::None } }
}

/// Whether `a` can fire on `t` in this phase, `time` seconds in. `a_atk` says `a` is the
/// attacker's.
fn can_hit(a: &Stack, t: &Stack, a_atk: bool, phase: Phase, time: f64) -> bool {
    if matches!(t.does, Trait::Stealth(secs) if time < secs) {
        return false;
    }
    let bombard = matches!(a.who, Who::Unit(u) if u.def().bombard);
    let big = t.ship() && t.class == Class::Heavy;
    match (phase, a_atk, a.who) {
        // In orbit: ships fight ships and the Bastion; bombers reach the guns that fire up.
        (Phase::Space, true, _) => a.ship() && (t.ship() || t.who == Who::Tower(BASTION) || (bombard && matches!(t.who, Who::Tower(BATTERY | RAIL)))),
        (Phase::Space, false, Who::Unit(_)) => a.ship() && t.ship(),
        (Phase::Space, false, Who::Tower(BASTION | BATTERY)) => t.ship(),
        (_, false, Who::Tower(RAIL)) => big || (phase == Phase::Ground && t.ground() && t.class == Class::Armor),
        (Phase::Space, false, Who::Tower(_)) => false,
        // On the ground: troops fight troops and towers; bombers support; batteries still fire up.
        (Phase::Ground, true, _) => (a.ground() && (t.ground() || t.emplaced())) || (bombard && t.emplaced()),
        (Phase::Ground, false, Who::Unit(_)) => a.ground() && t.ground(),
        (Phase::Ground, false, Who::Tower(BATTERY)) => t.ship(),
        (Phase::Ground, false, Who::Tower(TURRET)) => t.ground() && t.does != Trait::Outrange,
        (Phase::Ground, false, Who::Tower(ARC)) => t.ground(),
        (Phase::Ground, false, Who::Tower(_)) => false,
    }
}

/// Damage each of `targets` takes from `from` in `dt` seconds. `weaken` scales what each of
/// `from` deals.
fn volley(from: &[Stack], targets: &[Stack], from_atk: bool, phase: Phase, dt: f64, time: f64, weaken: impl Fn(&Stack) -> f64) -> Vec<f64> {
    let mut taken = vec![0.0; targets.len()];
    for a in from {
        let n = a.count();
        if n <= 0.0 || a.dmg <= 0.0 {
            continue;
        }
        // Orbital support fire is thinner than a ship-to-ship broadside.
        let support = if phase == Phase::Ground && from_atk && a.ship() { 0.4 } else { 1.0 };
        let good = |t: &Stack| t.class == a.bonus.0 || (a.who == Who::Tower(RAIL) && t.class == Class::Heavy);
        let weight = |t: &Stack| {
            if t.hp <= 0.0 || !can_hit(a, t, from_atk, phase, time) {
                return 0.0;
            }
            t.hp.sqrt() * if good(t) { a.bonus.1 * 1.5 } else { 1.0 } * if t.does == Trait::Guard { 4.0 } else { 1.0 }
        };
        let total: f64 = targets.iter().map(weight).sum();
        if total <= 0.0 {
            continue;
        }
        let power = n * a.dmg * support * weaken(a) * PACE * dt;
        for (i, t) in targets.iter().enumerate() {
            let w = weight(t);
            if w > 0.0 {
                // Splash lands on everything in full; other fire is shared out.
                taken[i] += power * if good(t) { a.bonus.1 } else { 1.0 } * if a.does == Trait::Splash { 1.0 } else { w / total };
            }
        }
    }
    taken
}

fn stacks(b: &Battle) -> (Vec<Stack>, Vec<Stack>) {
    let atk = UNITS.iter().filter(|u| b.atk_hp[**u as usize] > 0.0).map(|&u| unit(u, b.atk_hp[u as usize], false)).collect();
    let mut def: Vec<Stack> = UNITS.iter().filter(|u| b.def_hp[**u as usize] > 0.0).map(|&u| unit(u, b.def_hp[u as usize], u.def().ground)).collect();
    def.extend((0..N_D).map(|d| tower(d, b.structs[d])));
    (atk, def)
}

/// Shares `pool` of health among the wounded of `hp` (those alive and below `full`), most to
/// the worst hurt.
fn mend(hp: &mut [f64], full: &[f64], pool: f64) {
    let missing: Vec<f64> = (0..hp.len()).map(|i| if hp[i] > 0.0 { (full[i] - hp[i]).max(0.0) } else { 0.0 }).collect();
    let total: f64 = missing.iter().sum();
    if pool <= 0.0 || total <= 0.0 {
        return;
    }
    for i in 0..hp.len() {
        hp[i] += missing[i] * (pool / total).min(1.0);
    }
}

/// Moves battle `index` on. `Some` when it is over.
pub fn step(g: &mut Game, index: usize, dt: f64) -> Option<Outcome> {
    let mission = g.fleets.iter().find(|f| f.id == g.battles[index].fleet).map_or(Mission::Raid, |f| f.mission);
    let b = &mut g.battles[index];
    b.t += dt;
    let (at, time, phase) = (b.at, b.t, b.phase);
    let (mut atk, mut def) = stacks(b);
    let levels: [f64; N_D] = std::array::from_fn(|d| (b.structs[d] / TOWERS[d].hp).ceil().max(0.0));
    let level = |d: usize| levels[d];

    // Frost Towers numb the landing party; a Jammer blinds the towers.
    let frost = if phase == Phase::Ground { 1.0 - (level(FROST) * FROST_PER_LEVEL).min(FROST_MOST) } else { 1.0 };
    let jam = atk.iter().filter_map(|s| if let Trait::Jam(k) = s.does { Some(k) } else { None }).fold(1.0, f64::min);
    let hit_def = volley(&atk, &def, true, phase, dt, time, |a| if a.ground() { frost } else { 1.0 });
    let hit_atk = volley(&def, &atk, false, phase, dt, time, |a| if matches!(a.who, Who::Tower(_)) { jam } else { 1.0 });

    // The shield takes what is aimed under it first, and Sappers tear at it besides.
    let aimed: f64 = def.iter().zip(&hit_def).filter(|(s, _)| s.shielded).map(|(_, d)| d).sum();
    let soaked = aimed.min(b.shield);
    b.shield -= soaked;
    let through = if aimed > 0.0 { 1.0 - soaked / aimed } else { 1.0 };
    if phase == Phase::Ground {
        let breach: f64 = atk.iter().map(|s| if let Trait::Breach(k) = s.does { s.count() * s.dmg * (k - 1.0) * PACE * dt } else { 0.0 }).sum();
        b.shield = (b.shield - breach).max(0.0);
    }

    let mut fell = Vec::new();
    for (s, d) in atk.iter_mut().zip(&hit_atk) {
        let before = s.count();
        s.hp = (s.hp - d).max(0.0);
        if let Who::Unit(u) = s.who {
            b.atk_hp[u as usize] = s.hp;
            for _ in 0..((before - s.count()) as u32).min(4) {
                fell.push(Event::Fell { at, attacker: true, unit: Some(u), structure: None });
            }
        }
    }
    for (s, d) in def.iter_mut().zip(&hit_def) {
        let before = s.count();
        s.hp = (s.hp - d * if s.shielded { through } else { 1.0 }).max(0.0);
        let lost = ((before - s.count()) as u32).min(4);
        let (unit, structure) = match s.who {
            Who::Unit(u) => {
                b.def_hp[u as usize] = s.hp;
                (Some(u), None)
            }
            Who::Tower(d) => {
                b.structs[d] = s.hp;
                (None, Some(TOWERS[d].b))
            }
        };
        for _ in 0..lost {
            fell.push(Event::Fell { at, attacker: false, unit, structure });
        }
    }

    // Mending: Medics on the ground, Carriers in orbit, the Repair Bay for the garrison and
    // its towers. Nothing brings back more than a side came with.
    let full = |start: &Force| -> Vec<f64> { UNITS.iter().map(|&u| start[u as usize] as f64 * u.def().hp).collect() };
    let pool = |hp: &[f64; N_U], ground: bool| -> f64 {
        UNITS
            .iter()
            .map(|&u| match u.def().does {
                Trait::Heal(k) if ground && phase == Phase::Ground => (hp[u as usize] / u.def().hp).ceil() * k,
                Trait::Mend(k) if !ground && phase == Phase::Space => (hp[u as usize] / u.def().hp).ceil() * k,
                _ => 0.0,
            })
            .sum::<f64>()
            * PACE
            * dt
    };
    for ground in [true, false] {
        for (hp, start, extra) in [(&mut b.atk_hp, &b.atk_start, 0.0), (&mut b.def_hp, &b.def_start, if ground { level(REPAIR) * REPAIR_PER_LEVEL * PACE * dt } else { 0.0 })] {
            let mut caps = full(start);
            // Only the troops, or only the ships, of this pass can be mended in it.
            for &u in UNITS.iter().filter(|u| u.def().ground != ground) {
                caps[u as usize] = 0.0;
            }
            let share = pool(hp, ground) + extra;
            mend(hp, &caps, share);
        }
    }
    let repair = level(REPAIR) * REPAIR_PER_LEVEL * PACE * dt;
    let mut caps = b.structs_start;
    caps[REPAIR] = 0.0;
    mend(&mut b.structs, &caps, repair);

    let alive = |hp: &[f64; N_U], ground: bool| UNITS.iter().any(|u| u.def().ground == ground && hp[*u as usize] > 0.0);
    let (ships, troops) = (alive(&b.atk_hp, false), alive(&b.atk_hp, true));
    let result = if b.retreat && ships {
        Some(Outcome::Withdrew)
    } else if b.t > LIMIT {
        Some(if ships { Outcome::Repelled } else { Outcome::Destroyed })
    } else {
        match b.phase {
            Phase::Space => {
                if !ships {
                    Some(Outcome::Destroyed)
                } else if !alive(&b.def_hp, false) && b.structs[BASTION] <= 0.0 {
                    if troops {
                        // Troops ride down in what is left of the transports.
                        let mut room = UNITS.iter().map(|&u| (b.atk_hp[u as usize] / u.def().hp).ceil() as u32 * u.def().carry).sum::<u32>();
                        for &u in UNITS.iter().filter(|u| u.def().ground) {
                            let n = (b.atk_hp[u as usize] / u.def().hp).ceil() as u32;
                            let landed = n.min(room);
                            room -= landed;
                            b.atk_hp[u as usize] = b.atk_hp[u as usize].min(landed as f64 * u.def().hp);
                        }
                        b.phase = Phase::Ground;
                        fell.push(Event::Landing { at });
                        None
                    } else {
                        Some(Outcome::Struck)
                    }
                } else {
                    None
                }
            }
            Phase::Ground => {
                if !troops {
                    Some(if ships { Outcome::Repelled } else { Outcome::Destroyed })
                } else if !alive(&b.def_hp, true) && (0..N_D).all(|d| d == BASTION || b.structs[d] <= 0.0) {
                    Some(if mission == Mission::Invade { Outcome::Conquered } else { Outcome::Raided })
                } else {
                    None
                }
            }
        }
    };
    g.events.extend(fell);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Pid;

    fn fight(atk: &[(U, u32)], def: &[(U, u32)], guns: &[(B, u8)], mission: Mission) -> (Outcome, Game, Pid) {
        let mut g = Game::new(2);
        g.raid_at = f64::MAX;
        let home = g.map.home;
        let target = g.colonies.iter().find(|c| c.owner == DRIFTERS).unwrap().id;
        let mut force = NO_FORCE;
        for &(u, n) in atk {
            force[u as usize] = n;
        }
        g.colonies[0].force = force;
        {
            let c = g.colonies.iter_mut().find(|c| c.id == target).unwrap();
            c.force = NO_FORCE;
            c.design = NO_FORCE;
            for &(u, n) in def {
                c.force[u as usize] = n;
            }
            for d in 0..N_D {
                c.levels[TOWERS[d].b as usize] = 0;
            }
            c.levels[B::Shield as usize] = 0;
            for &(b, l) in guns {
                c.levels[b as usize] = l;
            }
            c.shield = c.shield_max();
        }
        g.launch(home, target, force, mission).unwrap();
        for _ in 0..40_000 {
            g.tick(0.25);
            let ended = g.events.drain(..).find_map(|e| match e {
                Event::BattleEnded { outcome, .. } => Some(outcome),
                _ => None,
            });
            if let Some(outcome) = ended {
                return (outcome, g, target);
            }
        }
        panic!("the battle never ended");
    }

    fn lost(o: Outcome) -> bool {
        matches!(o, Outcome::Repelled | Outcome::Destroyed)
    }

    #[test]
    fn a_strong_landing_takes_the_world() {
        let (outcome, g, target) = fight(&[(U::Trooper, 24), (U::Hauler, 2), (U::Dart, 6)], &[(U::Trooper, 4), (U::Dart, 2)], &[], Mission::Invade);
        assert_eq!(outcome, Outcome::Conquered);
        let c = g.colony(target).unwrap();
        assert_eq!(c.owner, PLAYER);
        assert!(c.force[U::Trooper as usize] > 10, "most of the landing party lives");
    }

    #[test]
    fn a_weak_raid_is_beaten_off_and_a_raid_brings_loot_home() {
        let (outcome, ..) = fight(&[(U::Trooper, 3), (U::Hauler, 1)], &[(U::Walker, 6)], &[(B::Turret, 2)], Mission::Raid);
        assert!(lost(outcome), "{outcome:?}");
        let (outcome, mut g, _) = fight(&[(U::Trooper, 20), (U::Hauler, 2), (U::Dart, 4)], &[(U::Trooper, 3)], &[], Mission::Raid);
        assert_eq!(outcome, Outcome::Raided);
        let before = g.bank;
        for _ in 0..2000 {
            g.tick(0.25);
        }
        assert!(g.bank[ORE] > before[ORE] + 100.0, "the haul reached the bank");
        assert!(g.fleets.is_empty());
    }

    #[test]
    fn counters_matter() {
        // Lancers beat the armor that beats troopers, at equal cost in power.
        let (a, ..) = fight(&[(U::Lancer, 20), (U::Hauler, 2)], &[(U::Walker, 5)], &[], Mission::Raid);
        let (b, ..) = fight(&[(U::Trooper, 22), (U::Hauler, 2)], &[(U::Walker, 5)], &[], Mission::Raid);
        assert_eq!(a, Outcome::Raided);
        assert!(lost(b), "{b:?}");
    }

    #[test]
    fn defenses_do_their_jobs() {
        // A bastion stops fighters; bombers break it. A shield buys the garrison time.
        let (a, ..) = fight(&[(U::Dart, 8)], &[], &[(B::Bastion, 1)], Mission::Raid);
        assert_eq!(a, Outcome::Destroyed);
        let (b, ..) = fight(&[(U::Bomber, 8), (U::Dart, 4)], &[], &[(B::Bastion, 1)], Mission::Raid);
        assert_eq!(b, Outcome::Struck);
        let (c, ..) = fight(&[(U::Trooper, 22), (U::Hauler, 2)], &[(U::Trooper, 8)], &[(B::Turret, 1)], Mission::Raid);
        let (d, ..) = fight(&[(U::Trooper, 22), (U::Hauler, 2)], &[(U::Trooper, 8)], &[(B::Turret, 1), (B::Shield, 2)], Mission::Raid);
        assert_eq!(c, Outcome::Raided);
        assert!(lost(d), "{d:?}");
    }

    #[test]
    fn each_tower_and_unit_does_its_own_thing() {
        let party = [(U::Trooper, 22), (U::Hauler, 2)];
        // Sappers tear down the shield that stopped the same landing above.
        let (a, ..) = fight(&[(U::Trooper, 22), (U::Sapper, 6), (U::Hauler, 3)], &[(U::Trooper, 8)], &[(B::Turret, 1), (B::Shield, 2)], Mission::Raid);
        assert_eq!(a, Outcome::Raided);
        // A Frost Tower weakens a landing that wins without it; so does a Repair Bay's mending.
        let (b, ..) = fight(&party, &[(U::Trooper, 12)], &[], Mission::Raid);
        let (c, ..) = fight(&party, &[(U::Trooper, 12)], &[(B::Frost, 4)], Mission::Raid);
        let (d, ..) = fight(&party, &[(U::Trooper, 12)], &[(B::Repair, 4)], Mission::Raid);
        assert_eq!(b, Outcome::Raided);
        assert!(lost(c), "{c:?}");
        assert!(lost(d), "{d:?}");
        // A Railgun cannot touch infantry, and stops armor.
        let (f, ..) = fight(&[(U::Trooper, 30), (U::Hauler, 3)], &[], &[(B::Rail, 3)], Mission::Raid);
        let (h, ..) = fight(&[(U::Walker, 5), (U::Hauler, 1)], &[], &[(B::Rail, 3)], Mission::Raid);
        assert_eq!(f, Outcome::Raided);
        assert!(lost(h), "{h:?}");
        // An Arc Tower's fire lands on every squad in full; a Turret's is shared out.
        let squads = [unit(U::Trooper, 340.0, false), unit(U::Lancer, 340.0, false)];
        let arc = volley(&[tower(ARC, TOWERS[ARC].hp)], &squads, false, Phase::Ground, 1.0, 0.0, |_| 1.0);
        let gun = volley(&[tower(TURRET, TOWERS[TURRET].hp)], &squads, false, Phase::Ground, 1.0, 0.0, |_| 1.0);
        assert!((arc[0] - arc[1]).abs() < 1e-9 && (arc[0] + arc[1] - 2.0 * TOWERS[ARC].dmg * 1.3 * PACE).abs() < 1e-9);
        assert!((gun[0] + gun[1] - TOWERS[TURRET].dmg * 1.6 * PACE).abs() < 1e-9);
        // Medics keep a landing party on its feet; Rangers walk past turrets.
        let (i, ..) = fight(&[(U::Trooper, 12), (U::Hauler, 2)], &[(U::Trooper, 13)], &[], Mission::Raid);
        let (j, ..) = fight(&[(U::Trooper, 12), (U::Medic, 8), (U::Hauler, 2)], &[(U::Trooper, 13)], &[], Mission::Raid);
        assert!(lost(i), "{i:?}");
        assert_eq!(j, Outcome::Raided);
        let (k, ..) = fight(&[(U::Ranger, 6), (U::Hauler, 1)], &[], &[(B::Turret, 3)], Mission::Raid);
        assert_eq!(k, Outcome::Raided);
        // A Jammer halves the Bastion's fire: fighters that died to it now break it.
        let (l, ..) = fight(&[(U::Dart, 8)], &[], &[(B::Bastion, 1)], Mission::Raid);
        let (m, ..) = fight(&[(U::Dart, 8), (U::Jammer, 2)], &[], &[(B::Bastion, 1)], Mission::Raid);
        assert_eq!(l, Outcome::Destroyed);
        assert_eq!(m, Outcome::Struck);
    }

}
