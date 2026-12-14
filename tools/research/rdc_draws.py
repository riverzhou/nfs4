"""Walk the RenderDoc XML export and list draw calls with their texture size,
so the retail frame's texture usage can be compared with our engine."""
import re
import sys

path = sys.argv[1] if len(sys.argv) > 1 else 'build/rdc/race.xml'
text = open(path, encoding='utf-8', errors='replace').read()

# split into chunks
chunks = re.split(r'<chunk ', text)[1:]
images = {}     # image id -> (w, h)
views = {}      # view id -> image id
sets = {}       # descriptor set id -> image id (first sampled image)
cur_set = None
draws = []
bind_pipe = None

def rid(block, name):
    m = re.search(r'ResourceId name="%s"[^>]*>(\d+)<' % name, block)
    return int(m.group(1)) if m else None

for ch in chunks:
    name = re.search(r'name="(vk[A-Za-z]+)"', ch)
    if not name:
        continue
    name = name.group(1)
    if name == 'vkCreateImage':
        img = rid(ch, 'Image')
        m = re.search(r'name="extent"(.{0,400})', ch, re.S)
        w = re.search(r'name="width"[^>]*>(\d+)<', m.group(1)) if m else None
        h = re.search(r'name="height"[^>]*>(\d+)<', m.group(1)) if m else None
        if img and w and h:
            images[img] = (int(w.group(1)), int(h.group(1)))
    elif name == 'vkCreateImageView':
        v = rid(ch, 'ImageView') or rid(ch, 'View')
        img = rid(ch, 'image') or rid(ch, 'Image')
        if v and img:
            views[v] = img
    elif name == 'vkUpdateDescriptorSets':
        # pair each descriptor set write with its image view
        for m in re.finditer(r'name="pDescriptorWrites"(.{0,4000}?)</array>', ch, re.S):
            for w in re.finditer(r'<struct name="descriptorWrites".*?</struct>', m.group(1), re.S):
                st = re.search(r'ResourceId name="dstSet"[^>]*>(\d+)<', w.group(0))
                im = re.search(r'ResourceId name="imageView"[^>]*>(\d+)<', w.group(0))
                if st and im:
                    sets[int(st.group(1))] = int(im.group(1))
    elif name == 'vkCmdBindDescriptorSets':
        m = re.search(r'<array name="pDescriptorSets"[^>]*>(.*?)</array>', ch, re.S)
        if m:
            r = re.search(r'>(\d+)<', m.group(1))
            if r:
                cur_set = int(r.group(1))
    elif name == 'vkCmdDraw':
        vc = re.search(r'name="vertexCount"[^>]*>(\d+)<', ch)
        if vc:
            img = sets.get(cur_set) if cur_set else None
            img_id = views.get(img) if img else None
            size = images.get(img_id) if img_id else None
            draws.append((int(vc.group(1)), size, cur_set, img_id))

print('draws', len(draws), 'images', len(images))
draws.sort(reverse=True)
for vc, size, s, i in draws[:20]:
    print(f'  verts {vc:6d} tex {size} set {s} img {i}')
total = sum(d[0] for d in draws)
print('total vertices', total)
