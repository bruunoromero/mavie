#!/usr/bin/env bash
# Waits for the CI of a commit on GitHub, and tells what failed or whether the app is live:
#
#   npm run ci               the commit you are on
#   npm run ci -- 5eb1a7c    another one
#
# Fails if a check failed, or if there is no run.
set -euo pipefail
cd "$(dirname "$0")/.."

commit=$(git rev-parse --verify "${1:-HEAD}^{commit}")
repository="repos/$(git remote get-url origin | sed -E 's#(\.git)?/*$##; s#.*[/:]([^/]+/[^/]+)$#\1#')"

newest_run() {
  # A branch and the main branch can have a run each for the same commit.
  gh api "$repository/actions/workflows/ci.yml/runs?head_sha=$commit&per_page=1" \
    --jq '.workflow_runs[] | "\(.id) \(.status) \(.conclusion) \(.head_branch)"'
}

# At most as long as a job may take, with the wait for another run. GitHub needs a moment to begin.
for tries in $(seq 240); do
  # One request that fails is no answer.
  read -r id status conclusion branch < <(newest_run || true) || true
  [ "${status:-}" = completed ] && break
  if [ -z "${id:-}" ] && [ "$tries" -ge 8 ]; then
    echo "No run of CI for ${commit:0:7}. Was it pushed?" >&2
    exit 1
  fi
  sleep 15
done
[ "${status:-}" = completed ] || { echo "Run $id still isn't over." >&2; exit 1; }

echo "CI of ${commit:0:7} on $branch: $conclusion"
gh api "$repository/actions/runs/$id/jobs?per_page=100" --jq '.jobs[] | "\(.id) \(.name) \(.conclusion)"' |
  while read -r job name result; do
    echo "$name: $result"
    case $name:$result in
      deploy:success) wanted='^##\[(notice|warning)\]' ;;
      *:failure) wanted='^ +[0-9]+\) |^ *(Error|[A-Z][A-Za-z]*Error):|^ +(Expected|Received)|^ +[0-9]+ (failed|passed|did not run)|^error|FAILED|panicked|^##\[error\]' ;;
      *) continue ;;
    esac
    gh api "$repository/actions/jobs/$job/logs" | sed -E 's/^[^ ]+ //' | grep -E "$wanted" | head -n 60 || true
  done
[ "$conclusion" = success ]
