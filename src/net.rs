//! The line to the Frontier server: a thread that connects, sends requests and passes replies
//! back. It lives in a transient resource, so reloading the game's code drops it (stopping
//! and joining the thread) before the old code goes away.

use cosmos_proto::{Envelope, Reply, Request};
use fowlr::prelude::*;
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

pub enum Event {
    Online,
    Offline,
    Reply(Envelope<Reply>),
}

#[derive(Component, Default)]
#[fowlr(transient)]
pub struct Net {
    #[fowlr(skip)]
    link: Option<Link>,
}

struct Link {
    tx: Sender<Envelope<Request>>,
    rx: Receiver<Event>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Link {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Net {
    /// Starts the line to `server` (host:port).
    pub fn start(server: &str) -> Net {
        let (tx, requests) = channel();
        let (events, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let addr = server.to_string();
        let flag = stop.clone();
        let thread = std::thread::Builder::new()
            .name("cosmos-net".into())
            .spawn(move || run(&addr, &requests, &events, &flag))
            .ok();
        Net { link: Some(Link { tx, rx, stop, thread }) }
    }

    pub fn send(&self, id: u64, body: Request) {
        if let Some(l) = &self.link {
            let _ = l.tx.send(Envelope { id, body });
        }
    }

    pub fn poll(&self) -> Vec<Event> {
        self.link.as_ref().map_or_else(Vec::new, |l| l.rx.try_iter().collect())
    }
}

fn wait(stop: &AtomicBool, secs: f32) {
    let steps = (secs / 0.1) as u32;
    for _ in 0..steps {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn run(addr: &str, requests: &Receiver<Envelope<Request>>, events: &Sender<Event>, stop: &AtomicBool) {
    let mut announced_offline = false;
    while !stop.load(Ordering::Relaxed) {
        let target: Option<SocketAddr> = addr.to_socket_addrs().ok().and_then(|mut a| a.next());
        match target.map(|t| TcpStream::connect_timeout(&t, Duration::from_secs(1))) {
            Some(Ok(stream)) => {
                // Requests made while offline are stale; the game starts afresh on Online.
                while requests.try_recv().is_ok() {}
                let _ = events.send(Event::Online);
                session(stream, requests, events, stop);
                let _ = events.send(Event::Offline);
                announced_offline = true;
            }
            _ => {
                if !announced_offline {
                    let _ = events.send(Event::Offline);
                    announced_offline = true;
                }
            }
        }
        wait(stop, 3.0);
    }
}

fn session(mut stream: TcpStream, requests: &Receiver<Envelope<Request>>, events: &Sender<Event>, stop: &AtomicBool) {
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
    let mut pending = Vec::new();
    let mut chunk = [0u8; 16384];
    while !stop.load(Ordering::Relaxed) {
        while let Ok(req) = requests.try_recv() {
            let Ok(mut line) = serde_json::to_string(&req) else {
                continue;
            };
            line.push('\n');
            if stream.write_all(line.as_bytes()).is_err() {
                return;
            }
        }
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(n) => {
                pending.extend_from_slice(&chunk[..n]);
                while let Some(end) = pending.iter().position(|&b| b == b'\n') {
                    let line: Vec<u8> = pending.drain(..=end).collect();
                    if let Ok(reply) = serde_json::from_slice::<Envelope<Reply>>(&line) {
                        let _ = events.send(Event::Reply(reply));
                    }
                }
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => return,
        }
    }
}
