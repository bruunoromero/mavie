#!/usr/bin/env bash
# Installs the pinned build tools into `.tools/bin/`.
# Downloads Trunk's official release binary (with SHA-256 check) when available, which takes
# seconds instead of compiling hundreds of crates, and skips any tool already at the right version.
set -euo pipefail
cd "$(dirname "$0")/.."

trunk_version=$(sed -nE 's/^trunk-version *= *"=?([^"]+)"/\1/p' frontend/Trunk.toml)
worker_build_version=0.9.0
tools="$PWD/.tools"

if [ -z "$trunk_version" ]; then
  echo "Could not read trunk-version from frontend/Trunk.toml." >&2
  exit 1
fi

install_trunk() {
  if [ -x "$tools/bin/trunk" ] \
    && [ "$("$tools/bin/trunk" --version 2>/dev/null || true)" = "trunk $trunk_version" ]; then
    echo "trunk $trunk_version is already installed."
    return
  fi

  local os arch target=""
  os=$(uname -s)
  arch=$(uname -m)
  case "$os:$arch" in
    Linux:x86_64) target="x86_64-unknown-linux-gnu" ;;
    Linux:aarch64 | Linux:arm64) target="aarch64-unknown-linux-gnu" ;;
    Darwin:x86_64) target="x86_64-apple-darwin" ;;
    Darwin:arm64 | Darwin:aarch64) target="aarch64-apple-darwin" ;;
  esac

  if [ -n "$target" ]; then
    local base="https://github.com/trunk-rs/trunk/releases/download/v${trunk_version}"
    local archive="trunk-${target}.tar.gz"
    local tmp
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' RETURN
    echo "Downloading trunk $trunk_version ($target)..."
    if curl -fsSL "$base/$archive" -o "$tmp/$archive" \
      && curl -fsSL "$base/$archive.sha256" -o "$tmp/$archive.sha256"; then
      local expected actual
      expected=$(awk '{print $1}' "$tmp/$archive.sha256")
      if command -v sha256sum >/dev/null 2>&1; then
        actual=$(sha256sum "$tmp/$archive" | awk '{print $1}')
      else
        actual=$(shasum -a 256 "$tmp/$archive" | awk '{print $1}')
      fi
      if [ "$expected" != "$actual" ]; then
        echo "SHA-256 mismatch for $archive (expected $expected, got $actual)." >&2
        exit 1
      fi
      mkdir -p "$tools/bin"
      tar -xzf "$tmp/$archive" -C "$tools/bin" trunk
      chmod +x "$tools/bin/trunk"
      echo "Installed trunk $trunk_version."
      return
    fi
  fi

  cargo install --locked --root "$tools" "trunk@$trunk_version"
}

install_worker_build() {
  if [ -x "$tools/bin/worker-build" ] && [ -x "$tools/bin/worker-codegen" ] \
    && [ "$("$tools/bin/worker-build" --version 2>/dev/null || true)" = "$worker_build_version" ]; then
    echo "worker-build $worker_build_version is already installed."
    return
  fi
  cargo install --locked --root "$tools" "worker-build@$worker_build_version"
}

install_trunk
install_worker_build
