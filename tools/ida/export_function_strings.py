"""Map each function to the string literals it references.

Output: re/ida/out/function_strings.json  (ea -> [strings])
Run: idat.exe -A -S"tools/ida/export_function_strings.py" re/ida/bin/nfs4.exe.i64
"""
import json
import os

import ida_auto
import ida_funcs
import idautils
import idc

ida_auto.auto_wait()
OUT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..",
                                   "re", "ida", "out", "function_strings.json"))
strs = {}
for s in idautils.Strings():
    try:
        strs[int(s.ea)] = str(s)
    except Exception:
        pass
result = {}
for ea in idautils.Functions():
    f = ida_funcs.get_func(ea)
    if f is None:
        continue
    found = []
    for insn in idautils.FuncItems(f.start_ea):
        for ref in idautils.DataRefsFrom(insn):
            v = strs.get(int(ref))
            if v is not None and v not in found:
                found.append(v)
    if found:
        result[int(f.start_ea)] = found
with open(OUT, "w", encoding="utf-8") as fh:
    json.dump(result, fh, ensure_ascii=False)
print("functions with strings:", len(result))
idc.qexit(0)
