# Cosmos

A whole galaxy you can fly through, from its spiral arms down to a single planet, with no
loading screens. Every star and world comes from one seed, so every place has an address
that shows the same place on every machine. The Frontier lets pilots name what they
discover, claim planets, build bases that produce resources in real time, and see each other
fly, with no server: in a browser, pilots meet through public Nostr relays.

**Play it: <https://craigrusselltiu.github.io/cosmos/>** (a recent Chrome, Edge, Firefox or
Safari). Links carry places: <https://craigrusselltiu.github.io/cosmos/#11YR-021E-01-4>.

Built on the Fowlr engine. What the game is, in full: [SPEC.md](SPEC.md).

## Run

```
fowlr dev .                  # the desktop game, reloaded as you edit
tools/web/build.sh           # the browser build, into out/site (serve it with any static server)
tools/web/deploy.sh          # build and publish out/site to the gh-pages branch
```

The browser build needs the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` 0.2.130.
The desktop build keeps its Frontier on the machine and meets no other pilots.

## Controls

| Input | Action |
|---|---|
| Left drag | Orbit |
| Wheel | Zoom toward the pointer |
| Click | Select |
| Double-click, `Enter` | Travel to the selection |
| `Esc`, `Backspace` | Clear the selection, else back out a level |
| `G` | Galaxy view |
| `H` | Home: a planet you hold |
| `C` / `V` | Copy a link to a place / fly to an address or link pasted into the page |
| `P` | Photo mode |
| `M` | Sound on or off |
| `F1` | Help |
| `F11` | Fullscreen |

Clicking a breadcrumb flies back up to it; clicking your call sign changes it; clicking
another pilot selects what they are looking at.

## The Frontier

1. **Discover.** Be the first to reach a star or planet and your call sign is on it. Name it
   from the inspector.
2. **Claim.** Claim a planet you are orbiting. The first claim is free; later ones must lie
   within jump range (80 ly, more with Beacons) of a planet you hold.
3. **Build.** Extractors mine what the world yields, Solar arrays make energy, Silos store
   more, Habitats add slots, Beacons reach further. Builds take real time.
4. **Collect.** Bases keep producing while you are away, up to their storage.

## Testing the browser build

```
cd tools/web && npm install
node relay.mjs 7447                                   # a local Nostr relay
node bots.mjs 11YR-021E-01-4 8.0309,0.0576,2.9883     # two bot pilots near that planet
node drive.mjs ../../out/site out/shots steps.json    # headless Chromium, muted
```

Open the site with `?relay=ws://127.0.0.1:7447` to use the local relay. `cargo run -p
cosmos_core --example where -- ADDRESS` prints a star's position for the bots.

## Environment (desktop)

| Variable | Effect |
|---|---|
| `COSMOS_DATA` | Folder for the pilot key and the Frontier, default `%APPDATA%\Cosmos` |
| `COSMOS_ADDR` | An address to start at |
| `COSMOS_MUTE` | No sound |
| `COSMOS_GOTO=x,z[,planet[,distance]]` | Start at the first star with three or more planets in the sector at (x, 0, z) kly |
| `COSMOS_CAM=yaw,pitch,distance` | Start with a fixed camera |
