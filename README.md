# Cosmos

A whole galaxy you can fly through, from its spiral arms down to a single planet, with no
loading screens. Every star and world comes from one seed, so every place has an address
that shows the same place on every machine. The Frontier, a small shared server, lets
pilots name what they discover, claim planets, build bases that produce resources in real
time, and see each other fly.

Built on the Fowlr engine. What the game is, in full: [SPEC.md](SPEC.md).

## Run

```
fowlr dev .                               # the game, reloaded as you edit
cargo run -p cosmos-server --release      # the Frontier server, on 127.0.0.1:7777
```

The server keeps its state in `frontier.json` (`--data` changes it, `--bind` the address).
Without a server the universe still works; the Frontier panels say so and the game keeps
trying to connect.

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
| `C` / `V` | Copy an address / fly to the address on the clipboard |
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

## Environment

| Variable | Effect |
|---|---|
| `COSMOS_SERVER` | Server address, default `127.0.0.1:7777` |
| `COSMOS_OFFLINE` | Never connect |
| `COSMOS_PILOT` | Pilot token file, default `%APPDATA%\Cosmos\pilot.token` |
| `COSMOS_MUTE` | No sound |
| `COSMOS_GOTO=x,z[,planet[,distance]]` | Start at the first star with three or more planets in the sector at (x, 0, z) kly |
| `COSMOS_CAM=yaw,pitch,distance` | Start with a fixed camera |
