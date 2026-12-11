#!/usr/bin/env python3
"""Extract the TR.INI -> global struct map from the Hex-Rays reference source.

Parses GetPrivateProfileStringA(...) + following sscanf_(...) in the track INI
loader (0x4C70A0) and prints symbol / global / format / inferred type.
"""
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
SRC = os.path.join(ROOT, "re", "decompiled", "all", "004C70A0_sub_4C70A0.c")
CALL = re.compile(r"GetPrivateProfileStringA\(\s*(\w+)\s*,\s*(\w+)\s*,[^;]*?\);")
SCAN = re.compile(r"sscanf_\(\s*(\w+)\s*,\s*\"([^\"]+)\"\s*,\s*&(\w+)")
FMT_TYPE = {"%d": "i32", "%f": "f32", "[%d,%d,%d]": "[u8;3]"}

def main():
    text = open(SRC, encoding="utf-8", errors="ignore").read()
    rows = []
    for m in CALL.finditer(text):
        section, key = m.group(1), m.group(2)
        tail = text[m.end():m.end() + 400]
        s = SCAN.search(tail)
        if not s:
            continue
        fmt, target = s.group(2), s.group(3)
        rows.append((section, key, target, fmt, FMT_TYPE.get(fmt, fmt)))
    print("| # | section sym | key sym | global | fmt | type |")
    print("|---|---|---|---|---|---|")
    for i, r in enumerate(rows):
        print("| %d | `%s` | `%s` | `%s` | `%s` | `%s` |" % (i, r[0], r[1], r[2], r[3], r[4]))
    print("\n%d entries" % len(rows))

if __name__ == "__main__":
    main()
