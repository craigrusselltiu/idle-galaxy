// Bot pilots for trying the Frontier in a browser: they publish logbooks and circle a place.
//   node tools/web/bots.mjs ADDRESS POSX,POSY,POSZ [--relay ws://127.0.0.1:7447] [--seconds 120]
// POS is the place's position in kly (shown by the game's tests); Vega circles close and holds
// the planet one in from ADDRESS's star, Nova circles the star further out.
import { schnorr } from "@noble/curves/secp256k1";
import { sha256 } from "@noble/hashes/sha256";
import { bytesToHex, randomBytes } from "@noble/hashes/utils";
import WebSocket from "ws";

const args = process.argv.slice(2);
const opt = (name, fallback) => { const i = args.indexOf(name); return i >= 0 ? args[i + 1] : fallback; };
const addr = args[0];
const pos = args[1].split(",").map(Number);
const relay = opt("--relay", "ws://127.0.0.1:7447");
const seconds = Number(opt("--seconds", 120));
const ns = opt("--ns", "cosmos-1");

function event(secret, kind, tags, content) {
  const pubkey = bytesToHex(schnorr.getPublicKey(secret));
  const created_at = Math.floor(Date.now() / 1000);
  const id = sha256(new TextEncoder().encode(JSON.stringify([0, pubkey, created_at, kind, tags, content])));
  return { id: bytesToHex(id), pubkey, created_at, kind, tags, content, sig: bytesToHex(schnorr.sign(id, secret, randomBytes(32))) };
}

const now = Math.floor(Date.now() / 1000);
const star = addr.split("-").slice(0, 3).join("-");
const bots = [
  { name: "Vega", secret: randomBytes(32), radius: 0.25 / 63241 / 1000, period: 40, at: addr,
    book: { callsign: "Vega", found: [{ addr: `${star}-1`, at: now - 3600, name: "Kestrel" }],
            held: [{ addr: `${star}-1`, since: now - 3600, base: { modules: [{ kind: "Extractor", level: 2, ready_at: now - 600 }, { kind: "Solar", level: 1, ready_at: now - 1200 }], stored: [0, 0, 0, 0, 0], stamp: now } }] } },
  { name: "Nova", secret: randomBytes(32), radius: 0.0006, period: 70, at: star,
    book: { callsign: "Nova", found: [], held: [] } },
];

const ws = new WebSocket(relay);
ws.on("open", () => {
  for (const b of bots) ws.send(JSON.stringify(["EVENT", event(b.secret, 30078, [["d", ns], ["t", ns]], JSON.stringify(b.book))]));
  const start = Date.now();
  const tick = setInterval(() => {
    const t = (Date.now() - start) / 1000;
    if (t > seconds) { clearInterval(tick); ws.close(); return; }
    for (const b of bots) {
      const a = (t / b.period) * Math.PI * 2;
      const p = [pos[0] + Math.cos(a) * b.radius, pos[1] + Math.sin(a * 0.5) * b.radius * 0.2, pos[2] + Math.sin(a) * b.radius];
      ws.send(JSON.stringify(["EVENT", event(b.secret, 20780, [["t", ns]], JSON.stringify({ c: b.name, p, a: b.at }))]));
    }
  }, 1000);
});
ws.on("error", (e) => { console.error(String(e)); process.exit(1); });
