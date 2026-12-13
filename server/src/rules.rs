//! The server's state and how it answers each request.

use cosmos_core::address::Address;
use cosmos_core::star::{sector_count, star, StarClass};
use cosmos_core::system::{generate, PlanetKind};
use cosmos_core::UNIVERSE_SEED;
use cosmos_proto::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasher, Hasher};
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

#[derive(Serialize, Deserialize)]
pub struct Pilot {
    pub id: u32,
    pub token: String,
    pub callsign: String,
    pub colour: [f32; 3],
    pub bank: Amounts,
    pub claims: Vec<String>,
}

/// Where a pilot is, not saved.
struct Seen {
    pos: [f64; 3],
    at: Option<String>,
    when: Instant,
}

#[derive(Serialize, Deserialize, Default)]
pub struct State {
    pub pilots: Vec<Pilot>,
    pub places: BTreeMap<String, Place>,
    pub version: u64,
    #[serde(skip)]
    seen: HashMap<u32, Seen>,
    #[serde(skip)]
    pub dirty: bool,
}

/// What the seed says is at an address.
struct Site {
    pos: [f64; 3],
    planet: Option<PlanetKind>,
    class: StarClass,
    canonical: String,
}

fn site(addr: &str) -> Option<Site> {
    let a = Address::decode(addr)?;
    if a.star.index >= sector_count(UNIVERSE_SEED, a.star.sector) {
        return None;
    }
    let s = star(UNIVERSE_SEED, a.star);
    let planet = match a.planet {
        Some(p) => Some(generate(UNIVERSE_SEED, &s).planets.get(p as usize)?.kind),
        None => None,
    };
    Some(Site { pos: s.pos_kly.to_array(), planet, class: s.class, canonical: a.encode() })
}

/// A bright, distinct colour per pilot: hues a golden angle apart.
fn colour(id: u32) -> [f32; 3] {
    let h = (id as f32 * 0.618034 + 0.12).fract() * 6.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    // Pastel: mixed toward white so every colour reads on a dark sky.
    [0.45 + 0.55 * r, 0.45 + 0.55 * g, 0.45 + 0.55 * b]
}

fn token() -> String {
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    let a = h.finish();
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(a ^ 0x9e37_79b9_7f4a_7c15);
    format!("{a:016x}{:016x}", h.finish())
}

fn distance_ly(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() * 1000.0
}

fn refuse(reason: impl Into<String>) -> Reply {
    Reply::Refused { reason: reason.into() }
}

fn pay(bank: &mut Amounts, cost: &Amounts) {
    for i in 0..5 {
        bank[i] -= cost[i];
    }
}

impl State {
    pub fn load(path: &Path) -> State {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
            Err(_) => State::default(),
        }
    }

    /// Writes to a temporary file and renames it over the old one, so a crash never leaves
    /// half a file.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, path)
    }

    fn touch(&mut self, addr: &str, pos: [f64; 3]) -> &mut Place {
        self.version += 1;
        self.dirty = true;
        let v = self.version;
        let p = self.places.entry(addr.to_string()).or_insert_with(|| Place {
            addr: addr.to_string(),
            name: None,
            discoverer: None,
            owner: None,
            base: None,
            pos,
            version: v,
        });
        p.version = v;
        p
    }

    fn pilot(&mut self, id: u32) -> &mut Pilot {
        self.pilots.iter_mut().find(|p| p.id == id).expect("session pilot exists")
    }

    pub fn handle(&mut self, session: &mut Option<u32>, req: Request, now: i64) -> Reply {
        if let Request::Hello { token, callsign } = req {
            let found = token.and_then(|t| self.pilots.iter().find(|p| p.token == t).map(|p| p.id));
            let id = match found {
                Some(id) => id,
                None => {
                    let id = self.pilots.iter().map(|p| p.id + 1).max().unwrap_or(1);
                    let mut callsign = callsign.as_deref().and_then(clean_callsign).unwrap_or_else(|| format!("Pilot-{id}"));
                    if self.pilots.iter().any(|p| p.callsign.eq_ignore_ascii_case(&callsign)) {
                        callsign = format!("{callsign}-{id}");
                    }
                    self.pilots.push(Pilot { id, token: token_unique(self), callsign, colour: colour(id), bank: START_BANK, claims: Vec::new() });
                    self.dirty = true;
                    id
                }
            };
            *session = Some(id);
            let p = self.pilot(id);
            return Reply::Welcome { token: p.token.clone(), pilot: p.id, callsign: p.callsign.clone(), colour: p.colour };
        }
        let Some(me) = *session else {
            return refuse("say hello first");
        };
        match req {
            Request::Hello { .. } => unreachable!(),
            Request::Sync { pos, at, since } => {
                self.seen.insert(me, Seen { pos, at, when: Instant::now() });
                let pilots = self
                    .pilots
                    .iter()
                    .filter(|p| p.id != me)
                    .filter_map(|p| {
                        let s = self.seen.get(&p.id).filter(|s| s.when.elapsed().as_secs() < 15)?;
                        Some(Presence { pilot: p.id, callsign: p.callsign.clone(), colour: p.colour, pos: s.pos, at: s.at.clone() })
                    })
                    .collect();
                let places = self.places.values().filter(|p| p.version > since).cloned().collect();
                Reply::World { now, version: self.version, pilots, bank: self.pilot(me).bank, places }
            }
            Request::Visit { addr } => {
                let Some(site) = site(&addr) else {
                    return refuse("no such place");
                };
                if self.places.get(&site.canonical).is_some_and(|p| p.discoverer.is_some()) {
                    return Reply::Done { message: String::new() };
                }
                let callsign = self.pilot(me).callsign.clone();
                self.touch(&site.canonical, site.pos).discoverer = Some(callsign);
                Reply::Done { message: "Discovered".into() }
            }
            Request::Name { addr, name } => {
                let Some(site) = site(&addr) else {
                    return refuse("no such place");
                };
                let Some(name) = clean_name(&name) else {
                    return refuse("Names are 3 to 24 letters, digits, spaces and hyphens");
                };
                let callsign = self.pilot(me).callsign.clone();
                match self.places.get(&site.canonical) {
                    Some(p) if p.discoverer.as_deref() != Some(&callsign) => return refuse("Only its discoverer can name it"),
                    Some(p) if p.name.is_some() => return refuse("It already has a name"),
                    None => return refuse("Discover it first"),
                    _ => {}
                }
                let message = format!("Named {name}");
                self.touch(&site.canonical, site.pos).name = Some(name);
                Reply::Done { message }
            }
            Request::Callsign { callsign } => {
                let Some(c) = clean_callsign(&callsign) else {
                    return refuse("Call signs are 3 to 16 letters, digits and hyphens");
                };
                if self.pilots.iter().any(|p| p.id != me && p.callsign.eq_ignore_ascii_case(&c)) {
                    return refuse("That call sign is taken");
                }
                let old = std::mem::replace(&mut self.pilot(me).callsign, c.clone());
                // What they found and hold carries the new name.
                let theirs: Vec<(String, [f64; 3])> = self
                    .places
                    .values()
                    .filter(|p| p.discoverer.as_deref() == Some(old.as_str()) || p.owner.as_ref().is_some_and(|o| o.pilot == me))
                    .map(|p| (p.addr.clone(), p.pos))
                    .collect();
                for (addr, pos) in theirs {
                    let p = self.touch(&addr, pos);
                    if p.discoverer.as_deref() == Some(old.as_str()) {
                        p.discoverer = Some(c.clone());
                    }
                    if let Some(o) = p.owner.as_mut().filter(|o| o.pilot == me) {
                        o.callsign = c.clone();
                    }
                }
                self.dirty = true;
                Reply::Done { message: format!("Call sign changed to {c}") }
            }
            Request::Claim { addr } => self.claim(me, &addr, now),
            Request::Build { addr, slot, module } => self.build(me, &addr, slot, module, now),
            Request::Collect { addr } => {
                let Some(site) = site(&addr) else {
                    return refuse("no such place");
                };
                let Some(kind) = site.planet else {
                    return refuse("Only planets hold bases");
                };
                let place = match self.places.get_mut(&site.canonical) {
                    Some(p) if p.owner.as_ref().is_some_and(|o| o.pilot == me) => p,
                    _ => return refuse("Not your base"),
                };
                let base = place.base.as_mut().expect("claimed planets have a base");
                advance(base, kind, site.class, now);
                let got = base.stored;
                base.stored = [0.0; 5];
                let bank = &mut self.pilot(me).bank;
                for i in 0..5 {
                    bank[i] += got[i].floor();
                }
                self.touch(&site.canonical, site.pos);
                let parts: Vec<String> = RESOURCES.iter().zip(got).filter(|(_, v)| *v >= 1.0).map(|(r, v)| format!("{:.0} {}", v.floor(), r.label())).collect();
                Reply::Done { message: if parts.is_empty() { "Nothing to collect yet".into() } else { format!("Collected {}", parts.join(", ")) } }
            }
        }
    }

    fn claim(&mut self, me: u32, addr: &str, now: i64) -> Reply {
        let Some(site) = site(addr) else {
            return refuse("no such place");
        };
        if site.planet.is_none() {
            return refuse("Only planets can be claimed");
        }
        if self.places.get(&site.canonical).is_some_and(|p| p.owner.is_some()) {
            return refuse("Already claimed");
        }
        // You claim what you are orbiting: within a light year of its star.
        if self.seen.get(&me).is_none_or(|s| distance_ly(s.pos, site.pos) > 1.0) {
            return refuse("Fly there to claim it");
        }
        let held = self.pilot(me).claims.clone();
        if !held.is_empty() {
            let reach = held.iter().filter_map(|a| self.places.get(a)).any(|p| {
                let levels = p.base.as_ref().map_or(0, |b| beacon_levels(b, now));
                distance_ly(p.pos, site.pos) <= jump_range_ly(levels)
            });
            if !reach {
                return refuse("Out of jump range of your claims; build a Beacon to reach further");
            }
        }
        let cost = claim_cost(held.len());
        let pilot = self.pilot(me);
        if !affordable(&pilot.bank, &cost) {
            return refuse("Not enough resources");
        }
        pay(&mut pilot.bank, &cost);
        pilot.claims.push(site.canonical.clone());
        let owner = Owner { pilot: pilot.id, callsign: pilot.callsign.clone(), colour: pilot.colour };
        let callsign = owner.callsign.clone();
        let place = self.touch(&site.canonical, site.pos);
        place.discoverer.get_or_insert(callsign);
        place.owner = Some(owner);
        place.base = Some(Base { modules: Vec::new(), stored: [0.0; 5], stamp: now });
        Reply::Done { message: "Claimed: the base is yours to build".into() }
    }

    fn build(&mut self, me: u32, addr: &str, slot: usize, module: ModuleKind, now: i64) -> Reply {
        let Some(site) = site(addr) else {
            return refuse("no such place");
        };
        let Some(kind) = site.planet else {
            return refuse("Only planets hold bases");
        };
        let mut base = match self.places.get(&site.canonical) {
            Some(p) if p.owner.as_ref().is_some_and(|o| o.pilot == me) => p.base.clone().expect("claimed planets have a base"),
            _ => return refuse("Not your base"),
        };
        advance(&mut base, kind, site.class, now);
        let level = if slot == base.modules.len() {
            if base.modules.len() >= slots(&base, now) {
                return refuse("No free slot; a Habitat adds two");
            }
            1
        } else {
            let Some(m) = base.modules.get(slot) else {
                return refuse("No such slot");
            };
            if m.kind != module {
                return refuse("That slot holds something else");
            }
            if now < m.ready_at {
                return refuse("Still building");
            }
            if m.level >= MAX_LEVEL {
                return refuse("Already at the top level");
            }
            m.level + 1
        };
        let cost = cost(module, level);
        let pilot = self.pilot(me);
        if !affordable(&pilot.bank, &cost) {
            return refuse("Not enough resources");
        }
        pay(&mut pilot.bank, &cost);
        let m = Module { kind: module, level, ready_at: now + build_secs(module, level) };
        if level == 1 {
            base.modules.push(m);
        } else {
            base.modules[slot] = m;
        }
        self.touch(&site.canonical, site.pos).base = Some(base);
        let message = if level == 1 { format!("Building {}", module.label()) } else { format!("Upgrading {} to level {level}", module.label()) };
        Reply::Done { message }
    }
}

fn token_unique(state: &State) -> String {
    loop {
        let t = token();
        if state.pilots.iter().all(|p| p.token != t) {
            return t;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_core::star::sector_stars;

    /// A planet's address and its star's position, from the seed.
    fn some_planet() -> (String, [f64; 3]) {
        for x in 120..200 {
            let sector = [x, 0, 50];
            for s in sector_stars(UNIVERSE_SEED, sector) {
                if !generate(UNIVERSE_SEED, &s).planets.is_empty() {
                    return (Address::planet(s.id, 0).encode(), s.pos_kly.to_array());
                }
            }
        }
        panic!("no planet found");
    }

    fn hello(state: &mut State, session: &mut Option<u32>) -> String {
        match state.handle(session, Request::Hello { token: None, callsign: Some("Tester".into()) }, 0) {
            Reply::Welcome { token, .. } => token,
            r => panic!("{r:?}"),
        }
    }

    #[test]
    fn a_pilot_discovers_claims_builds_and_collects() {
        let mut s = State::default();
        let mut me = None;
        let token = hello(&mut s, &mut me);
        let (addr, pos) = some_planet();

        // Claims need you there.
        assert!(matches!(s.handle(&mut me, Request::Claim { addr: addr.clone() }, 0), Reply::Refused { .. }));
        s.handle(&mut me, Request::Sync { pos, at: Some(addr.clone()), since: 0 }, 0);
        assert!(matches!(s.handle(&mut me, Request::Visit { addr: addr.clone() }, 0), Reply::Done { .. }));
        assert!(matches!(s.handle(&mut me, Request::Name { addr: addr.clone(), name: "New Eden".into() }, 0), Reply::Done { .. }));
        assert!(matches!(s.handle(&mut me, Request::Claim { addr: addr.clone() }, 0), Reply::Done { .. }));

        // Build an extractor, wait, collect.
        assert!(matches!(s.handle(&mut me, Request::Build { addr: addr.clone(), slot: 0, module: ModuleKind::Extractor }, 0), Reply::Done { .. }));
        let bank_before = s.pilots[0].bank;
        s.handle(&mut me, Request::Collect { addr: addr.clone() }, 3 * 3600);
        let gained: f64 = s.pilots[0].bank.iter().zip(bank_before).map(|(a, b)| a - b).sum();
        assert!(gained > 100.0, "collected {gained}");

        // A second session with the same token is the same pilot, and sees the place.
        let mut again = None;
        s.handle(&mut again, Request::Hello { token: Some(token), callsign: None }, 0);
        assert_eq!(again, me);
        match s.handle(&mut again, Request::Sync { pos, at: None, since: 0 }, 0) {
            Reply::World { places, .. } => {
                let p = places.iter().find(|p| p.addr == addr).unwrap();
                assert_eq!(p.name.as_deref(), Some("New Eden"));
                assert_eq!(p.owner.as_ref().unwrap().callsign, "Tester");
            }
            r => panic!("{r:?}"),
        }
    }

    #[test]
    fn others_cannot_take_or_rename_what_is_yours() {
        let mut s = State::default();
        let (mut a, mut b) = (None, None);
        hello(&mut s, &mut a);
        hello(&mut s, &mut b);
        let (addr, pos) = some_planet();
        for who in [&mut a, &mut b] {
            s.handle(who, Request::Sync { pos, at: None, since: 0 }, 0);
        }
        s.handle(&mut a, Request::Visit { addr: addr.clone() }, 0);
        s.handle(&mut a, Request::Claim { addr: addr.clone() }, 0);
        assert!(matches!(s.handle(&mut b, Request::Claim { addr: addr.clone() }, 0), Reply::Refused { .. }));
        assert!(matches!(s.handle(&mut b, Request::Name { addr: addr.clone(), name: "Mine".into() }, 0), Reply::Refused { .. }));
        assert!(matches!(s.handle(&mut b, Request::Build { addr, slot: 0, module: ModuleKind::Solar }, 0), Reply::Refused { .. }));
    }
}
