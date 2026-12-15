//! The home cluster: the few dozen star systems a game is played over, charted from the
//! universe's stars by the game's seed. The same seed charts the same cluster, so a saved game
//! keeps only the seed and names places by their index here.

use crate::data::{DRIFTERS, GAS_GIANT, TERRAN, TRADERS};
use galaxy_core::hash::{hash, Rng};
use galaxy_core::star::{sector_of, sector_stars, Star, StarClass, StarId};
use galaxy_core::system::{self, PlanetKind};
use galaxy_core::terrain;
use galaxy_core::units::M_PER_LY;
use galaxy_core::UNIVERSE_SEED;
use glam::DVec3;
use serde::{Deserialize, Serialize};

/// A planet of the cluster: a system's index and the planet's.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct Pid {
    pub sys: u16,
    pub planet: u8,
}

impl Pid {
    pub fn new(sys: usize, planet: usize) -> Pid {
        Pid { sys: sys as u16, planet: planet as u8 }
    }
}

#[derive(Clone, Debug)]
pub struct PlanetInfo {
    pub kind: u8,
    pub name: String,
    /// What its ground is made from, as the planet shader is told.
    pub seed: u32,
    pub sea: f32,
    /// Where a colony stands unless its founder chose: a direction in the planet's frame.
    pub site: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct SysInfo {
    pub star: StarId,
    pub name: String,
    /// Light years from the home star.
    pub pos: [f64; 3],
    pub planets: Vec<PlanetInfo>,
    /// Who holds it when a game starts: a faction, the Drifters, or nobody.
    pub owner: Option<u8>,
    pub capital: bool,
    /// How strong its holders are, 1 to 8.
    pub tier: u8,
}

#[derive(Clone, Debug, Default)]
pub struct Map {
    pub seed: u64,
    /// Nearest to home first; the first is home.
    pub systems: Vec<SysInfo>,
    pub home: Pid,
}

const WANTED: usize = 30;
const SPACING_LY: f64 = 6.5;

fn kind_of(k: PlanetKind) -> u8 {
    k.index() as u8
}

/// A star worth founding a civilisation on: calm, with a terran world among several.
fn homely(star: &Star) -> Option<usize> {
    if !matches!(star.class, StarClass::G | StarClass::K | StarClass::F) {
        return None;
    }
    let sys = system::generate(UNIVERSE_SEED, star);
    if sys.planets.len() < 4 {
        return None;
    }
    sys.planets.iter().position(|p| p.kind == PlanetKind::Terran)
}

impl Map {
    pub fn build(seed: u64) -> Map {
        let mut rng = Rng::new(hash(seed, &[0x1D1E]));
        // Somewhere in the disc, between the bar and the rim.
        let angle = rng.range(0.0, std::f64::consts::TAU);
        let radius = rng.range(16.0, 30.0);
        let around = sector_of(DVec3::new(radius * angle.cos(), 0.0, radius * angle.sin()));
        let (home_star, home_planet) = find_home(around);
        let home_pos = home_star.pos_kly;

        // Its neighbours in a thin slab, so the cluster reads as a map: the nearest first.
        let centre = sector_of(home_pos);
        let mut near: Vec<(f64, Star)> = Vec::new();
        for dx in -2..=2 {
            for dy in -1..=1 {
                for dz in -2..=2 {
                    for star in sector_stars(UNIVERSE_SEED, [centre[0] + dx, centre[1] + dy, centre[2] + dz]) {
                        if star.id == home_star.id || matches!(star.class, StarClass::BlackHole | StarClass::Neutron | StarClass::O) {
                            continue;
                        }
                        let d = (star.pos_kly - home_pos) * 1000.0;
                        if d.y.abs() > 14.0 || d.length() > 120.0 {
                            continue;
                        }
                        near.push((d.length(), star));
                    }
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut systems = vec![info(&home_star, home_pos)];
        for (_, star) in &near {
            if systems.len() >= WANTED {
                break;
            }
            let s = info(star, home_pos);
            if s.planets.len() < 2 {
                continue;
            }
            let p = DVec3::from_array(s.pos);
            if systems.iter().any(|o| (DVec3::from_array(o.pos) - p).length() < SPACING_LY) {
                continue;
            }
            systems.push(s);
        }
        assign(&mut systems, seed);
        Map { seed, systems, home: Pid::new(0, home_planet) }
    }

    pub fn planet(&self, p: Pid) -> Option<&PlanetInfo> {
        self.systems.get(p.sys as usize)?.planets.get(p.planet as usize)
    }

    pub fn kind(&self, p: Pid) -> u8 {
        self.planet(p).map_or(TERRAN, |i| i.kind)
    }

    /// Whether the ground at `spot` (a direction in the planet's frame) on world `p` will bear
    /// a building.
    pub fn bears(&self, p: Pid, spot: [f32; 3]) -> bool {
        self.planet(p).is_some_and(|i| terrain::bears(i.kind, i.seed, i.sea, glam::Vec3::from(spot).normalize_or(glam::Vec3::Y)))
    }

    pub fn planet_name(&self, p: Pid) -> &str {
        self.planet(p).map_or("", |i| i.name.as_str())
    }

    /// Light years between two systems.
    pub fn distance(&self, a: u16, b: u16) -> f64 {
        match (self.systems.get(a as usize), self.systems.get(b as usize)) {
            (Some(a), Some(b)) => (DVec3::from_array(a.pos) - DVec3::from_array(b.pos)).length(),
            _ => 0.0,
        }
    }

    pub fn find(&self, star: StarId) -> Option<usize> {
        self.systems.iter().position(|s| s.star == star)
    }
}

fn find_home(around: [i32; 3]) -> (Star, usize) {
    // Rings of sectors outward until one holds a homely star; the disc is full of them.
    for ring in 0i32..40 {
        for dx in -ring..=ring {
            for dz in -ring..=ring {
                if dx.abs().max(dz.abs()) != ring {
                    continue;
                }
                for star in sector_stars(UNIVERSE_SEED, [around[0] + dx, 0, around[2] + dz]) {
                    if let Some(planet) = homely(&star) {
                        return (star, planet);
                    }
                }
            }
        }
    }
    unreachable!("the galaxy has a star with a terran world")
}

fn info(star: &Star, home: DVec3) -> SysInfo {
    let sys = system::generate(UNIVERSE_SEED, star);
    let d = (star.pos_kly - home) * 1000.0;
    SysInfo {
        star: star.id,
        name: star.name.clone(),
        pos: d.to_array(),
        planets: sys
            .planets
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let (kind, seed) = (kind_of(p.kind), terrain::shader_seed(p.seed));
                let site = terrain::find(kind, seed, p.sea, sys.site(i).as_vec3()).to_array();
                PlanetInfo { kind, name: p.name.clone(), seed, sea: p.sea, site }
            })
            .collect(),
        owner: None,
        capital: false,
        tier: 0,
    }
}

/// Who starts where. The four nearest systems are easy ground: two empty, two Drifter camps.
/// Three capitals sit far out and far apart, and each rules the systems nearest it.
fn assign(systems: &mut [SysInfo], seed: u64) {
    let n = systems.len();
    if n < 8 {
        for (i, s) in systems.iter_mut().enumerate().skip(1) {
            s.owner = (i % 2 == 0).then_some(DRIFTERS);
            s.tier = 1 + (i / 2) as u8;
        }
        return;
    }
    let pos = |s: &SysInfo| DVec3::from_array(s.pos);
    let far = pos(&systems[n - 1]).length().max(1.0);
    // Capitals: among the outer half, each as far from home and from the others as it can be.
    let mut capitals: Vec<usize> = Vec::new();
    for _ in 0..3 {
        let best = (n / 2..n)
            .filter(|i| !capitals.contains(i))
            .max_by(|&a, &b| {
                let score = |i: usize| {
                    let p = pos(&systems[i]);
                    let apart = capitals.iter().map(|&c| (pos(&systems[c]) - p).length()).fold(far * 2.0, f64::min);
                    apart.min(p.length() * 1.5)
                };
                score(a).total_cmp(&score(b))
            });
        if let Some(b) = best {
            capitals.push(b);
        }
    }
    let near = pos(&systems[5.min(n - 1)]).length();
    for i in 1..n {
        let p = pos(&systems[i]);
        if let Some(c) = capitals.iter().position(|&c| c == i) {
            systems[i].owner = Some(c as u8 + 1);
            systems[i].capital = true;
            systems[i].tier = 8;
            continue;
        }
        if i <= 4 {
            // A camp to raid and a port to trade with, both close by.
            systems[i].owner = match i {
                2 => Some(DRIFTERS),
                4 => Some(TRADERS),
                _ => None,
            };
            systems[i].tier = if i == 2 { 1 } else { 2 };
            continue;
        }
        let roll = hash(seed, &[i as u64, 0xFAC7]) % 100;
        if roll < 22 {
            continue;
        }
        if roll < 36 {
            systems[i].owner = Some(if roll % 2 == 0 { DRIFTERS } else { TRADERS });
            systems[i].tier = 2 + (roll % 2) as u8;
            continue;
        }
        let nearest = (0..capitals.len()).min_by(|&a, &b| (pos(&systems[capitals[a]]) - p).length().total_cmp(&(pos(&systems[capitals[b]]) - p).length())).unwrap_or(0);
        systems[i].owner = Some(nearest as u8 + 1);
        let out = ((p.length() - near) / (far - near).max(1.0)).clamp(0.0, 1.0);
        systems[i].tier = (3.0 + out * 4.0).round() as u8;
    }
}

/// Which planets of a held system carry colonies: the capital world and up to two more.
pub fn held_planets(sys: &SysInfo, index: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..sys.planets.len()).collect();
    order.sort_by_key(|&p| {
        // Rocky worlds before giants, then by a seeded shuffle.
        let giant = sys.planets[p].kind >= GAS_GIANT;
        (giant, hash(seed, &[index as u64, p as u64, 0x501D]))
    });
    let count = if sys.capital { 3 } else if sys.tier >= 5 { 2 } else { 1 };
    order.truncate(count.min(sys.planets.len()));
    order
}

pub fn metres(ly: f64) -> f64 {
    ly * M_PER_LY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_game_starts_on_a_terran_world_among_neighbours() {
        for seed in 0..12u64 {
            let map = Map::build(seed);
            assert_eq!(map.kind(map.home), TERRAN, "seed {seed}");
            assert!(map.systems.len() >= 16, "seed {seed}: {} systems", map.systems.len());
            assert_eq!(map.systems.iter().filter(|s| s.capital).count(), 3, "seed {seed}");
            assert!(map.systems[0].owner.is_none());
            // Something weak to raid and somewhere empty to settle, both close by.
            assert!(map.systems[1..5].iter().any(|s| s.owner == Some(DRIFTERS)));
            assert!(map.systems[1..5].iter().any(|s| s.owner == Some(TRADERS)));
            assert!(map.bears(map.home, map.planet(map.home).unwrap().site), "seed {seed}: home stands on land");
            assert!(map.systems[1..5].iter().any(|s| s.owner.is_none()));
        }
    }

    #[test]
    fn the_same_seed_charts_the_same_cluster() {
        let (a, b) = (Map::build(77), Map::build(77));
        assert_eq!(a.systems.len(), b.systems.len());
        for (x, y) in a.systems.iter().zip(&b.systems) {
            assert_eq!((x.star, x.owner, x.tier), (y.star, y.owner, y.tier));
        }
        assert_ne!(Map::build(78).systems[0].star, a.systems[0].star);
    }
}
