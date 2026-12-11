#!/usr/bin/env bash
# Run the rebuilt engine against a legally owned NFS4 installation.
#
#   NFS4_GAME=/path/to/NFS4 scripts/run.sh --track UK
#   scripts/run.sh --game E:/NFS4 --track UK --screenshot build/uk.png --frames 60
set -euo pipefail
cd "$(dirname "$0")/.."

BIN="target/release/nfs4"
[[ -x "$BIN" ]] || BIN="target/debug/nfs4"
[[ -x "$BIN" ]] || { echo "build first: scripts/build.sh"; exit 1; }

ARGS=("$@")
if [[ ${#ARGS[@]} -eq 0 && -n "${NFS4_GAME:-}" ]]; then
  ARGS+=(--game "$NFS4_GAME")
fi
if [[ ${#ARGS[@]} -eq 0 ]]; then
  echo "usage: NFS4_GAME=/path/to/NFS4 scripts/run.sh [--track UK] [--screenshot out.png] [--frames N]"
  exit 1
fi

exec "$BIN" "${ARGS[@]}"
