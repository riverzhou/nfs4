"""Ad-hoc headless queries against the existing NFS4 IDA database.

Reuses `re/ida/bin/nfs4.exe.i64` so no auto-analysis is repeated (that takes
1-3 minutes). Run:

    idat.exe -A -S"tools/ida/query.py str ThrashDriver" re/ida/bin/nfs4.exe.i64
    idat.exe -A -S"tools/ida/query.py func 0x55A580" re/ida/bin/nfs4.exe.i64
    idat.exe -A -S"tools/ida/query.py callers 0x55A580" re/ida/bin/nfs4.exe.i64
    idat.exe -A -S"tools/ida/query.py dec 0x55A580" re/ida/bin/nfs4.exe.i64
    idat.exe -A -S"tools/ida/query.py xrefs 0x5AA4C0" re/ida/bin/nfs4.exe.i64

Output is printed to stdout (idat redirects it to the console/log). All commands
are read-only: the database is never saved.
"""

import sys

import ida_auto
import ida_bytes
import ida_funcs
import idautils
import idc

try:
    import ida_hexrays
except ImportError:
    ida_hexrays = None


def fmt(ea):
    return "0x%08X" % ea


def find_strings(needle):
    needle_l = needle.lower()
    for s in idautils.Strings():
        try:
            text = str(s)
        except Exception:
            continue
        if needle_l in text.lower():
            print("STR %s %r" % (fmt(s.ea), text))
            for ref in idautils.DataRefsTo(s.ea):
                f = ida_funcs.get_func(ref)
                where = ida_funcs.get_func_name(f.start_ea) if f else "?"
                print("    XREF %s in %s" % (fmt(ref), where))


def show_func(ea, decompile):
    f = ida_funcs.get_func(ea)
    if not f:
        print("no function at %s" % fmt(ea))
        return
    print(
        "FUNC %s %s size=%d"
        % (fmt(f.start_ea), ida_funcs.get_func_name(f.start_ea), f.end_ea - f.start_ea)
    )
    print("CALLERS:")
    for ref in idautils.CodeRefsTo(f.start_ea, 0):
        cf = ida_funcs.get_func(ref)
        print("    %s %s" % (fmt(ref), ida_funcs.get_func_name(cf.start_ea) if cf else "?"))
    print("CALLEES:")
    for item in idautils.FuncItems(f.start_ea):
        for ref in idautils.CodeRefsFrom(item, 0):
            nf = ida_funcs.get_func(ref)
            if nf and nf.start_ea != f.start_ea:
                print("    %s %s" % (fmt(nf.start_ea), ida_funcs.get_func_name(nf.start_ea)))
    if decompile and ida_hexrays and ida_hexrays.init_hexrays_plugin():
        try:
            print("--- decompiled ---")
            print(ida_hexrays.decompile(f.start_ea))
        except Exception as exc:  # noqa: BLE001
            print("decompile failed: %s" % exc)


def show_xrefs(ea):
    print("DATA XREFS to %s:" % fmt(ea))
    for ref in idautils.DataRefsTo(ea):
        f = ida_funcs.get_func(ref)
        print("    %s %s" % (fmt(ref), ida_funcs.get_func_name(f.start_ea) if f else "?"))
    print("CODE XREFS to %s:" % fmt(ea))
    for ref in idautils.CodeRefsTo(ea, 0):
        f = ida_funcs.get_func(ref)
        print("    %s %s" % (fmt(ref), ida_funcs.get_func_name(f.start_ea) if f else "?"))


def main():
    ida_auto.auto_wait()
    argv = idc.ARGV[1:]
    if not argv:
        print("usage: query.py <str|func|callers|dec|xrefs> <arg>")
        idc.qexit(0)
        return
    cmd = argv[0].lower()
    arg = argv[1] if len(argv) > 1 else ""
    if cmd == "str":
        find_strings(arg)
    elif cmd == "func":
        show_func(int(arg, 0), False)
    elif cmd == "dec":
        show_func(int(arg, 0), True)
    elif cmd == "callers":
        ea = int(arg, 0)
        for ref in idautils.CodeRefsTo(ea, 0):
            f = ida_funcs.get_func(ref)
            print("CALLER %s %s" % (fmt(ref), ida_funcs.get_func_name(f.start_ea) if f else "?"))
    elif cmd == "xrefs":
        show_xrefs(int(arg, 0))
    else:
        print("unknown command %s" % cmd)
    idc.qexit(0)


main()
