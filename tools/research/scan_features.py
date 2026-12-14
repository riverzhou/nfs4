"""Score viewpoints by the structural features uk_road shows (yellow edge line on the
right, dashed white centre line, vegetation on both sides), not just the pixel mean."""
import sys, os, math, json, subprocess
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

REF = 'docs/images/reference/uk_road.jpg'


def features(png):
    a = np.asarray(Image.open(png).convert('RGB')).astype(int)
    h, w, _ = a.shape
    r, g, b = a[:, :, 0], a[:, :, 1], a[:, :, 2]
    yellow = (r > 110) & (g > 100) & (b < 95) & (abs(r - g) < 45)
    white = (r > 150) & (g > 150) & (b > 150)
    green = (g > r + 10) & (g > b + 10) & (g > 30) & (g < 150)
    # road area is the lower middle half
    road = np.zeros_like(yellow)
    road[int(h * 0.55):int(h * 0.95), int(w * 0.15):int(w * 0.85)] = True
    # vegetation silhouette: green above the horizon band
    upper = np.zeros_like(green)
    upper[int(h * 0.05):int(h * 0.45), :] = True
    right = np.zeros_like(yellow)
    right[:, int(w * 0.5):] = True
    return {
        'yellow_right': round(float((yellow & road & right).sum()) / max(1, road.sum()), 4),
        'white_road': round(float((white & road).sum()) / max(1, road.sum()), 4),
        'veg_upper': round(float((green & upper).sum()) / max(1, upper.sum()), 4),
    }


if __name__ == '__main__':
    ref = features(REF)
    print('reference features', ref)
    F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
    os.makedirs('build/feat', exist_ok=True)
    out = []
    n = len(F.vroads)
    for node in range(0, n, 8):
        v = F.vroads[node]
        rp, fw = v.refpt, v.forward
        fl = math.hypot(fw[0], fw[2]) or 1.0
        for tag, sgn in (('f', 1.0), ('r', -1.0)):
            dx, dz = fw[0] / fl * sgn, fw[2] / fl * sgn
            yaw = math.atan2(dx, -dz)
            cfg = f'''game: "E:/NFS4"
track: HILLS
car: LDIA
render: {{hud: false, live_mirror: false, cull_distance: 600.0, letterbox: [0.055, 0.056]}}
debug:
  hide_car: true
  hide_opponents: true
  skip_countdown: true
  static_cam: [{rp[0]+dx*2.0:.1f}, {rp[1]+1.6:.1f}, {rp[2]+dz*2.0:.1f}, {yaw:.4f}, -0.02, 62.0]
'''
            p = 'build/feat/cur.yaml'
            open(p, 'w').write(cfg)
            png = 'build/feat/cur.png'
            subprocess.run(['./target/release/nfs4.exe', '--config', p, '--width', '480', '--height', '270',
                            '--frames', '1', '--screenshot', png],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if not os.path.exists(png):
                continue
            f = features(png)
            score = (abs(f['yellow_right'] - ref['yellow_right'])
                     + abs(f['white_road'] - ref['white_road'])
                     + abs(f['veg_upper'] - ref['veg_upper']))
            out.append({**f, 'node': node, 'dir': tag, 'feat_err': round(score, 3)})
        if node % 240 == 0:
            print(node, flush=True)
    json.dump(out, open('build/feat/results.json', 'w'))
    best = sorted(out, key=lambda r: r['feat_err'])[:12]
    for b in best:
        print(b)
