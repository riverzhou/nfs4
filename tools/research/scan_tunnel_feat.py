"""Feature scan for the uk_tunnel reference: a dark ceiling band, a bright opening
ahead, and a yellow edge line on the left."""
import sys, os, math, json, subprocess
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

REF = 'docs/images/reference/uk_tunnel.jpg'


def feat(png):
    a = np.asarray(Image.open(png).convert('RGB')).astype(int)
    h, w, _ = a.shape
    g = a.mean(axis=2)
    top = g[int(h * 0.02):int(h * 0.20), int(w * 0.2):int(w * 0.8)]
    mid = g[int(h * 0.35):int(h * 0.62), int(w * 0.35):int(w * 0.65)]
    r, gg, b = a[:, :, 0], a[:, :, 1], a[:, :, 2]
    yellow = (r > 110) & (gg > 100) & (b < 95)
    left = np.zeros_like(yellow)
    left[:, :int(w * 0.5)] = True
    road = np.zeros_like(yellow)
    road[int(h * 0.6):int(h * 0.95), :] = True
    return {
        'ceiling': round(float(top.mean()), 1),
        'opening': round(float(mid.mean()), 1),
        'yellow_left': round(float((yellow & left & road).sum()) / max(1, road.sum()), 4),
    }


if __name__ == '__main__':
    ref = feat(REF)
    print('reference', ref)
    F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
    os.makedirs('build/tfeat', exist_ok=True)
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
            p = 'build/tfeat/cur.yaml'
            open(p, 'w').write(cfg)
            png = 'build/tfeat/cur.png'
            subprocess.run(['./target/release/nfs4.exe', '--config', p, '--width', '480', '--height', '270',
                            '--frames', '1', '--screenshot', png],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if not os.path.exists(png):
                continue
            f = feat(png)
            # a tunnel needs a dark ceiling and a brighter opening
            err = abs(f['ceiling'] - ref['ceiling']) / 255 + abs(f['opening'] - ref['opening']) / 255
            out.append({**f, 'node': node, 'dir': tag, 'feat': round(err, 4)})
        if node % 240 == 0:
            print(node, flush=True)
    json.dump(out, open('build/tfeat/results.json', 'w'))
    for b in sorted(out, key=lambda r: r['feat'])[:10]:
        print(b)
