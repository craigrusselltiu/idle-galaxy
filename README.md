# Cosmos

**Play: <https://craigrusselltiu.github.io/cosmos/>**

Cosmos is a galaxy explorer for the browser. You zoom from a 100,000-light-year spiral down
to a single planet in one continuous move, with every star and world generated from one
seed. Claim the worlds you reach, build bases that keep producing while you are away, and
see other pilots flying in real time. There is no game server: pilots meet through
public Nostr relays.

![Saethaund IV, a claimed ocean world, with another pilot's light and trail passing by](docs/cosmos.jpg)

It runs in any browser with WebGPU or WebGL 2, such as a recent Chrome, Edge, Firefox or
Safari. Every place has a link, so you can share one:
<https://craigrusselltiu.github.io/cosmos/#11YR-021E-01-4>.

> [!NOTE]
> Your pilot and bases live in this browser's storage, so clearing the site's data starts a
> new pilot. Your call sign, discoveries, bases and position are public on the relays.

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

Click a breadcrumb to fly back up to it, your call sign to change it, or another pilot to
select what they are looking at.

## The Frontier

1. **Discover.** Be the first to reach a star or planet and your call sign stays on it. Name
   it from the inspector.
2. **Claim.** Claim a planet you are orbiting. The first claim is free; later ones must lie
   within jump range (80 ly, more with Beacons) of a planet you hold.
3. **Build.** Extractors mine what the world yields, Solar arrays make energy, Silos store
   more, Habitats add slots, Beacons reach further. Builds take real time.
4. **Collect.** Bases keep producing while you are away, up to their storage.

When two pilots claim the same place, the earlier claim wins. The full rules are in
[SPEC.md](SPEC.md).

<details>
<summary>Build from source</summary>

Cosmos runs on Fowlr, a Rust game engine that is not public yet, so building needs access
to it: `fowlr/` must point at a Fowlr checkout of the revision in `fowlr.rev`.

```
fowlr dev .            # the desktop game, reloaded as you edit
tools/web/build.sh     # the browser build, into out/site
```

The browser build needs the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` 0.2.130.
The desktop build keeps its Frontier on the machine and meets no other pilots. It reads:

| Variable | Effect |
|---|---|
| `COSMOS_DATA` | Folder for the pilot key and the Frontier, default `%APPDATA%\Cosmos` |
| `COSMOS_ADDR` | An address to start at |
| `COSMOS_MUTE` | No sound |
| `COSMOS_GOTO=x,z[,planet[,distance]]` | Start at the first star with three or more planets in the sector at (x, 0, z) kly |
| `COSMOS_CAM=yaw,pitch,distance` | Start with a fixed camera |

To test the browser build against a local relay and two bot pilots:

```
cd tools/web && npm install
node relay.mjs 7447
node bots.mjs 11YR-021E-01-4 8.0309,0.0576,2.9883
node drive.mjs ../../out/site out/shots steps.json
```

`drive.mjs` runs headless Chromium, muted; its header lists the steps it takes. Open the site
with `?relay=ws://127.0.0.1:7447` to use the local relay. `cargo run -p cosmos_core
--example where -- ADDRESS` prints the star position that `bots.mjs` needs.

</details>

## License

Cosmos has no license yet, so all rights are reserved. The font and Rust crates in the
browser build are listed with their licenses in [THIRD_PARTY.md](THIRD_PARTY.md).
