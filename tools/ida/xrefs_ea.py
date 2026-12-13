import ida_auto, ida_funcs, ida_hexrays, ida_nalt, idautils, idc, os, json, sys
ida_auto.auto_wait()
targets=[int(x,16) for x in sys.argv[1:]] if len(sys.argv)>1 else []
out=os.path.join(os.path.dirname(ida_nalt.get_input_file_path()),'..','out','pseudocode','xrefs_ea')
out=os.path.abspath(out); os.makedirs(out,exist_ok=True)
rep=[]
seen=set()
for t in targets:
    for x in idautils.XrefsTo(t,0):
        f=ida_funcs.get_func(x.frm)
        if not f: continue
        key=(t,f.start_ea)
        if key in seen: continue
        seen.add(key)
        try: text=str(ida_hexrays.decompile(f.start_ea))
        except Exception as e: text='//fail %s'%e
        fn=os.path.join(out,'f_%08x_%08x.c'%(t,f.start_ea))
        open(fn,'w').write(text)
        rep.append({'target':hex(t),'from':hex(x.frm),'type':x.type,'func':hex(f.start_ea),'name':ida_funcs.get_func_name(f.start_ea),'file':fn})
json.dump(rep,open(os.path.join(out,'index.json'),'w'),indent=1)
print('EA_XREFS',len(rep))
idc.qexit(0)
