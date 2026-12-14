//! Nostr events: how a pilot's logbook and whereabouts reach other pilots through public
//! relays. A pilot is a secp256k1 key and every event is signed (BIP-340), so nobody can
//! speak for another pilot.

// Only the browser build talks to relays; the desktop build signs nothing yet.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use k256::schnorr::{Signature, SigningKey, VerifyingKey};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// A pilot's logbook: application data, one per pilot (relays keep the newest).
pub const BOOK_KIND: u32 = 30078;
/// Where a pilot is: ephemeral, so relays pass it on and keep nothing.
pub const SEEN_KIND: u32 = 20780;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let text = text.trim();
    if text.len() != N * 2 || !text.is_ascii() {
        return None;
    }
    let mut out = [0u8; N];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

/// A pilot's id in the Frontier: the first four bytes of their public key.
pub fn pilot_id(public: &[u8; 32]) -> u32 {
    u32::from_be_bytes([public[0], public[1], public[2], public[3]]).max(1)
}

pub struct Key {
    secret: SigningKey,
    pub public: [u8; 32],
}

/// An event's id: the hash of its canonical serialisation (NIP-01).
fn event_id(public: &str, created_at: i64, kind: u32, tags: &Value, content: &str) -> [u8; 32] {
    let text = json!([0, public, created_at, kind, tags, content]).to_string();
    Sha256::digest(text.as_bytes()).into()
}

impl Key {
    pub fn from_secret(bytes: &[u8; 32]) -> Option<Key> {
        let secret = SigningKey::from_bytes(bytes).ok()?;
        let public = secret.verifying_key().to_bytes().into();
        Some(Key { secret, public })
    }

    pub fn pilot(&self) -> u32 {
        pilot_id(&self.public)
    }

    /// A signed event, ready to send.
    pub fn event(&self, kind: u32, tags: Value, content: &str, created_at: i64, aux: [u8; 32]) -> Value {
        let public = hex(&self.public);
        let id = event_id(&public, created_at, kind, &tags, content);
        let sig = self.secret.sign_raw(&id, &aux).expect("a 32-byte message signs");
        json!({
            "id": hex(&id),
            "pubkey": public,
            "created_at": created_at,
            "kind": kind,
            "tags": tags,
            "content": content,
            "sig": hex(&sig.to_bytes()),
        })
    }
}

/// An event that passed its checks.
pub struct Event {
    pub public: [u8; 32],
    pub created_at: i64,
    pub kind: u32,
    pub content: String,
}

/// Checks an event's id and signature.
pub fn verify(e: &Value) -> Option<Event> {
    let public_hex = e.get("pubkey")?.as_str()?;
    let public: [u8; 32] = unhex(public_hex)?;
    let created_at = e.get("created_at")?.as_i64()?;
    let kind = u32::try_from(e.get("kind")?.as_u64()?).ok()?;
    let tags = e.get("tags")?;
    let content = e.get("content")?.as_str()?;
    let id = event_id(public_hex, created_at, kind, tags, content);
    if unhex::<32>(e.get("id")?.as_str()?)? != id {
        return None;
    }
    let sig = Signature::try_from(unhex::<64>(e.get("sig")?.as_str()?)?.as_slice()).ok()?;
    VerifyingKey::from_bytes(&public).ok()?.verify_raw(&id, &sig).ok()?;
    Some(Event { public, created_at, kind, content: content.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signed_event_verifies_and_a_changed_one_does_not() {
        let key = Key::from_secret(&[7u8; 32]).unwrap();
        let mut e = key.event(BOOK_KIND, json!([["d", "cosmos-1"]]), "{\"callsign\":\"Vega\"}", 1_700_000_000, [1u8; 32]);
        let ok = verify(&e).unwrap();
        assert_eq!(ok.public, key.public);
        assert_eq!(ok.content, "{\"callsign\":\"Vega\"}");
        e["content"] = json!("{\"callsign\":\"Nova\"}");
        assert!(verify(&e).is_none());
    }

    #[test]
    fn hex_round_trips() {
        let bytes = [0xab, 0x01, 0xff, 0x10];
        assert_eq!(unhex::<4>(&hex(&bytes)), Some(bytes));
        assert_eq!(unhex::<4>("zz"), None);
    }

    /// The BIP-340 test vector 0 (secret key 3, auxiliary randomness and message all zero).
    #[test]
    fn signatures_follow_bip340() {
        let mut secret = [0u8; 32];
        secret[31] = 3;
        let key = SigningKey::from_bytes(&secret).unwrap();
        assert_eq!(hex(&key.verifying_key().to_bytes()), "f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9");
        let sig = key.sign_raw(&[0u8; 32], &[0u8; 32]).unwrap();
        assert_eq!(
            hex(&sig.to_bytes()),
            "e907831f80848d1069a5371b402410364bdf1c5f8307b0084c55f1ce2dca821525f66a4a85ea8b71e482a74f382d2ce5ebeee8fdb2172f477df4900d310536c0"
        );
    }
}
