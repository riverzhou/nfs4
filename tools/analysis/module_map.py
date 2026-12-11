#!/usr/bin/env python3
"""Cluster Hex-Rays reference source into engine modules using literal strings.

String anchors are far more reliable than identifier keywords. Each function's
quoted string literals are matched against per-module anchor lists, then tags
propagate through the call graph (2 hops). Writes modules.json + MODULE_MAP.md.
"""
import json
import os
import re
from collections import Counter, defaultdict

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
DEC = os.path.join(ROOT, "re", "decompiled", "all")
OUT_JSON = os.path.join(ROOT, "re", "decompiled", "modules.json")
OUT_MD = os.path.join(ROOT, "docs", "MODULE_MAP.md")

ANCHORS = {
    "renderer": ["_THRASH_", "thrash.ini", "ThrashDriver", "d3da", "vulkan", "setstate"],
    "track": ["Tr.ini", "TrN.ini", "TrW.ini", "TrNW.ini", "TR.FRD", "TRACKS", "SPD", "HEIGHTS",
              "TR.CAM", "vroad"],
    "car": ["carp.txt", "car.fce", ".fce", "CAR.VIV", "careng", "car00.tga"],
    "audio": ["eacsnd.dll", "BNK", ".asf", ".ASF", "MUSIC", "DirectSound"],
    "ui": ["MENUS", "FEART", "TEXT.", "HUD.QFS", ".MNU", "FEDATA"],
    "input": ["DirectInput", "DIK_", "joystick"],
    "net": ["NPS", "WSA", "socket", "multiplayer", "IPX"],
    "files": [".viv", ".VIV", ".qfs", ".QFS", "CreateFileA"],
}
SEEDS = {
    0x55A580: "renderer",  # THRASH loader
    0x4C70A0: "track",     # TrN.ini / TrW.ini loader
    0x4F8610: "net",       # NPS client
    0x42AD90: "ui",        # language/frontend strings
}
STRING_RE = re.compile('"([^"]{2,120})"')


def main():
    fstrs = {int(k): v for k, v in json.load(open(os.path.join(ROOT, "re", "ida", "out", "function_strings.json"))).items()}
    funcs = {}
    for name in os.listdir(DEC):
        if not name.endswith(".c"):
            continue
        try:
            text = open(os.path.join(DEC, name), encoding="utf-8", errors="ignore").read()
        except OSError:
            continue
        ea = int(name.split("_", 1)[0], 16)
        strings = " ".join(fstrs.get(ea, []))
        scores = {}
        for module, keys in ANCHORS.items():
            n = sum(strings.count(k) for k in keys)
            if n:
                scores[module] = n
        best = max(scores.items(), key=lambda kv: kv[1]) if scores else ("unknown", 0)
        funcs[ea] = {"file": name, "scores": scores, "score": best[1],
                     "module": best[0] if best[1] >= 1 else "unknown"}
    for ea, mod in SEEDS.items():
        if ea in funcs:
            funcs[ea]["module"] = mod
            funcs[ea]["score"] = max(funcs[ea]["score"], 5)

    edges = json.load(open(os.path.join(ROOT, "re", "ida", "out", "callgraph.json")))
    out_edges = defaultdict(list)
    in_edges = defaultdict(list)
    for a, b in edges:
        out_edges[a].append(b)
        in_edges[b].append(a)

    # 2-hop propagation to unknowns.
    for _ in range(2):
        changed = 0
        for ea, info in funcs.items():
            if info["module"] != "unknown":
                continue
            votes = Counter()
            for c in in_edges.get(ea, []) + out_edges.get(ea, []):
                m = funcs.get(c, {}).get("module")
                if m and m != "unknown":
                    votes[m] += 1
            if votes and votes.most_common(1)[0][1] >= 2:
                info["module"] = votes.most_common(1)[0][0]
                changed += 1
        if not changed:
            break

    with open(OUT_JSON, "w", encoding="utf-8") as fh:
        json.dump({str(k): v for k, v in funcs.items()}, fh)

    by_mod = defaultdict(list)
    for ea, info in funcs.items():
        by_mod[info["module"]].append(ea)
    lines = ["# NFS4 module map (auto-generated)", "",
             "Source: Hex-Rays reference decompilation (`re/decompiled/`, gitignored). "
             "Classification: literal-string anchors + 2-hop callgraph propagation.", "",
             "| module | functions |", "|---|---|"]
    for mod, items in sorted(by_mod.items(), key=lambda kv: -len(kv[1])):
        lines.append("| %s | %d |" % (mod, len(items)))
    lines.append("")
    for mod, items in sorted(by_mod.items(), key=lambda kv: -len(kv[1])):
        lines.append("## %s — %d functions" % (mod, len(items)))
        lines.append("")
        ranked = sorted(items, key=lambda ea: -funcs[ea].get("score", 0))[:30]
        for ea in ranked:
            lines.append("- `0x%08X` `%s` (score %d)" % (ea, funcs[ea]["file"], funcs[ea].get("score", 0)))
        if len(items) > 30:
            lines.append("- ... %d more" % (len(items) - 30))
        lines.append("")
    os.makedirs(os.path.dirname(OUT_MD), exist_ok=True)
    open(OUT_MD, "w", encoding="utf-8").write("\n".join(lines))
    print("modules:", {m: len(v) for m, v in by_mod.items()})


if __name__ == "__main__":
    main()
