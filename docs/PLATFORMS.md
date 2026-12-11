# NFS4 — Build & Platform Guide

Researched 2026-12-11. Checked against **rustc 1.98.1** (`48a229cea 2026-09-01`), the live crates.io index,
the workspace's `Cargo.lock`, and an **actual local `cargo build`** of this workspace (Windows 11, MSVC).
Targets: `x86_64-pc-windows-msvc`, `aarch64-apple-darwin` (macOS 26+ Apple Silicon), `x86_64-unknown-linux-gnu` (Ubuntu 26.04+).

Legend: **[V]** verified this session (command output, `Cargo.lock`, crate source, vendor docs). **[?]** needs a real Mac / CI run before we rely on it.

---

## 0. What the workspace pins today (authoritative: `Cargo.lock`)

| Crate | Resolved | Rust-version | Verdict |
|---|---|---|---|
| `sdl3` | **0.23.0** | `sdl3-sys` 1.85 | keep |
| `sdl3-sys` | **0.7.4+SDL-3.4.22** | 1.85 | keep — vendors SDL **3.4.22** |
| `ash` | **0.38.0+1.3.281** | 1.69 | keep (latest published; no 0.39 exists) |
| `glam` | **0.34.3** | 1.85 | keep |
| `bytemuck` | **1.25.2** | — | keep |
| `png` | **0.18.1** | 1.73 | keep |
| `clap` | **4.6.10** | 1.85 | keep |
| `serde` / `serde_json` | declared in `[workspace.dependencies]` | 1.71 | **no crate depends on them yet** (lock only carries `serde_core`/`serde_derive` 1.0.230); harmless, ready for manifest/metadata work |
| `memmap2` | **0.9.12** | 1.65 | keep |
| `anyhow` / `thiserror` | **1.0.105** / **2.0.21** | 1.68 / 1.77 | keep |
| `log` / `env_logger` | **0.4.35** / **0.11.13** | 1.71 / 1.85 | project choice; `tracing` optional (see §2.3) |
| `naga` (build-dep) | **31.0.1** | **1.87** | keep — see §7 |
| `cmake` (build-dep, transitive) | 0.1.58 | — | picked VS 18 generator correctly **[V]** |
| `cc` (build-dep, transitive) | 1.13.0 | — | — |

Total resolved graph: 105 packages **[V]**. Everything resolves and builds on rustc 1.98.1.

Two manifest nits (owned by the lead, not changed here):

1. `workspace.package.rust-version = "1.85"` but the `naga 31.0.1` build-dependency declares **1.87** (`sdl3-sys`, `glam`, `clap` are 1.85). Bump the workspace `rust-version` to `1.87` (or `1.88`, our practical floor) so the stated MSRV is honest and resolvers don't fight us.
2. `sdl3` enables `raw-window-handle` (pulls `objc2 0.6.5` on macOS) but **no source file uses it** — surfaces are created with `SDL_Vulkan_CreateSurface` (`crates/nfs4-gfx/src/renderer.rs:225`). Dropping that feature removes an entire macOS dependency tree.

---

## 1. Local environment audit (this Windows box)

| Tool | Found | Version | Notes |
|---|---|---|---|
| rustc / cargo | yes | 1.98.1 / 1.98.1 | `stable-x86_64-pc-windows-msvc` **[V]** |
| rustup | yes | 1.29.1 | only `stable` toolchain **[V]** |
| rustup targets | yes | `x86_64-pc-windows-msvc`, `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, `wasm32-unknown-unknown` | std only — no macOS SDK, no Linux linker: **cross-linking is impossible here** **[V]** |
| Visual Studio | yes | Build Tools **18** (`…\18\BuildTools`), MSVC **14.51.36231** | no VS 2022 installed **[V]** |
| Windows SDK | yes | 10.0.26100.0 | **[V]** |
| cmake | yes | **4.2.3** | **[V]** |
| ninja | **no** | — | **gap** (AGENTS.md lists Ninja as a dep); CMake falls back to MSBuild, which works but is slower **[V]** |
| `cl.exe` on PATH | **no** | — | only reachable via `vcvars64.bat` **[V]** |
| glslc / shaderc | **no** | — | **not a gap** — shaders compile via `naga` in `build.rs` (see §7) **[V]** |
| `naga` CLI | **no** | — | not needed; `naga` is a cargo build-dependency |
| pkg-config | **no** | — | not needed for vendored SDL3 **[V]** |
| Vulkan SDK | **no** | — | no validation layers / `glslc` locally **[V]** |
| `vulkan-1.dll` | yes | `C:\Windows\System32` | installed by GPU driver **[V]** |
| `vulkaninfo` | yes | `System32\vulkaninfo.exe` | **[V]** |
| GPU / driver | yes | RTX 4090, Vulkan 1.4 | **[V: README]** |
| python / node / git | yes | 3.14.7 / 24.21.0 / 2.56.0 | **[V]** |

CMake generator probe **[V]**:

```
cmake -G "Visual Studio 17 2022" → ERROR: could not find any instance of Visual Studio
cmake -G "Visual Studio 18 2026" → OK
cmake -G "Ninja"                 → ERROR: Ninja not found
```

`sdl3-sys`'s CMake configure nonetheless succeeded because `cmake` 0.1.58 auto-detected VS 18 **[V: `CMakeCache.txt` → `CMAKE_GENERATOR:INTERNAL=Visual Studio 18 2026`]**. So Ninja is a convenience, not a blocker.

**Network gap [V]:** `~/.cargo/config.toml` replaces crates.io with `rsproxy-sparse` (`sparse+https://rsproxy.cn/index/`), unreachable through the configured proxy (`transfer too slow`). `https://index.crates.io/` *is* reachable via `http://192.168.3.251:8888`. Local builds that need to re-resolve crates require a clean cargo home:

```bash
export CARGO_HOME=/tmp/cargohome      # bypasses the global mirror; [net] retry = 5
```

(The already-populated `target/` and `Cargo.lock` mean the current tree builds; this only bites on dependency changes.)

---

## 2. Crates: choices, versions, features

### 2.1 SDL3 — `sdl3` 0.23.0 + `sdl3-sys` 0.7.4+SDL-3.4.22

| Item | Value |
|---|---|
| High-level crate | `sdl3 = 0.23.0` (`github.com/vhspace/sdl3-rs`) **[V]** |
| Sys crate | `sdl3-sys = 0.7.4+SDL-3.4.22`, MSRV 1.85 **[V]** |
| Bundled SDL | **SDL 3.4.22** via the `sdl3-src =3.4.22` crate — C sources travel with cargo, no network at build time **[V]** |
| Extra crate | `sdl3-main 0.7.0` only if we adopt `SDL_MAIN_USE_CALLBACKS` (not used today) **[V]** |

**Linking behaviour (read from `sdl3-sys` 0.7.4 `build.rs` + `build-common.rs`) [V]:**

- Defaults are `["use-pkg-config", "use-vcpkg"]` → by default it hunts for a **system** SDL3 (`atleast_version 3.1.3`) and otherwise links `-lSDL3` from the default search path. That is what we must avoid on Windows/macOS.
- `build-from-source` runs CMake on the bundled source and that branch executes **before** the pkg-config/vcpkg probe, so it wins.
- CMake only gets `-DSDL_STATIC=ON` when `link-static` is set; a plain `build-from-source` therefore produces a **shared** SDL3, and sdl3-sys copies `SDL3.dll` / `libSDL3.so` / `libSDL3.dylib` next to the executable.
- `build-from-source-static` = `build-from-source` + `link-static` → single-file binary. The workspace already uses it **[V: workspace `Cargo.toml`]**.

**Verified by building this repo on this machine [V]:** `sdl3-sys` built SDL 3.4.22 with MSVC 14.51 through `Visual Studio 18 2026`, installing **both** `out/lib/SDL3-static.lib` (21 MB) and `out/bin/SDL3.dll`; the build script linked the static one, and

```
dumpbin /dependents target\debug\nfs4.exe
  → no SDL3.dll, no vulkan-1.dll
  → kernel32/user32/gdi32/winmm/imm32/ole32/oleaut32/version/advapi32/
    setupapi/shell32/ntdll + VCRUNTIME140.dll + api-ms-win-crt-*
```

Subsystem configuration in that build: Audio, Video, GPU, Render, Camera, Joystick, Haptic, Hidapi, Power, Sensor, Dialog, Tray **all ON** (SDL autodetects; `SDL_UNIX_CONSOLE_BUILD` off) **[V: build log]**.

Recommended feature set (matches the workspace, plus optional trimming):

| Feature | Why |
|---|---|
| `build-from-source-static` | vendored SDL 3.4.22, static link, nothing to ship |
| `ash` | `sdl3-sys/use-ash-v0-38`: SDL's Vulkan entry points take **ash's** `VkInstance`/`VkSurfaceKHR`, so `SDL_Vulkan_CreateSurface` needs no casts |
| `raw-window-handle` | **currently unused** — drop it (avoids `objc2` on macOS) |
| `build-from-source-unix-console` | **CI/headless only** (`/DSDL_UNIX_CONSOLE_BUILD=ON` lets SDL configure without X11/Wayland). Never in release artifacts. |
| `link-framework` | not used — requires a prebuilt `SDL3.xcframework` in `~/Library/Frameworks` |
| `use-pkg-config` / `use-vcpkg` / `static-link` | leave alone; `static-link` is already implied by `build-from-source-static` |

Optional size/surface trim (only effective when building from source):

```toml
sdl3 = { version = "0.23.0", features = [
  "build-from-source-static", "ash",
  "no-default-subsystems",
  "no-sdl-gpu", "no-sdl-render", "no-sdl-camera", "no-sdl-sensor",
] }
```

Audio, gamepad/controller mapping, hotplug and haptics are **SDL subsystems, not cargo features** — there is no "audio"/"gamepad" feature on the `sdl3` crate; the knobs above are the only ones **[V: full feature tables]**. Gamepad support (SDL controller DB, XInput/DualSense/HIDAPI) is compiled in by default.

### 2.2 Vulkan — `ash` 0.38.0+1.3.281 (already chosen; `vulkano` is forbidden by AGENTS.md §3)

| Item | `ash` | `vulkano` |
|---|---|---|
| Latest | **0.38.0+1.3.281** (2024-04-01 — still latest) **[V]** | 0.35.2 (2025-08), MSRV 1.75 **[V]** |
| Headers | Vulkan **1.3.281** | same (depends on ash 0.38) |
| Model | thin unsafe FFI, `loaded` (dlopen) or `linked` | big safe wrapper with its own allocator/queues |
| Verdict | **use it** — matches the THRASH-ABI port's need for exact control of formats, UMAs and draw state | rejected by project rule and by cost/benefit |

Workspace setting (keep): `ash = { version = "0.38.0", default-features = false, features = ["loaded", "std"] }` **[V]** — dynamic loader only, no `debug` impls, no link-time dependency on the loader.

Verified loader filenames inside `ash::Entry::load()` **[V: ash 0.38 source]**:

| OS | `load()` opens |
|---|---|
| Windows | `vulkan-1.dll` |
| Linux | `libvulkan.so.1` |
| macOS / iOS | **`libvulkan.dylib`** — and nothing else |

**macOS portability bug to fix before the Mac run:** `crates/nfs4-gfx/src/renderer.rs:187` calls `ash::Entry::load()`, which on macOS only tries `libvulkan.dylib`. The LunarG SDK/bundle ships `libvulkan.1.<ver>.dylib` with `libvulkan.1.dylib` / `libvulkan.dylib` symlinks; inside a `.app` neither is on the default dyld search path (`/usr/local/lib` was removed from it). Use `Entry::load_from()`:

```rust
// macOS: resolve next to the executable, fall back to the system loader
let bundle_loader = exe_dir.join("../Frameworks/libvulkan.1.dylib");
let entry = if bundle_loader.exists() {
    unsafe { ash::Entry::load_from(&bundle_loader) }
} else {
    unsafe { ash::Entry::load() }
};
```

**Version targeting.** ash's headers stop at 1.3.281 → request `VK_API_VERSION_1_3`. KosmicKrisp is a **1.4** driver and is backwards compatible; anything 1.4-only must be reached via its 1.3-promoted form **[V: header version; extension coverage per driver still [?]**].

**Portability extensions.** KosmicKrisp's manifest sets `"is_portability_driver": false`, so it enumerates **without** `VK_KHR_portability_enumeration`. Correct rule: enable `VK_KHR_portability_enumeration` + the enumeration bit **only when the instance extension is advertised** (MoltenVK / Intel Macs), and never reference `VK_KHR_portability_subset` — Khronos removes it from the spec and headers in the mid-December 2026 SDK **[V: Khronos blog 2026-11-25]**. ash 0.38's frozen 1.3.281 headers still contain it, which is harmless as long as we do not use it.

`ash-window 0.13.0` is unnecessary while SDL owns windowing.

### 2.3 Support crates

| Role | In workspace | Notes / recommendation |
|---|---|---|
| Math | `glam 0.34.3` (+`bytemuck`) | keep; `f64` only if needed. `glam::camera::rh::proj::vulkan::perspective` already used for THRASH's y-down NDC. |
| Logging | `log 0.4.35` + `env_logger 0.11.13` | fine and minimal. `tracing 0.1.44` + `tracing-subscriber 0.3.23` only if we want spans per frame/pass; `tracing-subscriber` can also ingest `log` records, so migrating later does not require touching every `log::info!`. |
| Errors | `anyhow 1.0.105`, `thiserror 2.0.21` | keep: `anyhow` in the binary/tools, `thiserror` in library crates. |
| CLI | `clap 4.6.10` (derive) | keep — also the natural home for `--dump`/`--oracle` tooling. |
| Images | `png 0.18.1` | keep. `image 0.25.10` (MSRV 1.88) is 20+ codecs we do not need; the game's real formats (FSH/QFS/FRD/FCE) are hand-written parsers. |
| Audio | *(SDL3 audio)* | keep SDL3: `SDL_OpenAudioDevice` + `SDL_AudioStream` gives WASAPI/CoreAudio/ALSA/Pulse/PipeWire, hotplug and device enumeration for free. `cpal 0.18.2` only if exclusive-mode/low-latency raw callbacks become necessary. |
| Serde/JSON | `serde 1` + `serde_json 1` | keep. |
| Pod/cast | `bytemuck 1.25.2` (derive) | mandatory for `Rvx` and other 32-byte vertex structs. |
| mmap | `memmap2 0.9.12` | keep for read-only maps of VIV/QFS archives. |
| Optional | `gpu-allocator 0.28.0` | only if manual Vulkan memory management becomes painful; a device-local arena + staging ring is enough for v1. |

---

## 3. macOS (Apple Silicon, macOS 26+)

### 3.1 KosmicKrisp — facts

| Question | Answer | Evidence |
|---|---|---|
| What is it? | **Mesa** Vulkan driver that translates Vulkan → **Metal 4**; designed/implemented/maintained by **LunarG**, MIT, upstreamed in **Mesa 26.0** | **[V]** LunarG, Mesa docs, Khronos |
| Conformance | **Vulkan 1.4 conformant** (CTS passed Sept 2026; 1.3 CTS Oct 2025) | **[V]** Khronos blog 2026-11-25 |
| Hardware | **Apple silicon M1 and later only** — never Intel Macs | **[V]** |
| OS | **macOS 26 (Tahoe) or newer**, because it is built on Metal 4. No support for macOS 25 or older. | **[V]** |
| iOS | built experimentally, **not shipped/supported** | **[V]** |
| vs MoltenVK | KosmicKrisp is the recommended conformant path on macOS 26+; Khronos **deprecated MoltenVK** (community-maintained; still needed for Intel + macOS < 26 + iOS) | **[V]** |
| Feature focus | dynamic rendering, tessellation, push descriptors, extended dynamic state, indirect draw count, subgroup ops; validation layers + DebugPrintf work | **[V]** LunarG |
| Extensions not needed | `VK_KHR_portability_enumeration` / `VK_KHR_portability_subset` (`is_portability_driver:false`) | **[V]** |

### 3.2 Getting it

1. **LunarG macOS Vulkan SDK** (recommended: loader + KosmicKrisp + MoltenVK + `vulkaninfo`/`vkconfig`/`glslc`, validation layers) — <https://vulkan.lunarg.com/sdk/home>; current train 1.4.363.x **[V]**. KosmicKrisp is a core SDK component since Sept 2026.
2. **Homebrew** — `brew install mesa vulkan-loader`: the `mesa` 26.3.2 formula selects `vulkan_drivers = "kosmickrisp,swrast"` when `MacOS.version >= :tahoe` **[V: homebrew-core `Formula/m/mesa.rb`]**, and `vulkan-loader` is 1.4.363.0 **[V]**. Lightest dev setup; no validation layers.
3. **From source** — Mesa with `meson setup … -Dplatforms=macos -Dvulkan-drivers=kosmickrisp -Dgallium-drivers= -Dopengl=false -Dzstd=disabled --prefer-static`; needs Xcode, meson ≥1.9.1, cmake, pkg-config, libclc, llvm ≥20.1.8, spirv-llvm-translator, spirv-tools **[V: Mesa docs]**.

### 3.3 Selecting the ICD

`VK_DRIVER_FILES` is the current variable; `VK_ICD_FILENAMES` is the legacy alias, and `VK_DRIVER_FILES` wins if both are set **[V: Vulkan-Loader `LoaderDriverInterface.md`]**.

```bash
# LunarG SDK — force KosmicKrisp
export VULKAN_SDK=~/VulkanSDK/1.4.363.0/macOS
export VK_DRIVER_FILES="$VULKAN_SDK/share/vulkan/icd.d/libkosmickrisp_icd.json"

# ...or MoltenVK
export VK_DRIVER_FILES="$VULKAN_SDK/share/vulkan/icd.d/MoltenVK_icd.json"

# Homebrew (paths to confirm on the Mac)
export VK_DRIVER_FILES="$(brew --prefix)/share/vulkan/icd.d/libkosmickrisp_icd.json"   # [?]
export VK_DRIVER_FILES="$(brew --prefix)/share/vulkan/icd.d/MoltenVK_icd.json"          # [?]

vulkaninfo --summary
```

Names to rely on **[V]**:

```
libvulkan_kosmickrisp.dylib   ICD dylib      manifest: libkosmickrisp_icd.json
libMoltenVK.dylib             ICD dylib      manifest: MoltenVK_icd.json
libvulkan.1.<ver>.dylib       loader        (+ libvulkan.1.dylib, libvulkan.dylib symlinks)
```

Manifest shape (bundled copy must rewrite `library_path`): **[V]**

```json
{ "file_format_version": "1.0.0",
  "ICD": { "library_path": "./libvulkan_kosmickrisp.dylib",
           "api_version": "1.3.0",
           "is_portability_driver": false } }
```

(The SDK's 1.4.335 docs still show `api_version: "1.3.0"`; a 1.4 value may have landed in 1.4.363 — read the shipped file, do not hard-code it.)

> **Docs consistency check [V]:** `README.md:154` says `VK_ICD_FILENAMES=/path/to/kosmic_krisp_icd.json`. Two corrections for that line: the shipped manifest is **`libkosmickrisp_icd.json`**, and the current variable is **`VK_DRIVER_FILES`** (`VK_ICD_FILENAMES` still works as a deprecated alias). README also omits that macOS needs the loader (`libvulkan.1.dylib`) next to the ICD — see §3.4.

### 3.4 Shipping a `.app`

Do not depend on a system-wide SDK. The loader searches the **bundle first** (`Contents/Resources/vulkan/icd.d`, `Contents/Resources/vulkan/explicit_layer.d`) **[V: LunarG guide]**:

```
nfs4.app/Contents/
  Frameworks/libvulkan.1.dylib          (+ versioned file)
  Frameworks/libvulkan_kosmickrisp.dylib
  Frameworks/libMoltenVK.dylib          (optional Intel/older-OS fallback)
  Resources/vulkan/icd.d/libkosmickrisp_icd.json     (library_path: ../../../Frameworks/...)
  Resources/vulkan/icd.d/MoltenVK_icd.json
  MacOS/nfs4
```

App Store distribution needs framework bundles instead of bare dylibs; our path is Developer ID + notarization, where dylibs in `Frameworks/` are fine.

### 3.5 Code signing, hardened runtime, Gatekeeper

- Every arm64 Mach-O needs at least an ad-hoc signature; the linker applies one automatically, so a local `cargo build` binary just runs **[V]**.
- **Hardened runtime** (`--options runtime`) turns on **library validation**: the process may only load dylibs signed with the same Team ID (or by Apple). A LunarG-signed or locally built ICD will be rejected unless we add the documented entitlement:

  ```xml
  <!-- nfs4.entitlements -->
  <key>com.apple.security.cs.disable-library-validation</key><true/>
  ```

  <https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.disable-library-validation> **[V: doc exists; entitlement semantics standard]**. Add `com.apple.security.cs.allow-dyld-environment-variables` only if we insist on driving `VK_DRIVER_FILES` from the environment; prefer bundle discovery.
- Dev signing:

  ```bash
  codesign --force --deep --options runtime --entitlements nfs4.entitlements --sign - nfs4.app
  codesign --verify --deep --strict --verbose=2 nfs4.app
  ```

- **SIP** strips `DYLD_LIBRARY_PATH` for GUI-launched apps, and Finder launches do not inherit shell env at all — one more reason the ICD lives in the bundle.
- **Gatekeeper**: locally built products carry no `com.apple.quarantine` and run normally. Downloaded zips do; since macOS 15 the old Control-click → Open bypass is gone, so users need **System Settings → Privacy & Security → Open Anyway**, or `xattr -dr com.apple.quarantine nfs4.app` **[V: macOS 15 change widely documented; exact macOS 26 wording [?]**]. The real answer is Developer ID + `xcrun notarytool submit --wait` + `xcrun stapler staple`.

### 3.6 Building macOS (must happen on a Mac)

Cross-compiling Windows/Linux → macOS is **impossible**: it needs the Apple SDK and Xcode toolchain, which cannot be redistributed. `rustup target add aarch64-apple-darwin` provides only std — this box has that target installed and still cannot link a single macOS binary **[V]**. Use an Apple Silicon Mac or a GitHub `macos-26` runner.

```bash
rustup target add aarch64-apple-darwin
export MACOSX_DEPLOYMENT_TARGET=26.0      # KosmicKrisp requires macOS 26
cargo build --release --target aarch64-apple-darwin
```

`MACOSX_DEPLOYMENT_TARGET` is honoured by rustc, `cc-rs` (so SDL's C build emits a matching `-mmacosx-version-min`) and CMake. A 26.0-built binary refuses to start on older macOS — acceptable given the target, and it is exactly LunarG's "current + previous major" policy.

### 3.7 Reconciliation with `docs/research/repo-survey-platform.md`

That survey (same day, but written before the Khronos announcement and before the vendored build existed) makes two macOS claims that are now **outdated**; everything else in its §C2 (dual-ICD *architecture*, `NFS4_VK_DRIVER=auto|moltenvk|kosmickrisp` knob, capability logging, explicit feature probing) still stands and should be kept.

| Survey claim | Status | What to do |
|---|---|---|
| "Any Vulkan-on-macOS instance **must** enable `VK_KHR_portability_enumeration` + the enumerate-portability bit" (§C2) | **outdated** — that is MoltenVK's requirement. KosmicKrisp is conformant, sets `is_portability_driver: false`, and needs neither; enabling the bit unnecessarily is what makes the loader also expose MoltenVK **[V: LunarG macOS SDK guide]** | enable the extension/bit **only if advertised** (i.e. on Intel/older-OS MoltenVK systems); never require `VK_KHR_portability_subset` |
| "Ship **MoltenVK** as the default for the first playable milestone, KosmicKrisp opt-in" (§C2) | **reversed by events** — Khronos deprecated MoltenVK on 2026-11-25 (community-maintained, no new Vulkan versions/extensions); KosmicKrisp is 1.4-conformant and the recommended macOS 26+ path **[V]** | default to **KosmicKrisp** on macOS 26+ (which is our stated target), bundle MoltenVK only as the Intel/macOS<26 fallback; keep the `NFS4_VK_DRIVER` knob and log the resolved ICD once at startup |
| "GitHub `macos-15` runners do not ship a macOS 26 SDK" (§C4) | **superseded** — `macos-26` (arm64) and `xcode-27` runner images exist **[V]** | the matrix can use `macos-26`; only GPU *runtime* access on hosted runners remains unverified **[?]** |

Consequence for code: the instance-creation helper should do `if advertised { enable portability }` rather than a hard-on flag, and the only hard requirement on macOS 26+ is "a loader + a 1.3 ICD" (KosmicKrisp).

Concrete spots in `crates/nfs4-gfx/src/renderer.rs` (read, not modified):

- **L192–200** enables `VK_KHR_portability_enumeration` + `ENUMERATE_PORTABILITY_KHR` unconditionally under `#[cfg(target_os = "macos")]`. KosmicKrisp's guide explicitly asks apps to *not* assume it is present. Two failure modes: on a system whose loader does not advertise it, `vkCreateInstance` fails with `VK_ERROR_EXTENSION_NOT_PRESENT`; and when a user has both ICDs installed, the enumeration bit makes the loader expose **MoltenVK as well** (listed first in the SDK install), so device selection may silently land on the deprecated driver. Fix: query `enumerate_instance_extension_properties(None)`, push the name only if present, and prefer the physical device whose `deviceName`/`driverID` matches KosmicKrisp when both are listed.
- **L267–279** enables `VK_KHR_portability_subset` only when advertised — correct, and it is exactly the right MoltenVK fallback. Leave it, but remember the extension symbol disappears from Vulkan headers after the December 2026 SDK; the code must stay `if advertised` so a future ash bump can drop the name constant without a behaviour change.

---

## 4. Linux (Ubuntu 26.04, x86_64)

### 4.1 Packages in Ubuntu 26.04 "resolute" **[V: packages.ubuntu.com/resolute]**

| Purpose | Package | Version |
|---|---|---|
| Vulkan loader (runtime, dlopen'ed) | `libvulkan1` | 1.4.341.0-1 |
| Loader headers/import lib (only for `linked` builds) | `libvulkan-dev` | same source |
| ICDs: RADV, ANV, **lavapipe**, nouveau, virtio | `mesa-vulkan-drivers` | 26.0.3-1ubuntu1 |
| `vulkaninfo`, `vkcube` | `vulkan-tools` | universe **[version ?]** |
| GLSL→SPIR-V (only if we ever add GLSL) | `glslc` | 2026.1-1 |
| SPIR-V tooling | `spirv-tools` | 2026.1-1 |
| System SDL3 (**3.4.2 — older than our vendored 3.4.22**) | `libsdl3-dev` / `libsdl3-0` | 3.4.2+ds-1ubuntu1 |

Vendor SDL3 on Linux too (distro build lags). `libsdl3-dev` is only a local shortcut.

### 4.2 Build deps for vendored SDL3 (X11 + Wayland desktop build)

```bash
sudo apt-get install -y build-essential pkg-config cmake ninja-build git \
  libasound2-dev libpulse-dev libpipewire-0.3-dev \
  libx11-dev libxext-dev libxrandr-dev libxcursor-dev libxfixes-dev libxi-dev \
  libxss-dev libxtst-dev libxkbcommon-dev libdrm-dev libgbm-dev \
  libgl1-mesa-dev libgles2-mesa-dev libegl1-mesa-dev \
  libdbus-1-dev libudev-dev libusb-1.0-0-dev libdecor-0-dev \
  libwayland-dev wayland-protocols
sudo apt-get install -y libvulkan1 vulkan-tools mesa-vulkan-drivers
```

Derived from SDL's `docs/README-linux.md` Ubuntu list, minus audio backends we will never ship (JACK/sndio/ibus/thai/fribidi) **[V]**. If CMake reports a missing X11/Wayland component, that file is the authority.

> **Docs consistency check [V]:** `README.md:143` shows `sudo apt install build-essential cmake ninja-build libvulkan1 mesa-vulkan-drivers` — that is a **runtime** set, not enough to build the vendored SDL3. A Linux `cargo build` also needs the X11/Wayland `-dev` packages (SDL's CMake sanity check aborts without at least one video backend). Either add the list above to README or split it into "build" vs "run" lines.

### 4.3 Headless / CI rendering with lavapipe

Ubuntu 26.04's Mesa ships the CPU Vulkan driver as **`/usr/share/vulkan/icd.d/lvp_icd.json`** (no `.x86_64` suffix any more) **[V: package file list]**:

```bash
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json
export SDL_VIDEODRIVER=dummy        # only valid for a unix-console SDL build (no X11/Wayland)
export VK_LOADER_DEBUG=all          # when nothing enumerates
vulkaninfo --summary
cargo test --release -- --nocapture
```

With `SDL_VIDEODRIVER=dummy`, `SDL_Vulkan_CreateSurface(window, …)` has no real window: for CI either pass a null window, or render offscreen and compare PNGs. If the CI job also needs the desktop SDL build, install the X11/Wayland dev packages instead of enabling `build-from-source-unix-console` — do not put the console flag in release builds, it removes real windowing.

### 4.4 Self-contained artifact

A static Linux binary is not realistic (SDL loads X11/Wayland/ALSA/udev at runtime; glibc cannot be statically linked safely). Ship a tarball with `nfs4` + `assets/`, optionally `libvulkan.so.1` + an ICD, and document runtime deps: `libvulkan1`, `libx11-6`, `libwayland-client0`, `libdecor-0-0`, `libasound2t64`, `libudev1`, plus glibc ≥ the 26.04 baseline (**record `ldd --version` from the runner [?]**). Build inside 26.04 to lock that baseline; older distros are out of scope.

---

## 5. Windows 10/11 (x86_64-pc-windows-msvc)

### 5.1 Toolchain
- VS 2022 **or** 2026 Build Tools with "Desktop development with C++" (MSVC x64 + Win10/11 SDK). This box: VS 18 BuildTools, MSVC 14.51.36231, SDK 10.0.26100 **[V]**.
- rustc 1.98 locates MSVC itself; if `link.exe not found` ever appears, run from a Developer Prompt (`vcvars64.bat`). `cl.exe` is not on PATH by default here **[V]**.
- `rustc --print target-list` includes the host triple; `rustup target add x86_64-pc-windows-msvc` is already satisfied **[V]**.

### 5.2 CRT: keep the dynamic CRT (default)
Rust's MSVC default is `/MD`; `sdl3-sys` deliberately clears `CMAKE_MSVC_RUNTIME_LIBRARY` so vendored SDL also uses `/MD` **[V: build script + `CMakeCache.txt`]**. Do not enable `+crt-static` unless SDL is forced to `/MT` too:

```bash
# only if a fully self-contained CRT is ever required
RUSTFLAGS="-C target-feature=+crt-static" \
CMAKE_ARGS="-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded" cargo build --release
```

Two CRTs mean two heaps; SDL-allocated memory freed by Rust (or the reverse) corrupts. Single-file deployment comes from static **SDL**, not static CRT. **[?]** verify the `CMAKE_ARGS` override reaches the nested configure (sdl3-sys sets the variable to an empty value; a later `-D` should win).

### 5.3 What ships next to `nfs4.exe`

| File | Needed? | Source |
|---|---|---|
| `SDL3.dll` | **No** with `build-from-source-static` (verified: the built exe does not import it). **Yes** for a plain `build-from-source` build — sdl3-sys copies it next to the binary. | build output |
| `vulkan-1.dll` | present on any machine with a Vulkan-capable GPU driver (`C:\Windows\System32`); loaded lazily by ash, so the exe still starts without it — show a clear "update your GPU driver" error instead of crashing. Bundling the loader from the Vulkan SDK alongside the exe is optional insurance. | system |
| `VCRUNTIME140.dll`, `api-ms-win-crt-*.dll` | **Yes, a real dependency** (verified via `dumpbin`): the exe needs the **VC++ 2015–2022 x64 redistributable**. Most Win10/11 machines have it; to be safe either ship the redistributable DLLs app-locally or document the requirement. Switching to `+crt-static` would remove it but brings the `/MT`-vs-`/MD` mismatch from §5.2. | system / redist |
| `assets/` | yes | our build |

### 5.4 Console window / subsystem

Rust binaries on Windows default to the **console subsystem**, so the game opens a black console window. Keep it for now (it is where `env_logger` writes and where panics surface), and flip it only for release artifacts:

```rust
// crates/nfs4/src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
```

Caveat: with `windows_subsystem = "windows"` there is no stdout/stderr, so release builds must log to a file (`--log-file`) before the switch is made. Do **not** adopt `SDL_MAIN_USE_CALLBACKS`/`sdl3-main` just for this — SDL3's `SDL_main` exists to give you `WinMain`, and a plain Rust `main` plus the subsystem attribute achieves the same thing with fewer moving parts.

### 5.5 DPI awareness

SDL3 sets DPI awareness **programmatically** at `SDL_Init(SDL_INIT_VIDEO)` (it resolves `SetProcessDpiAwarenessContext`/`SetProcessDPIAware` dynamically); SDL2's `SDL_HINT_WINDOWS_DPI_AWARENESS` **no longer exists in SDL3** **[V: SDL3 `SDL_hints.h` — no such hint; `src/video/windows/SDL_windowsvideo.c` calls the APIs]**. No manifest is strictly required. Recommended anyway for a shipped game: embed a manifest declaring `PerMonitorV2` + Win10/11 `supportedOS` GUIDs, so nothing is blurry before SDL initialises. We render at fixed internal resolutions (the original's 640×480/800×600/1024×768) and scale in Vulkan, so treat `SDL_GetDisplayContentScale` as a hint, not a mandate. **[?]** check mixed-DPI monitor switching.

### 5.6 Running the original `nfs4.exe` as oracle
- `re/ida/bin/nfs4.exe` is a **32-bit x86 Win32** binary; Win10/11 x64 runs it natively via WOW64.
- It is Direct3D 7-era; wrap it with **dgVoodoo2** (D3D7/8 → D3D11/12) for stable frame capture and use OBS game capture, or dgVoodoo's screenshot key, at the original 640×480.
- Linux: `wine` needs 32-bit support (`dpkg --add-architecture i386`, `wine32`); D3D7 goes through WineD3D (DXVK needs D3D9+). Fine for behaviour/asset comparison, not pixel-exact.
- macOS: no 32-bit execution on Apple silicon and no supported WOW64 path → **not** an oracle platform.
- Keep it read-only: copy a pristine install to a scratch dir per run, hash `nfs4.exe`/`eacsnd.dll`, and never let the harness write beside `E:\NFS4` (AGENTS.md §3).

---

## 6. Build commands

```bash
# ── dev loop ──────────────────────────────────────────────────────
cargo build
cargo run --release -- --game E:/NFS4 --track UK

# ── Windows 10/11 ────────────────────────────────────────────────
# from "x64 Native Tools Command Prompt for VS"
cargo build --release --target x86_64-pc-windows-msvc
# → target/x86_64-pc-windows-msvc/release/nfs4.exe  (+ assets/)

# ── Linux (Ubuntu 26.04) ─────────────────────────────────────────
cargo build --release --target x86_64-unknown-linux-gnu
# → target/x86_64-unknown-linux-gnu/release/nfs4

# ── macOS 26+ / Apple silicon (must run on a Mac) ────────────────
rustup target add aarch64-apple-darwin
export MACOSX_DEPLOYMENT_TARGET=26.0
cargo build --release --target aarch64-apple-darwin
# → target/aarch64-apple-darwin/release/nfs4 → assemble nfs4.app (§3.4/§3.5)
```

Notes: `lto = "thin"` + `codegen-units = 1` are already in the workspace release profile **[V]**; use `-C target-cpu=native` only for local profiling, never for artifacts; keep `--locked` in CI so `Cargo.lock` is authoritative.

---

## 7. Shader build strategy (already implemented: naga in `build.rs`)

**Project rule (AGENTS.md §3): shaders compile offline to SPIR-V at build time, no shader compiler at runtime.** The workspace already does this correctly: `crates/nfs4-gfx/build.rs` parses `crates/nfs4-gfx/shaders/thrash.wgsl` with **`naga 31.0.1`** (`features = ["wgsl-in", "spv-out"]`), validates it, emits SPIR-V with `LABEL_VARYINGS | CLAMP_FRAG_DEPTH`, and writes it to `OUT_DIR/thrash.spv` for `include_bytes!` **[V: source + Cargo.lock]**.

That is the recommended strategy, because `naga` is an ordinary **build-dependency**: nothing has to be installed on Windows/macOS/Linux, CI needs no Vulkan SDK, and the output is reproducible with `--locked` **[V]**.

| Option | Verdict | Notes |
|---|---|---|
| **`naga` in `build.rs` (current)** | **keep** | WGSL source, no external tool, identical on all three OSes; `naga 31.0.1` MSRV **1.87** → raise `workspace.package.rust-version` from 1.85. |
| `glslc` (shaderc CLI) | fallback only | needs the Vulkan SDK (Win/macOS) or Ubuntu `glslc 2026.1-1` **[V]**; **not installed locally [V]**. Choose only if we decide GLSL 450 is a better fit than WGSL for the fixed-function port. |
| `shaderc` crate (in `build.rs`) | avoid | builds glslang + SPIRV-Tools via CMake/git submodules; slow and fragile on Windows. |
| Committed `.spv` files | **not needed** | would only help if we wanted `cargo build` to work without a build dependency; `naga` already gives us that, and committing binaries invites drift. |

Rules that matter across all three drivers: keep SPIR-V targeting **Vulkan 1.3** semantics; query `vkGetPhysicalDeviceFeatures2` instead of assuming geometry shaders / 64-bit ops (KosmicKrisp's coverage of legacy features is **[?]**); keep a dev-only `MESA_KK_DEBUG=msl` path on macOS to read the generated Metal when a frame misrenders **[V: Mesa docs]**; and re-validate on every change — `naga` validation failures are compile errors, which is exactly the safety net we want.

---

## 8. Scripts and CI

`scripts/build.sh` (positional target) and `scripts/run.sh` exist **[V]**; `.github/workflows/ci.yml` already builds the three targets **[V]**. Review of that workflow against the verified facts above — no files were changed:

| # | Finding | Fix |
|---|---|---|
| 1 | `ubuntu-latest` is **Ubuntu 26.04** today **[V]** — the matrix is already correct; consider pinning `ubuntu-26.04` explicitly so a future `-latest` bump can't silently change the glibc baseline. | pin the label |
| 2 | Linux deps omit `libwayland-dev`'s companion **`wayland-protocols`**, `libdecor-0-dev`, `libegl1-mesa-dev`, `libgbm-dev`. SDL's CMake then builds **X11-only** (autodetect), which is fine for the `SDL_VIDEODRIVER=x11` smoke test but silently drops Wayland for anyone reusing the job. | add them, or document "X11-only CI" |
| 3 | `VK_ICD_FILENAMES` is the **deprecated** alias; the smoke test's `find … lvp_icd*.json` is nicely robust to the old `.x86_64.json` vs new `.json` naming, but switch to `VK_DRIVER_FILES` **[V: Loader docs]**. | one-line env rename |
| 4 | `mesa-utils`/`xvfb` are fine; `libvulkan-dev` isn't needed for a `loaded` ash build (harmless, keeps `vulkaninfo` happy). | leave |
| 5 | macOS job never sets **`MACOSX_DEPLOYMENT_TARGET=26.0`** → the binary is built for rustc's default (11.0) and SDL's C objects for the SDK default, which is inconsistent with README's documented build line and hides the real floor. | add the env at job level |
| 6 | Builds are not `--locked`; a stale `Cargo.lock` or a yanked crate can produce a different graph on CI than locally. | add `--locked` |
| 7 | No `Swatinem/rust-cache`; every run re-vendors and re-compiles SDL3 (~1–3 min). | add cache keyed on the target triple |
| 8 | No packaging step and no `.app` assembly/signing on macOS — artifacts die with the runner. | add `scripts/package.sh` / `package-macos.sh` |
| 9 | `cargo fmt --check` runs on all three OSes; it only needs one. | `if: runner.os == 'Linux'` |

Proposed script surface, extending what exists:

```
scripts/
  build.sh          # exists: scripts/build.sh <triple>   →  add --profile/--locked/--tests flags
  run.sh            # exists
  package.sh        # stage dist/<artifact> from target/<triple>/release + assets
  package-macos.sh  # .app assembly, ICD copy, codesign --options runtime (+ notarize later)
  run-headless.sh   # VK_DRIVER_FILES=lvp_icd.json SDL_VIDEODRIVER=dummy smoke test (as in ci.yml)
```

Rules: idempotent; write only to `target/` and `dist/`; never embed absolute paths; echo the exact command run. No shader script is needed while §7 stands.

Artifact names: `nfs4-<version>-<os>-<arch>.<ext>`

```
nfs4-0.1.0-windows-x86_64.zip     (nfs4.exe + assets/ + VC-redist note)
nfs4-0.1.0-linux-x86_64.tar.gz    (nfs4 + assets/ + README)
nfs4-0.1.0-macos-arm64.zip        (nfs4.app)
```

### Matrix reference (unchanged labels, with the fixes above applied)

Runner labels verified against `actions/runner-images` (2026-12-11) **[V]**: `windows-latest` = Windows Server 2025; **`ubuntu-latest` = Ubuntu 26.04** (`ubuntu-26.04` also exists); `macos-26` = macOS 26 **arm64** (`macos-latest` resolves there too).


```yaml
# Delta against the current .github/workflows/ci.yml (keep its structure and job names)

env:
  CARGO_TERM_COLOR: always
  RUST_BACKTRACE: 1
  MACOSX_DEPLOYMENT_TARGET: '26.0'      # (§3.6) real floor for KosmicKrisp

jobs:
  build:
    strategy:
      matrix:
        include:
          - os: windows-latest
            target: x86_64-pc-windows-msvc
          - os: ubuntu-26.04             # pin, don't ride -latest (§8 #1)
            target: x86_64-unknown-linux-gnu
          - os: macos-26
            target: aarch64-apple-darwin
    steps:
      # after dtolnay/rust-toolchain:
      - uses: Swatinem/rust-cache@v2     # §8 #7 — SDL3 C rebuild is the expensive part
        with:
          key: ${{ matrix.target }}

      - name: Linux build dependencies
        if: runner.os == 'Linux'
        run: |
          sudo apt-get install -y --no-install-recommends \
            cmake ninja-build build-essential pkg-config \
            libvulkan1 mesa-vulkan-drivers vulkan-tools \
            libx11-dev libxext-dev libxrandr-dev libxi-dev libxcursor-dev \
            libxfixes-dev libxss-dev libxkbcommon-dev libdrm-dev libgbm-dev \
            libwayland-dev wayland-protocols libdecor-0-dev \
            libasound2-dev libpulse-dev libudev-dev \
            libgl1-mesa-dev libegl1-mesa-dev

      - name: Format check (once)
        if: runner.os == 'Linux'         # §8 #9
        run: cargo fmt --all -- --check

      - name: Build
        run: cargo build --workspace --release --locked --target ${{ matrix.target }}

      - name: Test
        run: cargo test --workspace --release --locked --target ${{ matrix.target }}

      - name: Package
        shell: bash
        run: ./scripts/package.sh --triple ${{ matrix.target }} --out dist/

      - uses: actions/upload-artifact@v4
        with:
          name: nfs4-${{ matrix.target }}
          path: dist/

  linux-smoke:
    # in the existing job, replace the ICD env line only:
    #   export VK_ICD_FILENAMES="$(find ... lvp_icd*.json | head -1)"
    # with:
    #   export VK_DRIVER_FILES="$(find /usr/share/vulkan/icd.d -name 'lvp_icd*.json' | head -1)"
```

macOS note: the `macos-26` runner has no Vulkan driver preinstalled, so that job compiles/packages (and can `codesign --sign -`); doing a real KosmicKrisp smoke test there needs the SDK installed (`brew install --cask vulkan-sdk`, then `VK_DRIVER_FILES=$VULKAN_SDK/share/vulkan/icd.d/libkosmickrisp_icd.json`) **[?]** — Metal GPU access on hosted runners is unverified. Real validation of KosmicKrisp needs either that runner experiment or a local M-series Mac.

macOS note: the `macos-26` runner has no Vulkan driver preinstalled, so that job compiles/packages (and can `codesign --sign -`); doing a real KosmicKrisp smoke test there needs the SDK installed (`brew install --cask vulkan-sdk`, then `VK_DRIVER_FILES=$VULKAN_SDK/share/vulkan/icd.d/libkosmickrisp_icd.json`) **[?]** — Metal GPU access on hosted runners is unverified. Real validation of KosmicKrisp needs either that runner experiment or a local M-series Mac.

---

## 9. Risks / open questions

1. **macOS 26 hard floor.** KosmicKrisp needs Metal 4; Intel Macs and macOS ≤ 25 are unsupported unless we also ship MoltenVK with a fallback path. Decide "macOS 26+ only" (matches README) vs dual-driver bundle. **[?]**
2. **`Entry::load()` on macOS only tries `libvulkan.dylib`** and `renderer.rs:187` uses it — must switch to `Entry::load_from()` with a bundle-relative loader path before the first Mac run, or the app dies at startup. **[V]**
3. **ash stops at Vulkan 1.3.281** headers while the driver is 1.4: stay within 1.3 core; a 1.4-only need would require patched/generated bindings. **[V/?]**
4. **`VK_KHR_portability_subset` disappears from headers** in the mid-December 2026 SDK — never reference it. ash's frozen headers protect us today. **[V]**
5. **Static SDL3 on macOS** is the documented-but-discouraged path ("SDL doesn't recommend static linking"); if audio/dialog break there, fall back to `libSDL3.dylib` in `.app/Frameworks` with `@rpath`. **[?]** — test early on the Mac.
6. **Windows VC++ runtime dependency** (`VCRUNTIME140.dll`) is real; decide redist-vs-app-local before the first public build. **[V]**
7. **MSRV metadata mismatch**: workspace says 1.85, `naga` needs 1.87. **[V]**
8. **`docs/research/repo-survey-platform.md` §C2 is stale on macOS** (MoltenVK-first default, "portability extension is mandatory") — see §3.7; the lead should annotate or supersede that section so future agents do not implement the old rule. **[V]**
9. **Local crate resolution is broken** by the rsproxy mirror; dependency changes on this box need `CARGO_HOME` pointed at a clean directory (or a fixed mirror). **[V]**
10. **Ninja missing locally** (AGENTS.md lists it): optional, but install it for faster vendored C builds. **[V]**
11. **No validation layers locally** — install the Vulkan SDK before debugging any synchronization issue. **[V]**

---

## 10. Sources

- `Cargo.lock` + `target/debug/build/sdl3-sys-*/{output,out/build/CMakeCache.txt}` of this workspace (vendored SDL build, generator, static vs shared, `dumpbin` dependencies).
- `sdl3-sys` 0.7.4 `build.rs` / `build-common.rs` / `config.txt`; crates.io index + `/api/v1` metadata for every version cited.
- ash 0.38.0 `ash/src/entry.rs` (`load`, `load_from`, per-OS library names) and crates.io feature table.
- LunarG: <https://www.lunarg.com/products/kosmickrisp/>; <https://www.lunarg.com/kosmickrisp-achieves-vulkan-1-4-conformance-on-apple-silicon/>; macOS Vulkan SDK getting-started (`VK_DRIVER_FILES`, bundle layout, `libkosmickrisp_icd.json`).
- Khronos: <https://www.khronos.org/blog/from-portability-to-conformance-a-new-chapter-for-layered-vulkan-on-apple> (2026-11-25).
- Mesa: <https://docs.mesa3d.org/drivers/kosmickrisp.html>; Vulkan-Loader `docs/LoaderDriverInterface.md`.
- Ubuntu 26.04 package pages and the `mesa-vulkan-drivers` file list (`lvp_icd.json`).
- SDL: `docs/README-linux.md`, `include/SDL3/SDL_hints.h`, `src/video/windows/SDL_windowsvideo.c`.
- `actions/runner-images` README (labels and OS mapping); Homebrew `mesa.rb` (`kosmickrisp,swrast` on Tahoe+), `molten-vk` 1.4.2, `vulkan-loader` 1.4.363.0.
- Apple: Disable Library Validation Entitlement, Notarization/Hardened Runtime docs; macOS 15 Gatekeeper flow change.
