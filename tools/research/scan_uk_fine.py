"""Fine scan of the UK track against the three reference frames."""
import sys, math, io, subprocess
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

REF = {'road': 'docs/images/reference/uk_road.jpg',
       'tunnel': 'docs/images/reference/uk_tunnel.jpg'}

F = frd.FRD(r'E:\NFS4\DATA\TRACKS\UK\TR.FRD')
pts = [v.refpt for v in F.vroads]
arcs = [0.0]
for i in range(len(pts) - 1):
    arcs.append(arcs[-1] + math.dist(pts[i], pts[i + 1]))

refs = {k: np.asarray(Image.open(v).convert('RGB').resize((320, 180))).astype(float) for k, v in REF.items()}
out = {k: [] for k in REF}
for node in range(0, len(F.vroads), 4):
    v = F.vroads[node]
    rp, fw = v.refpt, v.forward
    fl = math.hypot(fw[0], fw[2]) or 1.0
    for tag, sgn in (('f', 1.0), ('r', -1.0)):
        dx, dz = fw[0] / fl * sgn, fw[2] / fl * sgn
        yaw = math.atan2(dx, -dz)
        cfg = f'''game: "E:/NFS4"
track: UK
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
        io.open('build/ukf.yaml', 'w', encoding='utf-8', newline='\n').write(cfg)
        subprocess.run(['./target/debug/nfs4.exe', '--config', 'build/ukf.yaml', '--width', '320',
                        '--height', '180', '--frames', '2', '--screenshot', 'build/ukf.png'],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            img = np.asarray(Image.open('build/ukf.png').convert('RGB').resize((320, 180))).astype(float)
        except Exception:
            continue
        for k, r in refs.items():
            out[k].append((round(float(np.abs(r - img).mean()), 1), node, tag))
for k, v in out.items():
    v.sort()
    print(k, v[:6])
