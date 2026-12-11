"""Search the NFS4 IDB for immediate constants (default 0x7FF, 0x800) and print
the containing functions. Run with:
  idat -A -S"tools/ida/search_imm.py 0x7ff" re/ida/bin/nfs4.exe.i64
"""
import sys
import ida_auto
import ida_funcs
import idautils
import idc

ida_auto.auto_wait()
arg = idc.ARGV[1] if len(idc.ARGV) > 1 else "0x7ff"
target = int(arg, 0)
seen = set()
for seg_ea in idautils.Segments():
    seg = idc.get_segm_attr(seg_ea, idc.SEGATTR_START) if False else seg_ea
    for head in idautils.Heads(seg_ea, idc.get_segm_end(seg_ea)):
        if not idc.is_code(idc.get_full_flags(head)):
            continue
        for i in range(3):
            v = idc.get_operand_value(head, i)
            if v == target:
                f = ida_funcs.get_func(head)
                name = ida_funcs.get_func_name(f.start_ea) if f else "?"
                key = f.start_ea if f else 0
                if key in seen:
                    continue
                seen.add(key)
                print("HIT %s %s @0x%X" % (hex(key), name, head))
idc.qexit(0)
