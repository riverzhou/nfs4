#!/usr/bin/env python3
"""Extract the THRASH dispatch table and its call sites from the reference source.

- Table: 0x55A580 assigns each GetProcAddress result to a global (0x9E7FA0..).
- Call sites: count dword_9E7Fxx references across re/decompiled/all/*.c.

Output: docs/THRASH_DISPATCH.md
"""
import os
import re
from collections import Counter, defaultdict

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DEC = os.path.join(ROOT, "re", "decompiled", "all")
LOADER = os.path.join(DEC, "0055A580_sub_55A580.c")
OUT = os.path.join(ROOT, "docs", "THRASH_DISPATCH.md")

SYMBOL = re.compile(r"GetProcAddress\(\s*dword_5C3D18\s*,\s*(aThrash\w+)")
GLOBAL = re.compile(r"dword_9E7[0-9A-F]{3}")
REF = re.compile(r"dword_9E7[0-9A-F]{3}")

EXPORT_HINT = {
    "aThrashAbout0": "_THRASH_about@0",
    "aThrashClearwin": "_THRASH_clearwindow@0",
    "aThrashClip16": "_THRASH_clip@16",
    "aThrashDrawline": "_THRASH_drawline@8",
    "aThrashDrawline_0": "_THRASH_drawlinemesh@12",
    "aThrashDrawline_1": "_THRASH_drawlinestrip@8",
    "aThrashDrawpoin": "_THRASH_drawpoint@4",
    "aThrashDrawpoin_0": "_THRASH_drawpointstrip@8",
    "aThrashDrawpoin_1": "_THRASH_drawpointmesh@12",
    "aThrashDrawquad": "_THRASH_drawquad@16",
    "aThrashDrawquad_0": "_THRASH_drawquadmesh@12",
    "aThrashDrawtri1": "_THRASH_drawtri@12",
    "aThrashDrawtrif": "_THRASH_drawtrifan@8",
    "aThrashDrawtrim": "_THRASH_drawtrimesh@12",
    "aThrashDrawtris": "_THRASH_drawtristrip@8",
    "aThrashFlushwin": "_THRASH_flushwindow@0",
    "aThrashInit0": "_THRASH_init@0",
    "aThrashIs0": "_THRASH_is@0",
    "aThrashLockwind": "_THRASH_lockwindow@0",
    "aThrashPageflip": "_THRASH_pageflip@0",
    "aThrashRestore0": "_THRASH_restore@0",
    "aThrashSelectdi": "_THRASH_selectdisplay@4",
    "aThrashSetstate": "_THRASH_setstate@8",
    "aThrashSettextu": "_THRASH_settexture@4",
    "aThrashSetvideo": "_THRASH_setvideomode@12",
    "aThrashSync4": "_THRASH_sync@4",
    "aThrashTalloc": "_THRASH_talloc@20",
    "aThrashTreset0": "_THRASH_treset@0",
    "aThrashTupdate1": "_THRASH_tupdate@12",
    "aThrashUnlockwi": "_THRASH_unlockwindow@4",
    "aThrashWindow4": "_THRASH_window@4",
    "aThrashWriterec": "_THRASH_writerect@20",
}

def main():
    text = open(LOADER, encoding="utf-8", errors="ignore").read()
    table = []
    seen = set()
    for m in SYMBOL.finditer(text):
        before = text[: m.start()]
        globals_before = GLOBAL.findall(before)
        if not globals_before:
            continue
        g = globals_before[-1]
        if g in seen:
            continue
        seen.add(g)
        table.append((g, m.group(1)))
    refs = defaultdict(Counter)
    for name in os.listdir(DEC):
        if not name.endswith(".c"):
            continue
        t = open(os.path.join(DEC, name), encoding="utf-8", errors="ignore").read()
        for g in set(REF.findall(t)):
            refs[g][name] += 1
    lines = ["# THRASH dispatch table (from 0x55A580)", "",
             "The game resolves each export once and calls it through these globals. "
             "Call counts are literal references in the reference decompilation.", "",
             "| global | export | call refs | top callers |", "|---|---|---|---|"]
    for g, sym in sorted(table):
        exp = EXPORT_HINT.get(sym, sym)
        top = ", ".join(k for k, _ in refs.get(g, Counter()).most_common(3))
        total = sum(refs.get(g, Counter()).values())
        lines.append("| `0x%s` | `%s` | %d | %s |" % (g.replace("dword_", ""), exp, total, top))
    lines += ["", "## Notes", "",
              "- `0x55A580` also checks the descriptor signature (`D3D6/D3D7/3DFX`) and calls",
              "  `setstate(31,104)` + `about()` after loading.",
              "- 33 exports are resolved by retail `nfs4.exe`; the remaining 14 are present",
              "  in driver DLLs but unused by the game (see docs/THRASH_API.md)."]
    open(OUT, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("table entries:", len(table))

if __name__ == "__main__":
    main()
