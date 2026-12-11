"""Fallback for functions Hex-Rays cannot decompile: export a disassembly listing.

Reads re/decompiled/manifest.json (!ok entries), writes <EA>_<name>.asm and marks
the manifest entry as kind=asm.
"""
import json
import os

import ida_auto
import ida_bytes
import ida_funcs
import ida_lines
import idautils
import idc

ida_auto.auto_wait()
BASE = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..",
                                    "re", "decompiled"))
MAN = os.path.join(BASE, "manifest.json")
OUT = os.path.join(BASE, "all")
man = json.load(open(MAN, encoding="utf-8"))
fixed = 0
for item in man:
    if item.get("ok"):
        continue
    ea = item["ea"]
    f = ida_funcs.get_func(ea)
    if f is None:
        continue
    name = ida_funcs.get_func_name(ea) or item["name"]
    safe = "".join(c if c.isalnum() or c in "._-" else "_" for c in name)
    path = os.path.join(OUT, "%08X_%s.asm" % (ea, safe))
    lines = ["; NFS4 %s @ 0x%08X (disassembly fallback)\n" % (name, ea)]
    for insn in idautils.FuncItems(ea):
        lines.append("0x%08X  %s\n" % (insn, ida_lines.generate_disasm_line(insn, 0)))
    open(path, "w", encoding="utf-8").write("".join(lines))
    item["ok"] = True
    item["kind"] = "asm"
    item["file"] = path
    fixed += 1
json.dump(man, open(MAN, "w", encoding="utf-8"), ensure_ascii=False)
print("asm fallback:", fixed)
idc.qexit(0)
