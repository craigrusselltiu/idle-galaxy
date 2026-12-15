# Idle Galaxy

A single-player real-time strategy game on the user's own Fowlr engine: build on a world,
trade with, raid and take the cluster. What the game is: [SPEC.md](SPEC.md). Keep it current when
behaviour changes.

## Layout

- `crates/galaxy_sim`: the rules. `data.rs` holds every table (buildings, units, worlds,
  factions), `map.rs` charts the cluster from a seed, `game.rs` is the state and what changes
  it (orders, ticking, rivals, goals), `battle.rs` resolves fights. No engine types, no
  clock, no disk. Balance lives here and is unit-tested here.
- `crates/galaxy_core`: seeded generation (galaxy, stars, systems, names), noise, billboards,
  lines, and `models.rs`, which builds every building, unit and ship in code with the `Kit`
  of shapes (`models/homes.rs` holds the seven buildings every colony starts with,
  `buildings.rs` the towers and yards, `specials.rs` and `units.rs` the rest; `cozy.rs` is
  the props they share: roofs, windows, trees, fences, bunting). A model is a list of parts,
  at most eight: solid, glass or light, still or turning about a pivot. Its test checks
  every face's winding against its normal. A vertex colour's alpha names its surface for
  `shaders/model.wgsl` (0 plaster, 1 metal, 2 stone, 3 glass, 4 living, 5 roof tiles,
  6 boards, 7 brick, 8 thatch). Surfaces are plain colour on purpose: the surface only sets
  how matt a face is, and roof tiles show their courses. Do not add textures back. `models::smoke` says where each building's chimneys and
  fires are. `terrain.rs` repeats the planet shader's height
  field on the CPU to say whether a point of a world will bear a colony; keep it in step
  with `world_height` (four octaves at most), `sea_level` and the lava threshold in
  `shaders/lib/world.wgsl`. That shader writes its colours as they should look on screen;
  `planet.wgsl` decodes them. Worlds are flat colour in bands on purpose: no grain. Both crates are built at
  `opt-level = 3` even in development.
- `src/`: the game, a Fowlr module (`fowlr::module!`), reloaded while it runs.
  `state.rs` owns the one `Game` (load, orders, tick, save) and hands each frame's events to
  the rest. `cam.rs` is the camera and the handover between scales. `sky.rs`, `bodies.rs`
  and `base.rs` draw the backdrop, the stars and planets, and the colonies, fleets and
  battles. `fx.rs` is particles and beams. `post.rs` is bloom and the finishing pass.
  `hud.rs` is the whole interface, drawn with the shapes in `ui.rs`: one function per panel,
  each showing only what can be used now, and `lesson` maps the tutorial goals to the
  control the coach marker points at. `pick.rs` is what the pointer is over. `audio.rs` plays cues by name.
- `shaders/*.wgsl` and `shaders/lib/*.wgsl`: shader sources. `#include "name"` pulls a library.
  `src/shaderpp.rs` writes the assembled files to `assets/shaders/` (development builds, twice
  a second). Never edit `assets/shaders/` by hand; commit it with its source.
- `tools/sfx/make.py` synthesises every sound into `assets/sounds`.
- `web/`: the browser entry crate (`idle_galaxy_web`) and `index.html`. `tools/web/build.sh`
  builds `out/site`; `deploy.sh` publishes it to the `gh-pages` branch. Fowlr is a private
  repository, so the site is built here, not in CI.
- `fowlr/`: a junction to a pinned Fowlr worktree (`G:\cosmos-work\fowlr-cw`, revision in
  `fowlr.rev`). Engine changes are made on that branch.

## Engine facts that shape the code

- Game meshes have a fixed vertex stage (`pos`, `normal`, `uv`, `color`; `matrix * pos`), so
  screen-facing quads are built on the CPU in clip space (`galaxy_core::billboard`). Model
  vertices are packed (`Kit::vert`, read by `shaders/model.wgsl`): `uv` is the planar
  texture coordinate in model units, `color.r` the paint (7 bits a channel), `color.g`
  height or a light's strength, `color.b` team and glow flags plus gloss, `color.a` the
  material (paint, metal, concrete, glass, living) plus contact shade, or how a light plays.
- A model is drawn through `base::Queue`: solids, then glass, then lights (additive), so
  see-through parts sort right. The interface view's y runs down, which mirrors models:
  thumbnails set `Queue::mirrored` to cull the other faces.
- A colony has no pad. Each building has a spot (`Colony::spots`, a direction in the planet's
  own frame) checked by `Game::can_place`. `base.rs` draws everything in the frame of the
  colony's Command, ten units to `PAD` of the planet's radius: `stand` and `place` turn a
  spot into a matrix there, `ground` wraps level layouts onto the globe. `hud::Placing` is a
  building in hand; `base.rs` fills in the ground under the pointer and draws it.
- A frame is drawn as: `SHADOW` (a 2048 depth map round where the camera looks at the
  largest colony on screen, as its sun sees it, `depth.wgsl`), `SCENE` (offscreen at canvas pixels), `GLOW` (three quarter-size
  passes of `glow.wgsl`), `SHOW` (`show.wgsl`: scene plus bloom, vignette, grain, and the
  tilt-shift blur scaled by `Cam::close`), then the interface layers.
- A world's air is `atmo.wgsl` on a sphere 1.6 radii wide drawn from its far side
  (`Cull::Front`), so it is the halo from space and the sky from inside. Shells are drawn
  far to near, after rings, so the sky of the world the eye is in covers the rest.
- Close to the ground the camera's pitch is scaled by `Cam::lean`; anything that turns its
  angles into a direction must go through `Cam::out`.
- View numbers: row 6 the sun's colour, row 7 the shadow map's size and texel size, row 8
  the sun in the colony's frame, rows 9 to 12 the shadow matrix. `lib/shadow.wgsl` reads the
  map; a mesh takes shadow when its `params[2].w` is 2.
- The mesh vertex stage normalises normals. `fx.rs` packs a particle's shape and turn into
  its normal as `(shape, turn, 1)`, so `shaders/fx.wgsl` reads them as `normal.xy / normal.z`.
- Particles are added light only, and live in a colony's frame, where the planet's centre is
  `(0, -GLOBE, 0)`.
- Interface shapes (`shaders/ui.wgsl`) are drawn on quads larger than the shape by
  `params[3].y`, the room a panel or a key needs for its shadow; hit rectangles are not
  enlarged. `ui::text` scales every size by `FIT` for the face.
- `ui::width` divides the engine's measure by the layer's text scale: plain text draws wider
  than `Ctx::text_size` reports for a shaped block when the window is not 1080 high.
- Views use reversed depth (1 near, 0 far); `glam::camera::rh::proj::directx`.
- `app.linear_blending()` is on: shaders return linear light. Interface colours are written
  as sRGB and decoded in `ui::linear`.
- Targets are 8-bit. Shaders tone-map and dither themselves (`finish` in `lib/color.wgsl`).
- Browsers reject derivatives and implicit-LOD sampling in non-uniform control flow: take
  derivatives before any `discard` or branch, and use `textureSampleLevel` or `textureLoad`.
- Statics reset on a module reload; caches live in resources as `#[fowlr(skip)]` fields.
- A browser has one thread and no files: anything blocking panics there, `std::time` panics
  (use `web_time`), and assets come from the page.
- Interface layers are 1080 units high and centred; the left edge is
  `(1920 - ctx.view(UI).x) / 2`. Plates go on `BACK`, model thumbnails and text on `UI`,
  tips and notices on `TOP`.
- Interface hits are picked by z, then by insertion order (later wins ties). `ui::button` uses
  z 1, `ui::block` z 0.
- Copy `ctx.world` to a local before borrowing resources, and never hold a `res`/`res_mut`
  borrow across another borrow of the same resource.

## Checks

```
cargo test --workspace                 # rules, generation, models, naga validation of shaders
GALAXY_WRITE_SHADERS=1 cargo test --test shaders   # rewrite assets/shaders
python tools/capture/shot.py out.png   # run on a hidden desktop, muted, and save a frame
```

`shot.py --env NAME=VALUE` passes the capture hooks in `src/lib.rs`: `GALAXY_STAGE` (1 a
built-up home world, 2 also an invasion under way), `GALAXY_GOTO=galaxy|cluster|system|home|enemy|port[,distance factor]`,
`GALAXY_CAM=yaw,pitch`, `GALAXY_PHOTO`, `GALAXY_GALLERY=page[,which[,turn]]` (models large on
screen: pages 0 and 1 buildings, 2 world buildings, 3 to 5 units; `which` shows one alone;
page 9 is every interface icon, large and at the sizes it is used at),
`GALAXY_AWAY=seconds` (as if back after that long), `GALAXY_SALVAGE=seconds` (until the next
salvage falls), `GALAXY_SURGE=seconds`, `GALAXY_STARS=count`.
`tools/capture/journey.py script.json` drives the
game with scripted pointer and key input and saves frames (interface units are 1920x1080).
`tools/capture/perf.py` samples frame times. Always set `GALAXY_DATA` to a folder under
`G:/cosmos-work/tmp` and `GALAXY_FRESH=1` so tests never touch the real save.
