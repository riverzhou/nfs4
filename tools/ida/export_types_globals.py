"""Export IDA local types, global symbols, imports and exports.

Outputs (re/decompiled/, gitignored):
  types.h        reconstructed C structs/unions/enums (best effort)
  globals.csv    data symbols: address,name,size,segment
  imports.md     imported functions per module
  exports.md     exported functions
"""
import csv
import os

import ida_auto
import ida_entry
import ida_nalt
import ida_typeinf
import idautils
import idc

ida_auto.auto_wait()
BASE = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..",
                                    "re", "decompiled"))
os.makedirs(BASE, exist_ok=True)

# ---- local types ----
out = []
til = ida_typeinf.get_idati()
limit = ida_typeinf.get_ordinal_limit(til)
for ordinal in range(1, limit):
    name = ida_typeinf.get_numbered_type_name(til, ordinal)
    if not name:
        continue
    tif = ida_typeinf.get_numbered_type(til, ordinal)
    if tif is None:
        continue
    try:
        text = tif.dstr()
    except AttributeError:
        text = str(tif)
    if text:
        out.append("// ordinal %d\n%s;\n" % (ordinal, text))
open(os.path.join(BASE, "types.h"), "w", encoding="utf-8").write("\n".join(out))
print("types:", len(out))

# ---- data symbols ----
rows = []
for ea, name in idautils.Names():
    if idc.is_code(idc.get_full_flags(ea)):
        continue
    size = idc.get_item_size(ea)
    seg = idc.get_segm_name(ea) or ""
    rows.append((ea, name, size, seg))
with open(os.path.join(BASE, "globals.csv"), "w", newline="", encoding="utf-8") as fh:
    w = csv.writer(fh)
    w.writerow(["ea", "name", "size", "segment"])
    for ea, name, size, seg in rows:
        w.writerow([hex(ea), name, size, seg])
print("globals:", len(rows))

# ---- imports / exports ----
imports = []
for i in range(ida_nalt.get_import_module_qty()):
    modname = ida_nalt.get_import_module_name(i) or "?"

    def cb(ea, name, ordinal):
        imports.append((modname, ea, name or "", ordinal))
        return True

    ida_nalt.enum_import_names(i, cb)
with open(os.path.join(BASE, "imports.md"), "w", encoding="utf-8") as fh:
    fh.write("# Imports\n\n")
    last = None
    for mod, ea, name, ordinal in sorted(imports):
        if mod != last:
            fh.write("\n## %s\n\n" % mod)
            last = mod
        fh.write("- `%s` @ 0x%08X%s\n" % (name or "#%d" % ordinal, ea, ""))
exports = []
for i in range(ida_entry.get_entry_qty()):
    ordinal = ida_entry.get_entry_ordinal(i)
    ea = ida_entry.get_entry(ordinal)
    exports.append((ea, ida_entry.get_entry_name(ordinal) or ""))
with open(os.path.join(BASE, "exports.md"), "w", encoding="utf-8") as fh:
    fh.write("# Exports / entry points\n\n")
    for ea, name in exports:
        fh.write("- `%s` @ 0x%08X\n" % (name, ea))
print("imports:", len(imports), "exports:", len(exports))
idc.qexit(0)
