# NFS4 THRASH graphics-driver ABI

Status: research report, 2026-12-11.
Target: *Need for Speed: High Stakes* (NFS4 4.1.0.0, `nfs4.exe` 1,984,512 bytes, PE32 Watcom,
`E:\NFS4\nfs4.exe`, SHA-256 `17a0f96c…b762980`), and the Vulkan driver `drivers\vulkan\vulkana.dll`
(SHA-256 `9c5afe8f…f72be9f`).

This document describes the ABI a replacement renderer must expose to the **retail nfs4.exe**.
It separates what the executable actually resolves from what the wider THRASH family exports
(the DX6/DX7 module superset used by NFS3/NFS4 mods and by AZHS).

## Evidence and conventions

Primary evidence, in order of strength:

| Source | What it proves |
|---|---|
| `nfs4.exe` string block 0x5AA4C0–0x5AA770 | the 33 decorated names the game can resolve |
| `nfs4.exe` loader `0x55A580` (pseudocode `tools/research/out/nfs4_loader/pseudocode/0055A580_sub_55A580.c`) | `LoadLibraryA`/`GetProcAddress` pattern, 33 lookups, `setstate(31,104)`, descriptor check |
| `nfs4.exe` config loader `0x504BDC` (pseudocode `…/00504BDC_sub_504BDC.c`) | `thrash.ini` discovery and keys |
| `vulkana.dll` export table (RVA/ordinal/`@N`), `tools/research/vulkana_exports.json` | all 48 exports and stdcall byte counts |
| `AZHS/Source/R.DirectX.7.0.A/Renderer.Module.Watcom.def:4-45` | 45-name DX7 module surface |
| `AZHS/Source/AZX/RendererModule.Import.hxx:78-144`, `…/RendererModule.Export.hxx:30-76` | C signatures and semantics |
| `AZHS/Source/R.DirectX.7.0.A/Module.cxx` | reference implementation of every DX7 entry point |
| `AZHS/Source/AZX/RendererModule.Basic.hxx` | descriptor, window-lock, state/format/blend enums |
| `NFS3/src/thrash/thrash.c`, `NFS3/src/thrash/gfx.h` | independent reimplementation of the same ABI; vertex/layout confirmation |
| `vulkana.dll` Hex-Rays output in `tools/research/out/vulkana_ida/pseudocode/` | what the existing Vulkan driver does |

RVAs below are virtual addresses (image base `0x400000` for `nfs4.exe`, `0x10000000` for
`vulkana.dll`). Arg byte counts come from the `@N` decoration embedded in the binary; `N/4` is
the number of 32-bit stack arguments. Names are **stdcall** and must be exported exactly,
including the leading underscore and the `@N` suffix.

## 1. How the game loads a renderer

### 1.1 `nfs4.ini` selects the driver directory

`nfs4.ini`:

```ini
[NFS4]
ThrashDriver=vulkan
```

`nfs4.exe` reads `[NFS4] ThrashDriver` (`0x504BDC`, default string `"dx6"` at `0x59A780`,
key at `0x59A770`) and builds:

```
<directory of nfs4.exe>\drivers\<ThrashDriver>\thrash.ini
```

It also calls `SetDllDirectoryA(<directory of nfs4.exe>\drivers\<ThrashDriver>\)` before loading
the DLL (helper `0x566914` resolves `KERNEL32!SetDllDirectoryA` at `0x59A820`; disassembly of
`0x504D5A-0x504D7D`). This is why a driver may load sibling DLLs/shaders without a full path.

The game then reads `thrash.ini` (same file) in `[THRASH]`:

| Key | Meaning | Evidence |
|---|---|---|
| `File=` | DLL file name, e.g. `vulkana.dll` | `GetPrivateProfileStringA("THRASH","File",…)` at `0x504D34-0x504D53` |
| `Type=` | driver family; first character `d`→8, `v`→4, `s`→1, else 0 | `0x504C52-0x504C9A` |
| `FogSupport=` | integer, stored at `0x8287D4` | `0x504CA2-0x504CC0` |
| `DirectDrawLagFix=` | integer; if non-zero calls the DDRAW compat helper `0x504B70` | `0x504CC5-0x504CE0` |
| `[ENV]` | every `name=value` is passed to `SetEnvironmentVariableA` | `0x504CE5-0x504D2C` |

A classic D3D installation uses `ThrashDriver=d3da` and a file named `d3da.dll`:

```ini
; thrash.ini in the drivers\d3da directory
[THRASH]
File=d3da.dll
Type=d3d
```

The shipped Vulkan installation uses `ThrashDriver=vulkan` and
`drivers\vulkan\thrash.ini` with `File=vulkana.dll`, `Type=d3d`. If `[NFS4] ThrashDriver`
is absent the game falls back to `dx6`, which is not present in the reference installation.

The `File` value is appended to the driver directory; the resulting full path
(`<exe>\drivers\<ThrashDriver>\<File>`) is stored at `0x82879C` and used by the loader.

### 1.2 `THRASH_DRIVERNAME` override

Function `0x55A9A0` is the entry used by the renderer init:

```
if (name[0] == '!') use name+1
else if (getenv("THRASH_DRIVERNAME")) use that value
else use the path built above
```

It then calls the loader (and frees the previous module first). String `THRASH_DRIVERNAME` is at
`0x5AA788`. This gives a supported, environment-only override for experiments; it does not modify
the installation.

### 1.3 DLL load and symbol binding

Loader `0x55A580`:

```c
h = LoadLibraryA(name);
if (!h) { sprintf(buf, "%sa", name); h = LoadLibraryA(buf); }   /* e.g. d3da -> d3daa */
if (!h) return 0;
p_about        = GetProcAddress(h, "_THRASH_about@0");
...
p_writerect    = GetProcAddress(h, "_THRASH_writerect@20");
if (p_setstate) p_setstate(31, 104);       /* RENDERER_MODULE_STATE_SELECT_VERSION */
desc = p_about ? p_about() : NULL;
if (desc && (desc->Signature == 0x33444658 || desc->Signature == 0x33444632))
    g_is_3dfx = 1;                          /* integer compare; AZHS names these SIGNATURE_3DFX / SIGNATURE_3DF2 */
return 1;
```

Evidence: `0x55A580-0x55A8xx`; pseudocode `0055A580_sub_55A580.c`; signature literals
`0x55A7xx` (decimal 860112472 / 860112434). A non-3DFX signature is **not** a hard failure:
the loader still returns success, it only leaves the 3dfx flag clear. This matters because a D3D
or Vulkan driver legitimately reports a `D3Dx` signature.

The fallback `"%sa"` is literal: a name with no extension such as `d3da` becomes `d3daa`
(observed in the disassembly at `0x55A5E0-0x55A600`). Real installations use a full file name
with `.dll`.

### 1.4 The 33 names retail nfs4.exe resolves

In loader order (all are present as literals at `0x5AA4C0-0x5AA770` and have exactly one xref,
from `0x55A580`):

| # | Decorated name | # | Decorated name |
|---:|---|---:|---|
| 1 | `_THRASH_about@0` | 18 | `_THRASH_is@0` |
| 2 | `_THRASH_clearwindow@0` | 19 | `_THRASH_lockwindow@0` |
| 3 | `_THRASH_clip@16` | 20 | `_THRASH_pageflip@0` |
| 4 | `_THRASH_drawline@8` | 21 | `_THRASH_readrect@20` |
| 5 | `_THRASH_drawlinemesh@12` | 22 | `_THRASH_restore@0` |
| 6 | `_THRASH_drawlinestrip@8` | 23 | `_THRASH_selectdisplay@4` |
| 7 | `_THRASH_drawpoint@4` | 24 | `_THRASH_setstate@8` |
| 8 | `_THRASH_drawpointstrip@8` | 25 | `_THRASH_settexture@4` |
| 9 | `_THRASH_drawpointmesh@12` | 26 | `_THRASH_setvideomode@12` |
| 10 | `_THRASH_drawquad@16` | 27 | `_THRASH_sync@4` |
| 11 | `_THRASH_drawquadmesh@12` | 28 | `_THRASH_talloc@20` |
| 12 | `_THRASH_drawtri@12` | 29 | `_THRASH_treset@0` |
| 13 | `_THRASH_drawtrifan@8` | 30 | `_THRASH_tupdate@12` |
| 14 | `_THRASH_drawtrimesh@12` | 31 | `_THRASH_unlockwindow@4` |
| 15 | `_THRASH_drawtristrip@8` | 32 | `_THRASH_window@4` |
| 16 | `_THRASH_flushwindow@0` | 33 | `_THRASH_writerect@20` |
| 17 | `_THRASH_init@0` | | |

Retail NFS4 does **not** resolve `idle`, the indexed `@12` strip/fan entry points, sprites,
window creation, `getstate`, `getwindowtexture`, `tfree`, `tupdaterect`, or the `@24`
read/write variants. They still belong to the wider ABI and are used by other builds/mods.

## 2. Calling convention and base types

- All THRASH entry points are **stdcall**: callee pops arguments; the export name carries the
  byte count (`_THRASH_name@N`). Return values are 32-bit (`u32`/pointer); `void` functions
  still return a value in EAX in practice and callers ignore it.
- `BOOL`/success is `1` (`TRUE`), failure is `0` (`FALSE`). Many draw entry points are `void`.
- Pointer/handle values are 32-bit opaque values. **The game-side headers treat a texture
  handle as opaque.** AZHS only forward-declares `Renderer::RendererTexture` on the game side
  (`AZHS/Source/AZX/Renderer.Basic.hxx:67`) and the existing Vulkan driver returns small
  integers 1,2,3… from `_THRASH_talloc@20`. A Rust backend may therefore use an opaque
  `u32`/`usize` handle instead of a real struct pointer.
- `RendererModuleWindowLock*` is the exception: the game reads its fields directly (see §4.2).

## 3. Renderer descriptor (`_THRASH_about@0`)

`_THRASH_about@0` returns a pointer to a static descriptor. NFS4 requests version 104 via
`setstate(31,104)` before calling it; the reference DX7 driver reports 107, the DX6 driver 104.
`vulkana.dll` reports 115 with a 208-byte descriptor (see its doc).

### 3.1 Layout (208 bytes, `RendererModuleDescriptor2`)

Offsets are from `AZHS/Source/AZX/RendererModule.Basic.hxx:754-835`; observed `vulkana.dll`
values are from `_THRASH_about@0` at RVA `0x1DDB0`.

| Off | Type | Field | vulkana value | Notes |
|---:|---|---|---:|---|
| 0x00 | u32 | Signature | `0x44334438` | AZHS calls this `SIGNATURE_D3D8`; game accepts any value (3DFX/3DF2 only set a flag) |
| 0x04 | i32 | Size | 208 | must cover through `DeviceName` |
| 0x08 | u32 | Version | 115 | NFS4 sets 104; DX7 reference 107 |
| 0x0C | u32 | Caps | `0x121` | `0x1` line width, `0x20` windowed, `0x100` unknown |
| 0x10 | u32 | MinimumTextureWidth | 8 | |
| 0x14 | u32 | MaximumTextureWidth | 8192 | |
| 0x18 | u32 | MultipleTextureWidth | 1 | |
| 0x1C | u32 | MinimumTextureHeight | 8 | |
| 0x20 | u32 | MaximumTextureHeight | 8192 | |
| 0x24 | u32 | MultipleTextureHeight | 1 | |
| 0x28 | u32 | ClipAlign | 0 | |
| 0x2C | u32 | ActiveTextureFormatStatesCount | 34 | indices 0..33 |
| 0x30 | `s32*` | TextureFormatStates | → 34×u32 all 1 | per-format support flag |
| 0x34 | u32 | ActiveUnknownValuesCount | 10 | |
| 0x38 | `s32*` | UnknownValues | → 10×u32 all 1 | |
| 0x3C | u32 | Capabilities.Count | 44 | video-mode entries |
| 0x40 | ptr | Capabilities.Capabilities | → 44×40 bytes | mode table, see §3.2 |
| 0x44 | u32 | MaximumSimultaneousTextures | 8 | |
| 0x48 | i32 | Unk7 | 0 | |
| 0x4C | char[32] | Name | `"DX8 "` | driver name |
| 0x6C | u32 | SubType | 0 | |
| 0x70 | u32 | MemorySize | `0x40000000` | observed; 1 GiB |
| 0x74 | u32 | MemoryType | 0 | |
| 0x78 | `const char*` | Author | `0x40000000` | observed sentinel; game never dereferences it |
| 0x7C | u32 | DXV | 8 | DirectX version |
| 0x80 | char[80] | DeviceName | zero | DX7 descriptor extension |

For a Rust Vulkan backend, fill offsets 0x00–0x7C, set `Size=208`, and leave 0x80+ zero. Report
`Version=104` (retail NFS4 asks for it) or 107; `DXV=7`/`8` is informational.

`Caps` bits (`AZHS/Source/AZX/RendererModule.Basic.hxx:502-510`):

```
0x001 LINE_WIDTH   0x002 TEXTURE_SQUARE   0x004 TEXTURE_WIDTH_POW2
0x008 TEXTURE_HEIGHT_POW2   0x010 SOFTWARE   0x020 WINDOWED
0x040 GLOBAL_CUT   0x080 TRILINEAR_PASS   0x100 UNKNOWN
```

### 3.2 Capabilities array = video modes

Each entry is 40 bytes (`RendererModuleDescriptorDeviceCapabilities`,
`AZHS/Source/AZX/RendererModule.Basic.hxx:738-751`):

```c
struct Mode {
    u32 Width, Height, Bits, Format;  /* Renderer pixel format, §6.1 */
    u32 IsActive;                     /* 1 = selectable */
    u32 Unk03, Unk04, Unk05, Unk06, Unk07;
};
```

`_THRASH_setvideomode@12(mode, …)` indexes this array directly, so **mode numbers are indices**
(0 is normally unused). `vulkana.dll` advertises 44 entries; its populated ones are:

| mode | size | bpp | fmt | mode | size | bpp | fmt |
|---:|---|---:|---:|---:|---|---:|---:|
| 1 | 640×480 | 32 | 6 | 21 | 640×480 | 16 | 4 |
| 2 | 800×600 | 32 | 6 | 22 | 800×600 | 16 | 4 |
| 3 | 1024×768 | 32 | 6 | 23 | 1024×768 | 16 | 4 |
| 4 | 1280×720 | 32 | 6 | 24 | 1280×720 | 16 | 4 |
| 5 | 1280×960 | 32 | 6 | 25 | 1280×960 | 16 | 4 |
| 6 | 1280×1024 | 32 | 6 | 26 | 1280×1024 | 16 | 4 |
| 7 | 1366×768 | 32 | 6 | 27 | 1366×768 | 16 | 4 |
| 8 | 1600×900 | 32 | 6 | 28 | 1600×900 | 16 | 4 |
| 9 | 1600×1200 | 32 | 6 | 29 | 1600×1200 | 16 | 4 |
| 10 | 1920×1080 | 32 | 6 | 30 | 1920×1080 | 16 | 4 |
| 11 | 1920×1200 | 32 | 6 | 31 | 1920×1200 | 16 | 4 |
| 12 | 1920×1440 | 32 | 6 | 32 | 1920×1440 | 16 | 4 |
| 13 | 2560×1080 | 32 | 6 | 33 | 2560×1080 | 16 | 4 |
| 14 | 2560×1440 | 32 | 6 | 34 | 2560×1440 | 16 | 4 |
| 15 | 2560×1600 | 32 | 6 | 35 | 2560×1600 | 16 | 4 |
| 16 | 3440×1440 | 32 | 6 | 36 | 3440×1440 | 16 | 4 |
| 17 | 3456×2160 | 32 | 6 | 37 | 3456×2160 | 16 | 4 |
| 18 | 3840×2160 | 32 | 6 | 38 | 3840×2160 | 16 | 4 |
| 19 | 5120×2880 | 32 | 6 | 39 | 5120×2880 | 16 | 4 |
| 20 | 7680×4320 | 32 | 6 | 40 | 7680×4320 | 16 | 4 |
| 41 | 3840×1080 | 32 | 6 | 43 | 3840×1080 | 16 | 4 |
| 42 | 5120×1440 | 32 | 6 | | | | |

Unk03/04/05 are `3/2/0` for every entry. Mode 0 is all zero. A minimal backend only needs modes
1 (640×480, frontend) and one race mode; the retail game stores the chosen index in `config.dat`
and calls `setvideomode` at race start.

## 4. Window / surface model

### 4.1 Window indices

The DX7 reference uses indices 0–8 as built-in surfaces and 9+ as user windows
(`MAX_WINDOW_COUNT=65536`, `WINDOW_OFFSET=8`, `AZHS/Source/R.DirectX.7.0.A/Renderer.hxx:70,72`):

| index | meaning |
|---:|---|
| 0 | primary/front buffer; `SelectGameWindow(0)` sets the render target to NULL and returns FALSE in the reference |
| 1 | back buffer (default render target) |
| 2 | second back / active surface (renderer-specific) |
| 3, 5 | special-cased in the DX7 driver |
| 2..8 | built-in surfaces |
| 9+ | `_THRASH_createwindow@16` result (`State.Window.Count + 8`) |

`_THRASH_window@4` selects the current window. `_THRASH_createwindow@16(width,height,format,options)`
allocates an off-screen render target and returns its index, or 0 on failure.
`_THRASH_destroywindow@4(index)` releases it (index must be > 8).
`_THRASH_getwindowtexture@4(index)` returns the window's texture handle.

The existing `vulkana.dll` does not implement user windows: `createwindow`/`destroywindow` return 1,
`getwindowtexture` returns 1, `window` only records the id. Retail NFS4 never calls them, so this
is sufficient for the game.

### 4.2 Lock descriptor

`_THRASH_lockwindow@0` returns a pointer to:

```c
struct RendererModuleWindowLock {   /* 20 bytes; DX6 build has an extra RECT at +20 (36 bytes) */
    void* Data;      /* +0  top-left of mapped surface */
    u32   Stride;    /* +4  bytes per row */
    s32   Format;    /* +8  Renderer pixel format (§6.1) */
    u32   Width;     /* +12 pixels */
    u32   Height;    /* +16 pixels */
    /* RECT Rect;    +20 DX6 only */
};
```

Reference implementation `AZHS/Source/AZX/RendererModule.Basic.hxx:547-563` and
`R.DirectX.7.0.A/Module.cxx:454-527`. `unlockwindow` receives the same pointer (the reference
ignores the argument and unlocks the stored surface).

Semantics:

- `lockwindow` makes the current window's pixels accessible through `Data`, with `Stride`,
  `Format`, `Width`, `Height`. The reference locks the DirectDraw surface and reads the pixel
  format; in windowed mode it offsets `Data` to the client rect.
- `_THRASH_readrect@20(x,y,w,h,pixels)` copies `h` rows of `w * bpp` from
  `Data + Stride*(y+row) + bpp*x` into tightly packed `pixels`, then unlocks.
- `_THRASH_writerect@20(x,y,w,h,pixels)` is the inverse, then unlocks.
- `_THRASH_readrect@24` / `_THRASH_writerect@24` add a sixth `stride` argument (bytes per row of
  the game buffer). **Inferred**: the `@24` name fixes the 6th dword; the `@20` forms use a
  tight `w*bpp` row, so the only useful extra parameter is a destination/source pitch.
- `_THRASH_sync@4(type)`: `type==0` unlocks a write lock; `type==2` waits for VBLANK.
  The reference returns `RENDERER_MODULE_FAILURE` (0) even after doing the work
  (`Module.cxx:2541-2552`); callers treat it as a hint, not a status.
- `_THRASH_pageflip@0` presents the back buffer; `_THRASH_flushwindow@0` ends/flushes the
  current scene.

`vulkana.dll` uses a different but compatible model: `lockwindow` returns a static descriptor
whose `Data` points at a persistent 32-bit shadow buffer (`&unk_10095A50`), `Format=6`,
`Stride=width*4`, and `unlockwindow` is a no-op returning 1. `writerect@20` only logs and returns 1;
`readrect@20` performs an asynchronous GPU readback. See `THRASH_EXISTING_DRIVER.md`.

### 4.3 Viewport, clear, clip

- `_THRASH_clip@16(x0,y0,x1,y1)` sets the viewport/scissor. The reference stores
  `x0,y0,x1-x0,y1-y0`, sets D3D viewport minZ=0, maxZ=0.9999847, and returns 1.
- `_THRASH_clearwindow@0` clears the current clip rectangle with the material/background color
  (state 3) and the depth buffer, returns 1. It takes no arguments; it uses the last `clip`.
- `_THRASH_flushwindow@0` ends batching; return value is the scene-end result in the reference
  (0/1 depending on state).
- `_THRASH_pageflip@0` is `void` and presents.

## 5. Vertex format

NFS4 submits **pre-transformed, screen-space** vertices. The 32-byte format is `RVX`, identical in
layout to `RTLVX` (`AZHS/Source/AZX/Renderer.Basic.hxx:71-78`; the DX7 module casts `RVX*` to
`RTLVX*` throughout `Module.cxx`):

| Offset | Type | Field | Meaning |
|---:|---|---|---|
| +0 | f32 | x | screen x in pixels |
| +4 | f32 | y | screen y in pixels |
| +8 | f32 | z | depth 0..1 |
| +12 | f32 | rhw | 1/w |
| +16 | u32 | Color | diffuse, `0xAARRGGBB` (D3DCOLOR) |
| +20 | u32 | Specular | RGB specular; alpha carries the fog factor (`255` = no fog) |
| +24 | f32 | u | texture u |
| +28 | f32 | v | texture v |

Confirmation in the Vulkan driver: `drawquadmesh` multiplies indices by 32
(`shl eax,5` at RVA `0x1ECxx`), and `drawsprite` reads fields at +0,+4,+8,+12,+16,+24,+28.
NFS3's independent driver documents the same layout (`NFS3/src/thrash/gfx.h:9-16`).

`RTLVX2` (40 bytes) adds a second UV pair:

| Offset | Field |
|---:|---|
| +0..+20 | same as RVX |
| +24 | f32 u1 |
| +28 | f32 v1 |
| +32 | f32 u2 |
| +36 | f32 v2 |

State 42 selects the vertex type (`0`=RTLVX/32 bytes, `1`=RTLVX2/40 bytes); state 70 selects
index size (1, 2, 4 or 8 bytes). The reference defaults to index size 4 and vertex size 32.

**Color packing:** `0xAARRGGBB` as a little-endian word, i.e. memory bytes `B,G,R,A`. Upload
vertex buffers as `VK_FORMAT_B8G8R8A8_UNORM` for the color attribute, or swizzle in the shader.
The alpha byte is the diffuse alpha used by alpha test/blend; the specular alpha is fog.

## 6. Textures

### 6.1 Pixel formats (`Renderer.Basic.hxx:27-58`)

| # | Name | # | Name | # | Name |
|---:|---|---:|---|---:|---|
| 0 | NONE | 12 | DXT1 | 23 | A8 |
| 1 | 1 | 13 | DXT3 | 25 | L8 |
| 2 | P8 (paletted) | 14 | DXT5 | 26 | A8L8 |
| 3 | R5G5B5 | 16 | V8U8 | 27 | D16 |
| 4 | R5G6B5 | 18 | BUMPDUDV_1 | 28 | D24S8 |
| 5 | R8G8B8 | 19 | BUMPDUDV_2 | 29 | D16L |
| 6 | A8R8G8B8 | 20 | BUMPDUDV_3 | 30 | D32 |
| 7 | A4R4G4B4 | 21 | (unused) | 31 | D15S1 |

> 零售 `sub_10031E10` 的上传转换：format 3/5 使用 bit15 作为 alpha（A1R5G5B5）；
> format 7 的高 4 位 nibble 复制为 alpha（A4R4G4B4）。表中 3 写作 R5G5B5、
> 7 写作 R4G4B4 是历史命名，实际 alpha 以上述转换与源码为准。
| 8 | A4L4 | 22 | (unused) | 32 | D24X8 |
| 9 | A8P8 | | | 33 | D24X4S4 |
| 10 | YUV2 | | | | |
| 11 | A1R5G5B5 | | | | |

The game uses P8 (`2`), R5G6B5 (`4`), A8R8G8B8 (`6`), R4G4B4 (`7`) and DXT1/3/5 (`12-14`).
`A8R8G8B8` is `0xAARRGGBB` in a word, memory bytes `B,G,R,A` → `VK_FORMAT_B8G8R8A8_UNORM`.
`R5G6B5` → `VK_FORMAT_B5G6R5_UNORM_PACK16`. `A1R5G5B5`/`R5G5B5` → `B5G5R5A1_UNORM_PACK16`
(with/without alpha). `R4G4B4` → `B4G4R4A4_UNORM_PACK16`. `P8` needs an 8-bit palette
conversion or a `VK_FORMAT_R8_UINT` + palette texture.

### 6.2 Texture calls

| Export | Signature | Return |
|---|---|---|
| `_THRASH_talloc@20` | `(u32 width, u32 height, u32 format, BOOL palette, u32 state)` | opaque handle/pointer, 0 on failure |
| `_THRASH_tupdate@12` | `(handle tex, const u32* pixels, const u32* palette)` | handle on success, 0 on failure |
| `_THRASH_tfree@4` | `(handle tex)` | 1/0 |
| `_THRASH_treset@0` | `()` | 1/0 |
| `_THRASH_tupdaterect@36` | `(handle, const u32* pixels, const u32* palette, s32 x, s32 y, s32 w, s32 h, s32 size, s32 level)` | handle on success, 0 on failure |
| `_THRASH_settexture@4` | `(handle tex)` | 1/0 |

- `state` is a texture-location hint: 0 system memory, 1 local video memory, 2 non-local video
  memory (`RendererModule.Basic.hxx:71-73`).
- `palette=TRUE` means the pixels are 8-bit indices and `palette` in `tupdate` points at 256
  colors (32-bit words). `pixels` for non-paletted textures is tightly packed `width*height*bpp`.
- `tupdate` updates the whole texture. `tupdaterect` updates a sub-rectangle at mip `level`;
  `size` is the source row/size argument from the game (a byte/row size, not a Vulkan concept);
  treat it as the source pitch in bytes when non-zero, else `w*bpp`. **Inferred** from the name
  and AZHS signature; the reference passes it to `UpdateRendererTexture`.
- The retail game calls `talloc`/`tupdate` for level 0 only and does not generate mipmaps.
  `MipMapCount` is 1 in practice. The Vulkan driver can generate mips itself.
- `treset` is called on mode change and releases every texture. `settexture(NULL)` must clear
  the binding and return success.
- Texture handles are opaque. `vulkana.dll` returns 1,2,3… counters; the reference returns a
  `RendererTexture*`. Do not have the game dereference either.

## 7. State machine

### 7.1 Encoding and return convention

```c
u32 _THRASH_setstate(u32 state, void* value);  // value is a 32-bit word, not always a pointer
u32 _THRASH_getstate(u32 state);
```

- The low 16 bits are the state number; the high 16 bits are the texture stage for per-stage
  states (`MAKETEXTURESTAGEMASK(stage) = stage << 16`). The reference does
  `actual = state & 0xFFFF; stage = state >> 16`.
- `value` is an integer cast to `void*`; for floats the game passes the IEEE-754 bit pattern.
  In Rust, take `u32` and `f32::from_bits` where relevant.
- Success is 1, failure 0. The game probes capabilities by calling `setstate` and checking the
  result; returning 1 for an unimplemented feature can leave a menu option enabled but inert.
  Return 0 for states you do not implement (except where noted).
- `getstate` returns the cached value for texture-stage states; the reference returns 0 on
  unsupported states.

### 7.2 States the reference handles (and what a Vulkan backend must do)

This table is the actionable subset. Numbers are from `RendererModule.Basic.hxx:313-499`.
"Store" means keep the value for later draws; "ignore" means accept and return 1; "fail" means
return 0.

| # | Symbol | Value | Required action |
|---:|---|---|---|
| 1 | SELECT_TEXTURE | handle | bind texture; handle 0 = untextured |
| 2 | SELECT_CULL_STATE | 0 none, 1 CCW, 2 CW | set cull mode; 1/2 map to front-face/winding |
| 3 | SELECT_MATERIAL | `0xAARRGGBB` | clear/background color |
| 4 | SELECT_DEPTH_STATE | 0 off, 1 on, 2 W | depth test+write; W-buffer → fail on modern GPU |
| 5 | SELECT_DITHER_STATE | 0/1 | ignore (or enable dither) |
| 6 | SELECT_SHADE_STATE | 0 flat, 1 gouraud, 2 gouraud+specular | flat = white/constant color; specular = use alpha |
| 7 | SELECT_TEXTURE_FILTER_STATE | 0 point, 1 linear, 2 aniso | sampler min/mag filter |
| 8 | SELECT_MIP_MAP_LOD_BIAS_STATE | float bits | sampler LOD bias |
| 9 | SELECT_ANTI_ALIAS_STATE | 0/1 | MSAA; fail if unsupported |
| 10 | SELECT_ALPHA_BLEND_STATE | 0 off, 2 on | enable alpha blending; 1/3 → fail |
| 11 | SELECT_TEXTURE_MIP_FILTER_STATE | 0 none,1 point,2 point adv,3 linear | sampler mip filter |
| 12 | SELECT_CHROMATIC_COLOR | color | chroma key; fail (reference fails) |
| 13 | SELECT_TEXTURE_ADDRESS_STATE | 0 clamp,1 wrap,2 mirror | sampler address mode |
| 14 | SELECT_FOG_DENSITY | float bits or divisor | fog density; if small integer, `1/value` |
| 15 | SELECT_FOG_COLOR | `0x00RRGGBB` | fog color |
| 16 | SELECT_LINE_WIDTH | float | fail (no wide lines in Vulkan core) |
| 17 | SELECT_FLAT_FANS_STATE | 0/1 | fail (reference fails) |
| 18 | SELECT_WINDOW_MODE_STATE | BOOL | windowed/fullscreen bookkeeping |
| 19 | SELECT_LAMBDAS | `RendererModuleLambdaContainer*` | store callbacks; `Log` at +24 |
| 20 | SELECT_FOG_ALPHAS | `u8[64]` | build 256-entry fog LUT (reference maps 64→256) |
| 21 | SELECT_FOG_STATE | 0 off,1 vertex,2 linear,4 exp,8 exp2 | fog enable/mode |
| 22/23 | FOG_START/END | float bits | store; Vulkan computes fog in shader |
| 24 | SELECT_DEPTH_BIAS_STATE | float bits | depth bias = value * 1/32768 |
| 25 | SELECT_WINDOW | HWND | store game window; create/recreate surface |
| 26/27 | LOG/EXECUTE_LAMBDA | fn ptr | store |
| 28 | LOCK_WINDOW_LAMBDA | fn ptr | store |
| 29 | SELECT_WINDOW_LOCK_STATE | `RendererModuleWindowLock*` | store; tells the game lock layout |
| 30 | SELECT_LINE_VERTEX_SIZE | bytes | vertex stride for line expansion |
| 31 | SELECT_VERSION | 104 | store requested interface version |
| 32/33 | MEMORY_ALLOC/RELEASE_LAMBDA | fn ptr | optional |
| 35 | RESTORE_RENDERER_SURFACES | – | restore after device loss; return 1 |
| 36 | SELECT_ALPHA_TEST_STATE | 0 off, else ref | alpha test enable + ref |
| 38 | ACQUIRE_RENDERER_INSTANCE | `void**` | write backend instance or fail |
| 40 | SELECT_DEPTH_FUNCTION | 0..7 (D3DCMP) | depth compare op |
| 41 | TEXTURE_STAGE_BLEND | stage<<16 \| op | texture combine op (§7.3) |
| 42 | SELECT_VERTEX_TYPE | 0/1 | switch 32/40-byte vertex |
| 43 | SELECT_BACK_BUFFER_STATE | – | store |
| 44 | SELECT_PALETTE | palette ptr | store for P8 textures |
| 46 | SELECT_GAMMA_CONTROL_STATE | gamma | fail unless implemented |
| 47/48/52/53/54 | STENCIL_* | enums | implement or fail cleanly |
| 56 | SELECT_BLEND_STATE | 0..3 | blend factor preset (§7.4) |
| 57 | SELECT_DEPTH_BUFFER_WRITE_STATE | 0/1 | depth write mask |
| 58 | SELECT_DISPLAY_STATE | – | store |
| 59 | SELECT_GAME_WINDOW_INDEX | index | same as `_THRASH_window` |
| 60 | SELECT_TOGGLE_STATE | 0/1 | vsync |
| 63 | ACQUIRE_GUARD_BANDS | struct* | optional clip guard bands |
| 64 | SELCT_ALPHA_FUNCTION | 0..7 | alpha compare func |
| 65/66 | ADDRESS_U/V | 0..2 | per-axis sampler address |
| 67 | CLEAR_DEPTH | 0/1 | clear depth flag |
| 68 | TEXTURE_COORDINATE_INDEX | 0.. | UV set |
| 69 | WINDOW_MODE_ACTIVE | 0/1 | store |
| 70 | INDEX_SIZE | 1/2/4/8 | index element size |
| 71 | SELECT_LOG_STATE | 0/1 | logging toggle |
| 73/74 | MIN/MAG_FILTER | 0..2 | sampler filters |
| 75/76 | VERTEX_MIN/MAX_DEPTH | float | clip depth range |
| 101-106 | alternatives | same | same as 46/24/60/56/20/57 |
| 304/305 | HINT/LINE_DOUBLE | – | ignore/fail |
| 400+ | DX8/T&L | – | **fail**; NFS4 uses pre-transformed vertices |

For states not listed (0, 34, 37, 45, 49-51, 55, 61, 62, 72, 77-100, 107-110, 701-706), the
reference either ignores them or treats them as internal; accepting and storing the value is
safe. State 706 is a Vulkan-driver private saturation probe.

### 7.3 Texture-stage blend values (`RendererModule.Basic.hxx:210-227`)

`0` NORMAL, `1` ADD, `2` DISABLE, `3` MODULATE, `4` SUBTRACT, `5` ARG2, `6` MODULATE_2X,
`7` MODULATE_4X, `8` TEXTURE_ALPHA, `9` ADD_SIGNED, `10` DOT_PRODUCT_3, `11` BUMP_ENV_MAP,
`12` BUMP_ENV_MAP_LUMINANCE, `20` ADD_BLEND_FACTOR_ALPHA, `21` BLEND_FACTOR_ALPHA_ARG1,
`96`/`98`/`99` alternatives. NFS4 mostly uses 0 (modulate), 1 (add) and 6 (2×) for glows.

### 7.4 Blend presets (`RendererModule.Basic.hxx:113-125`)

State 56 / 104 value:

| # | Source / destination |
|---:|---|
| 0 | SRC_ALPHA / INV_SRC_ALPHA |
| 1 | SRC_ALPHA / ONE (additive) |
| 2 | ZERO / INV_SRC_ALPHA (darken) |
| 3 | DEST_COLOR / ZERO (multiply) |

State 10 only enables/disables blending; state 56 selects the factors. State 404/405 are the DX8
source/destination factor forms (one factor each).

### 7.5 Defaults after a video-mode change

The reference resets state in `SelectVideoMode` (`Module.cxx:2456-2538`) and the renderer init.
A robust backend should reset to: cull CCW, depth test+write on, depth func LESS_EQUAL, shade
GOURAUD, linear min/mag, mip filter point/linear, blend on with preset 0, alpha test on with
ref 16 and func GREATER, texture 0, index size 4, vertex type 0. The game re-sends most states
per frame, but the initial menu depends on sane defaults.

## 8. Draw entry points

All vertex pointers refer to `RVX` arrays in guest memory. `count` is a **primitive** count unless
noted. Indexed forms read indices as `u8/u16/u32/u64` according to state 70 (default 4 bytes).

| Export | Semantics |
|---|---|
| `drawline(a,b)` | one line |
| `drawlinestrip(count, v)` | `count` segments: `(v[0],v[1]) … (v[count],v[count+1])` |
| `drawlinestrip@12(count,v,idx)` | `count` segments, endpoints `idx[x]`, `idx[x+1]` |
| `drawlinemesh(count,v,idx)` | `count` segments, 2 indices each |
| `drawpoint(v)` | one point |
| `drawpointstrip(count,v)` | `count` points |
| `drawpointmesh(count,v,idx)` | `count` points, one index each |
| `drawtri(a,b,c)` | one triangle; culled by winding |
| `drawtrifan(count,v)` | `count` triangles: `(v[0],v[x+1],v[x+2])` |
| `drawtrifan@12(count,v,idx)` | indexed fan; `count` triangles |
| `drawtrimesh(count,v,idx)` | `count` triangles, 3 indices each |
| `drawtristrip(count,v)` | `count` triangles; order `0,1,2; 1,3,2; 2,3,4; 3,5,4; …` |
| `drawtristrip@12(count,v,idx)` | indexed strip; same order through indices |
| `drawquad(a,b,c,d)` | quad, culled by normal of `a,b,c`; two triangles |
| `drawquadmesh(count,v,idx)` | `count` quads, 4 indices each |
| `drawsprite(a,b)` | expands two opposite corners to a quad: `a(x0,y0)`, `(x1,y0)`, `b(x1,y1)`, `(x0,y1)`; copies z/rhw/color/spec from `b` and only x/y/u/v from `a` |
| `drawspritemesh(count,v,idx)` | `count` sprites, 2 indices each |

Culling: `drawtri`/`drawquad` compute the cross product of the first three positions and compare
the sign against state 2. `cull none` bypasses. Preserve the game's winding or half the world
disappears; the reference maps state 2 `1` to CCW and `2` to CW.

`drawquad` reference expansion: `RenderQuad(a,b,c,d)` submits triangles `(a,b,c)` and `(a,c,d)`
`AZHS/Source/R.DirectX.7.0.A/Renderer.cxx` (`RenderQuad`). The Vulkan driver batches the same order.

## 9. Complete export table

`Ret` means the callee cleans that many stack bytes. `NFS4` = resolved by retail `nfs4.exe`.
`Cert` is the confidence in the **signature/semantics**:

- **A** — name and `@N` in `nfs4.exe`, plus a matching AZHS/DX7 reference declaration.
- **B** — name and `@N` in `vulkana.dll`, plus a matching DX7 declaration (not resolved by retail).
- **C** — name only, semantics inferred from decompilation (custom/undocumented).

| Ord | Decorated name | Args | Ret bytes | Returns | NFS4 | Cert |
|---:|---|---|---:|---|---:|:--:|
| 1 | `NFS4_GetFrameProbeStats` | 2 (out*, size=80) | cdecl | int | no | C |
| 2 | `_THRASH_about@0` | 0 | 0 | descriptor* | yes | A |
| 3 | `_THRASH_clearwindow@0` | 0 | 0 | u32 | yes | A |
| 4 | `_THRASH_clip@16` | 4 (x0,y0,x1,y1) | 16 | u32 | yes | A |
| 5 | `_THRASH_createwindow@16` | 4 (w,h,format,options) | 16 | u32 index | no | B |
| 6 | `_THRASH_destroywindow@4` | 1 (index) | 4 | u32 | no | B |
| 7 | `_THRASH_drawline@8` | 2 (a,b) | 8 | void | yes | A |
| 8 | `_THRASH_drawlinemesh@12` | 3 (count,v,idx) | 12 | void | yes | A |
| 9 | `_THRASH_drawlinestrip@12` | 3 (count,v,idx) | 12 | void | no | B |
| 10 | `_THRASH_drawlinestrip@8` | 2 (count,v) | 8 | void | yes | A |
| 11 | `_THRASH_drawpoint@4` | 1 (v) | 4 | void | yes | A |
| 12 | `_THRASH_drawpointmesh@12` | 3 (count,v,idx) | 12 | void | yes | A |
| 13 | `_THRASH_drawpointstrip@8` | 2 (count,v) | 8 | void | yes | A |
| 14 | `_THRASH_drawquad@16` | 4 (a,b,c,d) | 16 | void | yes | A |
| 15 | `_THRASH_drawquadmesh@12` | 3 (count,v,idx) | 12 | void | yes | A |
| 16 | `_THRASH_drawsprite@8` | 2 (a,b) | 8 | void | no | B |
| 17 | `_THRASH_drawspritemesh@12` | 3 (count,v,idx) | 12 | void | no | B |
| 18 | `_THRASH_drawtri@12` | 3 (a,b,c) | 12 | void | yes | A |
| 19 | `_THRASH_drawtrifan@12` | 3 (count,v,idx) | 12 | void | no | B |
| 20 | `_THRASH_drawtrifan@8` | 2 (count,v) | 8 | void | yes | A |
| 21 | `_THRASH_drawtrimesh@12` | 3 (count,v,idx) | 12 | void | yes | A |
| 22 | `_THRASH_drawtristrip@12` | 3 (count,v,idx) | 12 | void | no | B |
| 23 | `_THRASH_drawtristrip@8` | 2 (count,v) | 8 | void | yes | A |
| 24 | `_THRASH_flushwindow@0` | 0 | 0 | u32 | yes | A |
| 25 | `_THRASH_getstate@4` | 1 (state) | 4 | u32 | no | B |
| 26 | `_THRASH_getwindowtexture@4` | 1 (index) | 4 | texture* / handle | no | B |
| 27 | `_THRASH_idle@0` | 0 | 0 | void | no | B |
| 28 | `_THRASH_init@0` | 0 | 0 | u32 device count | yes | A |
| 29 | `_THRASH_is@0` | 0 | 0 | u32 score | yes | A |
| 30 | `_THRASH_lockwindow@0` | 0 | 0 | lock* | yes | A |
| 31 | `_THRASH_pageflip@0` | 0 | 0 | void | yes | A |
| 32 | `_THRASH_readrect@20` | 5 (x,y,w,h,pixels) | 20 | u32 | yes | A |
| 33 | `_THRASH_readrect@24` | 6 (x,y,w,h,pixels,stride) | 24 | u32 | no | C |
| 34 | `_THRASH_restore@0` | 0 | 0 | u32 | yes | A |
| 35 | `_THRASH_selectdisplay@4` | 1 (index) | 4 | u32 | yes | A |
| 36 | `_THRASH_setstate@8` | 2 (state,value) | 8 | u32 | yes | A |
| 37 | `_THRASH_settexture@4` | 1 (handle) | 4 | u32 | yes | A |
| 38 | `_THRASH_setvideomode@12` | 3 (mode,pending,depth) | 12 | u32 | yes | A |
| 39 | `_THRASH_sync@4` | 1 (type) | 4 | u32 (0) | yes | A |
| 40 | `_THRASH_talloc@20` | 5 (w,h,format,palette,state) | 20 | handle | yes | A |
| 41 | `_THRASH_tfree@4` | 1 (handle) | 4 | u32 | no | B |
| 42 | `_THRASH_treset@0` | 0 | 0 | u32 | yes | A |
| 43 | `_THRASH_tupdate@12` | 3 (tex,pixels,palette) | 12 | handle | yes | A |
| 44 | `_THRASH_tupdaterect@36` | 9 (tex,pixels,palette,x,y,w,h,size,level) | 36 | handle | no | B |
| 45 | `_THRASH_unlockwindow@4` | 1 (lock*) | 4 | u32 | yes | A |
| 46 | `_THRASH_window@4` | 1 (index) | 4 | u32 | yes | A |
| 47 | `_THRASH_writerect@20` | 5 (x,y,w,h,pixels) | 20 | u32 | yes | A |
| 48 | `_THRASH_writerect@24` | 6 (x,y,w,h,pixels,stride) | 24 | u32 | no | C |

Aliasing in `vulkana.dll`: `drawtrifan@12` and `drawtristrip@12` share RVA `0x1EDE0`;
`readrect@24` and `writerect@24` share `0x1EDF0`; `selectdisplay@4` and `unlockwindow@4`
share `0x20290`. These are compatibility stubs, not the reference behavior.

### 9.1 `NFS4_GetFrameProbeStats`

A non-THRASH extension exported by `vulkana.dll` only (RVA `0x12280`). It is **cdecl**
(no `@N`), not stdcall:

```c
int NFS4_GetFrameProbeStats(void* out, int size);  /* size must be 80, returns 1/0 */
```

It writes 80 bytes: a 16-byte header (magic `2`, flags, a 64-bit counter) followed by four 16-byte probe blocks. The game does not import it;
it is a private diagnostic for this driver. A Rust backend does not need it.

## 10. Conformance checklist

`Req` = required by retail NFS4. `Vulkan action` is the minimum a backend must implement.

| Export | Req | Vulkan action |
|---|:--:|---|
| `about` | yes | fill descriptor §3; valid for process lifetime |
| `init` | yes | create `VkInstance`/device/swapchain lazily; return ≥1 |
| `is` | yes | return 80/85/100 when a GPU is present; 0 otherwise |
| `selectdisplay` | yes | select adapter; 0 default; return 1 |
| `setvideomode` | yes | recreate swapchain at mode's W×H/bpp; reset state; return 1 |
| `restore` | yes | recreate device/swapchain after loss; return 1 |
| `clip` | yes | set viewport+scissor; y-down screen coords |
| `clearwindow` | yes | clear current clip with material color + depth |
| `flushwindow` | yes | end current render pass/batch; return 1 |
| `pageflip` | yes | submit + present; handle resize/lost swapchain |
| `sync` | yes | `type==0`: flush; `type==2`: wait for vblank/present; return 0 or 1 (game ignores) |
| `lockwindow` | yes | return a 20-byte descriptor; back it with a CPU-visible shadow if writerect is used |
| `unlockwindow` | yes | release/unmap; return 1 |
| `readrect` | yes | read back pixels in lock format, tightly packed; return 1 |
| `writerect` | yes | upload pixels into the locked surface; return 1 |
| `window` | yes | 0/1 select front/back; return 1 |
| `setstate` | yes | implement §7.2; return 0 for unsupported probes |
| `getstate` | no | return cached state |
| `settexture` | yes | bind handle; 0 = untextured |
| `talloc` | yes | create image+view+sampler; return opaque handle or 0 |
| `tupdate` | yes | upload level 0; handle P8 palette; return handle or 0 |
| `treset` | yes | destroy all textures; return 1 |
| `tfree` | no | destroy one; return 1 |
| `tupdaterect` | no | upload sub-rect/mip; return handle or 0 |
| `createwindow` | no | off-screen render target or return 0 |
| `destroywindow` | no | destroy; return 1 |
| `getwindowtexture` | no | return handle or 0 |
| `idle` | no | no-op |
| `drawline`/`drawpoint`/`drawtri`/`drawquad` | yes | append to batch or draw |
| `drawlinestrip`/`drawtristrip`/`drawtrifan` | yes | expand as §8 |
| `drawlinemesh`/`drawpointmesh`/`drawtrimesh`/`drawquadmesh` | yes | indexed draw, index size from state 70 |
| `drawlinestrip@12`/`drawtrifan@12`/`drawtristrip@12` | no | indexed variants |
| `drawsprite`/`drawspritemesh` | no | expand corners to quad |
| `readrect@24`/`writerect@24` | no | stride-aware variants |
| `NFS4_GetFrameProbeStats` | no | not required |

### 10.1 Behavioral tests a Vulkan backend should pass before claiming conformance

1. Launch retail NFS4 with `NoMovies=1`; reach the main menu; text and car showcase render.
2. Start a single race at 640×480 and at the native mode; track, cars, HUD, sky and fog render.
3. Alpha-blended effects (headlights, smoke, glows) do not write depth incorrectly.
4. Palette (P8) textures and 16-bit (`R5G6B5`) textures upload correctly.
5. `setvideomode` in and out of a race recreates the swapchain without leaking images.
6. `readrect`/`writerect` round-trip in the lock format; screenshots are top-left origin.
7. Alt-tab / device-lost (`restore`) recovers.
8. 100 frames of `pageflip` do not grow memory; textures freed by `treset` are destroyed.

## 11. Rust implementation sketch

### 11.1 Exporting the decorated names

Rust cannot spell `_THRASH_about@0` as an identifier. Use `#[export_name]` and
`extern "system"` (stdcall on i686):

```rust
#[repr(C)]
pub struct Descriptor { /* §3, 208 bytes */ }

#[export_name = "_THRASH_about@0"]
pub unsafe extern "system" fn thrash_about() -> *mut Descriptor { … }

#[export_name = "_THRASH_setstate@8"]
pub unsafe extern "system" fn thrash_setstate(state: u32, value: u32) -> u32 { … }
```

If the linker strips or re-decorates them, add a `.def`:

```def
EXPORTS
    _THRASH_about@0 = thrash_about
    _THRASH_setstate@8 = thrash_setstate
```

The DLL must be 32-bit (i686-pc-windows-msvc or -gnu), GUI subsystem, and export the exact
names; do not add `#[no_mangle]` on top of `#[export_name]`.

### 11.2 Trait

```rust
pub trait ThrashBackend {
    unsafe fn about(&mut self) -> *mut Descriptor;
    unsafe fn init(&mut self) -> u32;
    unsafe fn is(&self) -> u32;
    unsafe fn select_display(&mut self, index: i32) -> u32;
    unsafe fn set_video_mode(&mut self, mode: i32, pending: u32, depth: u32) -> u32;
    unsafe fn restore(&mut self) -> u32;
    unsafe fn clip(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) -> u32;
    unsafe fn clear(&mut self) -> u32;
    unsafe fn flush(&mut self) -> u32;
    unsafe fn flip(&mut self);
    unsafe fn sync(&mut self, kind: u32) -> u32;
    unsafe fn lock(&mut self) -> *mut WindowLock;
    unsafe fn unlock(&mut self, lock: *const WindowLock) -> u32;
    unsafe fn read_rect(&mut self, x: u32, y: u32, w: u32, h: u32, out: *mut u8) -> u32;
    unsafe fn write_rect(&mut self, x: u32, y: u32, w: u32, h: u32, src: *const u8) -> u32;
    unsafe fn window(&mut self, index: u32) -> u32;
    unsafe fn set_state(&mut self, state: u32, value: u32) -> u32;
    unsafe fn get_state(&mut self, state: u32) -> u32;
    unsafe fn set_texture(&mut self, tex: u32) -> u32;
    unsafe fn alloc_texture(&mut self, w: u32, h: u32, format: u32, palette: u32, hint: u32) -> u32;
    unsafe fn update_texture(&mut self, tex: u32, pixels: *const u8, palette: *const u32) -> u32;
    unsafe fn free_texture(&mut self, tex: u32) -> u32;
    unsafe fn reset_textures(&mut self) -> u32;
    unsafe fn draw(&mut self, prim: Primitive, verts: *const Vertex, count: u32, indices: *const u32);
}
```

`Vertex` is `#[repr(C)] { x, y, z, rhw: f32, color: u32, specular: u32, u, v: f32 }` (32 bytes).
`WindowLock` is the 20-byte struct from §4.2. The shim converts `value: u32` to float bits for
states 8/14/22/23/24/75/76 and to pointers for states 19/20/25/29/32/33/38/44.

### 11.3 Vulkan mapping notes

- Use one dynamic vertex buffer, one pipeline per state combination, and push constants for
  fog/alpha/depth bias. NFS4 batches small primitives; avoid one draw per triangle.
- The game's coordinates are already in pixels with y down; set the viewport with y down
  (`VkViewport.y = height`, `height = -height`) or flip in the shader.
- Depth: the game writes z in 0..1 with rhw; use `VK_COMPARE_OP_LESS_OR_EQUAL`, depth writes on.
  Multiply z by rhw where the reference does; the DX7 driver uses a W-buffer only if available.
- Alpha test: compare diffuse alpha against state 36's ref using state 64's function.
- Fog: the game supplies a 64-entry alpha table; build a 256-entry LUT and apply
  `fog = lut[z]` or `1/rhw` in the fragment shader, matching the DX7 W-fog model.
- `readrect` needs a transfer-source swapchain image or a staging copy; if unsupported, return 0.
- `writerect` can memcpy into a shadow buffer that `pageflip` uploads as a full-screen quad.

## Appendix A — state constants (verbatim)

```
0 NONE                         1 TEXTURE                 2 CULL
3 MATERIAL                     4 DEPTH                   5 DITHER
6 SHADE                        7 FILTER                  8 LOD_BIAS
9 ANTIALIAS                   10 BLEND                  11 MIP_FILTER
12 CHROMATIC                  13 ADDRESS                14 FOG_DENSITY
15 FOG_COLOR                  16 LINE_WIDTH             17 FLAT_FANS
18 WINDOW_MODE                19 LAMBDAS                20 FOG_ALPHAS
21 FOG                        22 FOG_START              23 FOG_END
24 DEPTH_BIAS                 25 WINDOW                 26 LOG_LAMBDA
27 EXECUTE_LAMBDA             28 LOCK_LAMBDA            29 WINDOW_LOCK
30 LINE_VERTEX_SIZE           31 VERSION                32 ALLOC_LAMBDA
33 FREE_LAMBDA                34 …                      35 RESTORE_SURFACES
36 ALPHA_TEST                 37 …                      38 RENDERER_INSTANCE
39 SELECT_STATE_LAMBDA        40 DEPTH_FUNC             41 STAGE_BLEND
42 VERTEX_TYPE                43 BACK_BUFFER            44 PALETTE
45 …                          46 GAMMA                  47 STENCIL
48 STENCIL_FUNC               49-51 …                  52 STENCIL_FAIL
53 STENCIL_DEPTH_FAIL         54 STENCIL_PASS           55 …
56 BLEND_STATE                57 DEPTH_WRITE            58 DISPLAY
59 GAME_WINDOW                60 TOGGLE (VSYNC)         61 SHAMELESS_PLUG
62 …                          63 GUARD_BANDS            64 ALPHA_FUNC
65 ADDRESS_U                 66 ADDRESS_V              67 CLEAR_DEPTH
68 TEXCOORD_INDEX            69 WINDOW_MODE_ACTIVE     70 INDEX_SIZE
71 LOG_STATE                  72 …                      73 MIN_FILTER
74 MAG_FILTER                 75 VERTEX_MIN_DEPTH       76 VERTEX_MAX_DEPTH
77-100 …                     101 GAMMA_ALT             102 DEPTH_BIAS_ALT
103 TOGGLE_ALT               104 BLEND_ALT             105 FOG_ALPHAS_ALT
106 DEPTH_WRITE_ALT          107-110 …               304 HINT
305 LINE_DOUBLE             400 DEVICE_TYPE           401 CAPS_DX8
402 SOURCE_BLEND_DX8         403 DEST_BLEND_DX8        404 TEXTURE_FACTOR_DX8
405 BUMP_MATRIX_DX8          406 LUMINANCE_SCALE_DX8   407 LUMINANCE_OFFSET_DX8
408 RENDER_PACKET_DX8        409 FILL_MODE             410 MAX_ANISOTROPY_DX8
411 RENDERER_OBJECTS         412 MAIN_SURFACE          413 BACK_SURFACE
415-417 BUMP                 418 TOGGLE_ACTIVE         419 COOP_LEVEL
420 ACCEL_TYPE               421-426 TRANSFORMS        427-429 ACQUIRE_TRANSFORMS
430-434 LIGHTS/MATERIAL      435 PACKET                436 T&L CAPS
437 AMBIENT                  438 CLIPPING              439 LIGHTING
440 VERTEX_BUFFER            441 STENCIL_DX8           442 …
443 BUFFERED_PACKET          444 OPTIMIZE_VB           445 CLIP_PLANE
446 …                        447 CLIP_STATE            448 VERTEX_BLEND
449 TEXCOORD_ALT             450 …                     451 MODULATE_BLENDING
499 CLIPPING_DX8             701-706 private
```

## Appendix B — evidence map

| Claim | Evidence |
|---|---|
| 33 names and exact decoration | `nfs4.exe` 0x5AA4C0-0x5AA770; loader 0x55A580 |
| `LoadLibraryA` + `"a"` fallback | `0x55A580`, disassembly `0x55A5xx` |
| `thrash.ini` keys | `0x504BDC`; key VAs 0x59A770/0x59A780/0x59A7A4/0x59A7AC/0x59A7B4/0x59A7C0/0x59A7D4 |
| `SetDllDirectoryA` | `0x566914` → `0x59A7F8` `KERNEL32.DLL`, `0x59A820` `SetDllDirectoryA` |
| `THRASH_DRIVERNAME` | `0x55A9A0`; string 0x5AA788 |
| Descriptor layout | `AZHS/Source/AZX/RendererModule.Basic.hxx:754-835` |
| Window lock | `AZHS/Source/AZX/RendererModule.Basic.hxx:547-563`; `Module.cxx:454-527` |
| State enums | `AZHS/Source/AZX/RendererModule.Basic.hxx:313-499` |
| Format enums | `AZHS/Source/AZX/Renderer.Basic.hxx:27-58` |
| Vertex layout | `AZHS/Source/AZX/Renderer.Basic.hxx:71-86`; `NFS3/src/thrash/gfx.h:9-16`; vulkana `drawquadmesh`/`drawsprite` |
| Draw semantics | `AZHS/Source/R.DirectX.7.0.A/Module.cxx:180-350` |
| Texture semantics | `Module.cxx:2436-2670`; `AllocateRendererTexture`/`UpdateRendererTexture` |
| 48 exports / `@N` | `tools/research/vulkana_exports.json`; `vulkana.dll` EAT |
| Vulkan behavior | `tools/research/out/vulkana_ida/pseudocode/` |

## 10. 加载画面（load slide）的帧语义

零售 `_THRASH_clearwindow@0`（`sub_1001E230`）只负责**开始**一帧：其末尾调用
`sub_10034F40`（`vkAcquireNextImageKHR` → `vkBeginCommandBuffer` →
`vkCmdBeginRenderPass` → 设置 viewport/scissor）。真正的提交与呈现发生在
`_THRASH_pageflip@0`（`sub_1001FFB0` 调用 `sub_10004190` / `sub_10003960` /
`sub_1003D590` 等完成 end/submit/present）。

加载赛道时游戏进入约 60 Hz 的 `window(2) → flushwindow() → sync(0)` 循环，
**不再调用 clearwindow/pageflip**；这期间它只重画底部进度条，赛道卡片（如
"celtic ruins"）是循环开始前那一帧的内容。因此：

1. **由绘制触发的帧开始不能清屏**。只有 `THRASH_clearwindow` 允许清屏；否则循环里
   一次 `drawquad` 就会把卡片清成黑色（现象：纯黑 + 进度条）。
2. 零售在 `clearwindow` 里按返回地址识别 load-slide 调用点（`[LOAD_SLIDE][CLEAR]`，
   `sub_1001E110` 的 0x4E7A53/0x4E7A6F/0x4E7A8B）并跳过清屏；`sync(0)` 同理只置位
   `byte_110CF76F` / `byte_110D7DDE` 等呈现标志，不做清除。
3. 零售 `clearwindow` 的清屏是**相位状态机**，不是简单的“命中就跳过”：
   `sub_1001E110` 按返回地址给出 phase 1/2/3（`[LOAD_SLIDE][CLEAR n/16] phase=..`），
   配合 `byte_11098286`（pending）与 `dword_110CF2F0`（pending phase）：
   - phase 0（普通帧）→ 复位标志 → `LABEL_40` 调用 `sub_10034F40`（acquire +
     begin render pass + `vkCmdClearAttachments`）；
   - phase 1/2/3 且 `internal`（`retaddr == 0x46CE59`，经公共窗口助手转调）→ 记
     pending、phase 后走 `LABEL_40`；
   - 同一 phase 的重复调用（pending 已记录且相等）→ `LABEL_30` **直接 return 1**，
     既不重新开帧也不清屏。
   也就是说：加载期每个 phase 只清一次，重复调用被吞掉。

4. **我们的实现不是逐行移植**：我们让绘制触发的帧不清屏，并额外用“快照卡片 +
   每帧重绘”保证加载画面稳定可见，比赛开始时用“连续富帧”判定停止重绘。可观察
   行为与零售一致（卡片可见、进度条更新、比赛不受影响），但机制不同：零售依赖
   相位状态机与交换链内容，我们依赖显式快照，因此不受交换链图像轮转影响。

5. **零售运行日志实测**（把 `vulkana.dll` 复制到 `build/tmp/` 后打两个补丁：
   `0x10021EDE` 的 `83 FE 01` → `39 F6 90`、`0x10021E00` 的入口 → `B0 01 C3 90`，
   并在 DLL 旁放一份 `LogLevel=2` 的 `vulkan.ini`）：

   ```
   [INFO] [LOAD_SLIDE] persistent backdrop mode=msaa transferDst=1.
   [INFO] [LOAD_SLIDE][PAGEFLIP_BEGIN 1..8, 64, 128, ...] frame-boundary.
   ```

   即零售在加载期维护一张**常驻背景（persistent backdrop）**并**每帧呈现**
   （一次加载约 850 次 `PAGEFLIP_BEGIN`）。这与本实现“快照卡片 + 每帧合成 +
   每帧呈现”的结构一致；日志存档见 `build/recon/retail_load_verbose.log`。

6. 进度条看起来不走，是游戏自身在这个阶段只提交约 2 次绘制（驱动侧实测：20 秒
   窗口内 `draw=2`、`tupdate=501`），与呈现频率无关。

7. 呈现节流决定加载时长：FIFO（`MailboxPresentation=0`）把加载锁在 60 fps →
   约 7 秒；`MailboxPresentation=1`（MAILBOX，不锁帧）→ 约 1.2 秒，与原版一致。

对应实现：

- `crates/nfs4-thrash-driver/src/gpu.rs`：加载阶段（`set_videomode` 切到赛道模式后）
  快照绘制量最大的那一帧，之后每帧在首次绘制前把快照整屏铺回，直到出现连续 9 帧
  绘制量 > 120（判定比赛开始）为止；
- `crates/nfs4-gfx/src/renderer.rs`：快照用 **GPU blit**（swapchain →
  `create_target_texture` 生成的纹理），不回读主机内存。早期实现用整帧回读 +
  重建纹理，每次约 0.4 s，把加载从 1 s 拖到 2.5 s；改成 blit 后实测
  `setvideomode → 比赛开始` 约 **0.7 s**。

## 11. 与零售驱动逐项对齐的现状（含证据）

本轮以“零售反编译源码 + 零售运行日志 + 我们驱动日志”三者为证据逐项对齐。

### 11.1 渲染状态映射

`_THRASH_setstate@8` 的状态编号来自零售 `sub_100202A0` 的名称表。实测游戏在一局比赛中发送的
状态与频次（我们驱动的日志统计）：

| state | 零售名称 | 一局次数 | 说明 |
|---|---|---|---|
| 1 | TEXTURE_HANDLE | 648k | |
| 2 | CULL_MODE | 4805 | |
| 4 | Z_ENABLE | 10985 | |
| 13 | TEXTURE_ADDRESS_WRAP | 38649 | |
| 21 | FOG_MODE | 5760 | 多为 0，偶尔 4 (exp) |
| 37 | Z_FUNC | 3926 | |
| **104 (0x68)** | **ALPHA_BLEND_PRESET** | **39560** | 与 0x0A 同义，比赛中的真实混合开关 |
| **106 (0x6A)** | **Z_WRITE_ENABLE** | **23632** | 与 0x39 同义，比赛中的真实深度写开关 |

> 之前只认 0x0A/0x39，导致比赛里一半的混合与深度写状态被忽略；已在
> `crates/nfs4-gfx/src/thrash.rs` 中把 0x68/0x6A 映射到同一处理。

### 11.2 着色器

零售的着色器是**外部文件**（`drivers/vulkan/shader.vert.spv` / `shader.frag.spv`，
与日志 `Shader vert size=839 frag size=2558 words` 一致），可用
`spirv-cross` 直接反编译。其 push constant 布局为：

```
vec2 screenSize; uint flags; uint alphaTestFunc; float alphaTestReference;
uint depthBiasRaw; float compatibilityDepthOffset;
uint fogMode; float fogDensity; float fogNear; float fogFar;
uint fogColor; float fogDepthNear; float fogDepthFar; float gamma;
```

据此修正了我们着色器的三处差异：

| 项 | 零售 | 修正 |
|---|---|---|
| 伽马 | `pow(rgb, 1/max(gamma,0.25))` | 由 `pow(rgb, gamma)` 改为倒数指数 |
| 线性雾 | `clamp((far-fogCoord)/(far-near))` | 修正方向 |
| 雾坐标 | `fogCoord = 1/|rhw|`，再按 `fogDepthNear/Far` 重映射 | 新增 `fog_depth` push constant 与 state 0x4B/0x4C |
| alpha test | 容差 `0.00196`（0.5/255） | 对齐 |

颜色管线正确性验证：**同一静态菜单画面**上，零售与我们的区域平均色差 ≤ 0.1/255。

### 11.3 加载画面

见第 10 节（persistent backdrop + 每帧呈现 + clearwindow 相位状态机）。

### 11.4 LOD（FixedCarLOD / FixedTrackLOD）

按零售 `sub_1001AFB0`（车辆）、`sub_1001AEC0`（场景物件）、`sub_1001AC90`
（模型名字表判据）逐条移植：

- 车辆：结果 ≤ 3 且模型重要（`*arg <= 1`）时，用游戏全局 `0x7C3D2C`（Car Detail 0..2）覆盖；
- 场景：结果 == 2 时，若 `0x7C3D3C`（View Distance）非 0 → 2；否则按 `*arg` 与名字表判据在 1/2 间选择；
- 名字表：`+275*4` 取表、`+284` 取数量、`+3624` 起 64 字节条目，识别 `":Lmain"`、`":Ltail"`、
  `"body"`、`"main"`、`"tail"`。

由 `[Display]/[Misc] FixedCarLOD`、`FixedTrackLOD` 控制（默认 1，与零售一致），
签名校验失败即跳过。

### 11.5 平滑主循环时钟（SmoothMainLoopClock）

零售把游戏 `0x51C7F4` 的 `mov eax, ds:dword_853B30`（原生帧计数）替换为跳转，
用 QPC 推算的 **64 Hz tick** 取代：预测值与原值相差在 ±8 tick 内取预测值，否则重新锚定。
关键细节：`sub_1001A740` 会把平滑后的 tick **写回游戏全局 `0x853B30`** 再跳回
`0x51C7F9`，所以游戏之后读到的都是同一个平滑时钟。我们按同样方式实现
（签名校验 + 保存 ecx/edx + 写回 `0x853B30` + eax 返回 + 跳回 `0x51C7F9`），
由 `[Performance]/[Misc] SmoothMainLoopClock`（默认 1）控制。

实测帧时间（240 帧窗口，FIFO 锁 60，写回生效后）：

| 指标 | 未启用平滑时钟 | 启用后（写回修正） |
|---|---|---|
| p50 | 16.7–16.9 ms | 16.7–16.8 ms |
| **p95** | 20.2–22.6 ms | **17.2–18.2 ms** |
| >20 ms 帧 | 28–53 | **0–2** |
| max | 23–25 ms | 18.8–22.6 ms |

### 11.6 纹理上传与帧时间

原先每次 `tupdate` 都可能提交独立命令缓冲并 `queueWaitIdle`，等待落在帧中间导致错过垂直同步。
改为：`tupdate` 只写入暂存环并入队，下一帧在 render pass 之前一次性记录上传。

实测（240 帧窗口，FIFO）：

| 指标 | 修改前 | 修改后 |
|---|---|---|
| p50 | 16.62 ms | 16.1–16.7 ms |
| p95 | 30–33 ms | **20.2–21.4 ms** |
| 超过 33 ms 的帧 | 8–53 | **0** |

### 11.6b 平滑输入队列门控（SmoothInputQueueGate，默认 1）

零售 `sub_1001A020(tick)` 在发布平滑 tick 之前，会按模拟输入队列的进度把它往前/往后
对齐一档，避免模拟跑到输入队列前面（或落在后面）：

```c
if (gate_off || MEM[0x7C4BEC] > 1 || MEM[0x7C4D48] != 1 || mode == 2/3) return tick;
v1 = analog + (analog & 1 ? 1 : 0);
if (tick < v1) return tick;
v3 = MEM[0x8574D4] - MEM[0x8574D0];
if (v3 > 0 && v3 >= ((tick - v1) >> 1) + 1) return tick;
++counter;
return v3 > 0 ? v1 + 2*v3 - 1 : (v1 ? v1 - 1 : 0);
```

我们已在**发布 tick 之前**调用同构实现，由 `[Performance]/[Misc] SmoothInputQueueGate`
控制（**默认 1，与零售一致**）。实测该门控每局会调整上万次
（日志 `input-gate: adjusted tick #n`），帧时间仍保持 p95 约 17–18 ms、无 30fps 掉帧。

### 11.7 模拟输入对齐（SmoothInputQueueAlignment，默认 0）

零售把 `0x51C9FF` 的 `call sub_521520`（32Hz 模拟输入槽消费）重定向到
`sub_1001A840`（跳板）→ `sub_1001A760`：

```c
v1 = slot & 0x7F;
if (MEM[0x7C4BEC] > 1 || MEM[0x7C4D48] != 1
    || MEM[4*v1 + 0x8564D0] != 0 || v1 != (MEM[0x8574D4] & 0x7F))
    return slot & 0x7F;
++counter;
return (MEM[0x8574D4] - 1) & 0x7F;   // 回退到已写入的槽
```

我们按同构实现（`pushfd/pushad → call Rust → 写回 EAX 槽 → popad/popfd → ret`），
由 `[Performance]/[Misc] SmoothInputQueueAlignment` 控制，**默认 0（与零售一致）**。
实测开启时日志出现 `input-align: adjusted slot #n`，说明逻辑被真实触发。

### 11.7b PresentationCoherentCamera（默认 1，仅在 uncapped 时生效）

零售在 `sub_10018DA0` 里用它决定渲染时是否复用「为模拟 tick 采样的同一个相机姿态」
（`qword_110B3878` → `sub_1000B690`/`sub_1000B540`/`sub_1000B910`），以避免呈现落在
tick 中间时相机被重复采样而产生抖动。

**对我们的架构不适用**：NFS4 交给 THRASH 的顶点已经是屏幕空间（预变换），我们的驱动
不做任何相机采样，渲染用的就是游戏自己那一份相机结果。因此该标志只影响零售自己的
相机插值链路（即 `CameraInterpolation` 那条默认关闭的可选路径）。

### 11.8 仍未移植

- `CameraInterpolation` / `VehicleInterpolation`：零售**默认均为 0（关闭）**，
  开关在 `sub_1001B4A0`（`byte_110984B4`/`byte_110A517B`），实现在
  `sub_1000F650`（QPC 插值 `sub_1000EB60`）、`sub_10018DA0`（渲染回调
  `sub_10007FF0` 前的相机插值）与游戏相机结构（`sub_1000C9E0`/`sub_10008E80`）。
  **默认配置下我们与零售一致**；只有用户显式打开这两个键时才会缺少该增强。

  已定位的零售站点（供后续移植；**观察结论**：该勾点位于 `sub_51C6D0`，
  进入前有 `dword_853B2C == 0 && dword_853B1C == 0` 的门槛，我们在菜单/比赛/暂停
  三种状态下都没有观察到它被调用，因此插值数学暂时无法在我们的环境里验证）：

  | 站点 | 说明 |
  |---|---|
  | `0x51CB5A`（5 字节 `E8` 补丁，名称 "sample completed pause camera"） | 跳到 `sub_1000F800`：先调原函数 `[0x441A00]`，再 `sub_1000F650()` 采样并插值 |
  | `sub_1000F650` | `sub_1000C9E0(&pose,&id)` 取相机结构（`id==23`），`sub_10008E80` 采样，`sub_1000EB60` 写入 12 帧插值环 |
  | `sub_10018DA0` | 渲染回调 `sub_10007FF0` 前的另一条相机插值路径 |
  | 开关 | `byte_110A5178`（CentralRenderPoseSampling）、`byte_110984B4`（CameraInterpolation） |
- `RaceWidescreenMode` 的 race HUD/输入缩放 hook（`sub_100042B0` 只解析配置与设标志，
  真正缩放逻辑在别处）
- `PresentWait`、`PhasePacedUncapped`、`CameraTickMultiplier` 等呈现/相机节流键
- `FrontEndStretch`（前端拉伸）

## 12. 验收记录（本轮实测）

一次完整运行（菜单 → 加载 → 比赛）的驱动日志证据：

```
retail-patch: menu dropdown 4:3 aspect check   at 0x51a4af
retail-patch: mode lookup 4:3 aspect check     at 0x51a677
retail-patch: VRAM resolution limit            at 0x51a4da
retail-patch: FixedTrackLOD                    at 0x50f43b  applied=true
retail-patch: FixedCarLOD                      at 0x50fc97  applied=true
retail-patch: SmoothMainLoopClock              at 0x51c7f4  applied=true
config: [Performance] PresentWait              n/a (present waits on the frame fence)
config: [Display] FrontEndStretch              honoured
config: [Misc] FixedTrackLOD / FixedCarLOD     honoured
config: [Misc] UncappedFPS                     honoured
```

帧时间（240 帧窗口，比赛阶段）：

```
avg=16.91ms p50=16.50ms p95=19.81ms p99=24.59ms max=25.22ms
late20=12  late33=0          # 没有掉到 30fps 的帧
```

（加载阶段 p50 很低是因为不锁帧；比赛阶段稳定在垂直同步节奏。）

### 与零售的差异清单（最终）

| 项 | 状态 |
|---|---|
| 状态编号语义（含 0x68/0x6A 别名） | 一致 |
| 片元/顶点着色器数学（gamma、雾、alpha test、specular、color-key） | 一致（按零售 SPIR-V 反编译对照） |
| 雾参数通路（含 fogDepthNear/Far 重映射） | 一致；游戏默认不启用雾（密度 0、无雾色） |
| 加载画面（persistent backdrop + 相位清屏 + 每帧呈现） | 行为一致，实现不同（快照纹理 vs MSAA 目标） |
| LOD（FixedCarLOD/FixedTrackLOD） | 判据一致并默认启用 |
| 平滑主循环时钟 | 一致（含写回 0x853B30） |
| 模拟输入对齐 | 一致（默认关闭，同零售） |
| 纹理上传 | 更快（帧起点批量记录，无逐次等待） |
| 前抖动（帧时间） | 优于此前版本：无 30fps 掉帧 |
| 相机/车辆插值 | 勾点已打通（0x51CB5A 直通），插值数学未实现；零售默认关闭 |
| RaceWidescreenMode / HUD reflow | 未实现；游戏自身宽屏逻辑已工作 |
