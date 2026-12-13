"""Scan for cameras that match uk_road's content: yellow edge line on the right,
dark-green tree masses against the sky and a bright fence line on the left."""
import sys, math, subprocess, os, json
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
os.makedirs('build/scan_tr', exist_ok=True)
ref = np.asarray(Image.open('docs/images/reference/uk_road.jpg').convert('RGB').resize((480, 270))).astype(float)
mask = np.ones((270, 480), bool)
for (y0, y1, x0, x1) in [(0, 100, 0, 55), (0, 60, 45, 100), (0, 60, 400, 480),
                         (185, 270, 0, 70), (180, 270, 415, 480), (0, 60, 140, 330),
                         (0, 16, 0, 480), (254, 270, 0, 480)]:
    mask[y0:y1, x0:x1] = False

tmpl = """game: "E:/NFS4"
track: HILLS
car: LDIA
render: {{hud: false, live_mirror: false, cull_distance: 600.0, letterbox: [0.055, 0.056]}}
debug:
  hide_car: true
  hide_opponents: true
  skip_countdown: true
  static_cam: [{x:.1f}, {y:.1f}, {z:.1f}, {yaw:.4f}, -0.02, 62.0]
"""
res = []
for node in range(0, len(F.vroads), 4):
    v = F.vroads[node]
    rp, fw = v.refpt, v.forward
    fl = math.hypot(fw[0], fw[2]) or 1.0
    for tag, sgn in (('f', 1.0), ('r', -1.0)):
        dx, dz = fw[0] / fl * sgn, fw[2] / fl * sgn
        yaw = math.atan2(dx, -dz)
        open('build/scan_tr/cur.yaml', 'w').write(tmpl.format(
            x=rp[0] + dx * 2.0, y=rp[1] + 1.6, z=rp[2] + dz * 2.0, yaw=yaw))
        out = 'build/scan_tr/c.png'
        subprocess.run(['./target/release/nfs4.exe', '--config', 'build/scan_tr/cur.yaml',
                        '--width', '480', '--height', '270', '--frames', '1', '--screenshot', out],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if not os.path.exists(out):
            continue
        c = np.asarray(Image.open(out).convert('RGB')).astype(int)
        # yellow line on the right
        ys, xs = np.nonzero((c[:, :, 0] > 140) & (c[:, :, 1] > 120) & (c[:, :, 2] < 100))
        if len(xs) < 30 or xs.mean() / 480.0 < 0.55:
            continue
        # dark green trees above the horizon band
        upper = c[40:120, :]
        trees = float(((upper[:, :, 1] > upper[:, :, 0] + 12)
                       & (upper[:, :, 1] > upper[:, :, 2] + 12)
                       & (upper[:, :, 1] < 110)).mean())
        if trees < 0.12:
            continue
        d = np.abs(ref - c.astype(float)).mean(axis=2)
        res.append((float(d[mask].mean()), node, tag, round(trees, 2), int(len(xs))))
    if node % 60 == 0:
        print(node, flush=True)
res.sort()
json.dump(res[:120], open('build/scan_tr/best.json', 'w'), indent=1)
print('BEST', [(round(d, 1), n, t, tr, y) for d, n, t, tr, y in res[:12]])
