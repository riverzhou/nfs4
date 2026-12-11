#!/usr/bin/env python3
"""NFS4 (High Stakes) FSH texture archive reader/writer (PNG via Pillow).

Container format (all little-endian; verified against every FSH/QFS in
E:\\NFS4\\DATA -- 5 loose .FSH, 317 decompressed .QFS, plus the .fsh/.pat
files embedded in VIVs):

    struct FshHeader {              // 16 bytes
        char  magic[4];             // "SHPI" (PC) or "SHPP" (PS1)
        int32 fileSize;             // == len(file), except when QFS-wrapped
        int32 numEntries;
        char  dirId[4];             // "GIMX" in every NFS4 file observed
    };
    struct FshDirEntry {            // 8 bytes, numEntries of them
        char  name[4];              // NOT null terminated, e.g. "002d", "!pal"
        int32 offset;               // absolute offset of the entry header
    };
    struct FshEntryHeader {         // 16 bytes at every `offset`
        int32 code;                 // low byte = format id | 0x80 compressed,
                                    // upper 3 bytes = offset to next attachment
        int16 width;
        int16 height;
        int16 misc[4];              // misc[0..1] signed anchor/hotspot offset,
                                    // misc[2..3] unknown (NOT a mip count)
    };
    // pixel payload starts immediately at offset+16

Pixel format ids (low 7 bits of `code`):
    0x78  RGB565      16bpp, no alpha
    0x7D  ARGB8888    32bpp (B,G,R,A byte order on disk)
    0x7F  RGB888      24bpp (B,G,R byte order on disk)
    0x7B  indexed8    8bpp; palette entry ("!pal" or inline) precedes/attaches
    0x40  indexed4    4bpp (PS1)
    0x41  indexed8 PSH
    0x6D  ARGB4444    16bpp
    0x7E  ARGB1555    16bpp
    0x79  ABGR1555    16bpp (PS1)
Palette format ids (a separate entry whose `width` holds the colour count):
    0x24  RGB888      0x22 DOS RGB888 (6-bit)   0x23 ABGR1555
    0x2D  ARGB1555    0x29 RGB565               0x2A ARGB8888
Attachment ids (chained through the upper 3 bytes of `code`):
    0x6F  text (int32 length at +4, chars at +8)   0x69/0x70 extended text
    0x00  generic binary

Everything is chained: entry -> (palette) -> (alpha/psh) -> (text) -> next.
The upper 3 bytes of `code` are the byte offset from the start of the entry
header to the next attachment, NOT a size.
"""
from __future__ import annotations

import os
import struct
import sys

try:
    from PIL import Image
    HAVE_PIL = True
except Exception:                                     # pragma: no cover
    HAVE_PIL = False

MAGIC_PC = b"SHPI"
MAGIC_PS1 = b"SHPP"

PIXEL_FORMATS = {
    0x78: ("RGB565", 16, False),
    0x7D: ("ARGB8888", 32, True),
    0x7F: ("RGB888", 24, False),
    0x7B: ("IDX8", 8, False),
    0x41: ("IDX8_PSH", 8, False),
    0x40: ("IDX4", 4, False),
    0x6D: ("ARGB4444", 16, True),
    0x7E: ("ARGB1555", 16, True),
    0x79: ("ABGR1555", 16, True),
}
PALETTE_FORMATS = {0x22, 0x23, 0x24, 0x29, 0x2A, 0x2D}
TEXT_ATTACH = 0x6F


def _rgb565(v):
    return (((v >> 11) & 0x1F) << 3, ((v >> 5) & 0x3F) << 2, (v & 0x1F) << 3, 255)


def _argb1555(v):
    return (((v >> 10) & 0x1F) << 3, ((v >> 5) & 0x1F) << 3, (v & 0x1F) << 3,
            255 if v & 0x8000 else 0)


def _abgr1555(v):
    return ((v & 0x1F) << 3, ((v >> 5) & 0x1F) << 3, ((v >> 10) & 0x1F) << 3,
            255 if v & 0x8000 else 0)


def _argb4444(v):
    return (((v >> 8) & 0xF) * 17, ((v >> 4) & 0xF) * 17, (v & 0xF) * 17,
            ((v >> 12) & 0xF) * 17)


class Entry:
    def __init__(self, name, offset, code, width, height, misc):
        self.name = name
        self.offset = offset
        self.code = code
        self.width = width
        self.height = height
        self.misc = misc

    @property
    def format_id(self):
        return self.code & 0x7F

    @property
    def next_offset(self):
        return (self.code >> 8) & 0xFFFFFF

    def __repr__(self):
        fid = self.format_id
        fmt = PIXEL_FORMATS.get(fid) or (PIXEL_FORMATS.get(fid, ("?",))[0] if fid in PIXEL_FORMATS else f"0x{fid:02x}")
        return (f"<{self.name} {fmt} {self.width}x{self.height} @{self.offset:#x}"
                f"{' compressed' if self.code & 0x80 else ''}>")


class FSH:
    def __init__(self, data: bytes, name: str = ""):
        self.name = name
        self.data = d = data
        if d[:4] not in (MAGIC_PC, MAGIC_PS1):
            raise ValueError(f"not an FSH archive: magic={d[:4]!r}")
        self.magic = d[:4]
        self.file_size, self.num_entries = struct.unpack_from("<ii", d, 4)
        self.dir_id = d[12:16]
        self.entries: list[Entry] = []
        for i in range(self.num_entries):
            nm = d[16 + 8 * i:20 + 8 * i]
            off = struct.unpack_from("<i", d, 20 + 8 * i)[0]
            if off + 16 > len(d):
                break
            code, = struct.unpack_from("<i", d, off)
            w, h = struct.unpack_from("<2h", d, off + 4)
            misc = struct.unpack_from("<4h", d, off + 8)
            self.entries.append(Entry(nm.decode("latin-1"), off, code, w, h, misc))

    def __iter__(self):
        return iter(self.entries)

    def palette(self, entry: Entry):
        """Walk the attachment chain looking for a palette entry."""
        off = entry.offset
        cur = entry
        guard = 0
        while cur.next_offset and guard < 16:
            guard += 1
            off += cur.next_offset
            if off + 16 > len(self.data):
                break
            code, = struct.unpack_from("<i", self.data, off)
            w, = struct.unpack_from("<h", self.data, off + 4)
            if (code & 0xFF) in PALETTE_FORMATS:
                return self._decode_palette(off, code & 0xFF, w & 0xFFFF)
            cur = Entry("", off, code, w, 0, (0, 0, 0, 0))
        # fall back to a "!pal" / palette entry elsewhere in the archive
        for e in self.entries:
            if e.name == "!pal" or e.format_id in PALETTE_FORMATS:
                return self._decode_palette(e.offset, e.code & 0xFF, e.width & 0xFFFF)
        return None

    def _decode_palette(self, off, code, count):
        p = self.data[off + 16:off + 16 + count * 4]
        out = []
        if code == 0x24:
            out = [(p[i * 3], p[i * 3 + 1], p[i * 3 + 2], 255) for i in range(count)]
        elif code == 0x22:
            out = [(p[i * 3] << 2, p[i * 3 + 1] << 2, p[i * 3 + 2] << 2, 255) for i in range(count)]
        elif code in (0x29, 0x2D, 0x23):
            fn = {0x29: _rgb565, 0x2D: _argb1555, 0x23: _abgr1555}[code]
            out = [fn(struct.unpack_from("<H", p, i * 2)[0]) for i in range(count)]
        elif code == 0x2A:
            out = [(p[i * 4 + 2], p[i * 4 + 1], p[i * 4], p[i * 4 + 3]) for i in range(count)]
        return out

    def text_attachment(self, entry: Entry):
        off = entry.offset
        cur = entry
        while cur.next_offset:
            off += cur.next_offset
            if off + 16 > len(self.data):
                return None
            code, = struct.unpack_from("<i", self.data, off)
            if (code & 0xFF) == TEXT_ATTACH:
                ln, = struct.unpack_from("<I", self.data, off + 8)
                raw = self.data[off + 16:off + 16 + ln]
                return raw.split(b"\0")[0].decode("latin-1", "replace")
            cur = Entry("", off, code, 0, 0, (0, 0, 0, 0))
        return None

    def decode(self, entry: Entry):
        """Return (rgba_bytes, w, h) or (None, 0, 0) for non-bitmap entries."""
        fid = entry.format_id
        if fid not in PIXEL_FORMATS:
            return None
        fmt, bpp, has_alpha = PIXEL_FORMATS[fid]
        w, h = entry.width, entry.height
        if w <= 0 or h <= 0:
            return None
        pal = None
        if fid in (0x7B, 0x41, 0x40):
            pal = self.palette(entry)
            if pal is None:
                return None
        src = self.data[entry.offset + 16:entry.offset + 16 + w * h * 4]
        out = bytearray(w * h * 4)

        if fid == 0x78:
            for i in range(w * h):
                v, = struct.unpack_from("<H", src, i * 2)
                out[i * 4:i * 4 + 4] = bytes(_rgb565(v))
        elif fid == 0x7D:
            for i in range(w * h):
                b, g, r, a = src[i * 4:i * 4 + 4]
                out[i * 4:i * 4 + 4] = bytes((r, g, b, a if a else 255))
        elif fid == 0x7F:
            for i in range(w * h):
                b, g, r = src[i * 3:i * 3 + 3]
                out[i * 4:i * 4 + 4] = bytes((r, g, b, 255))
        elif fid == 0x6D:
            for i in range(w * h):
                v, = struct.unpack_from("<H", src, i * 2)
                out[i * 4:i * 4 + 4] = bytes(_argb4444(v))
        elif fid == 0x7E:
            for i in range(w * h):
                v, = struct.unpack_from("<H", src, i * 2)
                out[i * 4:i * 4 + 4] = bytes(_argb1555(v))
        elif fid == 0x79:
            for i in range(w * h):
                v, = struct.unpack_from("<H", src, i * 2)
                out[i * 4:i * 4 + 4] = bytes(_abgr1555(v))
        elif fid in (0x7B, 0x41):
            for i in range(w * h):
                idx = src[i] if i < len(src) else 0
                out[i * 4:i * 4 + 4] = bytes(pal[idx % len(pal)])
        elif fid == 0x40:
            for i in range(w * h):
                byte = src[i // 2] if i // 2 < len(src) else 0
                idx = (byte >> 4) if (i & 1) == 0 else (byte & 0xF)
                out[i * 4:i * 4 + 4] = bytes(pal[idx % len(pal)])
        return bytes(out), w, h

    def save_png(self, entry: Entry, path: str) -> bool:
        if not HAVE_PIL:
            raise RuntimeError("Pillow not available")
        rgba, w, h = self.decode(entry)
        if rgba is None:
            return False
        Image.frombytes("RGBA", (w, h), rgba).save(path)
        return True

    def bitmap_entries(self):
        return [e for e in self.entries if e.format_id in PIXEL_FORMATS]


def load(path_or_bytes):
    if isinstance(path_or_bytes, (bytes, bytearray)):
        return FSH(bytes(path_or_bytes))
    with open(path_or_bytes, "rb") as fh:
        return FSH(fh.read(), str(path_or_bytes))


def main(argv):
    args = argv[1:]
    png_dir = None
    if "--png" in args:                      # AGENTS.md-style invocation
        i = args.index("--png")
        png_dir = args[i + 1] if i + 1 < len(args) else "out"
        del args[i:i + 2]
    if not args:
        print("usage: fsh.py [--png <outdir>] <file.fsh|file.qfs> [outdir]")
        return 2
    src = args[0]
    data = open(src, "rb").read()
    try:
        f = FSH(data, src)
    except ValueError:
        import qfs
        f = FSH(qfs.decompress(data), src)
    outdir = args[1] if len(args) > 1 else png_dir
    if outdir:
        os.makedirs(outdir, exist_ok=True)
    for i, e in enumerate(f):
        line = f"  [{i:3d}] {e.name:4s} fmt=0x{e.format_id:02x} {e.width:4d}x{e.height:<4d} misc={e.misc}"
        if outdir and e.format_id in PIXEL_FORMATS:
            p = os.path.join(outdir, f"{i:03d}_{e.name}.png")
            if f.save_png(e, p):
                line += f" -> {p}"
        print(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
