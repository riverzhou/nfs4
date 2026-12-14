"""Decompile the callers of the projection constructor and print their pseudocode.

Run:
  idat.exe -A -Lre/ida/out/cam2.log -S"tools/ida/find_camera_callers.py" \
      re/ida/bin/nfs4.exe.i64

sub_453F10 computes 1/tan(fov/2) into flt_5B0950 and takes no camera position, so
the camera struct must be read by whoever calls it. This dumps those callers (and
their callers) so the position/yaw fields can be identified.
"""
import os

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
    "camera_callers.txt",
)

ROOT = 0x453F10
ida_auto.auto_wait()

lines = []
todo = []
for xref in idautils.XrefsTo(ROOT, 0):
    fn = ida_funcs.get_func(xref.frm if hasattr(xref,"frm") else xref)
    if fn:
        todo.append(fn.start_ea)
        lines.append(f"caller of 0x{ROOT:08X}: {idc.get_func_name(fn.start_ea)} @ 0x{fn.start_ea:08X}")

# second level
level2 = []
for start in list(todo):
    for xref in idautils.CodeRefsTo(start, 0):
        fn = ida_funcs.get_func(xref.frm if hasattr(xref,"frm") else xref)
        if fn and fn.start_ea not in todo and fn.start_ea not in level2:
            level2.append(fn.start_ea)
            lines.append(f"  caller of {idc.get_func_name(start)}: {idc.get_func_name(fn.start_ea)} @ 0x{fn.start_ea:08X}")

targets = todo + level2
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
        except Exception as exc:  # noqa: BLE001
            lines.append(f"  failed 0x{start:08X}: {exc}")
else:
    lines.append("Hex-Rays unavailable")

os.makedirs(os.path.dirname(OUT), exist_ok=True)
with open(OUT, "w", encoding="utf-8") as fh:
    fh.write("\n".join(lines))
print(f"wrote {OUT} ({len(lines)} lines)")
idc.qexit(0)
