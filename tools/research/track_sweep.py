#!/usr/bin/env python3
"""Find which point on the track the reference/capture was taken from.

The capture is 4K and taken at an unknown position, so instead of hunting the
camera struct in memory (three attempts documented in docs/ALIGNMENT_SOURCES.md
all failed), this sweeps the camera along the track centreline and scores each
pose against the capture's thumbnail.  A coarse pass every `--step` metres finds
the neighbourhood; a refinement pass then narrows it down.

Usage::

    python tools/research/track_sweep.py --ref build/rdc/thumb.png \
        --vroad build/spline_world.json --step 50 --width 480 --height 270
"""

from __future__ import annotations

import argparse
import io
import json
import math
import subprocess
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
BIN = ROOT / "target/debug/nfs4.exe"


def build_config(base: str, pos, yaw: float, pitch: float, fov: float) -> str:
    import re

    cam = f"[{pos[0]:.2f},{pos[1]:.2f},{pos[2]:.2f},{yaw:.4f},{pitch:.4f},{fov:.1f}]"
    text = re.sub(r"static_cam: \[[^\]]*\]", f"static_cam: {cam}", base)
    # The car must sit in front of the camera; car_dist places it along the view.
    text = re.sub(r"car_dist:\s*[0-9.]+", "car_dist: 8.0", text)
    return text


def render(cfg: str, w: int, h: int, out: Path) -> np.ndarray | None:
    path = ROOT / "build/sweep.yaml"
    io.open(path, "w", encoding="utf-8", newline="\n").write(cfg)
    subprocess.run(
        [str(BIN), "--config", str(path), "--width", str(w), "--height", str(h),
         "--frames", "2", "--screenshot", str(out)],
        cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    if not out.is_file():
        return None
    return np.asarray(Image.open(out).convert("RGB").resize((w, h))).astype(float)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--ref", default="build/rdc/thumb.png")
    ap.add_argument("--vroad", default="build/spline_world.json")
    ap.add_argument("--config", default="configs/hud_start.yaml")
    ap.add_argument("--step", type=float, default=50.0)
    ap.add_argument("--width", type=int, default=480)
    ap.add_argument("--height", type=int, default=270)
    ap.add_argument("--height-above", type=float, default=2.2)
    ap.add_argument("--back", type=float, default=0.0)
    args = ap.parse_args()

    pts = np.array(json.loads((ROOT / args.vroad).read_text()), dtype=float)
    xz = pts[:, [0, 2]]
    seg = np.hypot(*np.diff(xz, axis=0).T)
    arc = np.concatenate([[0.0], np.cumsum(seg)])
    base = (ROOT / args.config).read_text(encoding="utf-8")
    ref = np.asarray(
        Image.open(ROOT / args.ref).convert("RGB").resize((args.width, args.height))
    ).astype(float)

    results = []
    s = 0.0
    out = ROOT / "build/sweep.png"
    while s < arc[-1]:
        i = int(np.searchsorted(arc, s).clip(0, len(arc) - 1))
        p = pts[i]
        j = min(i + 3, len(pts) - 1)
        fwd = pts[j] - pts[i]
        if np.linalg.norm(fwd[[0, 2]]) < 1e-3:
            s += args.step
            continue
        yaw = math.atan2(fwd[0], -fwd[2])
        pos = [p[0], p[1] + args.height_above, p[2]]
        img = render(build_config(base, pos, yaw, -0.05, 62.0), args.width, args.height, out)
        if img is None:
            s += args.step
            continue
        err = float(np.abs(ref - img).mean())
        results.append((err, round(s, 1), [round(v, 1) for v in pos], round(yaw, 3)))
        s += args.step

    results.sort()
    print(f"swept {len(results)} positions along {arc[-1]:.0f} m")
    for err, s, pos, yaw in results[:10]:
        print(f"  err {err:6.2f}  s={s:8.1f}  pos {pos}  yaw {yaw}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
