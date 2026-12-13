//! A star's planets: their orbits, sizes, kinds and looks, all from the star's seed.

use crate::hash::{hash, Rng};
use crate::names;
use crate::star::{Star, StarClass};
use crate::units::{EARTH_RADIUS_M, M_PER_AU};
use glam::{DQuat, DVec3};

const G: f64 = 6.674_30e-11;
const SUN_MASS_KG: f64 = 1.988_47e30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlanetKind {
    Terran,
    Ocean,
    Desert,
    Arctic,
    Lava,
    Toxic,
    Barren,
    GasGiant,
    IceGiant,
}

impl PlanetKind {
    pub fn label(self) -> &'static str {
        match self {
            PlanetKind::Terran => "Terran world",
            PlanetKind::Ocean => "Ocean world",
            PlanetKind::Desert => "Desert world",
            PlanetKind::Arctic => "Frozen world",
            PlanetKind::Lava => "Lava world",
            PlanetKind::Toxic => "Toxic world",
            PlanetKind::Barren => "Barren world",
            PlanetKind::GasGiant => "Gas giant",
            PlanetKind::IceGiant => "Ice giant",
        }
    }
    pub fn index(self) -> u32 {
        self as u32
    }
    pub fn giant(self) -> bool {
        matches!(self, PlanetKind::GasGiant | PlanetKind::IceGiant)
    }
}

#[derive(Clone, Debug)]
pub struct Planet {
    pub index: usize,
    pub kind: PlanetKind,
    pub name: String,
    pub seed: u64,
    pub radius_m: f64,
    /// Orbit radius (circular).
    pub orbit_m: f64,
    pub period_s: f64,
    pub phase: f64,
    /// Rotation period, seconds.
    pub day_s: f64,
    /// Axis tilt, radians.
    pub tilt: f64,
    /// 0 none to 1 thick.
    pub atmosphere: f32,
    /// Rayleigh scattering colour of the sky (linear RGB, relative).
    pub sky: [f32; 3],
    /// Fraction of the surface under water (rocky worlds).
    pub sea: f32,
    pub rings: bool,
    /// Average temperature, Kelvin.
    pub temp_k: f32,
}

#[derive(Clone, Debug)]
pub struct System {
    pub star: Star,
    /// The orbital plane's orientation.
    pub plane: DQuat,
    pub planets: Vec<Planet>,
}

impl System {
    /// A planet's position relative to its star at game time `t` seconds.
    pub fn planet_pos(&self, i: usize, t: f64) -> DVec3 {
        let p = &self.planets[i];
        let angle = p.phase + std::f64::consts::TAU * (t / p.period_s).fract();
        self.plane * DVec3::new(p.orbit_m * angle.cos(), 0.0, p.orbit_m * angle.sin())
    }

    /// The planet's spin about its axis at time `t`, as a rotation from its own frame.
    pub fn planet_spin(&self, i: usize, t: f64) -> DQuat {
        let p = &self.planets[i];
        let turn = std::f64::consts::TAU * (t / p.day_s).fract();
        self.plane * DQuat::from_rotation_x(p.tilt) * DQuat::from_rotation_y(turn)
    }
}

pub fn generate(universe: u64, star: &Star) -> System {
    let mut rng = Rng::new(hash(universe, &[star.seed, 0x5157]));
    let tilt_axis = DVec3::new(rng.normal(), 0.0, rng.normal()).normalize_or(DVec3::X);
    let plane = DQuat::from_axis_angle(tilt_axis, rng.range(0.0, 0.5));
    let count = match star.class {
        StarClass::G | StarClass::K | StarClass::F => 3 + rng.below(7),
        StarClass::M => 1 + rng.below(6),
        StarClass::A | StarClass::B => 1 + rng.below(5),
        StarClass::O => rng.below(3),
        StarClass::Giant => 1 + rng.below(4),
        StarClass::WhiteDwarf => rng.below(3),
        StarClass::Neutron => rng.below(2),
        StarClass::BlackHole => 0,
    } as usize;
    let sqrt_l = star.lum.max(1e-4).sqrt();
    let frost = 2.7 * sqrt_l;
    // Inner edge: outside the star with room to spare.
    let mut a_au = (0.25 * sqrt_l).max(star.radius_m / M_PER_AU * 4.0).max(0.02);
    let mut planets = Vec::with_capacity(count);
    for index in 0..count {
        let seed = hash(star.seed, &[index as u64, 0x91A7]);
        let mut pr = Rng::new(seed);
        a_au *= if index == 0 { 1.0 } else { pr.range(1.45, 2.1) };
        let insolation = star.lum / (a_au * a_au);
        let kind = if a_au > frost {
            match pr.f64() {
                x if x < 0.55 => PlanetKind::GasGiant,
                x if x < 0.85 => PlanetKind::IceGiant,
                x if x < 0.93 => PlanetKind::Arctic,
                _ => PlanetKind::Barren,
            }
        } else if insolation > 3.0 {
            *pr.pick(&[PlanetKind::Lava, PlanetKind::Lava, PlanetKind::Barren, PlanetKind::Toxic])
        } else if insolation > 1.4 {
            *pr.pick(&[PlanetKind::Desert, PlanetKind::Toxic, PlanetKind::Barren, PlanetKind::Desert])
        } else if insolation > 0.55 {
            *pr.pick(&[PlanetKind::Terran, PlanetKind::Terran, PlanetKind::Ocean, PlanetKind::Desert])
        } else {
            *pr.pick(&[PlanetKind::Arctic, PlanetKind::Arctic, PlanetKind::Barren, PlanetKind::Terran])
        };
        let radius_e = match kind {
            PlanetKind::GasGiant => pr.range(7.0, 12.5),
            PlanetKind::IceGiant => pr.range(3.4, 4.6),
            PlanetKind::Terran | PlanetKind::Ocean => pr.range(0.8, 1.6),
            PlanetKind::Barren => pr.range(0.3, 1.1),
            _ => pr.range(0.5, 1.4),
        };
        let orbit_m = a_au * M_PER_AU;
        let mass_kg = star.mass.max(0.05) * SUN_MASS_KG;
        let period_s = std::f64::consts::TAU * (orbit_m.powi(3) / (G * mass_kg)).sqrt();
        let day_h = if kind.giant() { pr.range(8.0, 16.0) } else { pr.range(14.0, 40.0) };
        let atmosphere = match kind {
            PlanetKind::Barren => pr.range(0.0, 0.08),
            PlanetKind::Lava => pr.range(0.2, 0.6),
            PlanetKind::Toxic => pr.range(0.8, 1.0),
            PlanetKind::GasGiant | PlanetKind::IceGiant => 1.0,
            PlanetKind::Arctic => pr.range(0.2, 0.7),
            _ => pr.range(0.55, 1.0),
        } as f32;
        let sky = match kind {
            PlanetKind::Toxic => [0.55, 1.0, 0.35],
            PlanetKind::Desert => [1.0, 0.75, 0.55],
            PlanetKind::Lava => [1.0, 0.55, 0.35],
            PlanetKind::IceGiant => [0.45, 0.85, 1.0],
            PlanetKind::GasGiant => [1.0, 0.86, 0.66],
            _ => {
                // Earth-like Rayleigh blue with a seeded drift toward teal or violet.
                let d = pr.range(-0.12, 0.12) as f32;
                [0.18 + d.max(0.0), 0.42 + d * 0.5, 1.0]
            }
        };
        let sea = match kind {
            PlanetKind::Ocean => pr.range(0.85, 0.97),
            PlanetKind::Terran => pr.range(0.45, 0.75),
            PlanetKind::Arctic => pr.range(0.0, 0.3),
            PlanetKind::Desert => pr.range(0.0, 0.12),
            _ => 0.0,
        } as f32;
        let rings = match kind {
            PlanetKind::GasGiant => pr.f64() < 0.45,
            PlanetKind::IceGiant => pr.f64() < 0.25,
            _ => pr.f64() < 0.03,
        };
        // Equilibrium temperature, warmed by the air's greenhouse.
        let temp_k = (278.0 * insolation.powf(0.25)) as f32 * (0.93 + 0.12 * atmosphere);
        planets.push(Planet {
            index,
            kind,
            name: names::planet_name(&star.name, index),
            seed,
            radius_m: radius_e * EARTH_RADIUS_M,
            orbit_m,
            period_s,
            phase: pr.range(0.0, std::f64::consts::TAU),
            day_s: day_h * 3600.0,
            tilt: pr.range(0.0, 0.45),
            atmosphere,
            sky,
            sea,
            rings,
            temp_k,
        });
    }
    System { star: star.clone(), plane, planets }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::star::{sector_of, sector_stars};

    #[test]
    fn systems_are_ordered_and_stable() {
        let stars = sector_stars(crate::UNIVERSE_SEED, sector_of(DVec3::new(26.0, 0.0, 3.0)));
        let mut planets = 0;
        for s in stars.iter().take(50) {
            let a = generate(crate::UNIVERSE_SEED, s);
            let b = generate(crate::UNIVERSE_SEED, s);
            assert_eq!(a.planets.len(), b.planets.len());
            for w in a.planets.windows(2) {
                assert!(w[1].orbit_m > w[0].orbit_m);
            }
            for p in &a.planets {
                assert!(p.orbit_m > s.radius_m * 2.0, "{} inside its star", p.name);
            }
            planets += a.planets.len();
        }
        assert!(planets > 30, "{planets}");
    }
}
