"""Locate the retail HUD's cyan panel frames in a reference image and report their
bounding boxes, as the ground truth for the POS layout."""
import sys
import numpy as np
from PIL import Image

CYAN_MIN = (100, 150, 150)


def frames(path):
    a = np.asarray(Image.open(path).convert('RGB')).astype(int)
    h, w, _ = a.shape
    m = (a[:, :, 0] < 170) & (a[:, :, 1] > 120) & (a[:, :, 2] > 120) & (a[:, :, 1] > a[:, :, 0] + 25)
    # column/row projections of the cyan pixels give the frame edges
    cols = m.sum(axis=0)
    rows = m.sum(axis=1)
    col_peaks = [i for i, v in enumerate(cols) if v > h * 0.05]
    row_peaks = [i for i, v in enumerate(rows) if v > w * 0.05]
    def groups(idx, gap=8):
        out = []
        if not idx:
            return out
        s = p = idx[0]
        for i in idx[1:]:
            if i - p <= gap:
                p = i
            else:
                out.append((s, p)); s = p = i
        out.append((s, p))
        return out
    return groups(col_peaks), groups(row_peaks), (w, h)


if __name__ == '__main__':
    for p in sys.argv[1:]:
        cols, rows, size = frames(p)
        print(p, size)
        print('  vertical frame edges (x):', cols)
        print('  horizontal frame edges (y):', rows)
