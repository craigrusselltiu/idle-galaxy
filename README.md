# Idle Galaxy

**Play: <https://craigrusselltiu.github.io/idle-galaxy/>**

A real-time strategy game for the browser and the desktop. You start on one world in a
cluster of thirty star systems. Build it up, raise troops and ships, raid your neighbours
for what they have stockpiled, take their worlds, and finish by taking the three rival
capitals. Your colonies keep producing while the game is closed.

![A colony under its shield, with its fleet in orbit](docs/idle-galaxy.jpg)

It runs in any browser with WebGPU or WebGL 2. The game is saved in the browser's storage,
so clearing the site's data starts a new game.

## How it plays

1. **Build.** Mines, Biodomes, Skimmers and Reactors make ore, biomass, helium-3 and energy.
   Command raises how far everything else can go.
2. **Arm.** A Barracks trains troops and a Shipyard builds ships. Every kind of world has one
   building and one unit of its own, so what you can field depends on what you hold.
3. **Raid.** Pick a world, pick Raid or Invade, choose who goes, launch. Fleets fight in
   orbit, then troops land. Raids bring loot home; invasions keep the world.
4. **Hold.** Rivals raid back. Turrets, Batteries, Shields and a Bastion keep what you built.

## Controls

| Input | Action |
|---|---|
| Left drag | Orbit |
| Wheel | Zoom from the galaxy down to a colony |
| Click | Go to a system or world |
| Click a tile | Build, or queue a unit (`Shift`: five; right click: take one off) |
| `1` `2` `3` | Build, Troops, Ships |
| `H` / `Tab` | Home / next world of yours |
| `M` | Cluster map |
| `Esc` | Back out |
| `P` | Photo mode |
| `F11` | Fullscreen |

The full rules are in [SPEC.md](SPEC.md).

<details>
<summary>Build from source</summary>

Idle Galaxy runs on Fowlr, a Rust game engine that is not public yet, so building needs
access to it: `fowlr/` must point at a Fowlr checkout of the revision in `fowlr.rev`.

```
fowlr dev .            # the desktop game, reloaded as you edit
tools/web/build.sh     # the browser build, into out/site
cargo test --workspace # rules, generation and shader checks
```

The browser build needs the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` 0.2.130.
The desktop game reads:

| Variable | Effect |
|---|---|
| `GALAXY_DATA` | Folder for the save, default `%APPDATA%\IdleGalaxy` |
| `GALAXY_SEED` | Seed for a new game |
| `GALAXY_FRESH` | Ignore the save and start a new game |
| `GALAXY_MUTE` | No sound |

</details>

## License

Idle Galaxy has no license yet, so all rights are reserved. The font and Rust crates in the
browser build are listed with their licenses in [THIRD_PARTY.md](THIRD_PARTY.md).
