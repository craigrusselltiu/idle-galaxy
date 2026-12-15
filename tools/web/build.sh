#!/usr/bin/env bash
# Builds the browser version into out/site: the wasm module, the page and the assets.
#   tools/web/build.sh [--dev]
set -euo pipefail
cd "$(dirname "$0")/../.."
profile=release
[ "${1:-}" = "--dev" ] && profile=dev
target_dir="${CARGO_TARGET_DIR:-target}"
flag="--release"; [ $profile = dev ] && flag=""
cargo build -p idle_galaxy_web --target wasm32-unknown-unknown $flag
dir=$([ $profile = dev ] && echo debug || echo release)
site=out/site
rm -rf "$site"
mkdir -p "$site"
wasm-bindgen --target web --no-typescript --out-dir "$site/pkg" "$target_dir/wasm32-unknown-unknown/$dir/idle_galaxy_web.wasm"
if command -v wasm-opt >/dev/null; then
  wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals \
    "$site/pkg/idle_galaxy_web_bg.wasm" -o "$site/pkg/idle_galaxy_web_bg.wasm"
fi
cp web/index.html "$site/"
cp -r assets "$site/assets"
touch "$site/.nojekyll"
# Every asset the page hands to the game.
(cd "$site/assets" && find . -type f ! -name '*LICENSE*' | sed 's|^\./||' | sort) | python -c "import json,sys; print(json.dumps({'files':[l.strip() for l in sys.stdin if l.strip()]}))" > "$site/manifest.json"
du -sh "$site/pkg/idle_galaxy_web_bg.wasm" "$site"
