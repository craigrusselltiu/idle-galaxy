# Cosmos

A galaxy you can fly through from its arms to the grass, built on the user's own Fowlr engine.
What the game is: [SPEC.md](SPEC.md). Keep it current when behaviour changes.

## Layout

- `src/`: the game, a Fowlr module (`fowlr::module!`), reloaded while it runs.
- `crates/cosmos_core`: seeded generation, noise, billboards. No engine types. Built at
  `opt-level = 3` even in development, so put per-frame number crunching here.
- `shaders/*.wgsl` and `shaders/lib/*.wgsl`: shader sources. `#include "name"` pulls a library.
  `src/shaderpp.rs` writes the assembled files to `assets/shaders/` (development builds, twice
  a second). Never edit `assets/shaders/` by hand; commit it with its source.
- `crates/cosmos_proto`: the Frontier's messages and rules (costs, timers, production), shared
  by the game and the server so both compute the same base state.
- `server/`: `cosmos-server`, newline-delimited JSON over TCP, a thread per connection, state
  saved atomically to a JSON file. It validates every address against the seed.
- `src/net.rs` runs the connection on its own thread inside a transient resource, so a code
  reload stops and rejoins it. `src/frontier.rs` holds what the server said; `src/inspector.rs`
  draws the card and sends actions; `src/presence.rs` draws other pilots and claims.
- `fowlr/`: a junction to a pinned Fowlr worktree (`G:\cosmos-work\fowlr`, revision in
  `fowlr.rev`). Never edit the engine from here. Engine changes belong in the Fowlr repository
  and need its formal verifications rerun.

## Engine facts that shape the code

- Game meshes have a fixed vertex stage (`pos`, `normal`, `uv`, `color`; `matrix * pos`), so
  screen-facing quads are built on the CPU in clip space (`cosmos_core::billboard`).
- Views use reversed depth (1 near, 0 far); `glam::camera::rh::proj::directx`.
- `app.linear_blending()` is on: shaders return linear light, and made images are decoded as
  sRGB, so data maps are re-encoded with `to_srgb` in the shader.
- Targets are 8-bit. Shaders tone-map and dither themselves (`finish` in `lib/color.wgsl`).
- Statics reset on a module reload; caches live in resources as `#[fowlr(skip)]` fields.
- `ctx.text_size` is 0 for the built-in font, so the interface loads Inter from `assets/fonts`.
- There is no way to focus a text field from code: fields are always visible and the player
  clicks into them. Gate keys on `ctx.ui.keyboard_owned()`.
- Interface hits are picked by z, then by insertion order (later wins ties). `ui::button` uses
  z 1, `ui::block` and text fields z 0.
- Never hold a `res`/`res_mut` borrow across another borrow of the same resource, including in
  an `if let` scrutinee: bind the value to a local first.

## Checks

```
cargo test --workspace                 # core tests and naga validation of every shader
COSMOS_WRITE_SHADERS=1 cargo test --test shaders   # rewrite assets/shaders without running
python tools/capture/shot.py out.png   # run on a hidden desktop, muted, and save a frame
```

`shot.py --cam "yaw,pitch,distance"` places the camera. `tools/capture/journey.py script.json`
drives the game with scripted pointer, key and text input and saves frames (interface units
are 1920x1080; see its docstring). `tools/capture/perf.py` samples the frame rate. For Frontier
work run `cosmos-server --data G:/cosmos-work/tmp/x.json`, set `COSMOS_PILOT` to a token file
under `G:/cosmos-work/tmp`, and `python tools/frontier/bots.py ADDRESS` for other pilots. Never open a visible window or play
sound while testing; `tools/capture/hidden.py` runs the game on its own desktop.

## Machine

Build output and temp files stay off C:. Set `TEMP`/`TMP` to `G:\cosmos-work\tmp`.
The toolchain is the dated nightly in `rust-toolchain.toml` (MSVC via a rustup override).
