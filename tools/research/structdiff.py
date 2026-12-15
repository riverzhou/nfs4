"""Supplementary structural comparison for the reference views.

The acceptance metric is a plain mean absolute difference, which rewards large
flat areas matching and largely ignores local structure - a wrong car covering a
gap can score better than no car at all. This reports two measures that respond
to structure, so a decision can be argued on more than the number:

  ssim   mean structural similarity over 8x8 windows (higher is better)
  edge   agreement of Sobel gradient directions, 0..1 (higher is better)

Usage: python tools/research/structdiff.py <reference> <render>
"""
import sys

import numpy as np
from PIL import Image
from scipy.ndimage import uniform_filter


def ssim(a, b, win=8):
    a = a.mean(axis=2)
    b = b.mean(axis=2)
    c1, c2 = (0.01 * 255) ** 2, (0.03 * 255) ** 2
    mu_a = uniform_filter(a, win)
    mu_b = uniform_filter(b, win)
    va = uniform_filter(a * a, win) - mu_a**2
    vb = uniform_filter(b * b, win) - mu_b**2
    cov = uniform_filter(a * b, win) - mu_a * mu_b
    num = (2 * mu_a * mu_b + c1) * (2 * cov + c2)
    den = (mu_a**2 + mu_b**2 + c1) * (va + vb + c2)
    return float((num / den).mean())


def sobel(img):
    g = img.mean(axis=2)
    gx = np.zeros_like(g)
    gy = np.zeros_like(g)
    gx[:, 1:-1] = g[:, 2:] - g[:, :-2]
    gy[1:-1, :] = g[2:, :] - g[:-2, :]
    mag = np.hypot(gx, gy)
    return gx, gy, mag


def edge_agreement(a, b):
    ax, ay, am = sobel(a)
    bx, by, bm = sobel(b)
    m = (am > 12) & (bm > 12)
    if not m.any():
        return 0.0
    ax, ay = ax[m], ay[m]
    bx, by = bx[m], by[m]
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
    print(f"mad   {np.abs(ref - ours).mean():8.4f}   (the acceptance metric, lower is better)")
    print(f"ssim  {ssim(ref, ours):8.4f}   (higher is better)")
    print(f"edge  {edge_agreement(ref, ours):8.4f}   (higher is better)")


if __name__ == "__main__":
    main()
