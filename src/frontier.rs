//! The Frontier from the game's side: the pilot, what the server has said, and the requests
//! the interface makes. Without a server the universe works as before and panels say so.

use crate::cam::Cam;
use crate::hud::Frame;
use crate::net::{Event, Net};
use crate::universe::{Focus, Universe, PLANET, STAR};
use cosmos_core::address::Address;
use cosmos_core::star::StarClass;
use cosmos_core::system::PlanetKind;
use cosmos_proto::{advance, Amounts, Base, Place, Presence, Reply, Request};
use fowlr::prelude::*;
use std::collections::HashMap;

#[derive(Component, Default)]
#[fowlr(default)]
pub struct Frontier {
    #[fowlr(skip)]
    pub online: bool,
    #[fowlr(skip)]
    pub pilot: u32,
    #[fowlr(skip)]
    pub callsign: String,
    #[fowlr(skip)]
    pub colour: [f32; 3],
    #[fowlr(skip)]
    pub version: u64,
    #[fowlr(skip)]
    pub next_id: u64,
    /// Server time (unix seconds) and the game time it arrived at.
    #[fowlr(skip)]
    pub server_now: i64,
    #[fowlr(skip)]
    pub synced_at: f64,
    #[fowlr(skip)]
    pub last_sync: f32,
    #[fowlr(skip)]
    pub places: HashMap<String, Place>,
    #[fowlr(skip)]
    pub pilots: Vec<Presence>,
    #[fowlr(skip)]
    pub bank: Amounts,
    /// A short message for the player, when it was shown, and whether it is good news.
    #[fowlr(skip)]
    pub toast: Option<(String, f32, bool)>,
    #[fowlr(skip)]
    pub visited: Option<String>,
    /// A sound for the audio system to play: set here, taken there.
    #[fowlr(skip)]
    pub cue: Option<&'static str>,
    /// Server time at the last check for finished modules.
    #[fowlr(skip)]
    pub checked: i64,
    /// A call sign asked for and not yet confirmed.
    #[fowlr(skip)]
    pub pending_callsign: Option<String>,
    /// Other pilots as drawn, by pilot id.
    #[fowlr(skip)]
    pub ghosts: HashMap<u32, crate::presence::Ghost>,
}

pub fn address(f: &Focus) -> Option<String> {
    match f.kind {
        STAR => Some(Address::star(f.star_id()).encode()),
        PLANET => Some(Address::planet(f.star_id(), f.planet).encode()),
        _ => None,
    }
}

fn token_path() -> std::path::PathBuf {
    if let Some(p) = std::env::var_os("COSMOS_PILOT") {
        return p.into();
    }
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME")).unwrap_or_else(|| ".".into());
    std::path::Path::new(&base).join("Cosmos").join("pilot.token")
}

/// True before this machine has ever met the server as a pilot.
pub fn first_run() -> bool {
    !token_path().exists()
}

fn server() -> String {
    std::env::var("COSMOS_SERVER").unwrap_or_else(|_| cosmos_proto::DEFAULT_SERVER.to_string())
}

impl Frontier {
    /// The server's clock now, estimated from the last sync.
    pub fn now(&self) -> i64 {
        self.server_now + (crate::universe::wall_seconds() - self.synced_at) as i64
    }

    pub fn place(&self, f: &Focus) -> Option<&Place> {
        address(f).and_then(|a| self.places.get(&a))
    }

    pub fn mine(&self, p: &Place) -> bool {
        self.online && p.owner.as_ref().is_some_and(|o| o.pilot == self.pilot)
    }

    pub fn claims(&self) -> usize {
        self.places.values().filter(|p| self.mine(p)).count()
    }

    pub fn say(&mut self, text: impl Into<String>, good: bool, time: f32) {
        self.toast = Some((text.into(), time, good));
    }
}

/// A base brought up to now, as the server would have it.
pub fn base_now(base: &Base, kind: PlanetKind, class: StarClass, now: i64) -> Base {
    let mut b = base.clone();
    advance(&mut b, kind, class, now);
    b
}

/// Sends a request to the server; false when offline.
pub fn send(ctx: &mut Ctx, body: Request) -> bool {
    if !ctx.world.res::<Frontier>().online || !ctx.world.has_res::<Net>() {
        return false;
    }
    let id = {
        let mut f = ctx.world.res_mut::<Frontier>();
        f.next_id += 1;
        f.next_id
    };
    ctx.world.res::<Net>().send(id, body);
    true
}

pub fn update(ctx: &mut Ctx) {
    if std::env::var_os("COSMOS_OFFLINE").is_some() {
        return;
    }
    if !ctx.world.has_res::<Net>() {
        ctx.world.set(Net::start(&server()));
    }
    let time = ctx.time;
    let events = ctx.world.res::<Net>().poll();
    for e in events {
        match e {
            Event::Online => {
                let token = std::fs::read_to_string(token_path()).ok().map(|t| t.trim().to_string());
                {
                    let mut f = ctx.world.res_mut::<Frontier>();
                    f.online = true;
                    f.version = 0;
                    f.pilot = 0;
                }
                send(ctx, Request::Hello { token, callsign: None });
            }
            Event::Offline => {
                let mut f = ctx.world.res_mut::<Frontier>();
                f.online = false;
                f.pilot = 0;
                f.pilots.clear();
            }
            Event::Reply(r) => match r.body {
                Reply::Welcome { token, pilot, callsign, colour } => {
                    let path = token_path();
                    if let Some(dir) = path.parent() {
                        let _ = std::fs::create_dir_all(dir);
                    }
                    let _ = std::fs::write(&path, &token);
                    let mut f = ctx.world.res_mut::<Frontier>();
                    f.pilot = pilot;
                    f.callsign = callsign;
                    f.colour = colour;
                    f.last_sync = f32::MIN;
                    f.visited = None;
                }
                Reply::World { now, version, pilots, bank, places } => {
                    let mut f = ctx.world.res_mut::<Frontier>();
                    f.server_now = now;
                    f.synced_at = crate::universe::wall_seconds();
                    f.version = f.version.max(version);
                    f.pilots = pilots;
                    f.bank = bank;
                    for p in places {
                        f.places.insert(p.addr.clone(), p);
                    }
                }
                Reply::Done { message } => {
                    let mut f = ctx.world.res_mut::<Frontier>();
                    if message.starts_with("Call sign") {
                        if let Some(c) = f.pending_callsign.take() {
                            f.callsign = cosmos_proto::clean_callsign(&c).unwrap_or(c);
                        }
                    }
                    if !message.is_empty() {
                        let first = message.split([' ', ':']).next().unwrap_or("");
                        f.cue = Some(match first {
                            "Claimed" => "claim",
                            "Collected" => "collect",
                            "Discovered" => "discover",
                            _ => "build",
                        });
                        f.say(message, true, time);
                    }
                    // Fetch the change now rather than at the next tick.
                    f.last_sync = f32::MIN;
                }
                Reply::Refused { reason } => {
                    let mut f = ctx.world.res_mut::<Frontier>();
                    f.pending_callsign = None;
                    f.say(reason, false, time);
                    f.cue = Some("refused");
                }
            },
        }
    }

    // Modules on your bases that finished since the last look.
    {
        let mut f = ctx.world.res_mut::<Frontier>();
        let now = f.now();
        if f.online && f.pilot != 0 && f.server_now != 0 {
            let since = if f.checked == 0 { now } else { f.checked };
            let finished = f
                .places
                .values()
                .filter(|p| f.mine(p))
                .flat_map(|p| p.base.iter().flat_map(|b| b.modules.iter()).map(move |m| (p, m)))
                .find(|(_, m)| m.ready_at > since && m.ready_at <= now)
                .map(|(p, m)| format!("{} level {} ready{}", m.kind.label(), m.level, p.name.as_ref().map_or(String::new(), |n| format!(" on {n}"))));
            f.checked = now;
            if let Some(text) = finished {
                f.say(text, true, time);
                f.cue = Some("ready");
            }
        }
    }

    // Twice a second: where we are, and what changed.
    let (ready, due) = {
        let f = ctx.world.res::<Frontier>();
        (f.online && f.pilot != 0, time - f.last_sync >= 0.5)
    };
    if !ready {
        return;
    }
    let Some(view) = ctx.world.res::<Frame>().view else {
        return;
    };
    let (focus, travelling) = {
        let c = ctx.world.res::<Cam>();
        (c.focus, c.pivot_on)
    };
    let at = address(&focus);
    // Arriving somewhere discovers it, if nobody has yet.
    if !travelling && at.is_some() && ctx.world.res::<Frontier>().visited != at {
        ctx.world.res_mut::<Frontier>().visited = at.clone();
        // Only stars and planets you have actually reached: the eye within a light year.
        let near = {
            let mut uni = ctx.world.res_mut::<Universe>();
            uni.place(&focus, view.t).minus(&view.eye).length() < cosmos_core::units::M_PER_LY
        };
        if near {
            send(ctx, Request::Visit { addr: at.clone().unwrap() });
        }
    }
    if due {
        let since = {
            let mut f = ctx.world.res_mut::<Frontier>();
            f.last_sync = time;
            f.version
        };
        send(ctx, Request::Sync { pos: view.eye.galaxy().to_array(), at, since });
    }
}
