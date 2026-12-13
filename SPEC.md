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

Planned.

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

Planned.

- **Seed.** One 64-bit seed for the galaxy. Every value below is a pure function of the seed
  and an address, using a fixed hash (no platform random source), so it is identical on every
  machine and in the server.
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
- **Addresses.** `<sector>-<star>[-<planet>[-<moon>]]`, written as short base-32 groups
  such as `K7Q2-9F-03`. `C` copies the address of the current place, `V` travels to the
  address on the clipboard.

## 4. Rendering

Planned. Everything is drawn by Cosmos's own WGSL shaders through Fowlr's game meshes,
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

Planned. Every sound is synthesised by `tools/sfx` and committed as Ogg or WAV under
`assets/audio/`; none is downloaded.

- An ambient score whose layers cross-fade with scale: deep space, system, orbit, surface.
- Interface sounds for hover, select, travel, arrival, claim and timer completion.
- Travel: a rising whoosh whose pitch follows speed; a soft boom on arrival.
- Surface: wind whose strength follows atmosphere density, footsteps and jetpack.

## 6. Interface

Planned.

- **Breadcrumb** at the top left: Galaxy > Sector > Star > Planet. Each crumb travels there.
- **Inspector** on the right for the selected object: name, class, discoverer, owner, facts,
  resources and actions. It slides in on selection and out on deselection.
- **Hover labels** on stars and planets, with the distance.
- **Frontier bar** at the top right: resources, with a fill bar for each storage, and timers.
- **Photo mode** (`P`): hides the interface, frees the camera and offers exposure, field
  of view and a capture button.
- **Help** (`F1`): every key in one overlay.
- Typography from shipped fonts; one accent colour; motion on every state change, 150 to
  300 ms, eased.

### Controls

| Input | Action |
|---|---|
| Left drag | Orbit the focus |
| Wheel | Zoom (logarithmic) |
| Click | Select |
| Double-click, `Enter` | Travel to the selection |
| `Esc`, `Backspace` | Up one scale; closes an open panel first |
| `M` | Galaxy view |
| `H` | Travel home (your first claimed planet) |
| `C` / `V` | Copy address / travel to the address on the clipboard |
| `Tab` | Cycle nearby objects |
| `P` | Photo mode |
| `F1` | Help |
| `F11` | Fullscreen |
| On a surface: `W` `A` `S` `D`, `Space`, `Shift`, right drag | Walk, jetpack, run, look |

## 7. Frontier (online)

Planned. A small server holds what players change; the universe itself is never sent,
because every client generates it from the seed.

- **Pilots.** The first run creates an anonymous pilot: a random token stored locally, and a
  call sign the player picks.
- **Discovery.** The first pilot to reach a star or planet is its discoverer and can name it
  once. Names are shown to everyone. Names are 3 to 24 letters, digits, spaces and hyphens.
- **Claims.** A pilot can claim an unclaimed planet they are orbiting. The first claim is
  free; each further claim costs resources and must be within jump range of an existing one.
- **Bases.** A claimed planet has slots for modules: Extractor (the planet's resource),
  Solar array (energy, stronger near hot stars), Silo (storage), Habitat (raises the slot
  count) and Beacon (raises jump range). Building or upgrading takes real time: minutes at
  first, hours later.
- **Resources.** Ore, Water, Biomass, Helium-3 and Energy. Production accrues while you are
  away, up to storage, so a full silo is a reason to return.
- **Jump range.** Travel beyond a set distance from your claims costs Helium-3, so resources
  widen how far you can explore.
- **Presence.** Pilots online appear as moving lights with trails, in the galaxy view and in
  the same system, and their call sign on hover. Positions are sent about twice a second and
  smoothed.
- **The map.** Claimed systems glow in their owner's colour in the galaxy view.
- **Offline.** Without the server the whole universe still works; Frontier panels say so.
- The server is local by default (`127.0.0.1:7777`). Hosting it publicly is a separate,
  explicit step.

## 8. Project layout

| Path | Holds |
|---|---|
| `src/` | The game: a Fowlr module, reloaded while it runs |
| `crates/cosmos_core` | Seeded generation, noise, orbits, addresses; optimised even in development builds |
| `crates/cosmos_proto` | Messages between the game and the server |
| `server/` | The Frontier server |
| `assets/shaders/` | WGSL |
| `assets/audio/` | Synthesised sound |
| `tools/sfx` | The sound synthesiser |
| `fowlr` | A link to the Fowlr checkout the game builds against; `fowlr.rev` names its revision |

## 9. Not in the game

Combat, ship building, trading between players, chat, mobile, a web build, VR.
