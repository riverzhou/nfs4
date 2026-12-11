# Reference repo survey: AZHS and OpenNFS

Survey date: 2026-12-11. Target: a Rust rebuild of *Need for Speed 4: High Stakes*
(NFS4) 4.50 in `D:\GitHub\nfs4`.

Both reference trees were read directly from disk:

| Repo | Path | Revision / state |
| --- | --- | --- |
| AZHS (AutoZone High Stakes) | `D:\GitHub\AZHS` | MIT, `7d7736b` "Improvements", 2026-11-20 |
| OpenNFS | `D:\GitHub\OpenNFS` | MIT, working tree |
| Ours | `D:\GitHub\nfs4` | no commits yet; only `crates/nfs4-vfs` has code |

**Important limitation found first:** OpenNFS's asset-format library
`lib/LibOpenNFS` is a **git submodule that is not checked out locally** — the
directory exists but is empty (`OpenNFS: lib/LibOpenNFS/` contains only `.` and
`..`; `.gitmodules` maps it to `https://github.com/OpenNFS/LibOpenNFS.git`). All
NFS4 **binary format parsing** therefore lives in code that is *not on this
machine*. What is present and readable is: the thin loader wrappers
(`OpenNFS: src/Loaders/*`), the whole ported NFS4 physics/AI/audio/presentation
layer (`src/Physics/NFS4`, `src/Race/NFS4`, `src/Audio/NFS4`,
`src/Renderer/NFS4`), the scene/renderer code, tests, oracle tooling and docs.
Section 2.2 below describes the LibOpenNFS API surface *as consumed*, and marks
clearly what could not be read.

---

## 1. AZHS — AutoZone High Stakes

### 1.1 What this project actually is

Read `AZHS: README.MD` before anything else, then look at the source count. The
README's goals paragraph ("have a fully playable game implemented end-to-end")
is a *roadmap*, not a description of the tree. As of `7d7736b`:

* `AZHS: Source/**` = 139 files, 41,612 lines of `.cxx`/`.hxx`.
* There is **no game logic at all**: no menus, no race, no AI, no physics, no
  vehicle handling, no track loading, no VIV/QFS/FSH parsing, no networking.
  Grep for `viv|qfs|fsh|frd|trk|fce` over `Source/` returns only false positives
  (hex constants such as `0x009CFCE8`).
* What *is* there is a **complete, byte-exact reimplementation of the two
  DLL-side ABIs that `nfs4.exe` loads**: the THRASH renderer modules and the
  `eacsnd.dll` sound module, plus a partial reconstruction of the *game-side*
  glue that loads and calls them (`Source/AZX`).

So the correct reading of AZHS is: **the authoritative public documentation of
the THRASH renderer contract and the `iSNDdirect*` sound contract**, recovered by
reverse engineering five shipping renderer DLLs and `eacsnd.dll`. That is exactly
the piece our port needs, and it is the piece OpenNFS does *not* provide.

### 1.2 Repository layout and build

| Path | Contents |
| --- | --- |
| `AZHS: AutoZone.sln` | 9 projects (one solution folder for Renderers, one for Sounds, one for Tools) |
| `AZHS: Source/AZX` | game-side glue: module loaders, window, sound wrapper, basic types, THRASH ABI headers. **StaticLibrary** (`Source/AZX/AZX.vcxproj` `<ConfigurationType>StaticLibrary`) |
| `AZHS: Source/R.DirectX.6.0.3DS` | THRASH renderer, from retail `d3da.dll` 1999.01.15.1121 |
| `AZHS: Source/R.DirectX.6.0.A` | THRASH renderer, from retail `d3da.dll` 1999.05.10.1318 |
| `AZHS: Source/R.DirectX.6.0.M` | THRASH renderer, from the "modern patch" `dx6a.dll` |
| `AZHS: Source/R.DirectX.7.0.A` | THRASH renderer, from 4.50 patch `d3da.dll` 2001.01.18.1651 |
| `AZHS: Source/R.DirectX.7.0.M` | THRASH renderer, from the modern patch DX7 renderer |
| `AZHS: Source/R.DirectX.8.0.M` | THRASH renderer on D3D8, from the modern patch |
| `AZHS: Source/R.SoftWare.A` | THRASH **software** rasterizer (from `softtria.dll`) |
| `AZHS: Source/S.DirectSound.6.0` | `eacsnd.dll` replacement (DirectSound 6 + EAX + VoiceManager) |
| `AZHS: Source/Watcom` | PE export-table post-processor (see 1.5) |
| `AZHS: Compatibility/{MSVC6,Watcom}` | legacy project files (`.dsp`/`.wpj`) for XP-era builds |
| `AZHS: SDK/{DX60,DX70,DX80}` | placeholders for the DirectX SDK `Include`/`Lib` |
| `AZHS: Extras/` | logos/screenshot only |

Build: MSVC solution, per-project `OutDir` = `Bin\x86\<Config>\` or
`Bin\x64\<Config>\`, `TargetName` = `$(ProjectName).x86` / `.x64`. Renderer
projects are `DynamicLibrary` and carry a **post-build step**:

```
AZHS: Source/R.DirectX.7.0.A/R.DirectX.7.0.A.vcxproj:145
  $(SolutionDir)Bin\x86\$(Configuration)\watcom.x86.exe ...\$(ProjectName).x86.dll
```

Calling conventions, per `AZHS: README.MD` "Notes": the game is Watcom-compiled,
uses its own internal convention and **stdcall** to call the modules; `eacsnd.dll`
is Watcom; the DX6/DX7 renderers are MSVC (cdecl internally, stdcall exports);
the software renderer is Watcom. Consequently the export names are decorated
(`_THRASH_about@0`) and the *same* undecorated name appears at two ordinals with
different byte counts (`_THRASH_drawlinestrip@8` = `DrawLineStrip`,
`_THRASH_drawlinestrip@12` = `DrawLineStrips`). Watcom's linker could emit that;
MSVC cannot, hence the tool. This is the single most non-obvious build fact in
the whole project.

### 1.3 The THRASH API surface (exact)

Three headers define it, and they are worth mirroring one-to-one in Rust:

| Header | Role |
| --- | --- |
| `AZHS: Source/AZX/RendererModule.Import.hxx` | **game side**: exported symbol name table + `typedef`s of every entry point |
| `AZHS: Source/AZX/RendererModule.Export.hxx` | **DLL side**: the same functions declared `DLLAPI ... STDCALLAPI` |
| `AZHS: Source/AZX/RendererModule.Basic.hxx` | 938 lines of constants, enums and POD structs shared by both |

The Import/Export split (same signatures, two declarations, no header gymnastics)
is a design pattern we should copy for the trait/`dyn` boundary.

#### 1.3.1 Entry points

33 symbols, from `AZHS: Source/AZX/RendererModule.Import.hxx:29-61`
(`@`-decorated form) or `:63-95` (undecorated):

```
about clearwindow clip createwindow destroywindow
drawline drawlinemesh drawlinestrip(|s) drawpoint drawpointmesh drawpointstrip
drawquad drawquadmesh drawsprite drawspritemesh
drawtri drawtrifan(|s) drawtrimesh drawtristrip(|s)
flushwindow getstate getwindowtexture idle init is lockwindow pageflip
readrect readrects restore selectdisplay setstate settexture setvideomode
sync talloc tfree treset tupdate tupdaterect unlockwindow window
writerect writerects
```

The authoritative external list is the retail binary itself: `strings` on
`E:\NFS4\nfs4.exe` yields exactly the `_THRASH_*@N` set the game imports, and
`E:\NFS4\drivers\vulkan\vulkana.dll` exports the same set (plus
`_THRASH_getstate@4`, `_THRASH_getwindowtexture@4`, `_THRASH_tfree@4`,
`_THRASH_tupdaterect@36`, `_THRASH_drawsprite@8`, `_THRASH_createwindow@16`,
`_THRASH_destroywindow@4`, `_THRASH_readrect@24`, `_THRASH_writerect@24`,
`_THRASH_idle@0`). AZHS exposes only the subset the retail `nfs4.exe` actually
resolves through `GetProcAddress`, which is the subset we must implement first.

Signatures we must reproduce exactly (`Import.hxx:100-144`):

| Function | Signature (Rust-ish) |
| --- | --- |
| `about` | `fn() -> *const RendererModuleDescriptor` |
| `init` / `is` / `flushwindow` / `clearwindow` | `fn() -> u32` |
| `clip` | `fn(x0: i32, y0: i32, x1: i32, y1: i32) -> u32` |
| `setvideomode` | `fn(mode: i32, pending: u32, depth: u32) -> u32` |
| `selectdisplay` | `fn(index: i32) -> u32` |
| `window` | `fn(index: u32) -> u32` |
| `createwindow` | `fn(w: u32, h: u32, format: u32, options: u32) -> u32` |
| `destroywindow` | `fn(index: u32) -> u32` |
| `lockwindow` | `fn() -> *const RendererModuleWindowLock` |
| `unlockwindow` | `fn(state: *const RendererModuleWindowLock) -> u32` |
| `pageflip` / `idle` / `restore` / `sync(ty)` | as named; `sync -> u32` |
| `readrect` | `fn(x, y, w, h: u32, pixels: *mut u32) -> u32` |
| `writerect` | `fn(x, y, w, h: u32, pixels: *const u32) -> u32` |
| `setstate` | `fn(state: u32, value: *mut c_void) -> u32` |
| `settexture` | `fn(tex: *mut RendererTexture) -> u32` |
| `talloc` | `fn(w, h, format: u32, palette: i32, state: u32) -> *mut RendererTexture` |
| `tfree` | `fn(tex: *mut RendererTexture) -> u32` |
| `treset` | `fn() -> u32` |
| `tupdate` | `fn(tex: *mut RendererTexture, pixels: *const u32, palette: *const u32) -> *mut RendererTexture` |
| `tupdaterect` | `fn(tex, pixels, palette, x, y, w, h, size, level) -> *mut RendererTexture` |
| `drawtri` | `fn(a: *mut RVX, b: *mut RVX, c: *mut RVX)` |
| `drawquad` | `fn(a, b, c, d: *mut RVX)` |
| `drawline` / `drawsprite` | `fn(a, b: *mut RVX)` |
| `drawtrimesh` / `drawquadmesh` / `drawlinemesh` / `drawpointmesh` | `fn(count: u32, verts: *mut RVX, indices: *const u32)` |
| `drawtristrip` / `drawtrifan` / `drawlinestrip` / `drawpointstrip` | `fn(count: u32, verts: *mut RVX)` |

Note the argument count is embedded in the decoration, and the *import* typedefs
disagree with the *export* typedefs in exactly the places where the game never
calls the function (`DrawTriangleFans` etc. exist only on the export side).

#### 1.3.2 The vertex model — the most important discovery

`AZHS: Source/AZX/Renderer.Basic.hxx:67-88`:

```cpp
struct RendererTexture;   // opaque to the game
struct RVX;               // ← declared, NEVER defined anywhere in the tree
struct RTLVX  { f32x3 XYZ; f32 RHW; u32 Color; u32 Specular; f32x2 UV;   }; // 32 bytes
struct RTLVX2 { f32x3 XYZ; f32 RHW; u32 Color; u32 Specular; f32x2 UV1; f32x2 UV2; }; // 40 bytes
```

`RVX` is a deliberately incomplete type. The renderer only ever does
`CopyMemory(dst, a, RendererVertexSize)` and then reinterprets as `RTLVX`
(`AZHS: Source/R.DirectX.7.0.A/Renderer.cxx:3911` `RenderTriangle`,
`:3639` `RenderLine`). The **game decides** which layout is live via
`_THRASH_setstate(_THRASH_VERTEXTYPE, 0|1)`, which sets `RendererVertexSize`,
`RendererVertexType` (`D3DFVF_TLVERTEX` vs `D3DFVF_TEX2|SPECULAR|DIFFUSE|XYZRHW`)
and the per-stage texture-coordinate index (`Module.cxx:1474-1507`).

Meaning for us: **NFS4 does all vertex transformation, lighting and clipping
setup on the CPU and submits pre-transformed, screen-space (`XYZ` + `RHW`)
vertices.** There is no world/view matrix and no per-vertex normal in the stream.
Confirmation is `SelectRendererTransforms` (`Renderer.cxx:1783`): world = view =
identity, and the projection is the identity-with-`w` trick
(`_33 = near/(far-near)+1`, `_34 = 1`, `_44 = near`) that makes a pre-transformed
`XYZRHW` stream depth-correct between `near` and `far`.

Consequences for the Rust port, all of them large:
* Our `gfx/thrash` crate needs a "TL-vertex" pipeline, not a scene-graph pipeline.
* Fog is per-vertex: when `FOGSTATE == FOG_ACTIVE_ALPHAS`, the renderer
  overwrites the **specular** byte with `FogAlphas[z*255] << 24`
  (`Renderer.cxx:3911` and siblings) — i.e. fog is a vertex-alpha blend the game
  computes, and the renderer just plumbs it through.
* Flat shading is implemented by **overwriting the vertex colour with white**
  (`GRAPCHICS_COLOR_WHITE`) before submission — this is why AZHS's
  `azhs.ini` `FlatShading` key has the comment that enabling it loses
  transparency (`AZHS: Source/AZX/RendererModule.Settings.hxx:31-34`).
* Depth bias is added to `Z` on the CPU at submission (`vertex->XYZ.Z =
  RendererDepthBias + vertex->XYZ.Z`).

#### 1.3.3 State machine

`_THRASH_setstate(u32 state, void* value)` is a ~1,800-line switch
(`AZHS: Source/R.DirectX.7.0.A/Module.cxx:644`). State ids are grouped in blocks
of 100 in `RendererModule.Basic.hxx:314-499`:

| Range | Meaning |
| --- | --- |
| `0..=108` | core render states (texture, cull, material, depth, dither, shade, filters, alpha blend, fog, line width, window mode, lambdas, memory allocators, vertex type, palette, gamma, stencil, blends, backbuffer, fliprate, guard bands, clear-depth, index size, log) |
| `304,305` | hint state, line-double state |
| `400..=451` | D3D8-era / T&L extensions, device capabilities, transforms, lights, render packets, vertex buffers |
| `701..=706` | texture palette counts |
| `stage<<16 | state` | per-texture-stage form: `MAKETEXTURESTAGEMASK(x)`, `MAKETEXTURESTAGEVALUE(x)` (`RendererModule.Basic.hxx:78-79`) |

Two "alternative" duplicates exist (`101..106`, `408`, `449`) because the DX7
modern-patch renderer and the DX8 renderer re-numbered some states; a port must
accept both spellings. Unknown states `49,50,51,446`, plus `CHROMATIC_COLOR`,
`LINE_WIDTH`, `FLAT_FANS` return `RENDERER_MODULE_FAILURE` in the DX7 build
(`Module.cxx:653-660`) — i.e. the game tolerates failure and falls back.

The **canonical initial state vector** is `InitializeRendererModuleState`
(`AZHS: Source/R.DirectX.7.0.A/Renderer.cxx:2656-2771`). It is a ~30-entry list
of every state the renderer sets before handing control to the game, with
defaults (`CULL=CCW`, `FILTER=LINEAR`, `SHADE=GOURAUD`,
`TRANSPARENCY=ACTIVE`, `ALPHATEST=16`, `MIPMAP=POINT`, `FOGMODE=INACTIVE`,
`INDEXSIZE=4`, `ALPHA=SRC_INVSRC`, `TEXTURECLAMP=CLAMP`, `BACKBUFFERTYPE=ACTIVE`,
`VERTEXTYPE=RTLVX`, stage0 blend `NORMAL`, stage1 blend `DISABLE`,
`DEPTHCMP=LESS_EQUAL`, `DEPTHBUFFER` from the requested depth, …). Port this
table verbatim; it *is* the renderer's initial contract.

Every accepted state is also mirrored into `State.Textures.StageStates[]` and
forwarded to the game's `SelectState` callback
(`Renderer.cxx:2619-2631`) — the game subscribes to state changes to keep its own
shadow copy. Any Rust implementation must provide the same hook or drop the
callback notion entirely and keep one owner.

#### 1.3.4 Window, surface and lock model

* `clip(x0,y0,x1,y1)` stores the viewport and sets a D3D viewport with
  `MinZ=0, MaxZ=0.9999847` (`Module.cxx:111-139`). `clearwindow()` clears that
  viewport rect.
* `window(index)` selects a render target. Indices `0..=8` are the game's
  internal surfaces; `index >= 9` means a texture created with `createwindow`
  (offset by `WINDOW_OFFSET = 8`) (`Module.cxx:2687`, `Module.cxx:140`).
  `index 0` clears the target and returns FALSE. `index 2` falls back to 1 if it
  does not exist; `3` and `5` are special-cased.
* `lockwindow()` returns `RendererModuleWindowLock*` —
  `{ Data, Stride, Format, Width, Height, RECT Rect }`
  (`RendererModule.Basic.hxx:547-566`). `Data` is the raw pixel pointer,
  `Format` is the `RENDERER_PIXEL_FORMAT_*` enum resolved from the DDraw pixel
  format, `Width/Height` are the *window* size, not the surface size. Note the
  comment: the trailing `RECT` exists only to satisfy
  `IDirectDrawSurface4::Unlock(RECT*)`; the original DX6 renderers passed the
  data pointer there, which matches `IDirectDrawSurface3::Unlock`.
* In windowed mode `LockGameWindow` offsets `Data` by the client-rect origin
  (`Module.cxx:488-505`) — a port must instead resolve a client-area offset in
  the surface abstraction and must not carry this hack.
* `readrect`/`writerect` are implemented **on top of** `lockwindow` with a plain
  row loop, `multiplier = 4` for `A8R8G8B8`, `3` for `R8G8B8`, else `2`
  (`Module.cxx:540-562`, `:2747-2766`). They call
  `RendererLock(LOCK_READ|LOCK_WRITE)` (`Renderer.cxx:3233`), which also
  correctly ends the current scene, notifies the game's `LockWindow` lambda, and
  sets `Lock.IsActive`. Read-back is therefore a first-class, hot path (the game
  reads the frame back for front-end effects), not a debugging affordance.
* `pageflip()` = `EndRendererScene()` + flip; `restore()` re-creates the device
  and resets `RendererDeviceIndex` to invalid; `flushwindow()` flushes the batch.
* Guard bands are exposed as `RendererModuleGuardBands{Left,Right,Top,Bottom}`
  (`RendererModule.Basic.hxx:906`) and queried by the game via state 63 — the
  game uses them to decide what to cull *before* submitting screen-space
  geometry. Our renderer must publish sane guard-band values (or a very wide
  virtual screen) or the game will cull wrongly.

#### 1.3.5 Texture model

`Renderer::RendererTexture` is defined per-module, not in AZX. DX7's version
(`AZHS: Source/R.DirectX.7.0.A/Renderer.hxx:94-111`) is the useful reference:

```
{ s32 unknown, u32 Width, u32 Height, s32 FormatIndexValue, u32 IsPalette,
  s32 MipMapCount, u32 Stage, RendererTexture* Previous,
  u32 UnknownFormatIndexValue, s32 FormatIndex, u32 MemoryType, BOOL Is16Bit,
  IDirectDrawSurface7* Surface, *Texture, *Palette, DDSURFACEDESC2 Descriptor,
  u32 Colors }
```

So a "texture" is: game-visible header + a **system-memory surface** (the CPU
staging copy, whose `lpSurface` is temporarily pointed at the game's pixel data
via `SetSurfaceDesc`) + a **video-memory texture** filled by `Blt`, plus an
optional `IDirectDrawPalette`. The `Previous` field makes a singly linked list of
all live textures for `treset`.

Allocation (`Renderer.cxx:2840-2903`): resolve `format` → `FormatIndexes[format]`
→ `TextureFormat.Descriptor`; mipmap count `= (state >> 16) + 1` when non-zero;
`Is16Bit` only for `R5G5B5`/`R4G4B4`; memory type defaults to system. Then
`InitializeRendererTextureDetails` (`:2905`) creates the staging surface with
`DDSCAPS_TEXTURE|DDSCAPS_SYSTEMMEMORY` (+`DDSCAPS_MIPMAP|COMPLEX` and
`dwMipMapCount` if mipmapped, +`DDSCAPS2_HINTDYNAMIC|HINTSTATIC` from the hint
state), overriding the pixel format for the compressed/bump cases
(`DXT1`, `DXT3`, three `BUMPDUDV` layouts). Failure with
`DDERR_INVALIDPIXELFORMAT` returns `-1` (*valid* failure: try another format) and
every other failure sets `State.Textures.Illegal = TRUE`, permanently poisoning
texture allocation. That flag is a behaviour the game may observe.

Update paths, all three worth porting as-is:
1. `UpdateTexture(tex, pixels, palette)` (`:3413`) — point the staging surface at
   `pixels` (`+8` bytes for DXT1/DXT3, skipping the S3TC size header), end any
   open scene, `Blt` to the texture, then upload the 256-entry palette
   (`RGBA_GETRED/GREEN/BLUE`), `SetPalette`. If mipmapped, recurse into
   `UpdateTexture(tex, pixels)`.
2. `UpdateTexture(tex, pixels)` (`:3459`) — manual mipmap chain walk:
   `GetAttachedSurface`, compute pitch (`dwRGBBitCount*((w+7)>>3)`), and if the
   pitch does not match the surface pitch, re-pack row by row into an
   `_alloca`'d buffer filled with `0xff`. DXT pitches are derived as
   `lPitch/height`.
3. `UpdateTextureRectangle` (`:3562`) — same, but a sub-rect with an explicit
   stride, plus a `size`/`level` pair.

`SelectTexture` (`Renderer.cxx:2776`) has a genuine quirk documented in the code:
a **texture stage index is smuggled in as the pointer value** when it is `< 16`,
so `settexture(NULL)`-style calls double as "unbind stage N". A Rust port should
split this into `unbind_stage(n)` and `bind(tex)` and keep a compatibility shim.

Palette handling is 8-bit only, 256 entries, `MAX_TEXTURE_PALETTE_COLOR_COUNT`
(`Renderer.hxx:63`), and `RENDERER_PIXEL_FORMAT_P8` is format index `2`
(`Renderer.Basic.hxx:29`) — i.e. **most NFS4 car/track art arrives as P8 + CLUT
through this path**, which matches FSH/QFS reality.

#### 1.3.6 Module loading

`AZHS: Source/AZX/RendererModule.cxx:33-91` (`THRASH_opendll`):

```
handle = LoadLibraryA(name);
if (!handle) { handle = LoadLibraryA(name + "a"); }   // "d3d" -> "d3da.dll"
if (handle) {
   resolve all 33 entries with GetProcAddress(...);
   if (_SelectState) _SelectState(THRASH_SETSTATE_VERSION, 104);
}
```

and the sound side (`AZHS: Source/AZX/SoundModule.cxx:44-97`, `iSNDloaddll`)
loads the fixed name `eacsnd.dll`, checks `_iSNDdllversion() == 0x0012_0005`
(major 18, minor 5), calls `_iSNDdirectsetfunctions(...)` with 8 game callbacks
*before* resolving the rest, and then resolves 18 entries.

**Where `thrash.ini` fits.** The loader config is *not* in AZHS; it belongs to
`nfs4.exe`. Evidence from the retail binary on this machine:

```
E:\NFS4\nfs4.exe strings:  "thrash.ini"  "\thrash.ini"  "THRASH"
                           "THRASH_DRIVERNAME"  "ThrashDriver"
E:\NFS4\nfs4.ini:          [NFS4] ThrashDriver=vulkan
E:\NFS4\drivers\vulkan\thrash.ini:
                           [THRASH]
                           File=vulkana.dll
                           Type=d3d
E:\NFS4\drivers\vulkan\vulkan.ini: [Display]/[Misc] options
```

So the 2020s modern patch (VEG.BY / vulkan driver) works like this: `nfs4.ini`
selects a *driver directory* (`ThrashDriver=vulkan`), that directory's
`thrash.ini` names the DLL (`File=`) and its kind (`Type=d3d`), and the game
`LoadLibrary`s it and resolves the `_THRASH_*@N` exports. The 1999 original used
a single root `thrash.ini` with `File=d3da.dll`. AZHS's `azhs.ini` is a
*different, renderer-side* file (see 1.4).

The practical takeaway for a native Rust port: **we do not need to emulate
`thrash.ini` at all** unless we want to keep loading the real DLLs. But the
`vulkana.dll` in `E:\NFS4\drivers\vulkan\` is a *working THRASH-over-Vulkan
implementation with GLSL/SPIR-V shaders on disk* (`shader.vert.spv`,
`shader.frag.spv`) — the best available behavioural reference for "what a modern
THRASH backend must do", including the guard-band/projection tricks. Worth
disassembling or at least logging against (`thrash_vulkan.log`, `vulkan.ini`
toggles such as `Widescreen`, `FrontEndStretch`, `FixedCarLOD`, `UncappedFPS`).

### 1.4 Configuration and compatibility patches

`azhs.ini` (repo root; read by each renderer at startup through
`GetPrivateProfileIntA` with `RENDERER_MODULE_SETTINGS_FILE_NAME = ".\\azhs.ini"`,
`AZHS: Source/AZX/RendererModule.Settings.hxx:25`):

```ini
[DX6] Accelerate=1  FlatShading=0  VertexBuffer=0
[DX7] Accelerate=1  FlatShading=0
```

Documented meanings (same file, lines 29-42):

| Key | Default | Meaning |
| --- | --- | --- |
| `Accelerate` | FALSE | Prefer a hardware-accelerated device even if the game asked for software |
| `FlatShading` | TRUE | Overwrite vertex colour with white; in practice kills transparency |
| `VertexBuffer` | TRUE | Use a D3D vertex buffer instead of a raw pointer; on some systems a large perf *loss* |

The renderer additionally reads *every* descriptor and cap value from the ini
section (`AcquireSettingsValue` at `Renderer.cxx:59`, used ~40 times around
`:213` and `:2275-2320`: `displays`, `signature`, `version`, `linewidth`,
`texturesquare`, `texturewidthpowerof2`, `software`, `windowed`, `globalclut`,
`trilinear2pass`, `texturewidthmin/max/multiple`, `clipalign`, `numstages`, …),
and `InitializeRendererModuleState` reads `HINT`, `CULL`, `FILTER`, `SHADE`,
`TRANSPARENCY`, `ALPHATEST`, `ALPHACMP`, `MIPMAP`, `BACKGROUNDCOLOUR`,
`CHROMACOLOUR`, `DITHER`, `FOGMODE`, `FOGDENSITY`, `STATE_FOGZNEAR`,
`FOGZFAR`, `FOGCOLOUR`, `INDEXSIZE`, `ALPHA`, `TEXTURECLAMP`, `DEPTHBIAS`,
`MAXPENDING`, `BACKBUFFERTYPE`, `FLATFANS`, `LINEWIDTH`, `STENCILBUFFER`,
`DISPLAYMODE`, `LINEDOUBLE`, `FLIPRATE`, `SHAMELESSPLUG`, `DEPTHBUFFER`,
`DEPTHCMP`, `LOG`. This is effectively a **fully table-driven renderer** — a
design decision that translates beautifully to a Rust `RendererConfig`
deserialized from RON/TOML.

Compatibility work, from `AZHS: COMPATIBILITY.MD` and the code:
* Array-bounds write fixes (the retail DLLs wrote out of bounds in a few places).
* Removal of write-only variables and of calls whose result was discarded
  (`README.MD` "Renderer Modules").
* `MIN_DEVICE_AVAIABLE_VIDEO_MEMORY` raised from the original 2 MB / 32 KB to
  16 MB, and `MAX_DEVICE_CAPABILITIES_COUNT` 98→128,
  `MAX_ENUMERATE_DEVICE_COUNT`/`NAME_COUNT` 16/10→60,
  `MAX_TEXTURE_DEPTH_FORMAT_COUNT` 6→16, `MAX_TEXTURE_FORMAT_COUNT` 32→128
  (`AZHS: Source/R.DirectX.7.0.A/Renderer.hxx:55-71`, each marked `/* ORIGINAL: … */`).
  **These `ORIGINAL:` comments are the cleanest available statement of the
  resource limits the real game lived within** and are worth preserving as
  constants in our port.
* A Windows-XP-compatible build path (MSVC6 + Watcom `wpj` projects).
* `D3DDEVICETYPE` / `THRASH_DISPLAY` / `THRASH_AUTOMIPMAP` /
  `DX6_WIREFRAME|DX7_WIREFRAME|DX8_WIREFRAME` environment variables
  (`RendererModule.Basic.hxx:512-520`) — the original renderers' own debug
  overrides.

Design decisions that matter for a modern port:
1. **The module is a sink, not an owner.** It never decides what to draw, never
   culls, never transforms. Keep that: our THRASH layer should be a thin,
   allocation-free `Submit`/`Flush` API, and the engine should own culling.
2. **Failure is part of the protocol.** Many `setstate` cases return
   `RENDERER_MODULE_FAILURE` as "not supported, I did something close" and the
   game reacts (e.g. `DEPTH_ACTIVE_W` falls back to `DEPTH_ACTIVE`). Model this
   as `Result<(), CapsMismatch>` rather than panicking.
3. **One mutex, one lock, one scene.** `State.Mutex`, `State.Lock.IsActive`,
   `State.Scene.IsActive` are the entire concurrency design; every entry point
   is expected to be called from the window's thread. A Rust port can enforce
   this statically with a single `&mut` renderer facade.
4. **Textures are 8-bit-palette-first.** Building a modern backend means
   uploading CLUT→RGBA expansions once (`tupdate` is the natural place), and
   keeping the P8 path for read-back correctness.

### 1.5 Sound module (`eacsnd.dll` replacement)

ABI in `AZHS: Source/AZX/SoundModule.Import.hxx:70-89`, 19 entry points, version
`(18<<16)|5`:

```
caps dllversion create3dbuf fxinit fxlevel mixlatency recordpacket
play3d pos3d rate removebuf setfunctions serve start recordstart
stopbuf stop recordstop vol
```

Game callbacks registered via `setfunctions` (8 of them,
`AZHS: Source/AZX/SoundModule.Basic.hxx`): `AcquireData(buffer,size)`,
`StopSoundBuffer(index)`, `LogMessage`, three unknown, `AcquireSoundBufferPosition`,
`ConvertSoundSample` (the last one takes 9 args and is the game's resampler).

**Critical architectural fact:** `Serve()` does **not mix anything**. It queries
`GetCurrentPosition`, computes the dirty cursor range in the DirectSound ring
buffer, `Lock`s, calls the game's `AcquireSoundData` callback to fill raw PCM, and
`Unlock`s (`AZHS: Source/S.DirectSound.6.0/Module.cxx:529-637`). All voice
mixing, 3D positioning and EAX reverb therefore live **inside `nfs4.exe`** and are
*not* in AZHS. Constants: `MAX_SOUND_BUFFER_COUNT 32`,
`MAX_SOUND_SLOT_COUNT 128`, `DEFAULT_SOFTWARE_SOUND_BUFFER_SIZE 40960`,
`SOUND_PLAY_ITERATION_STEP 16`, block-align-based cursor masks
(`AZHS: Source/S.DirectSound.6.0/Module.hxx:51-83`). The module also drives
EAX (`Direct.Sound.EAX.hxx`) and the VoiceManager property set
(`DSPROPSETID_VoiceManager` GUID at `Module.cxx:36`,
`InitializeVoiceManager` at `:824`) — i.e. the game expects 3D buffers and
reverb to be *available*, and the AZHS module degrades gracefully where the
hardware does not support them.

For us: the useful port is the **ring-buffer contract** (32 buffers, 128 slots,
block-align cursor arithmetic, `serve()` pull model) because it defines the
latency and granularity the game's own mixer assumed. The mixer itself must be
written from `nfs4.exe` (see the `re/ida` note in §4).

### 1.6 How much of the game is reimplemented? (answer: none)

| Subsystem | AZHS status |
| --- | --- |
| Renderer modules (THRASH) | **Complete**, 7 backends, byte-compatible ABI |
| Sound module (`eacsnd`) | **Complete** as a DirectSound wrapper; no mixer |
| Window creation / WinMain | Only `AppWindow` accessor to the game's `HWND` global (0x009edaa8) |
| Module loading | **Partial**: `THRASH_opendll`, `iSNDloaddll` reconstructed with real call sites |
| Config parsing | Renderer-side only (`azhs.ini`) |
| Menus / front-end | **Absent** |
| Race / AI / physics / damage | **Absent** |
| Audio mixing / 3D voice allocation | **Absent** (inside nfs4.exe) |
| File system, VIV/QFS/FSH | **Absent** |
| Networking | **Absent** |
| Input (DirectInput) | **Absent** |

`AZHS: Source/AZX/Sound.hxx:31-44` and `SoundModule.hxx:60-80` show the style of
what remains: hard-coded game addresses with `// TODO`
(`static const FUN_00565934 FUN_00565934a = (FUN_00565934)0x00565934;`). Those
stubs are a map of *which* game functions talk to the sound module, nothing more.

### 1.7 What can be ported 1:1 to Rust, and from where

| AZHS artifact | Rust target | Notes |
| --- | --- | --- |
| `Source/AZX/Basic.hxx` (u8..u64, `f32x2/3/4`, `BOOL`, `addr`) | `nfs4-gfx::thrash::types` | trivial; keep `f32x3` layout, add `#[repr(C)]` |
| `Source/AZX/Renderer.Basic.hxx:27-55` pixel-format enum | `Format` enum | **keep numeric values**, they are wire data from `nfs4.exe` |
| `Renderer.Basic.hxx:71-88` `RTLVX`/`RTLVX2` | `TlVertex`, `TlVertex2` | `#[repr(C)]`, 32/40 bytes, assert with `size_of` |
| `RendererModule.Basic.hxx:314-499` state ids | `const enum StateId` | values are ABI |
| `RendererModule.Basic.hxx:103-311` value enums (cull, blend, fog, depth fn, stage blend, stencil) | enums + `From<u32>` | straight copy |
| `RendererModule.Basic.hxx:547` `RendererModuleWindowLock` | `WindowLock` | drop the `RECT` hack, keep `Data/Stride/Format/Width/Height` |
| `RendererModule.Basic.hxx:566/591/620/673` capability structs 5/6/7/8 | `CapsV5..V8` | needed only to build `about()` descriptors |
| `RendererModule.Basic.hxx:754` `RendererModuleDescriptor(2)` | `Descriptor` | 32-byte name, 80-byte device name |
| `Renderer.Basic.hxx:57-63` resolution modes | `ResolutionMode` | only 6 legal modes |
| `Source/R.DirectX.7.0.A/RendererValues.cxx:26-91` defaults | `Defaults` const | verbatim numbers |
| `Renderer.cxx:2656` `InitializeRendererModuleState` | `Renderer::new()` | the initial state vector |
| `Module.cxx:644` `SelectState` dispatch | `Renderer::set_state` | 100+ cases; port the ones the game calls first |
| `Module.cxx:540/2747` read/write rect | `read_rect`/`write_rect` | keep row-loop semantics |
| `Renderer.cxx:3233` `RendererLock` | `Renderer::lock` | |
| `Renderer.hxx:94` `RendererTexture` + `:2840/2905/3413/3459/3562` | `Texture` + `alloc/upload/upload_rect` | the mip-chain re-pack is the fiddly part |
| `Source/R.SoftWare.A/Renderer.cxx:460-620` palette/CLUT expansion kernels | `gfx::swrast` | a complete CPU rasterizer fallback, ~2 kLOC total |
| `Source/S.DirectSound.6.0/Module.cxx:529` `Serve` | `audio::RingBuffer` | pull model |
| `Source/Watcom/*` | *not portable* | MSVC/Watcom linker workaround only |

The software renderer (`R.SoftWare.A`, `Module.cxx` 1,031 + `Renderer.cxx` 1,040
lines) deserves a specific mention: it is a full 16-bit software rasterizer with
CLUT expansion, shading modes, and its own `RendererLambda` dispatch table
(`Renderer.cxx:829` `SelectRendererLambdas`, `:944` `SelectIndexedRendererLambdas`).
It is the best reference for a `wgpu`/`ash` **fallback** path and for
understanding exactly what the flat/Gouraud stages must produce.

---

## 2. OpenNFS

### 2.1 Layout, build, license

`OpenNFS: src/` = 436 files / 433 `.cpp`+`.h` / 36,052 lines (excluding `lib/` submodules).

| Directory | NFS4 relevance |
| --- | --- |
| `src/Loaders` | 5 thin wrappers (120/41/392/32 LOC) that delegate to LibOpenNFS |
| `src/Physics/NFS4` | **the prize**: 37 files, 16 `.cpp` (3,473 lines) + headers (4,882 lines total), ported HS vehicle/AI physics |
| `src/Physics/Shared` | `BodyTypes.h`, `ClassicHandling.h`, `OriginalFloat.h`, `RoadFrameMath.h`, `TorqueCurve.h` |
| `src/Race/NFS4` | 40 headers: AI policy, race rules, ranking, skid marks, wheel effects |
| `src/Race/Agents` | `CarAgent`, `PlayerAgent`, `RacerAgent`, `DriverPolicy.hpp` |
| `src/Audio/NFS4` | engine/track playback, voice pools, bank parameters |
| `src/Renderer/NFS4` | `FogMode.h`, `FogDistance.h`, `HorizonProjection.h`, `WeatherShelter.h` |
| `src/Scene` | `Track`, `Entity`, `GlobalLight`, `Spotlight`, `NFS4TrackIdentity.h` |
| `src/GameState` | `MainMenuState`, `VehicleSelectionState`, `TrackSelectionState`, `RaceLoadState`, `RaceState` |
| `src/UI` | layout-driven ImGui-ish widget set (`UILayoutLoader`) |
| `src/Util` | `ImageLoader`, `Logger`, `NFS3FixedTrig.h`, `NFS3Random.h` |
| `tools/nfs4` | `DriveProbe.cpp`, `RoadProbe.cpp`, `OracleBridge.cpp` + **115 `oracle_*.py`** |
| `test/nfs4` | 14 test files incl. `HandlingTests`, `SimulationTests`, `CarpDataTests` |
| `doc/` | `physics/NFS4.md`, `physics/NFS3.md`, `Rendering.md`, `EngineArchitecture.md`, `RacePresentation.md`, `audio.md`, `LegacyAssets.md` |

Build: CMake. `OpenNFS: CMakeLists.txt:161-185` adds
`src/Physics/NFS4`, links `NFS3Handling NFS4Handling`, then
`add_subdirectory(lib/LibOpenNFS)` + `include_directories(lib/LibOpenNFS/include)`
and `lib/miniaudio`. Missing submodules (`glfw`, `bullet3`, `glew-cmake`,
`g3log`, `freetype2`, `googletest`, `imgui`, `implot`, `tinyobjloader`,
`LibOpenNFS`) mean **this tree does not build as-is**.

**License: MIT** (`OpenNFS: LICENSE`, "Copyright (c) 2015", README "Released
under the MIT License"). LibOpenNFS is a separate repo, also MIT per its own
README (not verifiable locally). Consequences in §2.7.

### 2.2 NFS4 asset loaders — what is here and what is not

Present, and *only* dispatch:

* `OpenNFS: src/Loaders/TrackLoader.cpp:32-33` → `LibOpenNFS::NFS4::Loader::LoadTrack(trackBasePath, conditions)`.
* `OpenNFS: src/Loaders/CarLoader.cpp:31` → `LibOpenNFS::NFS4::Loader::LoadCar(basePath, outPath, version)`.
* `OpenNFS: src/Loaders/MusicLoader.cpp` — **not** a LibOpenNFS wrapper: a
  self-contained EA-ADPCM decoder for `.ASF`/`.MAP`/`.MUS` (with the classic
  credits block for Valery Anisimovich / Dmitry Kirnocenskij / Toni Wilen /
  Jesper Juul-Mortensen). Contains `MAPHeader`, `MAPSectionDef(Record)`,
  `ASFBlockHeader`, `ASFChunkHeader`, `ParseMAP`, `ReadSCHl`, `ParsePTHeader`,
  `DecompressEAADPCM`, and the 20-entry `EATable` prediction-coefficient table
  (`OpenNFS: src/Loaders/MusicLoader.h:7-49`). **This is directly reusable
  knowledge** for `nfs4-assets::audio`.
* `OpenNFS: src/Loaders/MenuTextLoader.cpp` (32 LOC) — text only.

Absent (in LibOpenNFS, not checked out): VIV/QFS/FSH/FRD/COL/FCE/BNK parsing, the
car `PhysicsData` (CARP) struct, texture-coordinate decoding, collision data
structures. What we *can* recover about their shape from the consuming code:

| Type consumed | Evidence |
| --- | --- |
| `LibOpenNFS::Car::PhysicsData` with fields `aiAcc0..7AccelerationTable` (8×14 floats), `velocityToRpmRatio{Manual,Automatic}`, `gearEfficiency{Manual,Automatic}`, `numberOfGears{Manual,Automatic}`, `gearShiftDelay`, `engineMinimumRpm`, `engineRedlineInRpm`, `torqueCurve` (21 samples), `shiftBlipInRpm`/`brakeBlipInRpm` (8), `maximumVelocityOfCar`, `frontDriveRatio`, `gTransferFactor`, `maximumBrakingDeceleration`, `lateralAccelerationGripMultiplier`, `understeerGradient`, `turningCircleRadius`, `frontBiasBrakeRatio`, `frontGripBias`, `aerodynamicDownforceMultiplier`, `spoilerFunctionType`, `gasOffFactor`, `minimumSteeringAcceleration`, `usesAntilockBrakeSystem`, `brakeIncreasingCurve`/`brakeDecreasingCurve` (8 each), `turnInRamp`/`turnOutRamp`, `originalSuspensionStiffness`, `mass` | `OpenNFS: src/Physics/NFS4/NFS4CarpAdapter.h:30-140` |
| `LibOpenNFS::NFS4::CollisionData` with `virtualRoad[]` (`refPt`, `ceilingHeights[]`, `unknown1[0..1]` = lane widths, `unknown2[1..4]` = lane counts / lane mask / side types, `leftWall`, `rightWall`), `blocks[].objectReferences[]` (`pt` in 16.16, `unknown1` signed radius, `globalno`, `collision`), `animatedObjects[]` (`delay`, `collisionCandidate`, `keyframes[].pt/.od`, `vertices`) | `OpenNFS: src/Physics/NFS4/NFS4TrackAdapter.h:11-90` |
| `LibOpenNFS::Track` (generic: per-block entities, textures, lights, camera splines) | `OpenNFS: src/Scene/Track.h:12-40` |
| FRD chunk 4 = 13-byte polygons; FRD bits 2..3 rotation, bits 4..5 U/V mirror, UV pair order 1,0,3,2 | `OpenNFS: src/Physics/NFS4/NFS4TrackAdapter.h:87`, `doc/Rendering.md` "Track texture orientation" |

Task-language correction worth recording: NFS4 has **no `.TRK`/`.COL` files**.
The real layout on disk (`E:\NFS4\DATA\TRACKS\EMPIRE\`) is `TR.FRD` (1.5 MB
geometry+collision), `TR.INI` (presentation config), `TR0.QFS` (textures),
`SKY.QFS`, `TR.CAM` (752 B camera), `TRN.INI`, `HEIGHTS.SIM` (4.9 KB),
`SPDFA.BIN`/`SPDRA.BIN`, and `TR*.CAN`. Cars are `DATA/CARS/<NAME>/CAR.VIV`
(2.4 MB) + `IPSPCHN{B,E}.VIV` speech. Menus are `DATA/MENUS/*.MNU` (200+ files)
with `DATA/TEXT/TEXT.{ENG,FRE,GER}`, fonts `*.FFN`, and `DATA/GAMEART/*.ART` +
`*.FCE` + `*.TGA`. NFS3's `.TRK`/`.COL` naming does not apply.

### 2.3 `src/Physics/NFS4` — the ported High Stakes model

This is the most valuable artifact in either repo: a *behavioural* port annotated
with **187 original-code addresses** (`grep -c '0x00[0-9a-f]\{6\}'` over
`src/Physics/NFS4` + `src/Race/NFS4`). Documented model: `doc/physics/NFS4.md`.

#### 2.3.1 Frequency and stage order

| Rate | Contents |
| --- | --- |
| 64 Hz | world tick: road prep, road/lane/lap bookkeeping, driver controllers, then per-car road response + handling, collisions, physical effects on even ticks, then position/orientation integration |
| 32 Hz | handling sub-step (`NFS4Vehicle.cpp:54-55`, `kHandlingFrequency=32`), AI forces (`NFS4AIControl.h:66`, `NFS4AIDriving.h:21`), tyre-mark emission |
| 48 Hz | predictive wheel probes (`NFS4Simulation.cpp:196`, `kProbePredictionSeconds = 1/48`) |

`NFS4Simulation.h:100-138` declares the entry points and states the ordering
contract in prose; `NFS4Simulation.cpp:268` is `StepSimulation`. The tick rate
lives in two places only: `kPositionStepSeconds = 1/64`
(`NFS4RigidBody.h:10`) and `kHandlingStep = 1/32` (`NFS4Vehicle.cpp:55`).

#### 2.3.2 Handling (`NFS4Vehicle.cpp`, `NFS4Handling.cpp`)

`StepVehicleHandling` (`NFS4Vehicle.cpp:111`, orig `0x00501860`) is the core:
road grip → tyre forces (4 wheels) → yaw resistance → powertrain force →
longitudinal acceleration → velocity/angular integration in the handling frame.
`StepPlayerHandling` (`:90`) gates it: if `disabled` or `roadAlignment < 0.9`,
it skips handling, decays RPM by 500/tick and applies `DampOverturnedMotion`.
Gravity is hard-coded `-9.81` in the handling frame (`:107`).

Notable recovered constants (`NFS4Handling.cpp`):

| Constant | Value | Origin |
| --- | --- | --- |
| surface grip table (32 entries) | `1,1,.75,.8,.98,.8,.75,.95,.75,.75,.98,.95,.95,.8,1,.75,.98,.98,.8,…,.6525` | `SurfaceGrip` `:72-76` |
| assisted-grip multiplier | `1.41` | `CalculateRoadGrip` `:78` |
| tyre grip loss | dry `1/max(28-adj*40,16)`, rain `(1/max(16-adj*32,6))*3`, snow `(1/max(12-adj*24,4))*3`, `adj = tune-0.8` | `TireGripLoss` `:10-17` |
| max tyre slip | `12 - tune*4` | `MaximumTireSlip` `:19-22` |
| medium/high speed steering gates | 13.4 m/s, 26.7 m/s | `SteeringTurns` `:113-114` |
| countersteer | `max(0.85 - speed*0.0056, 0.55)` | `:115-117` |
| steering gain | `1.5`, degrees→turns `0.0027777778450399637`, input scale `1/128` | `:141-143` |
| yaw resistance | `-|ω|*32*(m*invI) * clamp(|v|*0.0125-0.25, 0.1, 1)`, ×0.5 in reverse | `YawResistance` `:147-155` |
| torque sampling | `rpm * 0.002` into a 21-sample curve; engine damage costs 25 % in modes 0 and 2 | `TorqueAtRPM` `:158-165` |
| downforce | `(1-aeroDmg*0.5)*downforce`; rear ×1.5, ×1.75 under braking with adaptive downforce | `CalculateRoadGrip` `:93-105` |
| spoiler function type 1 | `aerodynamicBalance = 0.0694444/(v-11.1757) + 0.0277778` when `v > 11.1757` | `NFS4Vehicle.cpp:118` |

#### 2.3.3 Powertrain and driver input (`NFS4Powertrain.cpp/h`)

`CalibratePowertrain` (orig `0x004fcad0`), `UpdateDrivingDirection`
(`0x004fe800`), `UpdateDriverInput` (`0x004feb60`), `ShiftAutomatically`
(`0x004fe130`), `LimitManualGear` (`0x004fe7a0`), `StepPowertrain` (`0x004ffa20`).
Gear numbering is **reverse = 0, neutral = 1, first = 2**
(`NFS4Simulation.h:10`, `NFS4Vehicle.cpp:10`), max 8 ratios. Tuning is modelled
as slider-relative (`brakeFrontFraction` clamped to `0.3..0.75`,
`NFS4CarpAdapter.h`, `doc/physics/NFS4.md` "The CARP adapter selects manual or
automatic ratios …").

#### 2.3.4 Tyres (`NFS4TireForces.cpp/h`)

`CalculateTireForce` (`0x00500f20`), `ResolveLockedTire` (`0x005008c0`),
`LimitTireForce` (`0x00500ad0`), `HandbrakeGripMultiplier` (`0x00500eb0`,
`0x00500e60`) — the last one is explicitly documented as reproducing "the
original x87 exponential stages", i.e. `F2XM1`-class accuracy, not
`expf`. Front/rear slip are tracked separately with a shared `handbrakeTicks`
and `slipCounter`.

#### 2.3.5 Road geometry and response (`NFS4RoadGeometry.*`, `NFS4RoadResponse.*`)

* `RoadRow` = one virtual-road record: position, basis, ceiling height, left/right
  side type, lane widths/counts, lane mask, walls, forward/reverse recovery
  offsets. `RoadBlock` = 8 rows + AABB + polygons + 8 neighbour indices.
* `RoadPolygon`: 4 vertices in original order, normal, forward, `minZ/maxZ/minX/maxX`
  as bytes (a coarse 0..255 height/depth range), flags, `wallEdges[4]`.
* `QueryRoad` (`0x00439fe0`) keeps the cached-polygon fast path, alternating
  block order, byte-coordinate broad phase, nearest-row tie order and off-road
  fallback codes 2/8. This ordering is *behavioural*: `doc/physics/NFS4.md`
  notes later contacts see updated poses, so candidate order matters.
* `PrepareRoad` (`0x004f4310`), `RefreshRoadFrame` (`0x004f3d60`),
  `HandlingFrame` (`0x004f4c00`), `RoadHeight` (`0x004f3dd0`/`0x004e9a50`),
  `ApplyAerodynamics` (`0x004f60a0`), `RoadClearance` (`0x004f3fc0`, with the
  five-point shape-2 case), `HasCeiling` (`0x004399d0`/`0x00439ab0`),
  `ResolveCeilingContact` (`0x004f5fd0`), `WheelContactPoints` (`0x004f4d90`),
  `ResolveGroundContact` (`0x004f5480`), `ResolveAirborneContacts`
  (`0x004f4f90`). Thresholds `kSteepNormalThreshold = 0.87`,
  `kContactSpeedThreshold = 0.5` (`NFS4RoadResponse.h:9-10`).
* Wheels are always ordered **front-left, front-right, rear-right, rear-left**.

#### 2.3.6 Collision and damage

`NFS4BodyCollision.*`: `PrepareCollisionBody` (`0x004f4a20`),
`ResolveBodyPairImpulse` (`0x0045b4c0`), `SeparateBodyPair` (`0x0045c790`),
`RefineBodyPairNormal` (`0x0045c320`), `SeparateBodyOverlap` (`0x0045c960`,
≤4 steps), `ResolveBodyPair` (`0x0045d610`), `FindBodyPairContact` (`0x0045bc80`),
`ResolveTrackObjects` (`0x0045d740`), `TouchesRoadsideObject` (`0x0045d690`),
`ResolveRoadsideObject`, `BodyCollisionPass` (`0x0045d680`/`0x0045e1b0`).
`NFS4RigidBody.*`: `ApplyCollisionImpulse` (`0x0045ab20`),
`ResolvePointContact` (`0x0045b200`), `ResolveBodyPlane` (`0x0045ba50`),
`CollisionHull` (`0x0045dc20`/`0x0045ba50`, 14-point hull, shapes 0..3),
`IntegrateOrientation` (`0x004f6ef0` + `0x0054b9e0`, with periodic
renormalization every `normalizationTicks = 64`), `LimitAirborneRotation`
(`0x004f5f20`).
`NFS4Damage.*`: `VehicleDamage { suspension[4], wheels[4], aerodynamics, engine }`
in order FL, FR, RR, RL; `ApplyCollisionDamage` (`0x00449b30`).
`NFS4Recovery.*`: `RecoverSimulation` (`0x00448e60`), `RecoverAISimulation`
(`0x00448fc0`, no rollover gate, disables tyres for 32 ticks), `MirrorSimulation`
(`0x0040fa70`), `UpdateWheelRoads` (`0x00449960`),
`ResetRecoveryMotion` (`0x00448680`).

#### 2.3.7 Determinism and x87 fidelity

`src/Physics/Shared/OriginalFloat.h` is a small masterpiece and directly relevant
to a Rust port:

* `OriginalPlanarMagnitude` — `sqrt(x²+z²)` with `frexp`/`ldexp` scaling so the
  x87 extended-exponent / 24-bit-significand behaviour survives.
* `MultiplyOriginalConstant(value, double)` — reproduces "x87 `FMUL` with a
  binary64 memory operand at PC=24", including the double-rounding tie break via
  `std::fma`. Docstring explains why `(float)(double)a*b` is not equivalent.

`NFS4Random.h` reproduces the **Watcom `rand()`** at `0x0054cfec`:
`state = state*0x41c64e6d + 12345`, output `(state >> 16) & 0x7fff`, one shared
stream per session. `doc/physics/NFS4.md` also records that the x87 control word
is set to 24-bit precision at `0x004f814d`, and warns against reassociation /
contraction — i.e. the reference build must compile with `-ffp-contract=off` and
no fast-math, and the Rust port needs the same discipline (or explicit
`mul_add`-free code) if bit-exact traces are a goal.

#### 2.3.8 Fidelity assessment

Genuinely high, with an honest caveat list in `doc/physics/NFS4.md`:
* Verified: handling, contacts, damage, recovery, scheduling — via
  `test/nfs4/{HandlingTests,SimulationTests,RaceRulesTests,SpeedTests,CarpDataTests,
  FedataTests,HeightsTests,OpponentSelectionTests,RaceStatisticsTests}`
  and **115** `tools/nfs4/oracle_*.py` scripts driven through
  `tools/nfs4/{OracleBridge,SimulationOracleBridge,VehicleOracleBridge}.cpp` /
  `DriveProbe.cpp` / `RoadProbe.cpp` against the real executable.
* **Not** verified: non-default tuning, all race modes, spike effects,
  presentation. Grid placement and post-impact prop trajectories are explicitly
  "host policies". Reference binary SHA-256 is pinned (see §4).
* Known deliberate divergence: `0052ae40` returns `+1` for exact ranking ties, so
  replacing its short-field sort with a strict-weak-ordering comparator changes
  behaviour; the port keeps 8-entry setups (original supports 16).

### 2.4 AI (`src/Physics/NFS4/NFS4AI*`, `src/Race/NFS4/*`)

* `NFS4AIControl.*`: `CalculateAIHeading` (`0x0040dfa0`),
  `AIPursuitDirection` (`0x0041b0a0`/`0x0041b110`, 0.4 s lead),
  `SetAIReverse`/`UpdateAIReverse` (`0x0040cf60`/`0x0040d080`),
  `HoldStoppedAI` (`0x0040e340`), `LimitAISlowYaw` (`0x0040d6b0`),
  `AILookaheadLateralSpeed` (`0x0040dd90`, samples the road's right vector two
  rows ahead, includes vertical component on banked roads),
  `UpdateAIGears` (`0x0040d2e0` — the AI selects gears from *desired speed*, a
  separate state machine from the player's throttle-based automatic),
  `UpdateAILateralTarget` (`0x0040fe70`).
* `NFS4AIForces.*`: `AISurfaceGrip` (`0x0040d650`, a separate 24-entry
  dry/rain/snow table), `AIBrakingForce` (`0x0040d550`),
  `AIAccelerationForce` (`0x0040d910`, 112-entry speed-indexed acceleration
  table), `NormalAIDrivingForces` (`0x0040e610`) with tuning defaults from
  `0x0040cd20` (lateral offset gain 5, max lateral target speed 32, max lateral
  acceleration 38, lateral velocity gain 4, heading gain 2.5, max yaw rate 0.8,
  max yaw acceleration 0.8, yaw velocity gain 5, low-speed threshold 22.3515,
  low-speed lateral scale 0.129, low-speed yaw scale 0.012).
* `src/Race/NFS4/` adds the *policy* layer (deliberately separated from forces):
  `AILanePlanner`, `AILanePolicy`, `AIRoadScoring`, `AITrafficScoring`,
  `AIHazardScoring`, `AIManeuverGates/Scoring`, `AISpeedPolicy`,
  `AIHandlingController`, `AIRaceDecision`, `AIRaceSimulation`. Rules of note
  (`doc/physics/NFS4.md`): hazard window 16 rows placed / 14 moving, current row
  and far endpoint excluded; light obstacles skippable; repeated current-lane
  obstacles compound speed reductions.
* `src/Race/Agents/DriverPolicy.h` + `TrackFollowingDriver` define a clean
  `observe → controls` interface; `RacerManager::SetHighStakesDecisionPolicy`
  swaps policy without touching handling/collision order. **This is the
  architecture we want.**

### 2.5 Renderer, scene, shaders — what is NFS4-specific

OpenNFS is an **OpenGL 3.3+/4.x** engine (`src/Renderer/GLTexture`, `GLModel`,
`Shaders/*.cpp` wrapping GLSL in `shaders/*.{vert,frag}`), with a separate
standalone `src/Renderer/vkRenderer.{h,cpp}` + `shaders/vk/shader.{vert,frag}`
— an *independent* Vulkan triangle demo, not the engine path. Do not mistake it
for a Vulkan backend.

Pipeline shape: `Renderer` → per-feature renderers (`TrackRenderer`,
`CarRenderer`, `SkyRenderer`, `WeatherRenderer`, `ShadowMapRenderer` (CSM),
`SkidMarkRenderer`, `VehicleParticleRenderer`, `MiniMapRenderer`,
`RaceHudRenderer`, `GfxTextRenderer`, `DebugRenderer`) consuming
`Scene::{Track,Entity,GlobalLight,Spotlight}`. Track geometry is split into
per-block entities culled by an `AABBTree` (`Scene/Track.h:32`), textures are
uploaded into a **`sampler2DArray`** with per-layer edge padding and mipmaps
(`shaders/TrackShader.frag:20`, `doc/Rendering.md` "Texture arrays pad each layer
…").

NFS4-specific pieces worth lifting:
* `src/Renderer/NFS4/HorizonProjection.h` — `ProjectHorizon` (`0x004ca730`),
  16 panels, circumference `6.283180236816406`, angle period `6.283184714`,
  documented as "a horizontal, camera-facing strip, not a cylinder". This is the
  code that consumes `TR.INI [strip] hrzAngle/hrzfRadius/hrzBottomYOff/…`.
* `src/Renderer/NFS4/FogMode.h` — `FogMode{Disabled,Full,ExcludeClouds}`,
  `EffectiveFogMode` (`0x00442760`, gated on driver `FogSupport`),
  `CloudFogEnabled` (`0x004ce1a0`).
* `src/Renderer/NFS4/FogDistance.h`, `WeatherShelter.h`.
* `src/Scene/NFS4TrackIdentity.h` — the **original 19-entry track-order table at
  `0x005ba21c`**: `hills, germany, coastal, park, france, uk, snowy, gt1, gt2,
  gt3, hometown, redrock, atlantic, rockypas, country, lostcany, aquatica,
  summit, empire`. Needed by AI and audio asset selection.
* `doc/Rendering.md` is the best prose reference for NFS4 presentation
  behaviours we would otherwise have to re-derive: FRD texture rotation/mirror
  bits, texture sequences (NFS4 advances through consecutive texture slots, and
  **scrolling UV effects are still unsupported**), `<additive>` FSH/QFS
  attachments for emissive geometry, and an extremely detailed *skid-mark*
  spec with routine-level citations (`00539950`, `005399b0`, `00539a70`,
  `00521b00`, `00521e80`, `00533a80`, `0044b9f0`, `004497d0`, `0044b820`) and
  constants (0.18 m half-width, ×2.25 for ground, opacity 15..143, UV repeat
  `round-even(2*len)` clamped 1..15, Y lift 0.075 m, 1/256 m quantization,
  512-quad pool per block, `skd0`/`skd1`/`skdg` from `data/gameart/sfx.fsh`).

### 2.6 Audio

`src/Audio` uses `miniaudio` through `AudioOutput` + `PcmQueue`
(`lib/miniaudio` is a submodule, present as a directory but contents unverified).
`RaceAudio` (`src/Audio/RaceAudio.h`) composes `NFS4::EnginePlayback`,
`TrackPlayback`, `NearbyCars`, `StartingGridEngine`, `MusicSelection`, plus
`OneShotBank`, `StreamingMusic`, `SkidPlayback`. `doc/audio.md` (63 lines) is the
design note. Unlike AZHS, OpenNFS **does** own the mixer, so
`src/Audio/NFS4/{EngineLayers,BankPitch,BankVolume,SpeakerLevels,VoiceEnvelope,VoiceAllocation}.h`
are useful reference for our own mixer — but they are re-authored, not recovered
from `nfs4.exe`, so they are *not* evidence of original behaviour.

### 2.7 Licensing and reuse

| Source | License | Reuse |
| --- | --- | --- |
| OpenNFS `src/`, `shaders/`, `doc/`, `tools/`, `test/` | **MIT** (c) 2015 | code may be ported with attribution + license text |
| OpenNFS `lib/LibOpenNFS` | MIT per upstream README, **not present locally** | must be re-read before copying |
| AZHS `Source/` | **MIT** (c) 2023 Americus Maximus | code may be ported with attribution |
| AZHS content | reverse-engineered from retail DLLs | MIT covers the *code*; the underlying binaries remain EA's |
| `nfs4.exe`, `eacsnd.dll`, `vulkana.dll`, `DATA/**` | proprietary | reference only, never redistributed |
| Bullet3 / GLFW / GLEW / g3log / freetype / gtest / miniaudio / imgui | zlib/MIT/BSD/Apache | our crates use Rust equivalents |

Practical rule for `nfs4`: the MIT grants are compatible with our
`MIT OR Apache-2.0` workspace. We can translate algorithms and structures
directly, provided we (a) keep per-file attribution headers noting the origin,
(b) do not copy `LibOpenNFS` code we have not read, and (c) never vendor game
binaries or extracted art. A `NOTICE`/`docs/research/ATTRIBUTION.md` listing
"AZHS (MIT, Americus Maximus)" and "OpenNFS (MIT)" per ported file is the cheap,
correct thing to do.

---

## 3. Adoption plan for `D:\GitHub\nfs4\crates`

Snapshot taken 2026-12-11 11:45 while the tree was being scaffolded by other
workstreams — re-check line counts before citing them, but the shape below is
what the plan must fit:

| Crate | State at snapshot | What is actually there |
| --- | --- | --- |
| `nfs4-vfs` | **working** (537 lines) | `GameData` root handle + `resolve/read/open_viv/read_archive_member`, `VivArchive` (BIGF), `decompress_qfs` |
| `nfs4-gfx` | **working** (~1.8 kLOC) | `thrash::{Rvx, Texture, ThrashState, ThrashDriver}` + `renderer::Renderer` (ash 1.1: instance/device/swapchain, `create_texture`, `push_vertices`, `push_indices`, `draw_range`, `draw`), WGSL `shaders/thrash.wgsl` compiled to SPIR-V by `build.rs` (naga); `Rvx` layout is unit-tested (`size_of == 32`) |
| `nfs4-engine` | viewer-level (~210 lines) | `camera`, `scene` (demo mesh), `Engine` frame loop with HUD and FPS |
| `nfs4` | 192 lines | SDL3 window, clap args (`--game`, `--track`, `--width/--height`, fullscreen) |
| `nfs4-assets` | **stub** (`//! stub`, 1 line) | nothing yet |
| `nfs4-tools` | **stub** (`fn main() {}`) | nothing yet |

So the platform + driver milestone is already done; the critical path has moved
to assets, and `nfs4-assets`/`nfs4-tools` being empty is now the blocker.

### 3.1 Subsystem → crate map

`(exists)` = module already present; `(new)` = to be created. Order column is the
recommended build order from the snapshot.

| Subsystem | Target | Source of truth | Order |
| --- | --- | --- | --- |
| BIGF/VIV, QFS | `nfs4-vfs` (exists) | our own code + real data | done, needs validation |
| Install discovery, case-insensitive paths, `nfs4.ini`/`thrash.ini` | `nfs4-vfs::install` (new) | `E:\NFS4\nfs4.ini`, `drivers/*/thrash.ini`, `--game` arg | 1 |
| FSH (QFS image container: P8+CLUT, DXT, `<additive>`) | `nfs4-assets::fsh` (new) | `OpenNFS: doc/Rendering.md`; LibOpenNFS absent → self-derive | **2** |
| FRD track: chunk table, 13-byte polygons, virtual road, collision blocks, animated objects | `nfs4-assets::frd` (new) | `NFS4TrackAdapter.h` field usage + `re/ida` | **2** |
| `TR.INI` presentation config (horizon, clouds, lightning, fog regions) | `nfs4-assets::track_ini` (new) | real `TR.INI` files | 3 |
| Car VIV → FCE/geometry/physics (CARP) | `nfs4-assets::car` (new) | `NFS4CarpAdapter.h` field list | 3 |
| CARP → tuning structs | `nfs4-engine::tuning` (new) | `NFS4CarpAdapter.h` (near-verbatim port) | 3 |
| FRD → `RoadScene`/`RoadRow`/`RoadPolygon` | `nfs4-engine::road` (new) | `NFS4RoadGeometry.h`, `NFS4TrackAdapter.h` | 4 |
| Road queries: `query_road`, `contact_frame`, walls/ceiling | `nfs4-engine::road::query` (new) | `NFS4RoadGeometry.cpp`, `NFS4RoadResponse.cpp` | 4 |
| THRASH ABI types + full state table | `nfs4-gfx::thrash` (exists, **incomplete state table**) | **AZHS** `RendererModule.Basic.hxx`, `Renderer.Basic.hxx` | 1 |
| THRASH `clip`, `lock/read/write rect`, `tupdaterect`, guard bands, `RTLVX2` | `nfs4-gfx::thrash` (new methods) | **AZHS** `Module.cxx:111/454/540/2747`, `Renderer.cxx:3233` | 5 |
| Vulkan backend | `nfs4-gfx::renderer` (exists) | our own code | done |
| Software rasterizer fallback | `nfs4-gfx::backend::sw` (new) | AZHS `R.SoftWare.A` | later |
| Physics: rigid body, contacts, collision | `nfs4-engine::physics::body` (new) | `NFS4RigidBody.*`, `NFS4BodyCollision.*` | 6 |
| Physics: road response, handling, tyres, powertrain | `nfs4-engine::physics::{road,handling,tires,powertrain}` (new) | `NFS4RoadResponse.*`, `NFS4Vehicle.*`, `NFS4TireForces.*`, `NFS4Powertrain.*`, `NFS4Handling.*` | 6 |
| Physics: damage, recovery | `nfs4-engine::physics::{damage,recovery}` (new) | `NFS4Damage.*`, `NFS4Recovery.*` | 7 |
| Determinism: original RNG, x87 helpers | `nfs4-engine::math::{rng,x87}` (new) | `NFS4Random.h`, `OriginalFloat.h` | **before 6** |
| AI forces + controller | `nfs4-engine::ai` (new) | `NFS4AIForces.*`, `NFS4AIControl.*`, `NFS4AIDriving.*` | 8 |
| AI policy (lanes, hazards, traffic) | `nfs4-engine::ai::policy` (new) | `src/Race/NFS4/*` | 9 |
| Race rules, ranking, statistics | `nfs4-engine::race` (new) | `RaceRules.h`, `RaceRanking.h`, `RaceStatistics.h`, `OpponentSelection.h` | 8 |
| Skid marks / particles | `nfs4-engine::effects` (new) | `src/Race/NFS4/SkidMarks.h`, `WheelEffects.h`; `doc/Rendering.md` | 9 |
| Menus (data-driven `.MNU`) | `nfs4-engine::ui` (new) | real `DATA/MENUS/*.MNU` | 11 |
| Audio mixer | `nfs4-engine::audio` (new) | AZHS ring-buffer contract + `nfs4.exe` | 10 |
| ASF/EA-ADPCM music decode | `nfs4-assets::audio` (new) | **OpenNFS `MusicLoader.cpp`** | 5 |
| Track/car dumpers, oracle harness | `nfs4-tools` (new) | OpenNFS `tools/nfs4/*` | alongside 2 |

### 3.2 What to port first (and why that order)

The driver already exists, so the order that "unblocks everything" has changed:

1. **`nfs4-assets::fsh` + `nfs4-assets::frd`** — everything visible and
   everything physical hangs off these two. Both must be derived from real data
   (`E:\NFS4\DATA\TRACKS\EMPIRE\TR0.QFS`, `SKY.QFS`, `TR.FRD`) because
   LibOpenNFS is unavailable. Build `nfs4-tools` first as a thin CLI
   (`dump-fsh`, `dump-frd`) so the parsers are exercised outside the engine.
2. **`nfs4-engine::road` + `track_ini`** — port `NFS4RoadGeometry.h` and
   `RoadsFromTrack` almost line-for-line; it is small, it is the only thing the
   physics and the AI both need, and it lets the viewer draw a real track row
   instead of the demo scene.
3. **`nfs4-engine::math::{rng, x87}`** — settle RNG and float semantics before
   any physics file is translated; retrofitting `MultiplyOriginalConstant`
   discipline later is expensive.
4. **`nfs4-gfx::thrash` completeness pass** — add the ABI pieces the game
   actually leans on and the current driver does not expose yet: `clip`
   (viewport), `lock_window`/`unlock_window`/`read_rect`/`write_rect`,
   `tupdate`/`tupdaterect`, guard bands, `RTLVX2`, per-vertex fog alpha (the
   specular byte), `talloc`-style format+palette arguments, and the full
   `RENDERER_MODULE_STATE_*` table (see §3.3).
5. **Physics body + road response**, then handling/tyres/powertrain, then
   damage/recovery. Port in the order `NFS4RigidBody` → `NFS4RoadResponse` →
   `NFS4Vehicle` → `NFS4TireForces`/`NFS4Powertrain`/`NFS4Handling` →
   `NFS4BodyCollision` → `NFS4Damage`/`NFS4Recovery`, because that is the call
   order and each file's tests in `OpenNFS: test/nfs4` map onto one of them.
6. **AI**, then race rules, then audio, then menus.

### 3.3 Review notes on the current scaffolding

Raised now so they are cheap to fix:

* **THRASH state numbering diverges from AZHS.** `crates/nfs4-gfx/src/thrash.rs`
  defines `state::{TEXTURE_FILTER=1, TEXTURE_BLEND=2, TEXTURE_ADDRESS=3,
  ZBUFFER=4, ZWRITE=5, CULL=6, FOG=7, ALPHA_BLEND=8, ALPHA_TEST=9, SHADE=10}`,
  which is *not* the original numbering (`SELECT_TEXTURE=1`, `SELECT_CULL_STATE=2`,
  `SELECT_DEPTH_STATE=4`, `SELECT_SHADE_STATE=6`, `SELECT_TEXTURE_FILTER_STATE=7`,
  `SELECT_ALPHA_BLEND_STATE=10`, `SELECT_TEXTURE_ADDRESS_STATE=13`,
  `SELECT_FOG_STATE=21`, `SELECT_ALPHA_TEST_STATE=36`,
  `SELECT_DEPTH_BUFFER_WRITE_STATE=57` — all in `RendererModule.Basic.hxx:314-499`).
  Nothing breaks today because no retail binary talks to us, but keeping the AZHS
  values costs nothing, makes every future state lookup copy-pasteable from AZHS,
  and lets us diff our state trace against a real `vulkana.dll` log. Recommend
  renaming to `StateId` with AZHS values plus an alias module for current names.
* **`draw_mesh`/`draw_range` take a `tint`** (`[f32; 4]`). Useful for the viewer,
  but it is not a THRASH concept; keep it strictly in the engine layer so the
  driver surface stays honest.
* **`Rvx::from_clip` converts clip→screen on the CPU.** Correct for our own
  engine, but the retail game hands the driver *already* screen-space `xyz` +
  `rhw`. Keep both constructors and document which one mirrors the ABI; do not
  let the engine's convenience path become the definition of `Rvx`.
* **`nfs4-assets` and `nfs4-tools` are stubs** while `nfs4` already accepts
  `--track`. Either make `--track` fail loudly with "asset layer not
  implemented" or land the FSH/FRD parsers before the flag exists; a silently
  ignored argument is the worst option.
* **No determinism module yet.** Add `nfs4-engine::math::rng` (Watcom LCG) before
  any gameplay code, so nothing is tempted to call an OS RNG.

### 3.4 Explicit non-goals (for now)

* Loading the retail `d3da.dll`/`vulkana.dll` through the Rust engine — the
  `thrash.ini` mechanism should be *documented* and *skipped*; we implement the
  ABI natively.
* `.MNU` front-end parity — 200+ data-driven layouts; do it after in-race works.
* Networking (`WSOCK32` imports in `nfs4.exe`: 25 symbols) — nothing in either
  reference project covers it; AZHS and OpenNFS both ignore it.

---

## 4. Must be verified against the real game data in `E:\NFS4`

**The reference binary matches.** `sha256(E:\NFS4\nfs4.exe)` =
`17a0f96c3bcfb94fc72d31a429ef56e14ec028e4a6ed1f692cdd8efc0b762980`, which is
*exactly* the hash OpenNFS pins in `doc/physics/NFS4.md` and `doc/Rendering.md`.
So every address OpenNFS cites is valid for our copy — and I verified 11 of them
resolve in our own IDA export (`re/ida/out/functions.json`, image base
`0x400000`, 6,369 functions):

| Address | OpenNFS routine | Our IDB |
| --- | --- | --- |
| `0x004ff580` | `ResetVehicleHandling` | `sub_4FF580`, 292 B |
| `0x00501860` | `StepVehicleHandling` | `sub_501860`, 2,818 B |
| `0x00448680` | `ResetRecoveryMotion` | `sub_448680`, 481 B |
| `0x00439fe0` | `QueryRoad` | `sub_439FE0`, 1,557 B |
| `0x004fcad0` | `CalibratePowertrain` | `sub_4FCAD0`, 2,688 B |
| `0x004fe800` | `UpdateDrivingDirection` | `sub_4FE800`, 862 B |
| `0x00500f20` | `CalculateTireForce` | `sub_500F20`, 1,426 B |
| `0x0045b4c0` | `ResolveBodyPairImpulse` | `sub_45B4C0`, 1,414 B |
| `0x004ca730` | `ProjectHorizon` | `sub_4CA730`, 511 B |
| `0x0040d910` | `AIAccelerationForce` | `sub_40D910`, 1,151 B |
| `0x00449960` | `UpdateWheelRoads` | `sub_449960`, 451 B |

Checklist, grouped by risk:

**A. Formats we must derive ourselves (LibOpenNFS unavailable)**
1. **FRD** — chunk directory, then confirm against
   `DATA/TRACKS/<19 tracks>/TR.FRD`. First 16 bytes of `EMPIRE/TR.FRD` are
   `58 00 EF BE | 00 CD 22 AE C8 A1 BE 01 | 00 CD 22 AE C8 A1 BE 01` (two
   8-byte timestamps + `u16 0x0058`). Confirm: chunk count/size table, chunk 4 =
   13-byte polygons, chunk 5 virtual road (0x50/0x51 side types at
   `virtualRoad[i].unknown2[4]`), FRD bits 2..3 rotation / 4..5 mirror.
2. **FSH/QFS** — every track's `TR0.QFS`, `SKY.QFS`, car `CAR.VIV` members.
   Verify P8+CLUT vs DXT, `<additive>` marker, mip presence, and that
   `decompress_qfs` round-trips all of them (our `qfs.rs` claims a 17-bit window;
   test on the largest `TR0.QFS` = 346,611 B for `EMPIRE`).
3. **CARP / performance block** — 0x2a4..0x460 offsets and the 67..74 descriptor
   sections used by `NFS4CarpAdapter.h`; cross-check each field against the
   `carp.txt` member *inside* `DATA/CARS/<name>/CAR.VIV` (readable as text) and
   against the table at `0x005bd414` in the IDB.
4. **VIV** — our parser already matches: `PLAC.VIV` = `BIGF`, size `0x00078D44`,
   `10` entries, data offset `0xC8`, first entry `(0xC8, 0x93, "carp.txt")`.
   Verify the same on `CAR.VIV` (2.4 MB, many more entries) and on the
   `IPSPCHN*.VIV` pair.
5. **`TR.INI`** — parse `[strip]`, `[clouds]`, `[lightning]`, `[fog]` for all 19
   tracks and confirm every key is consumed by something (the horizon and fog
   code paths above). `EMPIRE` uses `hrzAngle=0.61`, `hrzfRadius=1500`,
   `fogNumRegions=12`.
6. **`HEIGHTS.SIM`, `TR*.CAN`, `TR.CAM`, `SPDFA/SPDRA.BIN`, `TRN.INI`** — sizes
   are known (4,920 / 128–3,630 / 752 B) but semantics are not; leave stubs and
   revisit.

**B. Behaviour we cannot get from either repo (must come from `nfs4.exe` +
our `re/ida` IDB)**
7. **The game's own mixer** — AZHS's `eacsnd` replacement proves the *pull*
   contract (32 buffers / 128 slots / block-align cursors) but the voice
   allocation, 3D positioning and EAX reverb are inside `nfs4.exe`. The IDB has
   the sound functions (AZHS even records some as constants:
   `0x00565934` data acquire, `0x00564e04` stop, `0x00548c50`/`0x00548c14`,
   `0x00564f70` position, `0x00548c58` resample).
8. **Front-end / `.MNU` semantics** — 200+ files in `DATA/MENUS`, plus
   `TEXT.ENG`, `*.FFN` fonts, `DATA/FEART`. No reference implementation exists;
   `RE_LOAD`/`DATA/GAMEART` will need its own survey.
9. **Renderer device enumeration semantics** — how `nfs4.exe` picks a device from
   `about()` (the descriptor `Caps` bits, `Signature` `D3D7`/`IRTS`/`3DFX`,
   `DXV`), and what it does when `_THRASH_is()` returns 85 vs 100 vs 1400.
   Derivable from the IDB around the `GetProcAddress` block.
10. **Guard-band expectations** — what the game does with the values it queries
    via state 63, and hence how wide our virtual screen must be to avoid
    over-culling.
11. **Pad/read-back usage** — how often `readrect` is used (front-end fade /
    screenshot?), because it forces a GPU→CPU sync in a modern backend.

**C. Determinism harness**
12. Port OpenNFS's oracle approach: `tools/nfs4/OracleBridge.cpp` +
    `oracle_*.py` compare individual routines against the pinned executable. Our
    `re/ida/out/{functions,strings,callgraph,imports}.json` (6,369 functions,
    14,160 call edges) plus `re/ida/out/pseudocode/*.c` (80 files) are a ready
    foundation — but note that only a handful of the physics addresses above are
    already dumped, so the dump list should be driven by the port order in §3.2.
13. Freeze `nfs4.exe` hash + `re/ida/out/meta.json` in CI so "the oracle changed"
    is detectable.

**D. Data we must never assume stable**
14. Track directory names and the 19-entry order table (`0x005ba21c`) — the
    engine must fail loudly on an unknown track rather than guess, exactly as
    `NFS4TrackIdentity.h` does (it throws).

---

## 5. Appendix — evidence index

| Claim | Evidence |
| --- | --- |
| OpenNFS/LibOpenNFS not checked out | `OpenNFS: lib/LibOpenNFS/` empty; `OpenNFS: .gitmodules` entry |
| OpenNFS MIT | `OpenNFS: LICENSE`; README "Released under the MIT License" |
| AZHS MIT | `AZHS: LICENSE` |
| AZHS has no game logic | 139 files / 41,612 LOC under `AZHS: Source/`; no VIV/QFS/FSH/FRD symbols |
| AZHS renderer set | `AZHS: AutoZone.sln` project list; `AZHS: README.MD` "Renderer Modules" |
| THRASH ABI | `AZHS: Source/AZX/RendererModule.{Import,Export}.hxx`, `RendererModule.Basic.hxx` |
| THRASH export ordinals + duplicate names | `AZHS: Source/R.DirectX.7.0.A/Renderer.Module.MSVC.def:1-20`; `Source/Watcom/Main.cxx` comment block |
| `RVX` intentionally opaque | `AZHS: Source/AZX/Renderer.Basic.hxx:67-88` (declared, never defined) |
| Pre-transformed vertex stream | `AZHS: Source/R.DirectX.7.0.A/Renderer.cxx:1783` (`SelectRendererTransforms`), `:3911` (`RenderTriangle`, `RTLVX` casts) |
| Initial state vector | `AZHS: Source/R.DirectX.7.0.A/Renderer.cxx:2656-2771` |
| `azhs.ini` keys/defaults | `AZHS: Source/AZX/RendererModule.Settings.hxx:27-46`, `azhs.ini` |
| `thrash.ini` loader protocol | `E:\NFS4\nfs4.ini` (`ThrashDriver=vulkan`), `E:\NFS4\drivers\vulkan\thrash.ini` (`[THRASH] File=vulkana.dll`), `strings E:\NFS4\nfs4.exe` (`thrash.ini`, `THRASH_DRIVERNAME`) |
| THRASH ABI in the wild | `strings E:\NFS4\drivers\vulkan\vulkana.dll` → 40 `_THRASH_*@N` exports; `strings E:\NFS4\nfs4.exe` → imported subset |
| `eacsnd` ABI + ring buffer | `AZHS: Source/AZX/SoundModule.Import.hxx:66-90`, `Source/S.DirectSound.6.0/Module.cxx:529`; `strings E:\NFS4\eacsnd.dll` (`_iSNDdirect*@N`) |
| Reference exe hash | `sha256sum E:\NFS4\nfs4.exe` = `17a0f96c…b762980`, identical to OpenNFS's pinned hash |
| Address cross-check | `nfs4: re/ida/out/functions.json` (see table in §4) |
| Physics model + constants | `OpenNFS: src/Physics/NFS4/*`, `doc/physics/NFS4.md` |
| x87 / RNG determinism | `OpenNFS: src/Physics/Shared/OriginalFloat.h`, `src/Physics/NFS4/NFS4Random.h` |
| AI separation of forces vs policy | `OpenNFS: src/Race/Agents/DriverPolicy.h`, `src/Physics/NFS4/NFS4AIForces.h`, `doc/physics/NFS4.md` |
| NFS4 presentation specifics | `OpenNFS: src/Renderer/NFS4/*`, `src/Scene/NFS4TrackIdentity.h`, `doc/Rendering.md` |
| Track data layout | `ls E:\NFS4\DATA\TRACKS\{EMPIRE,…}`; `TR.INI` header; `xxd -l 160 TR.FRD` |
| Our VIV parser correctness | `nfs4: crates/nfs4-vfs/src/viv.rs:1-60` vs `xxd -l 96 E:\NFS4\DATA\PLAC.VIV` |
