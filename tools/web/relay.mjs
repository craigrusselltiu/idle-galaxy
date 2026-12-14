// A small Nostr relay for tests: keeps the newest replaceable event per author and d tag,
// passes ephemeral events on, and answers subscriptions by kinds, #d, #t, authors and since.
//   node tools/web/relay.mjs [port]
import { WebSocketServer } from "ws";

const port = Number(process.argv[2] || 7447);
const stored = new Map();
const subs = new Map();

const tag = (e, name) => e.tags.filter((t) => t[0] === name).map((t) => t[1]);
const matches = (f, e) =>
  (!f.kinds || f.kinds.includes(e.kind)) &&
  (!f.authors || f.authors.includes(e.pubkey)) &&
  (!f.since || e.created_at >= f.since) &&
  Object.keys(f).filter((k) => k.startsWith("#")).every((k) => tag(e, k.slice(1)).some((v) => f[k].includes(v)));

const server = new WebSocketServer({ port, host: "127.0.0.1" });
server.on("connection", (ws) => {
  subs.set(ws, new Map());
  ws.on("close", () => subs.delete(ws));
  ws.on("message", (data) => {
    let msg;
    try { msg = JSON.parse(data); } catch { return; }
    const [type, ...rest] = msg;
    if (type === "EVENT") {
      const e = rest[0];
      ws.send(JSON.stringify(["OK", e.id, true, ""]));
      if (e.kind >= 30000 && e.kind < 40000) {
        const key = `${e.pubkey}:${e.kind}:${tag(e, "d")[0] || ""}`;
        const old = stored.get(key);
        if (old && old.created_at > e.created_at) return;
        stored.set(key, e);
      }
      for (const [peer, filters] of subs) {
        for (const [id, fs] of filters) if (fs.some((f) => matches(f, e))) peer.send(JSON.stringify(["EVENT", id, e]));
      }
    } else if (type === "REQ") {
      const [id, ...filters] = rest;
      subs.get(ws).set(id, filters);
      for (const e of stored.values()) if (filters.some((f) => matches(f, e))) ws.send(JSON.stringify(["EVENT", id, e]));
      ws.send(JSON.stringify(["EOSE", id]));
    } else if (type === "CLOSE") {
      subs.get(ws).delete(rest[0]);
    }
  });
});
console.log(`relay on ws://127.0.0.1:${port}`);
