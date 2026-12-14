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
- `crates/cosmos_proto`: the Frontier's requests and rules (costs, timers, production) and
  `state.rs`, the Frontier itself: it answers requests, validates addresses against the seed
  and merges other pilots' logbooks (earliest discovery or claim wins). Unit-tested there.
- `src/link.rs` holds the local Frontier in a transient resource and saves it through
  `src/platform.rs` (files on the desktop, localStorage, the page's link, randomness in a
  browser). In a browser `src/relay.rs` (wasm only) talks to Nostr relays over WebSockets;
  `src/nostr.rs` signs and verifies events. `src/frontier.rs` holds what the Frontier said;
  `src/inspector.rs` draws the card and sends actions; `src/presence.rs` draws other pilots.
- `web/`: the browser entry crate (`cosmos_web`, links the game with Fowlr's web host) and
  `index.html`. `tools/web/build.sh` builds `out/site`; `deploy.sh` publishes it to the
  `gh-pages` branch of github.com/craigrusselltiu/cosmos (Pages serves it). Fowlr is a
  private repository, so the site is built here, not in CI.
- `fowlr/`: a junction to a pinned Fowlr worktree (`G:\cosmos-work\fowlr-cw`, branch
  `cosmos-web` of the Fowlr repository: main plus the `web` branch's browser host and the
  fixes Cosmos needed; revision in `fowlr.rev`). Engine changes are made on that branch.

## Engine facts that shape the code

- Game meshes have a fixed vertex stage (`pos`, `normal`, `uv`, `color`; `matrix * pos`), so
  screen-facing quads are built on the CPU in clip space (`cosmos_core::billboard`).
- Views use reversed depth (1 near, 0 far); `glam::camera::rh::proj::directx`.
- `app.linear_blending()` is on: shaders return linear light, and made images are decoded as
  sRGB, so data maps are re-encoded with `to_srgb` in the shader.
- Targets are 8-bit. Shaders tone-map and dither themselves (`finish` in `lib/color.wgsl`).
- Statics reset on a module reload; caches live in resources as `#[fowlr(skip)]` fields.
- `ctx.text_size` is 0 for the built-in font, so the interface loads Inter from `assets/fonts`.
- A browser has one thread and no files: anything blocking (a channel wait, a GPU error
  scope) panics there, `std::time` panics (use `web_time`), and assets come from the page.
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
are 1920x1080; see its docstring). `tools/capture/perf.py` samples the frame rate. Set
`COSMOS_DATA` to a folder under `G:/cosmos-work/tmp` so tests never touch the real pilot.
Never open a visible window or play sound while testing; `tools/capture/hidden.py` runs the
game on its own desktop.

The browser build is tested headless and muted with `tools/web/drive.mjs` (see the README):
it records clipboard writes instead of making them. Use `?relay=ws://127.0.0.1:7447` with
`tools/web/relay.mjs`, or `?ns=cosmos-test` on public relays, never the real namespace.

## Machine

Build output and temp files stay off C:. Set `TEMP`/`TMP` to `G:\cosmos-work\tmp`.
The toolchain is the dated nightly in `rust-toolchain.toml` (MSVC via a rustup override).
