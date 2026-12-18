#!/usr/bin/env bash
# Memory-dump acceptance oracle (higher authority than the JPEG reference shots).
#
# 1) Replay the NFS4MEMJ frame journal embedded in the full retail process dump
#    (`pairfinal.full.bin`, frame 1455) with the *current* nfs4-gfx renderer
#    and compare the 3840x2160 result with the same-frame RenderDoc present
#    image (`pairfinal.rdc_4k.png`).
# 2) Replay every `build/recon/journals/*.mfs` journal that has a same-frame
#    `.mfs.live.png` next to it (live_capture snapshots) and compare to it,
#    also checking the replay frame number against `*.mfs.done`.
#
# Recorded acceptance is byte-for-byte equality (MAE 0, max 0, rgb_exact).
# Inputs are gitignored local forensic artifacts: when absent the script prints
# SKIP and exits 0 so a clean clone/CI without them is not a false failure.
#
# Usage: scripts/check_memory_replay.sh
set -euo pipefail
cd "$(dirname "$0")/.."

OUT_DIR="build/tmp"
mkdir -p "$OUT_DIR"

BIN="target/debug/memory_replay"
[ -x "$BIN.exe" ] && BIN="$BIN.exe"
if [ ! -x "$BIN" ]; then
  cargo build -p nfs4-tools --bin memory_replay >/dev/null
  [ -x "$BIN.exe" ] && BIN="$BIN.exe"
fi

pass=0
fail=0
skip=0

# check <label> <oracle_png> <replay_png> <metrics_json> <frame>
check() {
  local label="$1" oracle="$2" replay="$3" metrics="$4" frame="$5"
  if ! python tools/memory_recon/compare_replay.py "$oracle" "$replay" --max-mae 0 --json "$metrics" >/dev/null; then
    echo "FAIL $label: compare_replay rejected the replay (non-zero MAE or size mismatch)"
    fail=$((fail + 1))
    return
  fi
  if python - "$metrics" "$label" "$frame" <<'PY'
import json, sys
m = json.load(open(sys.argv[1]))
ok = bool(m.get("rgb_exact")) and m.get("mae_8bit") == 0 and m.get("max_abs") == 0
print(f"{'PASS' if ok else 'FAIL'} {sys.argv[2]}: frame={sys.argv[3]} MAE={m['mae_8bit']} max={m['max_abs']} diff%={m['different_percent']} rgb_exact={m.get('rgb_exact')}")
raise SystemExit(0 if ok else 1)
PY
  then
    pass=$((pass + 1))
  else
    fail=$((fail + 1))
  fi
}

# 1) pairfinal: NFS4MEMJ embedded in the raw full-process dump vs RenderDoc present.
DUMP="build/rdc/pairfinal.full.bin"
GOLD="build/recon/journals/pairfinal.rdc_4k.png"
if [ -f "$DUMP" ] && [ -f "$GOLD" ]; then
  line=$("$BIN" "$DUMP" --out "$OUT_DIR/memory_oracle_replay.png" 2>&1 | tail -1)
  echo "$line"
  frame=$(sed -nE 's/.*frame=([0-9]+).*/\1/p' <<<"$line")
  check pairfinal "$GOLD" "$OUT_DIR/memory_oracle_replay.png" "$OUT_DIR/memory_oracle_metrics.json" "$frame"
else
  echo "SKIP pairfinal oracle: missing $DUMP or $GOLD (gitignored forensic artifact)"
  skip=$((skip + 1))
fi

# 2) every NFS4MEMJ journal with a same-frame live PNG oracle.
shopt -s nullglob
for mfs in build/recon/journals/*.mfs; do
  live="${mfs}.live.png"
  [ -f "$live" ] || continue
  base=$(basename "$mfs" .mfs)
  line=$("$BIN" "$mfs" --out "$OUT_DIR/memory_oracle_${base}.png" 2>&1 | tail -1)
  echo "$line"
  frame=$(sed -nE 's/.*frame=([0-9]+).*/\1/p' <<<"$line")
  want=$(sed -nE 's/.*frame=([0-9]+).*/\1/p' "${mfs}.done" 2>/dev/null || true)
  if [ -n "$want" ] && [ "$want" != "$frame" ]; then
    echo "FAIL $base: replay frame $frame != .done frame $want"
    fail=$((fail + 1))
    continue
  fi
  check "$base" "$live" "$OUT_DIR/memory_oracle_${base}.png" "$OUT_DIR/memory_oracle_${base}.json" "$frame"
done
shopt -u nullglob

echo "memory oracle summary: pass=$pass fail=$fail skip=$skip"
[ "$fail" -eq 0 ]
