"""Attach IDA's debugger to the running nfs4.exe and record basic runtime facts.

Environment:
    TARGET_PID  pid of nfs4.exe (required)
    PROBE_EAS   comma-separated hex addresses to read 64 bytes from (optional)

Writes re/ida/out/live/live.json + live.log
"""
import json
import os

import ida_auto
import ida_dbg
import ida_nalt
import idc

ida_auto.auto_wait()

out_dir = os.path.abspath(
    os.path.join(os.path.dirname(ida_nalt.get_input_file_path()), '..', 'out', 'live')
)
os.makedirs(out_dir, exist_ok=True)

snap = {'pid': 0, 'attached': False, 'state': '', 'probes': []}
pid = int(os.environ.get('TARGET_PID', '0'))
probes = [int(x, 16) for x in os.environ.get('PROBE_EAS', '').split(',') if x]


def log(msg):
    with open(os.path.join(out_dir, 'live.log'), 'a') as fh:
        fh.write(msg + '\n')


if pid:
    ok = ida_dbg.attach_process(pid, -1)
    snap['attached'] = bool(ok)
    snap['pid'] = pid
    log('attach_process(%d) -> %s' % (pid, ok))

if snap['attached']:
    snap['state'] = str(ida_dbg.get_process_state())
    for ea in probes:
        try:
            import ctypes
            buf = ctypes.create_string_buffer(64)
            got = ida_dbg.read_dbg_memory(ea, ctypes.addressof(buf), 64)
            snap['probes'].append({
                'ea': hex(ea),
                'bytes': buf.raw[: got or 0].hex(),
                'ok': bool(got),
            })
        except Exception as exc:  # noqa: BLE001 - report, never abort the batch
            snap['probes'].append({'ea': hex(ea), 'err': str(exc)})
    ida_dbg.detach_process()

json.dump(snap, open(os.path.join(out_dir, 'live.json'), 'w'), indent=1)
print('LIVE-ATTACH', snap['attached'], snap['state'])
idc.qexit(0)
