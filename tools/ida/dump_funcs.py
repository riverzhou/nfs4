import ida_auto, ida_funcs, ida_hexrays, ida_nalt, idc, os, json
ida_auto.auto_wait()
out = os.path.abspath(os.path.join(os.path.dirname(ida_nalt.get_input_file_path()), '..', 'out', 'pseudocode', 'fce'))
os.makedirs(out, exist_ok=True)
addrs = [int(x, 16) for x in os.environ.get('DUMP_EAS', '').split(',') if x]
rep = []
for ea in addrs:
    f = ida_funcs.get_func(ea)
    if not f:
        rep.append({'ea': hex(ea), 'err': 'no function'})
        continue
    try:
        text = str(ida_hexrays.decompile(f.start_ea))
    except Exception as e:
        text = '// fail %s' % e
    fn = os.path.join(out, 'f_%08x.c' % f.start_ea)
    open(fn, 'w').write(text)
    rep.append({'ea': hex(f.start_ea), 'name': ida_funcs.get_func_name(f.start_ea), 'file': fn, 'lines': text.count('\n')})
json.dump(rep, open(os.path.join(out, 'index.json'), 'w'), indent=1)
print('dumped', len(rep))
idc.qexit(0)
