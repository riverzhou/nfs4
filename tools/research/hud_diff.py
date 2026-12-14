#!/usr/bin/env python3
"""Per-panel HUD comparison against the retail Vulkan capture.

Renders our HUD at the capture's resolution and reports, panel by panel, the mean
absolute difference plus a side-by-side crop for eyeballing. Panel rectangles are
in capture pixels (2048x1152); they come from the capture's own row/column
profiles (see docs/ALIGNMENT_SOURCES.md).

Usage::

    python tools/research/hud_diff.py                      # default config
    python tools/research/hud_diff.py -c configs/hud_start.yaml -o build/hud
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
CAPTURE = ROOT / "build/rdc/thumb.png"
BIN = ROOT / "target/debug/nfs4.exe"

# name -> (x0, y0, x1, y1) in capture pixels (2048x1152)
PANELS = {
    "lap_strip": (0, 0, 215, 40),
    "map": (0, 40, 215, 300),
    "time": (216, 0, 415, 182),
    "mirror": (700, 0, 1650, 200),
    "engine": (1750, 0, 2048, 190),
    "list": (0, 830, 270, 1152),
    "dials": (1600, 780, 2048, 1152),
}


def render(config: Path, out: Path, width: int = 2048, height: int = 1152) -> None:
    cmd = [
        str(BIN),
        "--config",
        str(config),
        "--width",
        str(width),
        "--height",
        str(height),
        "--frames",
        "2",
        "--screenshot",
        str(out),
    ]
    subprocess.run(cmd, cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("-c", "--config", default="configs/hud_start.yaml")
    ap.add_argument("-o", "--out", default="build/hud_diff")
    args = ap.parse_args()

    outdir = ROOT / args.out
    outdir.mkdir(parents=True, exist_ok=True)
    shot = outdir / "ours.png"
    render(ROOT / args.config, shot)

    cap = np.asarray(Image.open(CAPTURE).convert("RGB")).astype(float)
    ours = np.asarray(Image.open(shot).convert("RGB")).astype(float)

    rows = []
    for name, (x0, y0, x1, y1) in PANELS.items():
        e = float(np.abs(cap[y0:y1, x0:x1] - ours[y0:y1, x0:x1]).mean())
        rows.append((e, name))
        w, h = x1 - x0, y1 - y0
        a = Image.open(CAPTURE).convert("RGB").crop((x0, y0, x1, y1))
        b = Image.open(shot).convert("RGB").crop((x0, y0, x1, y1))
        d = np.abs(cap[y0:y1, x0:x1] - ours[y0:y1, x0:x1]).mean(axis=2)
        dm = Image.fromarray(np.clip(d * 3, 0, 255).astype(np.uint8)).convert("RGB")
        sheet = Image.new("RGB", (w * 3 + 12, h + 18), (10, 10, 12))
        sheet.paste(a, (0, 16))
        sheet.paste(b, (w + 6, 16))
        sheet.paste(dm, (w * 2 + 12, 16))
        dr = ImageDraw.Draw(sheet)
        dr.text((2, 2), f"{name} capture", fill=(255, 255, 0))
        dr.text((w + 8, 2), f"ours {e:.2f}", fill=(0, 255, 255))
        dr.text((w * 2 + 14, 2), "|diff| x3", fill=(255, 120, 120))
        sheet.save(outdir / f"{name}.png")

    rows.sort(reverse=True)
    print(f"{'panel':12s} {'err':>7s}")
    for e, name in rows:
        print(f"{name:12s} {e:7.2f}")
    print(f"{'FULL':12s} {float(np.abs(cap - ours).mean()):7.2f}")
    print(f"crops -> {outdir}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
