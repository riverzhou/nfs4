import ida_auto, ida_bytes, ida_nalt, idc, struct, os, json
ida_auto.auto_wait()
out={}
for ea in (0x598DF5,0x598E0D,0x598E11,0x598DF1):
    raw=ida_bytes.get_bytes(ea,4)
    out[hex(ea)]={'raw':raw.hex(),'f32':struct.unpack('<f',raw)[0] if len(raw)==4 else None}
p=os.path.join(os.path.dirname(ida_nalt.get_input_file_path()),'..','out','consts.json')
open(os.path.abspath(p),'w').write(json.dumps(out,indent=1))
print('CONSTS',out)
idc.qexit(0)
