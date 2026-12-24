#!/usr/bin/env bash
# Builds the frontend and the Worker, then checks the Worker's size.
# Wrangler runs this before `dev` and `deploy`.
set -euo pipefail
cd "$(dirname "$0")/.."

for tool in trunk worker-build; do
  if [ ! -x ".tools/bin/$tool" ]; then
    echo "$tool is missing. Run: npm run setup" >&2
    exit 1
  fi
done
tools="$PWD/.tools/bin"

(cd frontend && "$tools/trunk" build)
node scripts/service-worker.mjs
(cd backend && "$tools/worker-build" --release)
node scripts/worker-size.mjs
