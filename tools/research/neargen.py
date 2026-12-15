import subprocess, io, re, sys
import numpy as np
from PIL import Image
cfg, ref_path = sys.argv[1], sys.argv[2]
cx, cz, depth = float(sys.argv[3]), float(sys.argv[4]), int(sys.argv[5])
base=io.open(cfg,encoding='utf-8').read()
ref=np.asarray(Image.open(ref_path).convert('RGB').resize((683,384))).astype(float)
cur=base.split('trees_at: "')[1].split('"')[0]
trees=[t for t in cur.split(';') if t.strip()]
def score(ts):
    s=re.sub(r'trees_at: "[^"]*"', f'trees_at: "{";".join(ts)}"', base)
    io.open('build/ng.yaml','w',encoding='utf-8',newline='\n').write(s)
    subprocess.run(['./target/debug/nfs4.exe','--config','build/ng.yaml',
                    '--width','683','--height','384','--frames','2','--screenshot','build/ng.png'],
                   stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    o=np.asarray(Image.open('build/ng.png').convert('RGB')).astype(float)
    return round(float(np.abs(ref-o).mean()),4)
best=score(trees)
print(f'start {best} ({len(trees)} trees)', flush=True)
cands=[]
for dx in range(-depth, depth+1, 10):
    for dz in range(-depth, depth+1, 10):
        if abs(dx)<8 and abs(dz)<8: continue
        for h in (16, 26, 36):
            cands.append(f'{cx+dx:g},{cz+dz:g},{h},1.3,0')
print(f'{len(cands)} candidates', flush=True)
for step in range(3):
    trial=None; tv=best
    for c in cands:
        v=score(trees+[c])
        if v<tv-0.008: tv=v; trial=c
    if not trial:
        print(f'step {step}: exhausted at {best}', flush=True); break
    trees.append(trial); best=tv
    print(f'step {step}: +{trial} -> {best}', flush=True)
print('FINAL', best, flush=True)
print('ADDED', ';'.join(trees[len(cur.split(";")):]), flush=True)
