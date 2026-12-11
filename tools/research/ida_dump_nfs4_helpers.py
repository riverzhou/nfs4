"""Decompile a fixed list of NFS4 loader helpers (run after the main loader dump)."""
import os
import ida_auto
import ida_funcs
import ida_hexrays
import idc

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "out", "nfs4_loader", "pseudocode"))
EAS = [
    0x566914, 0x566A14, 0x566A8C, 0x566AAC, 0x5668E0, 0x5668FC, 0x5669F0,
    0x55A9A0, 0x55A580, 0x55A960, 0x55B1E0, 0x55B820, 0x504E40, 0x504BDC,
    0x4C70A0, 0x566998, 0x5669F0,
]
ida_auto.auto_wait()
ida_hexrays.init_hexrays_plugin()
for ea in EAS:
    f = ida_funcs.get_func(ea)
    if f is None:
        print("no func at %X" % ea)
        continue
    try:
        cf = ida_hexrays.decompile(ea)
    except Exception as exc:
        print("decompile %X failed: %s" % (ea, exc))
        continue
    name = ida_funcs.get_func_name(ea) or ("sub_%X" % ea)
    path = os.path.join(ROOT, "%08X_%s.c" % (ea, name))
    with open(path, "w", encoding="utf-8") as fh:
        fh.write("/* %s @ 0x%X */\n" % (name, ea))
        fh.write(str(cf))
    print("dumped %s" % path)
idc.qexit(0)
