#!/usr/bin/env bash
# All that CI checks, and all of Chromium, one after the other, for a change that is done:
#
#   npm run finish            beside the server on port 8790, or without one
#   npm run finish -- 8803    beside another one
#
# Waits while another worktree of this repository runs it, because a busy computer makes browser
# checks fail. One that fails doesn't stop the rest, and the end says what failed and where to read
# more.
set -uo pipefail
cd "$(dirname "$0")/.."

export E2E_PORT=${1:-8790}
logs=target/finish
rm -rf "$logs"
mkdir -p "$logs"

# Without waiting for a turn, because it is quick and what fails most.
scripts/check-form.sh || exit 1

exec 9>"$(git rev-parse --git-common-dir)/finish.lock"
flock --nonblock 9 || { echo "Waiting for another worktree to finish."; flock 9; }

failed=()
no_webkit=false
run() {
  local name=$1 start=$SECONDS result=passed
  shift
  # Without the lock, or a server that a check leaves behind would keep it.
  "$@" >"$logs/$name.log" 2>&1 9>&- || { result=FAILED; failed+=("$name"); }
  echo "$name: $result in $((SECONDS - start)) s"
}

has_webkit() {
  [ -d .tools/webkit-browsers ] || [ -x "$(node -p "require('playwright').webkit.executablePath()")" ]
}

serves_latest() {
  # 7 is that nothing listens there. A server with a broken build leaves a request unanswered.
  curl -s --max-time 5 --output /dev/null "http://localhost:$E2E_PORT/"
  [ $? -eq 7 ] || run "$1" scripts/wait-for-build.sh "$E2E_PORT"
}

# `check` puts the server's build back as it found it, so it must not find half of one.
serves_latest built
run check scripts/check.sh
serves_latest built-again
if [[ " ${failed[*]} " == *" built"* ]]; then
  echo "chromium, webkit: not run, because the server doesn't serve what was saved last"
else
  run chromium npx playwright test --project=chromium
  if ! has_webkit; then
    no_webkit=true
    echo "webkit: not run, because it isn't installed (npm run setup:webkit)"
  elif grep -rqsF mavie-debug-setup backend/build --include='*.wasm'; then
    run webkit env MAVIE_PREBUILT=true npm run e2e:webkit
  else
    run webkit npm run e2e:webkit
  fi
fi

for name in "${failed[@]}"; do
  echo
  echo "== $logs/$name.log"
  case $name in
    chromium | webkit) grep -E '^ +[0-9]+\) |^ +(Error|TypeError):|^ +[0-9]+ (failed|passed|did not run)' "$logs/$name.log" ;;
    *) tail -n 30 "$logs/$name.log" ;;
  esac
done
[ ${#failed[@]} -eq 0 ] || exit 1
if [ "$no_webkit" = true ]; then
  echo "The rest passed, but nothing ran in WebKit."
  exit 1
fi
echo "All of it passed."
