"""Headless IDA 9.4 extractor for the NFS4 THRASH loader.

Run against the pre-analysed database copied to the research work dir:
    idat.exe -A -Ltools/research/out/nfs4_loader/ida.log \
        -S"tools/research/ida_dump_nfs4_loader.py" tools/research/work/nfs4.exe.i64

Evidence produced under tools/research/out/nfs4_loader/:
    refs.json          every xref to the THRASH loader/driver/config strings
    pseudocode/*.c     Hex-Rays of the functions holding those xrefs
    summary.md         index

The database is not saved; the script only reads it.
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

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "out", "nfs4_loader"))
PSEUDO = os.path.join(ROOT, "pseudocode")

# VA of the strings found in the pre-existing strings.json / raw scan.
TARGET_STRINGS = {
    0x59A770: "ThrashDriver",
    0x59A784: "drivers\\",
    0x59A790: "\\thrash.ini",
    0x59A79C: "THRASH",
    0x5AA788: "THRASH_DRIVERNAME",
    0x59A7D8: "DDRAW.DLL",
    0x5AA4C0: "_THRASH_about@0",
    0x5AA79C: "VRAMFONTTYPE",
    0x5AA7AC: "THRASHFONT",
}
# Add the full THRASH name block.
THRASH_NAMES = [
    "_THRASH_about@0", "_THRASH_clearwindow@0", "_THRASH_clip@16",
    "_THRASH_drawline@8", "_THRASH_drawlinemesh@12", "_THRASH_drawlinestrip@8",
    "_THRASH_drawpoint@4", "_THRASH_drawpointstrip@8", "_THRASH_drawpointmesh@12",
    "_THRASH_drawquad@16", "_THRASH_drawquadmesh@12", "_THRASH_drawtri@12",
    "_THRASH_drawtrifan@8", "_THRASH_drawtrimesh@12", "_THRASH_drawtristrip@8",
    "_THRASH_flushwindow@0", "_THRASH_init@0", "_THRASH_is@0", "_THRASH_lockwindow@0",
    "_THRASH_pageflip@0", "_THRASH_readrect@20", "_THRASH_restore@0",
    "_THRASH_selectdisplay@4", "_THRASH_setstate@8", "_THRASH_settexture@4",
    "_THRASH_setvideomode@12", "_THRASH_sync@4", "_THRASH_talloc@20",
    "_THRASH_treset@0", "_THRASH_tupdate@12", "_THRASH_unlockwindow@4",
    "_THRASH_window@4", "_THRASH_writerect@20",
]

# Import slots (VA of IAT entries), from re/ida/out/imports.json.
IMPORTS = {
    0x58F5D4: "LoadLibraryA",
    0x58F598: "GetProcAddress",
    0x58F594: "GetPrivateProfileStringA",
    0x58F5B4: "GetPrivateProfileIntA",
    0x58F5BC: "GetPrivateProfileSectionA",
    0x58F580: "GetModuleFileNameA",
    0x58F588: "GetModuleHandleA",
    0x58F514: "FreeLibrary",
}


def jdump(name, obj):
    path = os.path.join(ROOT, name)
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(obj, fh, indent=2, ensure_ascii=False)
    print("[dump] %s" % path)


def find_string_ea(text):
    for s in idautils.Strings():
        try:
            if str(s) == text:
                return int(s.ea)
        except Exception:
            pass
    return None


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
    base = ida_nalt.get_imagebase()

    # Map the literals by content, in case file offsets shifted from strings.json.
    name_eas = {}
    for text in THRASH_NAMES:
        ea = find_string_ea(text)
        if ea:
            name_eas[text] = ea

    refs = []
    for text, ea in sorted(name_eas.items()):
        xrefs = []
        for xref in idautils.DataRefsTo(ea):
            fn = ida_funcs.get_func(xref)
            xrefs.append({"ea": int(xref), "func": int(fn.start_ea) if fn else None})
        refs.append({"kind": "thrash_name", "value": text, "ea": ea, "xrefs": xrefs})

    for ea, label in TARGET_STRINGS.items():
        xrefs = []
        for xref in idautils.DataRefsTo(ea):
            fn = ida_funcs.get_func(xref)
            xrefs.append({"ea": int(xref), "func": int(fn.start_ea) if fn else None})
        refs.append({"kind": "config", "value": label, "ea": ea, "xrefs": xrefs})

    for ea, label in IMPORTS.items():
        xrefs = []
        for xref in idautils.DataRefsTo(ea):
            fn = ida_funcs.get_func(xref)
            xrefs.append({"ea": int(xref), "func": int(fn.start_ea) if fn else None})
        refs.append({"kind": "import", "value": label, "ea": ea, "xrefs": xrefs})
    jdump("refs.json", refs)

    # Functions to decompile: holders of any THRASH-name or config xref, plus holders
    # of LoadLibrary/GetProcAddress/private-profile calls.
    wanted = {}
    for r in refs:
        if r["kind"] in ("thrash_name", "config", "import"):
            for x in r["xrefs"]:
                if x["func"]:
                    wanted.setdefault(x["func"], set()).add(r["value"])

    funcs = []
    for ea, why in sorted(wanted.items()):
        func = ida_funcs.get_func(ea)
        if func is None:
            continue
        pseudo = decompile(ea, ida_funcs.get_func_name(ea) or ("sub_%X" % ea))
        funcs.append({"ea": ea, "name": ida_funcs.get_func_name(ea), "size": int(func.end_ea - func.start_ea),
                      "why": sorted(why), "pseudocode": pseudo})
        print("[func] 0x%X %s (%s) -> %s" % (ea, ida_funcs.get_func_name(ea), ",".join(sorted(why)), pseudo))
    jdump("functions.json", funcs)

    lines = ["# NFS4 THRASH loader — IDA evidence", "",
             "- input: `%s`" % ida_nalt.get_input_file_path(),
             "- image base: `0x%X`" % base, "",
             "## THRASH export-name strings referenced by nfs4.exe", ""]
    for r in refs:
        if r["kind"] == "thrash_name":
            lines.append("- `%s` @ 0x%X: %d xref(s)" % (r["value"], r["ea"], len(r["xrefs"])))
    lines += ["", "## Functions", ""]
    for f in funcs:
        lines.append("- 0x%X `%s` (%d bytes, why: %s): %s" % (f["ea"], f["name"], f["size"], ", ".join(f["why"]), f["pseudocode"]))
    with open(os.path.join(ROOT, "summary.md"), "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")

    print("[dump] DONE")
    idc.qexit(0)


main()
