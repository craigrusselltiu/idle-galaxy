//! The game's view of the generated universe: sectors and systems made on demand and kept,
//! and what the camera can focus on.

use cosmos_core::star::{self, Star, StarId};
use cosmos_core::system::{self, System};
use cosmos_core::units::{Place, TIME_SCALE};
use cosmos_core::UNIVERSE_SEED;
use fowlr::glam::DVec3;
use fowlr::prelude::*;
use std::collections::HashMap;

/// What the camera orbits.
#[derive(Component, Clone, Copy, Default, PartialEq, Debug)]
#[fowlr(default)]
pub struct Focus {
    /// 0 the galaxy's centre, 1 a point in the galaxy, 2 a star, 3 a planet.
    pub kind: u8,
    /// A point, in kly (kind 1).
    pub point: [f64; 3],
    pub sector: [i32; 3],
    pub star: u32,
    pub planet: u32,
}

pub const GALAXY: u8 = 0;
pub const POINT: u8 = 1;
pub const STAR: u8 = 2;
pub const PLANET: u8 = 3;

impl Focus {
    pub fn galaxy() -> Focus {
        Focus::default()
    }
    pub fn point(kly: DVec3) -> Focus {
        Focus { kind: POINT, point: kly.to_array(), ..Default::default() }
    }
    pub fn star(id: StarId) -> Focus {
        Focus { kind: STAR, sector: id.sector, star: id.index, ..Default::default() }
    }
    pub fn planet(id: StarId, planet: usize) -> Focus {
        Focus { kind: PLANET, sector: id.sector, star: id.index, planet: planet as u32, ..Default::default() }
    }
    pub fn star_id(&self) -> StarId {
        StarId { sector: self.sector, index: self.star }
    }
    /// The focus one level up: planet to star, star to its neighbourhood, point to galaxy.
    pub fn parent(&self) -> Focus {
        match self.kind {
            PLANET => Focus::star(self.star_id()),
            STAR => Focus::galaxy(),
            _ => Focus::galaxy(),
        }
    }
}

/// Generated sectors and systems, rebuilt after a code reload.
#[derive(Component, Default)]
pub struct Universe {
    #[fowlr(skip)]
    pub sectors: HashMap<[i32; 3], Vec<Star>>,
    #[fowlr(skip)]
    pub systems: HashMap<StarId, System>,
}

impl Universe {
    pub fn sector(&mut self, s: [i32; 3]) -> &Vec<Star> {
        self.sectors.entry(s).or_insert_with(|| star::sector_stars(UNIVERSE_SEED, s))
    }

    pub fn star(&mut self, id: StarId) -> Option<&Star> {
        self.sector(id.sector).get(id.index as usize)
    }

    pub fn system(&mut self, id: StarId) -> Option<&System> {
        if !self.systems.contains_key(&id) {
            let star = self.star(id)?.clone();
            self.systems.insert(id, system::generate(UNIVERSE_SEED, &star));
        }
        self.systems.get(&id)
    }

    /// Where a focus is at game time `t`.
    pub fn place(&mut self, f: &Focus, t: f64) -> Place {
        match f.kind {
            POINT => Place::at_kly(DVec3::from_array(f.point)),
            STAR => self.star(f.star_id()).map_or(Place::ORIGIN, |s| Place::at_kly(s.pos_kly)),
            PLANET => match self.system(f.star_id()) {
                Some(sys) if (f.planet as usize) < sys.planets.len() => {
                    Place::at_kly(sys.star.pos_kly).plus(sys.planet_pos(f.planet as usize, t))
                }
                Some(sys) => Place::at_kly(sys.star.pos_kly),
                None => Place::ORIGIN,
            },
            _ => Place::ORIGIN,
        }
    }

    /// The radius of what a focus is (metres), for the nearest the camera may come.
    pub fn radius(&mut self, f: &Focus) -> f64 {
        match f.kind {
            STAR => self.star(f.star_id()).map_or(1.0e9, |s| s.radius_m),
            PLANET => self
                .system(f.star_id())
                .and_then(|s| s.planets.get(f.planet as usize))
                .map_or(1.0e6, |p| p.radius_m),
            _ => 0.0,
        }
    }

    /// A good viewing distance (metres) when arriving at a focus.
    pub fn arrival_distance(&mut self, f: &Focus) -> f64 {
        use cosmos_core::units::{M_PER_AU, M_PER_KLY};
        match f.kind {
            GALAXY => 92.0 * M_PER_KLY,
            POINT => 0.35 * M_PER_KLY,
            STAR => match self.system(f.star_id()) {
                Some(sys) => {
                    let outer = sys.planets.last().map_or(0.0, |p| p.orbit_m);
                    (outer * 2.2).max(sys.star.radius_m * 14.0).max(0.4 * M_PER_AU)
                }
                None => M_PER_AU,
            },
            PLANET => self.radius(f) * 3.6,
            _ => M_PER_AU,
        }
    }

    /// Drops far sectors so memory stays bounded on long journeys.
    pub fn trim(&mut self, keep_near: [i32; 3]) {
        if self.sectors.len() > 4000 {
            self.sectors.retain(|s, _| {
                (s[0] - keep_near[0]).abs() <= 6 && (s[1] - keep_near[1]).abs() <= 6 && (s[2] - keep_near[2]).abs() <= 6
            });
            self.systems.retain(|id, _| {
                (id.sector[0] - keep_near[0]).abs() <= 6 && (id.sector[2] - keep_near[2]).abs() <= 6
            });
        }
    }
}

/// Game time in seconds: shared wall-clock time, sped up, so every pilot sees the same skies.
/// Seconds since the Unix epoch.
pub fn wall_seconds() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

pub fn game_time() -> f64 {
    let now = wall_seconds();
    // Days since 2026-01-01, scaled.
    (now - 1_767_225_600.0) * TIME_SCALE
}
