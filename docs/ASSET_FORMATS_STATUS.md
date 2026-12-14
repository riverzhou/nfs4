# NFS4 Asset Format — Confidence Matrix

Legend:

* **VERIFIED** — a decoder built from the spec consumes the shipped data with no
  leftover bytes and structurally valid values, across the whole population (or
  a stated, large subset). The evidence column names the exact test.
* **INFERRED** — the bytes are identified and reproducible but the *semantics*
  are deduced (rendering behaviour, naming conventions) rather than proven.
* **UNKNOWN** — bytes located and described; meaning not established.

All counts refer to the retail install at `E:\NFS4` (1 279 files, 521 490 200 B).
Full byte layouts: [`docs/ASSET_FORMATS.md`](ASSET_FORMATS.md).

## Containers

| Format | Confidence | Evidence |
|---|---|---|
| `BIGF` / `.VIV` header + directory | **VERIFIED** | `tools/research/viv.py verify` — 92/92 containers, 2 827 entries, `dataStart == align4(dir_end)`, exact payload fill (max end == filesize), no overlapping spans |
| VIV payload compression | **VERIFIED (absent)** | every entry's `offset+size` lands on the next entry; no compression flag exists in the 16-byte header |
| QFS stream header (`10 FB` + u24 size) | **VERIFIED** | 317/331 `.QFS` decompress; decompressed `SHPI` `fileSize` == `len(out)` in all 316 FSH cases |
| QFS command grammar | **VERIFIED** | same 317 files; `qfs.compress` round-trips through `qfs.decompress` |
| QFS 8-byte header variant (`0x11`) | INFERRED | implemented per `QfsCompression.cpp`; no `0x11` stream occurs in this install, so untested on real data |
| `SHOWCASE\ART\SH*.QFS` (13 files) | **VERIFIED** | they are 2-byte files containing `0d 0a` (`"\r\n"`) — placeholders, not data |
| `FEART\RACENET.QFS` | **UNKNOWN** | 11 041 B, starts `46 FB 09 60 28`; not `10 FB` QFS (first opcode would be an end marker) and not QFS3 (`data[0]` must be `0x30..0x35`); byte histogram concentrated in `0xE0..0xFF` |

## Textures

| Format | Confidence | Evidence |
|---|---|---|
| `SHPI` header + 8-byte directory | **VERIFIED** | 321 archives (5 loose `.FSH` + 316 decompressed `.QFS`); `numEntries*8+16 <= fileSize`; `dirId == "GIMX"` in all 321 |
| Entry header (16 B) and attachment chaining via `code >> 8` | **VERIFIED** | for `FTYL`, `code=0x10107B` → attachment at +0x1010 = 16 + 64*64; the chain terminates exactly at the next directory entry |
| Palettes are attachments only | **VERIFIED** | 0 of 7 267 directory entries use a palette format id |
| Palette attachment (`0x2D` ARGB1555, 256 colours) | **VERIFIED** | gap between consecutive indexed entries == `16 + w*h + 528` for 139/139 measured 32×32/64×64 entries; `FTYL` palette decodes to 256 colours and the sprite renders correctly |
| Pixel formats `0x78`, `0x7B`, `0x7D`, `0x7E`, `0x7F` | **VERIFIED** | 7 060 bitmap entries (of 7 267) decoded without exception; `FTD1` (foliage) and the `B911` wallpaper render as recognisable images |
| No DXT/compressed formats | **VERIFIED (absent)** | format-id census over all 7 267 entries contains only the five bitmap ids above, plus zero palette ids |
| Mipmaps | **VERIFIED (absent)** | `next_offset == 16 + w*h*bpp/8` for 4 675/4 998 entries that have an attachment (remainder differ by 1–6 bytes of alignment); the attachment starts immediately after the base level, leaving no room for a mip chain. `misc[3]` is *not* a mip count |
| Alpha channel semantics | **VERIFIED** for `0x7D/0x7E`; INFERRED for indexed | ARGB32/ARGB1555 read alpha directly; indexed entries rely on palette index 0 or a separate alpha attachment, not proven |
| `dash.fsh` inside car VIVs | **VERIFIED** | parses as a normal `SHPI` archive |
| `mhwa` payload of `VIDWALL\F563.QFS` | **UNKNOWN** | decompresses (406 940 B) to `6D 68 77 61 6E 68 00` = `"mhwanh\0"`, then floats (4.5, 4.28) and a texture-like stream; not `SHPI`; 1 file |

## Track data

| Format | Confidence | Evidence |
|---|---|---|
| Polygon chunk roles (UK) | **PARTIAL** | chunk 2 overlaps chunk 4 (z-fighting brown/grey patches), default renderer skips 2 and 6; `[3213,385,5658,622,10852,1153,1323,2054,222,1611,0]`; chunk 6 = horizon (bit 11, HZ/MSC2), chunk 7 = foliage/fences (`FTS*`/`FENC`/`BRD*`), chunk 5 = trees/props (`FTY1`/`TRK4`), chunk 4 = road/terrain (`ZR*` asphalt + `TUB1`). `NFS4_TRACK_CHUNKS=0,2,4,7,9` filters for debugging. |
| `TR.FRD` overall layout | **VERIFIED** | 29/29 files parse to **exact EOF, 0 trailing bytes** (`frd.py`) |
| 28-byte file header + `nBlocks-1` + `numVRoad` | **VERIFIED** | `((numVRoad+7)/8) == nBlocks` holds in all 29 files (NFS4 discriminator) |
| `VRoadBlock` = 84 B | **VERIFIED** | first block header lands at `36 + numVRoad*84` exactly in all 29 files; `leftWall == rightWall == 4.5` |
| `TrkBlockHeader` = 1512 B and every field offset | **VERIFIED** | block headers are 1512 B apart for all 105 UK blocks; `ptCentre/ptMin/ptMax` are plausible world coordinates and bracket the block's vertices |
| `stale heap pointers` in `unknown1/unknown2` | **VERIFIED** | values like `0x01D0AB50` exceed file size and repeat; identical class of value appears in `XObjHeader.unknown3` |
| `Polygon` = **13 B**, quads via duplicated index | **VERIFIED** | 304 polygons end exactly at `241364` where the next `XObjHeader` begins; 43 751 triangles decode; texture ids ≤ 161 < 169 FSH entries |
| `texture & 0x7FF` = FSH index; bit 11 = horizon chunk | **PARTIAL** | Chunk **6** contains exactly the 1 323 bit-11 polygons of UK and no other polygons; their low bits are 5/6/7/9 → `HZ06..HZ09`/`MSC2` 1×1 colour swatches. These are **horizon/sky-strip** polygons (not road lanes); drawing them as world geometry produced the earlier giant green triangle. Renderer skips chunk 6 and uses `TR.INI` sky instead; exact strip composition still open. |
| `texflags` bit meanings | INFERRED | values `{0,4,8,12,16,128,144,256,272,32768}` observed; bit assignments taken from `LibOpenNFS/NFS4/PC/Common.h`, not proven by rendering |
| `XObjHeader` = 52 B, `nPolygons` at **+44** | **VERIFIED** | +44 yields a self-consistent walk; +40 is a heap pointer and makes the walk overrun by GB |
| Object body sizes (static / animated / special) | **VERIFIED** for static; INFERRED for 3 and 6 | all 444 UK objects parse; `UK` happens to contain no type-3/6 objects in the blocks, so their prefixes are untested on real data |
| Track UV mapping | **INFERRED** | no UV data exists in the file; the exporter uses dominant-axis planar projection. The real mapping is baked into the D3D road draw path |
| `TR.CAM` = `u32 count` + `count*68` | **VERIFIED** | 19/19 files satisfy `(size-4) == count*68` |
| `CAN` camera animation = 8 B + `animLength*20` | **VERIFIED** | 152/152 files satisfy `size == filesize == 8 + animLength*20` |
| `HEIGHTS.SIM` = `numVRoad` f32 | **VERIFIED** | 19/19 `size == numVRoad*4` (839*4 = 3 356 for UK) |
| `SPD*.BIN` = `(n+1)/2` packed + `n` lanes + `n*4` floats | **VERIFIED** | 39/39 files satisfy the identity with `n = numVRoad` |
| `TR.INI` / `TRN.INI` semantics | **VERIFIED (text)**; INFERRED (unit meanings) | plain CRLF INI, sections `[strip]/[clouds]/[fog]/[weather]/[light]`; key names self-describing |
| `TR.VIS` portal graph | INFERRED | only `FRANCE` ships it; text format `#<block>` + `Nd/Nh` list; no consumer implemented |

## Car data

| Format | Confidence | Evidence |
|---|---|---|
| `FCE` 8248-byte header + table layout | **VERIFIED** | B911, FF50, P911, KNOC and all 10 GAMEART props parse; table sum equals `nVertices`/`nTriangles` when clamped to `nParts` |
| `FCE` triangle = 56 B with `pad[6] == 0xFF00` | **VERIFIED** | 1 818/1 818 B911 triangles have all six pad words = `0xFF00`; UVs are plausible in `[0,1]` |
| `partFirstVertIndices` offsets + local indices | **VERIFIED** | render produces a correct 911 silhouette; `dummyCoords` match wheel/light positions |
| Stale part entries beyond `nParts` | **VERIFIED** | B911 `nParts=20` but entries 20–23 are non-zero (4 verts / 2 tris each) |
| Car texture = 256×256×32 uncompressed TGA | **VERIFIED** | TGA header `type=2, bpp=32, desc=0x08`; `18 + 256*256*4 + 26 = 262 188` |
| `carp.txt` entry ids | **VERIFIED (text)** | `(N)` numbering matches `CarpEntry` enum; B911 serial 42, mass 1275 |
| `fedata.<lang>` field offsets | **VERIFIED** | `"B911"` present at `0x03C8` |
| `IPSPCH*.VIV` `.pat` files | **UNKNOWN** | begin `"PT\0\x02"` + `u32 40`, then a PT property block; `bkcop0.pat` carries `0x83=9` (MicroTalk codec), `0x85=34291` frames, `0x88=40` data offset, yet the names encode 11 paint colours × 4, and per-colour file sizes differ — consistent with compressed audio, not with a fixed-size texture. Not resolved |
| Car LODs | **UNKNOWN** | no LOD table found in `FCE`; variant meshes are whole separate files (`car1.fce`…), and there is no verified runtime switch |

## Text / UI

| Format | Confidence | Evidence |
|---|---|---|
| `TEXT.<lang>` = `u32 offset[]`; `offset[0]` is the table length | **VERIFIED** | all 8 languages: `offset[0] == 9452` -> 2 363 strings, strictly monotonic, `offset[-1] == filesize-1`; `TEXT.ENG` strings: `BAD TEXT INDEX 0`, `Suspension`, `Disconnect` |
| Character encoding of `TEXT.*` | **VERIFIED** (single-byte, Latin-1/CP1252) | `TEXT.GER` string 1 = `Aufhängung` (`0xE4` = `a-diaeresis`), `TEXT.ITA` = `Sospensioni  `, `TEXT.SWE` = `Fjädring`; no multi-byte sequences anywhere |
| `MENUS\*.MNU` | **VERIFIED (text)** | CRLF INI with `[title]/[button]/[image]/[vidwall]` |
| `GAMEART\*.POS` | **VERIFIED (text)** | named HUD rects in normalised coords |
| `FFN` (`FNTF`) fonts | **VERIFIED (640/ARIAL)** | `FNTF` + atlas header `0x7A` + 224 glyph records (11 B each) + 4bpp atlas; `nfs4-assets::ffn` renders `LAP 1/2 120` correctly, `ffn-text` tool; 320.FFN header variant still unsupported |
| `.FCE` "font" claim | **DISPROVED** | the 10 loose `.FCE` are 3D prop meshes (they carry vertex/normal/triangle tables); fonts are `.FFN` |
| `TEXT\*.CDB` (`CIRCDEF`, `TIERDEF`) | **UNKNOWN** | `u32 4` / `u32 2` then fixed-size records; not decoded |
| `TEXT\MAM.DAT` / `MAN.DAT` | **UNKNOWN** | 109/132 B, mixed text; not decoded |

## Props / `.ART`

| Format | Confidence | Evidence |
|---|---|---|
| `.ART` = repeated `{u32 w, u32 h, BGRA8[w*h]}` | **VERIFIED** | 10/10 files decompose with **zero leftover** (`CONE`: 1×1 + 16×16 = 1 044 B; `MEDIAN`: 64×26 + 64×4 + 64×4 = 8 728 B) |
| `.ART` ↔ `.FCE` `nArts` correspondence | **VERIFIED** | `CONE.FCE` `nArts=2` and `CONE.ART` has 2 images; `COP0.FCE` `nArts=8`, `COP0.ART` has 8 |
| `.ART` -> which mesh part uses which image | INFERRED | assumed 1:1 in directory order; not enforced by any id in the data |

## Audio

| Format | Confidence | Evidence |
|---|---|---|
| `BNK` header (`BNKl`, version 2/4, slot table at 12/20) | **VERIFIED** | 282/282 banks parse; 7 175 slot variants; versions 2 (37 banks) and 4 (245) both occur, 5 does not |
| `PT` property stream (codes/lengths/extended length) | **VERIFIED** | parses in all banks; required fields (`0x83/0x84/0x85/0x88`) present in every filled slot |
| codec ids: 0 PCM, 7 EA ADPCM, 9 MicroTalk | **VERIFIED** | census 5 424 / 1 462 / 289 |
| EA ADPCM (codec 7) decode | **VERIFIED** | Rust `nfs4-assets::audio` output is byte-identical to the Python reference for BNK slots and `GAME1.ASF` (3 975 956 stereo frames, 180.3 s) |
| MicroTalk (codec 9) decode | **UNKNOWN** | not implemented; requires the `utkdec` MicroTalk/TQI decoder (5 424 slots — the majority of the slot count, all speech) |
| `ASF`/`SCHl` chunk stream | **VERIFIED (Rust)** | `nfs4-assets::audio::parse_asf` decodes `GAME1.ASF` to a WAV identical to the reference; 23/23 files: `SCHl`+`SCDl`+`SCEl`, `frames` total matches the header `sampleFrames`, `SCEl` reached exactly at EOF |
| `ASF` `SCCl` chunk | **VERIFIED** | `SCCl` value == number of `SCDl` chunks (CREDITS: 2202; GAME1: 2705), and the sum of `SCDl` frame counts == the header `sampleFrames` in 8/8 files checked |
| `MAD` movie container | **UNKNOWN (magic only)** | `MADk` + `u32` header fields; payload is bit-packed video+audio; 80 files, no decoder |
| `.LTB`/`.CTB` (`CRDl`) engine tables | **UNKNOWN (magic only)** | `CRDl`, `u16 2`, `u16 100`; parameter tables for `careng.bnk` |
| `eacsnd.dll` role | INFERRED | the game's audio I/O and codec library (BNK/ASF/MAD); no import-table analysis performed in this pass |

## Highest-value remaining unknowns, in priority order

1. **MicroTalk (codec 9)** — the majority of `BNK` slot variants are speech in
   this codec. Only a decoder port (utkdec / TQI) unblocks speech audio.
2. **Track UV mapping** — everything needed for a correct looking track render
   except UVs; requires reading the D3D draw code in `nfs4.exe`.
3. **AI path/spline semantics** — the `VRoadBlock` geometry and `SPD*.BIN`
   tables are byte-exact, but how the AI consumes `leftWall/rightWall`, the
   speed nibbles and the lane bytes is not established.
4. **Collision** — no `COL` file exists; collision is derived from
   `POLYVROADDATA`/`RefExtraObject.collision`/`special` object boxes. The exact
   tests the engine performs are unknown.
5. **`RACENET.QFS`, `F563.QFS` payload, `.pat` files, `MAD` video** — small or
   cosmetic; can stay unimplemented.
6. **`TEXT.*.CDB` career tables** — needed for career-mode parity only.

## BNK codec 9 / EA MicroTalk（182 轮：VERIFIED）

- 帧长 432 个单声道样本；12 阶 LPC（RELP / multipulse 激励），LSB-first 位流；
- 头部：reduced_bandwidth(1) + base_thre(4) + base_gain(4) + base_mult(6)；
- 每帧：12 个反射系数增量（6/6/6/6/5×8 bit）→ 4 个子帧（pitch lag 8、pitch value 4、
  gain index 6）；
- 实现：`nfs4_assets::microtalk`（独立 Rust 移植，算法参考公开 UTK 说明与 vgmstream
  `utkdec.c`，ISC）；
- 验证：`C1TLOC12.BNK` 头 frames=29,269 → 解码 29,269 样本（22,050 Hz）；
  频谱质心 2.2 kHz、92.5% 能量 <4 kHz、DC≈0、ZCR 0.15（语音特征）；
- 覆盖率：全部 BNK 中 codec 9 占 5,424 / 6,998 条（另 codec 7 1,285、codec 0 289）。

## BNK 全量解码（183 轮：VERIFIED）

`nfs4-tools bnk-stats E:/NFS4/DATA/AUDIO`：

| 项 | 值 |
|---|---|
| BNK 文件 | 218 |
| 解码变体 | **6,998 / 6,998 成功（0 失败）** |
| 总样本 | 219,880,565 |
| codec 覆盖 | 0: 289、7: 1,285、9: 5,424 |

说明 BNK/EA ADPCM/MicroTalk 三条解码路径对整份零售数据均可读。

### 待查：部分赛道的贴图索引映射错误（第 381 轮发现）

**现象**：`COUNTRY` 赛道渲染出巨大的橙色字母贴图（`build/country_grid.png`）。

**证据链**：

1. `NFS4_TEX_SUMMARY` 显示 COUNTRY 的路面用了贴图名 `0074`（27 787 三角形），
   而 `track-obj` 导出的 `0074` 是 **16×16 的橙色字母图块**（`build/ctex3.png`）；
2. COUNTRY 的 FSH 名称是**纯数字**（`0000 0001 0002 …`，且含重复如 `0011 0011`），
   与 HILLS 的语义名（`WEL4`、`TRE1`…）不同；
3. 名称与索引**不对应**：索引 116 的名字是 `0104`；
4. `nfs4-tools fsh-png` 对 COUNTRY 的 `TR0.QFS` 报"路径不存在"（UK/HILLS 正常）。

**推断**：FRD 的贴图字段在这类赛道上可能不是"FSH 目录序号"，或者 FSH 目录项
需要按另一种顺序解释（名称表与偏移表可能不是同序成对）。**置信度：INFERRED**。

**影响**：所有依赖贴图名的统计（如"哪些赛道有树"）对这类赛道不可信；
参考图赛道识别必须先解决它。

**下一步**：用 IDA 看 `nfs4.exe` 里 FRD 多边形 texture 字段到 FSH 索引的换算
（4.50 版对应的绘制路径），或在原版游戏里用 RenderDoc 抓一帧 COUNTRY 核对实际采样到的图块。
