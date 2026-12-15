# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## v0.7.0 - 2026-12-15

### Added

- Life in a working colony: chimney smoke, embers off fires, glints over Mines, Farms and
  Reactors, and petals, fireflies, spray, dust, snow, embers or spores in the air by the kind
  of world.
- Celebrations: confetti, hearts and fireworks when a building is finished, salvage is
  opened, a goal is met, a world is taken or the cluster is won.
- Twinkling stars and shooting stars.
- Sparkles in the interface: behind a building being carried, behind loot on its way to the
  bank, and in a burst where something is built, queued or collected.

### Changed

- Colonies look like toy villages. Command, Mine, Farm, Reactor, Depot, Market and Barracks
  are redrawn (a round keep with a tiled witch-hat roof, a timber headframe and cottage, a
  glass garden with a windmill, a copper kiln, a red barn, market stalls, a lodge with tents
  and a campfire), every building stands on a turf terrace walled in stone, and every model
  takes a warmer palette.
- Surfaces are plain colour, like painted toys. The plating, brushed metal, grime and stone
  courses are gone; a tiled roof shows only its courses.
- Warmer light: a peach horizon, softer shading, lamps that brighten at dusk, a warm cast and
  a plum vignette on the finished picture.
- The interface is redrawn: rounded cocoa panels with shadows and stitching, buttons that
  rise under the pointer and sink when pressed, pill-shaped bars, round map markers, labels
  in ordinary case, and Fredoka in place of Barlow Condensed. Deck tiles lift under the
  pointer, notices bounce in, and the cards bob.
- Planets are painted toys to match: flat colours in clean bands, rounded coasts, round
  white clouds, a soft dusk-blue night side, candy-striped giants and banded rings. Lava
  worlds are mostly crust with rivers through it, not a ball of fire.
- Coasts are rounder, so the shoreline of a world in an older save has moved a little: a
  building near the water may now stand in it. Lava worlds allow building slightly nearer
  the rivers.
- Icons are redrawn: solid, rounded little pictures in two or three shades of their colour
  with a shadow under each (a gem, a leaf, a rocket, a sword, a house, a ringed world, a
  chest, a skull), in place of thin line drawings. Troops are a little soldier, Attack a
  sword, the map a ringed world.
- The loading page matches.

## v0.6.0 - 2026-12-15

### Added

- A welcome back. After a minute or more away, a card shows how long it was and what your
  colonies made meanwhile; Collect sends it to the bank.
- Salvage. While you watch a world of yours, a capsule comes down near where you are looking
  every minute or three and lies under a pillar of light for 45 seconds. Click it for goods,
  a minute of doubled output (the bank shows `x2`) or the building in hand finished at once.
- Stars. Capitals taken and worlds held earn stars; leaving for a new cluster carries them,
  and each adds 25% to all you make and 15% to your rivals' garrisons.

### Changed

- Away, colonies make resources at half pace for up to a day, and put by up to ten times
  what your stores hold; before, they made them at full pace for eight hours but only up to
  the storage limit. Building and training carry on for up to a day, not an hour.
- New Game is New cluster: it keeps your stars.
- The Depot's tip says what it does for time away.

## v0.5.0 - 2026-12-15

### Added

- Build anywhere: drag a building from the deck onto the globe and let go. It goes where
  you put it, if the ground suits that kind of world (dry land on a Terran world, open
  water on an Ocean world, the ice sheet on a Frozen one) and it keeps clear of its
  neighbours. The ring under it is green or red, the clouds part while you carry it, and it
  swings behind the pointer, lands with a bounce, a ring of dust and a thump.
- A click on the ground of the world in focus turns the camera to land there.
- A sky on every world with air: zoomed right in, the camera swings toward the horizon and
  the sky behind the buildings is that world's own, pale at the horizon, red at dusk and
  starry at night. The clouds part as you come down.
- Tilt-shift: down among the buildings the focus narrows to a band across the middle.
- Friendly and hostile factions. Hostile ones (Vorn Hegemony, Nyx Syndicate, Drifters) carry
  a red skull and raid you. Friendly ones (Aurel Combine, Free Ports) carry a green trade
  mark, until you attack them.
- Trade: a Market and cargo ships open a standing trade route to a friendly world.
- A tutorial: a welcome card, then a marker and one short line pointing at the next control
  through the first eleven goals. It can be skipped.
- Four towers that each do something different: Arc Tower (hits every squad at once),
  Railgun (cracks armor and big ships), Frost Tower (weakens attackers) and Repair Bay
  (mends troops and towers).
- Five units: Medic, Mortar and Sapper on the ground, Carrier and Jammer in space.
- Real shadows in the colony in view, bloom on bright lights, and a finishing pass of
  vignette and grain.
- Town lights on the night side of settled worlds.

### Changed

- The colony pad and its fixed building sites are gone. Every building stands on its own
  plot on the planet. A colony with a Shield shows a faint bubble over each building.
- Worlds are closer on arrival and the camera comes much nearer the ground.
- Three resources instead of four: ore, food and energy. Biodome is now Farm; Skimmer and
  helium-3 are gone.
- Buildings and units are hidden until they can be used. The Troops and Ships tabs appear
  with the Barracks and the Shipyard. The bank shows amounts only, with income in the tip.
- The win is taking every hostile capital.
- Models are textured by material (painted plate, brushed metal, concrete, living things)
  with relief, sheen and contact shade, and repainted in more natural colours. Soldiers are
  rebuilt with rounded limbs, armor plates and a stride.
- Planets are recoloured: biomes by latitude and moisture, broken cloud that casts shadow,
  sun glint on the sea, thinner atmosphere.
- Interface colours are calmer: one accent, neutral panels.
- A save from an earlier version cannot be read, so the game starts a new one.

## v0.4.0 - 2026-12-14

### Changed

- Every building, unit and ship is remodelled in far more detail: bevelled plating, lattice
  towers, glass you can see through, plated hulls, lit windows and running lights.
- Models move: dishes and radars turn, cranes and searchlights sweep, drills and winding
  wheels spin, reactor rings and ship habitats rotate.
- Lights glow: lamps, engines, muzzles and cores carry halos and exhaust flames.
- The colony pad is a plated deck with ring roads, building sites, hazard margins and running
  lamps. Buildings and passing ships cast shadows on it, and it lights up at night.
- Ships on patrol fly higher and wider, clear of the tallest buildings.
- The shield dome's cells fade when the camera is under it.

### Fixed

- Model thumbnails in the interface were drawn inside out.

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
