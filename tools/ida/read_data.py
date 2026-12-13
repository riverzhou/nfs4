import ida_auto, ida_bytes, ida_nalt, idc, struct, os, json
ida_auto.auto_wait()
out={}
for name,ea,n in (("v6",0x5B9BE0,20),("v5",0x5B9BF4,20),("v7",0x5B9C14,28),("v8",0x5B9C28,24),("v10",0x5B9C46,40)):
    raw=ida_bytes.get_bytes(ea,n) or b""
    ints=list(struct.unpack('<%di'%(len(raw)//4), raw[:len(raw)//4*4]))
    out[name]={'ea':hex(ea),'ints':ints}
p=os.path.join(os.path.dirname(ida_nalt.get_input_file_path()),'..','out','quality_tables.json')
open(os.path.abspath(p),'w').write(json.dumps(out,indent=1))
print('TABLES',json.dumps(out))
idc.qexit(0)
