#!/usr/bin/env python3
"""Side-by-side zoom crops for the A/B review (human-eye pass).

Usage:
    python tools/research/ab_zoom.py <row> <region> [out.png]

rows    : road | tunnel | hud | capture   (the four A/B board rows)
regions : dial   bottom-right gauge cluster
          car    the player car region
          env    whole frame downscaled (environment/lighting)
          hud    full HUD band (top panels + bottom lists)
          mirror rear-view mirror + time panel
          road   road surface / markings strip
"""
from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]

REF = {
    "road": ROOT / "docs/images/reference/uk_road.jpg",
    "tunnel": ROOT / "docs/images/reference/uk_tunnel.jpg",
    "hud": ROOT / "docs/images/reference/uk_hud.jpg",
    "capture": ROOT / "build/rdc/thumb1.png",
}
OURS = {
    "road": ROOT / "build/metrics/s1_road.png",
    "tunnel": ROOT / "build/metrics/s2_tunnel.png",
    "hud": ROOT / "build/metrics/hud_start.png",
    "capture": ROOT / "build/ab_capture_ours.png",
}

# region boxes in each frame's native space (ref/ours may differ in size;
# boxes are given as fractions of width/height).
REGIONS = {
    "dial":   (0.84, 0.62, 1.00, 1.00),
    "car":    (0.25, 0.42, 0.78, 0.98),
    "env":    (0.00, 0.06, 1.00, 0.75),
    "hud":    (0.00, 0.00, 1.00, 1.00),
    "mirror": (0.00, 0.00, 0.55, 0.30),
    "road":   (0.00, 0.45, 1.00, 1.00),
}


def main() -> int:
    row, region = sys.argv[1], sys.argv[2]
    out = Path(sys.argv[3]) if len(sys.argv) > 3 else ROOT / "build" / f"zoom_{row}_{region}.png"
    x0, y0, x1, y1 = REGIONS[region]
    panels = []
    for src in (REF[row], OURS[row]):
        im = Image.open(src).convert("RGB")
        w, h = im.size
        crop = im.crop((int(x0 * w), int(y0 * h), int(x1 * w), int(y1 * h)))
        panels.append(crop)
    # scale both to the same height, stack side by side with a white separator
    H = 900
    scaled = [p.resize((max(1, int(p.width * H / p.height)), H), Image.LANCZOS) for p in panels]
    sep = 8
    total = sum(p.width for p in scaled) + sep
    board = Image.new("RGB", (total, H), (255, 255, 255))
    x = 0
    for p in scaled:
        board.paste(p, (x, 0))
        x += p.width + sep
    out.parent.mkdir(parents=True, exist_ok=True)
    board.save(out)
    print(out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())