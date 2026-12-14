#!/usr/bin/env bash
# Builds the browser version and publishes it to the gh-pages branch, which GitHub Pages
# serves. Fowlr is private, so the site is built here rather than in CI.
#   tools/web/deploy.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
tools/web/build.sh
rev=$(git rev-parse --short HEAD)
dirty=$(git status --porcelain | grep -q . && echo "+changes" || true)
publish=$(mktemp -d)
cp -r out/site/. "$publish"
cd "$publish"
git init -q -b gh-pages
git add -A
git commit -qm "Site from $rev$dirty"
git push -qf "$(cd - >/dev/null && git remote get-url origin)" gh-pages
cd - >/dev/null
rm -rf "$publish"
echo "published site from $rev$dirty"
