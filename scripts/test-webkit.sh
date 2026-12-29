#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ -d .tools/webkit-browsers ]]; then
  export PLAYWRIGHT_BROWSERS_PATH="$PWD/.tools/webkit-browsers"
  # Playwright's system linker cache check cannot see libraries bundled with MiniBrowser.
  export PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS=1
fi
exec npx --no-install playwright test --project=webkit "$@"
