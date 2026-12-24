#!/usr/bin/env bash
# Builds the frontend and the Worker, then checks the Worker's size.
# Wrangler runs this before `dev` and `deploy`. With MAVIE_PREBUILT=true it only repeats
# the checks, on files built earlier (scripts/deploy.sh).
set -euo pipefail
cd "$(dirname "$0")/.."

tools="$PWD/.tools/bin"

build_frontend() {
  for tool in trunk worker-build; do
    if [ ! -x "$tools/$tool" ]; then
      echo "$tool is missing. Run: npm run setup" >&2
      exit 1
    fi
  done
  npx --no-install tailwindcss --input frontend/style/main.css --output frontend/target/style.css --minify
  (cd frontend && "$tools/trunk" build)
  node scripts/service-worker.mjs
}

# Wrangler itself sets WRANGLER_COMMAND, to "dev" only for `wrangler dev`. That is the
# only debug build, and the local login exists only in debug builds.
if [ "${WRANGLER_COMMAND:-}" = dev ]; then
  build_frontend
  (cd backend && "$tools/worker-build" --dev)
else
  if [ "${MAVIE_PREBUILT:-}" = true ]; then
    [ -f frontend/dist/index.html ] || { echo "The built frontend is missing." >&2; exit 1; }
  else
    build_frontend
    (cd backend && "$tools/worker-build" --release)
  fi
  node scripts/worker-size.mjs
fi

# The marker is `CLIENT_ID` in backend/src/auth/local.rs. Requiring it in the debug
# build keeps the check on the release build meaningful.
has_local_login=false
if grep -rqF mavie-local-login backend/build --include='*.wasm'; then
  has_local_login=true
fi
if [ "${WRANGLER_COMMAND:-}" = dev ]; then
  [ "$has_local_login" = true ] || { echo "The local login marker is missing." >&2; exit 1; }
else
  [ "$has_local_login" = false ] || { echo "This build contains the local login. Never deploy it." >&2; exit 1; }
  echo "The local login is not in this build."
fi
