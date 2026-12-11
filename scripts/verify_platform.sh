#!/usr/bin/env bash
# One-command platform verification for the NFS4 rebuild.
#
#   scripts/verify_platform.sh [game-dir]
#
# Runs: toolchain info -> fmt -> clippy -> build -> tests -> THRASH selftest
#       -> full asset verify (if game data is present) -> screenshot.
# Exits non-zero on the first real failure; render steps are skipped (with a
# loud warning) if no Vulkan device is available.
set -euo pipefail
cd "$(dirname "$0")/.."

GAME="${1:-${NFS4_GAME:-}}"
report() { printf '\n== %s ==\n' "$*"; }

report "toolchain"
rustc --version
cargo --version

report "format"
cargo fmt --all -- --check

report "clippy"
cargo clippy --workspace --all-targets -- -D warnings

report "build"
cargo build --workspace --locked

report "tests"
cargo test --workspace --locked

report "THRASH selftest"
if command -v vulkaninfo >/dev/null 2>&1 && vulkaninfo --summary >/dev/null 2>&1; then
  cargo run -q -p nfs4 -- --selftest --frames 10
else
  echo "WARNING: no Vulkan device (vulkaninfo failed); skipping render selftest"
fi

if [[ -n "$GAME" && -d "$GAME" ]]; then
  report "asset verify ($GAME)"
  cargo run -q -p nfs4-tools -- verify "$GAME"
  report "screenshot"
  if command -v vulkaninfo >/dev/null 2>&1; then
    cargo run -q -p nfs4 -- --game "$GAME" --track UK --frames 2 --screenshot target/platform.png
    ls -l target/platform.png
  fi
else
  echo "note: no game directory given (pass one or set NFS4_GAME); skipping verify/screenshot"
fi

report "done"
