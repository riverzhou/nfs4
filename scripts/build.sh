#!/usr/bin/env bash
# Cross-platform release build helper.
#
#   scripts/build.sh                # host target
#   scripts/build.sh aarch64-apple-darwin
set -euo pipefail
cd "$(dirname "$0")/.."

TARGET="${1:-}"
if [[ -n "$TARGET" ]]; then
  cargo build --workspace --release --target "$TARGET"
  echo "built target/$TARGET/release/nfs4"
else
  cargo build --workspace --release
  echo "built target/release/nfs4"
fi
