"""Scan the four tracks that actually carry vegetation polygons (UK, FRANCE,
GT1, GT2) for viewpoints matching uk_road. HILLS has zero tree polygons, so the
earlier choice of HILLS could never reproduce the reference's treeline."""
import io
import math
import subprocess
import sys

sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

TRACKS = ['UK', 'FRANCE', 'GT1', 'GT2']
REF = np.asarray(Image.open('docs/images/reference/uk_road.jpg').convert('RGB')
                 .resize((400, 225))).astype(float)
BASE = io.open('configs/s1_road.yaml', encoding='utf-8').read()


def cfg_for(track, cam):
    s = BASE
    import re
    s = re.sub(r'^track: .*$', f'track: {track}', s, flags=re.M)
    s = re.sub(r'  static_cam: \[[^\]]*\]',
               f'  static_cam: [{cam[0]:.2f}, {cam[1]:.2f}, {cam[2]:.2f}, {cam[3]:.4f}, {cam[4]}, 52]', s)
    s = s.replace('  hide_hud: false', '  hide_hud: true')
    s = s.replace('  hide_car: false', '  hide_car: true')
    s = re.sub(r'  start_s: [\d.]+', f'  start_s: {cam[5]:.1f}', s)
    return s


results = {}
for track in TRACKS:
    path = rf'E:\NFS4\DATA\TRACKS\{track}\TR.FRD'
    F = frd.FRD(path)
    pts = [v.refpt for v in F.vroads]
    arcs = [0.0]
    for i in range(len(pts) - 1):
        arcs.append(arcs[-1] + math.dist(pts[i], pts[i + 1]))
    best = []
    step = max(4, len(F.vroads) // 120)
    for node in range(0, len(F.vroads), step):
        v = F.vroads[node]
        rp, fw = v.refpt, v.forward
        fl = math.hypot(fw[0], fw[2]) or 1.0
        for sgn in (1.0, -1.0):
            dx, dz = fw[0] / fl * sgn, fw[2] / fl * sgn
            yaw = math.atan2(dx, -dz)
            cam = (rp[0] + dx * 2.0, rp[1] + 1.2, rp[2] + dz * 2.0, yaw, -0.02, arcs[node])
            io.open('build/vs.yaml', 'w', encoding='utf-8', newline='\n').write(cfg_for(track, cam))
            subprocess.run(['./target/debug/nfs4.exe', '--config', 'build/vs.yaml', '--width', '400',
                            '--height', '225', '--frames', '2', '--screenshot', 'build/vs.png'],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            try:
                img = np.asarray(Image.open('build/vs.png').convert('RGB')).astype(float)
            except Exception:
                continue
            best.append((round(float(np.abs(REF - img).mean()), 1), node, int(sgn)))
    best.sort()
    results[track] = best[:6]
    print(track, best[:6], flush=True)
print('DONE')
