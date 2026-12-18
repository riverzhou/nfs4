#!/usr/bin/env python3
"""Dump the complete readable address space of a live Windows process.

The earlier ``tools/research/retail_snap.py`` tool was intended for the retail
game, but it only walked ``module_base .. module_base + 0x10000000``.  That
misses every DLL loaded above 256 MiB and every heap allocation outside the
256 MiB window after the image base.  For the memory replayer we need the
complete process address space: the renderer DLL, its globals, the Vulkan
loader/driver allocations, all texture caches and the game heaps.

This script attaches read-only (PROCESS_QUERY_INFORMATION | PROCESS_VM_READ),
walks ``VirtualQueryEx`` from address 0 to the user-mode limit and writes:

* ``<out>.bin``          - concatenated readable bytes (no gaps)
* ``<out>.bin.ranges.json`` - [{start, end, offset, protect, kind}]
* ``<out>.modules.json`` - loaded module table from ToolHelp32
* ``<out>.meta.json``    - pid, timestamp, address-space statistics

It never writes process memory, never suspends the target and never touches
``E:\\NFS4``.  A 32-bit game normally produces a few hundred MiB; use the same
output schema as the historical ``ready1.bin`` so analysis tools can consume
both.
"""

from __future__ import annotations

import argparse
import ctypes as C
import ctypes.wintypes as W
import datetime as _dt
import json
import os
import struct
import sys
import time
from pathlib import Path

k32 = C.WinDLL("kernel32", use_last_error=True)
psapi = C.WinDLL("psapi", use_last_error=True)

PROCESS_QUERY_INFORMATION = 0x0400
PROCESS_VM_READ = 0x0010
TH32CS_SNAPPROCESS = 0x00000002
TH32CS_SNAPMODULE = 0x00000008
TH32CS_SNAPMODULE32 = 0x00000010
MEM_COMMIT = 0x1000
PAGE_NOACCESS = 0x01
PAGE_GUARD = 0x100


class MEMORY_BASIC_INFORMATION(C.Structure):
    _fields_ = [
        ("BaseAddress", C.c_void_p),
        ("AllocationBase", C.c_void_p),
        ("AllocationProtect", W.DWORD),
        ("__alignment1", W.DWORD),
        ("RegionSize", C.c_size_t),
        ("State", W.DWORD),
        ("Protect", W.DWORD),
        ("Type", W.DWORD),
        ("__alignment2", W.DWORD),
    ]


class PROCESSENTRY32W(C.Structure):
    _fields_ = [
        ("dwSize", W.DWORD),
        ("cntUsage", W.DWORD),
        ("th32ProcessID", W.DWORD),
        ("th32DefaultHeapID", C.c_void_p),
        ("th32ModuleID", W.DWORD),
        ("cntThreads", W.DWORD),
        ("th32ParentProcessID", W.DWORD),
        ("pcPriClassBase", W.LONG),
        ("dwFlags", W.DWORD),
        ("szExeFile", W.WCHAR * 260),
    ]


class MODULEENTRY32W(C.Structure):
    _fields_ = [
        ("dwSize", W.DWORD),
        ("th32ModuleID", W.DWORD),
        ("th32ProcessID", W.DWORD),
        ("GlblcntUsage", W.DWORD),
        ("ProccntUsage", W.DWORD),
        ("modBaseAddr", C.c_void_p),
        ("modBaseSize", W.DWORD),
        ("hModule", W.HMODULE),
        ("szModule", W.WCHAR * 256),
        ("szExePath", W.WCHAR * 260),
    ]


def _setup_prototypes() -> None:
    k32.OpenProcess.argtypes = [W.DWORD, W.BOOL, W.DWORD]
    k32.OpenProcess.restype = W.HANDLE
    k32.CloseHandle.argtypes = [W.HANDLE]
    k32.CloseHandle.restype = W.BOOL
    k32.VirtualQueryEx.argtypes = [
        W.HANDLE,
        C.c_void_p,
        C.POINTER(MEMORY_BASIC_INFORMATION),
        C.c_size_t,
    ]
    k32.VirtualQueryEx.restype = C.c_size_t
    k32.ReadProcessMemory.argtypes = [
        W.HANDLE,
        C.c_void_p,
        C.c_void_p,
        C.c_size_t,
        C.POINTER(C.c_size_t),
    ]
    k32.ReadProcessMemory.restype = W.BOOL
    k32.CreateToolhelp32Snapshot.argtypes = [W.DWORD, W.DWORD]
    k32.CreateToolhelp32Snapshot.restype = W.HANDLE
    k32.Process32FirstW.argtypes = [W.HANDLE, C.POINTER(PROCESSENTRY32W)]
    k32.Process32NextW.argtypes = [W.HANDLE, C.POINTER(PROCESSENTRY32W)]
    k32.Module32FirstW.argtypes = [W.HANDLE, C.POINTER(MODULEENTRY32W)]
    k32.Module32NextW.argtypes = [W.HANDLE, C.POINTER(MODULEENTRY32W)]
    k32.IsWow64Process.argtypes = [W.HANDLE, C.POINTER(W.BOOL)]
    k32.IsWow64Process.restype = W.BOOL


def find_pid(name_or_pid: str) -> int:
    if name_or_pid.isdigit():
        return int(name_or_pid)
    snap = k32.CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
    if snap == W.HANDLE(-1).value:
        raise OSError("CreateToolhelp32Snapshot failed")
    entry = PROCESSENTRY32W()
    entry.dwSize = C.sizeof(entry)
    try:
        ok = k32.Process32FirstW(snap, C.byref(entry))
        while ok:
            if entry.szExeFile.lower() == name_or_pid.lower():
                return int(entry.th32ProcessID)
            ok = k32.Process32NextW(snap, C.byref(entry))
    finally:
        k32.CloseHandle(snap)
    raise SystemExit(f"process {name_or_pid!r} not found")


def list_modules(pid: int) -> list[dict]:
    snap = k32.CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid)
    if snap == W.HANDLE(-1).value:
        return []
    entry = MODULEENTRY32W()
    entry.dwSize = C.sizeof(entry)
    modules: list[dict] = []
    try:
        ok = k32.Module32FirstW(snap, C.byref(entry))
        while ok:
            base = int(entry.modBaseAddr or 0)
            modules.append(
                {
                    "name": entry.szModule,
                    "path": entry.szExePath,
                    "base": base,
                    "base_hex": hex(base),
                    "size": int(entry.modBaseSize),
                }
            )
            ok = k32.Module32NextW(snap, C.byref(entry))
    finally:
        k32.CloseHandle(snap)
    return modules


def read_region(handle: int, base: int, size: int) -> bytes:
    buf = C.create_string_buffer(size)
    got = C.c_size_t(0)
    if not k32.ReadProcessMemory(
        handle, C.c_void_p(base), buf, C.c_size_t(size), C.byref(got)
    ):
        # A region can span a page that became unreadable between the
        # VirtualQueryEx call and ReadProcessMemory.  Retry page by page so a
        # single hole does not discard the whole allocation.
        out = bytearray()
        for off in range(0, size, 0x1000):
            n = min(0x1000, size - off)
            page = C.create_string_buffer(n)
            g = C.c_size_t(0)
            if k32.ReadProcessMemory(
                handle,
                C.c_void_p(base + off),
                page,
                C.c_size_t(n),
                C.byref(g),
            ):
                out.extend(page.raw[: g.value])
            elif out:
                break
        return bytes(out)
    return buf.raw[: got.value]


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("process", help="image name (nfs4.exe) or decimal PID")
    ap.add_argument("--out", type=Path, required=True, help="output prefix")
    ap.add_argument(
        "--max-region-mb",
        type=int,
        default=1024,
        help="skip single regions larger than this (default 1024 MiB; 0 = no limit)",
    )
    args = ap.parse_args(argv[1:])

    if os.name != "nt":
        raise SystemExit("full_dump.py requires Windows")
    _setup_prototypes()

    pid = find_pid(args.process)
    handle = k32.OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, False, pid)
    if not handle:
        raise SystemExit(f"OpenProcess failed: {C.get_last_error()}")

    wow64 = W.BOOL(0)
    k32.IsWow64Process(handle, C.byref(wow64))
    if wow64.value:
        limit = 0x1_0000_0000
    else:
        limit = 0x7FFF_FFFF_FFFF
    if args.max_region_mb == 0:
        max_region = limit
    else:
        max_region = args.max_region_mb * 1024 * 1024

    args.out.parent.mkdir(parents=True, exist_ok=True)
    blob_path = args.out.with_suffix(args.out.suffix + ".bin")
    ranges_path = args.out.with_suffix(args.out.suffix + ".bin.ranges.json")

    started = time.time()
    ranges: list[dict] = []
    skipped: list[dict] = []
    total = 0
    addr = 0
    with blob_path.open("wb") as out:
        mbi = MEMORY_BASIC_INFORMATION()
        while addr < limit:
            if not k32.VirtualQueryEx(
                handle, C.c_void_p(addr), C.byref(mbi), C.sizeof(mbi)
            ):
                break
            base = int(mbi.BaseAddress or 0)
            size = int(mbi.RegionSize)
            if size <= 0:
                break
            protect = int(mbi.Protect)
            readable = (
                mbi.State == MEM_COMMIT
                and not (protect & PAGE_NOACCESS)
                and not (protect & PAGE_GUARD)
            )
            if readable:
                if size > max_region:
                    skipped.append(
                        {"start": hex(base), "size": size, "reason": "max-region-mb"}
                    )
                else:
                    data = read_region(handle, base, size)
                    if data:
                        ranges.append(
                            {
                                "start": base,
                                "end": base + len(data),
                                "offset": total,
                                "protect": hex(protect),
                                "kind": int(mbi.Type),
                            }
                        )
                        out.write(data)
                        total += len(data)
            addr = base + size

    k32.CloseHandle(handle)
    ranges_path.write_text(json.dumps(ranges))
    modules = list_modules(pid)
    args.out.with_suffix(args.out.suffix + ".modules.json").write_text(
        json.dumps(modules, indent=1)
    )
    meta = {
        "pid": pid,
        "wow64": bool(wow64.value),
        "limit": hex(limit),
        "started_utc": _dt.datetime.now(_dt.timezone.utc).isoformat(),
        "elapsed_s": round(time.time() - started, 2),
        "bytes": total,
        "regions": len(ranges),
        "modules": len(modules),
        "skipped": skipped,
    }
    args.out.with_suffix(args.out.suffix + ".meta.json").write_text(
        json.dumps(meta, indent=1)
    )
    print(
        f"pid {pid}: {total} bytes in {len(ranges)} readable regions, "
        f"{len(modules)} modules, {time.time() - started:.1f}s -> {blob_path}"
    )
    if skipped:
        print(f"skipped {len(skipped)} large regions (see .meta.json)", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
