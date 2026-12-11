# THRASH ABI research artefacts

These files support `docs/THRASH_API.md` and `docs/THRASH_EXISTING_DRIVER.md`. They were produced
on 2026-12-11 against `E:\NFS4` (read-only) and copies under `work/`.

The task option "dump into `re/thrash/`" was not used because this session was restricted to
`docs/` and `tools/research/`; the decompilation is under `out/vulkana_ida/pseudocode/` instead.

## Scripts

| File | Purpose |
|---|---|
| `pe_exports.py` | dependency-free PE/COFF parser; prints or writes JSON with every export (ordinal, decorated name, RVA/VA, `@N` arg bytes / dword count, forwarder, aliases), sections, data directories and imports. Works on any THRASH driver DLL, not just `vulkana.dll`. |
| `ida_dump_vulkana.py` | IDA Pro 9.4 headless script: dumps every export, its size/`ret N`, callees and referenced strings, and Hex-Rays output for exports plus key internal functions into `out/vulkana_ida/`. |
| `ida_dump_nfs4_loader.py` | IDA script for the pre-analysed `nfs4.exe` database: resolves the 33 `_THRASH_*` name strings, config strings (`ThrashDriver`, `thrash.ini`, `File`, `Type`, …) and `LoadLibraryA`/`GetProcAddress` call sites, and decompiles the holders. Output in `out/nfs4_loader/`. |
| `ida_dump_nfs4_helpers.py` | decompiles the `thrash.ini`/`SetDllDirectoryA`/loader helper functions around `0x504BDC`, `0x55A580`, `0x566914`. |
| `work/scan_paths.py` | throwaway path/PDB/SPIR-V scanner used for the provenance notes. |

## JSON / dumps

| File | Contents |
|---|---|
| `vulkana_exports.json` | canonical 48-export table for `vulkana.dll` (schema `thrash-pe-exports/1`), plus imports/sections/data directories and SHA-256. |
| `out/vulkana_ida/exports.json` | per-export RVA, size, `ret` bytes, callees, strings, pseudocode path. |
| `out/vulkana_ida/key_functions.json`, `pseudocode/` | Hex-Rays output used for the behavior table in `THRASH_EXISTING_DRIVER.md`. |
| `out/vulkana_ida/strings.json`, `summary.md` | referenced strings and index. |
| `out/nfs4_loader/refs.json`, `functions.json`, `pseudocode/` | evidence for the loader/config sections in `THRASH_API.md`. |
| `out/launch_test/thrash_vulkan.log` | log written by the 20 s windowed launch of the copied game. |

## Reproduce

```bash
# 1. exports (no IDA needed)
python tools/research/pe_exports.py E:/NFS4/drivers/vulkan/vulkana.dll \
    -o tools/research/vulkana_exports.json

# 2. vulkana decompilation
cp E:/NFS4/drivers/vulkan/vulkana.dll tools/research/work/vulkana.dll
"/c/Program Files/IDA Professional 9.4/idat.exe" -A \
    -Ltools/research/out/vulkana_ida/ida.log \
    -S"tools/research/ida_dump_vulkana.py" \
    tools/research/work/vulkana.dll

# 3. nfs4.exe loader evidence (requires the existing .i64 copy)
cp re/ida/bin/nfs4.exe.i64 tools/research/work/nfs4.exe.i64
"/c/Program Files/IDA Professional 9.4/idat.exe" -A \
    -Ltools/research/out/nfs4_loader/ida.log \
    -S"tools/research/ida_dump_nfs4_loader.py" \
    tools/research/work/nfs4.exe.i64
"/c/Program Files/IDA Professional 9.4/idat.exe" -A \
    -L/tmp/ida_helpers.log \
    -S"tools/research/ida_dump_nfs4_helpers.py" \
    tools/research/work/nfs4.exe.i64
```

IDA writes its `.i64` next to the input, so always run it on the `work/` copy, never on
`E:\NFS4`. The original game tree was never written to.

## Launch test

A 504 MiB copy of the installation was made under `work/nfs4_game`, configured windowed
(`WindowMode=1`, 1280×720, `LogLevel=1`, `NoMovies=1`), and run with:

```bash
timeout -s KILL 20 ./nfs4.exe
```

Exit 137 after 20.03 s, no stdout/stderr; `thrash_vulkan.log` shows Vulkan 1.4 device init,
MAILBOX present mode and a 1280×720 swapchain. The copy was deleted after the test to keep the
workspace small; only `out/launch_test/thrash_vulkan.log` is retained.

## Confidence

- Export names / `@N` / ordinals: machine-parsed from the PE and from `nfs4.exe` strings — certain.
- C signatures: AZHS DX7 reference declarations and its `.def` — high confidence, corroborated by
  the `@N` byte counts and the Vulkan driver's `ret N` instructions.
- `_THRASH_readrect@24` / `_THRASH_writerect@24` (stride argument) and
  `NFS4_GetFrameProbeStats` (cdecl, 80-byte out buffer): inferred from names/decompilation.
- Exact `vulkana.dll` behavior: Hex-Rays plus disassembly; aliases were checked at the byte level.
