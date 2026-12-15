#!/usr/bin/env bash
# Every document that states the four acceptance figures must state the current
# ones. The numbers live in several summaries and have drifted apart eight times
# during this work, so they are checked together rather than by eye.
set -u

cd "$(dirname "$0")/.." || exit 1

figs=$(bash scripts/check_reference_metrics.sh 2>&1 | awk '{print $5}')
road=$(echo "$figs" | sed -n 1p)
tunnel=$(echo "$figs" | sed -n 2p)
hud=$(echo "$figs" | sed -n 3p)
capture=$(./target/debug/nfs4.exe --config configs/capture.yaml --width 2048 --height 1152 \
    --frames 2 --screenshot build/_doccheck.png >/dev/null 2>&1; \
    python -c "
from PIL import Image
import numpy as np
c=np.asarray(Image.open('build/rdc/thumb1.png').convert('RGB')).astype(float)
o=np.asarray(Image.open('build/_doccheck.png').convert('RGB')).astype(float)
print(round(float(np.abs(c-o).mean()),3))")
rm -f build/_doccheck.png

echo "current: road=$road tunnel=$tunnel hud=$hud capture=$capture"
status=0
for doc in README.md docs/STATUS.md docs/HANDOVER.md docs/REFERENCE_ACCEPTANCE.md; do
    [ -f "$doc" ] || continue
    for pair in "road:$road" "tunnel:$tunnel" "hud:$hud" "capture:$capture"; do
        name=${pair%%:*}
        val=${pair##*:}
        # Compare on two decimals so 19.2500 and 19.250 both count.
        short=$(echo "$val" | cut -c1-5)
        if ! grep -q "$short" "$doc"; then
            echo "  MISSING $name ($short) in $doc"
            status=1
        fi
    done
done
[ $status -eq 0 ] && echo "all documents carry the current figures"
exit $status
