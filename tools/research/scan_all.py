import sys, math, subprocess, os, json
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
os.makedirs('build/scan_all', exist_ok=True)

def refmask(name):
    a = np.asarray(Image.open(name).convert('RGB').resize((480, 270))).astype(float)
    m = np.ones((270, 480), bool)
    # hide HUD areas + letterbox bars
    for (y0, y1, x0, x1) in [(0, 100, 0, 55), (0, 60, 45, 100), (0, 60, 400, 480),
                             (185, 270, 0, 70), (180, 270, 415, 480), (0, 60, 140, 330),
                             (0, 16, 0, 480), (254, 270, 0, 480)]:
        m[y0:y1, x0:x1] = False
    return a, m

refs = {n: refmask(f'docs/images/reference/{n}.jpg') for n in ('uk_road', 'uk_tunnel', 'uk_hud')}

tmpl = """game: "E:/NFS4"
track: HILLS
car: LDIA
render: {{hud: false, live_mirror: false, fog_start: 40.0, fog_end: 700.0, cull_distance: 600.0}}
debug:
  hide_car: true
  hide_opponents: true
  skip_countdown: true
  static_cam: [{x:.1f}, {y:.1f}, {z:.1f}, {yaw:.4f}, -0.02, 62.0]
"""
results = []
n = len(F.vroads)
for node in range(0, n, 2):
    v = F.vroads[node]
    rp, fw = v.refpt, v.forward
    fl = math.hypot(fw[0], fw[2]) or 1.0
    fx, fz = fw[0] / fl, fw[2] / fl
    for tag, sgn in (('f', 1.0), ('r', -1.0)):
        dx, dz = fx * sgn, fz * sgn
        yaw = math.atan2(dx, -dz)
        open('build/scan_all/cur.yaml', 'w').write(tmpl.format(
            x=rp[0] + dx * 2.0, y=rp[1] + 1.6, z=rp[2] + dz * 2.0, yaw=yaw))
        out = 'build/scan_all/c.png'
        subprocess.run(['./target/release/nfs4.exe', '--config', 'build/scan_all/cur.yaml',
                        '--width', '480', '--height', '270', '--frames', '1',
                        '--screenshot', out],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if not os.path.exists(out):
            continue
        c = np.asarray(Image.open(out).convert('RGB')).astype(float)
        for name, (a, m) in refs.items():
            d = np.abs(a - c).mean(axis=2)
            results.append((float(d[m].mean()), node, tag, name))
    if node % 40 == 0:
        print(node, flush=True)

results.sort()
json.dump(results[:200], open('build/scan_all/best.json', 'w'), indent=1)
print('BEST', results[:12])
