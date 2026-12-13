import ida_auto, ida_funcs, ida_hexrays, ida_nalt, ida_bytes, idautils, idc, ida_kernwin
import json, os

ida_auto.auto_wait()
out_dir = os.path.join(os.path.dirname(ida_nalt.get_input_file_path()), '..', 'out', 'pseudocode')
out_dir = os.path.abspath(out_dir)
os.makedirs(out_dir, exist_ok=True)
os.makedirs(os.path.join(out_dir, 'replay'), exist_ok=True)

wanted = ['replay.rp4', 'ghost.gst', 'replay.vcr', 'viewreplay', 'savereplay', 'SAVE_REPLAY', 'replay.%s']
found = {}
for s in idautils.Strings():
    val = str(s)
    if any(w in val for w in wanted):
        found[s.ea] = val

report = []
for ea, val in found.items():
    for xref in idautils.XrefsTo(ea, 0):
        f = ida_funcs.get_func(xref.frm)
        if not f:
            continue
        if f.start_ea in [r['ea'] for r in report]:
            continue
        try:
            cf = ida_hexrays.decompile(f.start_ea)
            text = str(cf)
        except Exception as e:
            text = '// decompile failed: %s\n' % e
        fn = os.path.join(out_dir, 'replay', 'f_%08x.c' % f.start_ea)
        with open(fn, 'w') as fh:
            fh.write('// string %r @ %08x\n' % (val, ea))
            fh.write(text)
        report.append({'ea': f.start_ea, 'name': ida_funcs.get_func_name(f.start_ea), 'string': val, 'file': fn})

with open(os.path.join(out_dir, 'replay', 'index.json'), 'w') as fh:
    json.dump(report, fh, indent=1)
print('REPLAY_FUNCS', len(report))
idc.qexit(0)
