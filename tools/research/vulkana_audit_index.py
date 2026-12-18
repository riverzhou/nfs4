#!/usr/bin/env python3
"""Build a machine-readable index of re/decompiled/vulkana for the driver audit.

This script is read-only with respect to the retail data.  It produces:
  tools/research/out/vulkana_audit_index.json
  tools/research/out/vulkana_function_index.tsv

The index records, for every decompiled function:
  * EA, name, size, category (driver / crt / driver_cleanup)
  * direct callers/callees (callgraph fixed up to containing functions)
  * export roots that can reach it through direct calls
  * string literals, imported API names and global identifiers found in its
    pseudocode, used to group functions by subsystem.
"""
from __future__ import annotations

import bisect
import json
import re
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEC = ROOT / "re" / "decompiled" / "vulkana"
OUT = ROOT / "tools" / "research" / "out"

# Driver code occupies the first block of .text except the CRT initializer
# thunks at the very start, and the static-destructor block at the end.
DRIVER_START = 0x10001220
DRIVER_END = 0x10044E70
CLEANUP_START = 0x10068500


def load_exports() -> list[tuple[str, int]]:
    exports = []
    pat = re.compile(r"- `([^`]+)` @ (0x[0-9A-Fa-f]+)")
    for line in (DEC / "exports.md").read_text(encoding="utf-8").splitlines():
        m = pat.match(line)
        if m:
            exports.append((m.group(1), int(m.group(2), 16)))
    return exports


def main() -> None:
    functions = json.loads((DEC / "functions.json").read_text(encoding="utf-8"))
    manifest = {
        m["ea"]: m for m in json.loads((DEC / "manifest.json").read_text(encoding="utf-8"))
    }
    by_ea = {f["ea"]: f for f in functions}
    starts = sorted(by_ea)

    def owner(addr: int) -> int | None:
        i = bisect.bisect_right(starts, addr) - 1
        if i >= 0 and addr < starts[i] + by_ea[starts[i]]["size"]:
            return starts[i]
        return None

    edges = json.loads((DEC / "callgraph.json").read_text(encoding="utf-8"))
    callees: dict[int, set[int]] = defaultdict(set)
    callers: dict[int, set[int]] = defaultdict(set)
    for a, b in edges:
        if a not in by_ea:
            continue
        t = b if b in by_ea else owner(b)
        if t is None or t == a:
            continue
        callees[a].add(t)
        callers[t].add(a)

    exports = load_exports()
    export_roots = {ea: name for name, ea in exports if ea in by_ea}
    # DllEntryPoint reaches the driver's DllMain callback through CRT.
    export_roots[0x100457A5] = "DllEntryPoint"

    reach: dict[int, set[str]] = defaultdict(set)
    for root, label in export_roots.items():
        seen = {root}
        stack = [root]
        while stack:
            cur = stack.pop()
            reach[cur].add(label)
            for nxt in callees[cur]:
                if nxt not in seen:
                    seen.add(nxt)
                    stack.append(nxt)

    # External API names: imported functions plus Vulkan entry points resolved
    # through vkGetInstanceProcAddr/GetDeviceProcAddr (strings, not IAT).
    imports = []
    for line in (DEC / "imports.md").read_text(encoding="utf-8").splitlines():
        m = re.match(r"- `[^`]+` `([^`]+)` @", line)
        if m:
            imports.append(m.group(1))
    imported_names = sorted(set(imports), key=len, reverse=True)

    driver_names = sorted(
        {f["name"] for f in functions if f["name"].startswith(("sub_", "THRASH_", "__"))},
        key=len,
        reverse=True,
    )
    known_names = sorted(set(imported_names) | set(driver_names), key=len, reverse=True)
    call_re = re.compile(r"\b(" + "|".join(re.escape(n) for n in known_names) + r")\s*\(")
    string_re = re.compile(r'"((?:[^"\\]|\\.)*)"')
    global_re = re.compile(r"\b(?:dword|byte|word|unk|off|xmmword|qword)_[0-9A-Fa-f]+\b")
    ext_re = re.compile(r"\b(vk[A-Z][A-Za-z0-9]+|Get[A-Z][A-Za-z0-9]+|Set[A-Z][A-Za-z0-9]+|"
                        r"Create[A-Z][A-Za-z0-9]+|WriteFile|ReadFile|VirtualProtect|"
                        r"Enum[A-Z][A-Za-z0-9]+|DirectInput[A-Za-z0-9]+)\b")

    def category(ea: int) -> str:
        if DRIVER_START <= ea < DRIVER_END:
            return "driver"
        if ea >= CLEANUP_START:
            return "driver_cleanup"
        return "crt"

    entries = []
    for f in functions:
        ea = f["ea"]
        m = manifest.get(ea, {})
        path = Path(m.get("file", "")) if m.get("file") else Path()
        if not path.is_file():
            # manifest paths can carry a stale absolute prefix
            local = DEC / "all" / Path(str(m.get("file", ""))).name
            path = local if local.is_file() else path
        text = path.read_text(encoding="utf-8", errors="replace") if path.exists() else ""
        calls = set(call_re.findall(text))
        strings = []
        for raw in string_re.findall(text):
            try:
                val = bytes(raw, "utf-8").decode("unicode_escape")
            except UnicodeDecodeError:
                val = raw
            if len(val) >= 2:
                strings.append(val)
        ext = set(ext_re.findall(text)) | (calls & set(imported_names))
        globals_ = sorted(set(global_re.findall(text)))
        cat = category(ea)
        entries.append(
            {
                "ea": ea,
                "name": f["name"],
                "size": f["size"],
                "category": cat,
                "callers": sorted(callers.get(ea, set())),
                "callees": sorted(callees.get(ea, set())),
                "exports": sorted(reach.get(ea, set())),
                "calls": sorted(calls),
                "strings": strings,
                "external": sorted(ext),
                "globals": globals_,
                "file": str(path.relative_to(ROOT)).replace("\\", "/"),
            }
        )

    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "vulkana_audit_index.json").write_text(
        json.dumps(entries, ensure_ascii=False, indent=1), encoding="utf-8"
    )

    header = [
        "ea",
        "name",
        "size",
        "category",
        "exports",
        "callers",
        "callees",
        "external",
        "strings",
    ]
    lines = ["\t".join(header)]
    for e in entries:
        lines.append(
            "\t".join(
                [
                    f"0x{e['ea']:X}",
                    e["name"],
                    str(e["size"]),
                    e["category"],
                    ",".join(e["exports"]),
                    str(len(e["callers"])),
                    str(len(e["callees"])),
                    ",".join(e["external"]),
                    " | ".join(s[:110].replace("\n", "\\n") for s in e["strings"][:4]),
                ]
            )
        )
    (OUT / "vulkana_function_index.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")

    cats = Counter(e["category"] for e in entries)
    print("categories:", dict(cats))
    print("wrote", OUT / "vulkana_audit_index.json")
    print("wrote", OUT / "vulkana_function_index.tsv")
    # quick subsystem preview
    for cat in ("driver", "driver_cleanup", "crt"):
        es = [e for e in entries if e["category"] == cat]
        print(f"{cat}: {len(es)} functions, {sum(e['size'] for e in es)} bytes")
        withstrings = [e for e in es if e["strings"]]
        print(f"  with strings: {len(withstrings)}")


if __name__ == "__main__":
    main()
