"""Attach IDA to a running nfs4.exe and record runtime facts.

Run (GUI or headless):
    idat -A -S"tools/ida/attach_game.py" -L<log> re/ida/bin/nfs4.exe.i64

Environment:
    TARGET_PID   pid of nfs4.exe (required)
    BP_EAS       comma-separated hex addresses to breakpoint and log (optional)

Output: re/ida/out/live/live.json + live.log
"""
import json
import os
import time

import ida_auto
import ida_dbg
import ida_nalt
import idc

ida_auto.auto_wait()

out_dir = os.path.abspath(os.path.join(os.path.dirname(ida_nalt.get_input_file_path()), '..', 'out', 'live'))
os.makedirs(out_dir, exist_ok=True)

pid = int(os.environ.get('TARGET_PID', '0'))
snap = {'pid': pid, 'attached': False, 'modules': [], 'breakpoints': [], 'events': []}


def log(msg):
    snap['events'].append(msg)
    with open(os.path.join(out_dir, 'live.log'), 'a') as fh:
        fh.write(msg + '\n')


if pid:
    ok = ida_dbg.attach_process(pid, -1)
    snap['attached'] = bool(ok)
    log('attach_process(%d) -> %s' % (pid, ok))

if snap['attached']:
    # Record loaded modules so the runtime image base is known.
    for m in range(ida_dbg.get_first_module(), 0):
        name = ida_dbg.get_module_name(m)
        base = ida_dbg.get_module_baseaddr(m)
        size = ida_dbg.get_module_size(m)
        if not name:
            break
        snap['modules'].append({'name': name, 'base': hex(base), 'size': size})
        if m == ida_dbg.get_last_module():
            break

    for ea in [int(x, 16) for x in os.environ.get('BP_EAS', '').split(',') if x]:
        ida_dbg.add_bpt(ea, 0, ida_dbg.BPT_SOFT)
        snap['breakpoints'].append(hex(ea))
        log('breakpoint %s' % hex(ea))

    # Let the game run for a moment so breakpoints can fire while the user drives.
    ida_dbg.continue_process()
    time.sleep(20)
    ida_dbg.suspend_process()

json.dump(snap, open(os.path.join(out_dir, 'live.json'), 'w'), indent=1)
print('LIVE-MM', json.dumps({'attached': snap['attached'], 'modules': len(snap['modules'])}))
idc.qexit(0)
