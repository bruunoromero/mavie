#!/usr/bin/env bash
# Builds the frontend and the Worker, then checks the Worker's size.
# Wrangler runs this before `dev` and `deploy`. With MAVIE_PREBUILT=true it only repeats
# the checks, on files built earlier (scripts/deploy.sh).
set -euo pipefail
cd "$(dirname "$0")/.."

tools="$PWD/.tools/bin"

# For scripts/wait-for-build.sh: `built` has the time at which the last good build began.
marks="$PWD/frontend/target"
mkdir -p "$marks"
rm -f "$marks/failed"
touch "$marks/building"
trap '[ $? -eq 0 ] && mv "$marks/building" "$marks/built" || touch "$marks/failed"' EXIT
# A newer save ends this build and starts another, which makes the marks. Without this, the trap
# above can take one that was ended for a good one.
trap 'trap - EXIT; exit 143' TERM

build_frontend() {
  for tool in trunk worker-build; do
    if [ ! -x "$tools/$tool" ]; then
      echo "$tool is missing. Run: npm run setup" >&2
      exit 1
    fi
  done
  npx --no-install tailwindcss --input frontend/style/main.css --output frontend/target/style.css --minify
  (cd frontend && "$tools/trunk" build "$@")
  node scripts/service-worker.mjs
}

# Wrangler itself sets WRANGLER_COMMAND, to "dev" only for `wrangler dev`. That is the
# only debug build, and the local login exists only in debug builds. The app is built for
# speed there; CI checks the release app from the `build` job via MAVIE_PREBUILT.
if [ "${WRANGLER_COMMAND:-}" = dev ]; then
  if [ "${MAVIE_PREBUILT:-}" = true ]; then
    [ -f frontend/dist/index.html ] || { echo "The built frontend is missing." >&2; exit 1; }
  else
    build_frontend --release false --cargo-profile app-dev
    (cd backend && "$tools/worker-build" --dev)
  fi
else
  if [ "${MAVIE_PREBUILT:-}" = true ]; then
    [ -f frontend/dist/index.html ] || { echo "The built frontend is missing." >&2; exit 1; }
  else
    build_frontend
    (cd backend && "$tools/worker-build" --release)
  fi
  node scripts/worker-size.mjs
fi

# What only debug builds may contain, each with a text that shows it: `CLIENT_ID` in
# backend/src/auth/local.rs and `UNREADABLE` in backend/src/debug.rs. Requiring the texts
# in the debug build keeps the check on the release build meaningful.
for marker in mavie-local-login mavie-debug-setup; do
  is_there=false
  if grep -rqF "$marker" backend/build --include='*.wasm'; then
    is_there=true
  fi
  if [ "${WRANGLER_COMMAND:-}" = dev ]; then
    [ "$is_there" = true ] || { echo "The marker $marker is missing." >&2; exit 1; }
  else
    [ "$is_there" = false ] || { echo "This build contains $marker. Never deploy it." >&2; exit 1; }
    echo "$marker is not in this build."
  fi
done
