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

echo "== Every file in rules/tests/ is included in rules/tests/main.rs"
missing_tests=0
for file in rules/tests/*.rs; do
  name=$(basename "$file" .rs)
  [ "$name" = main ] && continue
  if ! grep -qx "mod $name;" rules/tests/main.rs; then
    echo "$file is not listed in rules/tests/main.rs (autotests = false skips it)." >&2
    missing_tests=1
  fi
done
[ "$missing_tests" -eq 0 ]

echo "== CI job names have no spaces and match scripts/earlier-run.sh"
if grep -E '^    name: ' .github/workflows/ci.yml | sed -E 's/\$\{\{[^}]*\}\}/X/g' | grep -E '^    name: .+ '; then
  echo "CI job names must not contain spaces (scripts/watch-ci.sh splits on whitespace)." >&2
  exit 1
fi
earlier_jobs=$(grep 'conclusion == "success"' scripts/earlier-run.sh | grep -oE '\[("[a-z0-9-]+",? *)+\]' | grep -oE '"[a-z0-9-]+"' | tr -d '"' | sort)
ci_jobs=$(awk '
  /^jobs:$/ { in_jobs = 1; next }
  !in_jobs { next }
  /^  [a-z0-9_-]+:$/ {
    job = substr($1, 1, length($1) - 1)
    if (cur != "" && !printed) print cur
    if (job != "earlier" && job != "deploy") {
      cur = job; name = job; printed = 0
    } else {
      cur = ""; printed = 1
    }
    next
  }
  cur != "" && /^    name: / {
    name = $0
    sub(/^    name: /, "", name)
  }
  cur != "" && /^        shard: \[/ {
    line = $0
    sub(/.*\[/, "", line); sub(/\].*/, "", line)
    n = split(line, shards, /,[ ]*/)
    for (i = 1; i <= n; i++) {
      out = name
      gsub(/\$\{\{ *matrix\.shard *\}\}/, shards[i], out)
      print out
    }
    printed = 1
  }
  END { if (cur != "" && !printed) print cur }
' .github/workflows/ci.yml | sort)
if [ "$earlier_jobs" != "$ci_jobs" ]; then
  echo "scripts/earlier-run.sh jobs do not match .github/workflows/ci.yml:" >&2
  diff -u <(echo "$ci_jobs") <(echo "$earlier_jobs") >&2 || true
  exit 1
fi

echo "== CI Playwright container version matches package.json"
pw_pkg=$(sed -nE 's/.*"@playwright\/test": *"([^"]+)".*/\1/p' package.json)
pw_ci=$(sed -nE 's/.*mcr\.microsoft\.com\/playwright:v([0-9.]+)-.*/\1/p' .github/workflows/ci.yml | sort -u)
if [ "$pw_pkg" != "$pw_ci" ]; then
  echo "Playwright version in package.json ($pw_pkg) does not match .github/workflows/ci.yml ($pw_ci)." >&2
  exit 1
fi

echo "== Browser checks don't wait in real time"
if grep -rn 'waitForTimeout' e2e --include='*.spec.mjs' --include=finger.mjs --include=mavie.mjs | grep -v '// real time$'; then
  echo "Use page.clock (docs/agents/browser-checks.md), or end the line with \"// real time\" if only that works." >&2
  exit 1
fi

echo "== Markup and styles that iPhones handle badly"
if grep -rnE 'touch-manipulation|touch-action: *manipulation' frontend/src frontend/style frontend/index.html; then
  echo "This allows pinch zoom (docs/iphone.md). Leave it out: html and body set touch-action." >&2
  exit 1
fi
if grep -rlPzo '<main\b[^>]*role="dialog"' frontend/src; then
  echo "A dialog is a <div role=\"dialog\" aria-modal=\"true\">, never a <main>." >&2
  exit 1
fi

echo "== What the documents name is in the code"
gone=$(grep -ohE '`[A-Z][A-Za-z]+::[a-z_]+[`(]' AGENTS.md DESIGN.md CODING_STANDARDS.md docs/*.md docs/agents/*.md |
  sed 's/.*:://; s/.$//' | sort -u |
  while read -r name; do git grep -qw "$name" -- '*.rs' || echo "$name"; done)
if [ -n "$gone" ]; then
  echo "Documents name these, but no Rust file has them:" $gone >&2
  exit 1
fi
