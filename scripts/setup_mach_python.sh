#!/usr/bin/env bash
# Create the Python 3.12 interpreter Mach needs without replacing Arch's
# system Python. This uses uv because rolling Arch systems normally ship only
# the current Python minor release.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
venv="${1:-$root/.venv-mach}"

if ! command -v uv >/dev/null 2>&1; then
  cat >&2 <<'EOF'
uv is required to install an isolated CPython 3.12 runtime.

On Omarchy/Arch:
  sudo pacman -S --needed uv

Do not replace /usr/bin/python or downgrade Arch's system Python.
EOF
  exit 2
fi

uv python install 3.12
uv venv --python 3.12 "$venv"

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
