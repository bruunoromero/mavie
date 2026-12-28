#!/usr/bin/env bash
# Made-up owners live with Mavie for weeks (rules/examples/simulate.rs):
#
#   npm run simulate                         2000 owners
#   npm run simulate -- 500                  another number
#   npm run simulate -- 2000 origin/main     also compares with the rules of that commit
#   npm run simulate -- 2000 only 16         just one owner, to look into a problem
set -euo pipefail
cd "$(dirname "$0")/.."

owners=${1:-2000}
shift || true

# Apart from other builds, which are slow here or tuned for size.
export CARGO_PROFILE_RELEASE_OPT_LEVEL=2 CARGO_PROFILE_RELEASE_LTO=off
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true
export CARGO_PROFILE_RELEASE_INCREMENTAL=true

# In the checkout given, which is this one or a copy of an older one. Each needs a target
# directory of its own, or cargo runs the program of the other. Keeping both under `target/`
# lets CI cache the older build's dependencies as well.
simulate() {
  local checkout=$1 target=$2
  shift 2
  CARGO_TARGET_DIR="$PWD/target/$target" cargo run --quiet --release --locked \
    --manifest-path "$checkout/Cargo.toml" -p mavie-rules --example simulate -- "$@"
}

if [ $# -eq 0 ] || [ "$1" = only ]; then
  simulate "$PWD" simulate "$owners" "$@"
  exit
fi

commit=$(git rev-parse --verify "$1^{commit}")
older=$(mktemp -d)
trap 'rm -rf "$older"' EXIT
git archive "$commit" | tar -x -C "$older"
# The same owners for both versions.
mkdir -p "$older/rules/examples"
cp rules/examples/simulate.rs "$older/rules/examples/"
simulate "$older" simulate-older "$owners" record "$older/record"
simulate "$PWD" simulate "$owners" against "$older/record"
