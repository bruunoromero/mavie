#!/usr/bin/env bash
# What takes no compiling, in about a second. Every commit runs it (scripts/hooks/pre-commit).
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
if git ls-files --cached --others --exclude-standard '*.rs' | while read -r file; do [ ! -f "$file" ] || echo "$file"; done |
  LC_ALL=C.UTF-8 xargs grep -nP '^(?=.{101}) *//(?!.*https?:)'; then
  echo "Wrap the comments above." >&2
  exit 1
fi
