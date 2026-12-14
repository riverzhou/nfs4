"""Render a spread of viewpoints from every track and score them against the three
reference frames, to find the most similar locations in the whole game."""
import sys, os, math, json, subprocess
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

TRACKS = [d for d in sorted(os.listdir(r'E:/NFS4/DATA/TRACKS'))
          if os.path.exists(fr'E:/NFS4/DATA/TRACKS/{d}/TR.FRD')]
refs = {n: np.asarray(Image.open(f'docs/images/reference/{n}.jpg').convert('RGB').resize((240, 135))).astype(float)
        for n in ('uk_road', 'uk_tunnel', 'uk_hud')}
os.makedirs('build/scan_tracks', exist_ok=True)
out = []
for track in TRACKS:
    try:
        F = frd.FRD(fr'E:/NFS4/DATA/TRACKS/{track}/TR.FRD')
    except Exception as e:
        print('skip', track, e, flush=True)
        continue
    n = len(F.vroads)
    for k in range(10):
        node = int(n * k / 10) % n
        v = F.vroads[node]
        rp, fw = v.refpt, v.forward
        fl = math.hypot(fw[0], fw[2]) or 1.0
        for tag, sgn in (('f', 1.0), ('r', -1.0)):
            dx, dz = fw[0] / fl * sgn, fw[2] / fl * sgn
            yaw = math.atan2(dx, -dz)
            cfg = f'''game: "E:/NFS4"
track: {track}
car: LDIA
render: {{hud: false, live_mirror: false, cull_distance: 600.0, letterbox: [0.055, 0.056]}}
debug:
  hide_car: true
  hide_opponents: true
  skip_countdown: true
  static_cam: [{rp[0]+dx*2.0:.1f}, {rp[1]+1.6:.1f}, {rp[2]+dz*2.0:.1f}, {yaw:.4f}, -0.02, 62.0]
'''
            p = f'build/scan_tracks/{track}_{node}{tag}.yaml'
            open(p, 'w').write(cfg)
            png = p.replace('.yaml', '.png')
            subprocess.run(['./target/release/nfs4.exe', '--config', p, '--width', '240', '--height', '135',
                            '--frames', '1', '--screenshot', png],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if not os.path.exists(png):
                continue
            a = np.asarray(Image.open(png).convert('RGB')).astype(float)
            row = {'track': track, 'node': node, 'dir': tag}
            for rn, ra in refs.items():
                row[rn] = round(float(np.abs(ra - a).mean()), 1)
            out.append(row)
    print(track, len(out), flush=True)
json.dump(out, open('build/scan_tracks/results.json', 'w'))
best = sorted(out, key=lambda r: r['uk_road'])[:10]
print('BEST uk_road:', [(r['track'], r['node'], r['dir'], r['uk_road']) for r in best])
