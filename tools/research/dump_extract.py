#!/usr/bin/env python3
"""Extract the retail constants we compare against from a live memory dump.

The dump is produced by `tools/research/retail_snap.py snap NAME`, which writes
`NAME.bin` plus `NAME.bin.ranges.json`. This script turns that binary asset into a
small, committable JSON of **numbers only** (no game data), so the structured
values survive in the repository and can be diffed against our implementation.

Usage::

    python tools/research/dump_extract.py build/rdc/ready1.bin \
        -o docs/data/retail_snapshot.json

Every address here comes from the decompiled sources; see docs/ALIGNMENT_SOURCES.md.
"""

from __future__ import annotations

import argparse
import json
import struct
from pathlib import Path

# name -> (address, type, comment/source)
GLOBALS: list[tuple[str, int, str, str]] = [
    ("ambient_red", 0x5BA2F0, "u32", "sub_432230 ambient multiply; HILLS INI says 100"),
    ("ambient_green", 0x5BA2F4, "u32", "sub_432230"),
    ("ambient_blue", 0x5BA2F8, "u32", "sub_432230"),
    ("fog_color_argb", 0x7C85EC, "hex32", "sub_4C70A0 [fog] fogColor"),
    ("fog_density", 0x7C85F0, "u32", "sub_4C70A0 [fog] fogDensity (0..100)"),
    ("fog_horizon", 0x7C85E8, "f32", "sub_4C70A0 [fog] fogHorizon (0..1)"),
    ("fog_regions", 0x7C85F4, "u32", "sub_4C70A0 [fog] fogNumRegions"),
    ("screen_width", 0x853A98, "u32", "sub_4CE720 HUD scaling input (w)"),
    ("screen_height", 0x853A9C, "u32", "sub_4CE720 HUD scaling input (h)"),
    ("hud_scale_x", 0x7CB088, "f32", "sub_4CE720 = w * 0.0015625 (w/640)"),
    ("hud_scale_y", 0x7CB08C, "f32", "sub_4CE720 = h * 0.00208333 (h/480)"),
    ("hud_text_scale", 0x7CB080, "f32", "sub_4CE720 = h * 0.0125 (h/80)"),
    ("hud_scale_106", 0x7CB084, "f32", "sub_4CE720 = w * 0.009375"),
    ("hud_scale_30", 0x7CB07C, "f32", "sub_4CE720 = h * 0.0333333 (h/30)"),
    ("light_theta", 0x7C8AAC, "f32", "sub_4C70A0 [light] lightTheta"),
    ("light_rho", 0x7C8AB0, "f32", "sub_4C70A0 [light] lightRho"),
]

SIZE = {"u8": 1, "u16": 2, "u32": 4, "i32": 4, "f32": 4, "f64": 8, "hex32": 4}


def load(path: Path) -> tuple[bytes, list[dict]]:
    blob = path.read_bytes()
    side = path.with_suffix(path.suffix + ".ranges.json")
    if not side.is_file():
        raise SystemExit(f"missing {side}")
    return blob, json.loads(side.read_text())


def read(blob: bytes, ranges: list[dict], va: int, n: int) -> bytes | None:
    for r in ranges:
        if r["start"] <= va and va + n <= r["end"]:
            off = r["offset"] + (va - r["start"])
            return blob[off : off + n]
    return None


def decode(raw: bytes, kind: str):
    if kind == "u32":
        return struct.unpack_from("<I", raw, 0)[0]
    if kind == "f32":
        return round(struct.unpack_from("<f", raw, 0)[0], 6)
    if kind == "hex32":
        return f"0x{struct.unpack_from('<I', raw, 0)[0]:08X}"
    return int.from_bytes(raw, "little")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("dump", type=Path)
    ap.add_argument("-o", "--out", type=Path, required=True)
    args = ap.parse_args()

    blob, ranges = load(args.dump)
    found: dict[str, object] = {}
    missing: list[str] = []
    for name, va, kind, _src in GLOBALS:
        raw = read(blob, ranges, va, SIZE[kind])
        if raw is None or len(raw) < SIZE[kind]:
            missing.append(f"{name} @0x{va:08X}")
            continue
        found[name] = decode(raw, kind)

    out = {
        "source": args.dump.name,
        "dump_bytes": len(blob),
        "ranges": len(ranges),
        "values": found,
        "missing": missing,
        "notes": {name: src for name, _va, _k, src in GLOBALS if name in found},
    }
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(out, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps(found, indent=2))
    if missing:
        print("missing:", ", ".join(missing))
    print(f"wrote {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
