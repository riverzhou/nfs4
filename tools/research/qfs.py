#!/usr/bin/env python3
"""EA QFS (NFS3/NFS4 'QFS' stream) decompressor + compressor, pure Python.

Reference implementation mined from LibOpenNFS:
  Shared/FSH/QfsCompression.cpp  (QfsCompression::Decompress / ::Compress)

Stream layout (all values as observed in NFS4 .QFS/.FSH/.CAN payloads):

    byte 0       0x10  (0x11 when the extended 8-byte header is in use)
    byte 1       0xFB  (magic)
    byte 2..4    u24 BE  uncompressed size
    [byte 5..7   present only when (byte0 & 1) != 0 -> 3 extra reserved bytes]
    byte 5 (or 8) onward: command stream

Command stream grammar (LZ77-ish, 17-bit window, max match 1028):

    cmd >= 0xFC : emit (cmd & 3) literals, then stop (end of stream)
    cmd >= 0xE0 : emit (cmd & 0x1F) * 4 + 4 literals (4..128) -- 'literal run'
    cmd <  0x80 : 2-byte back-ref  (offset <= 1024, len 3..10)
                  lit = cmd & 3
                  len = ((cmd & 0x1C) >> 2) + 3
                  off = (cmd >> 5) * 256 + b1 + 1
    cmd <  0xC0 : 3-byte back-ref  (offset <= 16384, len 4..67)
                  lit = b1 >> 6
                  len = (cmd & 0x3F) + 4
                  off = (b1 & 0x3F) * 256 + b2 + 1
    cmd >= 0xC0 : 4-byte back-ref  (offset <= 131072, len 5..1028)
                  lit = cmd & 3
                  len = ((cmd >> 2) & 3) * 256 + b3 + 5
                  off = ((cmd & 0x10) << 12) + b1 * 256 + b2 + 1

'lit' literals are copied *after* the command bytes and *before* the copy.
Copies may overlap (classic LZ77 run extension).

Verified: decompressing E:\\NFS4\\DATA\\TRACKS\\UK\\TR0.QFS yields the FSH
container whose declared size is exactly len(out).
"""
from __future__ import annotations

import sys


def is_compressed(data: bytes) -> bool:
    return len(data) >= 5 and (data[0] & 0xFE) == 0x10 and data[1] == 0xFB


def uncompressed_size(data: bytes) -> int:
    return (data[2] << 16) | (data[3] << 8) | data[4]


def decompress(data: bytes) -> bytes:
    if not is_compressed(data):
        raise ValueError("not a QFS stream (expected 10 FB magic)")
    out_size = uncompressed_size(data)
    in_pos = 8 if (data[0] & 0x01) else 5
    out = bytearray(out_size)
    out_pos = 0

    def rd() -> int:
        nonlocal in_pos
        if in_pos >= len(data):
            raise ValueError("truncated QFS stream")
        b = data[in_pos]
        in_pos += 1
        return b

    def literals(n: int) -> None:
        nonlocal in_pos, out_pos
        if in_pos + n > len(data) or out_pos + n > out_size:
            raise ValueError("QFS literal overrun")
        out[out_pos:out_pos + n] = data[in_pos:in_pos + n]
        in_pos += n
        out_pos += n

    while True:
        cmd = rd()
        if cmd >= 0xFC:
            literals(cmd & 3)
            if out_pos != out_size:
                raise ValueError(f"QFS ended at {out_pos} of {out_size}")
            return bytes(out)
        if cmd >= 0xE0:
            literals((cmd & 0x1F) * 4 + 4)
            continue
        b1 = rd()
        if cmd < 0x80:
            lit = cmd & 3
            copy_len = ((cmd & 0x1C) >> 2) + 3
            offset = (cmd >> 5) * 256 + b1 + 1
        else:
            b2 = rd()
            if cmd < 0xC0:
                lit = b1 >> 6
                copy_len = (cmd & 0x3F) + 4
                offset = (b1 & 0x3F) * 256 + b2 + 1
            else:
                b3 = rd()
                lit = cmd & 3
                copy_len = ((cmd >> 2) & 3) * 256 + b3 + 5
                offset = ((cmd & 0x10) << 12) + b1 * 256 + b2 + 1
        literals(lit)
        if offset > out_pos or copy_len > out_size - out_pos:
            raise ValueError("QFS backref overrun")
        src = out_pos - offset
        for i in range(copy_len):
            out[out_pos + i] = out[src + i]
        out_pos += copy_len


def compress(data: bytes, max_iterations: int = 32) -> bytes:
    """Greedy compressor, compatible with the game's decompressor."""
    WINDOW = 1 << 17
    MASK = WINDOW - 1
    out = bytearray(len(data) + 1024)
    rev_similar = [-1] * WINDOW
    rev_last = [[-1] * 256 for _ in range(256)]
    out[0] = 0x10
    out[1] = 0xFB
    out[2] = (len(data) >> 16) & 0xFF
    out[3] = (len(data) >> 8) & 0xFF
    out[4] = len(data) & 0xFF
    o = 5
    last_written = 0
    in_size = len(data)

    def flush_literals(upto: int) -> None:
        nonlocal last_written, o
        while upto - last_written >= 4:
            blocks = (upto - last_written) // 4 - 1
            if blocks > 0x1B:
                blocks = 0x1B
            out[o] = 0xE0 + blocks
            o += 1
            n = blocks * 4 + 4
            out[o:o + n] = data[last_written:last_written + n]
            o += n
            last_written += n

    for pos in range(in_size):
        nxt = data[pos + 1] if pos + 1 < in_size else 0
        entry = rev_last[data[pos]][nxt]
        prev = rev_similar[pos & MASK]
        rev_similar[pos & MASK] = entry
        rev_last[data[pos]][nxt] = pos
        if pos < last_written:
            continue
        best_len, best_off = 0, 0
        search = prev
        it = 0
        while search >= 0 and pos - search < WINDOW and it < max_iterations:
            it += 1
            ln = 2
            while pos + ln < in_size and ln < 1028 and data[pos + ln] == data[search + ln]:
                ln += 1
            if ln > best_len:
                best_len, best_off = ln, pos - search
            search = rev_similar[search & MASK]
        if best_len > in_size - pos:
            best_len = in_size - pos
        if best_len <= 2:
            best_len = 0
        if best_len == 3 and best_off > 1024:
            best_len = 0
        if best_len == 4 and best_off > 16384:
            best_len = 0
        if not best_len:
            continue
        flush_literals(pos)
        pending = pos - last_written
        if best_len <= 10 and best_off <= 1024:
            out[o] = (((best_off - 1) >> 8) << 5) + ((best_len - 3) << 2) + pending
            out[o + 1] = (best_off - 1) & 0xFF
            o += 2
        elif best_len <= 67 and best_off <= 16384:
            out[o] = 0x80 + (best_len - 4)
            out[o + 1] = (pending << 6) + ((best_off - 1) >> 8)
            out[o + 2] = (best_off - 1) & 0xFF
            o += 3
        else:
            adj = best_off - 1
            out[o] = 0xC0 + ((adj >> 16) << 4) + (((best_len - 5) >> 8) << 2) + pending
            out[o + 1] = (adj >> 8) & 0xFF
            out[o + 2] = adj & 0xFF
            out[o + 3] = (best_len - 5) & 0xFF
            o += 4
        out[o:o + pending] = data[last_written:last_written + pending]
        o += pending
        last_written = pos + best_len

    flush_literals(in_size)
    trailing = in_size - last_written
    out[o] = 0xFC + trailing
    o += 1
    out[o:o + trailing] = data[last_written:last_written + trailing]
    o += trailing
    return bytes(out[:o])


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print("usage: qfs.py <in.qfs> <out.bin>")
        return 2
    data = open(argv[1], "rb").read()
    out = decompress(data)
    with open(argv[2], "wb") as fh:
        fh.write(out)
    print(f"{argv[1]}: {len(data)} -> {len(out)} bytes")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
