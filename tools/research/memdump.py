#!/usr/bin/env python3
"""Read-only process memory dump for live-game research.

Usage:
    python tools/research/memdump.py nfs4.exe --out build/memdump --scan

Attaches with PROCESS_QUERY_INFORMATION | PROCESS_VM_READ only (never writes),
walks the address space with VirtualQueryEx and writes each committed, readable
region to its own file plus an index.json. `--scan` looks for markers we care
about (FCE magic, TGA header, 'car.fce', 'RIVER', track ids) and reports file
offsets so the data can be located without dumping everything.

Dumps stay in build/ (gitignored): they contain retail game data and must not be
committed.
"""
from __future__ import annotations

import ctypes as C
import json
import os
import struct
import sys
from ctypes import wintypes as W

k32 = C.WinDLL("kernel32", use_last_error=True)
psapi = C.WinDLL("psapi", use_last_error=True)

PROCESS_QUERY_INFORMATION = 0x0400
# --- proper 64-bit signatures (ctypes defaults truncate handles) ---
k32.OpenProcess.argtypes = [W.DWORD, W.BOOL, W.DWORD]
k32.OpenProcess.restype = W.HANDLE
k32.CloseHandle.argtypes = [W.HANDLE]
k32.CloseHandle.restype = W.BOOL
psapi.EnumProcesses.argtypes = [C.POINTER(W.DWORD), W.DWORD, C.POINTER(W.DWORD)]
psapi.EnumProcesses.restype = W.BOOL
psapi.GetModuleBaseNameW.argtypes = [W.HANDLE, W.HMODULE, W.LPWSTR, W.DWORD]
psapi.GetModuleBaseNameW.restype = W.DWORD

PROCESS_VM_READ = 0x0010
MEM_COMMIT = 0x1000
PAGE_GUARD = 0x100
PAGE_NOACCESS = 0x01
READABLE = {0x02, 0x04, 0x20, 0x40, 0x08, 0x80}


class MEMORY_BASIC_INFORMATION(C.Structure):
    _fields_ = [
        ("BaseAddress", W.LPVOID),
        ("AllocationBase", W.LPVOID),
        ("AllocationProtect", W.DWORD),
        ("__alignment1", W.DWORD),
        ("RegionSize", C.c_size_t),
        ("State", W.DWORD),
        ("Protect", W.DWORD),
        ("Type", W.DWORD),
        ("__alignment2", W.DWORD),
    ]


def find_pid(name: str) -> int:
    arr = (W.DWORD * 4096)()
    size = W.DWORD()
    for proc in (W.DWORD * 4096)():
        pass
    if not psapi.EnumProcesses(arr, C.sizeof(arr), C.byref(size)):
        raise OSError("EnumProcesses failed")
    count = size.value // C.sizeof(W.DWORD)
    for i in range(count):
        pid = arr[i]
        if not pid:
            continue
        h = k32.OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, False, pid)
        if not h:
            continue
        try:
            buf = C.create_unicode_buffer(1024)
            n = W.DWORD()
            if psapi.GetModuleBaseNameW(h, None, buf, 1024) and buf.value.lower() == name.lower():
                return pid
        finally:
            k32.CloseHandle(h)
    raise SystemExit(f"process {name} not found")


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    name = sys.argv[1]
    pid_arg = int(name) if name.isdigit() else 0
    out = "build/memdump"
    if "--out" in sys.argv:
        out = sys.argv[sys.argv.index("--out") + 1]
    scan = "--scan" in sys.argv
    pid = pid_arg if pid_arg else find_pid(name)
    h = k32.OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, False, pid)
    if not h:
        raise SystemExit(f"OpenProcess failed: {C.get_last_error()}")
    os.makedirs(out, exist_ok=True)
    hit_needles = {
        "fce_magic": struct.pack("<I", 0x00101014),
        "tga_24": bytes([0, 0, 2, 0, 0, 0, 0, 0]),
        "car_fce": b"car.fce",
        "car_tga": b"car00.tga",
        "river": b"RIVER",
        "hills": b"HILLS",
    }
    addr = 0
    index = []
    scanned = 0
    while addr < 0x7FFF_FFFF_FFFF:
        mbi = MEMORY_BASIC_INFORMATION()
        if not k32.VirtualQueryEx(h, C.c_void_p(addr), C.byref(mbi), C.sizeof(mbi)):
            break
        base = int(mbi.BaseAddress or 0)
        size = int(mbi.RegionSize)
        if size == 0:
            break
        readable = (
            mbi.State == MEM_COMMIT
            and not (mbi.Protect & PAGE_GUARD)
            and (mbi.Protect & 0xFF) != PAGE_NOACCESS
            and (mbi.Protect & 0xFF) in READABLE
        )
        if readable and size >= 0x1000:
            buf = C.create_string_buffer(size)
            got = C.c_size_t(0)
            if k32.ReadProcessMemory(h, C.c_void_p(base), buf, size, C.byref(got)):
                data = buf.raw[: got.value]
                entry = {"base": hex(base), "size": len(data), "protect": hex(mbi.Protect)}
                if scan:
                    hits = {}
                    for key, needle in hit_needles.items():
                        off = data.find(needle)
                        count = data.count(needle)
                        if off >= 0:
                            hits[key] = {"first": off, "count": count}
                    if hits:
                        entry["hits"] = hits
                    if hits:
                        fn = os.path.join(out, f"r_{base:012x}.bin")
                        with open(fn, "wb") as fh:
                            fh.write(data)
                        entry["file"] = fn
                        scanned += 1
                    # keep the index small when not scanning
                    index.append(entry)
                else:
                    fn = os.path.join(out, f"r_{base:012x}.bin")
                    with open(fn, "wb") as fh:
                        fh.write(data)
                    entry["file"] = fn
                    index.append(entry)
        addr = base + size
    with open(os.path.join(out, "index.json"), "w") as fh:
        json.dump({"pid": pid, "regions": index}, fh, indent=1)
    print(f"pid {pid}: {len(index)} regions, {scanned} with marker hits -> {out}")
    k32.CloseHandle(h)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
