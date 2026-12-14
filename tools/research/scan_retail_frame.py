"""Scan the whole HILLS track against the user's retail capture (Celtic Ruins),
a genuine same-track frame that shows the tunnel exit, castle and trees."""
import io, math, subprocess, sys
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
pts = [v.refpt for v in F.vroads]
arcs = [0.0]
for i in range(len(pts) - 1):
    arcs.append(arcs[-1] + math.dist(pts[i], pts[i + 1]))
BASE = io.open('configs/s2_tunnel.yaml', encoding='utf-8').read()
REF = np.asarray(Image.open('build/retail_celtic.jpg').convert('RGB').resize((320, 180))).astype(float)

res = []
for node in range(0, len(F.vroads), 6):
    v = F.vroads[node]
    rp, fw = v.refpt, v.forward
    fl = math.hypot(fw[0], fw[2]) or 1.0
    for sgn in (1.0, -1.0):
        dx, dz = fw[0] / fl * sgn, fw[2] / fl * sgn
        yaw = math.atan2(dx, -dz)
        s = BASE
        import re
        s = re.sub(r'  static_cam: \[[^\]]*\]',
                   f'  static_cam: [{rp[0]+dx*2:.2f}, {rp[1]+2.1:.2f}, {rp[2]+dz*2:.2f}, {yaw:.4f}, -0.12, 62.0]', s)
        s = re.sub(r'  start_s: [\d.]+', f'  start_s: {arcs[node]:.1f}', s)
        s = s.replace('  hud: false', '  hud: false')
        io.open('build/rf.yaml', 'w', encoding='utf-8', newline='\n').write(s)
        subprocess.run(['./target/debug/nfs4.exe', '--config', 'build/rf.yaml', '--width', '320',
                        '--height', '180', '--frames', '2', '--screenshot', 'build/rf.png'],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            img = np.asarray(Image.open('build/rf.png').convert('RGB')).astype(float)
        except Exception:
            continue
        res.append((round(float(np.abs(REF - img).mean()), 1), node, int(sgn)))
res.sort()
for r in res[:10]:
    print(r, flush=True)
print('DONE')
