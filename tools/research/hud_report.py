"""Per-element HUD comparison: crops every POS item from a reference/our render pair
and reports the mean absolute difference, ordered by severity."""
import sys
import numpy as np
from PIL import Image

POS = 'E:/NFS4/DATA/GAMEART/HUD1.POS'


def parse_pos(path=POS):
    items = {}
    for line in open(path, encoding='latin-1'):
        if ':' not in line or '(' not in line:
            continue
        name, rest = line.split(':', 1)
        nums = []
        for tok in rest.replace('(', ' ').replace(')', ' ').replace('-', ' ').split(','):
            pass
        # robust: pull all floats
        import re
        nums = [float(v) for v in re.findall(r'-?\d+\.\d+', rest)]
        if len(nums) >= 4:
            items[name.strip()] = (nums[0], nums[1], nums[2], nums[3])
    return items


def rect(item, w, h):
    x, y, iw, ih = item
    hw = h * 4.0 / 3.0
    rw, rh = iw * hw, ih * h
    rx = w - (1.0 - x) * hw if x + iw * 0.5 > 0.5 else x * hw
    return int(rx), int(y * h), int(rw), int(rh)


if __name__ == '__main__':
    ref_p, our_p = sys.argv[1], sys.argv[2]
    r = np.asarray(Image.open(ref_p).convert('RGB')).astype(float)
    o = np.asarray(Image.open(our_p).convert('RGB')).astype(float)
    H, W, _ = r.shape
    rows = []
    for name, it in parse_pos().items():
        x, y, w, h = rect(it, W, H)
        if w <= 2 or h <= 2:
            continue
        x1, y1 = max(0, x), max(0, y)
        x2, y2 = min(W, x + w), min(H, y + h)
        d = np.abs(r[y1:y2, x1:x2] - o[y1:y2, x1:x2]).mean()
        rows.append((round(float(d), 1), name, (x1, y1, x2 - x1, y2 - y1)))
    rows.sort(reverse=True)
    for d, name, rc in rows:
        print(f'{name:14s} {d:6.1f}  rect={rc}')
