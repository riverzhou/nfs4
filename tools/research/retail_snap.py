#!/usr/bin/env python3
"""Take a synchronised snapshot of the running retail game.

Two things are captured at the same instant:

* the **Vulkan frame** - triggered by sending the RenderDoc capture hotkey (F12)
  to the game window, which only works when the game was started through
  `renderdoccmd capture` (see `launch` below);
* the **process memory** of `nfs4.exe` - the module's file-backed sections plus
  `.bss`, read with ReadProcessMemory and written to `<out>.bin` alongside a
  `<out>.bin.ranges.json` sidecar that `tools/research/dump_read.py` understands.

Usage::

    python tools/research/retail_snap.py launch        # start under RenderDoc
    python tools/research/retail_snap.py snap NAME     # F12 + memory dump -> build/rdc/NAME.*

Run `launch` first, park the car, then `snap`. The .rdc file appears in the
RenderDoc temp folder after the game exits (or immediately, check
%TEMP%/RenderDoc).
"""

from __future__ import annotations

import ctypes
import ctypes.wintypes as wt
import json
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RENDERDOC = ROOT / "build/tools/RenderDoc_1.47_64/renderdoccmd.exe"
GAME = Path("E:/NFS4/nfs4.exe")
OUTDIR = ROOT / "build/rdc"

PROCESS_QUERY_INFORMATION = 0x0400
PROCESS_VM_READ = 0x0010
TH32CS_SNAPPROCESS = 0x00000002
TH32CS_SNAPMODULE = 0x00000008
TH32CS_SNAPMODULE32 = 0x00000010
MEM_COMMIT = 0x1000
PAGE_GUARD = 0x100
PAGE_NOACCESS = 0x01


class PROCESSENTRY32(ctypes.Structure):
    _fields_ = [
        ("dwSize", wt.DWORD),
        ("cntUsage", wt.DWORD),
        ("th32ProcessID", wt.DWORD),
        ("th32DefaultHeapID", ctypes.POINTER(ctypes.c_ulong)),
        ("th32ModuleID", wt.DWORD),
        ("cntThreads", wt.DWORD),
        ("th32ParentProcessID", wt.DWORD),
        ("pcPriClassBase", ctypes.c_long),
        ("dwFlags", wt.DWORD),
        ("szExeFile", ctypes.c_char * 260),
    ]


class MODULEENTRY32(ctypes.Structure):
    _fields_ = [
        ("dwSize", wt.DWORD),
        ("th32ModuleID", wt.DWORD),
        ("th32ProcessID", wt.DWORD),
        ("GlblcntUsage", wt.DWORD),
        ("ProccntUsage", wt.DWORD),
        ("modBaseAddr", ctypes.POINTER(ctypes.c_byte)),
        ("modBaseSize", wt.DWORD),
        ("hModule", wt.HMODULE),
        ("szModule", ctypes.c_char * 256),
        ("szExePath", ctypes.c_char * 260),
    ]


class MEMORY_BASIC_INFORMATION(ctypes.Structure):
    _fields_ = [
        ("BaseAddress", ctypes.c_void_p),
        ("AllocationBase", ctypes.c_void_p),
        ("AllocationProtect", wt.DWORD),
        ("RegionSize", ctypes.c_size_t),
        ("State", wt.DWORD),
        ("Protect", wt.DWORD),
        ("Type", wt.DWORD),
    ]


kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
user32 = ctypes.WinDLL("user32", use_last_error=True)


def find_process(name: str = "nfs4.exe") -> tuple[int, int, str]:
    """Return (pid, base_address, exe_path) for the first matching process."""
    snap = kernel32.CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
    entry = PROCESSENTRY32()
    entry.dwSize = ctypes.sizeof(PROCESSENTRY32)
    pid = 0
    if kernel32.Process32First(snap, ctypes.byref(entry)):
        while True:
            if entry.szExeFile.decode("latin1").lower() == name.lower():
                pid = entry.th32ProcessID
                break
            if not kernel32.Process32Next(snap, ctypes.byref(entry)):
                break
    kernel32.CloseHandle(snap)
    if not pid:
        raise SystemExit(f"{name} is not running")

    snap = kernel32.CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid)
    mod = MODULEENTRY32()
    mod.dwSize = ctypes.sizeof(MODULEENTRY32)
    base, path = 0, ""
    if kernel32.Module32First(snap, ctypes.byref(mod)):
        while True:
            if mod.szModule.decode("latin1").lower() == name.lower():
                base = ctypes.cast(mod.modBaseAddr, ctypes.c_void_p).value or 0
                path = mod.szExePath.decode("latin1")
                break
            if not kernel32.Module32Next(snap, ctypes.byref(mod)):
                break
    kernel32.CloseHandle(snap)
    if not base:
        raise SystemExit(f"could not find the {name} module in pid {pid}")
    return pid, base, path


def dump_memory(out_base: Path) -> list[dict]:
    """Dump committed, readable regions of nfs4.exe into one blob + ranges."""
    pid, base, path = find_process()
    print(f"nfs4.exe pid {pid}, module base 0x{base:08X}")

    handle = kernel32.OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, False, pid)
    if not handle:
        raise SystemExit(f"OpenProcess failed: {ctypes.get_last_error()}")

    mbi = MEMORY_BASIC_INFORMATION()
    # Walk the whole user-mode address space.  The old code stopped at
    # ``base + 0x10000000`` which silently omitted the loaded renderer DLL
    # (vulkana.dll is at 0x5B7C0000 in the ready1 run), every allocation above
    # 256 MiB and the Vulkan loader/driver heaps.  Those regions contain the
    # driver globals and texture staging that the memory replayer needs.
    # tools/memory_recon/full_dump.py is the standalone version of this walk.
    addr = 0
    limit = 0x7FFF_FFFF_FFFF
    blob = bytearray()
    ranges: list[dict] = []
    while addr < limit and kernel32.VirtualQueryEx(
        handle, ctypes.c_void_p(addr), ctypes.byref(mbi), ctypes.sizeof(mbi)
    ):
        size = mbi.RegionSize
        protect = mbi.Protect
        readable = (
            mbi.State == MEM_COMMIT
            and not (protect & PAGE_NOACCESS)
            and not (protect & PAGE_GUARD)
        )
        if readable and size:
            buf = ctypes.create_string_buffer(size)
            got = ctypes.c_size_t(0)
            if kernel32.ReadProcessMemory(
                handle, ctypes.c_void_p(addr), buf, size, ctypes.byref(got)
            ):
                data = buf.raw[: got.value]
                if data:
                    ranges.append(
                        {"start": addr, "end": addr + len(data), "offset": len(blob)}
                    )
                    blob.extend(data)
        addr += size or 0x1000

    kernel32.CloseHandle(handle)
    blob_path = out_base.with_suffix(out_base.suffix + ".bin")
    blob_path.write_bytes(blob)
    sidecar = blob_path.with_suffix(blob_path.suffix + ".ranges.json")
    sidecar.write_text(json.dumps(ranges))
    print(f"wrote {blob_path} ({len(blob)/1e6:.1f} MB over {len(ranges)} ranges)")
    print(f"wrote {sidecar}")
    return ranges


def send_capture_key(title_part: str = "Need for Speed") -> bool:
    """Send F12 to the game window (RenderDoc's capture hotkey)."""
    found = []

    @ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    def cb(hwnd, _lparam):
        length = user32.GetWindowTextLengthW(hwnd)
        if length:
            buf = ctypes.create_unicode_buffer(length + 1)
            user32.GetWindowTextW(hwnd, buf, length + 1)
            if title_part.lower() in buf.value.lower():
                found.append((hwnd, buf.value))
                return False
        return True

    user32.EnumWindows(cb, 0)
    if not found:
        print(f"no window matching {title_part!r}")
        return False
    hwnd, title = found[0]
    print(f"window {hwnd} {title!r}")
    user32.SetForegroundWindow(hwnd)
    time.sleep(0.4)
    VK_F12 = 0x7B
    user32.keybd_event(VK_F12, 0, 0, 0)
    time.sleep(0.05)
    user32.keybd_event(VK_F12, 0, 2, 0)
    print("sent F12 (RenderDoc capture)")
    return True


def launch() -> None:
    """Start the game under RenderDoc so F12 captures frames."""
    OUTDIR.mkdir(parents=True, exist_ok=True)
    cmd = [
        str(RENDERDOC),
        "capture",
        "-c",
        str(OUTDIR / "retail"),
        "-w",
        "--opt-verify-buffer-access",
        "--opt-disallow-vsync",
        str(GAME),
    ]
    print(" ".join(cmd))
    subprocess.Popen(cmd, cwd=str(GAME.parent))


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print(__doc__)
        return 2
    what = argv[1].lower()
    if what == "launch":
        launch()
        print("game starting under RenderDoc; park the car and say when ready")
        return 0
    if what == "snap":
        name = argv[2] if len(argv) > 2 else "snap"
        OUTDIR.mkdir(parents=True, exist_ok=True)
        send_capture_key()
        time.sleep(0.8)  # let RenderDoc finish the capture before dumping
        dump_memory(OUTDIR / name)
        return 0
    if what == "probe":
        pid, base, path = find_process()
        print(f"pid {pid} base 0x{base:08X} {path}")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
