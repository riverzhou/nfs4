#!/usr/bin/env python3
"""Minimal SPIR-V disassembler for reading driver shaders.

Prints instruction listing with OpName/decorations resolved and GLSL.std.450
extended-instruction names. Good enough to recover fog/alpha/gamma formulas.

Usage: python tools/analysis/spv_dump.py shader.frag.spv [out.txt]
"""
import struct
import sys

try:
    from spirv_ops import OPS
except ImportError:
    OPS = {}

GLSL = {26: "Pow", 27: "Exp", 28: "Log", 29: "Exp2", 30: "Log2", 31: "Sqrt",
        40: "FClamp", 43: "FMin", 46: "FMax", 45: "FMax2", 44: "FMin2",
        42: "FMix", 5: "FAbs", 6: "SAbs", 8: "Floor", 9: "Ceil", 10: "Fract"}


def parse(path):
    data = open(path, "rb").read()
    magic, version, bound = struct.unpack_from("<III", data, 0)
    assert magic == 0x07230203, hex(magic)
    pos = 20
    words = struct.unpack_from("<%dI" % ((len(data) - 20) // 4), data, 20)
    names = {}
    insts = []
    i = 0
    while i < len(words):
        w = words[i]
        op = w & 0xFFFF
        wc = w >> 16
        args = words[i + 1: i + wc]
        insts.append((op, args))
        if op == 5 and len(args) >= 3:  # OpName target, string
            raw = b"".join(struct.pack("<I", a) for a in args[1:]).split(b"\x00")[0]
            names[args[0]] = raw.decode("latin1")
        i += wc
    return bound, names, insts


def fmt(op, a, names):
    out = []
    if op == 12:  # OpExtInst
        setid = a[2] if len(a) > 2 else 0
        num = a[3] if len(a) > 3 else 0
        out.append(GLSL.get(num, "GLSL#%d" % num))
        for v in a[4:]:
            out.append(names.get(v, "%%%d" % v))
        return "OpExtInst " + " ".join(out)
    for idx, v in enumerate(a):
        if v in names and (idx > 0 or v):
            out.append(names[v])
        else:
            out.append("%d" % v)
    return OPS.get(op, "Op%d" % op) + " " + " ".join(out)


def main():
    path = sys.argv[1]
    out = sys.argv[2] if len(sys.argv) > 2 else None
    bound, names, insts = parse(path)
    lines = ["; SPIR-V disassembly of %s (bound=%d)" % (path, bound)]
    for op, a in insts:
        if op in (19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 32, 33):
            pass
        lines.append(fmt(op, a, names))
    text = "\n".join(lines) + "\n"
    if out:
        open(out, "w", encoding="utf-8").write(text)
        print("wrote", out, len(lines), "instructions")
    else:
        print(text)


if __name__ == "__main__":
    main()
