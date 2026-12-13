"""Region-weighted scan: 0.6 x road band + 0.4 x full frame (HUD masked). The road and
near field are where our geometry can actually match, so this finds cameras that are
better overall instead of chasing unreachable sky/horizon content."""
import sys, math, subprocess, os, json
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
os.makedirs('build/scan_r', exist_ok=True)
refs = {}
for name in ('uk_road', 'uk_tunnel'):
    a = np.asarray(Image.open(f'docs/images/reference/{name}.jpg').convert('RGB').resize((480, 270))).astype(float)
    mask = np.ones((270, 480), bool)
    for (y0, y1, x0, x1) in [(0, 100, 0, 55), (0, 60, 45, 100), (0, 60, 400, 480),
                             (185, 270, 0, 70), (180, 270, 415, 480), (0, 60, 140, 330),
                             (0, 16, 0, 480), (254, 270, 0, 480)]:
        mask[y0:y1, x0:x1] = False
    road = np.zeros((270, 480), bool)
    road[int(0.68 * 270):int(0.96 * 270), int(0.20 * 480):int(0.80 * 480)] = True
    refs[name] = (a, mask, road)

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
        open('build/scan_r/cur.yaml', 'w').write(tmpl.format(
            x=rp[0] + dx * 2.0, y=rp[1] + 1.6, z=rp[2] + dz * 2.0, yaw=yaw))
        out = 'build/scan_r/c.png'
        subprocess.run(['./target/release/nfs4.exe', '--config', 'build/scan_r/cur.yaml',
                        '--width', '480', '--height', '270', '--frames', '1', '--screenshot', out],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if not os.path.exists(out):
            continue
        c = np.asarray(Image.open(out).convert('RGB')).astype(float)
        for name, (a, mask, road) in refs.items():
            d = np.abs(a - c).mean(axis=2)
            full = float(d[mask].mean())
            rb = float(d[road].mean())
            res.append((0.6 * rb + 0.4 * full, round(full, 1), round(rb, 1), node, tag, name))
    if node % 60 == 0:
        print(node, flush=True)
res.sort()
json.dump(res[:160], open('build/scan_r/best.json', 'w'), indent=1)
print('BEST', [(round(s, 1), f, r, n, t, nm) for s, f, r, n, t, nm in res[:14]])
