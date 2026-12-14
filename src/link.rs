//! The Frontier, run here: the game keeps its own copy of what pilots found, named, claimed
//! and built, answers its own requests and saves after each change. In a browser, a relay
//! carries this pilot's logbook and whereabouts to others and theirs back (relay.rs).

use crate::nostr::{self, Key};
use crate::platform;
use cosmos_proto::state::{now, State};
use cosmos_proto::{Reply, Request};
use fowlr::prelude::*;
use std::collections::VecDeque;

const STATE: &str = "frontier.json";
const KEY: &str = "pilot.key";

#[derive(Component, Default)]
#[fowlr(transient)]
pub struct Link {
    #[fowlr(skip)]
    inner: Option<Inner>,
}

struct Inner {
    state: State,
    session: Option<u32>,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    me: u32,
    replies: VecDeque<Reply>,
    first_run: bool,
    saved_at: f64,
    /// Where we were last reported to be, for the relay.
    whereabouts: Option<([f64; 3], Option<String>)>,
    #[cfg(target_arch = "wasm32")]
    relay: crate::relay::Relay,
    #[cfg(target_arch = "wasm32")]
    book_sent: String,
    #[cfg(target_arch = "wasm32")]
    book_at: f64,
    #[cfg(target_arch = "wasm32")]
    seen_at: f64,
}

fn wall() -> f64 {
    crate::universe::wall_seconds()
}

/// This machine's pilot key: made once and kept.
fn key() -> Key {
    if let Some(key) = platform::load(KEY).and_then(|t| nostr::unhex::<32>(&t)).and_then(|s| Key::from_secret(&s)) {
        return key;
    }
    loop {
        let secret = platform::random();
        if let Some(key) = Key::from_secret(&secret) {
            platform::save(KEY, &nostr::hex(&secret));
            return key;
        }
    }
}

impl Link {
    /// Loads the saved Frontier and enters it as this machine's pilot; the first reply is
    /// the welcome.
    pub fn open() -> Link {
        let saved = platform::load(STATE);
        let first_run = saved.is_none();
        let state = saved.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let key = key();
        let me = key.pilot();
        let token = nostr::hex(&key.public);
        let mut inner = Inner {
            state,
            session: None,
            me,
            replies: VecDeque::new(),
            first_run,
            saved_at: wall(),
            whereabouts: None,
            #[cfg(target_arch = "wasm32")]
            book_sent: String::new(),
            #[cfg(target_arch = "wasm32")]
            book_at: f64::MIN,
            #[cfg(target_arch = "wasm32")]
            seen_at: f64::MIN,
            #[cfg(target_arch = "wasm32")]
            relay: crate::relay::Relay::new(key),
        };
        inner.send(Request::Hello { token, callsign: None, pilot: me });
        Link { inner: Some(inner) }
    }

    pub fn first_run(&self) -> bool {
        self.inner.as_ref().is_some_and(|i| i.first_run)
    }

    pub fn send(&mut self, body: Request) {
        if let Some(i) = &mut self.inner {
            i.send(body);
        }
    }

    pub fn poll(&mut self) -> Vec<Reply> {
        self.inner.as_mut().map_or_else(Vec::new, Inner::poll)
    }

    /// Relays connected and tried; none on the desktop.
    pub fn relays(&self) -> (usize, usize) {
        #[cfg(target_arch = "wasm32")]
        if let Some(i) = &self.inner {
            return i.relay.status();
        }
        (0, 0)
    }
}

impl Inner {
    fn send(&mut self, body: Request) {
        let action = !matches!(body, Request::Sync { .. } | Request::Hello { .. });
        if let Request::Sync { pos, at, .. } = &body {
            self.whereabouts = Some((*pos, at.clone()));
        }
        let reply = self.state.handle(&mut self.session, body, now());
        if action {
            self.save();
        }
        self.replies.push_back(reply);
    }

    fn save(&mut self) {
        if let Ok(text) = serde_json::to_string(&self.state) {
            platform::save(STATE, &text);
        }
        self.state.dirty = false;
        self.saved_at = wall();
    }

    fn poll(&mut self) -> Vec<Reply> {
        let t = wall();
        #[cfg(target_arch = "wasm32")]
        self.share(t);
        if self.state.dirty && t - self.saved_at > 5.0 {
            self.save();
        }
        self.replies.drain(..).collect()
    }

    /// Hears other pilots and tells them about this one.
    #[cfg(target_arch = "wasm32")]
    fn share(&mut self, t: f64) {
        use crate::relay::Heard;
        for heard in self.relay.tick(t) {
            match heard {
                Heard::Book { pilot, book, published } => {
                    for news in self.state.merge(pilot, book, published) {
                        self.replies.push_back(Reply::Done { message: news });
                    }
                }
                Heard::Seen { pilot, callsign, pos, at } => self.state.glimpse(pilot, &callsign, pos, at),
            }
        }
        if self.relay.status().0 == 0 {
            return;
        }
        if t - self.book_at >= 3.0 {
            self.book_at = t;
            let book = serde_json::to_string(&self.state.logbook(self.me)).unwrap_or_default();
            if book != self.book_sent {
                self.relay.send_book(&book, t);
                self.book_sent = book;
            }
        }
        if t - self.seen_at >= 2.0 && platform::visible() {
            if let Some((pos, at)) = self.whereabouts.clone() {
                self.seen_at = t;
                let callsign = self.state.pilots.iter().find(|p| p.id == self.me).map(|p| p.callsign.clone()).unwrap_or_default();
                self.relay.send_seen(&callsign, pos, at.as_deref(), t);
            }
        }
    }
}
