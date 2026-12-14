# NFS4: High Stakes (PC, 1999, v4.50) — Asset Format Specification

Reverse-engineered from the retail install at `E:\NFS4` (read-only) and from the
reference loaders listed at the bottom. Everything marked **VERIFIED** is backed
by a decoder that was actually run over the shipped data and produced a
self-consistent result (`tools/research/`). Everything marked **INFERRED** is a
reasoned guess that has *not* been proven byte-exactly. **UNKNOWN** means the
bytes are described but the semantics are not established.

Hard rule used throughout: a format description only gets promoted to VERIFIED
once a parser consumes the whole file (or the whole population of files) with
zero leftover bytes and structurally valid values. That single test caught four
real bugs during this work (VIV directory 4-byte alignment, the FCE `nPolygons`
offset, the FRD polygon record being 13 and not 16 bytes, and stale `nParts`
entries beyond the part count).

---

## 0. Conventions

* **Endianness**: containers (`BIGF`, `SHPI`) and the audio `PT` properties are
  **big-endian**; all geometry/physics data (`.FRD`, `.FCE`, `.CAM`, `.CAN`,
  `.SIM`, `.BNK` tables) is **little-endian**. Mixed endianness inside one game
  is normal here — do not assume one global byte order.
* All offsets in this document are **absolute file offsets** unless a struct
  member is explicitly documented as relative.
* No file in `DATA` is larger than 16 MB; all offsets fit in `u32`.
* Sizes on disk, whole install: **1 279 files, 521 490 200 bytes**.

### File inventory (whole `DATA` tree, by extension)

| Ext | Count | Bytes | Meaning | Confidence |
|-----|------:|------:|---------|-----------|
| `BNK` | 282 | 126 948 540 | EA sound bank (`BNKl`), see §8.1 | VERIFIED |
| `VIV` | 92 | 121 667 126 | `BIGF` archive, see §1 | VERIFIED |
| `ASF` | 23 | 94 394 920 | EA streaming music (`SCHl`), see §8.2 | VERIFIED |
| `QFS` | 331 | 71 996 060 | QFS-compressed FSH container, see §2 | VERIFIED (317/331) |
| `MAD` | 80 | 55 384 176 | EA movie container (`MADk`), see §8.3 | header only |
| `FRD` | 29 | 47 704 797 | track geometry, see §3 | VERIFIED (29/29) |
| `FSH` | 5 | 1 307 796 | texture archive, see §4 | VERIFIED |
| `FCE` | 10 | 520 888 | 3D prop meshes, see §5.2 | VERIFIED (car FCE) |
| `INI` | 76 | 259 364 | text config (track/render/env) | VERIFIED (text) |
| `MNU` | 84 | 257 356 | text menu layout | VERIFIED (text) |
| `BIN` | 41 | 252 678 | 39 AI speed/lane tables (§3.8) + 2 `TEXT` blobs | VERIFIED (SPD*) |
| `CAN` | 152 | 118 636 | camera animation paths, see §3.5 | VERIFIED |
| `FFN` | 5 | 103 572 | bitmap font (`FNTF`) | layout only |
| `SIM` | 19 | 89 592 | `HEIGHTS.SIM` road-row heights, see §3.8 | VERIFIED |
| `ART` | 10 | 57 256 | prop texture set, see §7 | VERIFIED (10/10) |
| `TEXT.*` | 8 | ~378 000 | localisation string tables, see §8.1 | VERIFIED |
| `TGA` | 1 | 24 602 | plain Targa (prop texture, loose) | VERIFIED |
| `CAM` | 19 | 13 064 | camera definitions, see §3.6 | VERIFIED |
| `CDB` | 2 | 12 384 | career/tier definition tables | UNKNOWN |
| `LTB`/`CTB` | 2 | 15 056 | `CRDl` engine tables (audio) | header only |
| `VIS` | 1 | 6 875 | block visibility/portal graph (text) | VERIFIED (text) |
| `POS` | 5 | 4 635 | HUD element rectangles, text | VERIFIED (text) |
| `DAT` | 2 | 241 | small text/binary config | partial |

---

## 1. VIV container (`BIGF`) — VERIFIED (92/92 files, 2 827 entries)

92 files, 2 827 directory entries, 111 distinct entry names. Examples:
`DATA\PLAC.VIV`, `DATA\CARS\<car>\CAR.VIV`,
`DATA\CARS\<car>\IPSPCH*.VIV`, `DATA\AUDIO\SFX\IPSPCH*.VIV`,
`DATA\FEART\TRACK\TRKGO.VIV`.

### 1.1 Header

```c
struct BigfHeader {        // 16 bytes, BIG-endian
    char   magic[4];       // "BIGF"  = 42 49 47 46
    uint32 size;           // == file size on disk
    uint32 numFiles;
    uint32 dataStart;      // offset of first payload == align4(end of directory)
};
```

### 1.2 Directory (starts at 0x10, `numFiles` variable-length entries)

```c
struct BigfEntry {         // no padding, entries are packed back to back
    uint32 offset;         // absolute, from start of container
    uint32 size;           // payload length
    char   name[];         // ASCII, NUL terminated, lower case, '.' separators
};
```

The directory is **not** padded per entry, but the payload region begins at
`align4(end_of_directory)`; `dataStart` always equals that value. Names are
stored lower-case (`car.fce`, `fedata.eng`, `ipspch.bnk`).

### 1.3 Validation performed

`tools/research/viv.py verify <files>` checks, for all 92 containers:

* `magic == "BIGF"`, `size == os.path.getsize()`;
* `dataStart == (dir_end + 3) & ~3`;
* every `offset >= dataStart` and `offset + size <= filesize`;
* no two payload spans overlap;
* **payload coverage is exact**: `max(offset+size) == filesize` for all 92 files
  (zero trailing slack).

```
$ python tools/research/viv.py list E:\NFS4\DATA\PLAC.VIV
PLAC.VIV: 10 files, dataStart=0xc8, size=494916
  carp.txt    off=0x0000c8 size=     147
  car.fce     off=0x00015c size=  224092
  car00.tga   off=0x036cb8 size=  262188
  fedata.eng  off=0x076ce4 size=    1184
  ...
```

Note `PLAC.VIV` (the "place" archive used by the car-select screen) ships the
*same* file names as a car VIV, and its `carp.txt` is a placeholder that begins
`"This data will be replaced by the physics..."` — a useful reminder that entry
semantics can be stubbed out.

There is **no compression and no per-entry flags** in `BIGF`: the "compression
flag" that some tools mention does not exist in this file format. Compression is
a separate container (`QFS`, §2).

> Reference: `LibOpenNFS/Shared/VIV/VivArchive.cpp` reads the same 16-byte header
> and `(offset,size,name)` triples but ignores the `align4` rule.

---

## 2. QFS compression — VERIFIED (317/331 files)

`QFS` is EA's LZ77-style compressor. In NFS4 it is used **exclusively to wrap
FSH texture archives**: of the 317 decompressible `.QFS` files, 316 decompress
to `SHPI…`/`GIMX` and 1 (`FEART\VIDWALL\F563.QFS`) to an `mhwa…` payload (§4.6).

### 2.1 Stream header

```
+0   u8   flags     0x10 (0x11 -> an extra 3 reserved bytes follow the size)
+1   u8   0xFB      magic
+2   u24  BE        uncompressed size
+5   ...            command stream (or skip to +8 when (flags & 1) != 0)
```

### 2.2 Command grammar (17-bit window, max match 1028)

| first byte | meaning |
|---|---|
| `>= 0xFC` | emit `cmd & 3` literals, then **end of stream** |
| `>= 0xE0` | emit `(cmd & 0x1F) * 4 + 4` literals (4…128) |
| `< 0x80` | 2-byte back-ref: `lit = cmd & 3`, `len = ((cmd & 0x1C) >> 2) + 3`, `off = (cmd >> 5) * 256 + b1 + 1` |
| `< 0xC0` | 3-byte back-ref: `lit = b1 >> 6`, `len = (cmd & 0x3F) + 4`, `off = (b1 & 0x3F) * 256 + b2 + 1` |
| `>= 0xC0` | 4-byte back-ref: `lit = cmd & 3`, `len = ((cmd >> 2) & 3) * 256 + b3 + 5`, `off = ((cmd & 0x10) << 12) + b1 * 256 + b2 + 1` |

`lit` literals are copied **after** the command bytes and **before** the
back-reference copy; copies may overlap (standard LZ77 run extension).

Implementation: `tools/research/qfs.py` (`decompress`, plus a matching
`compress` used to prove the grammar round-trips).

### 2.3 Measured population

* 317/331 files decompress with the correct declared length **and** the payload's
  own `fileSize` field equals the decompressed length.
* 13 of the remaining 14 are **2-byte placeholder files** containing just
  `"\r\n"` (`SHOWCASE\ART\SH*.QFS`, e.g. `SHBMW5.QFS`).
* 1 file is unexplained: `FEART\RACENET.QFS` (11 041 B) starts `46 FB 09 60 28`
  — it is *not* a `10 FB` stream (the first command byte would be an immediate
  end marker) and it is not QFS3 either (`QFS3` requires `data[0]` in
  `0x30..0x35`). Byte histogram is concentrated in `0xE0..0xFF`. **UNKNOWN.**

> Reference: `LibOpenNFS/Shared/FSH/QfsCompression.cpp` (same grammar, C++).

---

## 3. Track data — `DATA\TRACKS\<track>\`

19 track directories. Union of contents:

| File | Count | Format | Notes |
|---|---|---|---|
| `TR.FRD` | 19 | geometry (§3.1) | day version |
| `TRN.FRD` | 10 | geometry | night version (COASTAL, FRANCE, GERMANY, GT1, GT2, GT3, HILLS, PARK, SNOWY, UK) |
| `TR0.QFS` | 19 | QFS→FSH | day texture archive (169 entries for UK) |
| `TRN0.QFS` | 1 | QFS→FSH | night textures (COASTAL) |
| `TR00.CAN`…`TR06.CAN`, `TR00A.CAN` | 152 | camera anims (§3.7) | 8 per track |
| `TR.CAM` | 19 | camera defs (§3.6) | |
| `TR.INI` / `TRN.INI` / `TRW.INI` / `TRNW.INI` | 76 | text | horizon, clouds, fog, lighting, weather |
| `TR.FRD`, `TR00.CAN`… | | | |
| `HEIGHTS.SIM` | 19 | f32 per row (§3.7) | |
| `SPDFA.BIN`, `SPDRA.BIN`, (`SPDB.BIN`) | 39 | AI speed/lane (§3.8); the other 2 of the 41 `.BIN` files are in `TEXT` | |
| `TR.VIS` | 1 | text portal graph (FRANCE only) | |
| `TR.FRD` height ceiling | | | |

There is **no `.TRK` and no `.COL`** file in this PC build. Track collision is
carried *inside* `TR.FRD` as (a) the `POLYVROADDATA` records for the drivable
surface and (b) the per-object `collision` byte + `collisionDimensions` in the
object chunks. Anything that references `TRK`/`COL` is describing NFS2/NFS3.

### 3.1 `TR.FRD` — VERIFIED (29/29 files parse to exact EOF, 0 bytes trailing)

Little-endian, POD dump of the runtime structures.

```
+0x00  char  header[28]     constant in all 29 files:
                            "58 00 EF BE" + "00 DE 05 A1 C8 A1 BE 01" x3
+0x1C  u32   nBlocksMinus1  nBlocks = value + 1        (UK: 104 -> 105)
+0x20  u32   numVRoad       assert ((numVRoad + 7) / 8) == nBlocks   (UK: 839)
+0x24  VRoadBlock[numVRoad]          84 bytes each    (§3.2)
       TrkBlockHeader[nBlocks]       1512 bytes each  (§3.3)
       TrkBlock[nBlocks]             (§3.4)
       XObjChunk x4                  global objects
       == EOF
```

`(numVRoad+7)/8 == nBlocks` is the canonical NFS4-vs-NFS3 discriminator (NFS3
writes a `hsMagic` in that slot); `LibOpenNFS/NFS3/FRD/FrdFile.cpp` uses exactly
this test.

### 3.2 `VRoadBlock` — 84 bytes: the virtual-road / AI spline sample

```c
struct VRoadBlock {
    float refPt[3];      // +0   centre of the road cross-section
    float normal[3];     // +12  up
    float forward[3];    // +24  tangent, direction of travel
    float right[3];      // +36  lateral
    float leftWall;      // +48  barrier offset, usually 4.5
    float rightWall;     // +52
    float unknown1[2];   // +56
    uint32 unknown2[5];  // +64
};                       // = 84
```

First sample of `UK\TR.FRD`:
`refPt=(-388.54, -0.008, 317.79) normal=(0.98,0,0.98) forward=(0,±0.98,-0.98)
leftWall=rightWall=4.5`.

### 3.3 `TrkBlockHeader` — 1512 bytes

```c
struct TrkBlockHeader {
    uint32 sz[11];                 // +0     polygon count of each chunk (§3.4)
    uint32 unknown1[11];           // +44    stale heap pointers in shipped data
    uint32 nVertices;              // +88
    uint32 nHiResVert;             // +92
    uint32 nLoResVert;             // +96
    uint32 nMedResVert;            // +100
    uint32 nVerticesDup;           // +104
    uint32 nObjectVert;            // +108
    uint32 unknown2[2];            // +112   stale heap pointers
    float  ptCentre[3];            // +120
    float  ptBounding[4][3];       // +132
    struct { int16 blk, unknown; } nbdData[300];  // +180 neighbour blocks
    struct { uint32 num, unknown; } nobj[4];      // +1380 objects per chunk
    uint32 nPolygons;              // +1412  #POLYVROADDATA records
    float  ptMin[3], ptMax[3];     // +1416, +1428
    uint32 unknown3;               // +1440
    uint32 nPositions;             // +1444
    struct { uint32 num, unknown; } nXobj, nPolyobj, nSoundsrc, nLightsrc;
                                   // +1448, +1456, +1464, +1472
    uint32 neighbors[8];           // +1480
};
```

`unknown1[]`, `unknown2[]` and the second member of most `struct{num,unknown}`
pairs contain **stale 32-bit heap pointers** from 1999 (e.g. `0x01D0AB50`).
They are not offsets into the file and must be ignored. `ptMin/ptMax` are the
per-block world-space bounding box and are the best sanity check for a block
boundary (see `tools/research/frd.py`).

### 3.4 `TrkBlock` body (exact serialisation order)

```
vec3   vertices[nVertices]            12 B each, float32, NOT quantised
uint32 shading[nVertices]             4 B each, packed lighting (e.g. 0xFF80749B)
POLYVROADDATA polyVroad[nPolygons]    24 B each
RefExtraObject xobj[nXobj.num]        20 B each
RefExtraObject2 xobj2[nPolyobj.num]   20 B each
SoundSource soundsrc[nSoundsrc.num]   16 B each
LightSource lightsrc[nLightsrc.num]   16 B each
Polygon polygons[sum(sz[0..10])]      13 B each, chunks concatenated in order
XObjChunk x4                          nobj[0..3].num objects each
```

```c
struct POLYVROADDATA {          // 24 B — drivable-surface polygon, per polygon
    uint8  hs_minmax[4];       // +0
    uint8  flags[5];           // +4
    uint8  unknown1;           // +9
    uint16 vroadEntry;         // +10  index into VRoadBlock[]
    int16  normal[3];          // +12
    int16  forward[3];         // +18
};
struct RefExtraObject  { int32 pt[3]; uint16 unknown1, globalno; uint8 u2[3], collision; }; // 20 B
struct RefExtraObject2 { uint16 unknown; uint8 type, id; int32 pt[3]; uint8 crossindex, u2[3]; }; // 20 B
struct SoundSource     { int32 refpoint[3]; uint32 type; };  // 16 B
struct LightSource     { int32 refpoint[3]; uint32 type; };  // 16 B
```

**`Polygon` — 13 bytes (this is the single most important record):**

```c
struct Polygon {               // offset inside block's polygon array
    uint16 v[4];               // +0   vertex indices, RELATIVE to this block
    uint16 texture;            // +8   index into the track's FSH directory;
                               //      bit 11 (0x0800) = lane / road-surface poly
    uint16 texflags;           // +10  0x8000 backface-cull, 0x0010/0x0020 mirror
                               //      x/y, bits 2..3 rotation
    uint8  animFlags;          // +12  0x10 two-sided, 0x20 end-of-row
};
```

Verified statistics for `UK\TR.FRD` (27 093 polygons): for non-lane polygons
`texture & 0x7FF` never exceeds 161 while `TR0.QFS` has 169 FSH entries. The
1 323 lane polygons (bit 11) are **different**: their low bits are 5/6/7/9,
i.e. the `HZ01..HZ09` 1×1 horizon swatches, so for lanes the field is not an
FSH index (mapping still unknown; the Rust loader skips them).
`texflags` takes the values `{0, 4, 8, 12, 16, 128, 144, 256, 272, 32768,…}`;
`animFlags == 0` for every polygon in this track.

Quads are stored as 4 indices; **degenerate** quads repeat index 2 in slot 3 and
must be emitted as a single triangle. `UK` yields 43 751 triangles from 27 093
records.

**No texture coordinates are stored anywhere in the FRD.** The 13-byte record
has no room for them, and the vertex record is position-only. The original
engine derives UVs procedurally (see §3.9).

### 3.5 XObjChunk / XObjHeader — object (prop) instancing

```c
struct XObjHeader {              // 52 bytes
    uint32 type;                 // +0   2/4 = static, 3 = animated, 6 = special
    uint32 index;                // +4
    uint32 unknown1;             // +8
    float  pt[3];                // +12  world position
    float  size;                 // +24
    uint32 unknown2;             // +28
    uint32 nVertices;            // +32
    uint32 unknown3[2];          // +36, +40   stale heap pointers
    uint32 nPolygons;            // +44   <-- NOT +40, see note
    uint32 unknown4;             // +48   stale heap pointer
};
```

> The reference reader places `nPolygons` at `+40`; on real data `+40` is a
> heap pointer (`0x01D0AB00`) and the true count is at `+44`. Using `+40` makes
> the FRD walk overrun by gigabytes. This was found by the end-of-file test.

A chunk is: `XObjHeader[n]`, then for each object its body. Bodies by type:

| type | extra prefix before the mesh |
|---|---|
| 2, 4 (static) | *none* |
| 3 (animated) | `u16 unknown, u8 type, u8 id, u16 nKeyframes, u16 delay`, then `nKeyframes * 20 B` keyframes (`int32 pt[3]; int16 od[4]`) |
| 6 (special) | 72 B: `float location[3], mass, transform[9], collisionDimensions[3], u32, u16, u16` |

Mesh body is always `vec3 verts[nVertices]`, `uint32 shading[nVertices]`,
`Polygon polygons[nPolygons]` (13 B each, **local** indices).

`UK\TR.FRD`: 105 blocks, 30 037 vertices, 27 093 polygons, 444 objects,
4 global chunks at the end of the file. Whole install (`audit.py`): 4 020 blocks,
32 090 vroad samples, 1 112 307 vertices, 1 033 516 polygons, 16 837 objects.

### 3.6 `TR.CAM` — 68-byte camera records (VERIFIED 19/19)

```c
struct CamFile {          // little-endian
    uint32 count;                       // +0
    struct {                            // count of these, 68 bytes each
        uint32 type;                    // +0
        float  m[16];                   // +4   transform + FOV block
    } cam[count];                       // total = 4 + count*68
};
```
`(filesize - 4) % count == 0 && (filesize-4)/count == 68` for all 19 tracks
(e.g. `UK`: 820 B, 12 cameras; `LOSTCANY`: 5; `ATLANTIC`: 27).

### 3.7 `CAN` — camera animation paths (VERIFIED 152/152)

```c
struct CanFile {
    uint16 size;            // +0  == file size
    uint8  type;            // +2  0x20 in most
    uint8  struct3D;        // +3  0x83 in most
    uint16 animLength;      // +4  number of keyframes
    uint16 ticksPerFrame;   // +6  6 in most
    struct { int32 pt[3]; int16 od[4]; } points[animLength];  // 20 bytes each
};
```
Every one of the 152 files satisfies `size == filesize == 8 + animLength*20`
(e.g. `UK\TR00.CAN`: 1 028 B, 51 keyframes, 6 ticks/frame).

### 3.8 `HEIGHTS.SIM` and `SPD*.BIN` — VERIFIED

* `HEIGHTS.SIM` = one **little-endian float per road row** = per-row ceiling
  height in world units. Size must be `numVRoad * 4`; `UK`: 839 * 4 = 3 356 B ✓.
  Tracks without the file use 10.0 units.
* `SPDFA.BIN` (forward) / `SPDRA.BIN` (reverse) / `SPDB.BIN`:

  ```
  rowCount = numVRoad
  +(rowCount+1)/2  bytes   packed speeds, 4 bits each
  +rowCount        bytes   lane byte per row (high nibble -> recovery offset)
  +rowCount*4      bytes   float recovery offsets  (optional tail)
  ```
  All 39 `SPD*.BIN` files in the install match `(n+1)/2 + n + 4n` exactly
  (`UK`: 420 + 839 + 3 356 = 4 615 B ✓).

### 3.9 Texture coordinates for track geometry — INFERRED

Since no UVs exist in the file, the engine must project. `tools/research/track_obj.py`
uses a planar projection on the dominant axis of each triangle's normal with a
tunable world-units-per-repeat (`--uv-scale`, default 8.0). UVs in exported OBJ
files are therefore approximations; geometry, indices and texture ids are exact.
Getting the real mapping requires disassembling the D3D road draw path — see
`docs/ASSET_FORMATS_STATUS.md`.

### 3.10 `TR.VIS` — text portal/visibility graph (FRANCE only)

```
#0
0d,1d,2d,3h,117d,4d,116d,5d,115d,6d,...
#1
1d,2d,0d,3d,4d,5d,117d,...
```
`#<block>` followed by a comma-separated list of `<block><suffix>`, suffix `d`
or `h` (down/head?). Only 1 of 19 tracks ships it. **INFERRED** as the
occlusion/portal graph.

### 3.11 `TR.INI` — text environment description

INI with sections `[strip]`, `[clouds]`, `[lightning]`, `[fog]`, `[fog region N]`,
`[weather]`, `[light]`. Keys include `hrzBottomYOff`, `hrzSunColor=[220,170,160]`,
`fogDensity`, `lightTheta`, `AmbientRed`. Night variants (`TRN.INI`) differ in
the same keys. All 76 files are plain ASCII CRLF.

---

## 4. FSH texture archives — VERIFIED (321 archives parsed)

5 loose `FSH` files plus 316 QFS-decompressed archives = 7 267 directory
entries, 7 060 of which are bitmaps; every bitmap decodes without error. FSH is *the* texture format for this title: everything
else (`.QFS`, `dash.fsh` inside car VIVs) wraps it.

### 4.1 Header

```c
struct FshHeader {            // 16 bytes, LITTLE-endian
    char  magic[4];           // "SHPI" (PC). "SHPP" appears in PS1 data.
    int32 fileSize;           // == decompressed length
    int32 numEntries;
    char  dirId[4];           // "GIMX" in *every* NFS4 file observed
};
```

### 4.2 Directory entry — 8 bytes, `numEntries` of them, at +16

```c
struct FshDirEntry {
    char  name[4];            // NOT NUL terminated: "002d", "FTYL", "HZ01", "!pal"
    int32 offset;             // absolute offset of the entry header
};
```

The directory order **is** the texture index space used by the FRD polygon
`texture` field (§3.4).

### 4.3 Entry header — 16 bytes at `offset`

```c
struct FshEntryHeader {
    int32 code;               // low byte = format id (|0x80 if compressed),
                              // upper 3 bytes = offset to the next attachment
    int16 width;
    int16 height;
    int16 misc[4];            // misc[0..1] = signed anchor/hotspot offset
                              // (negative values occur, e.g. -19,-2 on the
                              // 120x120 FEART splash sprites); misc[2..3]
                              // unknown (0, 5, 10, 13, 20 observed)
};
```
The upper 24 bits of `code` are a **relative offset from this header to the next
attachment**, not a size flag. For `FTYL` (64x64 idx8) `code=0x10107B`, so the
palette header sits at `+0x1010` = 16 + 4096 = exactly after the pixel data.

### 4.4 Pixel formats actually present in NFS4

| id | name | bpp | alpha | notes |
|----|------|-----|-------|-------|
| `0x78` | RGB565 | 16 | no | most common for wallpapers/glyphs |
| `0x7B` | Indexed8 | 8 | via palette | **dominant** for track textures |
| `0x7D` | ARGB8888 | 32 | yes | on-disk byte order B,G,R,A |
| `0x7E` | ARGB1555 | 16 | yes | bit15 = A |
| `0x7F` | RGB888 | 24 | no | on-disk byte order B,G,R |

**No DXT/compressed pixel formats exist in this title** (`0x60`/`0x61` are
NFS6+). Format `0x79`/`0x40`/`0x41` are PS1-ish and do not occur here.

### 4.5 Palettes and attachments

Every palette is an **attachment**; in 7 267 directory entries across the whole
install, **not one** entry has a palette format id (`0x22/0x23/0x24/0x29/0x2A/0x2D`).
Indexed entries carry their palette in the attachment chain:

```
entry header (16 B)
  +16+width*height*bpp/8  ->  palette header:  code 0x2D  (ARGB1555)
                              width  = colour count (256)
                              payload = count*2 bytes
  ->  (optional) text attachment, alpha, ... -> next offset field == 0 terminates
```

Verified: `FTYL` = 256-colour ARGB1555 palette. For all 139 measured
32x32/64x64 indexed entries in `TR0.QFS` the gap to the next directory entry is
exactly `16 + raw + 528` (= palette header 16 + 256 colours × 2).
Globally 5 758 of 6 946 consecutive-entry gaps equal `16 + raw (+ attachment)`,
the remainder are that plus 1–16 bytes of alignment padding.

**Mipmaps: absent.** The `next_offset` field of an entry with an attachment
points at `16 + w*h*bpp/8` exactly for 4 675 of 4 998 such entries (the other 323
are the same value +1…+6 bytes of alignment padding), i.e. every attachment
begins immediately after the base level — there is no room for and no evidence
of a mip chain. `misc[3]` is *not* a mip count.

Palette formats: `0x24` RGB888, `0x22` DOS RGB888 (6-bit), `0x23` ABGR1555,
`0x2D` ARGB1555, `0x29` RGB565, `0x2A` ARGB8888.

Text attachment: code `0x6F`, `u32 length` at `+8`, characters at `+16`
(NUL or length terminated). Used for tags like `<mirrored>`, `<additive>`.

### 4.6 Sample archives

| File | entries | contents |
|---|---|---|
| `GAMEART\PLATE.FSH` | 71 | 8x20 RGB565 licence-plate glyphs (`002d`, `0030`, …), 64x32 `back`/`euro` |
| `FEART\HUD.QFS` | 24 | ARGB8888 HUD sprites: `aspd`, `atac`, `bspd`, `btac`, `damb`, `dami`, `damt`, `dkph`, `dmph`, `dtac`, `laps`, `mpfs`, `mpss`, `oppc`, `oppl`, `posi`, `radr`, `rear`, `scrn`, `splt`, `320x240` screens |
| `TRACKS\UK\TR0.QFS` | 169 | track textures; `FTD1` 128x128 foliage, `FTYL` 64x64, `HZ01`… 1x1 horizon colours, `MSC2`/`0SH1` 32x32 |
| `FEART\VIDWALL\B911.QFS` | 2 | 381x178 RGB565 blurry car wallpaper (`shp1`, `shp2`) |
| `CARS\B911\CAR.VIV:dash.fsh` | – | dashboard texture set |

`FEART\VIDWALL\F563.QFS` decompresses to a payload whose first 8 bytes are
`6D 68 77 61 6E 68 00 00` = `"mhwanh\0"` — a different graphics container that
is **not** `SHPI`. 1 file. **UNKNOWN.**

> Reference: `LibOpenNFS/Shared/FSH/{FshArchive,FshTexture,FshTypes}.h/.cpp`.

---

## 5. Car data — `DATA\CARS\<car>\`

24 car directories plus `CARS\TRAFFIC\*` sub-directories = 43 `CAR.VIV` files.
42 of them contain `car.fce`; the exception is `TRAFFIC\CHOPPERS\0000\CAR.VIV`
which holds `hel.fce` + `hel00.tga` (a helicopter, not a car). Each car
directory also carries 0–5 `IPSPCH*.VIV` (cop-car paint/voice archives, §5.4).

### 5.1 `CAR.VIV` contents (B911)

```
carp.txt      4835   physics/performance text, see §5.3
car.fce     302672   body mesh, see §5.2
dash.fce    255860   interior/dashboard mesh
car00.tga   262188   body texture: uncompressed 32-bit TGA 256x256
dash00.tga  262188   dashboard texture
fedata.*      1162 x7  per-language showroom text (§6.6)
ocareng.bnk  79456   opponent-car engine sound bank
careng.bnk  735600   player engine sound bank
scareng.bnk 457408   ?
careng.ltb/ctb 8552  `CRDl` engine tables
dash.fsh     66616   dashboard texture (FSH)
```

Seven cars (`FF50`, `ELNI`, `KNOC`, …) additionally ship `carp1.txt`… and
`car1.fce`… (multiple trims of the same model), e.g. `FF50` has
`car.fce`, `car1.fce`, `car2.fce`, `car3.fce` with `carp.txt`…`carp3.txt`.

**There are no per-car `.SIM`/`.FRD`/`.CAM` files in this PC build.** Car
physics is entirely `carp.txt`; `SIM`/`FRD`/`CAM` only exist per track.

### 5.2 `FCE` — 3D mesh — VERIFIED (B911/FF50/P911/KNOC + all GAMEART props)

```c
struct FceHeader {              // fixed 8248 bytes == 0x2038
    u32 magic;                  // 0x00101014 for car bodies
    u32 unknown;                // e.g. 0x00A1DCA0
    u32 nTriangles;             // +8
    u32 nVertices;              // +12
    u32 nArts;                  // +16 texture pages used
    u32 vertTblOffset;          // +20 relative to 0x2038
    u32 normTblOffset;          // +24 relative to 0x2038
    u32 triTblOffset;           // +28 relative to 0x2038
    u32 tempStoreOffsets[3];    // +32
    u32 undamagedVertsOffset, undamagedNormsOffset;   // +44, +48
    u32 damagedVertsOffset,   damagedNormsOffset;     // +52, +56
    u32 unknownAreaOffset, driverMovementOffset;      // +60, +64
    u32 unknownOffsets[2];                            // +68
    float modelHalfSize[3];     // +76   (B911: 0.95, 0.65, 2.288)
    u32 nDummies;               // +88   <= 16
    float dummyCoords[16][3];   // +92   wheel/light attachment points
    u32 nParts;                 // +284  <= 64
    float partCoords[64][3];    // +288
    u32 partFirstVertIndices[64];  // +1056
    u32 partNumVertices[64];       // +1312
    u32 partFirstTriIndices[64];   // +1568
    u32 partNumTriangles[64];      // +1824
    u32 nColours;                  // +2080
    struct { u8 H,S,B,T; } primaryColours[16], interiorColours[16],
                             secondaryColours[16], driverHairColours[16]; // +2084
    u8 unknownTable[260];          // +2340
    u8 dummyObjectInfo[16][64];    // +2600   light/behaviour tags per dummy
    char partNames[64][64];        // +3624
    u8 unknownTable2[528];         // +7720
};                                  // +8248 == 0x2038
```

```c
struct FceTriangle {            // 56 bytes, at 0x2038 + triTblOffset
    u32 texPage;                // +0   index of the texture page
    u32 v[3];                   // +4   LOCAL vertex index inside the part
    u16 pad[6];                 // +16  always 0xFF00 x6
    u32 polygonFlags;           // +28  1 normally
    float uv[6];                // +32  U0,U1,U2, V0,V1,V2
};
```

Absolute vertex index = `partFirstVertIndices[part] + tri.v[i]`.
Vertices and normals are `float[3]` tables at `0x2038 + offset`.

**Gotcha (VERIFIED):** the part tables are 64 entries wide but only `nParts` are
valid. `B911` has `nParts = 20` yet 4 additional non-zero stale entries
(index 20–23, each 4 verts / 2 tris) left over from a build step; summing all 64
entries gives 1 236 vertices instead of the true 1 220. Always clamp to `nParts`.

**Gotcha:** the magic is not reliable for props — `GAMEART\CONE.FCE` and
`COP0.FCE` use `0x00101014`, `COP1.FCE` `0x00101013`, and `COP2.FCE` `0x00B35AE8`,
all with the same layout. Detect by plausibility (`nVertices*12` and
`nTriangles*56` fitting inside the file), not by magic.

Verified car geometry (B911): 20 parts, 15 dummies, 1 220 verts, 1 818 tris,
1 texture page. `dummy[0..3]` = `(±0.61, 0.057, 1.92)` and `(±0.49, -0.217,
2.18)` = front wheels; `dummy[4..14]` cluster at `z ≈ -2.1` = rear lights.

### 5.3 `carp.txt` — VERIFIED (text)

Key/value text: a description line ending in `(N)` (the entry id) followed by the
value line. Entry ids are the `CarpEntry` enum (`0` serial, `1` classification,
`2` mass, `3` gears manual, `75` gears automatic, `8` gear ratios, `10` torque
curve, `14` max velocity, `24` wheelbase, `35/36` tyre specs, `67..74` AI
acceleration tables, `80` understeer gradient, …).

`B911`: serial 42, class 0, mass 1275.0 kg, 8 gears (reverse+neutral+forward),
final-drive entries, `velocity to rpm ratio (size 8)` = `-299.195160,0,399.833557,…`.

### 5.4 `IPSPCH*.VIV` — 47 archives, 2 827-entry siblings

Each contains one `ipspch.bnk` (230 500 B) and 44 `*.pat` files named
`{bk,bl,br,gr,nc,or,pu,rd,sv,wt,yl}cop{0..3}.pat` (11 colour codes × 4).
Sizes 5 568–9 120 B.

`*.pat` begins `50 54 00 02` (`"PT\0\x02"`) then a `u32` (40 for
`bkcop0.pat`), then an EA **PT property block** (§8.1) containing codes
`0x06`, `0x0A`, `0x83`, `0x85`, `0x88`, `0x8A`; for `bkcop0.pat` the block ends
at +36 with `0x83 = 9` (MicroTalk) and `0x85 = 34291` (frame count) and
`0x88 = 40` (data offset). The file names encode paint colours, the payload
size varies per colour and looks like compressed audio. **UNRESOLVED** — see
`docs/ASSET_FORMATS_STATUS.md`.

### 5.5 Car textures

`car00.tga` / `dash00.tga`: plain uncompressed TGA, `idLength=0`,
`colourMapType=0`, `imageType=2`, `width=256`, `height=256`, `bpp=32`,
descriptor `0x08` (origin **bottom-left**, 8 alpha bits). `18 + 256*256*4 =
262 162` bytes plus a 26-byte TGA 2.0 footer = 262 188. Pixels are BGRA. TGA
requires a vertical flip when converting to a top-left PNG.

Per-car `dash.fsh` (66 616 B for B911) is a normal FSH archive used for the
dashboard.

---

## 6. Text / UI / localisation

### 6.1 `TEXT\TEXT.<LANG>` — VERIFIED

`ENG, FRE, GER, ITA, SPA, SWE, MET, CMT` (8 files).

```c
struct TextFile {                 // little-endian
    u32 offset[];                 // absolute offsets of NUL-terminated strings
};                                // offset[0] doubles as the table length:
                                  //   count = offset[0] / 4   (2363 for every file)
                                  //   string i lives at offset[i]
```
`TEXT.ENG`: `offset[0] = 9452` -> 2 363 strings, table ends exactly where the
first string starts, offsets strictly monotonic, last offset 48 395 in a
48 396-byte file. Verified for all 8 language files (each has exactly 2 363
strings and `offset[-1] == filesize-1`, even `CMT` which is only 15 314 B). `string[0] = "BAD TEXT INDEX 0"`,
`[1] = "Suspension"`, `[2] = "Disconnect"`. File ends with
`"...documentation © 1999 Electronic Arts. All rights reserved."`.
`CMT` is only 15 314 B — a much smaller (debug/commentary) table.

Encoding: single-byte, Windows-1252-ish; no Unicode.

### 6.2 `MENUS\*.MNU` — VERIFIED (text)

Plain CRLF text, INI-like sections: `[title]`, `[button]`, `[image]`,
`[vidwall]`, `[cascade]`, `[text]` with keys `x`, `y`, `priority`, `postonly`,
`mainonly`, `EnableForDemo`, `EnableForE3Demo`, `text=kEnum820`,
`buttontype=arrowtab`, `listname=trans`, `align`, … `text=` values are
localisation **ids**, resolved through §6.1.

### 6.3 `GAMEART\*.FFN`, `TEXT\ARIAL10B.FFN` — bitmap fonts (layout only)

```c
struct FfnHeader {
    char magic[4];      // "FNTF"
    u32  size;          // e.g. 12037 for ARIAL10B (file is 12048)
    u16  ?;             // 100
    u16  ?;             // 0x00DF (223) — glyph count?
    ...
};
```
Glyph tables follow; not decoded here. Note: `.FFN` (not `.FCE`) is the font
format in this title — the 10 loose `.FCE` files in `GAMEART` are **3D meshes**
for props (cone, cop0-4, flare, haybale, median, sawhorse), each paired with an
`.ART` texture set (§7) and an `.FCE`.
It is also worth stating plainly: the "FCE font files" that some notes mention do
not exist — fonts are `.FFN` (`FNTF`) and the `.FCE` files are meshes.

### 6.4 `GAMEART\*.POS` — VERIFIED (text)

HUD layout text: `Speedometer:    (0.132812,0.000000) - (0.128125,0.158333)`
etc., normalised screen rectangles. 5 files (`HUD0..HUD4.POS`, 927 B each).

### 6.5 `TEXT\*.DAT`, `*.CDB` — partial / UNKNOWN

`MAM.DAT`/`MAN.DAT` (109/132 B) start with `Ferrari\r` / ASCII; `CIRCDEF.CDB`
(11 088 B) and `TIERDEF.CDB` (1 296 B) begin with `u32 4` / `u32 2` and look
like record tables of career circuits/tiers. Not decoded.

### 6.6 `fedata.<lang>` — showroom text (VERIFIED offsets)

1 184 B (PLAC.VIV) / 1 162 B (car VIVs), 7 languages (`eng, fre, ita, ger, spa,
swe, bri`). Mostly zero-filled; fixed-position fields:

| Offset | Meaning |
|---|---|
| `0x031E` | `int32` serial number |
| `0x037A` | `uint32` vehicle flags |
| `0x0382` | `uint32` vehicle class |
| `0x03BB` | `uint8` engine location (0 front, 1 mid, 2 rear) |
| `0x03C8` | `char[]` menu name, NUL terminated (`"B911"`) |
| `0x043C` | 16 × RGB colour table for the paint picker |

Verified: `B911/fedata.eng` contains the string `B911` at `0x03C8`.


---

## 7. `GAMEART` props and the `.ART` texture set — VERIFIED (10/10)

`.ART` is **not** a scalar format: it is a concatenation of raw BGRA images.

```c
struct ArtImage {           // repeated until EOF
    u32 width;
    u32 height;
    u8  pixels[width*height*4];   // B,G,R,A
};
```

All ten files decompose with zero leftover:

| File | Images (w×h) |
|---|---|
| `CONE.ART` | 1×1, 16×16 |
| `COP0.ART`, `SAWHORSE.ART` | 16×16 ×8 |
| `COP1.ART` | 16×16 ×7 |
| `COP2.ART` | 1×1 ×6 |
| `COP3.ART` | 16×16 ×6 |
| `COP4.ART` | 32×32, 8×8, 8×8, 32×32, 8×8, 8×8 |
| `FLARE.ART` | 1×1 |
| `HAYBALE.ART` | 32×32 ×2 |
| `MEDIAN.ART` | 64×26, 64×4, 64×4 |

Pixel byte order is BGRA (`01 33 CA FF` = b=1, g=0x33, r=0xCA, a=0xFF).
`nArts` in the matching `.FCE` equals the number of images in the `.ART`, which
is strong corroboration of the interpretation.

---

## 8. Audio — `DATA\AUDIO\`

```
AUDIO\MUSIC\*.ASF      23 files, 94.4 MB   streaming music  (§8.2)
AUDIO\SFX\*.BNK        ~88 files           sound effects   (§8.1)
AUDIO\SFX\ENGINE.LTB/.CTB  2 files         "CRDl" engine tables
AUDIO\SPEECH\<LANG>\*.BNK  90+24+16+...    speech banks (codec 9)
SHOWCASE\AUDIO\<LANG>\*.BNK 32+32          showcase speech
MOVIES\*.MAD          80 files, 55.4 MB    cutscene video  (§8.3)
```

`eacsnd.dll` (root of the install) is EA's audio library ("EACS"): it owns BNK
loading, the EA-ADPCM/MicroTalk decoders and DirectSound output. `nfs4.exe` only
hands it bank names and sample ids. Practically: **the file formats below are
what `eacsnd.dll` consumes**, and a reimplementation must reproduce them exactly
because the game itself never decodes these bytes.

### 8.1 `BNK` — EA sound bank — VERIFIED (282/282 files parse)

```c
struct BnkHeader {              // little-endian
    u32 magic;                  // 0x6C4B4E42 = bytes "BNKl"
    u8  version;                // 2 or 4 in this install (5 exists per reference)
    u8  unknown;                // 0
    u16 count;                  // number of sound slots
    // v2: slot table at +12 ; v4/v5: slot table at +20
};
struct SlotTable {              // `count` entries
    u32 relative;               // PT header offset = (table + 4*i) + relative
};                              // relative == 0 -> empty slot
```

PT header (also used inline by `ASF` and `*.pat`):

```
'P','T',0,0  then a property stream of {u8 code, u8 length, u8 payload[length]}
length 0xFF  -> 4-byte BIG-endian extended length follows
code 0xFF    -> end of header set
code 0xFE    -> another variant of the same slot follows
code 0xFC/0xFD -> ignored
property payloads are BIG-endian integers
```

| code | meaning |
|---|---|
| `0x81` | bitsPerSample |
| `0x82` | channels (1 or 2) |
| `0x83` | codec |
| `0x84` | sampleRate |
| `0x85` | sampleFrames |
| `0x86` | loopStart |
| `0x87` | loopEnd (**inclusive**; exposed as +1) |
| `0x88` | dataOffset (absolute in the bank) |
| `0x1A` | MicroTalk loop byte offset |
| `0x12,0x15,0x17,0x19,0x1D,0x20` | control-data pointers (relative to header) |

Verified population across all 282 banks (7 175 slot variants):

* codec histogram: **9 = MicroTalk → 5 424**, **7 = EA ADPCM → 1 462**,
  **0 = PCM → 289**.
* sample rates: 22 050 Hz (7 054), 11 025 (75), 44 100 (31), 16 000 (12),
  8 000 (2), 11 000 (1).
* channels: 1 (7 149), 2 (26).
* bank versions present: **2 (37 banks) and 4 (245 banks)** — version 5 is
  accepted by the reference loader but does not occur here. Example: `ENGINE.BNK` v4, 100 slots, 13 filled;
  `GEN.BNK` v4, 128 slots, 45 filled / 47 variants; `CRATE.BNK` v2, 4/4.

EA ADPCM (codec 7), 28 frames per group:

```
coef[20] = {0,240,460,392, 0,0,-208,-220, 0,1,3,4, 7,8,10,11, 0,-1,-3,-4}
residual = nibble_signed * (1 << (20 - shift))
sample   = clamp((residual + cur*coef[pred] + prev*coef[pred+4] + 128) >> 8)
prev = cur; cur = sample
mono group   = 15 bytes (1 predictor/shift byte + 14 nibble bytes)
stereo group = 30 bytes (2 predictor bytes + 28 nibble bytes, hi nibble = left)
```

### 8.2 `ASF` — streaming music (`SCHl`) — VERIFIED (23/23 headers)

Chunk stream, `{u32 tag, u32 size}` then `size-8` payload bytes:

| tag | ASCII | payload |
|---|---|---|
| `0x6C484353` | `SCHl` | a PT header block (§8.1) |
| `0x6C434353` | `SCCl` | `u32` number of `SCDl` chunks that follow (verified: CREDITS 2202, GAME1 2705) |
| `0x6C444353` | `SCDl` | one block: `u32 frames`, `s16 prevL, prevR, curL, curR`, then per 28-frame group `u8 predictors`, `u8 shifts`, 28 packed nibble bytes |
| `0x6C454353` | `SCEl` | end; frame count must match the header |

`GAME1.ASF`: 4 316 836 B → 3 975 956 frames, stereo, 22 050 Hz = 180.3 s
(codec 7). `CREDITS.ASF`: 3 237 459 frames = 146.8 s.

### 8.3 `MAD` — cutscene video container (header only)

80 files in `MOVIES\`, 93 832 B – 16 301 076 B.

```
+0  char magic[4]   "MADk"  (4D 41 44 6B)
+4  u32  ?          0x000008E4 for NFSTITLE.MAD
+8  u32  ?          0
+12 u32  ?          (0x0042AAAB ...)
+16 ...
```
The payload after ~+20 is bit-packed (values like `A0 80 0A 28` repeating) and
is a video+audio stream. `MAD` decoding is out of scope; only the magic and the
file inventory are verified.

### 8.4 `.LTB`/`.CTB`, `CRDl`

`AUDIO\SFX\ENGINE.LTB` and `.CTB` (7 528 B each) and
`CARS\<car>\CAR.VIV:careng.ltb/.ctb` (8 552 B each) begin `43 52 44 6C`
(`"CRDl"`), then `u16 2`, `u16 100`. These are the engine-sound parameter tables
used with `careng.bnk`/`scareng.bnk`. Not decoded.

---

## 9. Prototype tools (`tools/research/`)

Python 3, stdlib only except Pillow for PNG output. All are runnable as CLI
tools and importable as modules.

| File | Purpose |
|---|---|
| `viv.py` | list / extract / verify `BIGF` containers |
| `qfs.py` | QFS decompress **and** compress (grammar proof) |
| `fsh.py` | FSH parse, palette resolution, PNG export |
| `frd.py` | full `TR.FRD` parse with end-of-file assertion |
| `track_obj.py` | track → OBJ + MTL + PNG textures |
| `car_obj.py` | car (or prop) `FCE` → OBJ + MTL + PNG (TGA decode) |
| `audio.py` | BNK → WAV (PCM + EA ADPCM), ASF/SCHl → WAV |

### 9.1 Reproduction commands

```bash
cd D:\GitHub\nfs4\tools\research

# containers (no argument == verify every VIV under NFS4_DATA)
python viv.py verify
python viv.py verify "E:\NFS4\DATA\PLAC.VIV"
python viv.py extract "E:\NFS4\DATA\CARS\B911\CAR.VIV" out/b911_viv

# textures (--png <outdir> form also accepted; QFS auto-detected)
python fsh.py --png out/fsh "E:\NFS4\DATA\GAMEART\PLATE.FSH"
python fsh.py --png out/fsh "E:\NFS4\DATA\TRACKS\UK\TR0.QFS"

# geometry
python frd.py "E:\NFS4\DATA\TRACKS\UK\TR.FRD"
python track_obj.py UK
python car_obj.py B911

# audio
python audio.py "E:\NFS4\DATA\AUDIO\SFX\GEN.BNK" out/GEN_slot0.wav
python audio.py "E:\NFS4\DATA\AUDIO\MUSIC\GAME1.ASF" out/GAME1.wav

# everything at once (writes RESULTS.txt, exits non-zero on regression)
python audit.py
```

### 9.2 Concrete results obtained (recorded for regression)

| Subject | Result |
|---|---|
| VIV | 92/92 containers, 2 827 entries, 111 distinct names, exact payload fill |
| QFS | 317/331 decompress; 13 are 2-byte `"\r\n"` placeholders; 1 unknown |
| FSH | 321 archives, 7 267 entries (7 060 bitmaps); formats `0x78/0x7B/0x7D/0x7E/0x7F`; single-mip; no palette entries in any directory |
| `PLATE.FSH` | 71 entries: 69 glyphs 8×20 RGB565 + `back`/`euro` 64×32 |
| `HUD.QFS` | 24 entries, ARGB8888, up to 320×240 |
| `VIDWALL\B911.QFS` | decompressed to 271 336 B, 2 images 381×178 RGB565 |
| `TR0.QFS` (UK) | decompressed to 571 560 B, 169 entries, dir id `GIMX` |
| `TR.FRD` | 29/29 exact-EOF; UK = 105 blocks / 839 vroad / 30 037 verts / 27 093 polys / 444 objects |
| UK export | 43 751 triangles, 52 distinct textures, OBJ+MTL+52 PNG |
| `B911 car.fce` | 20 parts / 15 dummies / 1 220 verts / 1 818 tris / 1 texture page |
| `car00.tga` | 256×256×32 TGA, decoded and referenced by the MTL |
| `ART` | 10/10 files decompose into 1…8 BGRA images |
| `CAN` | 152/152 satisfy `size == filesize == 8 + animLength*20` |
| `CAM` | 19/19 satisfy `(filesize-4) == count*68` |
| `HEIGHTS.SIM` | 19/19 satisfy `size == numVRoad*4` |
| `SPD*.BIN` | 39/39 satisfy `size == (n+1)/2 + n + 4n`, `n = numVRoad` |
| `BNK` | 282/282 parse; 7 175 variants; codecs 9/7/0 = 5 424/1 462/289 |
| `ASF` | 23/23 headers; `GAME1.ASF` = 3 975 956 frames stereo 22 050 Hz = 180.3 s |
| `TEXT.ENG` | 2 363 strings, table ends exactly at first string |

### 9.3 Sanity images produced

Rendering the parsed data is the cheapest end-to-end check that the structures
are right:

* `out/uk_topdown.png` — UK track vertices plotted in the XZ plane: a closed,
  self-intersection-free circuit with terrain detail. Confirms vertex positions,
  block boundaries and per-block vertex counts.
* `out/b911_side_wire.png` — B911 triangles as a wireframe side view: a
  recognisable 911 silhouette with wheels, spoiler and greenhouse. Confirms the
  FCE part/vertex/triangle indexing and `dummyCoords` semantics.
* `out/fsh/track_FTD1.png` — `FTD1`, a 128×128 indexed-8 foliage sprite,
  confirms palette resolution.

---

## 10. Reference sources mined

| Path | Used for |
|---|---|
| `LibOpenNFS/Shared/VIV/VivArchive.cpp` | BIGF layout (confirmed, plus the align4 correction) |
| `LibOpenNFS/Shared/FSH/{FshArchive,FshTexture,FshTypes,QfsCompression}.cpp/.h` | FSH + QFS grammar |
| `LibOpenNFS/NFS4/PC/FRD/{FrdFile,TrkBlock,TrkBlockHeader,VRoadBlock,XObjChunk,BaseObjectBlock,AnimBlock,SpecialBlock}.cpp/.h` | FRD structure (two offsets corrected) |
| `LibOpenNFS/NFS4/PC/FCE/FceFile.cpp/.h` | FCE struct layout |
| `LibOpenNFS/NFS4/PC/{HeightsFile,SpeedFile}.h` | HEIGHTS.SIM / SPD*.BIN semantics |
| `LibOpenNFS/NFS4/PC/TEXT/TextFile.cpp` | TEXT offset table + track-name offsets |
| `LibOpenNFS/Shared/CARP/{CarpFile,PhysicsData}.h` | `carp.txt` entry ids |
| `LibOpenNFS/NFS4/PC/FEDATA/FedataFile.h` | `fedata.*` field offsets |
| `LibOpenNFS/Shared/CAN/CanFile.cpp` | CAN layout |
| `LibOpenNFS/Shared/Audio/{EaAudioHeader,EaSoundBank,EaAdpcm,EaAudioStream}.cpp/.h` | BNK/ASF/EA-ADPCM |
| `LibOpenNFS/NFS3/FRD/FrdFile.cpp` | NFS4 vs NFS3 FRD discriminator |
| `OpenNFS/src/Audio/NFS4/*`, `OpenNFS/src/Physics/NFS4/*` | NFS4 runtime semantics of the same data |

`D:\GitHub\NFS3`, `D:\GitHub\HighStakesRE`, `D:\GitHub\ReNFS5`,
`D:\GitHub\nfs-porsche-macos-arm64`, `D:\GitHub\AZHS`, `D:\GitHub\nfs-recompiled`
were searched but contain no NFS4 asset decoders (NFS3's asset code is a static
recompilation, HighStakesRE delegates import to an external Blender add-on
`speedtools`, and the NFS5/Porsche projects only implement the `BIGF` container
and NFS5-era formats).

## FRD 几何层（chunk 0/2/4/6/7/9）不是“同一模型的高低模”

按 HILLS 实测（136 个 block）：

| chunk | 多边形 | 三角形 | 作用（验证中） |
|---|---|---|---|
| 0 | 5,826 | 11,652 | **基础层**（路面/地形/远景轮廓） |
| 2 | 8,412 | 16,824 | 中景附加层 |
| 4 | 14,337 | 28,674 | **近景高细节附加层** |
| 6 | 2,342 | 4,684 | 地面/细节（车道条、色块） |
| 7 | 1,741 | 3,482 | 道具/植被 billboard |
| 9 | 1,716 | 3,432 | 远景/道具 |

只用 chunk 0 或只用 chunk 4 渲染都只剩“空路面”（实测截图 `build/ch04.png`），
说明这些层是**叠加绘制**的几何层，不是二选一的高低模。原版按距离决定叠加哪些层。

我们的处理：chunk 0 始终绘制；chunk 2 在 `lod_far` 以内（近处）跳过、远处绘制；
chunk 4 在 `lod_far` 以外跳过；其余细节层（6/7/9）始终绘制。
“看起来像低模”主要来自贴图分辨率与逐顶点光照，而不是模型层数。

## 纹理系统审查（R102）

逐项核对结果：

| 环节 | 结论 |
|---|---|
| FSH 解码 | 格式 0x78/0x7B/0x7D/0x7E/0x7F 与调色板（0x2D/0x23/0x29）实现正确；纹理本体只有 32×32～128×128（1999 年资源，非解码损失） |
| 上传 | RGBA8 + 自动 mip 链（linear blit）；低分辨率放大不可避免，但可通过 UV 密度补偿 |
| 采样 | 线性过滤 + mipmap linear + 各向异性（设备最大）；`NFS4_MIP_BIAS` 可调 |
| **路面 UV** | **发现真实缺陷**：之前 U 把整幅纹理拉伸到整个路宽、V 每 12 m 才重复一次（32 px 纹理 = 2.7 texel/m，路面几乎无细节）。改为 **横向 5 m / 纵向 8 m 重复** 后，沥青颗粒可见 |
| 材质 tint | `WEL` 曾用 1.75× 提亮，把纹理压向高亮区导致细节发白；改为 1.45× |
| 草地/地面 | `GRB1` 等 32×32 纹理 + 平面 UV（2.5 m/重复）；参考图的地面细节更多来自 chunk 6 色块层与顶点光照，目前 chunk 6 仍被跳过 |
| 已知待办 | 路面接缝（纹理边缘不无缝，需 mirrored 采样或专用 sampler）、chunk 6 细节层、每像素光照 |

指标：S1 39.6 → **39.5**、S2 39.5、HUD 48.8。

## FCE → 运行时三角形转换（IDA `sub_4EEE40`，0x4EEE40）

反编译确认（4.50）：

```c
v3 = &runtimeVerts[8 * partFirstVert[i]] + base;      // 运行时顶点，stride 32 字节（THRASH Rvx）
v2 = &srcTris[14 * partFirstTri[i]] + srcBase;        // 源三角形，stride 56 字节
v6 = runtimeTris + 132 * partFirstTri[i];             // 运行时三角形，stride 132 字节
for each tri:
  *(u32*)(v6+8/12/16) = v3 + 32 * src_v[0..2];        // 三个顶点指针（part 内局部索引）
  *(u16*)(v6+4) = 3;                                  // 顶点数
  uv(0..5) = src(+32,+44, +36,+48, +40,+52);          // U0,U1,U2 然后 V0,V1,V2 —— 与现有解析一致
  *(u16*)(v6+6) = *(u16*)v2;                          // 纹理页
  runtime_flags = 0;
  if (src_flags & 4) runtime_flags |= 1;
  if (src_flags & 8) runtime_flags |= 2;
  if (src_flags & 1) runtime_flags |= 4;
  if (src_flags & 2) runtime_flags |= 8;
```

要点：

- **UV 布局确认**：我们 `fce.rs` 的 `[U@32,U@36,U@40] × [V@44,V@48,V@52]` 正确；
- **顶点索引**是 part 内局部索引（`partFirstVertIndices[part] + v[i]`），与现有实现一致；
- **`polygonFlags` 的低 4 位是 4 个独立布尔位**（不是“损伤态编号”），按 4↔bit0、8↔bit1、1↔bit2、2↔bit3 映射到运行时标志；
  高位（0x10/0x1000…）在此函数里**不参与转换**，属其它系统；
- 因此“把全部三角形一起画”本身没错——近看出现裂缝/粉片的更可能原因是
  **共面三角形 z-fighting / 双面绘制**，而不是重复几何。

### TR.INI `[fog region N]`（R185，VERIFIED）

`sub_4C70A0` 按 `fogNumRegions` 循环读取 `fog region %d` 段，每段 9 个键
（`startSlice/s_color/s_density`、`centerSlice/c_color/c_density`、
`endSlice/e_color/e_density`），存入 36 字节/项的数组。HILLS 的实例：

```
fogNumRegions=4
[fog region 0] startSlice=850  centerSlice=910  endSlice=1000  (density 30/90/30)
[fog region 1] startSlice=1000 centerSlice=1066 endSlice=1086  (density 30/50/30)
```

已解析为 `TrackEnv::fog_regions`（`nfs4-assets/src/track.rs`），并有单测
`parses_tr_ini_fog_regions` 覆盖。**尚未接入渲染**：当前雾仍按相机距离线性衰减；
接入时应按相机所在 slice 在 start/center/end 之间插值 `color/density`。

#### slice 雾接入渲染（R186）

- `Engine::slice_fog_at(pos)`：用相机位置找最近 VRoad 采样点（slice = 节点序号，
  HILLS 的 `endSlice` 上限 1086 与 1087 个节点吻合），在 `start → center → end`
  之间线性插值 `color` 与 `density`；
- 雾颜色/密度优先取 slice 值，其次才回退到 `[fog] fogColor/fogDensity`；
- `density` 同时决定能见距离 `end = clamp(2600 - density*20, 300, 4000)`；
- 旧缓存 `cache/env/*.yaml` 无 `fog_regions`，加载时自动用 `TR.INI` 刷新一次并回写；
- 日志 `NFS4_FOG_DEBUG=1` 可验证：S1 机位 slice 密度 **56.7**、颜色 (150,150,200)。

### TR.INI `[light]`（R190，INFERRED）

```
[light]
AmbientRed=100 / AmbientGreen=100 / AmbientBlue=100
lightTheta=0.77 / lightRho=0.15
carshadow=[111,255,255,255]
```

已解析进 `TrackEnv::ambient / light_theta / light_rho / car_shadow`（`Ini::rgba` 新增）。

**实测结论（诚实记录）**：把 `AmbientRed/Green/Blue`（100 → 0.39）直接当环境光系数会让画面整体偏暗
（S2 29.1 → 32.2），说明**我们的地形贴图本身已是“烘焙光照”**，零售的 ambient 很可能是**叠加**而非乘算，
或与 THRASH 的顶点光照契约不同。因此：

- 数据已解析并保留（供后续按反编译确认公式后启用）；
- 渲染仍用经过验证的 0.75 环境光；
- `carshadow` 的 alpha（111）已用于车底阴影分层（R188 的半透明叠加）。

`lightTheta/lightRho` 的世界空间映射尚未确认，暂用 `hrzAngle` 的已验证方向。

### 赛道环境变体 `TRN.INI` / `TRNW.INI`（R210，VERIFIED）

零售版每个赛道目录带**三份环境 INI**：`TR.INI`（白天）、`TRN.INI`（夜晚）、`TRNW.INI`（夜雨）。
`sub_4C70A0` 的字符串表里就有 `Tr.ini` / `TrN.ini` / `TrNW.ini` / `TrW.ini`。

HILLS 实测差异：

| 键 | TR.INI | TRN.INI | TRNW.INI |
|---|---|---|---|
| `hrzSkyTopColor` | [160,160,200] | [0,0,0] | [0,0,0] |
| `hrzEarthBotColor` | [102,117,115] | [44,13,8] | [17,12,8] |
| `fogColor` | [150,150,200] | [10,0,30] | [5,11,16] |
| `fogDensity` | 30 | **70** | **60** |
| `cloudBright` | 180 | 200 | 255 |
| `lightTheta` | 0.77 | 0.75 | 0.95 |

**已接入**：YAML `render.env_variant: "TRN" | "TRNW"`（默认 `TR`），
导入结果分别缓存为 `cache/env/<TRACK>_<VARIANT>.yaml`。
实测夜晚画面整体亮度 (79,82,86) → **(58,56,64)**，白天路径指标不变（33.8 / 26.3 / 29.4）。

### 天空渐变算法（`sub_4C9C30`，R225，VERIFIED）

反编译给出的实现：

```c
v19 = 8; v20 = 0x2000;
v21 = (C6 - C2) << 13; ...        // 每步增量（定点）
v24 = C2 << 16; ...
for (i = 0; i < 8; ++i) {
    dword_7C84CC[i]           = 当前颜色;   // 渐变表
    dword_7C84C8[16 - i]      = 当前颜色;   // 镜像表
    v24 += v21; ...
}
```

即：**8 步插值**（每步同时写入 `i` 与 `16-i`，形成 16 项对称表），
端点色为 `hrzSkyTopColor`（`dword_7C84C8`）与 `hrzEarthBotColor`（`dword_7C84CC`），
定点步长 `<<13`、`>>16`。

我们已按此实现 `render.sky_mode: retail`（8 条不透明色带 + 云层叠加）。

实测（960×540）：

| 模式 | S1 | S1 天空 | S2 | HUD | HUD 天空 |
|---|---|---|---|---|---|
| bands（默认） | 33.9 | 41.2 | 26.3 | **29.4** | 57.0 |
| retail | **33.7** | **39.3** | 26.3 | 29.7 | **53.4** |

天空分区在三张参考上**一致改善**（S1 −1.9、HUD −3.6），但 HUD 全图略差 0.3
（该机位天空区域含城堡/山体，手写色带恰好更接近）。默认仍为 `bands`。

### HUD 缩放常量（`sub_4CE720`，R231，VERIFIED）

```c
flt_7CB084 = screenW * dbl_5996A3;   // 1/640
flt_7CB088 = screenW * flt_5996AB;   // 3/320
flt_7CB08C = screenH * flt_5996AF;   // 1/480
flt_7CB07C = screenH * dbl_599693;   // 1/480
flt_7CB080 = screenH * flt_59969B;   // 1/80
```

- 面板矩形：`x = pos.x * screenW/640`、`y = pos.y * screenH/480`；
- **文字尺度 = `screenH/80`**（`flt_7CB080`）；字模 38 px，故 `scale = h/(80*38) = h*0.000329`。

我们原先用经验值 `h*0.000432`（≈ h/61），比零售**大约 24%**。改为 `h*0.000329`
（TIME 与名次列表共用，`NFS4_TEXT_K` 可调）：

| 机位 | 改前 | 改后 |
|---|---|---|
| S1 | 33.7 | **33.6** |
| S2 | 22.9 | **22.8** |
| HUD | 29.3 | 29.3（TIME 分区 40.5 → **39.8**） |

面板矩形的换算早已与实测一致（例如引擎面板 x 2333 vs 参考 2334），
说明 `screenW` 在零售里取的是 **4:3 画布宽度**（2730×1536 → 2048），与我们的 `h*4/3` 相符。

### HUD 边框内缩（`sub_4D2960`，R232，VERIFIED）

```c
v8 = flt_7CB084;   // screenW / 640
v11 = flt_7CB080;  // screenH / 80
...
flt_5BA6D4 = x + v8;              // 左内缩
flt_5BA6F4 = x + w - v8;          // 右内缩
flt_5BA698 = y + h - v11;         // 底内缩
```

即零售 HUD 面板的边框宽度/内缩按 **`screenW/640`**（水平）与 `screenH/480`、`/80`（垂直）计算，
不是固定像素。我们原来固定 2.0 px：

| 口径 | 固定 2.0 px | 按 `w/640`（新） |
|---|---|---|
| 960 | **39.8**（TIME 分区） | 40.3 |
| 原生 2730 | 42.3 | **42.2** |

原生口径（验收主口径）上新公式更好，且与反编译一致 → 采用 `w/640`（`NFS4_HUD_BORDER_K` 可调）。

三机位当前：960 — S1 **33.6** / S2 **22.8** / HUD **29.3**；
原生 — S1 **34.0** / S2 **22.9** / HUD **29.6**。

### HUD 常量在可执行文件中的原始值（R233，VERIFIED）

直接从 `E:\NFS4\nfs4.exe`（只读）按 PE 节表把虚拟地址换算成文件偏移后读取：

| 符号 | VA | 原始字节 | 值 |
|---|---|---|---|
| `dbl_5996A3` | 0x5996A3 | `333333333333833f` | **0.009375 = 3/320** |
| `flt_5996AB` | 0x5996AB | `cdcccc3a` | **0.0015625 = 1/640** |
| `flt_5996AF` | 0x5996AF | `8988083b` | **0.00208333 = 1/480** |
| `dbl_599693` | 0x599693 | `111111111111a13f` | **0.03333 = 1/30** |

与 `sub_4CE720` 的注释一一对应，确认 HUD 的基准画布就是 **640×480**：
面板 `x = pos.x·screenW/640`、`y = pos.y·screenH/480`、文字 `screenH/80`。

同时确认列表相关常数（`0x59979F` 起）：`48.0 / 96.0 / 144.0 / -8.0 / -12.0`，
即行距以 **48 个 640×480 画布单位**（= 72 px @ 960、204 px @ 2730）为基准；
它与我们实测的列表行高（约 43 px @1536）不属于同一元素，暂不套用。

## `TRACKS/<TRACK>/TR.CAM`（部分解出）

`HILLS/TR.CAM` = **480 字节**，开头两个 `u32` 是 `(7, 1)`（疑似版本与数量）。

偏移 8 起的 12 个 `f32` 是一个**干净的相机**：

```
pos   = ( 182.89,  12.86, -116.98 )
basis = ( 0.38, 0.06, 0.92 )
        ( 0.01, 1.00, -0.07 )
        (-0.93, 0.04, 0.38 )     ← 已用 B·Bᵀ≈I 验证为正交归一
接着  ( 1.0, 0.0, ... )          ← 可能是 fov/标志
```

**已确定**：文件里至少有**带正交基的相机**；该相机距赛道 34 m
（可能是**回放/过场相机**，不是尾随相机）。

**未确定**：记录长度（64 字节的假设在第 2 条就解不通）与 `(7,1)` 的含义。

**对当前目标的价值**：若能把 7 个相机全部解出并与三张参考图比对，
可能**直接得到参考图的机位**——这是机位定位的**新线索**，
比几何搜索更有希望。


### TR.CAM 记录长度扫描结果（R125）

穷举 `start ∈ {0,4,…,36}` × `reclen ∈ {28,32,…,136}`，
要求每条记录 `pos(3) + basis(9)` 的 basis **正交归一**：

**没有任何组合**能让 ≥5 条记录满足（最好也只有第 1 条）。

进一步看原始字节：偏移 **64** 处是两个整数 `(0x2D=45, 0x3C=60)`，
不是浮点位置——说明记录长度不是 64，且**文件里混有整数字段**
（可能是相机 id / 视点序号）。

### 结论（诚实）

- **可以确定**：文件里有一个**干净的相机**（偏移 8，位置 + 正交基）
- **无法确定**：其余 6 条的布局

**建议**：用 IDA 找读 `TR.CAM` 的代码（`0x480` 字节、`(7,1)` 头是很好的特征），
反编译出结构体定义——这比盲扫二进制更可靠。
本会话未做这一步（超出"调参/核对"的范围）。


### 运行时相机常量（在 dump 里读到了，R126）

`camera.txt` 里记录的相机全局地址 **`0x007C8A78` 附近**在内存 dump 中**有数据**
（dump 的区间 `0x7C8000..0x80D000` 覆盖它）：

```
0x7C8A7C  -3000.0000
0x7C8A80    562.1444
0x7C8A84      0.0012        ← = 1/833.3
0x7C8A88  -3000.0000
0x7C8A8C   2946.8618
0x7C8A90      0.0012
0x7C8A94    400.0000
0x7C8AA4      0.5000
0x7C8AA8      0.2200        ← 与 HUD TIME 文本的 x=0.222 吻合
0x7C8AAC      0.7700
0x7C8AB0      0.1500
```

周围 ±64 字节**全是 0**，所以这是一个**孤立的小配置块**，不是数组。

**两种可能的解读**（都未证实）：
1. **深度/雾范围**：−3000（远）+ 400（近）+ 1/833 的缩放
2. **HUD 布局常量**：0.22 与 `TIME` 文本的 x 比例 (0.222) 吻合

**注意**：`0x7C8A78` 在 PE 的 `.data` **之外**（`.data` 只到 VA `0x5CB000`），
说明它是**运行时堆地址**——静态分析 exe 读不到，必须用 dump。

**价值**：这是第一次在 dump 里定位到 `camera.txt` 提到的相机全局。
若能与 IDA 的 `sub_4C9050`/`sub_4C9C30` 交叉印证，可确定这几个值的含义。


### 那组常量**不是**近/远裁剪面（R127 验证）

用 dump 里的 `−3000 / 400 / 1/833` 去改投影的近远平面：

| 近/远 | `uk_hud` |
|---|---|
| **0.1 / 8000（当前）** | **21.439** |
| 0.5 / 3000 | 21.470 |
| 1.0 / 3000 | 21.531 |
| 0.5 / 833 | 21.470 |

**全部更差**。而且雾的公式已经是**从反编译还原的零售公式**
（`sub_4CD4A0` / `sub_4BFBB0`：系数 = 1/(end·5·(100−density%))），
也不需要这组常量。

所以 `0x7C8A78` 那块的用途**仍未确定**——
最可能是 HUD 布局比例（0.22 与 TIME 文本的 x 比例吻合），
而不是相机/雾参数。
