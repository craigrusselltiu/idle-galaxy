//! The Frontier from the game's side: the pilot, what the Frontier has said, and the requests
//! the interface makes. The Frontier itself runs in the game (link.rs).

use crate::cam::Cam;
use crate::hud::Frame;
use crate::link::Link;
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
    /// True when this machine had no saved Frontier.
    #[fowlr(skip)]
    pub first_run: bool,
    /// Relays connected and tried (browser only).
    #[fowlr(skip)]
    pub relays: (usize, usize),
    /// Frontier time (unix seconds) and the wall time it arrived at.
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

impl Frontier {
    /// The Frontier's clock now, estimated from the last sync.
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

/// Sends a request to the Frontier; false before it is open.
pub fn send(ctx: &mut Ctx, body: Request) -> bool {
    if !ctx.world.res::<Frontier>().online || !ctx.world.has_res::<Link>() {
        return false;
    }
    ctx.world.res_mut::<Link>().send(body);
    true
}

pub fn update(ctx: &mut Ctx) {
    if !ctx.world.has_res::<Link>() {
        let link = Link::open();
        let first_run = link.first_run();
        ctx.world.set(link);
        let mut f = ctx.world.res_mut::<Frontier>();
        f.online = true;
        f.first_run = first_run;
        f.version = 0;
    }
    let time = ctx.time;
    let replies = ctx.world.res_mut::<Link>().poll();
    let relays = ctx.world.res::<Link>().relays();
    ctx.world.res_mut::<Frontier>().relays = relays;
    for reply in replies {
        match reply {
            Reply::Welcome { pilot, callsign, colour, .. } => {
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
                        "Lost" => "refused",
                        _ => "build",
                    });
                    let good = first != "Lost";
                    f.say(message, good, time);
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
