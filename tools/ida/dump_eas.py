import ida_auto, ida_funcs, ida_hexrays, ida_nalt, idc, os, json, sys
ida_auto.auto_wait()
EAS = [int(x,16) for x in sys.argv[1:]] if len(sys.argv)>1 else []
out = os.path.join(os.path.dirname(ida_nalt.get_input_file_path()),'..','out','pseudocode','eas')
out = os.path.abspath(out); os.makedirs(out, exist_ok=True)
report=[]
for ea in EAS:
    f = ida_funcs.get_func(ea)
    if not f:
        report.append({'ea':ea,'error':'no func'}); continue
    try:
        text=str(ida_hexrays.decompile(f.start_ea))
    except Exception as e:
        text='// fail %s'%e
    fn=os.path.join(out,'f_%08x.c'%f.start_ea)
    open(fn,'w').write(text)
    report.append({'ea':f.start_ea,'name':ida_funcs.get_func_name(f.start_ea),'file':fn,'size':len(text)})
json.dump(report, open(os.path.join(out,'index.json'),'w'), indent=1)
print('EAS_DONE', [r.get('size') for r in report])
idc.qexit(0)
