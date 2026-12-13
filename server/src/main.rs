//! The Frontier server: holds what players change (names, claims, bases, banks) and relays
//! where pilots are. The universe itself is generated from the seed on both sides.
//!
//!     cosmos-server [--bind 127.0.0.1:7777] [--data frontier.json]

mod rules;

use cosmos_proto::{Envelope, Reply, Request};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() {
    let mut bind = cosmos_proto::DEFAULT_SERVER.to_string();
    let mut data = PathBuf::from("frontier.json");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--bind" => bind = args.next().expect("--bind needs an address"),
            "--data" => data = PathBuf::from(args.next().expect("--data needs a path")),
            _ => {
                eprintln!("usage: cosmos-server [--bind ADDR] [--data FILE]");
                std::process::exit(2);
            }
        }
    }
    let state = rules::State::load(&data);
    println!("Frontier: {} pilots, {} places, listening on {bind}", state.pilots.len(), state.places.len());
    let shared = Arc::new(Mutex::new(state));

    // Save every few seconds when something changed.
    {
        let shared = shared.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(3));
            let mut s = shared.lock().unwrap();
            if s.dirty {
                if let Err(e) = s.save(&data) {
                    eprintln!("save failed: {e}");
                }
                s.dirty = false;
            }
        });
    }

    let listener = TcpListener::bind(&bind).unwrap_or_else(|e| panic!("cannot listen on {bind}: {e}"));
    for stream in listener.incoming().flatten() {
        let shared = shared.clone();
        std::thread::spawn(move || serve(stream, shared));
    }
}

fn serve(stream: TcpStream, shared: Arc<Mutex<rules::State>>) {
    let _ = stream.set_nodelay(true);
    let Ok(mut out) = stream.try_clone() else {
        return;
    };
    let mut pilot = None;
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else {
            break;
        };
        let reply = match serde_json::from_str::<Envelope<Request>>(&line) {
            Ok(req) => {
                let now = rules::now();
                let body = shared.lock().unwrap().handle(&mut pilot, req.body, now);
                Envelope { id: req.id, body }
            }
            Err(e) => Envelope { id: 0, body: Reply::Refused { reason: format!("bad request: {e}") } },
        };
        let mut text = serde_json::to_string(&reply).unwrap();
        text.push('\n');
        if out.write_all(text.as_bytes()).is_err() {
            break;
        }
    }
}
