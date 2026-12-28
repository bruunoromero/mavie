#!/usr/bin/env bash
# Prints `run=<id>` for a run of CI in which these very files passed every check, and whose build
# can still be downloaded: those of this commit, or of the branch that it merged without changing
# a file. Prints `run=` if there is none, or if GitHub doesn't tell: then CI checks everything
# itself.
set -euo pipefail

# After an error, gh prints GitHub's answer as well, so only what looks right counts.
commit() {
  gh api "repos/$GITHUB_REPOSITORY/git/commits/$1" --jq "$2" | grep -xE '[0-9a-f]{40}' || true
}
runs_of() {
  local runs="repos/$GITHUB_REPOSITORY/actions/workflows/ci.yml/runs?head_sha=$1&event=push&status=success&per_page=20"
  gh api "$runs" --jq ".workflow_runs[] | select(.head_sha == \"$1\") | .id" | grep -xE '[0-9]+' || true
}

ids=$(runs_of "$GITHUB_SHA")
merged=$(commit "$GITHUB_SHA" '.parents[1].sha // empty')
if [ -n "$merged" ]; then
  files=$(commit "$GITHUB_SHA" .tree.sha)
  if [ -n "$files" ] && [ "$files" = "$(commit "$merged" .tree.sha)" ]; then
    ids+=" $(runs_of "$merged")"
  fi
fi
for id in $ids; do
  passed=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/jobs?per_page=100" \
    --jq '["build-frontend", "build-backend", "check", "browser-1", "browser-2", "browser-3", "browser-4", "browser-5", "browser-6", "webkit-1", "webkit-2", "webkit-3", "webkit-4", "webkit-5", "webkit-6"] - [.jobs[] | select(.conclusion == "success") | .name] == []' || true)
  kept=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/artifacts?per_page=100" \
    --jq '["frontend-dist", "backend-release"] - [.artifacts[] | select(.expired | not) | .name] == []' || true)
  if [ "$passed" = true ] && [ "$kept" = true ]; then
    echo "Run $id already checked these files." >&2
    echo "run=$id"
    exit 0
  fi
done
echo "No earlier run checked these files." >&2
echo "run="
