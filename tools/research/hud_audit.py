#!/usr/bin/env python3
"""Structural audit of every HUD subsystem against the capture.

The overall mean-absolute-difference mixes three different things: layout (where
a panel sits), styling (its border, colours, font size) and content (the numbers
and names the race happened to produce). Layout and styling must match exactly;
content cannot, because the capture is a different moment. This tool therefore
reports them separately per subsystem so the remaining work is unambiguous.

Usage::

    python tools/research/hud_audit.py build/rdc/thumb.png build/shot.png
    python tools/research/hud_audit.py --size 2048x1152 --json build/hud.json ...

Each subsystem is described by a rectangle plus the structural tests that matter
for it: border colour coverage, dominant fill colours, horizontal band edges and
text-row extents.
"""

from __future__ import annotations

import argparse
import json
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np
from PIL import Image


@dataclass
class Report:
    name: str
    rect: tuple[int, int, int, int]
    mad: float = 0.0
    rows: dict[str, float] = field(default_factory=dict)
    notes: list[str] = field(default_factory=list)


def load(path: Path, size: tuple[int, int]) -> np.ndarray:
    img = Image.open(path).convert("RGB")
    if img.size != size:
        img = img.resize(size, Image.LANCZOS)
    return np.asarray(img).astype(np.int16)


def cyan_edges(img: np.ndarray, rect) -> tuple[int, int, int, int] | None:
    """Bounding box of the cyan HUD frame inside `rect`.

    Only pixels belonging to a *line* count: a column must be cyan over most of
    its height (a vertical border) and a row over most of its width (a horizontal
    one). Without that test the route line, the map markers and antialiased text
    all register and the measured box no longer describes the frame.
    """
    x0, y0, x1, y1 = rect
    sub = img[y0:y1, x0:x1]
    m = (sub[:, :, 1] > 110) & (sub[:, :, 1] > sub[:, :, 0] + 35) & (sub[:, :, 2] > 95)
    h, w = m.shape[:2]
    cols = m.sum(axis=0) > h * 0.3
    rows = m.sum(axis=1) > w * 0.3
    if not cols.any() or not rows.any():
        return None
    xs = np.nonzero(cols)[0]
    ys = np.nonzero(rows)[0]
    return (x0 + int(xs.min()), y0 + int(ys.min()), x0 + int(xs.max()), y0 + int(ys.max()))


def band_profile(img: np.ndarray, rect, bands: int = 6) -> list[list[int]]:
    """Mean colour of `bands` equal horizontal slices of the rectangle."""
    x0, y0, x1, y1 = rect
    out = []
    h = max(1, (y1 - y0) // bands)
    for i in range(bands):
        sub = img[y0 + i * h : y0 + (i + 1) * h, x0:x1]
        if sub.size:
            out.append([int(v) for v in sub.reshape(-1, 3).mean(axis=0)])
    return out


def text_rows(img: np.ndarray, rect, thr: int = 110) -> list[tuple[int, int]]:
    """Runs of rows containing bright pixels (text lines)."""
    x0, y0, x1, y1 = rect
    sub = img[y0:y1, x0:x1]
    bright = (sub.mean(axis=2) > thr).any(axis=1)
    runs, start = [], None
    for i, b in enumerate(bright):
        if b and start is None:
            start = i
        elif not b and start is not None:
            runs.append((y0 + start, y0 + i - 1))
            start = None
    if start is not None:
        runs.append((y0 + start, y0 + len(bright) - 1))
    return runs


SUBSYSTEMS = {
    # name: (rect, tests)
    "lap_strip": ((0, 0, 215, 48), ("edges", "bands", "rows")),
    "minimap": ((0, 40, 215, 310), ("edges", "bands")),
    "time_panel": ((216, 0, 420, 200), ("edges", "bands", "rows")),
    "list_panel": ((0, 828, 272, 1152), ("edges", "bands", "rows")),
    "engine_panel": ((1740, 0, 2048, 200), ("edges", "bands", "rows")),
    "tachometer": ((1820, 780, 2020, 1000), ("bands",)),
    "speedometer": ((1820, 980, 2020, 1152), ("bands",)),
    "mirror": ((718, 8, 1226, 168), ("bands",)),
}


def audit(ref: np.ndarray, ours: np.ndarray) -> list[Report]:
    reports: list[Report] = []
    for name, (rect, tests) in SUBSYSTEMS.items():
        x0, y0, x1, y1 = rect
        r = Report(name=name, rect=rect)
        r.mad = float(np.abs(ref[y0:y1, x0:x1] - ours[y0:y1, x0:x1]).mean())
        if "edges" in tests:
            a, b = cyan_edges(ref, rect), cyan_edges(ours, rect)
            r.notes.append(f"frame ref={a} ours={b}")
            if a and b:
                d = tuple(b[i] - a[i] for i in range(4))
                r.rows["frame_delta"] = float(sum(abs(v) for v in d))
                r.notes.append(f"delta={d}")
        if "bands" in tests:
            pa, pb = band_profile(ref, rect), band_profile(ours, rect)
            r.notes.append(f"bands ref={pa}")
            r.notes.append(f"bands ours={pb}")
            r.rows["band_mad"] = float(
                np.mean([abs(x - y) for a_, b_ in zip(pa, pb) for x, y in zip(a_, b_)])
            )
        if "rows" in tests:
            ra, rb = text_rows(ref, rect), text_rows(ours, rect)
            r.rows["row_count_ref"] = float(len(ra))
            r.rows["row_count_ours"] = float(len(rb))
            r.notes.append(f"text rows ref={ra}")
            r.notes.append(f"text rows ours={rb}")
        reports.append(r)
    return reports


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("reference")
    ap.add_argument("ours")
    ap.add_argument("--size", default="2048x1152")
    ap.add_argument("--json", default="")
    args = ap.parse_args()
    w, h = (int(v) for v in args.size.lower().split("x"))
    # The reference must be the one the configuration under test is tuned to:
    # hud_start belongs to uk_hud and capture to thumb1.png, and their panels
    # differ in translucency, so comparing the wrong pair reports a large error
    # that says nothing about the render (see docs/HUD_ALIGNMENT.md R62).
    name = Path(args.reference).name.lower()
    if name.startswith('thumb'):
        print('note: thumb*.png pairs with configs/capture.yaml; hud_start is')
        print('      tuned to uk_hud.jpg, and comparing it against a thumb')
        print('      reports the panel translucency difference instead.')
    elif name.startswith('uk_'):
        print('note: uk_*.jpg pairs with s1_road, s2_tunnel or hud_start;')
        print('      the dump-capture comparison uses build/rdc/thumb1.png.')
    ref = load(Path(args.reference), (w, h))
    ours = load(Path(args.ours), (w, h))

    reports = audit(ref, ours)
    total = 0.0
    for r in reports:
        total += r.mad
        print(f"\n== {r.name}  mad {r.mad:.2f}  ({r.rect[2]-r.rect[0]}x{r.rect[3]-r.rect[1]})")
        for k, v in r.rows.items():
            print(f"   {k}: {v:.1f}")
        for note in r.notes:
            print(f"   {note}")
    print(f"\nmean over subsystems: {total/len(reports):.2f}")

    if args.json:
        Path(args.json).write_text(
            json.dumps(
                [
                    {
                        "name": r.name,
                        "rect": r.rect,
                        "mad": r.mad,
                        "metrics": r.rows,
                        "notes": r.notes,
                    }
                    for r in reports
                ],
                indent=2,
            ),
            encoding="utf-8",
        )
        print(f"wrote {args.json}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
