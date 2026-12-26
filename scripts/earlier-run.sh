#!/usr/bin/env bash
# Prints `run=<id>` for a run of CI in which this very commit passed every check, and whose build
# can still be downloaded. Prints `run=` if there is none, or if GitHub doesn't tell: then CI
# checks everything itself.
set -euo pipefail

runs="repos/$GITHUB_REPOSITORY/actions/workflows/ci.yml/runs?head_sha=$GITHUB_SHA&event=push&status=success&per_page=20"
# After an error, gh prints GitHub's answer as well, so only numbers count.
ids=$(gh api "$runs" --jq '.workflow_runs[] | select(.head_sha == env.GITHUB_SHA) | .id' | grep -xE '[0-9]+' || true)
for id in $ids; do
  passed=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/jobs?per_page=100" \
    --jq '["check", "browser", "webkit"] - [.jobs[] | select(.conclusion == "success") | .name] == []' || true)
  kept=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/artifacts?name=build" \
    --jq 'any(.artifacts[]; .expired | not)' || true)
  if [ "$passed" = true ] && [ "$kept" = true ]; then
    echo "Run $id already checked this commit." >&2
    echo "run=$id"
    exit 0
  fi
done
echo "No earlier run checked this commit." >&2
echo "run="
