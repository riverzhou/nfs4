#!/usr/bin/env python3
"""Dump an NFS4 car (CARS/<car>/CAR.VIV -> car.fce) to OBJ + MTL + PNG.

FCE ("Face") is the 3D mesh container used both by cars and by the loose props
in DATA\\GAMEART.  Layout (little-endian, verified byte-exactly on B911/FF50
and all 10 GAMEART .FCE files):

    struct FceHeader {              // 8248 bytes = 0x2038, fixed size
      u32   magic;                  // 0x00101014 (mask 0xFFFFF0 == 0x101010)
      u32   unknown;                // 0x00A1DCA0 in B911
      u32   nTriangles;
      u32   nVertices;
      u32   nArts;                  // texture pages used by this file
      u32   vertTblOffset;          // +0x2038
      u32   normTblOffset;          // +0x2038
      u32   triTblOffset;           // +0x2038
      u32   tempStoreOffsets[3];
      u32   undamagedVertsOffset, undamagedNormsOffset;
      u32   damagedVertsOffset,   damagedNormsOffset;
      u32   unknownAreaOffset,    driverMovementOffset;
      u32   unknownOffsets[2];
      f32   modelHalfSize[3];
      u32   nDummies;               // <= 16
      f32   dummyCoords[16][3];     // attachment points (wheels, lights, ...)
      u32   nParts;                 // <= 64
      f32   partCoords[64][3];
      u32   partFirstVertIndices[64];
      u32   partNumVertices[64];
      u32   partFirstTriIndices[64];
      u32   partNumTriangles[64];
      u32   nColours;
      u8    primaryColours[16][4];     // H,S,B,T
      u8    interiorColours[16][4];
      u8    secondaryColours[16][4];
      u8    driverHairColours[16][4];
      u8    unknownTable[260];
      u8    dummyObjectInfo[16][64];   // per-dummy light/behaviour tags
      char  partNames[64][64];
      u8    unknownTable2[528];
    };

    // vertex table at 0x2038+vertTblOffset: f32 xyz[3] * nVertices
    // normal table at 0x2038+normTblOffset: f32 xyz[3] * nVertices
    // triangle table at 0x2038+triTblOffset, 56 bytes per record:
    struct FceTriangle {
        u32 texPage;        // index of texture page (see nArts)
        u32 v[3];           // LOCAL vertex index inside the part
        u16 pad[6];         // always 0xFF00 x6
        u32 polygonFlags;   // 1 normally, 2/4/8 = damage/material variants
        f32 uv[6];          // U0,U1,U2, V0,V1,V2
    };

Absolute vertex index = partFirstVertIndices[part] + tri.v[i].
Car textures live beside the mesh as car00.tga (256x256 uncompressed 32-bit
TGA, origin bottom-left) plus dash00.tga for the interior (dash.fce).

Usage:
    python car_obj.py B911 [--out out/car_B911]
"""
from __future__ import annotations

import argparse
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from viv import Bigf                                        # noqa: E402

DATA = os.environ.get("NFS4_DATA", r"E:\NFS4\DATA")
FCE_BASE = 0x2038
TRI_SIZE = 56


class FCE:
    def __init__(self, data: bytes, name: str = ""):
        self.name = name
        self.data = d = data
        magic = struct.unpack_from("<I", d, 0)[0]
        if (magic & 0xFFFFF0) != 0x101010:
            raise ValueError(f"{name}: bad FCE magic {magic:#x}")
        self.magic = magic
        self.unknown = struct.unpack_from("<I", d, 4)[0]
        (self.n_triangles, self.n_vertices, self.n_arts) = struct.unpack_from("<3I", d, 8)
        (self.vert_off, self.norm_off, self.tri_off) = struct.unpack_from("<3I", d, 20)
        self.temp_store = struct.unpack_from("<3I", d, 32)
        self.model_half_size = struct.unpack_from("<3f", d, 76)
        self.n_dummies = struct.unpack_from("<I", d, 88)[0]
        self.dummy_coords = [struct.unpack_from("<3f", d, 92 + 12 * i) for i in range(16)]
        self.n_parts = struct.unpack_from("<I", d, 284)[0]
        self.part_coords = [struct.unpack_from("<3f", d, 288 + 12 * i) for i in range(64)]
        self.part_first_vert = struct.unpack_from("<64I", d, 1056)
        self.part_num_vert = struct.unpack_from("<64I", d, 1312)
        self.part_first_tri = struct.unpack_from("<64I", d, 1568)
        self.part_num_tri = struct.unpack_from("<64I", d, 1824)
        self.n_colours = struct.unpack_from("<I", d, 2080)[0]
        self.part_names = [d[3628 + 64 * i:3628 + 64 * i + 64].split(b"\0")[0].decode("latin-1")
                           for i in range(64)]
        nv = self.n_vertices
        self.vertices = [struct.unpack_from("<3f", d, FCE_BASE + self.vert_off + 12 * i) for i in range(nv)]
        self.normals = [struct.unpack_from("<3f", d, FCE_BASE + self.norm_off + 12 * i) for i in range(nv)]

    def triangles(self, part: int):
        first = self.part_first_tri[part]
        count = self.part_num_tri[part]
        vbase = FCE_BASE + self.tri_off + first * TRI_SIZE
        for i in range(count):
            o = vbase + i * TRI_SIZE
            texpage, = struct.unpack_from("<I", self.data, o)
            v = struct.unpack_from("<3I", self.data, o + 4)
            pad = struct.unpack_from("<6H", self.data, o + 16)
            flags, = struct.unpack_from("<I", self.data, o + 28)
            uv = struct.unpack_from("<6f", self.data, o + 32)
            yield texpage, v, pad, flags, uv


def tga_to_png(tga: bytes, png_path: str) -> bool:
    try:
        from PIL import Image
    except Exception:
        return False
    idlen, cmaptype, imgtype = tga[0], tga[1], tga[2]
    w, h = struct.unpack_from("<2H", tga, 12)
    bpp, desc = tga[16], tga[17]
    if imgtype != 2 or bpp != 32:
        return False
    off = 18 + idlen
    img = Image.frombytes("RGBA", (w, h), tga[off:off + w * h * 4], "raw", "BGRA")
    if not (desc & 0x20):                     # bit 5 set == top-left origin
        img = img.transpose(Image.FLIP_TOP_BOTTOM)
    img.save(png_path)
    return True


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("car")
    ap.add_argument("--out", default=None)
    ap.add_argument("--data", default=DATA)
    ap.add_argument("--fce", default="car.fce", help="car.fce (body), car1..3.fce, dash.fce")
    args = ap.parse_args(argv)

    car_dir = os.path.join(args.data, "CARS", args.car)
    viv_path = os.path.join(car_dir, "CAR.VIV")
    arc = Bigf(viv_path)
    entry = arc.find(args.fce)
    if entry is None:
        raise SystemExit(f"{viv_path} has no {args.fce}; contents: "
                         + ", ".join(e.name for e in arc))
    fce = FCE(arc.read(entry), args.fce)

    outdir = args.out or os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                      "out", "car_" + args.car)
    os.makedirs(outdir, exist_ok=True)

    # texture pages
    tex_index = 0 if args.fce.startswith("car") and args.fce != "dash.fce" else 0
    tga_name = "car00.tga" if args.fce != "dash.fce" else "dash00.tga"
    png_name = tga_name.replace(".tga", ".png")
    te = arc.find(tga_name)
    have_tex = False
    if te:
        have_tex = tga_to_png(arc.read(te), os.path.join(outdir, png_name))

    mtl = args.car + ".mtl"
    obj = args.car + ".obj"
    with open(os.path.join(outdir, mtl), "w", encoding="utf-8") as m:
        m.write("# NFS4 car materials, generated by car_obj.py\n")
        pages = sorted({t[0] for p in range(fce.n_parts) for t in fce.triangles(p)})
        for tp in pages:
            m.write("newmtl page%02d\nKa 1 1 1\nKd 1 1 1\nKs 0 0 0\nd 1\nillum 1\n" % tp)
            if have_tex:
                m.write("map_Kd %s\n" % png_name)
            m.write("\n")

    ntris = 0
    with open(os.path.join(outdir, obj), "w", encoding="utf-8") as o:
        o.write("# NFS4 %s %s (from %s)\n" % (args.car, args.fce, viv_path))
        o.write("# magic=%#x nTri=%d nVert=%d nArts=%d nParts=%d nDummies=%d\n"
                % (fce.magic, fce.n_triangles, fce.n_vertices, fce.n_arts,
                   fce.n_parts, fce.n_dummies))
        o.write("mtllib %s\n" % mtl)
        o.write("# dummy attachment points (wheels/lights) as points:\n")
        for i in range(min(fce.n_dummies, 16)):
            o.write("#   dummy[%02d] = (%.3f, %.3f, %.3f)\n" % ((i,) + fce.dummy_coords[i]))
        for i in range(fce.n_parts):
            nm = fce.part_names[i].replace(" ", "_") or ("part%02d" % i)
            o.write("o %s\n" % nm)
            fv = fce.part_first_vert[i]
            nv = fce.part_num_vert[i]
            o.write("# part %d '%s' verts %d..%d coords=(%.3f,%.3f,%.3f)\n"
                    % (i, fce.part_names[i], fv, fv + nv - 1, *fce.part_coords[i]))
            vbase = sum(fce.part_num_vert[:i]) + 1
            for k in range(nv):
                v = fce.vertices[fv + k]
                o.write("v %.5f %.5f %.5f\n" % v)
            vt = 1
            for (texpage, v, pad, flags, uv) in fce.triangles(i):
                o.write("usemtl page%02d\n" % texpage)
                o.write("vt %.5f %.5f\n" % (uv[0], uv[3]))
                o.write("vt %.5f %.5f\n" % (uv[1], uv[4]))
                o.write("vt %.5f %.5f\n" % (uv[2], uv[5]))
                o.write("f %d/%d %d/%d %d/%d\n" % (vbase + v[0], vt, vbase + v[1], vt + 1,
                                                  vbase + v[2], vt + 2))
                vt += 3
                ntris += 1

    print("%s/%s: parts=%d dummies=%d verts=%d tris=%d pages=%s texture=%s -> %s"
          % (args.car, args.fce, fce.n_parts, fce.n_dummies, fce.n_vertices, ntris,
             "n/a", png_name if have_tex else "none", os.path.join(outdir, obj)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
