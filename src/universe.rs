//! The game's view of the generated universe: sectors and systems made on demand and kept,
//! and what the camera can focus on.

use galaxy_core::star::{self, Star, StarId};
use galaxy_core::system::{self, System};
use galaxy_core::units::{Place, TIME_SCALE};
use galaxy_core::UNIVERSE_SEED;
use fowlr::glam::{DQuat, DVec3};
use fowlr::prelude::*;
use std::collections::HashMap;

/// What the camera orbits.
#[derive(Component, Clone, Copy, Default, PartialEq, Debug)]
#[fowlr(default)]
pub struct Focus {
    /// 0 the galaxy's centre, 1 a point in the galaxy (the cluster map), 2 a star, 3 a planet.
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

/// How far back the cluster map is seen from, metres: about 300 light years.
pub const CLUSTER_VIEW: f64 = 0.23 * galaxy_core::units::M_PER_KLY;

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
}

/// Generated sectors and systems, rebuilt after a code reload.
#[derive(Component, Default)]
pub struct Universe {
    #[fowlr(skip)]
    pub sectors: HashMap<[i32; 3], Vec<Star>>,
    #[fowlr(skip)]
    pub systems: HashMap<StarId, System>,
    /// Where the colony on a planet stands (src/state.rs), as a direction in its frame.
    #[fowlr(skip)]
    pub sites: HashMap<(StarId, u32), DVec3>,
    /// Where on a world the player has turned the camera to land instead of at its colony's
    /// heart: a direction in the planet's own frame. Forgotten on leaving the world.
    #[fowlr(skip)]
    pub looks: HashMap<(StarId, u32), DVec3>,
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
        match (f.kind, self.system(f.star_id())) {
            (STAR, Some(sys)) => sys.star.radius_m,
            (PLANET, Some(sys)) => sys.planets.get(f.planet as usize).map_or(1.0e9, |p| p.radius_m),
            _ => 0.0,
        }
    }

    /// The frame the camera's angles are measured in, as a rotation to the world: a system's
    /// orbital plane, or a planet's colony site with the ground flat and the site's up as y.
    pub fn frame(&mut self, f: &Focus, t: f64) -> DQuat {
        let key = (f.star_id(), f.planet);
        let site = self.looks.get(&key).or(self.sites.get(&key)).copied();
        match (f.kind, self.system(f.star_id())) {
            (STAR, Some(sys)) => sys.plane,
            (PLANET, Some(sys)) if (f.planet as usize) < sys.planets.len() => {
                let i = f.planet as usize;
                sys.planet_frame(i, t) * DQuat::from_rotation_arc(DVec3::Y, site.unwrap_or(sys.site(i)))
            }
            _ => DQuat::IDENTITY,
        }
    }

    /// A good viewing distance (metres) when arriving at a focus.
    pub fn arrival_distance(&mut self, f: &Focus) -> f64 {
        use galaxy_core::units::M_PER_KLY;
        match f.kind {
            GALAXY => 92.0 * M_PER_KLY,
            POINT => CLUSTER_VIEW,
            STAR => match self.system(f.star_id()) {
                Some(sys) => sys.planets.last().map_or(0.0, |p| p.orbit_m * 2.5).max(sys.star.radius_m * 9.0),
                None => 1.0e11,
            },
            _ => self.radius(f) * 3.0,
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

/// Seconds since the Unix epoch.
pub fn wall_seconds() -> f64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

/// The time worlds move by: the wall clock, sped up, so they have moved on while you were away.
pub fn game_time() -> f64 {
    let now = wall_seconds();
    // Days since 2026-01-01, scaled.
    (now - 1_767_225_600.0) * TIME_SCALE
}
