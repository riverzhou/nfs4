#!/usr/bin/env python3
"""Read values out of a retail NFS4 memory dump by virtual address.

Supports two inputs:

* a Windows **full memory dump** (`procdump -ma`): the module list is parsed from
  the dump's memory descriptor and the `.data`/`.rdata` sections of `nfs4.exe` are
  located, so addresses given as absolute VAs (imagebase 0x400000) resolve directly;
* a **raw range dump** (`label=start-end` in a JSON sidecar), for when the dump was
  produced by a debugger with `dump memory file start end`.

Usage::

    python tools/research/dump_read.py build/rdc/nfs4.dmp \
        0x7C85EC:u32 0x7C85F0:u32 0x5BA2F0:u32 0x7C85E8:f32

Each argument is `ADDRESS:TYPE` with TYPE in u8/u16/u32/i32/f32/f64/hex32/ascii.

The addresses come from the decompiled sources (`re/decompiled`) and the IDA
exports (`re/ida/out/globals.csv`); see docs/ALIGNMENT_SOURCES.md for the method.
"""

from __future__ import annotations

import json
import struct
import sys
from pathlib import Path

IMAGE_BASE = 0x400000
SECTION_ALIGN = 0x1000


def read_pe_sections(exe: Path) -> list[tuple[str, int, int, int]]:
    """Return [(name, virtual_address, raw_offset, raw_size)] for an on-disk PE."""
    data = exe.read_bytes()
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
    opt = e_lfanew + 24
    sec = opt + struct.unpack_from("<H", data, e_lfanew + 20)[0]
    out = []
    for i in range(nsec):
        off = sec + i * 40
        name = data[off : off + 8].rstrip(b"\0").decode("latin1")
        vsize = struct.unpack_from("<I", data, off + 8)[0]
        vaddr = struct.unpack_from("<I", data, off + 12)[0]
        raw_size = struct.unpack_from("<I", data, off + 16)[0]
        raw_off = struct.unpack_from("<I", data, off + 20)[0]
        # MinGW-built PEs often leave VirtualSize at zero, so the file-backed
        # range has to come from SizeOfRawData.
        span = max(vsize, raw_size)
        out.append((name, IMAGE_BASE + vaddr, raw_off, span))
    return out


def read_from_exe(exe: Path, va: int, n: int) -> bytes | None:
    """Read `n` bytes at virtual address `va` straight out of an on-disk PE."""
    for _name, vbase, raw_off, raw_size in read_pe_sections(exe):
        if vbase <= va < vbase + raw_size:
            data = exe.read_bytes()
            off = raw_off + (va - vbase)
            return data[off : off + n]
    return None


def decode(raw: bytes, kind: str) -> str:
    if kind == "u8":
        return str(raw[0])
    if kind == "u16":
        return str(struct.unpack_from("<H", raw, 0)[0])
    if kind == "u32":
        return str(struct.unpack_from("<I", raw, 0)[0])
    if kind == "i32":
        return str(struct.unpack_from("<i", raw, 0)[0])
    if kind == "f32":
        return f"{struct.unpack_from('<f', raw, 0)[0]:.6g}"
    if kind == "f64":
        return f"{struct.unpack_from('<d', raw, 0)[0]:.6g}"
    if kind == "hex32":
        return f"0x{struct.unpack_from('<I', raw, 0)[0]:08X}"
    if kind == "ascii":
        return raw.split(b"\0")[0].decode("latin1", "replace")
    raise SystemExit(f"unknown type {kind}")


def main(argv: list[str]) -> int:
    if len(argv) < 3:
        print(__doc__)
        return 2
    target = Path(argv[1])
    queries = []
    for arg in argv[2:]:
        addr_s, _, kind = arg.partition(":")
        queries.append((int(addr_s, 0), kind or "u32"))

    if target.suffix.lower() in {".exe", ".dll"}:
        # Reading constants straight out of the shipped binary - no dump needed.
        for va, kind in queries:
            size = 8 if kind in {"f64"} else (1 if kind in {"u8"} else 4)
            raw = read_from_exe(target, va, size)
            if raw is None or len(raw) < size:
                print(f"0x{va:08X}: <not mapped in {target.name}>")
                continue
            print(f"0x{va:08X}: {decode(raw, kind)}")
        return 0

    sidecar = target.with_suffix(target.suffix + ".ranges.json")
    if sidecar.is_file():
        ranges = json.loads(sidecar.read_text())
        blob = target.read_bytes()
        for va, kind in queries:
            for r in ranges:
                start, end, off = r["start"], r["end"], r["offset"]
                if start <= va < end:
                    size = 8 if kind == "f64" else (1 if kind == "u8" else 4)
                    raw = blob[off + (va - start) : off + (va - start) + size]
                    print(f"0x{va:08X}: {decode(raw, kind)}")
                    break
            else:
                print(f"0x{va:08X}: <not in any dumped range>")
        return 0

    print(
        "A full minidump needs the module table; for now please dump the ranges\n"
        "explicitly, e.g. with WinDbg/x64dbg:\n"
        "    .writemem D:\\dump_data.bin 0x400000 L0x700000\n"
        "and write a sidecar D:\\dump_data.bin.ranges.json:\n"
        '    [{"start": 4194304, "end": 11534336, "offset": 0}]\n'
        "or point this script at nfs4.exe itself to read shipped constants.",
        file=sys.stderr,
    )
    return 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
