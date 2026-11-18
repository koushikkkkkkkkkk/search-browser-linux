#!/usr/bin/env bash
# Install the native dependencies for the Rust/GTK/WebKit application.
set -euo pipefail

if ! command -v pacman >/dev/null 2>&1; then
  cat >&2 <<'EOF'
This helper is for Arch-based systems such as CachyOS and Omarchy.
Install a Rust toolchain, GTK4 development files, and WebKitGTK 6 development
files with your distribution package manager, then run scripts/run.sh.
EOF
  exit 2
fi

packages=(
  base-devel
  cargo
  rust
  pkgconf
  gtk4
  webkitgtk-6.0
  gst-plugins-good
  glib2
  libsoup3
  desktop-file-utils
)

echo "Sable needs native GTK4 and WebKitGTK 6 development packages."
echo "Installing: ${packages[*]}"
echo
sudo pacman -S --needed "${packages[@]}"

echo
printf '%s\n' 'Dependencies installed. Start Sable with: ./scripts/run.sh'
