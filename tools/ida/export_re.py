"""Headless IDA Pro 9.x exporter for NFS4 (Need for Speed: High Stakes).

Run (no GUI, auto analysis):
    idat.exe -A -Lre/ida/out/ida.log -S"tools/ida/export_re.py" re/ida/bin/nfs4.exe

Outputs into re/ida/out/:
    meta.json          image base, entry points, segments, compiler hints
    imports.json       imported modules / symbols
    exports.json       exported symbols (PE EAT)
    functions.json     every recognized function: ea, end, size, name, flags
    callgraph.json     caller -> callee edges (function level)
    strings.json       all strings >= 4 chars with addresses
    names.json         user/auto named locations
    pseudocode/*.c     Hex-Rays output for seed functions (thrash, io, main)
    summary.md         human readable overview

The script is intentionally defensive: a failure in one section must not abort
the whole export, because IDA runs unattended.
"""

import json
import os
import sys
import traceback

import ida_auto
import ida_bytes
import ida_entry
import ida_funcs
import ida_nalt
import ida_segment
import idautils
import idc
import ida_name
import ida_xref

try:
    import ida_hexrays
except Exception:  # noqa: BLE001 - decompiler may be absent
    ida_hexrays = None

OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "re", "ida", "out")
OUT_DIR = os.path.abspath(OUT_DIR)


def jdump(name, data):
    path = os.path.join(OUT_DIR, name)
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(data, fh, ensure_ascii=False)
    print("[export] %s (%d entries)" % (path, len(data) if hasattr(data, "__len__") else 1))


def safe(label, fn, default=None):
    try:
        return fn()
    except Exception:  # noqa: BLE001
        print("[export] FAILED %s" % label)
        traceback.print_exc()
        return default


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    ida_auto.auto_wait()

    # ---------------------------------------------------------------- meta
    def meta():
        segs = []
        for ea in idautils.Segments():
            s = ida_segment.getseg(ea)
            segs.append(
                {
                    "name": ida_segment.get_segm_name(s),
                    "class": ida_segment.get_segm_class(s),
                    "start": s.start_ea,
                    "end": s.end_ea,
                    "perm": int(s.perm),
                    "bitness": int(s.bitness) if hasattr(s, "bitness") else None,
                }
            )
        entries = []
        for i in range(ida_entry.get_entry_qty()):
            ord_ = ida_entry.get_entry_ordinal(i)
            ea = ida_entry.get_entry(ord_)
            entries.append(
                {
                    "ordinal": ord_,
                    "ea": ea,
                    "name": ida_entry.get_entry_name(ord_),
                    "forwarder": ida_entry.get_entry_forwarder(ord_),
                }
            )
        return {
            "input": ida_nalt.get_input_file_path(),
            "idb": idc.get_idb_path(),
            "imagebase": ida_nalt.get_imagebase(),
            "procname": idc.get_inf_attr(idc.INF_PROCNAME),
            "filetype": idc.get_inf_attr(idc.INF_FILETYPE),
            "start_ea": idc.get_inf_attr(idc.INF_MIN_EA),
            "max_ea": idc.get_inf_attr(idc.INF_MAX_EA),
            "entry": idc.get_inf_attr(idc.INF_START_EA),
            "entry_name": idc.get_inf_attr(idc.INF_START_SS),
            "segments": segs,
            "entries": entries,
        }

    m = safe("meta", meta, {})
    jdump("meta.json", m)

    # ------------------------------------------------------------- imports
    def imports():
        mods = []
        for i in range(ida_nalt.get_import_module_qty()):
            mod_name = ida_nalt.get_import_module_name(i) or "<unnamed>"
            syms = []

            def cb(ea, name, ordinal, syms=syms):
                syms.append({"ea": ea, "name": name, "ordinal": ordinal})
                return True

            ida_nalt.enum_import_names(i, cb)
            mods.append({"module": mod_name, "symbols": syms})
        return mods

    jdump("imports.json", safe("imports", imports, []))

    # ------------------------------------------------------------- exports
    def exports():
        out = []
        for idx, ord_, ea, name in idautils.Entries():
            out.append({"index": idx, "ordinal": ord_, "ea": ea, "name": name})
        return out

    jdump("exports.json", safe("exports", exports, []))

    # ----------------------------------------------------------- functions
    funcs = []

    def collect_funcs():
        for ea in idautils.Functions():
            f = ida_funcs.get_func(ea)
            if f is None:
                continue
            funcs.append(
                {
                    "ea": f.start_ea,
                    "end": f.end_ea,
                    "size": f.end_ea - f.start_ea,
                    "name": ida_funcs.get_func_name(f.start_ea) or ("sub_%X" % f.start_ea),
                    "flags": int(f.flags),
                    "does_return": bool(f.does_return()),
                    "is_lib": bool(f.flags & ida_funcs.FUNC_LIB),
                    "is_thunk": bool(f.flags & ida_funcs.FUNC_THUNK),
                }
            )
        return funcs

    safe("functions", collect_funcs, [])
    jdump("functions.json", funcs)

    # ----------------------------------------------------------- callgraph
    func_heads = {f["ea"] for f in funcs}
    edges = []

    def callgraph():
        for f in funcs:
            src = f["ea"]
            seen = set()
            for insn in idautils.FuncItems(src):
                if not idc.is_call_insn(idc.get_full_flags(insn)) if hasattr(idc, "is_call_insn") else False:
                    pass
                for ref in idautils.CodeRefsFrom(insn, 0):
                    nf = ida_funcs.get_func(ref)
                    if nf is None:
                        continue
                    dst = nf.start_ea
                    if dst in seen or dst == src:
                        continue
                    seen.add(dst)
                    edges.append([src, dst])
        return edges

    safe("callgraph", callgraph, [])
    jdump("callgraph.json", edges)

    # ------------------------------------------------------------- strings
    strs = []

    def collect_strings():
        for item in idautils.Strings():
            try:
                text = str(item)
            except Exception:  # noqa: BLE001
                continue
            strs.append(
                {
                    "ea": int(item.ea),
                    "strtype": int(item.strtype),
                    "length": int(item.length),
                    "value": text,
                }
            )
        return strs

    safe("strings", collect_strings, [])
    jdump("strings.json", strs)

    # --------------------------------------------------------------- names
    def names():
        out = []
        for ea, name in idautils.Names():
            out.append({"ea": ea, "name": name})
        return out

    jdump("names.json", safe("names", names, []))

    # --------------------------------------------------------- summary.md
    def summary():
        imps = {}
        for mod in json.load(open(os.path.join(OUT_DIR, "imports.json"), encoding="utf-8")):
            imps[mod["module"]] = len(mod["symbols"])
        lines = [
            "# NFS4 static analysis summary",
            "",
            "- input: `%s`" % m.get("input"),
            "- image base: `0x%X`" % (m.get("imagebase") or 0),
            "- processor: `%s`" % m.get("procname"),
            "- functions: **%d**" % len(funcs),
            "- strings: **%d**" % len(strs),
            "- call edges: **%d**" % len(edges),
            "",
            "## Imports",
            "",
        ]
        for mod, cnt in sorted(imps.items()):
            lines.append("- %s: %d" % (mod, cnt))
        lines += ["", "## Segments", ""]
        for s in m.get("segments", []):
            lines.append("- %s (%s) 0x%X-0x%X" % (s["name"], s["class"], s["start"], s["end"]))
        open(os.path.join(OUT_DIR, "summary.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")

    safe("summary", summary)

    # ---------------------------------------------------------- pseudocode
    # Seed functions: anything whose name/string refs mention the renderer,
    # file system, or main loop. Decompilation is slow, so only a shortlist.
    SEED_PATTERNS = (
        "thrash",
        "THRASH",
        "main",
        "WinMain",
        "viv",
        "VIV",
        "file",
        "File",
        "track",
        "Track",
        "car",
        "Car",
        "render",
        "Render",
    )

    def pseudocode():
        if ida_hexrays is None or not ida_hexrays.init_hexrays_plugin():
            print("[export] Hex-Rays unavailable, skipping pseudocode")
            return
        pdir = os.path.join(OUT_DIR, "pseudocode")
        os.makedirs(pdir, exist_ok=True)
        picked = set()
        for s in strs:
            v = s["value"]
            if any(p in v for p in SEED_PATTERNS) and len(v) < 120:
                for ref in idautils.DataRefsTo(s["ea"]):
                    f = ida_funcs.get_func(ref)
                    if f is not None:
                        picked.add(f.start_ea)
        # Cap the amount of work; these are seeds for manual follow-up.
        picked = sorted(picked)[:80]
        for ea in picked:
            try:
                cfunc = ida_hexrays.decompile(ea)
                if cfunc is None:
                    continue
                name = ida_funcs.get_func_name(ea) or ("sub_%X" % ea)
                path = os.path.join(pdir, "%08X_%s.c" % (ea, name.replace("/", "_")))
                open(path, "w", encoding="utf-8").write(str(cfunc))
            except Exception:  # noqa: BLE001
                continue
        print("[export] decompiled %d seed functions" % len(picked))

    safe("pseudocode", pseudocode)

    print("[export] DONE")
    idc.qexit(0)


main()
