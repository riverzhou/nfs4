"""Find a HUD camera where the car ahead reads large, like uk_hud."""
import sys, os, math, json, subprocess
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

REF = 'docs/images/reference/uk_hud.jpg'
base = open('configs/hud_start.yaml', encoding='utf-8').read()


def render(cfg_text, out):
    open('build/hc/cur.yaml', 'w', encoding='utf-8').write(cfg_text)
    subprocess.run(['./target/release/nfs4.exe', '--config', 'build/hc/cur.yaml', '--width', '480',
                    '--height', '270', '--frames', '2', '--screenshot', out],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return np.asarray(Image.open(out).convert('RGB')).astype(float) if os.path.exists(out) else None


def main():
    import re
    F = frd.FRD(r'E:\NFS4\DATA\TRACKS\HILLS\TR.FRD')
    pts = [v.refpt for v in F.vroads]
    arcs = [0.0]
    for i in range(len(pts) - 1):
        arcs.append(arcs[-1] + math.dist(pts[i], pts[i + 1]))
    ref = np.asarray(Image.open(REF).convert('RGB').resize((480, 270))).astype(float)
    os.makedirs('build/hc', exist_ok=True)
    out = []
    for node in range(0, 400, 4):
        v = F.vroads[node]
        rp, fw = v.refpt, v.forward
        fl = math.hypot(fw[0], fw[2]) or 1.0
        dx, dz = fw[0] / fl, fw[2] / fl
        yaw = math.atan2(dx, -dz)
        cam = f'  static_cam: [{rp[0]+dx*2.0:.2f}, {rp[1]+1.6:.2f}, {rp[2]+dz*2.0:.2f}, {yaw:.4f}, -0.02, 62.0]'
        cfg = re.sub(r'  static_cam: \[[^\]]*\]', cam.strip(), base)
        cfg = re.sub(r'  start_s: [\d.]+', f'  start_s: {arcs[node]+8:.1f}', cfg)
        with_car = render(cfg, 'build/hc/a.png')
        no_car = render(re.sub(r'  start_s: [\d.]+', f'  start_s: {arcs[node]+60:.1f}', cfg), 'build/hc/b.png')
        if with_car is None or no_car is None:
            continue
        car_px = float((np.abs(with_car - no_car).mean(axis=2) > 12).mean())
        d = float(np.abs(ref - with_car).mean())
        out.append({'node': node, 'metric': round(d, 1), 'car': round(car_px, 4)})
        if node % 100 == 0:
            print(node, flush=True)
    json.dump(out, open('build/hc/results.json', 'w'))
    best = sorted([r for r in out if r['car'] > 0.02], key=lambda r: r['metric'])[:10]
    print('best with a visible car:', best)


main()
