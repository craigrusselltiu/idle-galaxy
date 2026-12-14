# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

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
