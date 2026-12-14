//! The Frontier's state and how each request changes it. The game holds its own copy, and
//! other pilots' logbooks merge into it: the earliest discovery or claim of a place wins.

use crate::*;
use cosmos_core::address::Address;
use cosmos_core::star::{sector_count, star, StarClass};
use cosmos_core::system::{generate, PlanetKind};
use cosmos_core::UNIVERSE_SEED;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Unix seconds.
pub fn now() -> i64 {
    wall() as i64
}

fn wall() -> f64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

#[derive(Serialize, Deserialize)]
pub struct Pilot {
    pub id: u32,
    #[serde(default)]
    pub token: String,
    pub callsign: String,
    pub colour: [f32; 3],
    pub bank: Amounts,
    pub claims: Vec<String>,
    /// Known from their logbook or presence, not played here.
    #[serde(default)]
    pub remote: bool,
}

/// Where a pilot is, not saved.
struct Seen {
    pos: [f64; 3],
    at: Option<String>,
    when: f64,
}

/// What one pilot found and holds, as they publish it for others.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Logbook {
    pub callsign: String,
    #[serde(default)]
    pub found: Vec<Found>,
    #[serde(default)]
    pub held: Vec<Held>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Found {
    pub addr: String,
    pub at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Held {
    pub addr: String,
    pub since: i64,
    pub base: Base,
}

/// A logbook keeps this many discoveries, named ones first, then the newest.
const LOGBOOK_FOUND: usize = 400;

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
pub fn colour(id: u32) -> [f32; 3] {
    // In f64: ids are large, and f32 would round them to the same hue.
    let h = ((id as f64 * 0.618034 + 0.12).fract() * 6.0) as f32;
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
    fn touch(&mut self, addr: &str, pos: [f64; 3]) -> &mut Place {
        self.version += 1;
        self.dirty = true;
        let v = self.version;
        let p = self.places.entry(addr.to_string()).or_insert_with(|| Place {
            addr: addr.to_string(),
            name: None,
            discoverer: None,
            found_by: 0,
            found_at: 0,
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
        if let Request::Hello { token, callsign, pilot } = req {
            let found = self.pilots.iter().find(|p| !p.remote && p.token == token).map(|p| p.id);
            let id = match found {
                Some(id) => id,
                None => {
                    let id = if pilot != 0 { pilot } else { self.pilots.iter().map(|p| p.id + 1).max().unwrap_or(1) };
                    let mut callsign = callsign.as_deref().and_then(clean_callsign).unwrap_or_else(|| format!("Pilot-{:04X}", id >> 16));
                    if self.pilots.iter().any(|p| p.id != id && p.callsign.eq_ignore_ascii_case(&callsign)) {
                        callsign = format!("{callsign}-{:X}", id & 0xff);
                    }
                    // A pilot met before as someone else's is this one now.
                    self.pilots.retain(|p| p.id != id);
                    self.pilots.push(Pilot { id, token: token.clone(), callsign, colour: colour(id), bank: START_BANK, claims: Vec::new(), remote: false });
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
                self.seen.insert(me, Seen { pos, at, when: wall() });
                let pilots = self
                    .pilots
                    .iter()
                    .filter(|p| p.id != me)
                    .filter_map(|p| {
                        let s = self.seen.get(&p.id).filter(|s| wall() - s.when < 15.0)?;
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
                let place = self.touch(&site.canonical, site.pos);
                place.discoverer = Some(callsign);
                place.found_by = me;
                place.found_at = now;
                Reply::Done { message: "Discovered".into() }
            }
            Request::Name { addr, name } => {
                let Some(site) = site(&addr) else {
                    return refuse("no such place");
                };
                let Some(name) = clean_name(&name) else {
                    return refuse("Names are 3 to 24 letters, digits, spaces and hyphens");
                };
                match self.places.get(&site.canonical) {
                    Some(p) if p.found_by != me => return refuse("Only its discoverer can name it"),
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
                self.pilot(me).callsign = c.clone();
                // What they found and hold carries the new name.
                let theirs: Vec<(String, [f64; 3])> = self
                    .places
                    .values()
                    .filter(|p| p.found_by == me || p.owner.as_ref().is_some_and(|o| o.pilot == me))
                    .map(|p| (p.addr.clone(), p.pos))
                    .collect();
                for (addr, pos) in theirs {
                    let p = self.touch(&addr, pos);
                    if p.found_by == me {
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

    /// Another pilot was seen at `pos`, looking at `at`.
    pub fn glimpse(&mut self, id: u32, callsign: &str, pos: [f64; 3], at: Option<String>) {
        if self.pilots.iter().any(|p| p.id == id && !p.remote) {
            return;
        }
        if !self.pilots.iter().any(|p| p.id == id) {
            let callsign = clean_callsign(callsign).unwrap_or_else(|| format!("Pilot-{:04X}", id >> 16));
            self.pilots.push(Pilot { id, token: String::new(), callsign, colour: colour(id), bank: [0.0; 5], claims: Vec::new(), remote: true });
        }
        let at = at.and_then(|a| site(&a)).map(|s| s.canonical);
        self.seen.insert(id, Seen { pos, at, when: wall() });
    }

    /// What `me` has found and holds, for other pilots.
    pub fn logbook(&self, me: u32) -> Logbook {
        let Some(pilot) = self.pilots.iter().find(|p| p.id == me) else {
            return Logbook::default();
        };
        let mut found: Vec<Found> = self
            .places
            .values()
            .filter(|p| p.found_by == me)
            .map(|p| Found { addr: p.addr.clone(), at: p.found_at, name: p.name.clone() })
            .collect();
        found.sort_by_key(|f| (f.name.is_none(), -f.at));
        found.truncate(LOGBOOK_FOUND);
        let held = pilot
            .claims
            .iter()
            .filter_map(|a| self.places.get(a))
            .filter_map(|p| Some(Held { addr: p.addr.clone(), since: p.owner.as_ref()?.since, base: p.base.clone()? }))
            .collect();
        Logbook { callsign: pilot.callsign.clone(), found, held }
    }

    /// Takes in another pilot's logbook. Returns news for the local pilot, such as a claim
    /// someone else made first.
    pub fn merge(&mut self, id: u32, book: Logbook, published: i64) -> Vec<String> {
        let mut news = Vec::new();
        if self.pilots.iter().any(|p| p.id == id && !p.remote) {
            return news;
        }
        let callsign = clean_callsign(&book.callsign).unwrap_or_else(|| format!("Pilot-{:04X}", id >> 16));
        let colour = colour(id);
        match self.pilots.iter_mut().find(|p| p.id == id) {
            Some(p) => p.callsign = callsign.clone(),
            None => {
                self.pilots.push(Pilot { id, token: String::new(), callsign: callsign.clone(), colour, bank: [0.0; 5], claims: Vec::new(), remote: true });
            }
        }
        // Earlier wins; a tie goes to the lower id. Nothing dated after it was published counts.
        let wins = |at: i64, them: (i64, u32)| at <= published + 60 && (at, id) < them;
        let mut found = book.found;
        found.truncate(LOGBOOK_FOUND);
        for f in found {
            let Some(site) = site(&f.addr) else { continue };
            let current = self.places.get(&site.canonical);
            let theirs = current.is_some_and(|p| p.found_by == id);
            let take = match current {
                Some(p) if p.discoverer.is_some() => theirs || wins(f.at, (p.found_at, p.found_by)),
                _ => f.at <= published + 60,
            };
            if !take {
                continue;
            }
            let name = f.name.as_deref().and_then(clean_name);
            let unchanged = current.is_some_and(|p| theirs && p.found_at == f.at && p.name == name && p.discoverer.as_deref() == Some(callsign.as_str()));
            if unchanged {
                continue;
            }
            let place = self.touch(&site.canonical, site.pos);
            place.discoverer = Some(callsign.clone());
            place.found_by = id;
            place.found_at = f.at;
            place.name = name;
        }
        let mut held_now = Vec::new();
        for h in book.held {
            let Some(site) = site(&h.addr) else { continue };
            if site.planet.is_none() || h.since > published + 60 || !valid_base(&h.base) {
                continue;
            }
            let current = self.places.get(&site.canonical).and_then(|p| p.owner.clone());
            let take = match &current {
                Some(o) => o.pilot == id || wins(h.since, (o.since, o.pilot)),
                None => true,
            };
            if !take {
                continue;
            }
            held_now.push(site.canonical.clone());
            let place = self.touch(&site.canonical, site.pos);
            if place.discoverer.is_none() {
                place.discoverer = Some(callsign.clone());
                place.found_by = id;
                place.found_at = h.since;
            }
            place.owner = Some(Owner { pilot: id, callsign: callsign.clone(), colour, since: h.since });
            place.base = Some(h.base);
            if let Some(lost) = current.filter(|o| o.pilot != id) {
                if let Some(loser) = self.pilots.iter_mut().find(|p| p.id == lost.pilot) {
                    loser.claims.retain(|a| a != &site.canonical);
                    if !loser.remote {
                        let name = self.places[&site.canonical].name.clone().unwrap_or_else(|| site.canonical.clone());
                        news.push(format!("Lost {name}: {callsign} claimed it first"));
                    }
                }
            }
        }
        // What they no longer list, they no longer hold.
        let dropped: Vec<(String, [f64; 3])> = self
            .places
            .values()
            .filter(|p| p.owner.as_ref().is_some_and(|o| o.pilot == id) && !held_now.contains(&p.addr))
            .map(|p| (p.addr.clone(), p.pos))
            .collect();
        for (addr, pos) in dropped {
            let place = self.touch(&addr, pos);
            place.owner = None;
            place.base = None;
        }
        if let Some(p) = self.pilots.iter_mut().find(|p| p.id == id) {
            p.claims = held_now;
        }
        news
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
        let owner = Owner { pilot: pilot.id, callsign: pilot.callsign.clone(), colour: pilot.colour, since: now };
        let callsign = owner.callsign.clone();
        let place = self.touch(&site.canonical, site.pos);
        if place.discoverer.is_none() {
            place.discoverer = Some(callsign);
            place.found_by = me;
            place.found_at = now;
        }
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

/// A base as another pilot could have built it.
fn valid_base(base: &Base) -> bool {
    base.modules.len() <= 3 + 2 * 5 * 3 && base.modules.iter().all(|m| (1..=MAX_LEVEL).contains(&m.level)) && base.stored.iter().all(|v| v.is_finite() && *v >= 0.0)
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

    fn hello(state: &mut State, session: &mut Option<u32>, token: &str, id: u32) {
        match state.handle(session, Request::Hello { token: token.into(), callsign: Some(format!("Tester{id}")), pilot: id }, 0) {
            Reply::Welcome { .. } => {}
            r => panic!("{r:?}"),
        }
    }

    #[test]
    fn a_pilot_discovers_claims_builds_and_collects() {
        let mut s = State::default();
        let mut me = None;
        hello(&mut s, &mut me, "key-a", 7);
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

        // The same key is the same pilot, and sees the place.
        let mut again = None;
        hello(&mut s, &mut again, "key-a", 99);
        assert_eq!(again, me);
        match s.handle(&mut again, Request::Sync { pos, at: None, since: 0 }, 0) {
            Reply::World { places, .. } => {
                let p = places.iter().find(|p| p.addr == addr).unwrap();
                assert_eq!(p.name.as_deref(), Some("New Eden"));
                assert_eq!(p.owner.as_ref().unwrap().callsign, "Tester7");
            }
            r => panic!("{r:?}"),
        }
    }

    /// Two pilots, each with their own copy of the Frontier, as two browsers would be.
    fn two_worlds() -> ((State, Option<u32>), (State, Option<u32>), String, [f64; 3]) {
        let (mut a, mut b) = (State::default(), State::default());
        let (mut sa, mut sb) = (None, None);
        hello(&mut a, &mut sa, "key-a", 0x1000_0000);
        hello(&mut b, &mut sb, "key-b", 0x2000_0000);
        let (addr, pos) = some_planet();
        a.handle(&mut sa, Request::Sync { pos, at: None, since: 0 }, 0);
        b.handle(&mut sb, Request::Sync { pos, at: None, since: 0 }, 0);
        ((a, sa), (b, sb), addr, pos)
    }

    #[test]
    fn a_logbook_carries_names_and_claims_to_another_pilot() {
        let ((mut a, mut sa), (mut b, mut sb), addr, _) = two_worlds();
        a.handle(&mut sa, Request::Visit { addr: addr.clone() }, 100);
        a.handle(&mut sa, Request::Name { addr: addr.clone(), name: "Tidewater".into() }, 100);
        a.handle(&mut sa, Request::Claim { addr: addr.clone() }, 100);
        a.handle(&mut sa, Request::Build { addr: addr.clone(), slot: 0, module: ModuleKind::Solar }, 100);
        let book = a.logbook(sa.unwrap());
        let json = serde_json::to_string(&book).unwrap();
        assert!(b.merge(sa.unwrap(), serde_json::from_str(&json).unwrap(), 200).is_empty());
        let p = &b.places[&addr];
        assert_eq!(p.name.as_deref(), Some("Tidewater"));
        assert_eq!(p.owner.as_ref().unwrap().pilot, sa.unwrap());
        assert_eq!(p.base.as_ref().unwrap().modules.len(), 1);
        // B cannot take or rename it now.
        assert!(matches!(b.handle(&mut sb, Request::Claim { addr: addr.clone() }, 300), Reply::Refused { .. }));
        assert!(matches!(b.handle(&mut sb, Request::Name { addr: addr.clone(), name: "Mine".into() }, 300), Reply::Refused { .. }));
        assert!(matches!(b.handle(&mut sb, Request::Build { addr, slot: 0, module: ModuleKind::Solar }, 300), Reply::Refused { .. }));
    }

    #[test]
    fn the_earlier_claim_wins_and_the_loser_hears_of_it() {
        let ((mut a, mut sa), (mut b, mut sb), addr, _) = two_worlds();
        // Both claim while apart: A first.
        a.handle(&mut sa, Request::Claim { addr: addr.clone() }, 100);
        b.handle(&mut sb, Request::Claim { addr: addr.clone() }, 150);
        let news = b.merge(sa.unwrap(), a.logbook(sa.unwrap()), 160);
        assert_eq!(news.len(), 1, "{news:?}");
        assert_eq!(b.places[&addr].owner.as_ref().unwrap().pilot, sa.unwrap());
        assert!(b.logbook(sb.unwrap()).held.is_empty());
        // A, hearing of B's later claim, keeps it.
        assert!(a.merge(sb.unwrap(), Logbook { callsign: "B".into(), found: vec![], held: vec![Held { addr: addr.clone(), since: 150, base: Base { modules: vec![], stored: [0.0; 5], stamp: 150 } }] }, 160).is_empty());
        assert_eq!(a.places[&addr].owner.as_ref().unwrap().pilot, sa.unwrap());
    }

    #[test]
    fn claims_dated_after_publishing_and_odd_bases_are_ignored() {
        let ((_, _), (mut b, _), addr, _) = two_worlds();
        let base = Base { modules: vec![Module { kind: ModuleKind::Silo, level: 9, ready_at: 0 }], stored: [0.0; 5], stamp: 0 };
        b.merge(3, Logbook { callsign: "Odd".into(), found: vec![], held: vec![Held { addr: addr.clone(), since: 0, base }] }, 100);
        let future = Base { modules: vec![], stored: [0.0; 5], stamp: 0 };
        b.merge(4, Logbook { callsign: "Late".into(), found: vec![], held: vec![Held { addr: addr.clone(), since: 10_000, base: future }] }, 100);
        assert!(b.places.get(&addr).is_none_or(|p| p.owner.is_none()));
    }

    #[test]
    fn others_show_up_where_they_were_seen() {
        let ((mut a, mut sa), _, addr, pos) = two_worlds();
        a.glimpse(5, "Vega", pos, Some(addr.clone()));
        match a.handle(&mut sa, Request::Sync { pos, at: None, since: 0 }, 0) {
            Reply::World { pilots, .. } => assert_eq!(pilots[0].callsign, "Vega"),
            r => panic!("{r:?}"),
        }
    }
}
