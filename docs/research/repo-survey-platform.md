# Repo survey — platform, build, RE tooling

Survey date: 2026-12-11. Scope: two reference projects, read at source level.

| Reference | Path | What it is | Why it matters to nfs4 |
| --- | --- | --- | --- |
| **NFSV** | `D:\GitHub\nfs-porsche-macos-arm64` | Native Apple Silicon port of NFS5 Porsche Unleashed: verified x86 PE → static translation to C → Clang/ARM64, Metal + CoreAudio runtime, Swift builder + `.app` packaging | Closest existing "NFS game, PC binary, macOS, arm64, shipped app" solution. Answers our packaging, signing, HiDPI, controller, save-dir and Metal↔Vulkan questions |
| **InitialD** | `D:\GitHub\InitialD` | PS3 *Initial D Extreme Stage* → Windows native via `ps3recomp` (static recompilation), plus a very mature IDA-headless RE workflow and a 513-round engineering log | Answers our IDA Pro 9.4 headless workflow, diagnostics/logging design, patch discipline and documentation conventions |

Both are *static recompilation* projects; nfs4 is a **Rust rebuild**, so we take their **platform/runtime/RE/tooling** lessons, not their lifters.

---

## Part A — `nfs-porsche-macos-arm64` (NFSV)

Repo is small and dense: 38 `.py`, 33 `.c`, 24 `.swift`, 15 `.h`, 13 `.m`, 1 `.metal`. Everything is hand-written except `gen/`+`out/` (generated, git-ignored).

### A1. Architecture: what is original, what is new, how it executes

**Method: static recompilation (x86-32 → C → ARM64), no emulator at run time.**

- `README.md:197` ("How native is it?") states the contract precisely: the build reads the verified 32-bit x86 `Porsche.exe`, **discovers functions and translates instructions to C**, Apple Clang compiles that C to ARM64; the app uses **no Wine, no Rosetta, no runtime x86 interpreter**. The 32-bit address space, x86 register/flag state, x87/SSE semantics and indirect-call dispatch are preserved in generated code.
- The only build-time x86 execution is **Unicorn**, used to run the verified patch's initialization so its instruction changes can be resolved (`README.md` "How native is it" paragraph 3; `tools/patches.py:50-56,111`). Unicorn/Python are never shipped. `requirements-dev.txt` keeps `unicorn==2.1.4` out of the app.
- Legal boundary: no EA code in the repo; game-derived C exists only under ignored `gen/`/`out/` (`README.md` "Legal and notices").

**Layering (as built):**

| Layer | Files | Nature |
| --- | --- | --- |
| Original game logic | `gen/all/shard_*.c` (generated) | Lifted x86 → C, compiled ARM64. Menus, physics, AI, movie decoder all original |
| CPU/memory model | `runtime/cpu.h` (31 KB), `runtime/memory.c`, `runtime/dispatch.c` | Guest 4 GB VA space reserved `PROT_NONE`, committed page-wise; `MR32`/`MR16`/`MR8` macros; `CPU` struct with `eax..edi`, `eip`, `fs_base`, x87/SSE state |
| Win32 compatibility | `runtime/win32_ext.c` (107 KB), `runtime/platform.c`, `runtime/fileio.c` (50 KB), `runtime/heap.c` (50 KB), `runtime/com.c`, `runtime/network.c`, `runtime/locale.c`, `runtime/environment.c`, `runtime/mapping.c`, `runtime/res.c` | HLE for KERNEL32/USER32/GDI32/DDRAW/DINPUT/WINMM/WSOCK32 |
| Graphics | `runtime/thrash.c` (Thrash/DX7 interface) + `runtime/metal.m` + `runtime/scene.metal` | **Replaced**: native Metal renderer behind the game's own Thrash ABI |
| Audio | `runtime/audio.m` | **Replaced**: CoreAudio (AudioUnit default output), 256-voice software mixer |
| Input | `runtime/host.m`, `runtime/input.c`, `runtime/joystick.c`, `runtime/gamepad.m` | **Replaced**: Cocoa NSEvent → Win32 message queues; GameController → DirectInput joystick |
| Window/display | `runtime/host.m`, `runtime/display.c` | **Replaced**: Cocoa window + `CAMetalLayer` |
| Gameplay patches | `runtime/hud.c`, `runtime/frontend.c`, `runtime/launch_settings.c` | Native hooks *wrapping* original functions (HUD scaling, resolution override) |

**How a call into the original game works** (`runtime/dispatch.c:50-57`):

```
dispatch_indirect(c, addr):
  g_dtab[addr - DISPATCH_TEXT_BASE]  -> lifted C function        (fast path)
  addr >= 0xf0000000                 -> platform_call(index)      (Win32 import thunk)
  addr & 0xff000000 == 0xe1000000    -> com_call                    (COM vtable thunk)
  addr & 0xff000000 == 0xe2000000    -> thrash_call                 (renderer thunk)
  else                               -> runtime_fail("unresolved guest call")
```

- IAT slots are overwritten at boot with synthetic thunks: `runtime/platform.c:57-64` writes `0xf0000000u + i` into every import IAT slot, using the generated `nfsv_imports[]` table (address, dll, name, **arg count**).
- `GetProcAddress`/`LoadLibraryA` are answered from the same table, plus **fake module ids**: `platform.c:66-74` maps `dx7z`/`dx7z.dll` to `THRASH_MODULE` and every other import DLL to `0xd0000000u + i`; `:152-162` then resolves names against that module's import list, or against `thrash_proc()` for the renderer.
- Inline fast dispatch avoids the indirect call cost: `runtime/cpu.h:126-138` (`dispatch_fast`, `DISPATCH_CALL`, `DISPATCH_TAIL`).
- Entry: `runtime/main.m:36-66` builds a synthetic TEB at `0xc00000`, stack at `0x7ff00000`, calls `platform_init()` then `dispatch_indirect(c, IMAGE_ENTRY)` on a dedicated pthread.

**Original functions are wrapped, not edited** (`tools/native_hooks.py:3-20`): a hook renames `sub_XXXX` to `sub_XXXX_orig` in the generated C and emits `sub_XXXX(c){ hook(c, sub_XXXX_orig); }`. Runtime-side, `launch_settings.c:28-38` swaps a **single** `g_dtab` slot for a wrapper that mutates game state before calling the original getter — this is how the launcher's resolution becomes the game's video mode without touching assets.

### A2. Launcher, builder, packaging, signing

Two apps plus a CLI, all sharing one pipeline:

1. **`tools/build_app.py`** — the pipeline (CLI + machine-readable progress)
   - `main()` at `tools/build_app.py:191-227`: preflight → `dependencies()` → `prepared_game()` → `tools/prepare.py` (translate) → `tools/compile.py` (compile) → `tools/package.py` (package/sign), then prints `Ready: out/NFSV.app`.
   - `--progress` emits `NFSV-EVENT {json}` lines (`build_app.py:27-35`); the Swift builder parses exactly those (`builder/Sources/BuilderCore/PipelineRunner.swift:83-85` runs `tools/build_app.py --progress --builder-version <v> <game>`).
   - Platform gate: Apple Silicon + arm64 Python ≥ 3.10 + `xcrun`/`codesign` (`build_app.py:41-54`).
   - Self-bootstrapping venv with a requirements hash stamp (`.build-requirements-sha256`) and `os.execv` re-entry (`build_app.py:57-72`).
2. **`launcher/`** — the pre-game settings UI, a separate Mach-O that spawns the engine
   - `launcher/main.m:9-37`: verifies the bundled game (`launcher_bundled_game(...,IMAGE_FILE_SIZE,IMAGE_SHA256)`), shows settings, then `NSTask`-launches `Contents/MacOS/NFSVEngine` with the game exe as argv[1], cwd = `~/Library/Application Support/NFSV`, log = `NFSV.log`, `NFSV_SAVE_DIR` = same dir.
   - `launcher/settings.m:19-34` is the whole settings→environment contract: `NFSV_RESOLUTION`, `NFSV_FPS_LIMIT`, `NFSV_FULLSCREEN`, `NFSV_HIDE_CURSOR`, `NFSV_ENHANCED_GRAPHICS`, `NFSV_PAD_RUMBLE`, `NFSV_HUD_SCALE`, `NFSV_PAD_SENSITIVITY`. Persistence is plain `NSUserDefaults`.
3. **`builder/`** — SwiftUI app that owns the toolchain (`builder/Package.swift:1-12`, macOS 12+)
   - `BuilderCore/PythonRuntime.swift:15-17` pins a **python-build-standalone** tarball (CPython 3.12.16, arm64) by URL **and** SHA-256, verifies, unpacks, strips quarantine (`:52-78`). The user's Python is never touched.
   - `BuilderCore/PipelineRunner.swift:50-58`: child env is a fixed `PATH=/usr/bin:/bin:/usr/sbin:/sbin`, `PYTHONUNBUFFERED=1`, `HOME`, and `NFSV_CACHE_DIR` only if inherited. `:94-120` spawns with pipes, `FD_CLOEXEC`, main-queue callbacks.
   - Build sources are bundled into the app from `git ls-files` over a fixed entry list (`tools/make_builder.py:12`), so the .app is a self-contained build environment.
4. **Game-data import & verification** (the part worth copying)
   - `tools/disc.py` — own ISO9660 + BIN/CUE reader (Joliet names preserved; MODE1/2352 raw sectors).
   - `tools/game_source.py` — `verify_game()`, `assets_digest()`, `prepared_files_digest()`; a **game-data fingerprint** = SHA-256 over a sorted list of case-insensitive relative paths + each file's SHA-256 (documented in `README.md:225`+ with exact byte counts and hashes for USA v3.2/v3.4).
   - Preparation caches by content key: `prepared_key() = sha256(assets + exe + patch + silent + PREPARE_REVISION)` (`build_app.py:93-101`), re-verified on reuse (`check_prepared`, `:103-115`). Rebuilding from an existing `.app` reads it read-only (`prepared_from_app`, `:118-142`).
5. **Packaging** (`tools/package.py:80-127`)
   - App layout: `Contents/MacOS/NFSV` (launcher) + `Contents/MacOS/NFSVEngine` (engine) + `Contents/Resources/Game/` (whole prepared game) + `Contents/Resources/NFSV.icns` + `ThirdPartyNotices/`.
   - `Info.plist`: `LSMinimumSystemVersion 11.0`, `NSHighResolutionCapable true`, `LSMultipleInstancesProhibited`, optional `NFSBuilderVersion` used by the update check.
   - Signing: ad-hoc `codesign --force --sign -` on engine **and** bundle, then `codesign --verify --deep --strict`. **No notarization** — the README instead documents the Gatekeeper "Open Anyway" flow (`README.md:60-70`) and ships a DMG with instructions painted on its background (`builder/dmg/`).
   - `codesign --strict` rejects Finder info/resource forks, so packaging deletes `com.apple.FinderInfo` and `com.apple.ResourceFork` xattrs but **keeps quarantine** (`package.py:74-77`).
   - Atomic-ish replace: stage → rename old aside → rename new in → restore on failure (`package.py:118-126`).
6. **Icon**: extracted from the *user's own* `Porsche.exe` resources (`package.py:21-51`), converted with `sips -s format icns`.

### A3. Metal renderer design (lessons for Vulkan)

**Boundary choice**: implement the game's renderer ABI, not its D3D7 calls. `runtime/thrash.c:9-16` is a 41-entry table of `_THRASH_<name>@<bytes>` exports with argument counts; `thrash_proc()` (`:31-33`) maps a name to `0xe2000000u + index`, so `GetProcAddress("_THRASH_drawquad@16")` returns a callable thunk. `thrash_call()` (`:189-252`) pops args from the guest stack and returns a value in `eax`.

- The renderer **descriptor is synthesized** (`thrash.c:35-52`): `about()` builds a DX7-style descriptor in guest memory (`0x44334437` = "D3D" magic), advertises 32 modes derived from a fixed table, and reports `"Native Metal renderer"` as the driver string. The game then runs its normal video-mode path.
- **State is translated, not emulated**: `set_state()` (`thrash.c:60-115`) maps each `dx7z` state id (`0x0a` alpha blend, `0x14` fog table, `0x24` alpha ref, `0x28` depth func, `0x38` blend pair, `0x1b3` primitive packet, …) onto a small C struct `RenderState` (`runtime/render.h:9-17`). Unimplemented ids call `runtime_fail(c,"unimplemented Thrash state",id)` — loud, not silent.
- Modes with no meaning are explicitly no-ops with a comment (e.g. `case 0x6c: /* Movie notification */`), and every table-driven state is recorded in `states[512][8]` so `_THRASH_getstate` stays truthful.
- **Metal specifics** (`runtime/metal.m`):
  - MSL is compiled **at runtime from an embedded string** with `fastMathEnabled=NO` (`metal.m:54-60`; the shader is embedded by `tools/compile.py:14` as `gen/all/shader.h`).
  - One 32 MB shared vertex buffer; `render_draw` (`metal.m:122-162`) appends vertices and binds a **pipeline cache keyed by `(blend pair, depth_only)`** — 202 slots, plus depth/stencil state cached in a dictionary keyed by the packed state tuple. Samplers cached as `[filter][mip][addrU][addrV]`.
  - Fullscreen state is `MTLLoadActionLoad` on color and depth/stencil for normal draws; `render_clear` issues either a clear pass or a **clipped quad** when the game clears a sub-rect (`metal.m:102-117`).
  - **MSAA resolve policy** (`metal.m:76-79`): draws go to a 4x sample texture and resolve into `color` each pass, so the game's own pixel *reads* (sun glare test), movie blits and menu blits behave identically. CPU writes into `color` are copied back into all samples via a blit-triangle pipeline (`write_samples`, `:217-223`).
  - Present (`metal.m:185-196`): blit `color → front_color → drawable.texture`, then `presentDrawable`. `front_color` is the "what the guest thinks is the front buffer" texture, used for `render_read(front=1)`.
  - **Never hold the guest lock across the GPU**: `wait_command()` commits, `guest_unlock()`, `waitUntilCompleted`, `guest_lock()` (`metal.m:48-53`). Same in `limit_frame_rate()` (`:171-184`) — it unlocks while sleeping so guest audio/render threads keep running.
- Diagnostics baked in: frame counter printed every 120 frames, `NFSV_CAPTURE=<n>` + `render_request_capture()` to dump `out/frame-%06u.png` (`metal.m:197-213`) from a serial queue *without* holding the guest lock, `NFSV_THRASH_TRACE` to log every renderer call with args (`thrash.c:192`), `VERBOSE` for resource lookups (`runtime/res.c:90-95`).
- Enhanced graphics (MSAA 4x + anisotropy 16x) is a **launcher toggle → env var** (`NFSV_ENHANCED_GRAPHICS`), defaulted on, and documented as "we are the driver now" (`docs/patches.md` "Enhanced graphics").

### A4. CoreAudio path

`runtime/audio.m` is a complete replacement for DirectSound:

- Fixed **256 voices**, **44100 Hz stereo int16** output (`audio.m:11-12`), software mixing with per-voice linear resampling (`v->position += v->frequency/OUTPUT_RATE`, `:103-121`), millibel volume/pan converted to gains (`:78-82`), loop wrap via `fmod`.
- CoreAudio via `AudioComponentFindNext(kAudioUnitSubType_DefaultOutput)` + `AudioUnitSetProperty(StreamFormat, SetRenderCallback)` + `AudioOutputUnitStart` (`:156-174`). Interleaved 16-bit, `mBytesPerFrame=4`.
- **The audio callback only mixes** under one mutex; all file I/O (WAV capture) runs on the app thread via `audio_capture_pump()` (`:131-149`), pumped by a 10 ms `NSTimer` on the main run loop (`runtime/main.m:86`). The comment at `audio.m:125` states the rule: "File I/O stays on the application thread, outside the audio callback."
- Streaming state is exposed to the guest as cursors (`audio_cursors`, `:61-71`), which is how the game's streaming code stays in sync.

### A5. Save/config, window, fullscreen, HiDPI

- **Saves/config**: engine argv is the game exe; `main.m:74-80` creates `NFSV_SAVE_DIR` (default `out/saves`), sets it as the *write* root and marks the game folder **read-only**, and puts the emulated registry in `<save>/registry` (`NFSV_REGFILE`). The bundled launcher passes `~/Library/Application Support/NFSV`. Rebuilds never touch saves (`README.md` "Saves and build files").
- **Window**: created lazily on the game's first video mode (`host.m:178-215`): titled/closable/resizable, `contentMinSize 320x240`, `NSWindowCollectionBehaviorFullScreenPrimary`, `fit_window()` scales to 90% of the screen's visible frame (`:172-176`), centered, then `NFSV_FULLSCREEN` (default on) triggers `toggleFullScreen:` asynchronously.
- **Fullscreen toggling is presentation-only**: `host_open_window` re-sets `layer.drawableSize` and re-lays out on every mode change; comment at `host.m:210`: "Fullscreen is a presentation size, independent of the game's current video mode." Toggle via ⌃⌘F menu item, F11 (`host.m:62`), or the green button.
- **HiDPI**: the app is `NSHighResolutionCapable` but the drawable is **game resolution** (`layer.drawableSize = w,h`, `host.m:194`), and the `CAMetalLayer` scales to the window; the game view is letterboxed to the exact aspect (`display_fit`, `runtime/display.c:23-27`) inside a black content view (`host.m:121-134`). So: render at game resolution, upscale at present — no per-pixel Retina work, no HUD re-layout cost.
- **Cursor**: hidden only while the window is key and the pointer is inside the view; hide/unhide is paired (`host.m:135-160`) — a real bug class on macOS.
- **Input focus**: on resign-key, held keys/buttons are released, focus messages posted and the original keyboard buffer cleared (`input_focus`, `runtime/input.c:53-72`); gamepad reads neutral while backgrounded (`runtime/gamepad.m:1-24`).

### A6. Build system, tests, CI — exact commands

```sh
# single entry point (CLI / power users)
./build.sh "/path/to/game-folder"        # or .iso / .cue / .bin, or an existing NFSV.app
./build.sh --help
```

`build.sh` (7 lines) → `python3 tools/build_app.py`. Internal steps, in order:

```sh
python3 tools/build_app.py <game>                 # orchestrates everything below
python3 tools/prepare.py <game>/Porsche.exe       # PE inspect -> image.h/image.c, relocs, seeds
python3 tools/genall.py <game>/Porsche.exe 64     # lift 23k+ functions into gen/all/shard_*.c
python3 tools/compile.py                          # clang -O2 -arch arm64 -> out/nfsv
python3 tools/package.py --game-folder <game>      # bundle, icns, ad-hoc codesign
```

- Compiler flags are deliberately conservative for lifted code (`tools/compile.py:15-17`): `-O2 -arch arm64 -mcpu=apple-m1 -mmacosx-version-min=11.0 -ffp-contract=off -fno-strict-aliasing` + `-include gen/all/image.h`. **`-ffp-contract=off`** matters: no FMA contraction on translated float code.
- Link line (`compile.py:50-53`): `-Wl,-dead_strip`, `-lm -lz`, frameworks `Cocoa Metal QuartzCore AudioToolbox AudioUnit CoreAudio GameController CoreHaptics`.
- Object caching is content-addressed: `compile_one` (`compile.py:26-45`) hashes source + relevant headers + flags into a sibling `.sha256`, and keeps a `.log` per object.
- Builder app: `swift build --package-path builder -c release --arch arm64`, then `otool -l` asserts `minos == 12.0` (`tools/make_builder.py:28-38`), iconset via `sips`+`iconutil`, `codesign --deep --sign -`.
- **Tests** (three layers):
  1. Python unit tests: `python -m unittest discover -s tests -t tests` — 30 files in `tests/` covering disc parsing, checksum/verify paths, patch application, packaging/plist, builder CLI, release notes, progress events (`tests/test_build_app.py:60-88` asserts the `NFSV-EVENT` protocol).
  2. Native C/ObjC tests driven by `python tools/check_native.py` (`tools/check_native.py:35-67`): pixels, display, launcher, launch-settings, HUD, frontend, memory, audio, platform (links the real runtime objects), metal (run twice, once with `NFSV_ENHANCED_GRAPHICS=0`), host. `--portable` skips app/Cocoa-dependent ones for CI.
  3. Swift: `swift test --package-path builder`.
- **CI** (`.github/workflows/release.yml`): `runs-on: macos-15`; job order = checkout → python 3.12 → release-notes extraction from `CHANGELOG.md` (fails the tag early if missing) → `pip install -r requirements.txt dmgbuild==1.6.7` → **Test** (`unittest`, `check_native.py --portable`, `swift test`) → `make_builder.py --version` → `dmgbuild -s builder/dmg/settings.py` → `shasum -a 256` → `gh release create`. Note: CI never touches game data; it builds only the Builder, which pulls the game from the user.

### A7. Reusable ideas to steal (summary)

1. **Thunk-table HLE at the API boundary** (not an emulator): synthetic module ids + per-import arg counts generated at build time from PE metadata (`tools/win32_args.json` → `gen/all/image.c`).
2. **Synthetic driver descriptor**: answer "which renderer/version are you" with a plausible object in guest memory instead of implementing the API.
3. **Wrap, don't edit, generated/original code** (`*_orig` + wrapper; `g_dtab` slot swap for a single accessor).
4. **Content-addressed prepared-data cache** with a revision in the key, re-verified on reuse.
5. **Loud failures**: `runtime_fail` prints reason + address + backtrace + last 16 guest instructions and exits 3 (`dispatch.c:22-45`); bad guest pointers never segfault silently (`memory.c:37-45`).
6. **Guest lock discipline**: unlock around every blocking host call (GPU wait, sleep, file I/O).
7. **Presentation decoupled from emulated video mode**; drawable = game res, scaled by the compositor.

---

## Part B — `D:\GitHub\InitialD` (PS3 → PC via `ps3recomp`)

Scale warning honoured: 116 GB tree; only `docs/`, `patches/`, `port/`, `tools/`, `ps3recomp/docs`+`tools`, `*.bat`, `README`/`AGENTS` were read. `work/` is generated (5.8 GB game + 1.3 GB lifted C++).

### B1. The pipeline, end to end, and where each step lives

Declared pipeline (README "当前状态" table and `tools/README.md:3` "已完成步骤"), and the actual code/settings:

| # | Stage | Driver | Output |
| --- | --- | --- | --- |
| 1 | ISO extraction | `tools/iso_extract.py` (own ISO9660+Joliet parser; 7-Zip fails with `Self-linked directory`, RPCS3 has no export) | `work/game/` (232 files, 5.8 GB) |
| 2 | EBOOT decryption | `rpcs3.exe --decrypt work/game/PS3_GAME/USRDIR/EBOOT.BIN` | `work/eboot/EBOOT.elf` (9,049,816 B) |
| 3 | PPU load / function discovery | `ps3recomp/tools/ppu_loader.py work/eboot/EBOOT.elf -o work/out` | `EBOOT.functions.json`, `EBOOT.imports.json`, `EBOOT.image.json`, `EBOOT.loader.json` (42,521 functions / 279 imports / 17 libs) |
| 4 | PPU lift | `ps3recomp/tools/ppu_lifter.py <elf> --functions … --hle-stubs … -o work/recompiled -j 8` | 25 chunks, 1.3 GB C++, 49,883 functions |
| 5 | SPU images + lift | `extract_spu_images.py` → `build_spu_workloads.py --images … --lifted … --out work/spu/spu_workloads.c --constructor` | 5 SPU images lifted |
| 6 | HLE NID table | `ps3recomp/tools/gen_hle_nids.py --all --out src/gen/ppu_hle_nids.cpp` | `ppu_hle_register_all()` |
| 7 | Build | `env.cmd` then `cmake --build port\build_rel -j 8` | `port/build_rel/InitialD.exe` |
| 8 | Run | `play.bat` (Release) / `play_jp.bat` / `play_retry.bat` | `work/last_run.log` |
| 9 | Diagnose | `diag.bat`, `debug_pad.bat` | `work/diag.log`, `work/last_run.log` |
| 10 | Patch upstream | `patches/0001..0049` applied with `git apply` inside `ps3recomp/` | reproducible framework fixes |

- The whole chain is reproduced in one script: `setup.bat` (progress protocol `progress <0-1> <text>`, used by `launcher/recomplauncher.json`). Note it **requires** `work\game\PS3_GAME` and `work\eboot\EBOOT.elf` to exist already — extraction and decryption are deliberately manual/legal-sensitive steps.
- `env.cmd` is the only environment contract: `vcvars64.bat` + local `tools\bin` on `PATH` (so `ninja.exe` resolves).
- `port/recompiled` and `port/spu` are **directory junctions** (`mklink /J`) into `work/`, so 400 k lines of generated code never enter git (`AGENTS.md` §2).
- Lift cost baseline (`AGENTS.md` §4.3): loader ~10 s, lift ~2 min, full compile ~3 min. Daily loop rebuilds only `port/` (seconds).

### B2. IDA Pro usage — the part nfs4 must copy

InitialD uses **IDA Pro 9.4** in two distinct modes, and the log records exactly why they are distinct.

**Mode 1 — GUI + MCP plugin (interactive, agent-driven)**

- `打开IDA.cmd`: `ida.exe work\eboot\EBOOT.elf`; then `Edit > Plugins > MCP` (Ctrl+Alt+M) → `http://127.0.0.1:13337/mcp`. Methods used: `get_metadata`, `decompile_function`, `list_functions` (`docs/FINDINGS.md` round 264).
- `tools/start_ida_mcp.py` (102 bytes) is the plugin loader; `tools/start_ida.bat` wraps it.
- **Known failure, documented**: `idat.exe -A -S tools/start_ida_headless.py` loads the plugin but RPC never answers, because the plugin dispatches via `idaapi.execute_sync` onto IDA's main thread while the headless script blocks it (`docs/FINDINGS.md:8893-8901`, round 268). Round 270 fixed the workflow by **abandoning MCP for batch scripts**. `tools/start_ida_headless.py` is kept as the documented dead end.

**Mode 2 — headless `idat.exe -A -S` batch scripts (what we should emulate)**

All follow the same pattern and are tiny, single-purpose, and print a tag:

| Script | Invocation | Output |
| --- | --- | --- |
| `tools/ida_batch.py` | `idat.exe -A -S"tools\ida_batch.py <outdir> 0x10CBB4,0x4B19EC" EBOOT.elf` | `fn_<ADDR>.c` per address |
| `tools/ida_xrefs.py` | `… -S"tools\ida_xrefs.py <out.txt> 0x4AF7C0,…"` | `<ea> <from_ea> <type> <from_func>` |
| `tools/ida_scan_imm.py` | `… -S"tools/ida_scan_imm.py <out.txt> 0x4002C0,0x2002C0"` | `<value> <func_ea> <insn_ea>` |
| `ps3recomp/tools/ida_analyze.py` | `idalib`-based (not `idat`) function export | `functions.json [{addr,size,name,thunk}]` |

Shared conventions worth copying verbatim:

1. **Arguments arrive via `idc.ARGV`** — `argv[1]` = output, `argv[2]` = comma-separated hex list. Never `argparse` inside IDA.
2. **`idaapi.auto_wait()` immediately after start** — never assume analysis finished.
3. **`idc.qexit(0/2/3)`** at the end; never let the script return and hang the batch process.
4. **`ida_hexrays.init_hexrays_plugin()` checked**, log and `qexit(3)` if absent; per-function `try/except` with `decompile NULL` logging (`ida_batch.py:38-61`).
5. **Tagged logging + flush**: `print("[ida-batch] " + msg); sys.stdout.flush()`.
6. **One process, many queries** — `tools/ida_query.py` exists precisely because "a one-query-per-process workflow wastes almost all of its time" (9 MB EBOOT = 2–3 min auto-analysis). It accepts multiple query strings in one invocation: `str`, `xref`, `dec`, `dis`, `func`, `callers`, `name`, `mem`, `vt`, `vtbl` (`ida_query.py:175-186`), with `--save` to persist `.i64` and `--no-analyze` to reopen fast.
7. **Database organisation**: `.i64` sits next to the input (`work/ida/db/EBOOT.i64`, or beside the ELF); reopening takes seconds (`tools/ida_decomp.py:38-46`). Deleting a **stale** `.i64` is a known fix for `Failed to initialize IDA as library (error code 4)` (`FINDINGS.md` round 272). idalib **locks** the DB — never run GUI and idalib on the same file (`tools/ida_decompile.py:11-13`).
8. **`idapro` must be imported before any `ida_*` module** (stated in all three idalib scripts, e.g. `ida_decompile.py:19`).
9. **PPU-specific traversal helpers**: `cmd_vtbl` walks PPC vtables as `{code,toc}` descriptor pairs (`ida_query.py:155-173`); `cmd_mem` annotates words that point at known functions (`:129-142`). Generalisation for x86: vtables are plain function pointers, but the *annotate-pointer-targets* idea transfers directly.

**Metadata exported and how it is fed back**

- `ida_analyze.py` writes `functions.json` in the **same schema as the Ghidra exporter**, so the two are interchangeable oracles: `find_functions.py --seed-json` merges IDA's list into the loader's, and the "harness cross-check (tier 6)" compares them (`ps3recomp/tools/ida_analyze.py:1-20`). Numbers: loader 42,521 via OPD vs IDA 34,513 — the discrepancy is treated as an *instruction to reconcile*, not an error.
- Round 270 (`FINDINGS.md:8934-8960`) shows the loop end to end: immediate-scan for a suspected GCM method word → 0 hits → widen the constant → 79 candidate functions → batch decompile → read them → falsify the hypothesis. That is "IDA as a query engine", not "IDA as a viewer".

### B3. Runtime layer, diagnostics, profiling, patch/regression workflow

**Runtime layer**: `port/main.cpp` (69 KB) is the harness; `ps3recomp/runtime` + `ps3recomp/libs` provide HLE for firmware modules, RSX command processing and three graphics backends (`d3d12`, `metal`, `null`), selected at **build** time (`port/main.cpp:129-151`: `_WIN32` → `rsx_d3d12_backend_*`, `__APPLE__` → `rsx_metal_backend_*`; `port/config.toml` documents `backend = "auto"` as "change the selection in main.cpp, not here").

- HLE override policy is written down: game-specific overrides go in `port/stubs.cpp` (`ps3::modules::override_nid(NID, fn)`), generic fixes go upstream as a patch (`AGENTS.md` §0.2 items 1 and 4; `port/stubs.cpp:29-54`).
- Guest memory: 4 GB arena (`port/guest_arena.h`), `vm_commit_veh` VEH handler (`main.cpp:457`), guest-run on its own thread (`guest_thread`, `:536`).
- VFS: `PS3_VFS_ROOT` must point at the **ISO root**, not `USRDIR` (`AGENTS.md` §5; `derive_vfs_root`, `main.cpp:436`).

**Diagnostics design (the most reusable asset)**

- **Env knobs, off by default, per subsystem**: the ps3recomp runtime reads **554 knobs across 86 groups** — `ps3recomp/docs/DIAGNOSTICS.md:1-6`, and that file is **generated**: `tools/gen_diagnostics_index.py` builds an index of every `getenv` with its call site (`libs/video/cellGcmSys.c:2087`) and the source comment. This is the single best documentation idea in either repo: *the knob list cannot drift from the code because it is derived from the code*.
- **Port-level knobs are `ID_*`** and are all read once, cached in a static `int` sentinel (`main.cpp:599,604,638,670,694,756,769,829…`), e.g. `ID_WATCHDOG`, `ID_WATCH_EA`, `ID_WATCH_INPUT`, `ID_WATCH_PADGLOB`, `ID_FORCE_READY`, `ID_SCAN`, `ID_FRAME_PROBE`, `ID_CAM_*_GATE`, `ID_GUARD_EA`, `ID_CHAIN_EA`, `ID_POKE_EA/ID_POKE_VAL`, `ID_VM_DUMP_GATE`, `ID_DUMP_VRAM`, `ID_BOOTTIME`, `ID_PERF_THREADS`.
- **A watchdog thread instead of a debugger** (`main.cpp:584-860`): every `ID_WATCHDOG=<sec>` it dumps guest thread states, a 96-byte window at `ID_WATCH_EA`, the input-manager block at `+0x120`, the GCM LF queue, and optionally a full guest memory snapshot. This is how they debugged hangs without a symbolic debugger attached.
- **Measurement discipline is documented as a rule** (`AGENTS.md` §0, "测量纪律"): any counter taken from a log must be checked against `PS3_LOG_FIRST`/rate caps first — `semaphore_post=40`, `timer_usleep=60`, `[fs] read=53` were all *caps* and produced six wrong rounds of "0.5 Hz" reasoning. Only uncapped probes (`PS3_HLE_TOP=<sec>`, `GCM_RATE=1`, `LD_SURF_DUMP`, `LD_FRAME_DUMP`, `ID_DUMP_VRAM`) are trusted. **Write this rule down in nfs4 before it bites us.**
- **Graphics debugging**: `RT_STATS` (per-surface draw/clear generations) to separate "draw happened" from "pixels arrived"; `LD_VTX_TRACE=<surface offset>` to dump per-vertex fetched coordinates plus the fetch plan (slot/stride/elem/type/size/loc/off/freq/divider) and a hexdump — that tracer is what found the real root cause (`patches/README.md` rows 0003, 0004, 0009; `FINDINGS.md` round 47). Frame dumps: `LD_FRAME_DUMP=<dir>` + `LD_FRAME_DUMP_EVERY=180` (`diag.bat`).
- **Audio debugging**: `AUDIO_PEAK=1` (which blocks of the ring hold data vs which the cursor reads — distinguishes "writer never writes" from "out of phase"), plus `AUDIO_WAV` capture; the fix was a clock decoupling patch `0030` and thread-priority patch `0031` (`patches/README.md`).
- **Input debugging**: `debug_pad.bat` = `PAD_DBG=1 PAD_RATE=2 ID_WATCH_INPUT=1` then `call play_jp.bat`; prints the mask **the guest actually received** on every change and once per second (`[pad]`), plus `[paddump]` with stick values. `PAD_FILE`, `PAD_SWEEP`, `PAD_STICK` allow scripted input without a controller.
- **Triage scripts as first-class tools**: `tools/` has ~40 small probes (`steer_probe.py`, `throttle_probe2.py`, `confirm_lr_probe.py`, `flicker3.py`, `race_ab.py`, `box_probe.py`, `surf_probe.py`, `dump_probe.py`) plus `capture_window.ps1`, `capture_burst.ps1`, `frame_sheet.py` (contact sheet of a frame series), `func_diff.py`, `lifted_calls.py`, `ppu_scan.py`, `trace_calls.py`, and `run_under_windbg.bat`/`windbg_mcp.py`.

**Patch / regression workflow** (`patches/README.md`)

- `ps3recomp/` is a separate git checkout pinned at `e85647a` and **git-ignored**; every change is exported as a numbered `.patch` in `patches/` (49 patches, 8–48 KB each), applied with `cd ps3recomp && git apply ..\patches\000N-*.patch`.
- Mandatory patch content: **phenomenon, root cause, evidence (upstream issue / RPCS3 source line / own measurement), verification method** — see the table rows and the three "规则" bullets.
- Generic-vs-game-specific boundary is explicit: generic fixes go upstream as patches; title-specific behaviour goes in `port/`.
- Two patches are flagged as **full diffs** (not incremental) of the same files and must be applied last or with `git apply -3` — a real gotcha to design around (generate patches from a single baseline commit, or keep one patch per file).
- Regression evidence is screenshots: `work/shots/*.png` referenced from `FINDINGS.md` and `README.md` (`g3_race_hud.png`, `g3_results.png`, `snap_box_dpad_left2.png`).

### B4. Documentation practices

| Artefact | Anatomy | Verdict for nfs4 |
| --- | --- | --- |
| `AGENTS.md` (11 KB) | §0 one-sentence goal + G1–G4 goal table with ✅/date + "current single objective"; §0.1 **runtime baseline** (game ID, ELF path/size/entry, upstream commit, compiler version, build dir, env, known HLE gaps = 0); §0.2 **hard constraints** (never hand-edit generated code, never patch game data, never commit assets, game-specific code only in `port/`, long jobs must be backgrounded, kill the 60 FPS process after experiments); §1 read-this-first table; §2 path-ownership table; §3 standard workflow (`phenomenon → locate in log → read upstream → minimal change → rebuild → capture evidence → write FINDINGS`); §4 copy-paste command blocks; §5 pitfalls table; §6 code rules; §7 **definition of done** (build passes + observable change + no new crash + status tables updated + process killed); §8 agent etiquette; §9 doc index | **Adopt nearly verbatim.** The goal table + baseline block + DoD are the three highest-value parts |
| `README.md` | Status matrix (stage / result / detail-with-artifact), "current status" per subsystem with ✅ and the patch number that fixed it, quick-start table of `*.bat`, directory tree with ownership, prerequisites table, **two** command blocks (one-time prep vs daily loop), key facts, known issues | Adopt. Our README should carry a per-subsystem status table with artifact links |
| `docs/FINDINGS.md` | **487 KB, 513 numbered rounds** `## 第 N 轮（date time）：conclusion-in-title`, each with hypothesis, commands, log excerpts, tables, and an explicit "ruled out" list; ends with a "当前结论汇总（供后续接手）" summary | Adopt the *format* (dated round, conclusion in the title, falsified-hypotheses list), **not** the unbounded growth. Needs a rolling `NEXT.md` digest — which they added (`docs/NEXT.md`, "接手先读这里") precisely because FINDINGS became too big |
| `docs/NEXT.md` | One screen: 4-row status table with evidence, "this round changed X", **facts already established (don't re-derive)**, "how to verify on real hardware", known blockers | Adopt as the primary handoff doc |
| `docs/CAMERA_HANDOFF.md` | Single-topic handoff: what is proven, what is excluded, what the next probe is | Adopt for multi-session sub-problems |
| `tools/README.md` | Environment version table (exact versions), tool table, **completed-steps table with commands and results**, game-side facts, TODO | Adopt |
| `patches/README.md` | Rules + one row per patch with evidence pointer | Adopt |
| `ps3recomp/docs/` | 46 files: `GAME_PORTING_GUIDE.md` (12 phases), `TOOLS.md` (pipeline diagram), `DIAGNOSTICS.md` (generated), `RSX_GRAPHICS.md`, `PLATFORM_ABSTRACTION.md`, `REGRESSION_GATE.md`, `MODULE_STATUS.md` | Reference-quality; mirror the *shape* (one doc per subsystem + a generated knobs index) |

Batch-script conventions: `env.cmd` (toolchain), `build.bat` (build), `play*.bat` (run variants with env), `diag.bat` (all probes on, one log), `debug_pad.bat` (topic-specific run that reuses `play_jp.bat`). Each prints what it wrote and where the log is. `chcp 936` is set for GBK consoles — a Windows-only detail, but the *principle* (encoding/console setup in the launcher script, not in the binary) transfers.

---

## Part C — Concrete recommendations for nfs4

Context: `D:\GitHub\nfs4` today is a Cargo workspace (`ash 0.38`, `sdl3 0.23`, `glam`, `memmap2`) with only `nfs4-vfs` implemented (`qfs.rs`, `viv.rs`); `nfs4-gfx`, `nfs4-engine`, `nfs4-assets`, `nfs4-tools`, `nfs4` are one-line stubs; `docs/` is empty; `re/ida/out/` already holds `export_re.py`-produced `meta/functions/callgraph/strings/names/imports/exports.json` + `pseudocode/` + `summary.md`.

### C1. macOS build & packaging

- **arm64-only, not universal.** Rationale: (a) the reference NFSV ships `-arch arm64` throughout and asserts it (`tools/compile.py:15`, `make_builder.py:29-36`); (b) our GPU path is Metal-backed and Vulkan-on-Metal ICDs are Apple-Silicon products; (c) a universal Rust build with `ash`/`sdl3` doubles CI time and hides per-arch UB in unsafe shim code. Keep the door open by gating arch-specific code behind `#[cfg(target_arch = "aarch64")]` and recording the decision in `docs/adr/`.
- **Minimum system**: set `LSMinimumSystemVersion` = 26.0 explicitly (target is macOS 26+) and compile with `MACOSX_DEPLOYMENT_TARGET=26.0`; do not inherit a lower default. NFSV's `11.0` shows the cost of a wide floor: two Python/toolchain paths and a documented "use Terminal on macOS 11" escape hatch (`README.md:26`).
- **App layout** (copy NFSV's `tools/package.py:80-127`):
  ```
  NFS4.app/Contents/MacOS/nfs4            # single Rust binary (launcher + game in one process)
  NFS4.app/Contents/Resources/            # icon, notices
  NFS4.app/Contents/Info.plist            # CFBundleIdentifier, LSMinimumSystemVersion, NSHighResolutionCapable=true
  ```
  Do **not** bundle game data (NFS4 reads the user's install through `nfs4-vfs`); NFSV bundles it only because its recompiled binary needs the exact prepared files. Our VFS is the equivalent of `PS3_VFS_ROOT`/`--game-dir`: one `--data-dir` flag plus an env override, resolved once and logged.
- **Signing**: ad-hoc `codesign --force --sign -` + `codesign --verify --strict` is enough for local/hobby distribution; add a `--deep` verify step in the packaging script. If we ever notarize: hardened runtime, `com.apple.security.cs.allow-jit` only if a JIT appears, and isolate the step so `cargo build` never depends on a certificate. Keep NFSV's xattr hygiene (`package.py:74-77`) — `codesign --strict` fails on Finder info/resource forks.
- **Tooling shape**: a single `cargo xtask` (or `scripts/package.sh`) with subcommands `verify-data`, `bundle`, `sign`, `dmg`, mirroring `build_app.py`'s step names (`verify → translate → compile → package`) and its `NFSV-EVENT`-style `--progress` JSON so a GUI/CI can consume the same stream. Adopt the **content-addressed prepared-data marker** idea (`build-input.json` + `prepared_*_sha256`) for our extracted asset cache under `build/`.
- **Tests in CI**: GitHub's `macos-15` runners do not ship a macOS 26 SDK, so keep CI to the parts that do not need our target SDK: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` (no GPU, headless Vulkan via a null/`VK_ICD_FILENAMES` stub) and `python -m unittest discover -s tools/ida/tests`. GPU smoke tests stay local, like NFSV's `check_native.py` non-`--portable` half.

### C2. Vulkan driver selection: MoltenVK vs KosmicKrisp

Design for **both, selected at run time, defaulting to the safer one**. Both ICDs are external dependencies: verify their current feature/version state at implementation time — this section fixes the *architecture* (dual ICD, explicit selection, logged choice), not version numbers. The pattern is the one ps3recomp uses for backends (`port/config.toml` "backend = auto", chosen at build time in `main.cpp:129-151`) and the one NFSV uses for driver features (`NFSV_ENHANCED_GRAPHICS`).

- **Portability is not optional.** Any Vulkan-on-macOS instance must enable `VK_KHR_portability_enumeration` and `VK_INSTANCE_CREATE_ENUMERATE_PORTABILITY_BIT_KHR`, and enumerate physical devices through the portability subset. `ash` 0.38 exposes these as extension constants; SDL3's `SDL_Vulkan_CreateSurface` path needs `SDL_VULKAN_...` flags consistent with them. Bake this into one `nfs4-gfx::instance::create()` so no call site can forget it.
- **Selection mechanism**: let the ICD decide via `VK_DRIVER_FILES` / `VK_ICD_FILENAMES`, and expose an nfs4-side knob `NFS4_VK_DRIVER=auto|moltenvk|kosmickrisp` that resolves to a concrete ICD JSON path and is logged once at startup ("Vulkan: KosmicKrisp 1.x, device Apple M3, api 1.x.y"). Never guess silently.
- **Default recommendation**: ship **MoltenVK** as the default for the first playable milestone — it is the de-facto reference ICD on macOS (what SDL3 and most Vulkan crates are exercised against) and covers the portability subset our shaders need — and keep **KosmicKrisp** as an opt-in once our feature set is expressed in core Vulkan 1.3 and validated without `VK_EXT_metal_*`-only paths. Flip the default only after a scripted A/B on the same save state produces identical frames (see C4 for the comparison harness).
- **Feature probing discipline**: query and record `VkPhysicalDeviceFeatures`/`VkPhysicalDeviceVulkan13Features`, `maxSamplerAnisotropy`, `timestampPeriod`, `VkPhysicalDeviceMemoryProperties` (UMA/tile heuristics differ between ICDs) and log them into the run log header. NFSV prints exactly this kind of one-line capability summary (`Metal: 4x antialiasing, 16x anisotropic filtering`, `metal.m:64`) and it saves enormous triage time.
- **Keep the GFX API Metal-shaped where it matters**: NFSV's renderer is a small, backend-agnostic interface (`runtime/render.h:19-30`: `render_init/mode/clear/draw/texture/flush/present/read/write`) with the Metal implementation behind it. Our `nfs4-gfx` should expose the same narrow surface so a `null` backend (CI, asset tests) and a future D3D12/`wgpu` backend cost little. Bound resources with explicit limits (`metal.m:123` "vertex batch exceeds buffer" → `die`), never silently truncate.
- **Pitfalls seen in both references, worth encoding as invariants**: (1) *present is not frame-sync* — InitialD's flicker came from presenting mid-frame (`patches/0029`, `FINDINGS.md` round 181); (2) *a per-draw viewport is not the target viewport* — InitialD patch `0049` (`patches/0049-per-draw-viewport.patch`) and the identical class of bug NFSV avoids by resetting all render state on mode change (`thrash.c:225`); (3) *CPU readback must be ordered* — NFSV calls `render_flush()` before `replaceRegion`/`getBytes` (`metal.m:168`, `:206`, `:215`), which in Vulkan means a fence or a `vkQueueWaitIdle` on a dedicated transfer queue.

### C3. HiDPI, fullscreen, frame pacing, audio, input

- **HiDPI**: render at the game's logical resolution into an offscreen image, present with a single blit scaled to the swapchain extent, and set `swapchain` extent = drawable pixel size × `SDL_GetWindowPixelDensity`-equivalent. This is NFSV's model (`layer.drawableSize = game res`, compositor scales; `host.m:194`, `:211`) and it keeps the game's fixed-function pipeline assumptions intact. Letterbox with `display_fit`-style math (`runtime/display.c:23-27`) in a black clear. Expose `NFS4_RENDER_SCALE` (1.0/1.5/2.0) if we later want supersampling, but default it to 1.0 for parity.
- **Fullscreen**: SDL3 borderless desktop fullscreen toggled at run time, independent of the game's emulated "video mode" (NFSV's explicit rule, `host.m:210`). Persist the toggle in the config file; do not re-create the swapchain on mode change any more than necessary, and always rebuild the swapchain on `VK_ERROR_OUT_OF_DATE_KHR`.
- **Frame pacing**: implement `display_frame_deadline(now, previous, fps)` (`runtime/display.c:18-22`) — a monotonic deadline that never accumulates drift — and make the sleep **not** hold any lock that the audio/asset threads need (NFSV unlocks the guest lock while sleeping, `metal.m:180-183`). Offer `NFS4_FPS_LIMIT=0|30|60|120|…` matching our fixed-step logic; InitialD's lesson is that a renderer change can silently alter the *effective* frame rate and invalidate measurements (`FINDINGS.md` round 244: "all earlier FPS numbers were depressed by LD_FRAME_DUMP").
- **Audio**: prefer SDL3 audio (already a workspace dep) over a raw AudioUnit, because it gives us the same CoreAudio backend plus device-change handling for free; keep the Porsche rules — **mix only in the callback**, do file I/O and format work on another thread (`audio.m:125`), convert millibel volume/pan at the edge, and decouple the guest/game clock from the device clock (InitialD patch `0030`: the device queue must never gate the game's mixer clock; a small staging ring + drop policy beat blocking). Capture path for tests: `NFS4_AUDIO_CAPTURE=<file.wav>` writing a 44-byte-header WAV, mirroring `audio_capture_pump` (`audio.m:131-149`).
- **Input**: one place maps SDL3 events → game input state, with (a) focus-loss releasing all held keys/buttons (NFSV `input_focus`, `input.c:53-72`; InitialD's `0043` patch: a confirm press must clear a held direction), (b) a synthetic-input FIFO for scripted tests (NFSV `runtime/control.c` — `key/text/mouse/pad/capture/fullscreen/windowinfo` commands over a named pipe, never opened by default), and (c) a debug dump of *what the game actually received* (InitialD `PAD_DBG`/`[paddump]`). Controllers: SDL3 gamepad with a documented D-pad→analog-stick mirror and an explicit deadzone curve; InitialD spent ~15 patches (`0039`–`0048`) rediscovering that menus read an analog axis and that RPCS3's `NormalizeStickDeadzone` semantics (radial, anti-deadzone) are the ones players expect.

### C4. IDA headless workflow (our `idat.exe -A -S` + `re/ida/out`)

Our current exporter (`tools/ida/export_re.py`, 298 lines) already produces a good corpus. Adopt these additions, in priority order:

1. **Split the exporter into a reusable library + thin scripts.** InitialD's strength is many 30–60 line scripts with one job each. Proposed `tools/ida/` layout:
   ```
   tools/ida/common.py          # ARGV parsing, auto_wait, hex list parsing, JSON emit, logging
   tools/ida/export_re.py       # existing whole-database export (keep)
   tools/ida/decompile.py       # idat -A -S:  <outdir> <addr,...>  -> fn_<ADDR>.c
   tools/ida/xrefs.py           # idat -A -S:  <out.txt> <addr,...> -> ea from type func
   tools/ida/scan_imm.py        # idat -A -S:  <out.txt> <val,...>  -> value func insn
   tools/ida/query.py           # idalib: batch queries in ONE process (str/xref/dec/dis/func/callers/mem/vt)
   ```
2. **Adopt the batch-script contract verbatim** (from `tools/ida_batch.py`): args via `idc.ARGV`, `idaapi.auto_wait()`, `ida_hexrays.init_hexrays_plugin()` check, per-function `try/except`, `[tag]`-prefixed flushed logging, `idc.qexit(code)`; `ida_funcs.add_func(ea)` before decompiling a suspected boundary (InitialD `ida_decomp.py:58-64` — this is how you get Hex-Rays output for functions IDA did not auto-create, which matters for our 6,369-function NFS4 database with heavy indirect/vtable use).
3. **One process per query batch, cached `.i64`.** `idat.exe -A -S` re-runs auto-analysis every launch; our `nfs4.exe` is ~6.4 MB of code and takes a minute. Follow `ida_query.py`'s stated reason and interface: multiple query strings per invocation, `--save`, `--no-analyze`. Keep the `.i64` under `re/ida/bin/` (already git-ignored: `.gitignore` lists `*.i64/*.id0/*.id1/*.id2/*.nam/*.til`).
4. **Type recovery as a first-class export.** Neither InitialD nor our exporter exports structs/enums/typedefs. Add `tools/ida/types.py` → `re/ida/out/types.json`:
   `{structs:[{name,size,members:[{offset,size,name,type}]}], enums:[{name,values}], typedefs}` — via `ida_typeinf`/`tinfo_t` enumeration of local types and `get_member`/`get_size`. This is what turns decompiled C into Rust `#[repr(C)]` structs we can actually compile. Emit one `.h` alongside the JSON (`types.h`) so it can be diffed in review.
5. **Decompile-to-C pipeline feeding Rust, not a lifter.** Our path is: `pseudocode/<addr>_<name>.c` (Hex-Rays) → hand-written Rust module with a `// re: 0xADDR name` provenance comment and a `tests/parity/` case where feasible. Concretely:
   - Batch-decompile **by subsystem**, not by address list: seed from `re/ida/out/strings.json` hits (e.g. all `SearchPath`/`.fsh`/`VIV`/`QFS` users) and `callgraph.json` closure, one directory per subsystem (`re/ida/out/pseudocode/<subsystem>/`), with a `MANIFEST.md` per directory naming the root address and why.
   - Keep the existing flat `re/ida/out/pseudocode/` for seeds only; never let it become the source of truth for a subsystem.
   - Record per-function confidence and status in `re/ida/out/functions_status.json` (`{ea: {name, decompiled:bool, ported:"crate::mod::fn", status:"exact|approx|stub"}}`) — this is our equivalent of InitialD's `MODULE_STATUS.md`.
6. **Never rely on the MCP plugin headless.** Documented dead end (InitialD `FINDINGS.md:8893-8901`): the plugin needs IDA's main loop. If we want an interactive agent loop, use GUI `ida.exe -S tools/ida/start_mcp.py` (port 13337) and keep `idat -A -S` for batch. Record both in `tools/ida/README.md` with the exact command lines, so nobody re-derives it.
7. **Reconcile oracles.** Our `functions.json` has 6,369 functions; the PE has 1,412 imports/xrefs-rich `.code` (0x401000–0x58F000). When a Rust subsystem "cannot be reached" from the game's own code, cross-check IDA's function list against a linear-sweep/callgraph closure and record the delta, exactly like InitialD's 42,521 (OPD) vs 34,513 (IDA) reconciliation (`ps3recomp/tools/ida_analyze.py:1-20`).
8. **Stale-DB and locking hygiene**: delete `re/ida/bin/nfs4.exe.i64` when the exporter changes schema or IDA was killed mid-write (symptom: `Failed to initialize IDA as library (error code 4)`); never open the same `.i64` in GUI and `idat` simultaneously.

### C5. Diagnostics & logging design

Adopt a **three-tier** scheme, all off by default, all discoverable:

1. **`NFS4_LOG` / `RUST_LOG`** (env_logger, already a dep) for normal structured logs: one target per crate (`nfs4_vfs=debug,nfs4_gfx=info`). Write the startup header once: build id, commit, macOS version, arch, Vulkan ICD + driver + apiVersion, device name, feature summary, data dir, save dir, render scale, fps limit, controller list. NFSV prints exactly this kind of header (`metal.m:64`; `host.m:23-28` `host_window_info()` prints fullscreen state, view/picture/drawable/game sizes) and it is the first thing you miss when it is absent.
2. **Topic knobs `NFS4_*`**, parsed once into a `OnceLock` struct (mirroring InitialD's cached `getenv` sentinels, `main.cpp:599+`): `NFS4_VK_VALIDATION`, `NFS4_VK_TRACE=<call>`, `NFS4_FRAME_DUMP=<dir>` + `_EVERY=`, `NFS4_SURF_DUMP`, `NFS4_AUDIO_CAPTURE`, `NFS4_PAD_DUMP`, `NFS4_WATCH_EA=<hex>`, `NFS4_FPS_LIMIT`, `NFS4_RENDER_SCALE`, `NFS4_WATCHDOG=<sec>`. Document each in `docs/DIAGNOSTICS.md`.
3. **Generate `docs/DIAGNOSTICS.md`** from the code: a `xtask diagnostics` that greps `env::var("NFS4_…")` call sites and emits `| knob | default | read at | description |` (InitialD: `tools/gen_diagnostics_index.py` → 554 knobs / 86 groups, `ps3recomp/docs/DIAGNOSTICS.md`). Make CI fail if the file is out of date. This is the highest-leverage doc practice in either repo.
- **Watchdog thread**: `NFS4_WATCHDOG=<sec>` dumps thread states + a memory window at `NFS4_WATCH_EA` + current frame/draw stats. This is how InitialD debugged hangs with no debugger (`main.cpp:584-860`).
- **A `--diag` run mode** equivalent to `diag.bat`: all probes on, one log file, fixed path printed at start and end (`work/diag.log` pattern → `build/logs/<timestamp>-diag.log`), plus a `--repro <script>` mode driving the input FIFO (NFSV `runtime/control.c`) so a bug report is a script + log + frame dump.
- **Loud failure, always**: `anyhow` context with the game-state address/offset, never `unwrap()` on guest data; fds/offsets in the message (InitialD's `[fs] open FAILED .../USRDIR/USRDIR/...` is why VFS root bugs took one run to find). Mirror `runtime_fail`'s content: reason, address, backtrace, last N ops.
- **Measurement discipline** (write into `AGENTS.md` day one): any counter read from a log must be checked against rate/limit caps before drawing a conclusion; prefer uncapped totals and explicit "dropped/underruns/peak" counters (InitialD `AUDIO_PEAK`, `dropped 0, underruns 0, peak 0.41`).

### C6. Documentation conventions for nfs4

Minimum viable set, mirroring what demonstrably worked:

```
README.md                     # status matrix, quick start, layout, prerequisites, known issues
AGENTS.md                     # goal table + runtime baseline + hard constraints + workflow + DoD
docs/
  NEXT.md                     # one-screen handoff: status table w/ evidence, this-round changes, established facts, next probe
  FINDINGS.md                 # append-only dated rounds, conclusion in the heading, ruled-out list
  DIAGNOSTICS.md              # GENERATED from code
  patches.md                  # game-data/patch provenance, hashes, what is applied natively vs not
  research/                   # dated surveys (this file)
  adr/0001-arm64-only.md …    # decisions with consequences (arm64-only, ICD default, render scale, VFS root)
tools/ida/README.md           # exact IDA command lines, DB layout, known dead ends (MCP headless)
CHANGELOG.md                  # user-facing, newest first (NFSV's, and CI extracts release notes from it)
```

Rules to import verbatim from `AGENTS.md`:
- **Runtime baseline block** (§0.1): game ID/version, data dir, binary hashes, toolchain versions, build dir, the one env var that matters, and "known gaps = 0" as a number.
- **Hard constraints** (§0.2), adapted: never hand-edit `re/ida/out/**` (regenerate); never commit game data; game-specific logic only in `crates/nfs4-*` not in generated shims; long jobs in background; kill stray GPU processes.
- **DoD** (§7): build+clippy+test pass; observable behaviour change with evidence file; no new crash; README/AGENTS status tables updated; process cleaned up.
- **Reporting format** (§8): conclusion first → root-cause hypothesis → evidence → next step.
- **Cap `FINDINGS.md` growth**: after ~30 rounds, move the settled facts into `docs/subsystems/*.md` and leave one-line pointers. InitialD's 487 KB / 513-round file is the cautionary tale; `NEXT.md` was retrofitted for exactly this reason.
- **Patch discipline for game-data quirks**: any behaviour we apply that the original game does not do (e.g. a resolution override, HUD scaling) gets a row in `docs/patches.md` with *why*, *how*, and *how to verify* — NFSV's patch table (`docs/patches.md`) and InitialD's `patches/README.md` both do this and it is what makes regressions attributable.

### C7. What NOT to copy

| Do not copy | Why |
| --- | --- |
| The x86→C lifter / guest 32-bit address space of NFSV | nfs4 is a Rust rebuild; its value to us is the *runtime shape*, not the CPU model |
| Unbounded `FINDINGS.md` growth (513 rounds) | Searchability collapses; needs the split described above |
| `getenv` reads scattered at call sites (InitialD port) | Fine for a 2-week debug sprint, bad for a shipped engine; centralise in one `Config`/`OnceLock` and generate the docs from it |
| Ad-hoc-only signing as the *plan* | Fine for now; decide notarization before any public binary release |
| "Full-diff" patches overlapping earlier patches (InitialD 0027/0029) | Causes `git apply` ambiguity; keep one patch per logical change, rebased on a pinned baseline |
| Bundling game data inside the `.app` (NFSV) | Legal blast radius we do not need: our VFS reads the user's install |

---

## Appendix — command cheat sheet (verified in the sources)

**NFSV**
```sh
./build.sh "/path/to/game.iso"                  # -> out/NFSV.app
./build.sh /Applications/NFSV.app               # rebuild from an existing app
python3 tools/prepare.py out/…/Porsche.exe      # image.h/image.c, relocs.txt, seeds.txt
python3 tools/genall.py out/…/Porsche.exe 64    # -> gen/all/shard_*.c + fntab.c
python3 tools/compile.py && python3 tools/package.py --game-folder <dir>
python -m unittest discover -s tests -t tests
python tools/check_native.py [--portable]
swift build --package-path builder -c release --arch arm64 && swift test --package-path builder
```

**InitialD**
```bat
call env.cmd
python tools\iso_extract.py "<iso>" work\game
rpcs3.exe --decrypt work\game\PS3_GAME\USRDIR\EBOOT.BIN
python ps3recomp\tools\ppu_loader.py work\eboot\EBOOT.elf -o work\out
python ps3recomp\tools\ppu_lifter.py work\eboot\EBOOT.elf --functions work\out\EBOOT.functions.json ^
       --hle-stubs work\out\EBOOT.imports.json -o work\recompiled -j 8
python ps3recomp\tools\extract_spu_images.py work\eboot\EBOOT.elf --output work\spu\images
python ps3recomp\tools\build_spu_workloads.py --images work\spu\images --lifted work\spu --out work\spu\spu_workloads.c --constructor
cmake --build port\build_rel -j 8
set PS3_VFS_ROOT=D:\GitHub\InitialD\work\game && port\build_rel\InitialD.exe work\eboot\EBOOT.elf
:: IDA
idat.exe -A -S"tools\ida_batch.py work\outs\ida 0x10CBB4,0x4B19EC" work\eboot\EBOOT.elf
idat.exe -A -S"tools\ida_scan_imm.py work\outs\imm.txt 0x4002C0,0x2002C0" work\eboot\EBOOT.elf
.venv\Scripts\python.exe tools\ida_query.py work\eboot\EBOOT.elf --save "str MOVIE.SFD" "xref 0x71db00" "dec 0x429b14 120"
.venv\Scripts\python.exe ps3recomp\tools\ida_analyze.py work\eboot\EBOOT.elf -o work\ida
```

**nfs4 (current + proposed)**
```sh
idat.exe -A -Lre/ida/out/ida.log -S"tools/ida/export_re.py" re/ida/bin/nfs4.exe   # exists
idat.exe -A -S"tools/ida/decompile.py re/ida/out/pseudocode 0x4C2030,0x46D2F0" re/ida/bin/nfs4.exe  # proposed
.venv/bin/python tools/ida/query.py re/ida/bin/nfs4.exe --save "str .fsh" "callers 0x4C2030"     # proposed (idalib)
cargo run -p nfs4-tools -- diagnostics --check        # proposed: regenerate docs/DIAGNOSTICS.md
cargo xtask bundle --release                          # proposed: -> build/NFS4.app
```

---

### Evidence index (most-load-bearing files)

| Claim | File / lines |
| --- | --- |
| NFSV is static recompilation, no Wine/Rosetta/interpreter | `nfs-porsche-macos-arm64/README.md:197` |
| Import thunks synthesised per import, with arg counts | `runtime/platform.c:57-64`, `tools/prepare.py:109-135` |
| Dispatch table + thunk ranges (`0xe1`/`0xe2`/`0xf0`) | `runtime/dispatch.c:50-57`, `runtime/cpu.h:126-138` |
| Renderer replaced via 41-entry `_THRASH_*` ABI | `runtime/thrash.c:9-33`, `:189-252` |
| Metal: runtime-compiled MSL, pipeline cache, MSAA resolve-into-color | `runtime/metal.m:54-79`, `:122-162` |
| Never hold guest lock across GPU wait / frame sleep | `runtime/metal.m:48-53`, `:171-184` |
| Audio: 256 voices, AudioUnit default output, I/O off callback | `runtime/audio.m:11-12`, `:131-149`, `:156-174` |
| Saves/write-root/registry placement | `runtime/main.m:74-80` |
| Fullscreen = presentation only; drawable = game res | `runtime/host.m:172-215` (`:210`, `:211`) |
| HUD scaling + physical-draw hook | `runtime/hud.c:19-56` |
| Resolution override by patching one dispatch slot | `runtime/launch_settings.c:28-38` |
| Packaging: layout, plist, ad-hoc sign, xattr strip | `tools/package.py:74-127` |
| Builder pins its own Python by SHA-256 | `builder/Sources/BuilderCore/PythonRuntime.swift:15-17,52-78` |
| Builder↔pipeline JSON progress protocol | `tools/build_app.py:27-35`, `builder/Sources/BuilderCore/PipelineRunner.swift:83-85` |
| Test commands / CI order | `.github/workflows/release.yml` (Test step), `tools/check_native.py:35-67` |
| InitialD pipeline + tool list | `InitialD/tools/README.md:1-60`, `InitialD/README.md` "快速开始" |
| Project rules / baseline / DoD | `InitialD/AGENTS.md` §0–§9 |
| IDA headless batch contract | `InitialD/tools/ida_batch.py:23-63`, `tools/ida_xrefs.py`, `tools/ida_scan_imm.py` |
| IDA batch-query-in-one-process rationale | `InitialD/tools/ida_query.py:1-22,175-186` |
| idalib usage, DB reuse, import order | `InitialD/tools/ida_decomp.py:26-46`, `tools/ida_decompile.py:19` |
| MCP does not work under `idat -A -S` | `InitialD/docs/FINDINGS.md:8893-8901` |
| IDA export interchangeable with Ghidra, used as seed | `InitialD/ps3recomp/tools/ida_analyze.py:1-20` |
| 554 diagnostic knobs, generated index | `InitialD/ps3recomp/docs/DIAGNOSTICS.md:1-6` |
| Patch rules + evidence discipline | `InitialD/patches/README.md` "规则" |
| Backend chosen at build time (d3d12/metal) | `InitialD/port/main.cpp:129-151`, `port/config.toml` `[graphics]` |
