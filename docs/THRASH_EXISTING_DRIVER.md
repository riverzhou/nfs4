# The existing Vulkan THRASH driver (`E:\NFS4\drivers\vulkan\vulkana.dll`)

Status: binary analysis, 2026-12-11. The game installation was treated as read-only; all work was
done on copies under `tools/research/work/`.

## 1. Verdict

`vulkana.dll` is **not a proxy or a chainloader**. It is a native 32-bit Windows DLL that exports
the THRASH entry points and implements them directly on Vulkan (`vulkan-1.dll`), with
game-specific patches applied to `nfs4.exe`. It imports no D3D/DirectDraw and loads no other
THRASH driver. It is best described as a **THRASH-to-Vulkan translator plus a compatibility
shim for one specific NFS4 executable build**.

It is usable as a behavioral reference and as proof that the ABI in `docs/THRASH_API.md` is
sufficient to run the game, but it is not a generic implementation: it assumes the 2016
`nfs4.exe` (and `nfshsgame.exe`/`nfshs.exe` names), patches hard-coded virtual addresses, and
returns no-op/`1` for several front-end entry points.

## 2. File identity

| Property | Value |
|---|---|
| Path | `E:\NFS4\drivers\vulkan\vulkana.dll` |
| Size | 632,320 bytes |
| SHA-256 | `9c5afe8fb4edc7001d6b3721ab1217d0cbbcd178d5cd0e2980f339f94f72be9f` |
| Format | PE32, i386, DLL, Windows GUI |
| Image base | `0x10000000` |
| Entry point | RVA `0x457A5` |
| PE timestamp | 2026-10-15 09:56:01 UTC (`0x6AD0A331`) |
| Linker | MSVC 14.44 (`MajorLinkerVersion=14`, `Minor=44`) |
| Debug directory | absent (stripped; no PDB path) |
| Version resource | FileVersion/ProductVersion `2026.10.15.4` |

Version resource strings (RVA `0x10DA060`):

```
CompanyName       Ultra Jericho
FileDescription   Vulkan Thrash Driver
FileVersion       2026.10.15.4
InternalName      vulkana
LegalCopyright    Copyright (C) 2026
OriginalFilename  vulkana.dll
ProductName       NFS4 Vulkan Driver
ProductVersion    2026.10.15.4
Comments          Vulkan graphics driver for Need for Speed: High Stakes
```

The Rich header records MSVC toolset builds 30154 / 33145 / 35228 and product IDs 255/256/257/258/265;
35228 corresponds to a Visual Studio 2022-era toolchain. The timestamp and version resource agree
(2026-10-15), so the PE header date is genuine, not a stale link artifact.

## 3. PE layout

| Section | RVA | Virtual size | Raw size | Notes |
|---|---:|---:|---:|---|
| `.text` | 0x1000 | 0x67A6C | 0x67C00 | code |
| `.rdata` | 0x69000 | 0x213B6 | 0x21400 | imports, exports, strings |
| `.data` | 0x8B000 | 0x104D3B4 | 0x9C00 | 17 MiB virtual, ~39 KiB raw; the rest is zero-fill/BSS |
| `.fptable\x80` | 0x10D9000 | 0x80 | 0x200 | MSVC EH continuation table (`/guard:ehcont`) |
| `.rsrc` | 0x10DA000 | 0x3D8 | 0x400 | version resource |
| `.reloc` | 0x10DB000 | 0x6F64 | 0x7000 | base relocations |

`SizeOfImage` is `0x10E2000` (~17.7 MiB), dominated by the `.data` zero-fill. There is no embedded
SPIR-V: the file contains zero occurrences of the SPIR-V magic `03 02 23 07`; shaders are loaded
from disk.

TLS directory (`0x85900`): `StartRaw=0x10086A2C`, `EndRaw=0x10086A35`, `AddressOfIndex=0x10095000`,
`AddressOfCallbacks=0` — **no TLS callbacks**.

## 4. Imports

Three modules, 204 imported functions:

| DLL | Count | What it is used for |
|---|---:|---|
| `vulkan-1.dll` | 84 | device/instance/swapchain/WSI, pipelines, descriptors, buffers, images, queries |
| `KERNEL32.dll` | 97 | static CRT, file I/O, `VirtualProtect`, `GetPrivateProfileStringA`, `QueryPerformanceCounter`, `LoadLibraryExW`, `GetProcAddress` |
| `USER32.dll` | 23 | window enumeration/monitor info, `SetWindowPos`, `GetClientRect`, `IsWindow`, `GetAsyncKeyState` |

Notable absences: `d3d*.dll`, `ddraw.dll`, `dxgi.dll`, `opengl32.dll`. The DLL talks Vulkan
directly. It obtains extended Vulkan entry points (e.g. `vkEnumerateInstanceVersion`,
`vkGetPhysicalDeviceFeatures2`, `vkAcquireFullScreenExclusiveModeEXT`,
`vkWaitForPresentKHR`) through `vkGetInstanceProcAddr`/`vkGetDeviceProcAddr`, so they do not
appear in the import table.

The `KERNEL32!GetPrivateProfileStringA` import is how `vulkan.ini` is read; `VirtualProtect` is
used by the game-patch helper; `CreateFileW`/`ReadFile` load the SPIR-V files.

## 5. Exports

48 entries (ordinal base 1): one private diagnostic plus 47 THRASH names. The complete machine
-readable table is `tools/research/vulkana_exports.json`; this is the human summary.

| Ord | Name | RVA | Size | Behavior (from Hex-Rays) |
|---:|---|---:|---:|---|
| 1 | `NFS4_GetFrameProbeStats` | 0x12280 | 196 | cdecl `(void* out, int size=80)`; fills 80 bytes; returns 1/0 |
| 2 | `_THRASH_about@0` | 0x1DDB0 | 561 | builds descriptor (D3D8/115/208), advertises mode 1=640×480, installs perspective/lens-flare hooks |
| 3 | `_THRASH_clearwindow@0` | 0x1E230 | 772 | clears current viewport/colour+depth |
| 4 | `_THRASH_clip@16` | 0x1E540 | 76 | sets viewport/scissor |
| 5 | `_THRASH_createwindow@16` | 0x1E590 | 30 | logs, returns 1 (no user window) |
| 6 | `_THRASH_destroywindow@4` | 0x1E5B0 | 30 | logs, returns 1 |
| 7 | `_THRASH_drawline@8` | 0x1E5D0 | 36 | submits line |
| 8 | `_THRASH_drawlinemesh@12` | 0x1E600 | 32 | indexed lines |
| 9 | `_THRASH_drawlinestrip@12` | 0x1EDC0 | 28 | indexed strip |
| 10 | `_THRASH_drawlinestrip@8` | 0x1E620 | 28 | strip |
| 11 | `_THRASH_drawpoint@4` | 0x1E640 | 30 | point |
| 12 | `_THRASH_drawpointmesh@12` | 0x1E660 | 30 | indexed points |
| 13 | `_THRASH_drawpointstrip@8` | 0x1E680 | 30 | points |
| 14 | `_THRASH_drawquad@16` | 0x1E6A0 | 65 | quad, with culling |
| 15 | `_THRASH_drawquadmesh@12` | 0x1E6F0 | 493 | indexed quads; 32-byte stride |
| 16 | `_THRASH_drawsprite@8` | 0x1E8E0 | 322 | expands two corners, submits quad |
| 17 | `_THRASH_drawspritemesh@12` | 0x1EA30 | 465 | indexed sprites |
| 18 | `_THRASH_drawtri@12` | 0x1EC10 | 32 | triangle |
| 19 | `_THRASH_drawtrifan@12` | 0x1EDE0 | 8 | **stub `mov eax,1; ret 0xc`** (shares `drawtristrip@12`) |
| 20 | `_THRASH_drawtrifan@8` | 0x1EC30 | 28 | fan |
| 21 | `_THRASH_drawtrimesh@12` | 0x1EC50 | 168 | indexed triangles |
| 22 | `_THRASH_drawtristrip@12` | 0x1EDE0 | 8 | **stub** (same RVA as 19) |
| 23 | `_THRASH_drawtristrip@8` | 0x1ED00 | 179 | strip |
| 24 | `_THRASH_flushwindow@0` | 0x1EE00 | 16 | flush with mode 8; returns 1 |
| 25 | `_THRASH_getstate@4` | 0x1EE10 | 29 | reads `state[0x11097278]`; returns 1 for out-of-range |
| 26 | `_THRASH_getwindowtexture@4` | 0x1EE30 | 30 | logs, returns 1 |
| 27 | `_THRASH_idle@0` | 0x1EE50 | 6 | returns 1 |
| 28 | `_THRASH_init@0` | 0x1EF50 | 978 | DPI setup, logging, MAD/movie patches, returns 1 |
| 29 | `_THRASH_is@0` | 0x1F330 | 6 | returns **100** unconditionally |
| 30 | `_THRASH_lockwindow@0` | 0x1FFA0 | 6 | returns `&lock_descriptor` (`0x1008F0F0`) |
| 31 | `_THRASH_pageflip@0` | 0x1FFB0 | 440 | per-frame acquire/submit/present, pacing, movie hooks |
| 32 | `_THRASH_readrect@20` | 0x20170 | 35 | GPU readback via `sub_10037AB0`, returns 0/1 |
| 33 | `_THRASH_readrect@24` | 0x1EDF0 | 8 | **stub `mov eax,1; ret 0x18`** (shares `writerect@24`) |
| 34 | `_THRASH_restore@0` | 0x201A0 | 234 | rebuilds presentation chain; returns 1 |
| 35 | `_THRASH_selectdisplay@4` | 0x20290 | 8 | returns 1 (shares `unlockwindow`) |
| 36 | `_THRASH_setstate@8` | 0x20490 | 1946 | stores values, handles subset, mostly returns 1 |
| 37 | `_THRASH_settexture@4` | 0x20CA0 | 121 | records handle, returns 1 |
| 38 | `_THRASH_setvideomode@12` | 0x20D20 | 1528 | selects mode, rebuilds swapchain, updates lock descriptor, persists config |
| 39 | `_THRASH_sync@4` | 0x21320 | 809 | `vkQueueWaitIdle` when `type!=0`; returns 0 |
| 40 | `_THRASH_talloc@20` | 0x21650 | 196 | allocates Vulkan texture, returns integer handle (1,2,3,…) |
| 41 | `_THRASH_tfree@4` | 0x21720 | 93 | releases handle; returns 1 |
| 42 | `_THRASH_treset@0` | 0x21780 | 434 | destroys all textures; returns 1 |
| 43 | `_THRASH_tupdate@12` | 0x21940 | 567 | uploads pixels/palette; returns 1 |
| 44 | `_THRASH_tupdaterect@36` | 0x21B80 | 8 | **stub `mov eax,1; ret 0x24`** |
| 45 | `_THRASH_unlockwindow@4` | 0x20290 | 8 | returns 1 (no-op; shares `selectdisplay`) |
| 46 | `_THRASH_window@4` | 0x21B90 | 122 | records HWND, returns 1 |
| 47 | `_THRASH_writerect@20` | 0x21C10 | 105 | logs only, returns 1 (does not write pixels) |
| 48 | `_THRASH_writerect@24` | 0x1EDF0 | 8 | **stub** (shares 33) |

Aliases at the same RVA are deliberate: `drawtrifan@12`/`drawtristrip@12`,
`readrect@24`/`writerect@24`, `selectdisplay@4`/`unlockwindow@4`. The code proves they are
compatibility stubs, not shared implementations.

`_THRASH_is@0` returning 100 without checking Vulkan is optimistic: it reports "DX8-class
acceleration" before any device is created. `_THRASH_init@0` returns 1 even if patches fail.

## 6. Is it a THRASH→Vulkan translator?

Yes, in the direct sense:

- It exports the THRASH names, resolves `vulkan-1.dll`, creates `VkInstance`, a Win32 surface,
  a physical/logical device, a swapchain, render passes, pipelines, descriptor sets, buffers and
  images. Strings such as `[VULKAN] Vulkan device ready`, `graphics pipelines created: normal=360
  depthless=15`, `VulkanRenderer::Initialize COMPLETE`, `shader.vert.spv`/`shader.frag.spv`
  come from that code.
- It builds pipelines lazily for state combinations (depth on/off, alpha blend, culling, etc.),
  batches vertices into 32-byte `RVX` records, and uses `vkCmdDraw`/`vkCmdDrawIndexed`.
- It creates its own 1280×720-capable swapchain, uses MAILBOX/FIFO, optional MSAA, optional
  triple buffering, and supports full-screen-exclusive via `VK_EXT_full_screen_exclusive`.
- It does not call `d3da.dll`, `ddraw.dll`, or another THRASH DLL.

It is **not** a generic translator: it knows the game binary. `_THRASH_init@0`, `_THRASH_about@0`
and their helpers call `sub_10001220` with absolute code addresses; the helper checks the
expected original bytes, and if they do not match it logs
`NFS4 patch skipped: … unexpected bytes` and skips that patch. Patches include:

- enlarge the MAD movie stream buffer/refill window to 16 MiB (`0x4E8EDA`, `0x4E8EFA`);
- guard MAD stream EOF/chunk/release transitions;
- force the CPU primary-surface MAD presenter instead of the tiled presenter;
- hook the CPU-decoded MAD framebuffer presenter (`0x4E8A9D`);
- neutralize perspective/lens-flare capability callbacks so the menu controls unlock
  (`0x487645`, `0x487665`, `0x4962E1`);
- patch 4:3 aspect / resolution-limit checks in the menu and mode lookup
  (`sub_1001D960`, messages `Patched NFS4 menu dropdown 4:3 aspect check at 0x%p`,
  `mode lookup 4:3 aspect check`, `VRAM resolution limit`).

Some writes are **not** guarded: `_THRASH_init@0` writes `MEMORY[0x8287D4] = 1`; `setvideomode`
writes `MEMORY[0x9ED664]`/`0x9ED668`; and several functions compare caller return addresses
against hard-coded values (e.g. `0x4D155F`, `0x55B811`, `0x46CE59`, `0x4E7BA7`) to identify
game call sites. Those are valid only for the exact `nfs4.exe` build.

`sub_1001DC20` accepts process names `nfs4.exe`, `nfshsgame.exe`, `nfshs.exe`, then walks top-level
windows to find its process and applies DPI awareness (`SetProcessDpiAwarenessContext`/
`SetProcessDPIAware`).

## 7. Strings and diagnostics

The DLL is unusually well instrumented. `[INFO]`, `[ERROR]`, `[VULKAN]`, `[DISPLAY]`,
`[NFS4_MOVIE]`, `[LOAD_SLIDE]`, `[PERF]` and `[DIAG]` messages are written to
`thrash_vulkan.log` when `LogLevel=1`. Examples:

```
=== ThrashVulkan Log Started (LogLevel: %d) ===
[INFO] THRASH DLL Attached natively.
[VULKAN] Vulkan API %u.%u; graphics device supports %u.%u.
[VULKAN] Creating swapchain: %dx%d
[VULKAN] graphics pipelines created: normal=360 depthless=15.
[VULKAN] Allocated texture 0x%08X (%dx%d fmt=%u mips=%u)
[NFS4_MOVIE] CPU MAD presenter hook installed at 0x%08X.
[LOAD_SLIDE][WRITERECT %u/16] dst=%u,%u size=%ux%u source=%u locked=%ux%u pitch=%u fmt=%u.
[READRECT][%u/16] captured x=%u y=%u -> bgra=%08X,%08X,%08X,%08X.
```

Shader loading order (strings at `.rdata` 0x7AD44-0x7ADA8):

```
drivers\vulkan\shader.vert.spv
src\shader.vert.spv
shader.vert.spv
drivers\vulkan\shader.frag.spv
src\shader.frag.spv
shader.frag.spv
```

If none is readable it logs `[VULKAN] FATAL: Failed to read shader files!` and initialization
fails. The shipped `drivers\vulkan\shader.*.spv` are therefore required.

Notable implementation constants visible in code:

- Descriptor: signature `0x44334438` (D3D8), size 208, version 115, caps `0x121`, 34 texture
  formats all supported, 10 unknown values, 44 video modes, 8 simultaneous textures, name
  `"DX8 "`, DXV 8. The mode table is documented in `docs/THRASH_API.md` §3.2.
- `THRASH_is` = 100; `init` returns 1; `sync` returns 0; `setstate` returns 1 for nearly
  everything (including states the DX7 reference rejects, e.g. line width, flat fans, chroma).
- Texture handles are monotonically increasing integers starting at 1, not pointers.
- The lock descriptor (`0x1008F0F0`) is set by `setvideomode`:
  `Data=&shadow`, `Stride=width*bpp`, `Format=6` (32-bit) or 3/4 (16-bit), `Width`, `Height`.
- `lockwindow` does not lock anything; it returns that persistent descriptor.
- `unlockwindow`, `writerect`, `createwindow`, `destroywindow`, `getwindowtexture`,
  `readrect@24`, `writerect@24`, `tupdaterect`, `drawtrifan@12`, `drawtristrip@12` are
  compatibility stubs returning 1.
- `readrect@20` is the only implemented read path; it can use a transfer-source swapchain or a
  fallback copy and logs when unsupported.

## 8. Configuration

### 8.1 `drivers\vulkan\thrash.ini`

```ini
[THRASH]
File=vulkana.dll
Type=d3d
```

`Type=d3d` is parsed by `nfs4.exe` (first char `d` → 8), and `File` becomes the DLL path.
This is the file the game uses to find the driver; it is separate from `vulkan.ini`.

### 8.2 `drivers\vulkan\vulkan.ini`

Read next to the DLL first (`GetModuleFileNameA(hModule)` + `vulkan.ini`), then `.\vulkan.ini`
as a fallback. Keys observed in the shipped file and in the binary:

| Section | Key | Meaning |
|---|---|---|
| `[Display]` | `WindowMode` | 0 game default, 1 windowed, 2 borderless window, 3 borderless fullscreen, 4 exclusive fullscreen; default 3 if absent |
| `[Display]` | `Monitor` | 0 auto, 1 = DISPLAY1, … |
| `[Display]` | `WindowedWidth` / `WindowedHeight` | clamped 640..7680; default 1280×720 |
| `[Display]` | `WindowedX` / `WindowedY` | `-1` centers on the monitor |
| `[Display]` | `AnisotropicFiltering` | 0/1/2/3/4 → off/2×/4×/8×/16× |
| `[Display]` | `AntiAliasing` | 0/1/2/3 → off/2×/4×/8×; falls back to the highest supported level |
| `[Display]` | `Widescreen` | master switch for race widescreen/scaling fixes |
| `[Display]` | `FrontEndStretch` | stretch 4:3 frontend to fill the screen |
| `[Display]` | `FixedTrackLOD` | also accepted in `[Misc]` |
| `[Misc]` | `FixedCarLOD` | alias `HighDetailCars` (either `[Display]` or `[Misc]`) |
| `[Misc]` | `FixedObjectLOD` | alias `HighDetailObjects` |
| `[Misc]` | `MovieFixes` | movie crash fixes |
| `[Misc]` | `UncappedFPS` | uncap frame rate |
| `[Misc]` | `FPSLimit` | additional FPS cap |
| `[Misc]`/`[Logging]` | `LogLevel` | 0 off, 1 opens `thrash_vulkan.log` |
| `[Performance]` | `UncappedFPS`, `FPSLimit`, `CameraInterpolation`, `VehicleInterpolation`, `CameraTickMultiplier`, `PresentWait`, `MailboxPresentation`, `PhasePacedFPS`, `PhasePacedUncapped`, `FPSCycleHotkey`, `FPSTelemetry`, `LegacyFPSLogs`, `PresentationTimingTelemetry`, `LoopPacingTelemetry`, `ReplayTimingTelemetry`, `SimulationTiming`, `MenuFramePacing` | undocumented tuning/telemetry switches; `[Misc]` fallback for some |
| `[Vulkan]` | `ApiVersion` | optional API version override |

Additional key-like strings exist in `.rdata` (e.g. `Preserve4x3Aspect`, `RaceLayer`,
`WidescreenScaling`, `TripleBuffer`, `Perspective`, `LensFlare`, `CameraNativeRefresh`,
`CameraSource128`, `SmoothMainLoopClock`, `CanonicalVisualTimeline`); they are read through
generic helpers and are not part of the shipped file. Treat them as private tuning knobs, not a
stable interface.

The INI parser is `GetPrivateProfileStringA`/`GetPrivateProfileIntA`; numeric values go through
`atoi` (`sub_1004A9BF`), so `//` comments after a number are tolerated for integers. For string
keys, do not rely on comment handling.

### 8.3 Log

`thrash_vulkan.log` is created in the **current working directory** (not necessarily the game
directory) when `LogLevel=1`. The log has a fixed cap; once reached, non-error messages are
suppressed (`[INFO] Log cap reached …`). `_THRASH_init@0` starts with
`THRASH_init called natively.` and `THRASH DLL Attached natively.`

## 9. Launch test (non-destructive)

The game tree was copied to `tools/research/work/nfs4_game` (504 MiB); `E:\NFS4` was not written.
The **copy** was configured for a safe windowed run:

```ini
; drivers/vulkan/vulkan.ini
WindowMode = 1
WindowedWidth = 1280
WindowedHeight = 720
AntiAliasing = 0
LogLevel = 1
; nfs4.ini
NoMovies=1
```

Command (from the copy's root, 20 s timeout, then force-kill):

```
timeout -s KILL 20 ./nfs4.exe
```

Result:

- exit code **137** (killed by timeout after 20.03 s), no stdout/stderr, no crash dialog;
- `thrash_vulkan.log` (619 bytes, preserved at `tools/research/out/launch_test/thrash_vulkan.log`):

```
=== ThrashVulkan Log Started (LogLevel: 1) ===
[INFO] [DISPLAY] Main menu: 4:3.
[INFO] [WINDOW] Display selected: \\.\DISPLAY1 (automatic).
[INFO] [DISPLAY] Widescreen: enabled.
[INFO] [MISC] FixedCarLOD: enabled.
[INFO] [MISC] FixedTrackLOD: enabled.
[INFO] [MISC] Movie fixes: enabled.
[INFO] [MISC] Frame rate: uncapped.
[INFO] [VULKAN] Vulkan API 1.4; graphics device supports 1.4.
[VULKAN] Vulkan device ready.
[INFO] [WINDOW] Presentation mode: MAILBOX.
[INFO] [WINDOW] bounds=1267,684 1306x791 client=1280x720 monitor=0,0 3840x2160 swapchain=1280x720.
[INFO] [QUALITY] MSAA=1x level=0 requested=1x.
```

Interpretation: the executable reaches the driver, the DLL attaches, Vulkan 1.4 initializes,
the Win32 surface/swapchain is created at 1280×720, MAILBOX presentation is selected, and the
game keeps running until killed. The log stops after MSAA setup; there is no `pageflip` or menu
transition record, so this proves **startup/device/swapchain**, not gameplay. No new files other
than the log were created in the copy (SAVEDATA timestamps unchanged). The test machine's
desktop is 3840×2160, which is why the reported monitor is 4K even in windowed mode.

The driver's default `vulkan.ini` uses `WindowMode=4` (exclusive 4K), which is much more
disruptive to run; the windowed copy avoids changing the desktop and is the recommended way to
re-test.

## 10. Risk assessment

### Compatibility

- **High** dependence on the exact game build. The patch helper verifies bytes and skips on
  mismatch, which is good, but unconditional global writes and hard-coded caller-return-address
  checks remain. A different language build, a no-CD/repack, or a future patch can misbehave.
- **Medium** dependence on the exact NFS4 renderer flow. The stubs (`writerect`, `unlockwindow`,
  `createwindow`, indexed strips) are sufficient for the tested main-menu/race path only if the
  game does not need those features; loading slides, screenshots and user windows may be
  incomplete. `writerect` being a no-op is the single largest functional gap.
- The driver reports DX8/version 115 while NFS4 asks for 104. It works in practice, but this is
  a contract deviation that could enable unsupported game paths.

### Stability

- The driver uses `VirtualProtect` + `FlushInstructionCache` and fixed addresses. A wrong build
  can crash instead of failing cleanly where writes are unguarded.
- `_THRASH_is@0` always returns 100, so the game believes acceleration is available even if
  Vulkan initialization failed later. The user then sees a black screen rather than a clear
  "no driver" error.
- `sync` returns 0 (`FALSE`) after waiting; correct callers ignore it, but a future caller could
  treat it as failure.
- Per-frame allocations, descriptor churn and a 360-pipeline cache are handled; logs show
  device-lost recovery paths (`[VULKAN] Device lost during …`), but recovery is only as good as
  the swapchain rebuild code.

### Security / provenance

- Unsigned binary from an unknown publisher ("Ultra Jericho"), no source, no PDB, version 2026.
  It writes executable memory and patches the game; this is exactly the behavior EDR/AV
  heuristics flag. It does not import network APIs and only reads shaders/INI and writes the log,
  but that is a static observation, not a guarantee.
- The DLL is loaded via `LoadLibraryA` from the game directory. Standard DLL-search-order risks
  apply to `vulkan-1.dll` and the shader files; `SetDllDirectoryA(driver dir)` narrows the search
  to the driver directory, which is good, but it also means a planted `vulkan-1.dll` next to the
  driver would be loaded.
- It modifies `nfs4.exe` in memory. Any anti-tamper or integrity check (none observed in this
  build) would break.

### Graphics / performance

- Requires a Vulkan 1.0+ loader and a GPU with a Win32 surface/swapchain. MAILBOX is preferred
  when available; otherwise FIFO. It uses optional `VK_EXT_full_screen_exclusive`, present-wait
  and display-timing extensions when present.
- 4K exclusive fullscreen by default; MSAA falls back to the highest supported level; anisotropic
  filtering is configurable. Shader files must be present next to the DLL (or in `src\`).
- The huge `.data` section is zero-fill, not a 17 MiB resident working set, but the static CRT
  and pipeline cache still make the DLL heavier than the original renderers.

### What is safe to reuse for the Rust rebuild

Reuse **behavior**, not code:

- the descriptor shape and mode list (`docs/THRASH_API.md` §3);
- the observation that texture handles may be opaque integers;
- the lock descriptor / shadow-buffer model as one valid implementation;
- the mode/config semantics and the log-based validation approach;
- the shader/pipeline strategy (state-keyed pipelines, 32-byte vertices, BGRA uploads).

Do **not** reuse the fixed-address patches, caller-return-address checks, or the stubs that
silently accept unimplemented features. Implement the documented ABI generically and return
failure for unsupported capability probes.

## 11. Reproduction commands

```bash
# exports + metadata
python tools/research/pe_exports.py E:/NFS4/drivers/vulkan/vulkana.dll \
    -o tools/research/vulkana_exports.json

# static analysis (copy first; IDA writes a .i64 next to the input)
cp E:/NFS4/drivers/vulkan/vulkana.dll tools/research/work/vulkana.dll
"/c/Program Files/IDA Professional 9.4/idat.exe" -A \
    -Ltools/research/out/vulkana_ida/ida.log \
    -S"tools/research/ida_dump_vulkana.py" \
    tools/research/work/vulkana.dll

# loader evidence
"/c/Program Files/IDA Professional 9.4/idat.exe" -A \
    -Ltools/research/out/nfs4_loader/ida.log \
    -S"tools/research/ida_dump_nfs4_loader.py" \
    tools/research/work/nfs4.exe.i64
```

Hex/strings-only alternative: `objdump -p`, `strings -a`, and the manual PE parser in
`tools/research/pe_exports.py` (no IDA required).
