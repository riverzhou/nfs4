"""Score HILLS viewpoints by pixel error plus structural feature error vs uk_road."""
import sys, os, math, json, subprocess
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image
from scan_features import features

REF = 'docs/images/reference/uk_road.jpg'
ref_img = None
ref_feat = features(REF)


def main():
    global ref_img
    ref_img = np.asarray(Image.open(REF).convert('RGB').resize((480, 270))).astype(float)
    F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
    os.makedirs('build/combo', exist_ok=True)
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
            p = 'build/combo/cur.yaml'
            open(p, 'w').write(cfg)
            png = 'build/combo/cur.png'
            subprocess.run(['./target/release/nfs4.exe', '--config', p, '--width', '480', '--height', '270',
                            '--frames', '1', '--screenshot', png],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if not os.path.exists(png):
                continue
            a = np.asarray(Image.open(png).convert('RGB')).astype(float)
            pix = float(np.abs(ref_img - a).mean())
            f = features(png)
            err = (abs(f['yellow_right'] - ref_feat['yellow_right'])
                   + abs(f['white_road'] - ref_feat['white_road'])
                   + abs(f['veg_upper'] - ref_feat['veg_upper']))
            out.append({'node': node, 'dir': tag, 'pix': round(pix, 1), 'feat': round(err, 3),
                        'combo': round(pix + 100 * err, 1), **f})
        if node % 240 == 0:
            print(node, flush=True)
    json.dump(out, open('build/combo/results.json', 'w'))
    for b in sorted(out, key=lambda r: r['combo'])[:10]:
        print(b)


main()
