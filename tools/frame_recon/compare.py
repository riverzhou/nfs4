#!/usr/bin/env python3
"""Compare a reconstructed frame with the RenderDoc thumbnail of ready1.

Metrics are computed after resizing the 3840x2160 replay to the thumbnail's
2048x1152 with Lanczos.  The HUD check measures the cyan panel borders, which
is insensitive to the text values (the reference and the dump can differ by a
timer tick in other frames) and catches geometric drift.

Exit code 0 iff:
  * every major region has MAE <= 5 (HUD left is allowed <= 5 as well),
  * every HUD panel border is within 2 px on all four sides.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

import numpy as np
from PIL import Image

REGIONS = {
    "all": (0, 0, 2048, 1152),
    "scene": (0, 200, 2048, 950),
    "sky": (300, 0, 1700, 300),
    "road": (700, 700, 1400, 1100),
    "car": (760, 650, 1300, 1050),
    "hud_l": (0, 0, 420, 1152),
    "hud_r": (1700, 0, 2048, 1152),
    "gauge": (1700, 750, 2048, 1100),
}

# Panel search windows; the cyan border is bright in G/B and dark in R.
PANELS = {
    "LAP": (0, 0, 215, 300),
    "TIME": (215, 0, 440, 220),
    "POSITION": (0, 750, 260, 1152),
    "ENGINE": (1780, 0, 2048, 220),
}


def cyan_bbox(img: np.ndarray, box: tuple[int, int, int, int]):
    x0, y0, x1, y1 = box
    sub = img[y0:y1, x0:x1]
    mask = (sub[:, :, 2] > 140) & (sub[:, :, 1] > 130) & (sub[:, :, 0] < 110)
    ys, xs = np.where(mask)
    if len(xs) == 0:
        return None
    return (int(x0 + xs.min()), int(y0 + ys.min()), int(x0 + xs.max()), int(y0 + ys.max()))


def ssim(a: np.ndarray, b: np.ndarray) -> float:
    a = a.astype(np.float64)
    b = b.astype(np.float64)
    mu_a, mu_b = a.mean(), b.mean()
    var_a, var_b = a.var(), b.var()
    cov = ((a - mu_a) * (b - mu_b)).mean()
    c1, c2 = (0.01 * 255) ** 2, (0.03 * 255) ** 2
    return float(((2 * mu_a * mu_b + c1) * (2 * cov + c2)) /
                 ((mu_a ** 2 + mu_b ** 2 + c1) * (var_a + var_b + c2)))


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--ref", type=Path, default=Path("build/rdc/thumb1.png"))
    ap.add_argument("--replay", type=Path, default=Path("build/recon/frame_576.png"))
    ap.add_argument("--out", type=Path, default=Path("build/recon/frame_2048.png"))
    ap.add_argument("--filter", choices=["nearest", "box", "bilinear", "bicubic", "lanczos"], default="lanczos")
    args = ap.parse_args(argv[1:])

    ref = np.asarray(Image.open(args.ref).convert("RGB"), dtype=np.int16)
    filters = {
        "nearest": Image.NEAREST,
        "box": Image.BOX,
        "bilinear": Image.BILINEAR,
        "bicubic": Image.BICUBIC,
        "lanczos": Image.LANCZOS,
    }
    replay_img = Image.open(args.replay).convert("RGB").resize((2048, 1152), filters[args.filter])
    replay_img.save(args.out)
    rep = np.asarray(replay_img, dtype=np.int16)

    print(f"reference {args.ref}  replay {args.replay}")
    worst = 0.0
    for name, (x0, y0, x1, y1) in REGIONS.items():
        d = np.abs(rep[y0:y1, x0:x1] - ref[y0:y1, x0:x1])
        mae = float(d.mean())
        worst = max(worst, mae)
        print(f"  {name:8s} MAE={mae:6.3f}  max={int(d.max()):3d}")
    print(f"  SSIM(all)={ssim(ref, rep):.5f}")

    geo_ok = True
    print("HUD panel borders (reference -> replay):")
    for name, box in PANELS.items():
        a = cyan_bbox(ref, box)
        b = cyan_bbox(rep, box)
        if a is None or b is None:
            print(f"  {name:8s} not found (ref={a}, replay={b})")
            geo_ok = False
            continue
        delta = tuple(abs(x - y) for x, y in zip(a, b))
        geo_ok &= max(delta) <= 2
        print(f"  {name:8s} {a} -> {b}  |d|={delta}")

    mae_ok = all(np.abs(rep[y0:y1, x0:x1] - ref[y0:y1, x0:x1]).mean() <= 5.0
                 for (x0, y0, x1, y1) in REGIONS.values())
    ok = bool(mae_ok and geo_ok)
    print(f"verdict: MAE<=5 {mae_ok}, HUD<=2px {geo_ok} -> {'PASS' if ok else 'FAIL'} (worst MAE {worst:.3f})")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
