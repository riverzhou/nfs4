#!/usr/bin/env bash
# Stage 3 baseline: engine-rendered countdown frame (4K) vs the Vulkan frame
# captured at the memory-dump frame (pairfinal.rdc present, 4K PNG).
#
# Gate remains scripts/check_memory_replay.sh (memory replay, 0-diff).
# This script only reports the *engine path* gap; it is not yet a gate.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="${1:-build/tmp/stage3_countdown_engine_4k.png}"
GOLD="build/recon/journals/pairfinal.rdc_4k.png"
BIN="target/debug/nfs4"
[ -x "$BIN.exe" ] && BIN="$BIN.exe"
if [ ! -x "$BIN" ]; then
  cargo build -p nfs4 >/dev/null
  [ -x "$BIN.exe" ] && BIN="$BIN.exe"
fi

"$BIN" --config configs/state_bridge_grid.yaml --width 3840 --height 2160 --frames 2 \
  --screenshot "$OUT" >/dev/null 2>&1

if [ ! -f "$GOLD" ]; then
  echo "SKIP stage-3 gold: missing $GOLD (gitignored forensic artifact)"
  exit 0
fi

python - "$OUT" "$GOLD" <<'PY'
import sys
import numpy as np
from PIL import Image
a = np.asarray(Image.open(sys.argv[1]).convert("RGB")).astype(float)
b = np.asarray(Image.open(sys.argv[2]).convert("RGB")).astype(float)
if a.shape != b.shape:
    print(f"FAIL size mismatch {a.shape} vs {b.shape}")
    raise SystemExit(1)
mae = float(np.abs(a - b).mean())
print(f"stage3 engine countdown vs pairfinal dump-frame Vulkan present: MAE={mae:.3f} (baseline, not a pass gate)")
PY
echo "memory oracle gate (must stay 0-diff): scripts/check_memory_replay.sh"
