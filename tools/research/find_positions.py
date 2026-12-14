#!/usr/bin/env python3
"""Find candidate world positions in a retail memory dump.

The retail process keeps the player car, the chase camera and the minimap ball as
plain float triples in its .data/.bss. This script slides a 3-float window over
every dumped range and keeps candidates that sit near the track's centreline,
which is the one constraint we can evaluate offline: both the car and the camera
are always within a few metres of the road.

Usage::

    python tools/research/find_positions.py build/rdc/ready1.bin \
        --vroad build/vroad.json --max-dist 6 --y-tol 12

`--vroad` is a JSON array of [x, y, z] centreline points; export it from the FRD
(`frd.FRD(...).vroads[i].refpt`).
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dump", type=Path)
    ap.add_argument("--vroad", type=Path, required=True)
    ap.add_argument("--max-dist", type=float, default=6.0)
    ap.add_argument("--y-tol", type=float, default=12.0)
    ap.add_argument("--min-y", type=float, default=-20.0)
    ap.add_argument("--max-y", type=float, default=40.0)
    args = ap.parse_args()

    pts = np.array(json.loads(args.vroad.read_text()), dtype=float)
    blob = args.dump.read_bytes()
    ranges = json.loads(
        args.dump.with_suffix(args.dump.suffix + ".ranges.json").read_text()
    )

    hits: list[tuple[int, float, float, float, float]] = []
    for r in ranges:
        data = blob[r["offset"] : r["offset"] + (r["end"] - r["start"])]
        n = len(data) // 4
        if n < 3:
            continue
        vals = np.frombuffer(data[: n * 4], dtype="<f4")
        triples = np.stack([vals[:-2:1], vals[1:-1:1], vals[2::1]], axis=1)
        x, y, z = triples[:, 0], triples[:, 1], triples[:, 2]
        ok = (
            (x > -2600)
            & (x < 2600)
            & (z > -2600)
            & (z < 2600)
            & (y > args.min_y)
            & (y < args.max_y)
        )
        idx = np.nonzero(ok)[0]
        for i in idx:
            d = float(np.min(np.hypot(pts[:, 0] - x[i], pts[:, 2] - z[i])))
            if d > args.max_dist:
                continue
            # the car and camera sit close to the road's own height
            nearest = int(np.argmin(np.hypot(pts[:, 0] - x[i], pts[:, 2] - z[i])))
            if abs(pts[nearest, 1] - y[i]) > args.y_tol:
                continue
            hits.append((r["start"] + i * 4, float(x[i]), float(y[i]), float(z[i]), d))

    print(f"{len(hits)} candidates within {args.max_dist} m of the centreline")
    seen: set[tuple[int, int, int]] = set()
    for addr, x, y, z, d in hits:
        key = (round(x / 4), round(y / 4), round(z / 4))
        if key in seen:
            continue
        seen.add(key)
        print(f"  0x{addr:08X}  ({x:9.2f},{y:8.2f},{z:9.2f})  dist {d:5.2f}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
