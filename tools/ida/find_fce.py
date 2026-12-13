import ida_auto, ida_bytes, ida_funcs, ida_hexrays, ida_nalt, idc, os, json
ida_auto.auto_wait()
out = os.path.abspath(os.path.join(os.path.dirname(ida_nalt.get_input_file_path()), '..', 'out'))
os.makedirs(os.path.join(out, 'pseudocode', 'fce'), exist_ok=True)
rep = []
targets = []
for pat in ('14 10 10 00', '14 10 10 00'):
    ea = 0x400000
    while True:
        ea = ida_bytes.find_bytes(pat, ea, 0x700000) if hasattr(ida_bytes, 'find_bytes') else idc.BADADDR
        if ea == idc.BADADDR or ea == idc.BADADDR:
            break
        targets.append(ea)
        ea += 1
        if len(targets) > 40:
            break
rep.append({'hits': [hex(t) for t in targets]})
for h in targets:
    f = ida_funcs.get_func(h)
    if not f:
        continue
    try:
        text = str(ida_hexrays.decompile(f.start_ea))
    except Exception as e:
        text = '// fail %s' % e
    fn = os.path.join(out, 'pseudocode', 'fce', 'f_%08x.c' % f.start_ea)
    with open(fn, 'w') as fh:
        fh.write(text)
    rep.append({'hit': hex(h), 'func': hex(f.start_ea), 'name': ida_funcs.get_func_name(f.start_ea), 'file': fn})
json.dump(rep, open(os.path.join(out, 'fce_hits.json'), 'w'), indent=1)
print('FCE search done', len(rep))
idc.qexit(0)
