#!/usr/bin/env bash
# Waits until a running `wrangler dev` serves what was saved last:
#
#   npm run built            the server on port 8790
#   npm run built -- 8803    another one
#
# Fails if the build failed, or if nothing came of it.
set -euo pipefail
cd "$(dirname "$0")/.."

port=${1:-8790}
marks=frontend/target
mapfile -t watched < <(sed -n '/^watch_dir = \[/,/^\]/s/^ *"\(.*\)",$/\1/p' wrangler.toml)

is_built() {
  [ -f "$marks/built" ] && [ -z "$(find "${watched[@]}" -newer "$marks/built" -print -quit)" ]
}
is_served() {
  # The server leaves a request without an answer while its build is broken.
  curl -sf --max-time 5 "http://localhost:$port/" | cmp -s - frontend/dist/index.html
}

for _ in $(seq 900); do
  if is_built && is_served; then
    # The new Worker takes over right after its build.
    sleep 2
    exit 0
  fi
  if [ -f "$marks/failed" ] && [ -z "$(find "${watched[@]}" -newer "$marks/building" -print -quit)" ]; then
    echo "The build failed. The server's output says why." >&2
    exit 1
  fi
  sleep 1
done
echo "Nothing new came on port $port within 15 minutes. Is the server running?" >&2
exit 1
