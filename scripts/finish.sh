#!/usr/bin/env bash
# All that CI checks, one after the other, for a change that is done:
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
run() {
  local name=$1 start=$SECONDS result=passed
  shift
  # Without the lock, or a server that a check leaves behind would keep it.
  "$@" >"$logs/$name.log" 2>&1 9>&- || { result=FAILED; failed+=("$name"); }
  echo "$name: $result in $((SECONDS - start)) s"
}

run check scripts/check.sh
if curl -s --max-time 5 --output /dev/null "http://localhost:$E2E_PORT/"; then
  run built scripts/wait-for-build.sh "$E2E_PORT"
fi
run chromium npx playwright test --project=chromium
run webkit npx playwright test --project=webkit

for name in "${failed[@]}"; do
  echo
  echo "== $logs/$name.log"
  case $name in
    chromium | webkit) grep -E '^ +[0-9]+\) |^ +(Error|TypeError):|^ +[0-9]+ (failed|passed|did not run)' "$logs/$name.log" ;;
    *) tail -n 30 "$logs/$name.log" ;;
  esac
done
[ ${#failed[@]} -eq 0 ] && echo "All of it passed."
