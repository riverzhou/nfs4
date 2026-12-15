#!/usr/bin/env bash
# Render the three reference configs and compare them against docs/images/reference.
# Fails if a metric drifts by more than TOLERANCE from the recorded value, so a
# change that silently regresses the acceptance shots is caught before shipping.
#
# Usage: scripts/check_reference_metrics.sh [tolerance]   (default 0.05)
set -euo pipefail
cd "$(dirname "$0")/.."

TOL="${1:-0.05}"
BIN="target/debug/nfs4.exe"
[ -x "$BIN" ] || BIN="target/debug/nfs4"
OUT="build/metrics"
mkdir -p "$OUT"

# Recorded native (2730x1536) values; keep in sync with docs/REFERENCE_ACCEPTANCE.md.
declare -A EXPECT=([s1_road]=21.22 [s2_tunnel]=17.57 [hud_start]=20.32)
declare -A REF=([s1_road]=uk_road [s2_tunnel]=uk_tunnel [hud_start]=uk_hud)

status=0
for cfg in s1_road s2_tunnel hud_start; do
  "$BIN" --config "configs/$cfg.yaml" --width 2730 --height 1536 \
         --frames 2 --screenshot "$OUT/$cfg.png" >/dev/null 2>&1
  got=$(python - "$OUT/$cfg.png" "docs/images/reference/${REF[$cfg]}.jpg" <<'PY'
import sys
import numpy as np
from PIL import Image
a = np.asarray(Image.open(sys.argv[1]).convert("RGB")).astype(float)
b = np.asarray(Image.open(sys.argv[2]).convert("RGB")).astype(float)
print(f"{np.abs(a - b).mean():.3f}")
PY
)
  exp="${EXPECT[$cfg]}"
  verdict=$(python - "$got" "$exp" "$TOL" <<'PY'
import sys
got, exp, tol = float(sys.argv[1]), float(sys.argv[2]), float(sys.argv[3])
print("ok" if abs(got - exp) <= tol else "DRIFT")
PY
)
  printf '%-10s expected %-6s got %-6s %s\n' "$cfg" "$exp" "$got" "$verdict"
  [ "$verdict" = "ok" ] || status=1
done
exit "$status"
