"""Locate the camera by following xrefs around the view/projection globals.

Run:
  idat.exe -A -Lre/ida/out/camera.log -S"tools/ida/find_camera.py" \
      re/ida/bin/nfs4.exe.i64

Output: re/ida/out/camera.txt

The retail engine keeps its camera and projection terms as loose globals around
0x007C8Axx. sub_4C9050 writes a chain of them from two angle inputs
(flt_7C8AA4 / flt_7C8AA8) through sin/cos, so whatever calls it, or whatever
writes the neighbouring position fields, is the camera update.
"""
import os
import traceback

import ida_auto
import ida_funcs
import ida_hexrays
import ida_lines
import idautils
import idc

OUT = os.path.join(
    os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")),
    "re",
    "ida",
    "out",
    "camera.txt",
)

TARGETS = [0x7C8A7C, 0x7C8A80, 0x7C8AA4, 0x7C8AA8, 0x7C8A78, 0x7C8A90]

ida_auto.auto_wait()

lines = []
for ea in TARGETS:
    lines.append(f"=== xrefs to 0x{ea:08X}")
    for xref in idautils.XrefsTo(ea, 0):
        fn = ida_funcs.get_func(xref.frm)
        name = idc.get_func_name(fn.start_ea) if fn else "<no func>"
        lines.append(f"  from 0x{xref.frm:08X} in {name} (0x{fn.start_ea:08X})" if fn else f"  from 0x{xref.frm:08X}")

# Decompile the containing functions and their callers.
seen = set()
targets = []
for ea in TARGETS:
    for xref in idautils.XrefsTo(ea, 0):
        fn = ida_funcs.get_func(xref.frm)
        if fn and fn.start_ea not in seen:
            seen.add(fn.start_ea)
            targets.append(fn.start_ea)
for start in list(targets):
    for caller in idautils.CodeRefsTo(start, 0):
        cf = ida_funcs.get_func(caller)
        if cf and cf.start_ea not in seen:
            seen.add(cf.start_ea)
            targets.append(cf.start_ea)

lines.append(f"\n=== decompiling {len(targets)} functions")
if ida_hexrays.init_hexrays_plugin():
    for start in targets:
        try:
            cfunc = ida_hexrays.decompile(start)
            if not cfunc:
                continue
            lines.append(f"\n----- {idc.get_func_name(start)} @ 0x{start:08X} -----")
            for sl in cfunc.get_pseudocode():
                lines.append(ida_lines.tag_remove(sl.line))
        except Exception as exc:  # noqa: BLE001 - keep going
            lines.append(f"  decompile failed for 0x{start:08X}: {exc}")
else:
    lines.append("Hex-Rays unavailable")

os.makedirs(os.path.dirname(OUT), exist_ok=True)
with open(OUT, "w", encoding="utf-8") as fh:
    fh.write("\n".join(lines))
print(f"wrote {OUT} ({len(lines)} lines)")
idc.qexit(0)
