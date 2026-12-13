"""Scan for uk_hud-like cameras: stone castle/wall in the left third and red
vehicle pixels in the centre band (cars ahead), as in the reference."""
import sys, math, subprocess, os, json
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
os.makedirs('build/scan_h', exist_ok=True)
ref = np.asarray(Image.open('docs/images/reference/uk_hud.jpg').convert('RGB').resize((480, 270))).astype(float)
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
  hide_opponents: false
  rival_spacing: 30.0
  start_s: {arc:.1f}
  skip_countdown: true
  static_cam: [{x:.1f}, {y:.1f}, {z:.1f}, {yaw:.4f}, -0.02, 62.0]
"""
pts = [v.refpt for v in F.vroads]
arcs = [0.0]
for i in range(len(pts) - 1):
    arcs.append(arcs[-1] + math.dist(pts[i], pts[i + 1]))

res = []
for node in range(0, len(F.vroads), 4):
    v = F.vroads[node]
    rp, fw = v.refpt, v.forward
    fl = math.hypot(fw[0], fw[2]) or 1.0
    for tag, sgn in (('f', 1.0), ('r', -1.0)):
        dx, dz = fw[0] / fl * sgn, fw[2] / fl * sgn
        yaw = math.atan2(dx, -dz)
        open('build/scan_h/cur.yaml', 'w').write(tmpl.format(
            arc=arcs[node], x=rp[0] + dx * 2.0, y=rp[1] + 1.6, z=rp[2] + dz * 2.0, yaw=yaw))
        out = 'build/scan_h/c.png'
        subprocess.run(['./target/release/nfs4.exe', '--config', 'build/scan_h/cur.yaml',
                        '--width', '480', '--height', '270', '--frames', '2', '--screenshot', out],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if not os.path.exists(out):
            continue
        c = np.asarray(Image.open(out).convert('RGB')).astype(float)
        left = c[60:160, 10:130]
        stone = float(((left.max(axis=2) - left.min(axis=2)) < 40).mean())
        centre = c[95:150, 180:300]
        red = int(((centre[:, :, 0] > 90) & (centre[:, :, 0] > centre[:, :, 2] + 30)).sum())
        if stone < 0.30 or red < 15:
            continue
        d = np.abs(ref - c).mean(axis=2)
        res.append((float(d[mask].mean()), node, tag, round(stone, 2), red))
    if node % 40 == 0:
        print(node, flush=True)
res.sort()
json.dump(res[:120], open('build/scan_h/best.json', 'w'), indent=1)
print('BEST', [(round(d, 1), n, t, s, r) for d, n, t, s, r in res[:12]])
