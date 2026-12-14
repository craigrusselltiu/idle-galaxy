//! How a battle goes. Each side is a set of stacks (a kind of unit or gun and the health left
//! in it). Every step each stack spreads its fire over what it can hit, weighted toward what
//! it is good against. First the fight in orbit, then the landing.

use crate::data::*;
use crate::game::{Battle, Event, Game, Mission, Outcome, Phase};

/// Scales all damage: battles last long enough to watch.
const PACE: f64 = 0.3;
/// Seconds a battle may run before the attacker gives up.
const LIMIT: f64 = 240.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Who {
    Unit(U),
    Turret,
    Battery,
    Bastion,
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
}

impl Stack {
    fn count(&self) -> f64 {
        (self.hp / self.each).ceil().max(0.0)
    }
}

fn unit(u: U, hp: f64, shielded: bool) -> Stack {
    let d = u.def();
    Stack { who: Who::Unit(u), hp, each: d.hp, dmg: d.dmg, class: d.class, bonus: d.bonus, shielded }
}

fn gun(who: Who, hp: f64, def: &DefenseDef, class: Class) -> Stack {
    Stack { who, hp, each: def.hp, dmg: def.dmg, class, bonus: def.bonus, shielded: class == Class::Structure }
}

/// Whether `a` can fire on `t` in this phase. `a_atk` says `a` is the attacker's.
fn can_hit(a: &Stack, t: &Stack, a_atk: bool, phase: Phase) -> bool {
    let ground = |s: &Stack| matches!(s.who, Who::Unit(u) if u.def().ground);
    let ship = |s: &Stack| matches!(s.who, Who::Unit(u) if !u.def().ground);
    let bombard = matches!(a.who, Who::Unit(u) if u.def().bombard);
    match (phase, a_atk) {
        // In orbit: ships fight ships and bastions; only bombers reach the batteries below.
        (Phase::Space, true) => ship(a) && (ship(t) || t.who == Who::Bastion || (t.who == Who::Battery && bombard)),
        (Phase::Space, false) => !ground(a) && a.who != Who::Turret && ship(t),
        // On the ground: troops fight troops and guns; bombers support; batteries still fire up.
        (Phase::Ground, true) => (ground(a) && (ground(t) || matches!(t.who, Who::Turret | Who::Battery))) || (bombard && matches!(t.who, Who::Turret | Who::Battery)),
        (Phase::Ground, false) => match a.who {
            Who::Battery => ship(t),
            Who::Turret => ground(t),
            Who::Unit(_) => ground(a) && ground(t),
            Who::Bastion => false,
        },
    }
}

/// Damage each of `targets` takes from `from` in `dt` seconds.
fn volley(from: &[Stack], targets: &[Stack], from_atk: bool, phase: Phase, dt: f64) -> Vec<f64> {
    let mut taken = vec![0.0; targets.len()];
    for a in from {
        let n = a.count();
        if n <= 0.0 || a.dmg <= 0.0 {
            continue;
        }
        // Orbital support fire is thinner than a ship-to-ship broadside.
        let support = if phase == Phase::Ground && from_atk && matches!(a.who, Who::Unit(u) if !u.def().ground) { 0.4 } else { 1.0 };
        let weight = |t: &Stack| if t.hp > 0.0 && can_hit(a, t, from_atk, phase) { t.hp.sqrt() * if t.class == a.bonus.0 { a.bonus.1 * 1.5 } else { 1.0 } } else { 0.0 };
        let total: f64 = targets.iter().map(weight).sum();
        if total <= 0.0 {
            continue;
        }
        for (i, t) in targets.iter().enumerate() {
            let w = weight(t);
            if w > 0.0 {
                let mult = if t.class == a.bonus.0 { a.bonus.1 } else { 1.0 };
                taken[i] += n * a.dmg * mult * support * PACE * dt * w / total;
            }
        }
    }
    taken
}

fn stacks(b: &Battle) -> (Vec<Stack>, Vec<Stack>) {
    let atk = UNITS.iter().filter(|u| b.atk_hp[**u as usize] > 0.0).map(|&u| unit(u, b.atk_hp[u as usize], false)).collect();
    let mut def: Vec<Stack> = UNITS.iter().filter(|u| b.def_hp[**u as usize] > 0.0).map(|&u| unit(u, b.def_hp[u as usize], u.def().ground)).collect();
    def.push(gun(Who::Turret, b.structs[0], &TURRET, Class::Structure));
    def.push(gun(Who::Battery, b.structs[1], &BATTERY, Class::Structure));
    def.push(gun(Who::Bastion, b.structs[2], &BASTION, Class::Station));
    (atk, def)
}

/// Moves battle `index` on. `Some` when it is over.
pub fn step(g: &mut Game, index: usize, dt: f64) -> Option<Outcome> {
    let mission = g.fleets.iter().find(|f| f.id == g.battles[index].fleet).map_or(Mission::Raid, |f| f.mission);
    let b = &mut g.battles[index];
    b.t += dt;
    let at = b.at;
    let (mut atk, mut def) = stacks(b);
    let hit_def = volley(&atk, &def, true, b.phase, dt);
    let hit_atk = volley(&def, &atk, false, b.phase, dt);

    // The shield takes what is aimed under it first.
    let aimed: f64 = def.iter().zip(&hit_def).filter(|(s, _)| s.shielded).map(|(_, d)| d).sum();
    let soaked = aimed.min(b.shield);
    b.shield -= soaked;
    let through = if aimed > 0.0 { 1.0 - soaked / aimed } else { 1.0 };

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
            Who::Turret => {
                b.structs[0] = s.hp;
                (None, Some(B::Turret))
            }
            Who::Battery => {
                b.structs[1] = s.hp;
                (None, Some(B::Battery))
            }
            Who::Bastion => {
                b.structs[2] = s.hp;
                (None, Some(B::Bastion))
            }
        };
        for _ in 0..lost {
            fell.push(Event::Fell { at, attacker: false, unit, structure });
        }
    }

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
                } else if !alive(&b.def_hp, false) && b.structs[2] <= 0.0 {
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
                } else if !alive(&b.def_hp, true) && b.structs[0] <= 0.0 && b.structs[1] <= 0.0 {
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

    fn fight(atk: &[(U, u32)], def: &[(U, u32)], guns: [u8; 4], mission: Mission) -> (Outcome, Game, Pid) {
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
            for (b, l) in [B::Turret, B::Battery, B::Shield, B::Bastion].into_iter().zip(guns) {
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

    #[test]
    fn a_strong_landing_takes_the_world() {
        let (outcome, g, target) = fight(&[(U::Trooper, 24), (U::Hauler, 2), (U::Dart, 6)], &[(U::Trooper, 4), (U::Dart, 2)], [0; 4], Mission::Invade);
        assert_eq!(outcome, Outcome::Conquered);
        let c = g.colony(target).unwrap();
        assert_eq!(c.owner, PLAYER);
        assert!(c.force[U::Trooper as usize] > 10, "most of the landing party lives");
    }

    #[test]
    fn a_weak_raid_is_beaten_off_and_a_raid_brings_loot_home() {
        let (outcome, ..) = fight(&[(U::Trooper, 3), (U::Hauler, 1)], &[(U::Walker, 6)], [2, 0, 0, 0], Mission::Raid);
        assert!(matches!(outcome, Outcome::Repelled | Outcome::Destroyed), "{outcome:?}");
        let (outcome, mut g, _) = fight(&[(U::Trooper, 20), (U::Hauler, 2), (U::Dart, 4)], &[(U::Trooper, 3)], [0; 4], Mission::Raid);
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
        let (a, ..) = fight(&[(U::Lancer, 20), (U::Hauler, 2)], &[(U::Walker, 5)], [0; 4], Mission::Raid);
        let (b, ..) = fight(&[(U::Trooper, 22), (U::Hauler, 2)], &[(U::Walker, 5)], [0; 4], Mission::Raid);
        assert_eq!(a, Outcome::Raided);
        assert!(matches!(b, Outcome::Repelled | Outcome::Destroyed), "{b:?}");
    }

    #[test]
    fn defenses_do_their_jobs() {
        // A bastion stops fighters; bombers break it. A shield buys the garrison time.
        let (a, ..) = fight(&[(U::Dart, 8)], &[], [0, 0, 0, 1], Mission::Raid);
        assert_eq!(a, Outcome::Destroyed);
        let (b, ..) = fight(&[(U::Bomber, 8), (U::Dart, 4)], &[], [0, 0, 0, 1], Mission::Raid);
        assert_eq!(b, Outcome::Struck);
        let (c, ..) = fight(&[(U::Trooper, 22), (U::Hauler, 2)], &[(U::Trooper, 8)], [1, 0, 0, 0], Mission::Raid);
        let (d, ..) = fight(&[(U::Trooper, 22), (U::Hauler, 2)], &[(U::Trooper, 8)], [1, 0, 2, 0], Mission::Raid);
        assert_eq!(c, Outcome::Raided);
        assert!(matches!(d, Outcome::Repelled | Outcome::Destroyed), "{d:?}");
    }
}
