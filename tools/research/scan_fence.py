"""Scan HILLS for viewpoints whose left scenery resembles uk_road (fence/hills/trees)."""
import sys, math, io, subprocess
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
pts = [v.refpt for v in F.vroads]
arcs = [0.0]
for i in range(len(pts) - 1):
    arcs.append(arcs[-1] + math.dist(pts[i], pts[i + 1]))

ref = np.asarray(Image.open('docs/images/reference/uk_road.jpg').convert('RGB').resize((320, 180))).astype(float)
# left scenery band (fence/hills/trees) and the whole frame
bands = {'left': (slice(28, 96), slice(0, 150)), 'full': (slice(0, 180), slice(0, 320))}
res = []
for node in range(0, len(F.vroads), 8):
    v = F.vroads[node]
    rp, fw = v.refpt, v.forward
    fl = math.hypot(fw[0], fw[2]) or 1.0
    for tag, sgn in (('f', 1.0), ('r', -1.0)):
        dx, dz = fw[0] / fl * sgn, fw[2] / fl * sgn
        yaw = math.atan2(dx, -dz)
        cfg = f'''game: "E:/NFS4"
track: HILLS
car: LDIA
render:
  letterbox: [0.056, 0.056]
debug:
  hide_hud: true
  hide_car: true
  hide_opponents: true
  skip_countdown: true
  start_s: {arcs[node]:.1f}
  static_cam: [{rp[0]+dx*2:.2f}, {rp[1]+1.2:.2f}, {rp[2]+dz*2:.2f}, {yaw:.4f}, -0.02, 62.0]
'''
        io.open('build/fc.yaml', 'w', encoding='utf-8', newline='\n').write(cfg)
        subprocess.run(['./target/debug/nfs4.exe', '--config', 'build/fc.yaml', '--width', '320',
                        '--height', '180', '--frames', '2', '--screenshot', 'build/fc.png'],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            img = np.asarray(Image.open('build/fc.png').convert('RGB')).astype(float)
        except Exception:
            continue
        l = float(np.abs(ref[bands['left']] - img[bands['left']]).mean())
        f = float(np.abs(ref - img).mean())
        res.append((round(l, 1), round(f, 1), node, tag))
res.sort()
for r in res[:10]:
    print(r)
