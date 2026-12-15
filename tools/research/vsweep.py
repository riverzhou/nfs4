"""Sweep a dial/engine env var across every view that shows the dials.

Usage: python tools/research/vsweep.py VAR v1 v2 v3 ...
"""
import os
import subprocess
import sys

import numpy as np
from PIL import Image

VIEWS = (
    ("configs/hud_start.yaml", "docs/images/reference/uk_hud.jpg", (2730, 1536)),
    ("configs/s1_road.yaml", "docs/images/reference/uk_road.jpg", (2730, 1536)),
    ("configs/capture.yaml", "build/rdc/thumb1.png", (2048, 1152)),
)


def main():
    var = sys.argv[1]
    for val in sys.argv[2:]:
        env = {**os.environ, var: val}
        parts = []
        for cfg, ref, (w, h) in VIEWS:
            subprocess.run(
                ["./target/debug/nfs4.exe", "--config", cfg, "--width", str(w),
                 "--height", str(h), "--frames", "2", "--screenshot", "build/vs.png"],
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=env)
            r = np.asarray(Image.open(ref).convert("RGB").resize((w, h))).astype(float)
            o = np.asarray(Image.open("build/vs.png").convert("RGB")).astype(float)
            parts.append(float(np.abs(r - o).mean()))
        print(f"{var}={val}: {[round(p,4) for p in parts]}  sum {sum(parts):.4f}", flush=True)


if __name__ == "__main__":
    main()
