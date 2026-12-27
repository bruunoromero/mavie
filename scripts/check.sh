#!/usr/bin/env bash
# Every check CI runs without a browser. Needs `npm ci` and `npm run setup` first.
set -euo pipefail
cd "$(dirname "$0")/.."

scripts/check-form.sh

# A running `wrangler dev` serves these folders, and the build below fills them with a release
# build, which has no local login and no setup for the browser checks. So a debug build is put back
# afterwards.
built=(backend/build frontend/dist frontend/target)
scratch=$(mktemp -d)
build=
finish() {
  # It writes into those folders until it is over.
  [ -z "$build" ] || wait "$build" || true
  if [ -d "$scratch/before" ]; then
    for folder in "${built[@]}"; do
      # The server watches the folders themselves.
      find "$folder" -mindepth 1 -delete
      cp -a "$scratch/before/$folder/." "$folder/"
    done
  fi
  rm -rf "$scratch"
}
trap finish EXIT
if grep -rqsF mavie-debug-setup backend/build --include='*.wasm'; then
  mkdir "$scratch/copying"
  cp -a --parents "${built[@]}" "$scratch/copying/"
  mv "$scratch/copying" "$scratch/before"
fi

# Beside the rest, because most of it keeps only one core busy.
npx wrangler deploy --dry-run >"$scratch/build.log" 2>&1 &
build=$!

echo "== Linting"
cargo clippy --locked -p mavie-rules -p mavie-push --all-targets -- -D warnings
cargo clippy --locked --workspace --target wasm32-unknown-unknown -- -D warnings

echo "== Tests"
cargo test --locked -p mavie-rules -p mavie-push

echo "== What must hold on every day of made-up owners"
scripts/simulate.sh 200

echo "== WebAssembly builds and Worker size"
passed=true
wait "$build" || passed=false
build=
cat "$scratch/build.log"
[ "$passed" = true ]
