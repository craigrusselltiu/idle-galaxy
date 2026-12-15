//! Stars: where they are, sector by sector, and what each one is like.

use crate::galaxy;
use crate::hash::{hash, Rng};
use crate::names;
use crate::units::SUN_RADIUS_M;
use glam::DVec3;

/// Side of a sector cube in kly (64 light years).
pub const SECTOR_KLY: f64 = 0.064;
/// Stars per sector per unit of galaxy density.
const STARS_PER_DENSITY: f64 = 420.0;
/// No sector holds more than this many stars (the core is dense).
const MAX_PER_SECTOR: u32 = 900;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct StarId {
    pub sector: [i32; 3],
    pub index: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StarClass {
    O,
    B,
    A,
    F,
    G,
    K,
    M,
    Giant,
    WhiteDwarf,
    Neutron,
    BlackHole,
}

impl StarClass {
    pub fn label(self) -> &'static str {
        match self {
            StarClass::O => "O-type blue giant",
            StarClass::B => "B-type blue-white star",
            StarClass::A => "A-type white star",
            StarClass::F => "F-type yellow-white star",
            StarClass::G => "G-type yellow dwarf",
            StarClass::K => "K-type orange dwarf",
            StarClass::M => "M-type red dwarf",
            StarClass::Giant => "Red giant",
            StarClass::WhiteDwarf => "White dwarf",
            StarClass::Neutron => "Neutron star",
            StarClass::BlackHole => "Black hole",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Star {
    pub id: StarId,
    pub pos_kly: DVec3,
    pub class: StarClass,
    pub temp_k: f32,
    pub radius_m: f64,
    /// Luminosity in suns.
    pub lum: f64,
    /// Mass in suns.
    pub mass: f64,
    /// Linear RGB, brightest channel 1.
    pub color: [f32; 3],
    /// Brightness used to draw it as a point (compressed luminosity).
    pub bright: f32,
    pub seed: u64,
    pub name: String,
}

pub fn sector_of(kly: DVec3) -> [i32; 3] {
    let s = kly / SECTOR_KLY;
    [s.x.floor() as i32, s.y.floor() as i32, s.z.floor() as i32]
}

pub fn sector_origin(sector: [i32; 3]) -> DVec3 {
    DVec3::new(sector[0] as f64, sector[1] as f64, sector[2] as f64) * SECTOR_KLY
}

fn sector_seed(universe: u64, sector: [i32; 3]) -> u64 {
    hash(universe, &[sector[0] as u32 as u64, sector[1] as u32 as u64, sector[2] as u32 as u64, 0x5EC7])
}

/// How many stars a sector holds.
pub fn sector_count(universe: u64, sector: [i32; 3]) -> u32 {
    let c = sector_origin(sector) + DVec3::splat(SECTOR_KLY * 0.5);
    let d = galaxy::density(c.x as f32, c.y as f32, c.z as f32, universe as u32) as f64;
    let mut rng = Rng::new(sector_seed(universe, sector));
    rng.poisson(d * STARS_PER_DENSITY).min(MAX_PER_SECTOR)
}

/// Every star of a sector, in index order.
pub fn sector_stars(universe: u64, sector: [i32; 3]) -> Vec<Star> {
    let n = sector_count(universe, sector);
    (0..n).map(|index| star(universe, StarId { sector, index })).collect()
}

/// One star, generated from its id alone.
pub fn star(universe: u64, id: StarId) -> Star {
    let seed = hash(sector_seed(universe, id.sector), &[id.index as u64]);
    let mut rng = Rng::new(seed);
    let origin = sector_origin(id.sector);
    let pos_kly = origin + DVec3::new(rng.f64(), rng.f64(), rng.f64()) * SECTOR_KLY;
    // Young, hot stars crowd the arms.
    let arm = galaxy::arms(pos_kly.x as f32, pos_kly.z as f32, universe as u32) as f64;
    let roll = rng.f64();
    let hot = 1.0 + 2.5 * arm;
    let weights = [
        (StarClass::O, 0.004 * hot),
        (StarClass::B, 0.025 * hot),
        (StarClass::A, 0.05 * hot),
        (StarClass::F, 0.09),
        (StarClass::G, 0.13),
        (StarClass::K, 0.19),
        (StarClass::M, 0.40),
        (StarClass::Giant, 0.045),
        (StarClass::WhiteDwarf, 0.045),
        (StarClass::Neutron, 0.007),
        (StarClass::BlackHole, 0.003),
    ];
    let total: f64 = weights.iter().map(|w| w.1).sum();
    let mut acc = 0.0;
    let mut class = StarClass::M;
    for (c, w) in weights {
        acc += w / total;
        if roll < acc {
            class = c;
            break;
        }
    }
    let r = |rng: &mut Rng, lo: f64, hi: f64| rng.range(lo, hi);
    let (temp, radius_sun) = match class {
        StarClass::O => (r(&mut rng, 30_000.0, 45_000.0), r(&mut rng, 7.0, 14.0)),
        StarClass::B => (r(&mut rng, 10_500.0, 28_000.0), r(&mut rng, 2.2, 6.5)),
        StarClass::A => (r(&mut rng, 7_500.0, 10_000.0), r(&mut rng, 1.4, 2.2)),
        StarClass::F => (r(&mut rng, 6_000.0, 7_400.0), r(&mut rng, 1.1, 1.4)),
        StarClass::G => (r(&mut rng, 5_250.0, 5_950.0), r(&mut rng, 0.86, 1.15)),
        StarClass::K => (r(&mut rng, 3_800.0, 5_200.0), r(&mut rng, 0.62, 0.86)),
        StarClass::M => (r(&mut rng, 2_500.0, 3_750.0), r(&mut rng, 0.12, 0.6)),
        StarClass::Giant => (r(&mut rng, 3_200.0, 4_600.0), r(&mut rng, 18.0, 90.0)),
        StarClass::WhiteDwarf => (r(&mut rng, 8_000.0, 30_000.0), r(&mut rng, 0.009, 0.014)),
        StarClass::Neutron => (r(&mut rng, 400_000.0, 900_000.0), 1.5e-5),
        StarClass::BlackHole => (0.0, r(&mut rng, 2.5e-5, 6e-5)),
    };
    let lum = match class {
        StarClass::BlackHole => 0.0,
        StarClass::Neutron => 0.02,
        _ => radius_sun * radius_sun * (temp / 5772.0).powi(4),
    };
    let mass = match class {
        StarClass::Giant => r(&mut rng, 0.9, 3.0),
        StarClass::WhiteDwarf => r(&mut rng, 0.5, 1.1),
        StarClass::Neutron => r(&mut rng, 1.3, 2.1),
        StarClass::BlackHole => r(&mut rng, 5.0, 25.0),
        _ => lum.powf(1.0 / 3.5),
    };
    let color = match class {
        // A black hole is seen by its accretion disc.
        StarClass::BlackHole => [1.0, 0.62, 0.32],
        _ => blackbody(temp as f32),
    };
    let bright = match class {
        StarClass::BlackHole => 0.6,
        _ => (lum.powf(0.3) as f32).clamp(0.12, 12.0),
    };
    let name = names::star_name(seed);
    Star {
        id,
        pos_kly,
        class,
        temp_k: temp as f32,
        radius_m: radius_sun * SUN_RADIUS_M,
        lum,
        mass,
        color,
        bright,
        seed,
        name,
    }
}

/// Colour of a black body, linear RGB scaled so the brightest channel is 1 (an artistic fit
/// of the Planck locus from 1,500 K to 40,000 K).
pub fn blackbody(kelvin: f32) -> [f32; 3] {
    let stops: [(f32, [f32; 3]); 9] = [
        (1500.0, [1.0, 0.36, 0.08]),
        (2500.0, [1.0, 0.52, 0.22]),
        (3500.0, [1.0, 0.68, 0.42]),
        (4500.0, [1.0, 0.80, 0.62]),
        (5800.0, [1.0, 0.93, 0.86]),
        (7000.0, [0.93, 0.93, 1.0]),
        (10000.0, [0.76, 0.82, 1.0]),
        (20000.0, [0.63, 0.73, 1.0]),
        (40000.0, [0.57, 0.68, 1.0]),
    ];
    let k = kelvin.clamp(1500.0, 40000.0).ln();
    for w in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (w[0], w[1]);
        if k <= t1.ln() {
            let f = ((k - t0.ln()) / (t1.ln() - t0.ln())).clamp(0.0, 1.0);
            return [c0[0] + (c1[0] - c0[0]) * f, c0[1] + (c1[1] - c0[1]) * f, c0[2] + (c1[2] - c0[2]) * f];
        }
    }
    stops[8].1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stars_are_stable_and_inside_their_sector() {
        let sector = sector_of(DVec3::new(26.0, 0.01, 3.0));
        let a = sector_stars(crate::UNIVERSE_SEED, sector);
        let b = sector_stars(crate::UNIVERSE_SEED, sector);
        assert!(!a.is_empty(), "a disc sector has stars");
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(x.pos_kly, y.pos_kly);
            assert_eq!(x.name, y.name);
            assert_eq!(sector_of(x.pos_kly), sector);
        }
    }

    #[test]
    fn halo_is_nearly_empty() {
        let n = sector_count(crate::UNIVERSE_SEED, sector_of(DVec3::new(10.0, 20.0, 10.0)));
        assert!(n < 3, "{n}");
    }
}
