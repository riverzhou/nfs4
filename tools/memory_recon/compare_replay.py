#!/usr/bin/env python3
"""Compare a memory-replayed PNG with the same-frame live driver PNG.

    python tools/memory_recon/compare_replay.py \
        build/recon/journals/raceauto.mfs.live.png \
        build/recon/journals/raceauto.replay.png

The live PNG is only an oracle for validation; it is not an input to
``memory_replay``.  Exit status is 0 when the dimensions match and mean
absolute error (8-bit channels) is at most --max-mae (default 0.05).
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("live", type=Path)
    ap.add_argument("replay", type=Path)
    ap.add_argument("--max-mae", type=float, default=0.05)
    ap.add_argument("--json", type=Path)
    args = ap.parse_args()

    a = np.asarray(Image.open(args.live).convert("RGBA"), dtype=np.int16)
    b = np.asarray(Image.open(args.replay).convert("RGBA"), dtype=np.int16)
    result = {
        "live": str(args.live),
        "replay": str(args.replay),
        "live_size": [int(a.shape[1]), int(a.shape[0])],
        "replay_size": [int(b.shape[1]), int(b.shape[0])],
        "same_dimensions": bool(a.shape == b.shape),
    }
    ok = a.shape == b.shape
    if ok:
        d = np.abs(a - b)
        n = a.shape[0] * a.shape[1]
        not_equal = np.any(d != 0, axis=2)
        result.update(
            {
                "mae_8bit": float(d.mean()),
                "max_abs": int(d.max()),
                "different_pixels": int(not_equal.sum()),
                "total_pixels": int(n),
                "different_percent": float(100.0 * not_equal.sum() / n),
                "rgb_exact": bool(np.array_equal(a[:, :, :3], b[:, :, :3])),
                "mae_per_rgba": [float(x) for x in d.mean(axis=(0, 1))],
            }
        )
        ok = result["mae_8bit"] <= args.max_mae
    print(json.dumps(result, indent=1))
    if args.json:
        args.json.write_text(json.dumps(result, indent=1) + "\n")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
