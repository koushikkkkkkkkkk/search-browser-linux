#!/usr/bin/env bash
# Fetch the locked Firefox revision and materialize the Sable overlay.
# This script does not install OS dependencies or invoke `mach bootstrap`.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
lock="$root/config/gecko.lock"
target="${1:-$root/.work/gecko}"

value() {
  local key="$1"
  sed -n "s/^${key}=//p" "$lock" | head -n 1
}

repo="$(value repository)"
revision="$(value revision)"

if [[ -z "$repo" || -z "$revision" ]]; then
  echo "config/gecko.lock is missing repository or revision" >&2
  exit 2
fi

if [[ -e "$target" && ! -d "$target/.git" ]]; then
  echo "Refusing to overwrite non-git path: $target" >&2
  exit 2
fi

if [[ ! -d "$target/.git" ]]; then
  mkdir -p "$(dirname -- "$target")"
  git init "$target"
  git -C "$target" remote add origin "$repo"
fi

git -C "$target" fetch --depth=1 origin "$revision"
git -C "$target" checkout --detach --force FETCH_HEAD

python3 "$root/scripts/apply_overlay.py" --gecko "$target"

cat <<EOF

Sable's Firefox source tree is ready at:
  $target

Next steps:
  1. Install the current Firefox build dependencies for CachyOS/Arch.
  2. Create the Python 3.12 Mach interpreter: $root/scripts/setup_mach_python.sh
  3. Bootstrap Firefox dependencies: $root/.venv-mach/bin/python "$target/mach" bootstrap
  4. Review $target/.mozconfig after scripts/build_firefox.sh writes it.
  5. Run: $root/scripts/build_firefox.sh "$target"
EOF
