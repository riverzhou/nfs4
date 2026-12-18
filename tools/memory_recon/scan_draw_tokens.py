#!/usr/bin/env python3
"""Scan a memory dump for retail vulkana's encoded draw tokens.

The retail Vulkan driver records draw ranges in heap as
``9c 00 02 20 <u32 first_vertex> <u32 vertex_count>``.  This is the same
encoding discovered in ``ready1.bin``; in a *complete* process dump it forms
ordered frame streams with main-pass ranges starting at 0 and the fixed
overlay token ``(99994, 6)``.

Usage:
    python tools/memory_recon/scan_draw_tokens.py build/rdc/full_retail_race.bin \
        --ranges build/rdc/full_retail_race.bin.ranges.json
"""

from __future__ import annotations

import argparse
import json
import struct
from pathlib import Path

MARKER = b"\x9c\x00\x02\x20"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("dump", type=Path)
    ap.add_argument("--ranges", type=Path)
    args = ap.parse_args()
    blob = args.dump.read_bytes()
    ranges = json.loads(args.ranges.read_text()) if args.ranges else []

    def va_of(off: int) -> int | None:
        for r in ranges:
            if r["offset"] <= off < r["offset"] + r["end"] - r["start"]:
                return r["start"] + off - r["offset"]
        return None

    tokens = []
    p = 0
    while True:
        p = blob.find(MARKER, p)
        if p < 0 or p + 12 > len(blob):
            break
        first, count = struct.unpack_from("<II", blob, p + 4)
        tokens.append({"offset": p, "va": va_of(p), "first": first, "count": count})
        p += 1

    # Longest run where every draw starts where the previous one ended.
    best_start = best_len = 0
    cur_start = 0
    for i in range(1, len(tokens) + 1):
        if i < len(tokens) and tokens[i]["first"] == tokens[i - 1]["first"] + tokens[i - 1]["count"]:
            continue
        if i - cur_start > best_len:
            best_start, best_len = cur_start, i - cur_start
        cur_start = i
    run = tokens[best_start:best_start + best_len]
    main_runs = []
    for i, t in enumerate(tokens):
        if t["first"] == 0 and t["count"] >= 24:
            # walk contiguous draws until the next gap
            j = i
            total = 0
            while j < len(tokens) and (j == i or tokens[j]["first"] == tokens[j - 1]["first"] + tokens[j - 1]["count"]):
                total += tokens[j]["count"]
                j += 1
            main_runs.append(
                {
                    "token_index": i,
                    "draws": j - i,
                    "vertex_count_sum": total,
                    "first_va": hex(tokens[i]["va"]) if tokens[i]["va"] is not None else None,
                    "last": tokens[j - 1]["first"] + tokens[j - 1]["count"],
                    "next_tokens": [
                        [tokens[k]["first"], tokens[k]["count"]]
                        for k in range(j, min(j + 5, len(tokens)))
                    ],
                }
            )
    print(json.dumps(
        {
            "dump": str(args.dump),
            "draw_tokens": len(tokens),
            "longest_contiguous": {"draws": best_len, "sum": sum(t["count"] for t in run),
                                   "first": run[0]["first"] if run else None,
                                   "end": (run[-1]["first"] + run[-1]["count"]) if run else None},
            "main_runs": main_runs[:12],
        },
        indent=1,
    ))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
