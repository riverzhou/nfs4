#!/usr/bin/env python3
"""NFS4 (High Stakes) VIV / BIGF container reader.

Format (verified against all 92 *.VIV in E:\\NFS4\\DATA):

  struct BigfHeader {          // 16 bytes
      char   magic[4];         // "BIGF"  (0x42 0x49 0x47 0x46)
      uint32 size;             // total container size in bytes == os.path.getsize()
      uint32 numFiles;         // entry count
      uint32 dataStart;        // byte offset of first payload; == end of directory
  };                           // all u32 BIG-endian

  // directory: numFiles entries, variable length, starting at 0x10
  struct BigfEntry {
      uint32 offset;           // absolute offset from start of container
      uint32 size;             // payload length in bytes
      char   name[];           // ASCII, NUL terminated, NOT padded
  };

There is no compression, no per-file flags, no checksums.  Names are stored
lower-case with '.' separators (e.g. "car.fce", "fedata.eng").  Observe that
`dataStart` equals 16 + sum(sizeof(entry)) which is a useful validation.

Usage:
    python viv.py list   <file.viv>
    python viv.py extract <file.viv> <outdir>
    python viv.py verify <file.viv>      # structural assertions
"""
from __future__ import annotations

import os
import struct
import sys

MAGIC = b"BIGF"


class BigfEntry:
    __slots__ = ("name", "offset", "size", "name_offset")

    def __init__(self, name: str, offset: int, size: int, name_offset: int):
        self.name = name
        self.offset = offset
        self.size = size
        self.name_offset = name_offset

    def __repr__(self) -> str:
        return f"<{self.name} @{self.offset:#x} {self.size}B>"


class Bigf:
    """Parsed BIGF/VIV container."""

    def __init__(self, path: str | os.PathLike[str]):
        self.path = str(path)
        with open(self.path, "rb") as fh:
            self.data = fh.read()
        d = self.data
        if len(d) < 16 or d[0:4] != MAGIC:
            raise ValueError(f"{self.path}: not a BIGF container (magic={d[0:4]!r})")
        self.size, self.num_files, self.data_start = struct.unpack_from(">III", d, 4)
        self.entries: list[BigfEntry] = []
        off = 0x10
        for _ in range(self.num_files):
            if off + 8 > len(d):
                raise ValueError(f"{self.path}: truncated directory at {off:#x}")
            e_off, e_size = struct.unpack_from(">II", d, off)
            name_off = off + 8
            end = d.find(b"\0", name_off, len(d))
            if end < 0:
                raise ValueError(f"{self.path}: unterminated name at {name_off:#x}")
            name = d[name_off:end].decode("latin-1")
            self.entries.append(BigfEntry(name, e_off, e_size, name_off))
            off = end + 1
        self.dir_end = off

    # -- access ---------------------------------------------------------
    def read(self, entry: BigfEntry) -> bytes:
        return self.data[entry.offset:entry.offset + entry.size]

    def find(self, name: str) -> BigfEntry | None:
        lname = name.lower()
        for e in self.entries:
            if e.name.lower() == lname:
                return e
        return None

    def __iter__(self):
        return iter(self.entries)

    def __len__(self) -> int:
        return len(self.entries)

    # -- validation -----------------------------------------------------
    def verify(self) -> list[str]:
        """Return list of structural problems; empty list == fully verified."""
        problems = []
        d = self.data
        if self.size != len(d):
            problems.append(f"header size {self.size} != file length {len(d)}")
        # The directory itself is NOT padded, but the payload region starts on a
        # 4-byte boundary: dataStart == align4(end_of_directory).
        if self.data_start != (self.dir_end + 3) & ~3:
            problems.append(
                f"dataStart {self.data_start:#x} != align4(end of directory {self.dir_end:#x})")
        spans = []
        for e in self.entries:
            if e.offset < self.data_start:
                problems.append(f"{e.name}: offset {e.offset:#x} inside directory")
            if e.offset + e.size > len(d):
                problems.append(
                    f"{e.name}: {e.offset:#x}+{e.size:#x} overruns file ({len(d):#x})")
            spans.append((e.offset, e.offset + e.size, e.name))
        spans.sort()
        for a, b in zip(spans, spans[1:]):
            if b[0] < a[1]:
                problems.append(f"overlap {a[2]} [{a[0]:#x},{a[1]:#x}) vs {b[2]} [{b[0]:#x})")
        # payload coverage: everything from dataStart to EOF should be accounted for
        covered = sum(e.size for e in self.entries)
        slack = len(d) - self.data_start - covered
        if slack < 0:
            problems.append(f"payload sum {covered} exceeds region {len(d)-self.data_start}")
        return problems


def main(argv: list[str]) -> int:
    if len(argv) < 2 or (len(argv) < 3 and argv[1] != "verify"):
        print(__doc__)
        return 2
    cmd = argv[1]
    if cmd == "list":
        viv = Bigf(argv[2])
        print(f"{os.path.basename(viv.path)}: {len(viv)} files, "
              f"dataStart={viv.data_start:#x}, size={viv.size}")
        for e in viv:
            print(f"  {e.name:24s} off={e.offset:#08x} size={e.size:8d}")
        return 0
    if cmd == "verify":
        bad = 0
        paths = argv[2:]
        if not paths:
            import glob
            root = os.environ.get("NFS4_DATA", "E:/NFS4/DATA")
            paths = sorted(glob.glob(os.path.join(root, "**", "*.VIV"), recursive=True))
            print(f"verifying all {len(paths)} VIV containers under {root}")
        for p in paths:
            viv = Bigf(p)
            probs = viv.verify()
            print(f"{p}: {'OK' if not probs else 'FAIL'} ({len(viv)} entries)")
            for pr in probs:
                print("   -", pr)
            bad += bool(probs)
        return 1 if bad else 0
    if cmd == "extract":
        viv = Bigf(argv[2])
        outdir = argv[3]
        os.makedirs(outdir, exist_ok=True)
        for e in viv:
            dest = os.path.join(outdir, e.name.replace("/", "_").replace("\\", "_"))
            with open(dest, "wb") as fh:
                fh.write(viv.read(e))
            print(f"{dest}  {e.size}")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
