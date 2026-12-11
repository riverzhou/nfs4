"""Analyze + fully decompile a game driver DLL (vulkana.dll, eacsnd.dll, ...).

Usage:
  idat.exe -A -Lre/decompiled/<name>/ida.log \
      -S"tools/ida/decompile_driver.py <name>" <dll>

Outputs under re/decompiled/<name>/:
  all/<EA>_<name>.c|c.asm, manifest.json, functions.json, strings.json,
  callgraph.json, types.h, globals.csv, imports.md, exports.md
"""
import json
import os
import sys

import ida_auto
import ida_entry
import ida_funcs
import ida_hexrays
import ida_lines
import ida_loader
import ida_nalt
import ida_typeinf
import idautils
import idc

ida_auto.auto_wait()
name = idc.ARGV[1] if len(idc.ARGV) > 1 else "driver"
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
BASE = os.path.join(ROOT, "re", "decompiled", name)
OUT = os.path.join(BASE, "all")
os.makedirs(OUT, exist_ok=True)
ida_hexrays.init_hexrays_plugin()

funcs = []
manifest = []
callgraph = []
for ea in idautils.Functions():
    f = ida_funcs.get_func(ea)
    if f is None:
        continue
    fname = ida_funcs.get_func_name(ea) or ("sub_%X" % ea)
    funcs.append({"ea": int(f.start_ea), "name": fname, "size": int(f.end_ea - f.start_ea)})
    for insn in idautils.FuncItems(f.start_ea):
        for x in idautils.CodeRefsFrom(insn, 0):
            if ida_funcs.get_func(x) is not None:
                callgraph.append([int(f.start_ea), int(x)])

strings = []
try:
    for s in idautils.Strings():
        strings.append({"ea": int(s.ea), "value": str(s)})
except Exception:
    pass

for f in funcs:
    ea = f["ea"]
    safe = "".join(c if c.isalnum() or c in "._-" else "_" for c in f["name"])
    path = os.path.join(OUT, "%08X_%s.c" % (ea, safe))
    entry = {"ea": ea, "name": f["name"], "file": path, "ok": False}
    try:
        cf = ida_hexrays.decompile(ea)
        if cf is None:
            raise RuntimeError("no cfunc")
        open(path, "w", encoding="utf-8").write("// %s @ 0x%08X\n%s" % (f["name"], ea, cf))
        entry["ok"] = True
        entry["kind"] = "c"
    except Exception as exc:  # noqa: BLE001
        asm = os.path.join(OUT, "%08X_%s.asm" % (ea, safe))
        try:
            lines = ["; %s @ 0x%08X (asm fallback)\n" % (f["name"], ea)]
            for insn in idautils.FuncItems(ea):
                lines.append("0x%08X  %s\n" % (insn, ida_lines.generate_disasm_line(insn, 0)))
            open(asm, "w", encoding="utf-8").write("".join(lines))
            entry.update({"ok": True, "kind": "asm", "file": asm, "error": str(exc)})
        except Exception:
            entry["error"] = str(exc)
    manifest.append(entry)

json.dump(funcs, open(os.path.join(BASE, "functions.json"), "w", encoding="utf-8"))
json.dump(strings, open(os.path.join(BASE, "strings.json"), "w", encoding="utf-8"))
json.dump(callgraph, open(os.path.join(BASE, "callgraph.json"), "w", encoding="utf-8"))
json.dump(manifest, open(os.path.join(BASE, "manifest.json"), "w", encoding="utf-8"))

# types / globals / imports / exports
types = []
til = ida_typeinf.get_idati()
try:
    limit = ida_typeinf.get_ordinal_limit(til)
except Exception:
    limit = 0
for ordinal in range(1, limit):
    tname = ida_typeinf.get_numbered_type_name(til, ordinal)
    if not tname:
        continue
    tif = ida_typeinf.get_numbered_type(til, ordinal)
    if tif is None:
        continue
    try:
        text = tif.dstr()
    except AttributeError:
        text = str(tif)
    if text:
        types.append("// ordinal %d\n%s;\n" % (ordinal, text))
open(os.path.join(BASE, "types.h"), "w", encoding="utf-8").write("\n".join(types))

rows = []
for ea, sname in idautils.Names():
    if idc.is_code(idc.get_full_flags(ea)):
        continue
    rows.append("%s,%s,%d,%s" % (hex(ea), sname, idc.get_item_size(ea), idc.get_segm_name(ea) or ""))
open(os.path.join(BASE, "globals.csv"), "w", encoding="utf-8").write("ea,name,size,segment\n" + "\n".join(rows))

imp = []
for i in range(ida_nalt.get_import_module_qty()):
    mod = ida_nalt.get_import_module_name(i) or "?"
    def cb(ea, iname, ordinal, mod=mod):
        imp.append((mod, ea, iname or ("#%d" % ordinal)))
        return True
    ida_nalt.enum_import_names(i, cb)
open(os.path.join(BASE, "imports.md"), "w", encoding="utf-8").write(
    "# Imports\n\n" + "\n".join("- `%s` `%s` @ 0x%08X" % (m, n, e) for m, e, n in imp))

exp = []
for i in range(ida_entry.get_entry_qty()):
    ordinal = ida_entry.get_entry_ordinal(i)
    exp.append((ida_entry.get_entry_name(ordinal) or "", ida_entry.get_entry(ordinal)))
open(os.path.join(BASE, "exports.md"), "w", encoding="utf-8").write(
    "# Exports\n\n" + "\n".join("- `%s` @ 0x%08X" % (n, e) for n, e in exp))

print("driver %s: %d functions, %d strings, %d exports" % (name, len(funcs), len(strings), len(exp)))
idc.qexit(0)
