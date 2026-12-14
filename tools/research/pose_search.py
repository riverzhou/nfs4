"""Coordinate descent over a fixed camera's pose (forward, lateral, height, pitch)
against a reference frame."""
import sys, math, io, re, subprocess
sys.path.insert(0, 'tools/research')
import frd
import numpy as np
from PIL import Image

REF = {'s1': ('configs/s1_road.yaml', 'docs/images/reference/uk_road.jpg'),
       's2': ('configs/s2_tunnel.yaml', 'docs/images/reference/uk_tunnel.jpg'),
       'hud': ('configs/hud_start.yaml', 'docs/images/reference/uk_hud.jpg')}


def score(cfg_text, ref):
    io.open('build/ps.yaml', 'w', encoding='utf-8', newline='\n').write(cfg_text)
    subprocess.run(['./target/debug/nfs4.exe', '--config', 'build/ps.yaml', '--width', '480',
                    '--height', '270', '--frames', '2', '--screenshot', 'build/ps.png'],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    c = np.asarray(Image.open('build/ps.png').convert('RGB').resize((480, 270))).astype(float)
    return float(np.abs(ref - c).mean())


def main(tag):
    path, refp = REF[tag]
    ref = np.asarray(Image.open(refp).convert('RGB').resize((480, 270))).astype(float)
    base = io.open(path, encoding='utf-8').read()
    cur = re.search(r'static_cam: \[([-\d.]+), ([-\d.]+), ([-\d.]+), ([-\d.]+), ([-\d.]+), ([\d.]+)\]', base)
    x, y, z, yaw, pitch, fov = [float(v) for v in cur.groups()]
    fwd = (math.sin(yaw), math.cos(yaw))
    right = (math.cos(yaw), -math.sin(yaw))
    best = score(base, ref)
    print(f'{tag}: start {best:.2f} pos=({x:.2f},{y:.2f},{z:.2f}) pitch={pitch}')
    for it in range(3):
        for name, step in (('fwd', 1.5), ('lat', 1.0), ('h', 0.4), ('pitch', 0.04)):
            for _ in range(2):
                improved = False
                for sign in (1, -1):
                    nx, ny, nz, npitch = x, y, z, pitch
                    if name == 'fwd':
                        nx += fwd[0] * step * sign; nz += fwd[1] * step * sign
                    elif name == 'lat':
                        nx += right[0] * step * sign; nz += right[1] * step * sign
                    elif name == 'h':
                        ny += step * sign
                    else:
                        npitch += step * sign
                    cand = base.replace(cur.group(0),
                                        f'static_cam: [{nx:.2f}, {ny:.2f}, {nz:.2f}, {yaw:.4f}, {npitch:.3f}, {fov}]')
                    s = score(cand, ref)
                    if s < best - 0.005:
                        best, x, y, z, pitch = s, nx, ny, nz, npitch
                        cur = re.search(r'static_cam: \[[^\]]*\]',
                                        base.replace(cur.group(0),
                                                     f'static_cam: [{nx:.2f}, {ny:.2f}, {nz:.2f}, {yaw:.4f}, {npitch:.3f}, {fov}]'))
                        improved = True
                        break
                if not improved:
                    break
        stepf = 0.5 ** it
        print(f'  iter {it}: {best:.2f} pos=({x:.2f},{y:.2f},{z:.2f}) pitch={pitch:.3f}')
    print(f'FINAL {tag}: {best:.2f} static_cam: [{x:.2f}, {y:.2f}, {z:.2f}, {yaw:.4f}, {pitch:.3f}, {fov}]')


if __name__ == '__main__':
    main(sys.argv[1])
