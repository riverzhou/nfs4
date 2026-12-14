"""Find xrefs to a string and decompile the referencing functions.

Usage: idat.exe -A -S"tools/ida/find_string.py mpfs" re/ida/bin/nfs4.exe.i64
"""
import os
import ida_auto
import ida_bytes
import ida_funcs
import ida_hexrays
import ida_lines
import idautils
import idc

BASE = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
args = idc.ARGV[1:] if hasattr(idc, "ARGV") else []
needle = (args[0] if args else "mpfs").encode()
OUT = os.path.join(BASE, "re", "ida", "out", f"strings_{needle.decode()}.txt")

ida_auto.auto_wait()
lines = []
targets = []
for seg in idautils.Segments():
    s = idc.get_segm_start(seg)
    e = idc.get_segm_end(seg)
    ea = s
    while ea < e:
        found = ida_bytes.find_bytes(needle, ea, e) if hasattr(ida_bytes, "find_bytes") else idc.BADADDR
        if found == idc.BADADDR:
            break
        lines.append(f"string at 0x{found:08X}")
        for xref in idautils.XrefsTo(found, 0):
            fn = ida_funcs.get_func(xref.frm if hasattr(xref, "frm") else xref)
            if fn:
                lines.append(f"  xref from {idc.get_func_name(fn.start_ea)} @ 0x{fn.start_ea:08X}")
                if fn.start_ea not in targets:
                    targets.append(fn.start_ea)
        ea = found + 1

if ida_hexrays.init_hexrays_plugin():
    for start in targets:
        try:
            cf = ida_hexrays.decompile(start)
            if not cf:
                continue
            lines.append(f"\n----- {idc.get_func_name(start)} @ 0x{start:08X} -----")
            for sl in cf.get_pseudocode():
                lines.append(ida_lines.tag_remove(sl.line))
        except Exception as exc:
            lines.append(f"  failed 0x{start:08X}: {exc}")
os.makedirs(os.path.dirname(OUT), exist_ok=True)
open(OUT, "w", encoding="utf-8").write("\n".join(lines))
print(f"wrote {OUT}")
idc.qexit(0)
