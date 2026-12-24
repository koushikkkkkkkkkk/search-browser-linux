#!/usr/bin/env bash
# Build and run an optimized native Sable browser from this checkout.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

missing=()
for command in cargo rustc pkg-config; do
  command -v "$command" >/dev/null 2>&1 || missing+=("$command")
done

if ((${#missing[@]})); then
  cat >&2 <<EOF
Missing build tools: ${missing[*]}

On Omarchy/CachyOS run:
  ./scripts/install-arch-deps.sh
EOF
  exit 2
fi

missing_packages=()
pkg-config --exists gtk4 || missing_packages+=("gtk4")
pkg-config --exists webkitgtk-6.0 || missing_packages+=("webkitgtk-6.0")
if ((${#missing_packages[@]})); then
  cat >&2 <<EOF
Missing native development packages: ${missing_packages[*]}

On Omarchy/CachyOS run:
  ./scripts/install-arch-deps.sh
EOF
  exit 2
fi

exec cargo run --release "$@"
