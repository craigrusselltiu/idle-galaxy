//! The line to other pilots in a browser: WebSockets to a few public Nostr relays. Each
//! pilot publishes a signed logbook (relays keep the newest) and, every few seconds, where
//! they are (relays pass it on and keep nothing). Relays come from `?relay=` in the page's
//! link when given, so tests can run against a local one.

use crate::nostr::{self, Key, BOOK_KIND, SEEN_KIND};
use cosmos_proto::state::Logbook;
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

const RELAYS: [&str; 4] = ["wss://relay.damus.io", "wss://nos.lol", "wss://relay.primal.net", "wss://nostr.mom"];
/// Tags every event of this game, so a relay can be asked for just ours.
const NAMESPACE: &str = "cosmos-1";

/// What another pilot said.
pub enum Heard {
    Book { pilot: u32, book: Logbook, published: i64 },
    Seen { pilot: u32, callsign: String, pos: [f64; 3], at: Option<String> },
}

struct Socket {
    url: String,
    ws: Option<web_sys::WebSocket>,
    inbox: Rc<RefCell<VecDeque<String>>>,
    open: Rc<Cell<bool>>,
    closed: Rc<Cell<bool>>,
    subscribed: bool,
    retry_at: f64,
    backoff: f64,
    _handlers: Vec<Closure<dyn FnMut(JsValue)>>,
}

impl Socket {
    fn connect(&mut self) {
        self.close();
        let Ok(ws) = web_sys::WebSocket::new(&self.url) else {
            self.closed.set(true);
            return;
        };
        self.open.set(false);
        self.closed.set(false);
        self.subscribed = false;
        let inbox = self.inbox.clone();
        let on_message = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
            if let Some(text) = e.unchecked_into::<web_sys::MessageEvent>().data().as_string() {
                inbox.borrow_mut().push_back(text);
            }
        });
        let open = self.open.clone();
        let on_open = Closure::<dyn FnMut(JsValue)>::new(move |_| open.set(true));
        let closed = self.closed.clone();
        let on_close = Closure::<dyn FnMut(JsValue)>::new(move |_| closed.set(true));
        ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        ws.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        ws.set_onerror(Some(on_close.as_ref().unchecked_ref()));
        self._handlers = vec![on_message, on_open, on_close];
        self.ws = Some(ws);
    }

    fn close(&mut self) {
        if let Some(ws) = self.ws.take() {
            ws.set_onmessage(None);
            ws.set_onopen(None);
            ws.set_onclose(None);
            ws.set_onerror(None);
            let _ = ws.close();
        }
        self.open.set(false);
    }

    fn live(&self) -> bool {
        self.open.get() && !self.closed.get()
    }

    fn send(&self, message: &Value) {
        if let Some(ws) = self.ws.as_ref().filter(|_| self.live()) {
            let _ = ws.send_with_str(&message.to_string());
        }
    }
}

pub struct Relay {
    sockets: Vec<Socket>,
    key: Key,
    namespace: String,
    heard: HashSet<String>,
    /// The latest logbook event, sent again to each relay that (re)connects.
    book: Option<Value>,
}

impl Relay {
    pub fn new(key: Key) -> Relay {
        let mut urls = crate::platform::param("relay");
        if urls.is_empty() {
            urls = RELAYS.iter().map(|u| u.to_string()).collect();
        }
        let namespace = crate::platform::param("ns").pop().unwrap_or_else(|| NAMESPACE.to_string());
        let sockets = urls
            .into_iter()
            .map(|url| Socket {
                url,
                ws: None,
                inbox: Rc::default(),
                open: Rc::default(),
                closed: Rc::new(Cell::new(true)),
                subscribed: false,
                retry_at: 0.0,
                backoff: 2.0,
                _handlers: Vec::new(),
            })
            .collect();
        Relay { sockets, key, namespace, heard: HashSet::new(), book: None }
    }

    /// Relays connected, and relays tried.
    pub fn status(&self) -> (usize, usize) {
        (self.sockets.iter().filter(|s| s.live()).count(), self.sockets.len())
    }

    /// Keeps the lines up and returns what other pilots said since the last call.
    pub fn tick(&mut self, now: f64) -> Vec<Heard> {
        let mut lines = Vec::new();
        for s in &mut self.sockets {
            if s.closed.get() && now >= s.retry_at {
                s.retry_at = now + s.backoff;
                s.backoff = (s.backoff * 2.0).min(60.0);
                s.connect();
            }
            if s.live() && !s.subscribed {
                s.subscribed = true;
                s.backoff = 2.0;
                s.send(&json!(["REQ", "books", {"kinds": [BOOK_KIND], "#d": [self.namespace], "limit": 500}]));
                s.send(&json!(["REQ", "seen", {"kinds": [SEEN_KIND], "#t": [self.namespace], "since": now as i64 - 10}]));
                if let Some(book) = &self.book {
                    s.send(&json!(["EVENT", book]));
                }
            }
            lines.extend(s.inbox.borrow_mut().drain(..));
        }
        let mut heard = Vec::new();
        for line in lines {
            let Ok(Value::Array(parts)) = serde_json::from_str::<Value>(&line) else { continue };
            if parts.first().and_then(Value::as_str) != Some("EVENT") {
                continue;
            }
            let Some(event) = parts.get(2) else { continue };
            // The same event arrives from every relay: check and use it once.
            let Some(id) = event.get("id").and_then(Value::as_str) else { continue };
            if self.heard.len() > 20_000 {
                self.heard.clear();
            }
            if !self.heard.insert(id.to_string()) {
                continue;
            }
            let Some(e) = nostr::verify(event) else { continue };
            if e.public == self.key.public {
                continue;
            }
            let pilot = nostr::pilot_id(&e.public);
            match e.kind {
                BOOK_KIND => {
                    if let Ok(book) = serde_json::from_str::<Logbook>(&e.content) {
                        heard.push(Heard::Book { pilot, book, published: e.created_at });
                    }
                }
                SEEN_KIND if (now as i64 - e.created_at).abs() < 30 => {
                    let Ok(v) = serde_json::from_str::<Value>(&e.content) else { continue };
                    let pos: Option<Vec<f64>> = v.get("p").and_then(|p| serde_json::from_value(p.clone()).ok());
                    let Some(pos) = pos.filter(|p| p.len() == 3 && p.iter().all(|c| c.is_finite() && c.abs() < 1e3)) else { continue };
                    heard.push(Heard::Seen {
                        pilot,
                        callsign: v.get("c").and_then(Value::as_str).unwrap_or_default().to_string(),
                        pos: [pos[0], pos[1], pos[2]],
                        at: v.get("a").and_then(Value::as_str).map(str::to_string),
                    });
                }
                _ => {}
            }
        }
        heard
    }

    fn publish(&self, event: &Value) {
        for s in &self.sockets {
            s.send(&json!(["EVENT", event]));
        }
    }

    pub fn send_book(&mut self, content: &str, now: f64) {
        let tags = json!([["d", self.namespace], ["t", self.namespace]]);
        let event = self.key.event(BOOK_KIND, tags, content, now as i64, crate::platform::random());
        self.publish(&event);
        self.book = Some(event);
    }

    pub fn send_seen(&mut self, callsign: &str, pos: [f64; 3], at: Option<&str>, now: f64) {
        let content = json!({"c": callsign, "p": pos, "a": at}).to_string();
        let event = self.key.event(SEEN_KIND, json!([["t", self.namespace]]), &content, now as i64, crate::platform::random());
        self.publish(&event);
    }
}
