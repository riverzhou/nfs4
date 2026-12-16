#!/usr/bin/env python3
"""Extract every GPU resource snapshot and push-constant record from ready1.rdc.

The RenderDoc capture stores the frame-capture stream as one LZ4-compressed
section.  Inside it, each ``Internal::Initial Contents`` chunk is a 64-byte
header followed by a payload padded to 256 bytes.  The payload is the *linear*
resource data: the 4 MB vertex ring and every texture's mip chain.

This script does not replay the capture through RenderDoc.  It only parses the
container and the serialised initial-contents records, so the reconstruction
stays a data transform from ``ready1.rdc`` + ``ready1.bin`` + ``ready1.xml``.
"""

from __future__ import annotations

import argparse
import json
import re
import struct
from pathlib import Path

import numpy as np
from PIL import Image

CHUNK_MAGIC = b"\x03\x00\x0e\x00\x5c\x53\x00\x00"  # version 14, thread id 21340
HEADER_SIZE = 0x40

TYPE_NAMES = {5: "eResDeviceMemory", 8: "eResImage", 19: "eResDescriptorSet"}


# ---------------------------------------------------------------------------
# rdc container
# ---------------------------------------------------------------------------

def decompress_lz4(comp: bytes, target: int) -> bytes:
    """RenderDoc's custom LZ4 stream: i32 compressed size + block, 1 MB history."""
    out = bytearray()
    history = bytearray()
    o = 0
    while o + 4 <= len(comp) and len(out) < target:
        size = struct.unpack_from("<i", comp, o)[0]
        o += 4
        if size <= 0 or size > 0x2000000:
            raise ValueError(f"bad LZ4 block size {size} at {o - 4}")
        block = bytearray()
        i = 0
        src = comp[o:o + size]
        n = len(src)
        while i < n:
            token = src[i]
            i += 1
            lit = token >> 4
            if lit == 15:
                while True:
                    b = src[i]
                    i += 1
                    lit += b
                    if b != 255:
                        break
            block += src[i:i + lit]
            i += lit
            if i >= n:
                break
            off = src[i] | (src[i + 1] << 8)
            i += 2
            mlen = (token & 15) + 4
            if (token & 15) == 15:
                while True:
                    b = src[i]
                    i += 1
                    mlen += b
                    if b != 255:
                        break
            cur = len(block)
            if off <= cur:
                start = cur - off
                if off >= mlen:
                    block += block[start:start + mlen]
                else:
                    for k in range(mlen):
                        block.append(block[start + k])
            else:
                need = off - cur
                start = len(history) - need
                if start < 0:
                    raise ValueError("LZ4 match before history")
                for k in range(mlen):
                    p = start + k
                    block.append(history[p] if p < len(history) else block[p - len(history)])
        out += block
        history = (history + block)[-65536:]
        o += size
    return bytes(out)


def load_framecapture(path: Path) -> bytes:
    data = path.read_bytes()
    if data[:4] != b"RDOC":
        raise SystemExit("not an RDOC file")
    header_len = struct.unpack_from("<I", data, 12)[0]
    p = header_len
    # BinarySectionHeader: isASCII(1)+zero(3)+type(4)+compLen(8)+uncLen(8)+ver(8)+flags(4)+nameLen(4)
    ctype = struct.unpack_from("<I", data, p + 4)[0]
    comp_len = struct.unpack_from("<Q", data, p + 8)[0]
    uncomp_len = struct.unpack_from("<Q", data, p + 16)[0]
    name_len = struct.unpack_from("<I", data, p + 36)[0]
    name = data[p + 40:p + 40 + name_len - 1].decode("latin1")
    data_off = p + 40 + name_len
    if ctype != 1:
        raise SystemExit(f"first section is not FrameCapture: {ctype} {name}")
    comp = data[data_off:data_off + comp_len]
    out = decompress_lz4(comp, uncomp_len)
    if len(out) != uncomp_len:
        raise SystemExit(f"decompressed {len(out)} != {uncomp_len}")
    return out


# ---------------------------------------------------------------------------
# XML metadata: initial contents + images + descriptor sets
# ---------------------------------------------------------------------------

def parse_xml(xml_path: Path) -> dict:
    text = xml_path.read_text(encoding="utf-8", errors="replace")
    chunks = re.split(r"(?=<chunk )", text)[1:]

    contents = {}
    for ch in chunks:
        if "Internal::Initial Contents" not in ch:
            continue
        ty = re.search(r'name="type"[^>]*string="([^"]+)"', ch).group(1)
        rid = int(re.search(r'<ResourceId name="id"[^>]*>(\d+)<', ch).group(1))
        size_m = re.search(r'name="ContentsSize"[^>]*>(\d+)<', ch)
        if not size_m:
            continue
        size = int(size_m.group(1))
        blob_m = re.search(r'<buffer name="(Contents|InlineData)"[^>]*>(\d+)<', ch)
        blob = int(blob_m.group(2)) if blob_m else None
        contents[(ty, rid)] = {"size": size, "blob": blob}

    images = {}
    views = {}
    for ch in chunks:
        if 'name="vkCreateImage"' in ch:
            iid = int(re.search(r'<ResourceId name="Image"[^>]*>(\d+)<', ch).group(1))
            images[iid] = {
                "id": iid,
                "width": int(re.search(r'name="width"[^>]*>(\d+)<', ch).group(1)),
                "height": int(re.search(r'name="height"[^>]*>(\d+)<', ch).group(1)),
                "mips": int(re.search(r'name="mipLevels"[^>]*>(\d+)<', ch).group(1)),
                "format": int(re.search(r'name="format"[^>]*>(\d+)<', ch).group(1)),
                "format_name": re.search(r'name="format"[^>]*string="([^"]*)"', ch).group(1),
                "samples": int(re.search(r'name="samples"[^>]*>(\d+)<', ch).group(1)),
            }
        elif 'name="vkCreateImageView"' in ch:
            vid = int(re.search(r'<ResourceId name="View"[^>]*>(\d+)<', ch).group(1))
            iid = int(re.search(r'<ResourceId name="image"[^>]*>(\d+)<', ch).group(1))
            views[vid] = {"id": vid, "image": iid}

    sets = {}
    for ch in chunks:
        if "eResDescriptorSet" not in ch:
            continue
        sid = int(re.search(r'<ResourceId name="id"[^>]*>(\d+)<', ch).group(1))
        binds = []
        for b in re.findall(r'<struct typename="DescriptorSetSlot">(.*?)</struct>', ch, re.S):
            sm = re.search(r'<ResourceId name="sampler"[^>]*>(\d+)<', b)
            rm = re.search(r'<ResourceId name="resource"[^>]*>(\d+)<', b)
            lm = re.search(r'name="imageLayout"[^>]*>(\d+)<', b)
            binds.append({
                "sampler": int(sm.group(1)) if sm else None,
                "resource": int(rm.group(1)) if rm else None,
                "layout": int(lm.group(1)) if lm else None,
            })
        sets[sid] = binds

    push_refs = []
    for ch in chunks:
        if 'name="vkCmdPushConstants"' not in ch:
            continue
        m = re.search(r'<buffer name="values"[^>]*>(\d+)<', ch)
        push_refs.append({
            "chunk": int(re.search(r'chunkIndex="(\d+)"', ch).group(1)),
            "ref": int(m.group(1)) if m else None,
            "size": int(re.search(r'name="length"[^>]*>(\d+)<', ch).group(1)),
        })

    return {
        "contents": contents,
        "images": images,
        "views": views,
        "sets": sets,
        "push_refs": push_refs,
    }


# ---------------------------------------------------------------------------
# serialised initial contents
# ---------------------------------------------------------------------------

def parse_initial_contents(stream: bytes, contents: dict) -> dict:
    hits = [m.start() for m in re.finditer(re.escape(CHUNK_MAGIC), stream)]
    found = {}
    for p in hits:
        if p + HEADER_SIZE > len(stream):
            continue
        payload_len = struct.unpack_from("<I", stream, p + 0x1C)[0]
        ty = struct.unpack_from("<I", stream, p + 0x20)[0]
        rid = struct.unpack_from("<Q", stream, p + 0x24)[0]
        tname = TYPE_NAMES.get(ty)
        if tname is None:
            continue
        key = (tname, rid)
        if key not in contents:
            # Not an initial-contents chunk - the magic appears in other records too.
            continue
        payload = p + HEADER_SIZE
        found[key] = {
            "chunk_offset": p,
            "payload_offset": payload,
            "payload_len": payload_len,
            "type": tname,
            "id": rid,
        }
    return found


def decode_push_constants(stream: bytes) -> list[dict]:
    """Every 60-byte record beginning with screenSize (3840, 2160), in stream order."""
    pattern = struct.pack("<2f", 3840.0, 2160.0)
    fmt = "<2fIIfIfIfffIfff"
    out = []
    for m in re.finditer(re.escape(pattern), stream):
        off = m.start()
        if off + 60 > len(stream):
            continue
        b = stream[off:off + 60]
        (sw, sh, flags, alpha_func, alpha_ref, depth_bias_raw, compat_offset,
         fog_mode, fog_density, fog_near, fog_far, fog_color,
         fog_depth_near, fog_depth_far, gamma) = struct.unpack(fmt, b)
        valid = (alpha_func == 8 and gamma > 0.5)
        out.append({
            "offset": off,
            "valid": valid,
            "raw": b.hex(),
            "screen": [sw, sh],
            "flags": flags,
            "alpha_func": alpha_func,
            "alpha_ref": alpha_ref,
            "depth_bias_raw": depth_bias_raw,
            "compat_depth_offset": compat_offset,
            "fog_mode": fog_mode,
            "fog_density": fog_density,
            "fog_near": fog_near,
            "fog_far": fog_far,
            "fog_color": fog_color,
            "fog_depth_near": fog_depth_near,
            "fog_depth_far": fog_depth_far,
            "gamma": gamma,
        })
    return out


# ---------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------

def extract(rdc: Path, xml: Path, out: Path) -> dict:
    meta = parse_xml(xml)
    stream = load_framecapture(rdc)
    (out / "stream").mkdir(parents=True, exist_ok=True)
    # Keep the decompressed stream only if it is not already there; it is 44 MB.
    stream_path = out / "stream" / "framecapture.bin"
    if not stream_path.exists() or stream_path.stat().st_size != len(stream):
        stream_path.write_bytes(stream)

    found = parse_initial_contents(stream, meta["contents"])
    (out / "images").mkdir(exist_ok=True)

    extracted = []
    for (tname, rid), info in sorted(found.items(), key=lambda kv: kv[1]["chunk_offset"]):
        size = meta["contents"][(tname, rid)]["size"]
        payload = info["payload_offset"]
        blob = stream[payload:payload + size]
        if tname == "eResImage":
            img = meta["images"].get(rid)
            if not img or len(blob) < img["width"] * img["height"] * 4:
                continue
            (out / "images" / f"{rid:04d}.bin").write_bytes(blob)
            w, h = img["width"], img["height"]
            rgba = np.frombuffer(blob[:w * h * 4], np.uint8).reshape(h, w, 4)
            Image.fromarray(rgba, "RGBA").save(out / "images" / f"{rid:04d}.png")
            extracted.append({
                "id": rid, "width": w, "height": h, "mips": img["mips"],
                "bytes": len(blob), "offset": info["chunk_offset"],
            })
        elif tname == "eResDeviceMemory":
            (out / "buffer.bin").write_bytes(blob)
            extracted.append({"id": rid, "type": tname, "bytes": len(blob),
                              "offset": info["chunk_offset"]})

    push = decode_push_constants(stream)
    (out / "push_constants.json").write_text(json.dumps(push, indent=1))
    (out / "descriptor_sets.json").write_text(json.dumps(
        {str(k): v for k, v in meta["sets"].items()}, indent=1))

    report = {
        "rdc": str(rdc),
        "xml": str(xml),
        "stream_bytes": len(stream),
        "initial_contents_chunks": len(found),
        "images": len([e for e in extracted if "width" in e]),
        "buffers": len([e for e in extracted if "width" not in e]),
        "push_constant_records": len(push),
        "descriptor_sets": len(meta["sets"]),
        "extracted": extracted,
    }
    (out / "capture_report.json").write_text(json.dumps(report, indent=1))
    return report


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--rdc", type=Path, default=Path("build/rdc/ready1.rdc"))
    ap.add_argument("--xml", type=Path, default=Path("build/rdc/ready1.xml"))
    ap.add_argument("--out", type=Path, default=Path("build/frame/ready1"))
    args = ap.parse_args(argv[1:])
    report = extract(args.rdc, args.xml, args.out)
    print(json.dumps({k: report[k] for k in (
        "stream_bytes", "initial_contents_chunks", "images", "buffers",
        "push_constant_records", "descriptor_sets")}, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(__import__("sys").argv))
