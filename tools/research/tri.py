"""Evaluate a render against at a reference on three measures.

  mad   the acceptance metric (lower is better)
  ssim  structural similarity (higher is better)
  edge  sobel direction agreement (higher is better)

Usage: python tools/research/tri.py <reference> <render>
"""
import sys

import numpy as np
from PIL import Image
from scipy.ndimage import uniform_filter


def ssim(a, b, win=8):
    a, b = a.mean(axis=2), b.mean(axis=2)
    c1, c2 = (0.01 * 255) ** 2, (0.03 * 255) ** 2
    ma, mb = uniform_filter(a, win), uniform_filter(b, win)
    va = uniform_filter(a * a, win) - ma**2
    vb = uniform_filter(b * b, win) - mb**2
    cov = uniform_filter(a * b, win) - ma * mb
    return float((((2 * ma * mb + c1) * (2 * cov + c2)) / ((ma**2 + mb**2 + c1) * (va + vb + c2))).mean())


def edge(a, b):
    def sobel(img):
        g = img.mean(axis=2)
        gx = np.zeros_like(g)
        gy = np.zeros_like(g)
        gx[:, 1:-1] = g[:, 2:] - g[:, :-2]
        gy[1:-1, :] = g[2:, :] - g[:-2, :]
        return gx, gy, np.hypot(gx, gy)

    ax, ay, am = sobel(a)
    bx, by, bm = sobel(b)
    m = (am > 12) & (bm > 12)
    if not m.any():
        return 0.0
    ax, ay, bx, by = ax[m], ay[m], bx[m], by[m]
    na, nb = np.hypot(ax, ay), np.hypot(bx, by)
    cos = (ax * bx + ay * by) / np.maximum(na * nb, 1e-6)
    mag = np.minimum(na, nb) / np.maximum(np.maximum(na, nb), 1e-6)
    return float((np.abs(cos) * mag).mean())


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return
    ref = np.asarray(Image.open(sys.argv[1]).convert("RGB")).astype(float)
    ours = np.asarray(Image.open(sys.argv[2]).convert("RGB")).astype(float)
    if ref.shape != ours.shape:
        ours = np.asarray(
            Image.open(sys.argv[2]).convert("RGB").resize((ref.shape[1], ref.shape[0]))
        ).astype(float)
    print(f"mad  {np.abs(ref - ours).mean():8.4f}")
    print(f"ssim {ssim(ref, ours):8.4f}")
    print(f"edge {edge(ref, ours):8.4f}")


if __name__ == "__main__":
    main()
