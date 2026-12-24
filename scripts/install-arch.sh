#!/usr/bin/env bash
# Build the optimized native Sable browser, install it for this user, and
# optionally launch it. Intended for CachyOS, Omarchy, and other Arch systems.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
prefix="${SABLE_PREFIX:-${HOME:?HOME is required}/.local}"
launch=false

usage() {
  cat <<'EOF'
Usage: ./scripts/install-arch.sh [--run]

Installs Sable into $SABLE_PREFIX (default: ~/.local), building an optimized
release binary. Pass --run to start the installed browser when installation
finishes.
EOF
}

case "${1:-}" in
  "") ;;
  --run) launch=true ;;
  -h|--help)
    usage
    exit 0
    ;;
  *)
    usage >&2
    exit 2
    ;;
esac

if ! command -v pacman >/dev/null 2>&1; then
  cat >&2 <<'EOF'
Sable's one-command installer currently supports Arch-based systems such as
CachyOS and Omarchy. Install Rust, GTK4, and WebKitGTK 6 with your distribution
package manager, then run `cargo build --release` from this checkout.
EOF
  exit 2
fi

needs_dependencies=false
for command in cargo rustc pkg-config; do
  command -v "$command" >/dev/null 2>&1 || needs_dependencies=true
done
if ! pkg-config --exists gtk4 webkitgtk-6.0 2>/dev/null; then
  needs_dependencies=true
fi
# WebKit's HTML5 media path needs autovideosink, supplied by this runtime
# package on Arch. It is not a compile-time pkg-config dependency.
if ! pacman -Qq gst-plugins-good >/dev/null 2>&1; then
  needs_dependencies=true
fi
if [[ "$needs_dependencies" == true ]]; then
  "$root/scripts/install-arch-deps.sh"
fi

cd "$root"
echo "Building optimized Sable release…"
cargo build --release

install -Dm755 target/release/sable-browser "$prefix/bin/sable-browser"
install -Dm644 resources/io.github.koushikkkkkkkkkk.sable.desktop \
  "$prefix/share/applications/io.github.koushikkkkkkkkkk.sable.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$prefix/share/applications" >/dev/null 2>&1 || true
fi

cat <<EOF

Sable is installed:
  Binary:  $prefix/bin/sable-browser
  Desktop: $prefix/share/applications/io.github.koushikkkkkkkkkk.sable.desktop

Run it with:
  $prefix/bin/sable-browser
EOF

if "$launch"; then
  exec "$prefix/bin/sable-browser"
fi
