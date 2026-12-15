import subprocess, io, re, sys
import numpy as np
from PIL import Image
base=io.open('configs/s1_road.yaml',encoding='utf-8').read()
cur=base.split('trees_at: "')[1].split('"')[0]
r=np.asarray(Image.open('docs/images/reference/uk_road.jpg').convert('RGB').resize((1024,576))).astype(float)
CELL=(0,96,384,640)   # y0,y1,x0,x1 : the top-centre cell that measures 40
def score(extra):
    s=re.sub(r'trees_at: "[^"]*"', f'trees_at: "{cur};{extra}"', base)
    io.open('build/tc.yaml','w',encoding='utf-8',newline='\n').write(s)
    subprocess.run(['./target/debug/nfs4.exe','--config','build/tc.yaml',
                    '--width','1024','--height','576','--frames','2','--screenshot','build/tc.png'],
                   stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    o=np.asarray(Image.open('build/tc.png').convert('RGB')).astype(float)
    y0,y1,x0,x1=CELL
    return (round(float(np.abs(r[y0:y1,x0:x1]-o[y0:y1,x0:x1]).mean()),2), round(float(np.abs(r-o).mean()),4))
best=score('')
print(f'start cell {best[0]} frame {best[1]}', flush=True)
for x in range(-60, 200, 20):
    for z in range(-420, -260, 20):
        for h in (14, 22, 30):
            v=score(f'{x},{z},{h},1.3,0')
            if v[0]<best[0]-0.5 and v[1]<best[1]+0.03:
                best=v; print(f'  ({x},{z},h{h}) cell {v[0]} frame {v[1]}', flush=True)
print('BEST', best, flush=True)
