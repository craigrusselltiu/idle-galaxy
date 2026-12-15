# Idle Galaxy

**Play: <https://craigrusselltiu.github.io/idle-galaxy/>**

A real-time strategy game for the browser and the desktop. You start on one world in a
cluster of thirty star systems. Build it up, raise troops and ships, trade with the friendly
factions, raid the hostile ones for what they have stockpiled, take their worlds, and finish
by taking every hostile capital. Your colonies keep working while the game is closed, and
what they made is waiting when you come back.

![A colony under its own sky, with its fleet overhead](docs/idle-galaxy.jpg)

It runs in any browser with WebGPU or WebGL 2. The game is saved in the browser's storage,
so clearing the site's data starts a new game.

## How it plays

A short tutorial points at what to press next. It can be skipped.

1. **Build.** Drag a building onto your world and let go: it goes wherever you put it, if
   the ground suits (a Terran colony builds on dry land, an Ocean colony on open water).
   Mines, Farms and Reactors make ore, food and energy. Command unlocks more buildings as it
   rises; nothing is shown before you can use it.
2. **Arm.** A Barracks trains troops and a Shipyard builds ships. Every kind of world has one
   building and one unit of its own, so what you can field depends on what you hold.
3. **Trade.** Factions marked with a green trade mark are friendly: build a Market and send
   Haulers to their ports for goods. Attack one and it turns hostile for good.
4. **Raid.** Factions marked with a red skull are hostile. Pick a world, pick Raid or Invade,
   choose who goes, launch. Fleets fight in orbit, then troops land. Raids bring loot home;
   invasions keep the world.
5. **Settle.** A Seeder founds a colony on an empty world, and you build it out the same way.
6. **Hold.** Hostile factions raid back. Turrets, Batteries, Shields, a Bastion and four
   special towers (Arc, Railgun, Frost, Repair) keep what you built.
7. **Come back.** Away, your colonies work at half pace for up to a day and put by up to ten
   times what your stores hold. While you watch a world of yours, salvage falls on it now and
   then: click it for goods, a minute of doubled output, or a building finished at once.
8. **Go again.** Capitals taken and worlds held earn stars. Leave for a new cluster and each
   star adds 25% to all you make there, against stronger rivals.

## Controls

| Input | Action |
|---|---|
| Left drag | Orbit |
| Wheel | Zoom from the galaxy down to a colony |
| Click | Go to a system or world; on your world, look at that spot or open salvage |
| Drag a building tile | Carry a new building onto the world and let go to build it there |
| Click a tile | Upgrade, or queue a unit (`Shift`: five; right click: take one off) |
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
