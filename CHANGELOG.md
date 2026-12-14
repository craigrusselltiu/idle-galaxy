# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## v0.3.0 - 2026-12-14

### Added

- Idle Galaxy: the game is now a single-player real-time strategy game. One Terran home
  world, thirteen buildings, twenty units, three rival factions and Drifter camps in a
  cluster of about thirty systems.
- A special building and unit for each of the nine kinds of world.
- Fleets with Raid, Invade, Colonize and Reinforce missions, a fleet planner that shows the
  odds, and battles fought in orbit and then on the ground, with retreat.
- Rivals that raid you, a warning when they launch, and four kinds of defense.
- Fourteen goals that lead from the first Mine to the three capitals.
- Models for every building, unit and ship, drawn on the planet at the colony and as
  thumbnails in the interface. Detail grows as you zoom in and falls away as you zoom out.
- Battle and build effects: drop pods, beams, blasts, shield flares, camera shake, loot
  flying to the bank, and sounds for them.
- A cluster map with holders' colours, capitals, battles, fleets in flight and range rings.

### Changed

- Renamed from Cosmos. The save is `%APPDATA%\IdleGalaxy\save.json` (`idle-galaxy.` keys in
  a browser), the environment variables are `GALAXY_*`, the crates `galaxy_core` and
  `galaxy_sim`.
- Star systems are drawn as orreries, with large planets close to their star, and the wheel
  carries through every scale, so systems and planets are easy to find and reach.
- The interface is new throughout: Barlow Condensed, cut-corner plates, stroke icons, short
  labels.
- Planets are stylized, with terraced colours and seeded palettes.
- Rendering does less work a frame: the galaxy backdrop is baked to a panorama and reused,
  the planet shader samples far less noise and drops octaves with distance, and the galaxy's
  star points are skipped when you are inside it.
- The first world is always Terran, and Command gives a small income of every resource on
  any world, so a game can no longer stall on a world that yields nothing useful.

### Removed

- Other pilots, Nostr relays, signed logbooks, place links and addresses: the game is
  single-player.
- The Frontier claim and module rules, replaced by colonies.
- The Inter font files.

## v0.2.0 - 2026-12-14

### Added

- A browser build on a static page (GitHub Pages): WebAssembly on Fowlr's web host, WebGPU
  with a WebGL 2 fallback, Web Audio, a loading cover and an "Enter the galaxy" button.
- Other pilots without a server: signed logbooks and whereabouts over public Nostr relays,
  merged so the earliest discovery or claim of a place wins, with news when a claim loses.
- Links to places: the page's link follows where you are, opening or pasting one flies
  there, and `C` and Copy put the link on the clipboard.
- Test tools for the browser build: a local relay, bot pilots and a headless driver
  (`tools/web`), and `cosmos_core`'s `where` example.
- A README for players, with a screenshot, and third-party notices (`THIRD_PARTY.md`).

### Changed

- The Frontier runs in the game and saves after each change (localStorage in a browser,
  `%APPDATA%\Cosmos` on the desktop); pilots are secp256k1 keys.
- Pilots get distinct colours (large ids no longer round to one hue).

### Removed

- `cosmos-server` and its TCP connection, and the Python test pilots; `COSMOS_SERVER`,
  `COSMOS_OFFLINE` and `COSMOS_PILOT` (see `COSMOS_DATA`).

## v0.1.0 - 2026-12-14

### Added

- A seeded barred-spiral galaxy of stars in sectors, from its arms down to single planets,
  in one continuous zoom with spring-driven travel.
- Stars with granulation, limb darkening and coronas; planets of nine kinds with relief,
  biomes, oceans with glint, clouds and their shadows, craters, city lights, lava glow,
  scattering atmospheres and shadowed rings.
- Interface: breadcrumb (clickable), hover labels, planet markers, an inspector card with
  live facts, the Inter typeface, toasts, a help card (`F1`) and photo mode (`P`).
- Addresses for every star and planet: `C` copies one, `V` flies to one, and the inspector
  shows it with a Copy button.
- Synthesised sound: ambient beds that cross-fade with scale, interface and Frontier sounds,
  and `M` to mute.
- The Frontier: a server that checks every place against the seed, with pilots and call
  signs, discovery and naming, claims within jump range, bases with five kinds of module
  built over real time, resources that accrue while you are away, and other pilots shown
  live with trails.
- `G` for the galaxy view, `H` to fly home, `Backspace` as `Esc`.
- Tools: hidden-desktop screenshots, scripted journeys and frame-rate samples
  (`tools/capture`), the sound synthesiser (`tools/sfx`) and test pilots (`tools/frontier`).
