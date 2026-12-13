import ida_auto, ida_bytes, ida_nalt, idc, struct, os, json, ida_funcs
ida_auto.auto_wait()
base=0x5B4C8C
rep=[]
def rd(ea):
    b=ida_bytes.get_bytes(ea,4) or b"\0\0\0\0"
    return struct.unpack('<I',b)[0]
for i in range(60):
    ea=base+i*32
    d=[rd(ea+4*j) for j in range(8)]
    if d[0]==0 and d[1]==0 and d[2]==0:
        break
    # try to resolve a string pointer for first dword
    name=None
    try:
        if 0x400000<=d[0]<0x610000:
            raw=ida_bytes.get_strlit_contents(d[0],-1,0)
            name=raw.decode('latin1') if raw else None
    except Exception:
        pass
    rep.append({'ea':hex(ea),'dwords':[hex(x) for x in d],'name':name})
p=os.path.join(os.path.dirname(ida_nalt.get_input_file_path()),'..','out','options.json')
open(os.path.abspath(p),'w').write(json.dumps(rep,indent=1))
print('OPTIONS',len(rep))
idc.qexit(0)
