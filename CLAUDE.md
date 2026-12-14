# Idle Galaxy

A single-player real-time strategy game on the user's own Fowlr engine: build on a world,
raid and take the cluster. What the game is: [SPEC.md](SPEC.md). Keep it current when
behaviour changes.

## Layout

- `crates/galaxy_sim`: the rules. `data.rs` holds every table (buildings, units, worlds,
  factions), `map.rs` charts the cluster from a seed, `game.rs` is the state and what changes
  it (orders, ticking, rivals, goals), `battle.rs` resolves fights. No engine types, no
  clock, no disk. Balance lives here and is unit-tested here.
- `crates/galaxy_core`: seeded generation (galaxy, stars, systems, names), noise, billboards,
  lines, and `models.rs`, which builds every building, unit and ship mesh in code. Both
  crates are built at `opt-level = 3` even in development.
- `src/`: the game, a Fowlr module (`fowlr::module!`), reloaded while it runs.
  `state.rs` owns the one `Game` (load, orders, tick, save) and hands each frame's events to
  the rest. `cam.rs` is the camera and the handover between scales. `sky.rs`, `bodies.rs`
  and `base.rs` draw the backdrop, the stars and planets, and the colonies, fleets and
  battles. `fx.rs` is particles and beams. `hud.rs` is the whole interface, drawn with the
  shapes in `ui.rs`. `pick.rs` is what the pointer is over. `audio.rs` plays cues by name.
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
  screen-facing quads are built on the CPU in clip space (`galaxy_core::billboard`). Models
  carry their paint in vertex colour; its alpha marks team-coloured and glowing faces.
- Views use reversed depth (1 near, 0 far); `glam::camera::rh::proj::directx`.
- `app.linear_blending()` is on: shaders return linear light. Interface colours are written
  as sRGB and decoded in `ui::linear`.
- Targets are 8-bit. Shaders tone-map and dither themselves (`finish` in `lib/color.wgsl`).
- Browsers reject derivatives and implicit-LOD sampling in non-uniform control flow: use
  `textureSampleLevel` and finite differences.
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
built-up home world, 2 also an invasion under way), `GALAXY_GOTO=galaxy|cluster|system|home|enemy[,distance factor]`,
`GALAXY_CAM=yaw,pitch`, `GALAXY_PHOTO`. `tools/capture/journey.py script.json` drives the
game with scripted pointer and key input and saves frames (interface units are 1920x1080).
`tools/capture/perf.py` samples frame times. Always set `GALAXY_DATA` to a folder under
`G:/cosmos-work/tmp` and `GALAXY_FRESH=1` so tests never touch the real save.
