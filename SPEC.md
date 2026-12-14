# Cosmos specification

Cosmos is a whole galaxy you can fly through, from a view of its spiral arms down to the
grass on a planet, with no loading screens. It is a native game built on the Fowlr engine.
A shared online layer, the **Frontier**, lets players name what they discover, claim
planets, build bases that produce resources over real time, and see each other fly.

Each section is marked **Built** or **Planned**. A feature not described here is not in the
game.

## 1. Pillars

1. **One continuous zoom.** Galaxy, star system, planet and surface are one camera moving
   through scales. Nothing pops, fades to black or loads.
2. **It looks unreal and runs smoothly.** Every pass is chosen for its look per millisecond.
   Target: 60 fps or better at 2560x1440 on an RTX 3060, measured, not assumed.
3. **Every place is real and permanent.** The universe comes from one seed. A place has an
   address, and the same address shows the same place on every machine, forever.
4. **A reason to come back.** Bases produce while you are away; storage fills; upgrades
   finish on timers; other players change the map.

## 2. Scales and the camera

Built for the galaxy, system and planet scales. The surface scale is Planned.

| Scale | Unit in game code | What you see | Origin of the camera frame |
|---|---|---|---|
| Galaxy | light year | The disc, arms, dust lanes, nearby stars as points | Galaxy centre |
| System | astronomical unit | The star as a sphere, orbits, planets as discs then spheres | The star |
| Planet | kilometre | The planet with atmosphere, clouds, rings and moons | The planet's centre |
| Surface | metre | Terrain, sky, sun, weather | A point on the surface, re-anchored as you move |

- Positions are `f64` in game code. Every frame the renderer gets positions relative to the
  camera as `f32`, so precision is the same at every scale.
- The camera has a **focus** (an object or a point) and a **distance**. Zooming changes the
  distance on a logarithmic scale; one wheel notch is the same proportion at every scale.
- Moving between scales re-anchors the frame when the camera is close enough that the child
  object fills a set share of the view. The re-anchor changes no pixel.
- Camera motion uses critically damped springs: no linear tweens, no overshoot, no snap.
  Travel to a far target follows a path that pulls back to show both ends, then dives.

## 3. The universe

Built, except moons (Planned).

- **Seed.** One 64-bit seed for the galaxy. Every value below is a pure function of the seed
  and an address, using a fixed hash (no platform random source), so it is identical on every
  machine and in every copy of the Frontier.
- **Galaxy.** A barred spiral about 100,000 light years across: a bulge, a bar, four
  logarithmic arms, a thin disc and a halo. A density function gives the star count of any
  cube of space.
- **Sectors.** Space is cut into cubes 64 light years on a side. A sector's stars are
  generated from its coordinates when the camera comes near, and dropped when it leaves.
- **Stars.** Class O, B, A, F, G, K, M, white dwarf, neutron star and black hole, weighted
  toward what looks good while keeping the real order of frequency. Class sets colour,
  radius, brightness and the number and kind of planets.
- **Planets.** Up to nine per star, each with an orbit, a day length, an axial tilt, and a
  type: terran, ocean, desert, arctic, lava, toxic, barren, gas giant or ice giant. Type sets
  the terrain, palette, atmosphere, clouds, rings and resources. Planets can have moons.
- **Addresses.** `SSSS-SSSS-II[-P]`: eight base-32 letters for the sector, two for the star
  and the planet's number from 1, such as `11YR-021E-01-4`. Reading one forgives case and
  look-alike letters (`O` for `0`, `I` and `L` for `1`, `U` for `V`). `C` copies the address
  of the selection (or of where you are), `V` travels to the address on the clipboard, and
  the inspector shows it with a Copy button.

## 4. Rendering

Built: sky, stars, bodies and atmosphere, and a final pass with lens fringing, vignette and
grain. Planned: glow, bloom, lens flare, surface terrain. Everything is drawn by Cosmos's own WGSL shaders through Fowlr's game meshes,
offscreen layers and final pass. The engine is not changed.

| Pass | What it draws | Notes |
|---|---|---|
| Sky | Galaxy volume, background stars, nebulae | Full-screen, ray-marched, at reduced resolution when far from the galaxy |
| Stars | Nearby stars as camera-facing glows | One mesh rebuilt each frame from the visible sector stars |
| Bodies | Stars, planets, moons, rings, terrain | Camera-relative meshes, reversed depth |
| Atmosphere | Rayleigh and Mie scattering, aerial perspective | Reads the bodies' depth |
| Glow | Bright parts only, at quarter resolution | Feeds the bloom chain |
| Bloom | Several downsample and upsample stages | Offscreen layers sampling the stage before |
| Final | Bloom, lens flare, exposure, filmic tone curve, grain, vignette | Fowlr's one final pass; the interface draws after it |

- **Stars.** Animated surface granulation, limb darkening, a corona and flares; class colour
  from black-body temperature.
- **Planets.** Terrain from layered noise on the sphere, the same function on the CPU (for
  height and collision) and in shaders (for colour and fine detail). Oceans with Fresnel and
  sun glint, clouds that cast shadows, city lights on the night side of claimed planets,
  rings with shadows, gas giant bands and storms.
- **Surface.** A quadtree of terrain patches on the cube-sphere, refined around the camera
  within a per-frame time budget, so the planet seen from orbit and the ground under your
  feet are the same mesh.
- **Day and night.** Planets turn; the sky colour, sunsets and the stars at night all come from
  the same scattering model.

## 5. Sound

Every sound is synthesised by `tools/sfx/make.py` and committed as Ogg under
`assets/sounds/`; none is downloaded.

- Built: two seamless 64-second ambient beds, deep space and system, that cross-fade with
  scale. Orbit and surface beds are Planned.
- Built: interface sounds for hover, select, back, travel and arrival, and Frontier sounds
  for discovery, claim, build, collect, a finished module and a refusal.
- `M` mutes and unmutes everything.
- Planned: travel whoosh whose pitch follows speed; surface wind, footsteps and jetpack.

## 6. Interface

Built.

- **Breadcrumb** at the top left: Galaxy > Star > Planet (or Deep space). Clicking a crumb
  travels there.
- **Inspector** on the right for the selected object: name, class, address, facts,
  discoverer, owner, resources and actions. It slides in on selection and out on
  deselection.
- **Hover labels** on stars and planets. Planets too small to see get a ring marker and a
  name; markers and labels that would overlap are left out.
- **Frontier bar** at the top right: your colour and call sign (click it to change it), how
  many pilots are online, and your five resources. Results of actions appear as a toast
  above the hints.
- **Photo mode** (`P`): hides the whole interface until `P` is pressed again.
- **Help** (`F1`): the controls and how the Frontier works, in one card. It opens by itself
  on a first run; a click, `F1` or `Esc` closes it.
- Typography from shipped fonts; one accent colour; motion on every state change, 150 to
  300 ms, eased.

### Controls

| Input | Action |
|---|---|
| Left drag | Orbit the focus |
| Wheel | Zoom (logarithmic) |
| Click | Select |
| Double-click, `Enter` | Travel to the selection |
| `Esc`, `Backspace` | Clears the selection, else up one scale; closes the help first |
| `G` | Galaxy view |
| `H` | Travel home (a planet you hold) |
| `C` / `V` | Copy a link to the place (the address on the desktop) / travel to the address or link on the clipboard |
| `P` | Photo mode |
| `M` | Sound on or off |
| `F1` | Help |
| `F11` | Fullscreen |
| On a surface: `W` `A` `S` `D`, `Space`, `Shift`, right drag | Walk, jetpack, run, look (Planned) |

Keys do nothing while a text field has the keyboard.

## 7. Frontier (online)

Built. There is no server: each game holds its own copy of the Frontier and runs its rules
(`cosmos_proto::state`), saved after every change (browser localStorage, or
`%APPDATA%\Cosmos` on the desktop). The universe itself is never sent, because every copy
generates it from the seed, and every address that arrives is checked against the seed.

- **Pilots.** The first run makes a pilot: a secp256k1 key kept on that machine, a colour
  and a call sign such as `Pilot-3B36`. The pilot's id is the first four bytes of the public
  key. Clicking the call sign changes it (3 to 16 letters, digits and hyphens, not one
  already seen); what the pilot found and holds carries the new name.
- **Other pilots (browser).** Pilots meet through public Nostr relays (relay.damus.io,
  nos.lol, relay.primal.net, nostr.mom; `?relay=` in the page's link replaces them and
  `?ns=` the namespace, for tests). Every event is signed (BIP-340) and tagged `cosmos-1`:
  - a logbook (kind 30078, one per pilot, relays keep the newest): the call sign, up to 400
    discoveries (named ones first, then the newest) with when and the name, and every claim
    with when and its base. It is published within 3 seconds of a change.
  - whereabouts (kind 20780, ephemeral): call sign, position and what they are looking at,
    every 2 seconds while the page is visible. A pilot unheard for 15 seconds is gone.
- **Merging.** Another pilot's logbook merges into the local copy. Of two discoveries or
  claims of the same place the earlier wins (a tie goes to the lower id); nothing dated
  after its logbook was published counts, and bases that could not have been built are
  ignored. A pilot whose claim loses is told ("Lost Tidewater: Vega claimed it first").
  Pilots can lie about their own times: the Frontier trusts its players.
- **Discovery.** The first pilot to come within a light year of a star or planet after
  travelling there is its discoverer and can name it once, from the inspector. Names are
  shown to everyone in place of the catalogue name, which moves to the subtitle. Names are
  3 to 24 letters, digits, spaces and hyphens.
- **Claims.** A pilot can claim an unclaimed planet they are orbiting (within a light year).
  The first claim is free; each further claim costs resources and must lie within jump
  range of a planet they hold.
- **Bases.** A claimed planet starts with 3 slots for modules: Extractor (the planet's
  resource), Solar array (energy, stronger near hot stars), Silo (+500 storage a level),
  Habitat (+2 slots a level) and Beacon (+50 ly jump range a level). Modules go to level 5.
  Building or upgrading takes real time: a minute or more at first, hours at the top.
- **Resources.** Ore, Water, Biomass, Helium-3 and Energy. Production accrues while you are
  away, up to storage (300 each, more with silos); Collect moves it into your bank. A
  sound plays when a module finishes.
- **Jump range.** 80 ly plus 50 ly for each Beacon level, measured from any planet you hold.
  It limits claims only; travel is free everywhere.
- **Presence.** Other pilots appear as lights in their colour, eased between updates, with
  a fading trail, their call sign and what they are looking at. Clicking one selects that
  place. The Frontier bar says `linking` until a relay answers, then `linked` or how many
  pilots are online.
- **The map.** Claimed systems wear a ring in their owner's colour; claimed planets' markers
  take it too.
- **Desktop.** The desktop build keeps its Frontier on that machine and meets nobody.

## 8. The browser build

Built. The game runs on a static page (GitHub Pages) as WebAssembly, on Fowlr's web host:
WebGPU, or WebGL 2 where a browser has no WebGPU, with Web Audio for sound.

- **Page.** A cover with the title, a loading bar over the module and assets, and an "Enter
  the galaxy" button; sound starts on that click, as browsers require. The cover lifts once
  the first frames (which bake the galaxy) are drawn.
- **Links.** The page's link follows where you are (`.../#11YR-021E-01-4`). Opening a link
  with an address, or pasting one into the address bar, flies there. `C` and the inspector's
  Copy put that link on the clipboard; `V` reads an address or link pasted into the page.
- `tools/web/build.sh` builds the site into `out/site`; `tools/web/deploy.sh` publishes it to
  the `gh-pages` branch.

## 9. Project layout

| Path | Holds |
|---|---|
| `src/` | The game: a Fowlr module, reloaded while it runs |
| `crates/cosmos_core` | Seeded generation, noise, orbits, addresses; optimised even in development builds |
| `crates/cosmos_proto` | The Frontier's requests, rules and state, with merging |
| `web/` | The browser build: its entry crate and page |
| `shaders/` | WGSL sources; `assets/shaders/` holds them assembled |
| `assets/sounds/` | Synthesised sound |
| `assets/fonts/` | Inter, the interface type |
| `tools/sfx` | The sound synthesiser |
| `tools/capture` | Hidden-desktop runs: screenshots, scripted journeys, frame-rate samples |
| `tools/web` | Browser build and deploy scripts, a local Nostr relay, bot pilots and a headless driver |
| `fowlr` | A link to the Fowlr checkout the game builds against; `fowlr.rev` names its revision |

## 10. Not in the game

Combat, ship building, trading between players, chat, a mobile layout, VR.
