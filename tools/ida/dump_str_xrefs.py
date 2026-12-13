import ida_auto, ida_funcs, ida_hexrays, ida_nalt, idautils, idc, os, json
ida_auto.auto_wait()
target_hexes = os.environ.get('XREFS_EAS','')
targets = [int(x,16) for x in target_hexes.split(',') if x]
out = os.path.join(os.path.dirname(ida_nalt.get_input_file_path()),'..','out','pseudocode','strxrefs')
out = os.path.abspath(out); os.makedirs(out, exist_ok=True)
rep = []
for t in targets:
    for x in idautils.XrefsTo(t, 0):
        f = ida_funcs.get_func(x.frm)
        if not f: continue
        try: text = str(ida_hexrays.decompile(f.start_ea))
        except Exception as e: text = '// fail %s' % e
        fn = os.path.join(out, 'f_%08x.c' % f.start_ea)
        open(fn,'w').write(text)
        rep.append({'target': hex(t), 'func': hex(f.start_ea), 'name': ida_funcs.get_func_name(f.start_ea), 'file': fn})
json.dump(rep, open(os.path.join(out,'index.json'),'w'), indent=1)
print('STRXREFS', len(rep))
idc.qexit(0)
