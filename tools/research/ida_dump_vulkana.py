"""Headless IDA 9.4 dumper for the Vulkan THRASH driver (vulkana.dll).

Run:
    idat.exe -A -Ltools/research/out/vulkana_ida/ida.log \
        -S"tools/research/ida_dump_vulkana.py" tools/research/work/vulkana.dll

Writes, under tools/research/out/vulkana_ida/:
    exports.json       export table (ordinal, rva, size, callees, strings)
    pseudocode/*.c     Hex-Rays output for every export and selected callees
    strings.json       strings >= 4 chars that are referenced from code
    summary.md         human index

This is evidence collection, not a product: it never modifies the input DLL.
"""

import json
import os
import traceback

import ida_auto
import ida_bytes
import ida_funcs
import ida_hexrays
import ida_nalt
import idautils
import idc

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "out", "vulkana_ida"))
PSEUDO = os.path.join(ROOT, "pseudocode")

# Names that indicate configuration/behaviour worth decompiling even when the
# function is not itself an export.
KEY_STRINGS = (
    "vulkan.ini", "thrash.ini", "thrash_vulkan.log", "THRASH_", "vulkan",
    "Anisotropic", "AntiAliasing", "WindowMode", "Widescreen", "FrontEndStretch",
    "shader.vert.spv", "shader.frag.spv", "LogLevel", "MovieFixes", "UncappedFPS",
    "FPSLimit", "Monitor", "WindowedWidth", "WindowedHeight", "FixedCarLOD",
    "FixedTrackLOD", "Display", "Misc",
)


def jdump(name, obj):
    path = os.path.join(ROOT, name)
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(obj, fh, indent=2, ensure_ascii=False)
    print("[dump] %s" % path)


def dump_strings():
    strings = []
    for item in idautils.Strings():
        try:
            value = str(item)
        except Exception:
            continue
        refs = []
        for xref in idautils.DataRefsTo(item.ea):
            fn = ida_funcs.get_func(xref)
            refs.append({"ea": int(xref), "func": int(fn.start_ea) if fn else None})
        strings.append({
            "ea": int(item.ea),
            "length": int(item.length),
            "value": value,
            "refs": refs,
        })
    jdump("strings.json", strings)
    return strings


def fmt_insn(ea):
    return idc.generate_disasm_line(ea, 0)


def collect_strings_in_func(func):
    out = []
    for ea in idautils.FuncItems(func.start_ea):
        for xref in idautils.DataRefsFrom(ea):
            if ida_bytes.is_strlit(idc.get_full_flags(xref)):
                try:
                    out.append({"ea": int(xref), "value": idc.get_strlit_contents(xref, -1, 0).decode("latin-1", "replace")})
                except Exception:
                    pass
    seen, uniq = set(), []
    for x in out:
        if x["ea"] not in seen:
            seen.add(x["ea"])
            uniq.append(x)
    return uniq


def collect_callees(func):
    out = []
    for ea in idautils.FuncItems(func.start_ea):
        for ref in idautils.CodeRefsFrom(ea, 0):
            callee = ida_funcs.get_func(ref)
            if callee is not None and callee.start_ea != func.start_ea:
                out.append(int(callee.start_ea))
    return sorted(set(out))


def decompile(ea, tag):
    if not ida_hexrays.init_hexrays_plugin():
        return None
    try:
        cf = ida_hexrays.decompile(ea)
    except Exception:
        traceback.print_exc()
        return None
    if cf is None:
        return None
    path = os.path.join(PSEUDO, "%08X_%s.c" % (ea, tag))
    with open(path, "w", encoding="utf-8") as fh:
        fh.write("/* %s @ 0x%X */\n" % (tag, ea))
        fh.write(str(cf))
    return os.path.relpath(path, ROOT).replace("\\", "/")


def main():
    os.makedirs(PSEUDO, exist_ok=True)
    ida_auto.auto_wait()

    strings = dump_strings()
    by_ea = {s["ea"]: s for s in strings}

    exports = []
    for index, ordinal, ea, name in idautils.Entries():
        func = ida_funcs.get_func(ea)
        if func is None:
            continue
        # Rename to a readable IDA symbol while the database is open (not saved).
        pretty = name.lstrip("_").split("@")[0]
        try:
            idc.set_name(ea, pretty, idc.SN_NOWARN | idc.SN_FORCE)
        except Exception:
            pass
        tag = name.replace("@", "_").replace("_THRASH_", "T_").replace("_", "")
        pseudo = decompile(ea, tag)
        exports.append({
            "index": index,
            "ordinal": ordinal,
            "name": name,
            "ea": int(ea),
            "rva": int(ea) - ida_nalt.get_imagebase(),
            "size": int(func.end_ea - func.start_ea),
            "ret_bytes": None,
            "callees": collect_callees(func),
            "strings": collect_strings_in_func(func),
            "pseudocode": pseudo,
        })
        print("[export] %s @ 0x%X size=%d -> %s" % (name, ea, func.end_ea - func.start_ea, pseudo))

    # RetN byte count from the last instruction of each export (stdcall cleanup is
    # the strongest local proof of the argument byte count).
    for e in exports:
        f = ida_funcs.get_func(e["ea"])
        if f is None:
            continue
        last = idc.prev_head(f.end_ea)
        while last != idc.BADADDR and last >= f.start_ea:
            text = fmt_insn(last) or ""
            if text.startswith("retn") or text.startswith("ret "):
                parts = text.split()
                if len(parts) > 1:
                    try:
                        e["ret_bytes"] = int(parts[1], 0)
                    except ValueError:
                        pass
                break
            last = idc.prev_head(last)

    jdump("exports.json", exports)

    # Key internal functions: any function that references a KEY_STRING.
    wanted = set()
    for s in strings:
        if any(k.lower() in s["value"].lower() for k in KEY_STRINGS) and s["refs"]:
            for ref in s["refs"]:
                if ref["func"]:
                    wanted.add(ref["func"])
    # Also decompile direct callees of exports that look non-trivial.
    for e in exports:
        if e["size"] < 0x80:
            continue
        for callee in e["callees"]:
            wanted.add(callee)
    # Keep the number of decompilations bounded.
    wanted = sorted(wanted)[:400]
    key = []
    for ea in wanted:
        func = ida_funcs.get_func(ea)
        if func is None:
            continue
        pseudo = decompile(ea, ida_funcs.get_func_name(ea) or ("sub_%X" % ea))
        key.append({"ea": int(ea), "name": ida_funcs.get_func_name(ea), "size": int(func.end_ea - func.start_ea),
                    "strings": collect_strings_in_func(func), "pseudocode": pseudo})
        print("[key] 0x%X %s -> %s" % (ea, ida_funcs.get_func_name(ea), pseudo))
    jdump("key_functions.json", key)

    lines = ["# vulkana.dll IDA dump", "",
             "- input: `%s`" % ida_nalt.get_input_file_path(),
             "- image base: `0x%X`" % ida_nalt.get_imagebase(),
             "- exports: **%d**" % len(exports),
             "- key functions decompiled: **%d**" % len(key), "",
             "## Exports", "", "| ord | name | RVA | size | ret bytes |", "|---:|---|---:|---:|---:|"]
    for e in sorted(exports, key=lambda x: x["ordinal"]):
        lines.append("| %d | `%s` | 0x%X | %d | %s |" % (e["ordinal"], e["name"], e["rva"], e["size"], e["ret_bytes"]))
    lines += ["", "## Decompiled key functions", ""]
    for k in key:
        if k["pseudocode"]:
            lines.append("- `%s` (0x%X): %s" % (k["name"], k["ea"], k["pseudocode"]))
    with open(os.path.join(ROOT, "summary.md"), "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")

    print("[dump] DONE")
    idc.qexit(0)


main()
