#!/usr/bin/env python3
"""Stage-3 draw-level oracle: which retail/engine triangles cover one pixel?

Reads only stage-1 artifacts:
  * <journal_dir>/stream.bin  (NFS4JSTR v1: screen-space Rvx triangles)
  * <journal_dir>/events.json (texture/tint per DrawMesh)
  * optional NFS4_RVXD1 TSV from `NFS4_RVX_DUMP=<path>` (engine-transformed
    scene triangles: screen x/y/z + world position, batch texture/name/lod).

The retail stream stores *post-clip* Rvx vertices: every vertex is inside
[0,width] x [0,height], z in [0,1]. The engine dump is pre-clip (clip-space
divides can produce huge x/y and z > 1); the comparison shows which engine
triangles the retail frame does not cover at the probe pixel.

    python tools/memory_recon/journal_cover.py <journal_dir> --x 1920 --y 400 \
        [--rvx build/tmp/rvx_countdown.tsv]
"""
import argparse
import json
import struct
from pathlib import Path


def load_journal(d):
    b = (d / "stream.bin").read_bytes()
    assert b[:8] == b"NFS4JSTR", b[:8]
    ver, frame, w, h, ndraw = struct.unpack_from("<IQIII", b, 8)
    assert ver == 1, ver
    off = 32
    draws = []
    for _ in range(ndraw):
        nv, ni = struct.unpack_from("<II", b, off)
        off += 8
        tint = struct.unpack_from("<4f", b, off)
        off += 16
        vs = [struct.unpack_from("<8f", b, off + 32 * i) for i in range(nv)]
        off += 32 * nv
        idx = struct.unpack_from("<%dI" % ni, b, off) if ni else ()
        off += 4 * ni
        draws.append((vs, idx, tint))
    assert off == len(b)

    events = json.loads((d / "events.json").read_text(encoding="utf-8"))
    tex = None
    state = {}
    meta = []
    di = 0
    for e in events:
        k = e["kind"]
        if k == "SetTexture":
            tex = e.get("texture")
        elif k == "SetState":
            state[e["key"]] = e.get("bits")
        elif k == "DrawMesh":
            meta.append({"draw": di, "texture": tex, "tint": draws[di][2],
                         "state": dict(state)})
            di += 1
    assert di == ndraw, (di, ndraw)
    return w, h, draws, meta


def bary(vs, tri, px, py):
    a, b, c = (vs[i] for i in tri)
    x0, y0, z0 = a[0], a[1], a[2]
    x1, y1, z1 = b[0], b[1], b[2]
    x2, y2, z2 = c[0], c[1], c[2]
    den = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
    if abs(den) < 1e-9:
        return None
    w0 = ((y1 - y2) * (px - x2) + (x2 - x1) * (py - y2)) / den
    w1 = ((y2 - y0) * (px - x2) + (x0 - x2) * (py - y2)) / den
    w2 = 1.0 - w0 - w1
    if w0 < 0 or w1 < 0 or w2 < 0:
        return None
    # Perspective-correct z via rhw weights (rvx.z is NDC z, rhw = 1/w).
    rhw = [vs[i][3] for i in tri]
    denom = w0 * rhw[0] + w1 * rhw[1] + w2 * rhw[2]
    if abs(denom) < 1e-12:
        z = w0 * z0 + w1 * z1 + w2 * z2
    else:
        z = (w0 * rhw[0] * z0 + w1 * rhw[1] * z1 + w2 * rhw[2] * z2) / denom
    return w0, w1, w2, z


def load_rvx(path):
    out = []
    header = None
    for ln in Path(path).read_text(encoding="utf-8").splitlines():
        if ln.startswith("#"):
            header = ln
            continue
        p = ln.split("\t")
        tri = [tuple(map(float, p[7 + 6 * k:10 + 6 * k])) for k in range(3)]
        world = [tuple(map(float, p[10 + 6 * k:13 + 6 * k])) for k in range(3)]
        out.append({"batch": int(p[0]), "texture": p[1], "name": p[2],
                    "lod": int(p[3]), "alpha_test": p[4] == "1",
                    "overlay": p[5] == "1", "decal": p[6] == "1",
                    "tri": tri, "world": world})
    return header, out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("journal_dir", type=Path)
    ap.add_argument("--x", type=float, default=1920.0)
    ap.add_argument("--y", type=float, default=400.0)
    ap.add_argument("--rvx")
    ap.add_argument("--json")
    a = ap.parse_args()
    w, h, draws, meta = load_journal(a.journal_dir)
    report = {"width": w, "height": h, "x": a.x, "y": a.y,
              "journal_cover": [], "engine_cover": []}
    for m in meta:
        di = m["draw"]
        vs, idx, _ = draws[di]
        for k in range(0, len(idx), 3):
            tri = idx[k:k + 3]
            if max(tri) >= len(vs):
                continue
            r = bary(vs, tri, a.x, a.y)
            if r:
                report["journal_cover"].append({
                    "draw": di, "tri": k // 3, "texture": m["texture"],
                    "z": round(r[3], 6), "tint": list(m["tint"])})
    if a.rvx:
        header, eng = load_rvx(a.rvx)
        report["engine_header"] = header
        for i, t in enumerate(eng):
            v = [(p[0], p[1], p[2], 1.0) for p in t["tri"]]
            r = bary(v, (0, 1, 2), a.x, a.y)
            if r:
                report["engine_cover"].append({
                    "line": i + 2, "batch": t["batch"], "texture": t["texture"],
                    "name": t["name"], "lod": t["lod"],
                    "alpha_test": t["alpha_test"], "overlay": t["overlay"],
                    "z": round(r[3], 6),
                    "verts_z": [round(p[2], 4) for p in t["tri"]],
                    "world": [[round(c, 2) for c in p] for p in t["world"]]})
    print(f"journal {w}x{h}: {len(report['journal_cover'])} covering triangle(s)")
    for c in report["journal_cover"]:
        print("  draw %(draw)d tri %(tri)d tex %(texture)s z %(z).6f" % c)
    if a.rvx:
        print(f"engine: {len(report['engine_cover'])} covering triangle(s)")
        for c in report["engine_cover"]:
            print("  %(name)s %(texture)s lod %(lod)d batch %(batch)d z %(z).6f "
                  "vz %(verts_z)s" % c)
    if a.json:
        Path(a.json).write_text(json.dumps(report, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
