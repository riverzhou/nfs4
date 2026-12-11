#!/usr/bin/env python3
"""Parse the PE export table of a THRASH renderer DLL and emit JSON.

The NFS4 renderer ABI is a set of stdcall entry points exported with
Watcom-style decoration: `_THRASH_<name>@<argbytes>`.  This tool intentionally
does not use pefile: it parses the DOS/NT headers, section table, and the
IMAGE_EXPORT_DIRECTORY by hand so the result can be used as primary evidence
and audited against the binary.

Usage:
    python tools/research/pe_exports.py E:/NFS4/drivers/vulkan/vulkana.dll \
        -o tools/research/vulkana_exports.json

Output JSON shape (stable):
{
  "schema": "thrash-pe-exports/1",
  "file": "...",
  "sha256": "...",
  "file_size": 632320,
  "machine": "i386",
  "pe_kind": "PE32",
  "timestamp": 1792058161,
  "timestamp_iso": "...",
  "image_base": 268435456,
  "entry_point_rva": 284581,
  "dll_name": "vulkana.dll",
  "ordinal_base": 1,
  "number_of_functions": 48,
  "number_of_names": 48,
  "exports": [
      {"ordinal": 1, "name": "NFS4_GetFrameProbeStats", "plain_name": ...,
       "rva": 0x12280, "va": 0x10012280, "arg_bytes": null, "arg_dwords": null,
       "is_stdcall": false, "forwarder": null, "aliases": []}
  ],
  "sections": [...],
  "data_directories": [...]
}
"""

import argparse
import datetime
import hashlib
import json
import os
import re
import struct
import sys

IMAGE_FILE_MACHINE = {
    0x014C: "i386",
    0x8664: "amd64",
    0x01C0: "arm",
    0x01C4: "armv7",
    0xAA64: "arm64",
}
DIR_NAMES = {
    "export": 0, "import": 1, "resource": 2, "exception": 3, "security": 4,
    "basereloc": 5, "debug": 6, "architecture": 7, "globalptr": 8, "tls": 9,
    "load_config": 10, "bound_import": 11, "iat": 12, "delay_import": 13,
    "clr": 14, "reserved": 15,
}
DECORATION_RE = re.compile(r"^_(?P<stem>.+?)@(?P<bytes>\d+)$")


class PEError(Exception):
    pass


def u16(buf, off):
    return struct.unpack_from("<H", buf, off)[0]


def u32(buf, off):
    return struct.unpack_from("<I", buf, off)[0]


def cstr(buf, off):
    if off is None or off < 0 or off >= len(buf):
        return None
    end = buf.find(b"\0", off)
    if end < 0:
        end = len(buf)
    return buf[off:end].decode("latin-1", "replace")


class PE:
    def __init__(self, path):
        self.path = os.path.abspath(path)
        with open(path, "rb") as fh:
            self.buf = fh.read()
        self._parse()

    def _parse(self):
        b = self.buf
        if len(b) < 0x40 or b[:2] != b"MZ":
            raise PEError("not an MZ/PE file")
        e_lfanew = u32(b, 0x3C)
        if b[e_lfanew:e_lfanew + 4] != b"PE\0\0":
            raise PEError("missing PE signature at 0x%X" % e_lfanew)
        coff = e_lfanew + 4
        self.machine = u16(b, coff)
        self.number_of_sections = u16(b, coff + 2)
        self.timestamp = u32(b, coff + 4)
        self.size_of_optional_header = u16(b, coff + 16)
        self.characteristics = u16(b, coff + 18)
        opt = coff + 20
        magic = u16(b, opt)
        self.pe_kind = {0x10B: "PE32", 0x20B: "PE32+"}.get(magic)
        if self.pe_kind is None:
            raise PEError("unknown optional header magic 0x%X" % magic)
        self.image_base = u32(b, opt + 28) if magic == 0x10B else struct.unpack_from("<Q", b, opt + 24)[0]
        self.entry_point_rva = u32(b, opt + 16)
        self.size_of_image = u32(b, opt + 56)
        self.size_of_headers = u32(b, opt + 60)
        self.subsystem = u16(b, opt + 68)
        self.dll_characteristics = u16(b, opt + 70)
        dd_count_off = opt + (92 if magic == 0x10B else 108)
        dd_off = opt + (96 if magic == 0x10B else 112)
        self.number_of_rva_and_sizes = u32(b, dd_count_off)
        self.data_directories = []
        for i in range(self.number_of_rva_and_sizes):
            rva, size = u32(b, dd_off + 8 * i), u32(b, dd_off + 8 * i + 4)
            self.data_directories.append({"index": i, "name": next((k for k, v in DIR_NAMES.items() if v == i), "?"),
                                          "rva": rva, "size": size})
        # sections
        self.sections = []
        sec = opt + self.size_of_optional_header
        for i in range(self.number_of_sections):
            off = sec + 40 * i
            name = cstr(b, off) or ""
            vsize, vaddr, rawsize, rawptr = u32(b, off + 8), u32(b, off + 12), u32(b, off + 16), u32(b, off + 20)
            chars = u32(b, off + 36)
            self.sections.append({"name": name, "virtual_size": vsize, "virtual_address": vaddr,
                                  "raw_size": rawsize, "raw_pointer": rawptr, "characteristics": chars})
        self.export_dir_rva = self.data_directories[0]["rva"] if self.data_directories else 0

    def rva_to_off(self, rva):
        if rva < self.size_of_headers:
            return rva
        for s in self.sections:
            start = s["virtual_address"]
            span = max(s["virtual_size"], s["raw_size"])
            if start <= rva < start + span:
                delta = rva - start
                if delta >= s["raw_size"]:
                    raise PEError("RVA 0x%X is in uninitialized tail of %s" % (rva, s["name"]))
                return s["raw_pointer"] + delta
        raise PEError("RVA 0x%X is not mapped by any section" % rva)

    def read_u32(self, rva):
        return u32(self.buf, self.rva_to_off(rva))

    def read_cstr(self, rva):
        return cstr(self.buf, self.rva_to_off(rva))

    def exports(self):
        if not self.export_dir_rva:
            return []
        ed = self.export_dir_rva
        (characteristics, timestamp, major, minor, name_rva, base, nfuncs, nnames,
         addr_funcs, addr_names, addr_ordinals) = struct.unpack_from("<IIHHIIIIIII", self.buf, self.rva_to_off(ed))
        self.export_name = self.read_cstr(name_rva) if name_rva else None
        self.ordinal_base = base
        self.number_of_functions = nfuncs
        self.number_of_names = nnames
        rvas = [self.read_u32(addr_funcs + 4 * i) for i in range(nfuncs)]
        names = [self.read_cstr(self.read_u32(addr_names + 4 * i)) for i in range(nnames)]
        ordinals = [u16(self.buf, self.rva_to_off(addr_ordinals + 2 * i)) for i in range(nnames)]
        by_rva = {}
        entries = {}
        for i, (nm, oi) in enumerate(zip(names, ordinals)):
            if oi >= nfuncs:
                raise PEError("name ordinal index %d out of range" % oi)
            rva = rvas[oi]
            unk = self.read_cstr(rva)
            entry = {
                "ordinal": base + oi,
                "name": nm,
                "plain_name": nm,
                "rva": rva,
                "va": self.image_base + rva,
                "arg_bytes": None,
                "arg_dwords": None,
                "is_stdcall": False,
                "forwarder": None,
                "aliases": [],
            }
            m = DECORATION_RE.match(nm or "")
            if m:
                entry["plain_name"] = m.group("stem")
                entry["arg_bytes"] = int(m.group("bytes"))
                entry["arg_dwords"] = entry["arg_bytes"] // 4
                entry["is_stdcall"] = True
            # A forwarder is an export RVA that points inside the export directory.
            if self.export_dir_rva <= rva < self.export_dir_rva + self.data_directories[0]["size"]:
                entry["forwarder"] = unk
            entries[(rva, nm)] = entry
            by_rva.setdefault(rva, []).append(entry)
        # Aliases: different names, same RVA (vulkana exports several compatibility pairs).
        for group in by_rva.values():
            for e in group:
                e["aliases"] = sorted(x["name"] for x in group if x["name"] != e["name"])
        return sorted(entries.values(), key=lambda e: e["ordinal"])

    def imports(self):
        """Minimal import descriptor walk (DLL names + symbols), for provenance notes."""
        imp = next((d for d in self.data_directories if d["name"] == "import"), None)
        if not imp or not imp["rva"]:
            return []
        out = []
        off = self.rva_to_off(imp["rva"])
        while True:
            ilt, timestamp, forwarder, name_rva, iat = struct.unpack_from("<IIIII", self.buf, off)
            if not (ilt or name_rva or iat):
                break
            dll = self.read_cstr(name_rva)
            thunk_rva = ilt or iat
            syms = []
            t = 0
            while True:
                value = self.read_u32(thunk_rva + 4 * t)
                if value == 0:
                    break
                if value & 0x80000000:
                    syms.append({"ordinal": value & 0xFFFF, "name": None})
                else:
                    syms.append({"ordinal": None, "name": self.read_cstr(value + 2)})
                t += 1
            out.append({"dll": dll, "symbols": syms})
            off += 20
        return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("dll", help="PE DLL to parse")
    ap.add_argument("-o", "--output", help="write JSON here (default: stdout)")
    ap.add_argument("--no-imports", action="store_true", help="omit the import table")
    ap.add_argument("--pretty", action="store_true", default=True)
    args = ap.parse_args(argv)

    pe = PE(args.dll)
    exports = pe.exports()
    doc = {
        "schema": "thrash-pe-exports/1",
        "file": pe.path,
        "sha256": hashlib.sha256(pe.buf).hexdigest(),
        "file_size": len(pe.buf),
        "machine": IMAGE_FILE_MACHINE.get(pe.machine, "0x%04X" % pe.machine),
        "pe_kind": pe.pe_kind,
        "timestamp": pe.timestamp,
        "timestamp_iso": datetime.datetime.fromtimestamp(pe.timestamp, datetime.timezone.utc).isoformat(),
        "image_base": pe.image_base,
        "entry_point_rva": pe.entry_point_rva,
        "size_of_image": pe.size_of_image,
        "subsystem": pe.subsystem,
        "dll_characteristics": pe.dll_characteristics,
        "dll_name": getattr(pe, "export_name", None),
        "ordinal_base": getattr(pe, "ordinal_base", None),
        "number_of_functions": getattr(pe, "number_of_functions", None),
        "number_of_names": getattr(pe, "number_of_names", None),
        "exports": exports,
        "sections": pe.sections,
        "data_directories": pe.data_directories,
    }
    if not args.no_imports:
        doc["imports"] = pe.imports()

    text = json.dumps(doc, indent=2 if args.pretty else None)
    if args.output:
        with open(args.output, "w", encoding="utf-8") as fh:
            fh.write(text + "\n")
        print("%s: %d exports -> %s" % (pe.path, len(exports), args.output), file=sys.stderr)
    else:
        print(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
