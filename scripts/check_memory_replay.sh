#!/usr/bin/env bash
# Memory-dump acceptance oracle (higher authority than the JPEG reference shots).
#
# Replay the NFS4MEMJ frame journal embedded in the full retail process dump
# (`pairfinal.full.bin`, frame 1455) with the *current* nfs4-gfx renderer and
# compare the 3840x2160 result with the same-frame RenderDoc present image
# (`pairfinal.rdc_4k.png`).  The recorded acceptance value is byte-for-byte
# equality (MAE 0, 0 different pixels).
#
# The two inputs are local forensic artifacts (gitignored: they contain retail
# data).  When they are absent the script prints SKIP and exits 0 so a fresh
# clone/CI without the artifacts is not a false failure.
#
# Usage: scripts/check_memory_replay.sh [dump.bin] [gold_4k.png]
set -euo pipefail
cd "$(dirname "$0")/.."

DUMP="${1:-build/rdc/pairfinal.full.bin}"
GOLD="${2:-build/recon/journals/pairfinal.rdc_4k.png}"
OUT_DIR="build/tmp"
OUT="$OUT_DIR/memory_oracle_replay.png"
METRICS="$OUT_DIR/memory_oracle_metrics.json"

for f in "$DUMP" "$GOLD"; do
  if [ ! -f "$f" ]; then
    echo "SKIP memory oracle: missing $f (gitignored local forensic artifact)"
    exit 0
  fi
done
mkdir -p "$OUT_DIR"

BIN="target/debug/memory_replay"
[ -x "$BIN.exe" ] && BIN="$BIN.exe"
if [ ! -x "$BIN" ]; then
  cargo build -p nfs4-tools --bin memory_replay >/dev/null
  [ -x "$BIN.exe" ] && BIN="$BIN.exe"
fi

"$BIN" "$DUMP" --out "$OUT" 2>&1 | tail -1
python tools/memory_recon/compare_replay.py "$GOLD" "$OUT" --max-mae 0 --json "$METRICS"
python - "$METRICS" <<'PY'
import json, sys
m = json.load(open(sys.argv[1]))
ok = m.get("rgb_exact") and m.get("mae_8bit") == 0 and m.get("max_abs") == 0
print(f"memory oracle: MAE={m['mae_8bit']} max={m['max_abs']} diff%={m['different_percent']} rgb_exact={m.get('rgb_exact')}")
if not ok:
    print("FAIL: memory_replay no longer reproduces the same-frame RenderDoc present")
    raise SystemExit(1)
print("PASS memory oracle: current renderer reproduces pairfinal frame 1455 byte-for-byte")
PY
