#!/usr/bin/env bash
# Fast local quality checks. Requires the same native packages as run.sh.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
