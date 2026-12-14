"""Decompile every function in a virtual-address range.

Run:
  idat.exe -A -Lre/ida/out/render.log -S"tools/ida/decompile_range.py 510000 560000 render" \
      re/ida/bin/nfs4.exe.i64

The default export only covered the seeds we asked for earlier, which left the
renderer (0x51xxxx-0x55xxxx) out - that is where the camera and the world/view
matrices live, so it is decompiled here as its own set.

Arguments after the script name: <start-hex> <end-hex> <folder-name>.
Output: re/decompiled/<folder-name>/<ea>_<name>.c
"""
import os
import sys

import ida_auto
import ida_funcs
import ida_hexrays
import ida_lines
import idautils
import idc

BASE = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))

args = idc.ARGV[1:] if hasattr(idc, "ARGV") else []
lo = int(args[0], 16) if len(args) > 0 else 0x510000
hi = int(args[1], 16) if len(args) > 1 else 0x560000
folder = args[2] if len(args) > 2 else "render"
OUT = os.path.join(BASE, "re", "decompiled", folder)
os.makedirs(OUT, exist_ok=True)

ida_auto.auto_wait()
if not ida_hexrays.init_hexrays_plugin():
    print("Hex-Rays unavailable")
    idc.qexit(1)

count = 0
for ea in idautils.Functions(lo, hi):
    try:
        cf = ida_hexrays.decompile(ea)
        if not cf:
            continue
        name = idc.get_func_name(ea) or f"sub_{ea:X}"
        path = os.path.join(OUT, f"{ea:08X}_{name}.c")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(f"// NFS4 {name} @ 0x{ea:08X}\n")
            for line in cf.get_pseudocode():
                fh.write(ida_lines.tag_remove(line.line) + "\n")
        count += 1
    except Exception:
        continue
print(f"decompiled {count} functions into {OUT}")
idc.qexit(0)
