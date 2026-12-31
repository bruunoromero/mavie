#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# In a folder of its own, because Playwright removes what it takes for unused beside it, such as the
# Chromium that Claude's cloud sessions come with.
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.tools/webkit-browsers"

# Debian 13 is the one system that Playwright has no packages for.
[ ! -f /etc/os-release ] || . /etc/os-release
if [[ ${ID:-} != debian || ${VERSION_CODENAME:-} != trixie ]]; then
  exec npx --no-install playwright install --with-deps webkit
fi

mkdir -p .tools
scratch=$(mktemp -d .tools/webkit-setup.XXXXXX)
trap 'rm -r -- "$scratch"' EXIT
docker run --rm debian:trixie-slim sh -ec '
  apt-get update >&2
  cd /tmp
  apt-get download "$@" >&2
  tar -cf - ./*.deb
' sh libcairo-script-interpreter2 libgles2 libgraphene-1.0-0 libgtk-4-1 libharfbuzz-icu0 \
  libhidapi-hidraw0 libhyphen0 liblzo2-2 libmanette-0.2-0 | tar -xf - -C "$scratch"

for package in "$scratch"/*.deb; do
  dpkg-deb -x "$package" "$scratch/root"
done

# Keep the browser and libraries together in a checkout-owned cache. MiniBrowser sets its
# own library path on launch, which includes each bundle's sys/lib directory.
PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS=1 npx --no-install playwright install webkit
browser=$(node -p "require('playwright').webkit.executablePath()")
for bundle in "$(dirname "$browser")"/minibrowser-{gtk,wpe}; do
  mkdir -p "$bundle/sys/lib"
  cp -a "$scratch"/root/usr/lib/*-linux-gnu/*.so.* "$bundle/sys/lib/"
done
