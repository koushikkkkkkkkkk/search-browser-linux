#!/usr/bin/env bash
# Create the Python 3.12 interpreter Mach needs without replacing Arch's
# system Python. Prefer a versioned interpreter already installed by Omarchy;
# use uv only when Python 3.12 is otherwise unavailable.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
venv="${1:-$root/.venv-mach}"

# Omarchy installations may already have a versioned Python 3.12 executable.
# Prefer it: this needs no package installation, avoids stale-mirror failures,
# and still leaves the system's Python 3.14 untouched. Use uv only as a fallback.
if command -v python3.12 >/dev/null 2>&1; then
  python3.12 -m venv "$venv"
elif command -v uv >/dev/null 2>&1; then
  uv python install 3.12
  uv venv --python 3.12 "$venv"
else
  cat >&2 <<'EOF'
Python 3.12 is required for Mach and neither python3.12 nor uv is available.

Install a versioned Python 3.12 interpreter, or install uv and run this command
again. On Omarchy/Arch, once Pacman mirrors are healthy:
  sudo pacman -S --needed uv

Do not replace /usr/bin/python or downgrade Arch's system Python.
EOF
  exit 2
fi

"$venv/bin/python" - <<'PY'
import sys

if sys.version_info[:2] != (3, 12):
    raise SystemExit(f"Expected Python 3.12, found {sys.version}")
print(f"Mach interpreter ready: {sys.executable} ({sys.version.split()[0]})")
PY

cat <<EOF

Use this interpreter for direct Mach commands:
  $venv/bin/python .work/gecko/mach bootstrap

scripts/build_firefox.sh discovers this venv automatically. To use a different
Python 3.12 interpreter, set MACH_PYTHON=/absolute/path/to/python.
EOF
