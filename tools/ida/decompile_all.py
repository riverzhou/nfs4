"""Decompile every function in the NFS4 IDB to C-like reference source.

Run:
  idat.exe -A -Lre/decompiled/ida.log -S"tools/ida/decompile_all.py" \
      re/ida/bin/nfs4.exe.i64

Output:
  re/decompiled/all/<ea>_<name>.c
  re/decompiled/manifest.json   (ea, name, size, file, ok)
  re/decompiled/ida.log

This is *reference* pseudocode (Hex-Rays), not a compilable project: types and
globals are partial. It is the authoritative reading source for the Rust port.
"""
import json
import os
import traceback

import ida_auto
import ida_funcs
import ida_hexrays
import idautils
import idc

BASE = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "re", "decompiled"))
OUT = os.path.join(BASE, "all")
os.makedirs(OUT, exist_ok=True)
ida_auto.auto_wait()
if not ida_hexrays.init_hexrays_plugin():
    print("Hex-Rays unavailable")
    idc.qexit(1)

manifest = []
ok = 0
fail = 0
funcs = list(idautils.Functions())
print("decompiling %d functions" % len(funcs))
for n, ea in enumerate(funcs):
    name = ida_funcs.get_func_name(ea) or ("sub_%X" % ea)
    safe = "".join(c if c.isalnum() or c in "._-" else "_" for c in name)
    path = os.path.join(OUT, "%08X_%s.c" % (ea, safe))
    if os.path.exists(path):
        manifest.append({"ea": ea, "name": name, "ok": True, "file": path, "cached": True})
        ok += 1
        continue
    try:
        cfunc = ida_hexrays.decompile(ea)
        if cfunc is None:
            raise RuntimeError("decompile returned None")
        text = str(cfunc)
        with open(path, "w", encoding="utf-8") as fh:
            fh.write("// NFS4 %s @ 0x%08X\n" % (name, ea))
            fh.write(text)
        manifest.append({"ea": ea, "name": name, "ok": True, "file": path})
        ok += 1
    except Exception as exc:  # noqa: BLE001
        fail += 1
        manifest.append({"ea": ea, "name": name, "ok": False, "error": str(exc)})
    if n % 250 == 0:
        with open(os.path.join(BASE, "manifest.json"), "w", encoding="utf-8") as fh:
            json.dump(manifest, fh)
        print("progress %d/%d (ok %d, fail %d)" % (n, len(funcs), ok, fail))

with open(os.path.join(BASE, "manifest.json"), "w", encoding="utf-8") as fh:
    json.dump(manifest, fh)
print("DONE ok=%d fail=%d" % (ok, fail))
idc.qexit(0)
