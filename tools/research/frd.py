#!/usr/bin/env python3
"""NFS4 (High Stakes, PC) track geometry: TR.FRD / TRN.FRD parser.

All multi-byte fields are LITTLE-ENDIAN.  The file is a pure POD dump of the
game's runtime structures (28-byte file header, then a flat serialisation).

Layout (verified by exact end-of-file consumption on all 19 shipped tracks):

    +0x00  char   header[28]      constant in all 29 FRD files:
                                  "58 00 EF BE" + "00 DE 05 A1 C8 A1 BE 01" x3
    +0x1C  u32    nBlocksMinus1    -> nBlocks = value + 1     (105 for UK)
    +0x20  u32    numVRoad         -> assertion ((numVRoad+7)/8) == nBlocks
    +0x24  VRoadBlock[numVRoad]    84 bytes each
    +..    TrkBlockHeader[nBlocks] 1512 bytes each
    +..    TrkBlock[nBlocks]       (see below)
    +..    XObjChunk * 4           global object chunks
    == EOF

    VRoadBlock (84 bytes) -- the "virtual road" / AI spline sample:
        vec3  refPt          centre of the road cross-section
        vec3  normal         up vector
        vec3  forward        tangent (direction of travel)
        vec3  right          lateral vector
        f32   leftWall       left barrier offset  (usually 4.5)
        f32   rightWall      right barrier offset (usually 4.5)
        f32   unknown1[2]
        u32   unknown2[5]

    TrkBlockHeader (1512 bytes):
        +0     u32 sz[11]         polygon count of each of the 11 polygon chunks
        +44    u32 unknown1[11]   (stale heap pointers in shipped data)
        +88    u32 nVertices
        +92    u32 nHiResVert, nLoResVert, nMedResVert
        +104   u32 nVerticesDup, nObjectVert
        +112   u32 unknown2[2]    (stale heap pointers)
        +120   vec3 ptCentre
        +132   vec3 ptBounding[4]
        +180   struct {i16 blk, unknown;} nbdData[300]   neighbour blocks
        +1380  struct {u32 num, u32 unknown;} nobj[4]    #objects per XObjChunk
        +1412  u32 nPolygons            #POLYVROADDATA records (road polygons)
        +1416  vec3 ptMin, ptMax
        +1440  u32 unknown3
        +1444  u32 nPositions
        +1448  NumObjs nXobj, nPolyobj, nSoundsrc, nLightsrc
        +1480  u32 neighbors[8]

    TrkBlock body, in file order:
        vec3   vertices[nVertices]      (12 bytes, float32, NOT quantised)
        u32    shadingVertices[nVertices]   (packed ARGB-ish lighting)
        POLYVROADDATA polyVroad[nPolygons]  24 bytes
        RefExtraObject xobj[nXobj.num]      20 bytes
        RefExtraObject2 xobj2[nPolyobj.num] 20 bytes
        SoundSource soundsrc[nSoundsrc.num] 16 bytes
        LightSource lightsrc[nLightsrc.num] 16 bytes
        Polygon polygons[sum(sz)]           13 bytes  (11 chunks concatenated)
        XObjChunk 4x                        (nobj[i].num objects each)

    Polygon (13 bytes, LE):
        u16 v[4]        vertex indices, RELATIVE to this block's vertex array
        u16 texture     texture index into the track's FSH/QFS archive
        u16 texflags    0x8000 = backface-cull, 0x0010/0x0020 = mirror x/y,
                        0x0800 = lane polygon, bits 2..3 = rotation
        u8  animFlags   0x10 = two-sided, 0x20 = end of row, low bits = anim

    XObjHeader (52 bytes):
        u32 type        2/4 = static, 3 = animated, 6 = special
        u32 index
        u32 unknown1
        vec3 pt
        u32 size
        u32 unknown2
        f32 size
        u32 unknown2
        u32 nVertices        (+32)
        u32 unknown3[2]      (+36,+40) stale heap pointers
        u32 nPolygons        (+44)
        u32 unknown4         (+48) stale heap pointer
    followed (type 2/4) by  vec3[nVertices], u32 shading[nVertices], Polygon[nPolygons]
    type 3 (animated) inserts  u16 unknown, u8 type, u8 id, u16 nKeyframes,
        u16 delay, then nKeyframes * 20-byte keyframes  BEFORE the mesh.
    type 6 (special) inserts  vec3 location, f32 mass, f32 transform[9],
        vec3 collisionDimensions, u32, u16, u16  (72 bytes) BEFORE the mesh.
"""
from __future__ import annotations

import struct

FRD_HEADER = bytes.fromhex("5800efbe" "00de05a1c8a1be01" "00de05a1c8a1be01" "00de05a1c8a1be01")
TRKBLOCK_HEADER_SIZE = 1512
VROAD_SIZE = 84
POLYGON_SIZE = 13
XOBJ_HEADER_SIZE = 52

POLY_CHUNK_NAMES = [
    "lowres_track", "lowres_misc", "medres_track", "medres_misc",
    "hires_track", "hires_misc", "lanes", "hires_misc1",
    "hires_misc2", "hires_misc3", "hires_misc4",
]


def _u32(d, o):
    return struct.unpack_from("<I", d, o)[0]


class Polygon:
    __slots__ = ("v", "texture", "texflags", "animflags")

    def __init__(self, v, texture, texflags, animflags):
        self.v = v
        self.texture = texture
        self.texflags = texflags
        self.animflags = animflags


class TRoad:
    __slots__ = ("refpt", "normal", "forward", "right", "left_wall", "right_wall")

    def __init__(self, data, off):
        f = struct.unpack_from("<12f", data, off)
        self.refpt = f[0:3]
        self.normal = f[3:6]
        self.forward = f[6:9]
        self.right = f[9:12]
        self.left_wall, self.right_wall = struct.unpack_from("<2f", data, off + 48)


class BlockHeader:
    def __init__(self, d, off):
        self.sz = struct.unpack_from("<11I", d, off + 0)
        self.unknown1 = struct.unpack_from("<11I", d, off + 44)
        (self.n_vertices, self.n_hires_vert, self.n_lores_vert, self.n_medres_vert,
         self.n_vertices_dup, self.n_object_vert) = struct.unpack_from("<6I", d, off + 88)
        self.unknown2 = struct.unpack_from("<2I", d, off + 112)
        self.centre = struct.unpack_from("<3f", d, off + 120)
        self.bounding = [struct.unpack_from("<3f", d, off + 132 + 12 * i) for i in range(4)]
        self.nbd = [struct.unpack_from("<2h", d, off + 180 + 4 * i) for i in range(300)]
        self.nobj = [struct.unpack_from("<2I", d, off + 1380 + 8 * i) for i in range(4)]
        self.n_polygons = _u32(d, off + 1412)
        self.pt_min = struct.unpack_from("<3f", d, off + 1416)
        self.pt_max = struct.unpack_from("<3f", d, off + 1428)
        self.unknown3 = _u32(d, off + 1440)
        self.n_positions = _u32(d, off + 1444)
        self.n_xobj = struct.unpack_from("<2I", d, off + 1448)
        self.n_polyobj = struct.unpack_from("<2I", d, off + 1456)
        self.n_soundsrc = struct.unpack_from("<2I", d, off + 1464)
        self.n_lightsrc = struct.unpack_from("<2I", d, off + 1472)
        self.neighbors = struct.unpack_from("<8I", d, off + 1480)

    def fixed_body_size(self) -> int:
        """Bytes consumed before the 13-byte polygon records."""
        return (self.n_vertices * 12 + self.n_vertices * 4
                + self.n_polygons * 24
                + self.n_xobj[0] * 20 + self.n_polyobj[0] * 20
                + self.n_soundsrc[0] * 16 + self.n_lightsrc[0] * 16)


class Block:
    def __init__(self):
        self.vertices = []
        self.shading = []
        self.polygons = [[] for _ in range(11)]   # indexed by chunk
        self.objects = []


class Object:
    __slots__ = ("type", "index", "pt", "n_vertices", "n_polygons", "vertices", "polygons")

    def __init__(self):
        self.vertices = []
        self.polygons = []


class FRD:
    def __init__(self, path: str):
        self.path = path
        with open(path, "rb") as fh:
            self.data = d = fh.read()
        if d[:4] != FRD_HEADER[:4]:
            raise ValueError(f"{path}: bad FRD magic {d[:4].hex()}")
        self.header = d[:28]
        self.n_blocks = _u32(d, 28) + 1
        self.num_vroad = _u32(d, 32)
        if (self.num_vroad + 7) // 8 != self.n_blocks:
            raise ValueError(f"{path}: ((numVRoad={self.num_vroad}+7)/8) != nBlocks={self.n_blocks}")
        off = 36
        self.vroads = [TRoad(d, off + i * VROAD_SIZE) for i in range(self.num_vroad)]
        off += self.num_vroad * VROAD_SIZE
        self.headers = [BlockHeader(d, off + i * TRKBLOCK_HEADER_SIZE) for i in range(self.n_blocks)]
        off += self.n_blocks * TRKBLOCK_HEADER_SIZE
        self.header_end = off
        self.blocks = []
        for h in self.headers:
            b = Block()
            nv = h.n_vertices
            b.vertices = list(struct.unpack_from(f"<{nv * 3}f", d, off))
            off += nv * 12
            b.shading = list(struct.unpack_from(f"<{nv}I", d, off))
            off += nv * 4
            off += h.n_polygons * 24
            off += h.n_xobj[0] * 20 + h.n_polyobj[0] * 20
            off += h.n_soundsrc[0] * 16 + h.n_lightsrc[0] * 16
            for chunk in range(11):
                for _ in range(h.sz[chunk]):
                    v = struct.unpack_from("<4H", d, off)
                    tex, tf = struct.unpack_from("<2H", d, off + 8)
                    b.polygons[chunk].append(Polygon(v, tex, tf, d[off + 12]))
                    off += POLYGON_SIZE
            for c in range(4):
                chunk, off = self._read_object_chunk(d, off, h.nobj[c][0])
                b.objects.append(chunk)
            self.blocks.append(b)
        self.global_objects = []
        for _ in range(2):
            n = _u32(d, off) if off + 4 <= len(d) else 0
            off += 4
            chunk, off = self._read_object_chunk(d, off, n)
            self.global_objects.append(chunk)
        self.end = off
        self.trailing = len(d) - off

    def _read_object_chunk(self, d, off, n):
        out = []
        hdrs = []
        for i in range(n):
            t, idx, u1 = struct.unpack_from("<3I", d, off)
            pt = struct.unpack_from("<3f", d, off + 12)
            size, u2 = struct.unpack_from("<2I", d, off + 24)
            nv = _u32(d, off + 32)
            npoly = _u32(d, off + 44)
            hdrs.append((t, idx, pt, size, nv, npoly))
            off += XOBJ_HEADER_SIZE
        for (t, idx, pt, size, nv, npoly) in hdrs:
            o = Object()
            o.type, o.index, o.pt = t, idx, pt
            o.n_vertices, o.n_polygons = nv, npoly
            if t == 3:      # animated: keyframe block first
                nk = struct.unpack_from("<H", d, off + 4)[0]
                off += 8 + nk * 20
            elif t == 6:    # special: physics block first
                off += 72
            o.vertices = list(struct.unpack_from(f"<{nv * 3}f", d, off))
            off += nv * 12 + nv * 4
            for _ in range(npoly):
                v = struct.unpack_from("<4H", d, off)
                tex, tf = struct.unpack_from("<2H", d, off + 8)
                o.polygons.append(Polygon(v, tex, tf, d[off + 12]))
                off += POLYGON_SIZE
            out.append(o)
        return out, off

    # ------------------------------------------------------------------
    def summary(self) -> dict:
        n_tris = sum(len(b.polygons[c]) for b in self.blocks for c in range(11))
        n_obj = sum(len(b.objects) for b in self.blocks) + sum(len(g) for g in self.global_objects)
        return dict(path=self.path, bytes=len(self.data), n_blocks=self.n_blocks,
                    num_vroad=self.num_vroad, header_end=self.header_end,
                    vertices=sum(h.n_vertices for h in self.headers),
                    polygons=n_tris, objects=n_obj, parsed_end=self.end,
                    trailing=self.trailing)


def main(argv):
    if len(argv) < 2:
        print("usage: frd.py <TR.FRD> [more...]")
        return 2
    for p in argv[1:]:
        f = FRD(p)
        s = f.summary()
        print(f"{p}\n  size={s['bytes']} nBlocks={s['n_blocks']} numVRoad={s['num_vroad']} "
              f"verts={s['vertices']} polys={s['polygons']} objects={s['objects']} "
              f"parsedEnd={s['parsed_end']} trailing={s['trailing']}")
        assert s["parsed_end"] == s["bytes"], "FRD parse did not consume the whole file!"
    return 0


if __name__ == "__main__":
    import sys
    raise SystemExit(main(sys.argv))
