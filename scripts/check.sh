#!/usr/bin/env bash
# Every check CI runs. Needs `npm ci` and `npm run setup` first.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== Formatting"
cargo fmt --all --check

echo "== Rules library is free of platform code"
rules_deps=$(cargo tree --locked -p mavie-rules --target all --edges normal,build --prefix none)
if grep -E '^(worker|leptos|gloo|web-sys|js-sys|wasm-bindgen|mavie-(push|backend|frontend))' <<<"$rules_deps"; then
  echo "The rules library must not depend on the crates above (ADR-0002)." >&2
  exit 1
fi

echo "== Comments fit in 100 columns, which rustfmt leaves alone"
if git ls-files '*.rs' | LC_ALL=C.UTF-8 xargs grep -nP '^(?=.{101}) *//(?!.*https?:)'; then
  echo "Wrap the comments above." >&2
  exit 1
fi

echo "== Linting"
cargo clippy --locked -p mavie-rules -p mavie-push --all-targets -- -D warnings
cargo clippy --locked --workspace --target wasm32-unknown-unknown -- -D warnings

echo "== Tests"
cargo test --locked -p mavie-rules -p mavie-push

echo "== What must hold on every day of made-up owners"
cargo run --quiet --locked -p mavie-rules --example simulate -- 200

echo "== WebAssembly builds and Worker size"
# A running `wrangler dev` serves these folders, and this fills them with a release build, which
# has no local login and no setup for the browser checks. So a debug build is put back afterwards.
built=(backend/build frontend/dist frontend/target)
if grep -rqsF mavie-debug-setup backend/build --include='*.wasm'; then
  before=$(mktemp -d)
  put_back() {
    for folder in "${built[@]}"; do
      # The server watches the folders themselves.
      find "$folder" -mindepth 1 -delete
      cp -a "$before/$folder/." "$folder/"
    done
    rm -rf "$before"
  }
  cp -a --parents "${built[@]}" "$before/"
  trap put_back EXIT
fi
npx wrangler deploy --dry-run
