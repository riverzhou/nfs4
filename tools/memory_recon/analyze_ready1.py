#!/usr/bin/env python3
"""Audit what a process memory dump does (and does not) contain for replay.

This is a forensic companion to ``memory_replay``.  It deliberately takes a
reference capture in addition to the dump: the capture is an *oracle* used to
label bytes found in memory, never an input to the replayer.  Run it after
taking a new dump to see whether the dump has enough information for
memory-only reconstruction.

Usage::

    python tools/memory_recon/analyze_ready1.py

Outputs ``build/recon/ready1_memory_audit.json`` and prints a readable summary.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "research"))
import fsh  # noqa: E402

# Known constants for the retail 4.50 nfs4.exe (image base 0x00400000).
GAME_IAT_ABOUT = 0x009E801C  # dword holding _THRASH_about@0
DRIVER_RVA_ABOUT = 0x00001DDB0  # from vulkana.dll IDA image base 0x10000000
GAME_LOADER_RVA = 0x0055A580
KNOWN_RINGS = (0x09A45000, 0x0B735000)  # 4,000,000-byte double vertex ring
RING_BYTES = 4_000_000
VERTEX_BYTES = 40
DRAW_TOKEN = b"\x9c\x00\x02\x20"
PUSH_SCREEN = struct.pack("<ff", 3840.0, 2160.0)


def align4(n: int) -> int:
    return (n + 3) & ~3


class Space:
    def __init__(self, blob_path: Path, ranges_path: Path):
        self.blob = blob_path.read_bytes()
        self.ranges = json.loads(ranges_path.read_text())

    def va_of(self, offset: int) -> int | None:
        for r in self.ranges:
            if r["offset"] <= offset < r["offset"] + (r["end"] - r["start"]):
                return r["start"] + offset - r["offset"]
        return None

    def read(self, va: int, n: int) -> bytes | None:
        for r in self.ranges:
            if r["start"] <= va and va + n <= r["end"]:
                o = r["offset"] + va - r["start"]
                return self.blob[o : o + n]
        return None

    def contains(self, va: int) -> bool:
        return any(r["start"] <= va < r["end"] for r in self.ranges)

    def occurrences(self, needle: bytes, limit: int | None = None) -> list[int]:
        out: list[int] = []
        p = 0
        while True:
            p = self.blob.find(needle, p)
            if p < 0:
                break
            va = self.va_of(p)
            if va is not None:
                out.append(va)
            p += 1
            if limit is not None and len(out) >= limit:
                break
        return out


def scan_draw_tokens(space: Space) -> tuple[dict[tuple[int, int], list[int]], list[tuple[int, int, int]]]:
    """Return all in-memory encoded draw records and their linear order.

    The retail Vulkan runtime keeps command data in ordinary process memory.
    A draw record in this particular encoder is ``9c 00 02 20 <first> <count>``
    (little endian u32 pair).  We keep the bytes and both VAs so ingestors can
    verify the format instead of trusting an opaque extraction.
    """
    by_pair: dict[tuple[int, int], list[int]] = {}
    ordered: list[tuple[int, int, int]] = []
    p = 0
    while True:
        p = space.blob.find(DRAW_TOKEN, p)
        if p < 0:
            break
        if p + 12 <= len(space.blob):
            first, count = struct.unpack_from("<II", space.blob, p + 4)
            va = space.va_of(p)
            if va is not None:
                by_pair.setdefault((first, count), []).append(va)
                ordered.append((va, first, count))
        p += 1
    return by_pair, ordered


def longest_manifest_prefix(space: Space, ordered: list[tuple[int, int, int]],
                            manifest_draws: list[tuple[int, int]]) -> dict:
    """Find the command stream that best matches the reference frame prefix.

    A plain occurrence count can overstate coverage because the dump holds
    command streams from several adjacent frames.  This looks at linear order
    in a 0x40000-byte window starting at a draw-0 token and reports the longest
    prefix that agrees with the captured frame.
    """
    best = {"start_va": None, "tokens": 0, "prefix": 0, "sum_vertices": 0}
    # A frame stream can occur several times (adjacent double-buffer frames).
    # Evaluate all treat-0 tokens and keep the one with the longest matching
    # prefix, not merely the first one in the file.
    candidates = [va for va, first, count in ordered if (first, count) == manifest_draws[0]]
    for first_va in candidates:
        # Work in file offsets; this window is contained in one readable range.
        for r in space.ranges:
            if r["start"] <= first_va < r["end"]:
                start_off = r["offset"] + first_va - r["start"]
                start_va = first_va
                break
        else:
            continue
        end_off = min(len(space.blob), start_off + 0x40000)
        window = space.blob[start_off:end_off]
        pairs: list[tuple[int, int]] = []
        p = 0
        while True:
            p = window.find(DRAW_TOKEN, p)
            if p < 0 or p + 12 > len(window):
                break
            pairs.append(struct.unpack_from("<II", window, p + 4))
            p += 1
        prefix = 0
        for a, b in zip(pairs, manifest_draws):
            if a != b:
                break
            prefix += 1
        main_count = min(len(pairs), 573)
        result = {
            "start_va": hex(start_va),
            "window_bytes": len(window),
            "tokens": len(pairs),
            "prefix": prefix,
            "sum_vertices_first_573": sum(c for _, c in pairs[:main_count]),
            "tail_overlay_tokens": sum(
                1 for f, c in pairs[573:] if f == 99994 and c == 6
            ),
            "last_tail": [[f, c] for f, c in pairs[-6:]],
        }
        if result["prefix"] > best["prefix"]:
            best = result
    return best


def verify_rings(space: Space, manifest: dict) -> dict:
    out = {}
    vertex_count = int(manifest.get("vertex_count", 0))
    for base in KNOWN_RINGS:
        buf = space.read(base, RING_BYTES)
        if buf is None or len(buf) != RING_BYTES:
            out[hex(base)] = {"present": False}
            continue
        overlay = [
            struct.unpack_from("<8f", buf, (vertex_count - 6 + i) * VERTEX_BYTES)
            for i in range(6)
        ]
        # The fixed overlay quad is NDC (-1,-1)-(1,1), rhw=1, white.
        overlay_ok = all(
            abs(v[0]) == 1.0 and abs(v[1]) == 1.0 and abs(v[2]) < 1e-6
            and abs(v[3] - 1.0) < 1e-6
            for v in overlay
        )
        out[hex(base)] = {
            "present": True,
            "bytes": len(buf),
            "sha256": hashlib.sha256(buf).hexdigest(),
            "tail_overlay_quad": overlay_ok,
            "first_24_vertex_count": sum(
                1
                for i in range(0, 24)
                if any(buf[i * VERTEX_BYTES:(i + 1) * VERTEX_BYTES])
            ),
        }
    if all(v.get("present") for v in out.values()):
        a = space.read(KNOWN_RINGS[0], 16_920 * VERTEX_BYTES)
        b = space.read(KNOWN_RINGS[1], 16_920 * VERTEX_BYTES)
        if a and b:
            out["first_frame_bytes_different"] = sum(x != y for x, y in zip(a, b))
            out["first_frame_vertices_different"] = sum(
                a[i:i + VERTEX_BYTES] != b[i:i + VERTEX_BYTES]
                for i in range(0, len(a), VERTEX_BYTES)
            )
    return out


def scan_valid_fsh(space: Space) -> list[dict]:
    """Return SHPI candidates that survive the full directory/file-size check."""
    out = []
    for va in space.occurrences(b"SHPI"):
        hdr = space.read(va, 16)
        if not hdr:
            continue
        size, n_entries = struct.unpack_from("<ii", hdr, 4)
        if not (16 <= size <= 32_000_000 and 0 < n_entries <= 4096):
            continue
        if 16 + n_entries * 8 > size:
            continue
        raw = space.read(va, size)
        if raw is None or len(raw) != size:
            continue
        try:
            archive = fsh.FSH(raw, hex(va))
        except Exception:
            continue
        if len(archive.entries) != n_entries:
            continue
        if not all(16 <= e.offset <= size - 16 for e in archive.entries):
            continue
        names = [e.name for e in archive.entries]
        out.append(
            {
                "va": hex(va),
                "size": size,
                "entries": n_entries,
                "names": names[:48],
            }
        )
    return out


def fsh_source_matches(space: Space, manifest: dict, fsh_list: list[dict]) -> list[dict]:
    """Exact matches between decode-able in-memory FSH entries and capture mips.

    Both the plain RGBA form and the driver's A4R4G4B4 nibble expansion
    (``(c & 0xf0) | (c >> 4)``) are tried, because the game's talloc/tupdate
    path can request an RGBA4444 copy of a 32-bit FSH entry.
    """
    matches = []
    for item in fsh_list:
        va = int(item["va"], 16)
        raw = space.read(va, item["size"])
        try:
            archive = fsh.FSH(raw, va)
        except Exception:
            continue
        for ei, e in enumerate(archive.entries):
            if not e.width or not e.height or e.format_id not in fsh.PIXEL_FORMATS:
                continue
            # ARGB8888 (0x7d) is stored B,G,R,A and includes real alpha=0;
            # fsh.decode's convenience alpha is not the runtime conversion.
            if e.format_id == 0x7D:
                pix = raw[e.offset + 16:e.offset + 16 + e.width * e.height * 4]
                if len(pix) != e.width * e.height * 4:
                    continue
                rgba = bytearray(e.width * e.height * 4)
                for i in range(e.width * e.height):
                    b, g, r, a = pix[i * 4:i * 4 + 4]
                    rgba[i * 4:i * 4 + 4] = bytes((r, g, b, a))
                rgba = bytes(rgba)
            else:
                res = archive.decode(e)
                if not res:
                    continue
                rgba = res[0]
            nib = bytes(((c & 0xF0) | (c >> 4)) for c in rgba)
            for im in manifest.get("images", []):
                if (im["width"], im["height"]) != (e.width, e.height):
                    continue
                cap_path = Path(im["file"])
                if not cap_path.is_absolute():
                    cap_path = ROOT / cap_path
                target = cap_path.read_bytes()[: e.width * e.height * 4]
                for transform, candidate in (("rgba", rgba), ("rgba4444", nib)):
                    if candidate == target:
                        matches.append(
                            {
                                "image": im["id"],
                                "fsh_va": hex(va),
                                "entry": ei,
                                "name": e.name,
                                "width": e.width,
                                "height": e.height,
                                "transform": transform,
                            }
                        )
                        break
    # De-duplicate by image (several archives can be copies).
    seen = set()
    out = []
    for m in matches:
        if m["image"] not in seen:
            out.append(m)
            seen.add(m["image"])
    return out


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--dump", type=Path, default=ROOT / "build/rdc/ready1.bin")
    ap.add_argument(
        "--ranges", type=Path, default=ROOT / "build/rdc/ready1.bin.ranges.json"
    )
    ap.add_argument("--manifest", type=Path, default=ROOT / "build/frame/ready1/manifest.json")
    ap.add_argument(
        "--push", type=Path, default=ROOT / "build/frame/ready1/push_constants.json"
    )
    ap.add_argument("--out", type=Path, default=ROOT / "build/recon/ready1_memory_audit.json")
    args = ap.parse_args(argv[1:])

    space = Space(args.dump, args.ranges)
    manifest = json.loads(args.manifest.read_text())
    draws = [(c["first"], c["count"]) for c in manifest["commands"] if c["op"] == "draw"]
    pushes = [p for p in json.loads(args.push.read_text()) if p.get("valid")]

    # Driver location from the loaded game IAT.  If the module is outside the
    # dump we can still say where it is and why its globals are unreachable.
    iat = space.read(GAME_IAT_ABOUT, 4)
    driver_base = None
    if iat and len(iat) == 4:
        about_ptr = struct.unpack("<I", iat)[0]
        driver_base = about_ptr - DRIVER_RVA_ABOUT

    # Push-constant payloads.  They are 60-byte byte patterns; scanning the
    # concatenated blob is sufficient to count occurrences and recover VAs.
    push_hits = []
    for i, p in enumerate(pushes):
        raw = bytes.fromhex(p["raw"])
        va_list = space.occurrences(raw, limit=64)
        push_hits.append({"index": i, "count": len(va_list), "va": [hex(x) for x in va_list[:8]]})

    by_pair, ordered = scan_draw_tokens(space)
    draw_found = {pair: len(v) for pair, v in by_pair.items()}
    missing = [(i, p) for i, p in enumerate(draws) if p not in draw_found]
    prefix = longest_manifest_prefix(space, ordered, draws)

    valid_fsh = scan_valid_fsh(space)
    fsh_matches = fsh_source_matches(space, manifest, valid_fsh)

    exact_raw = []
    for im in manifest["images"]:
        if im["id"] in (4513, 4476, 4480):
            continue
        path = Path(im["file"])
        if not path.is_absolute():
            path = ROOT / path
        pix = path.read_bytes()[: im["width"] * im["height"] * 4]
        if space.occurrences(pix, limit=1):
            exact_raw.append(im["id"])

    report = {
        "schema": 1,
        "source": {
            "dump": str(args.dump),
            "sha256": hashlib.sha256(space.blob).hexdigest(),
            "bytes": len(space.blob),
            "ranges": len(space.ranges),
            "lowest_va": hex(min(r["start"] for r in space.ranges)),
            "highest_va_end": hex(max(r["end"] for r in space.ranges)),
        },
        "game_iat_about_pointer": hex(struct.unpack("<I", iat)[0]) if iat else None,
        "driver_base_inferred": hex(driver_base) if driver_base is not None else None,
        "driver_base_covered_by_dump": bool(driver_base and space.contains(driver_base)),
        "driver_globals": {
            "bss_start_cover_estimate": bool(driver_base and space.contains(driver_base + 0x1095A98)),
            "needed_examples": {
                "vertex_ring_ptr": hex(driver_base + 0x1095AF8) if driver_base else None,
                "frame_vertex_count": hex(driver_base + 0x1095A98) if driver_base else None,
            },
        },
        "rings": verify_rings(space, manifest),
        "draw_tokens": {
            "encoded_records_total": sum(draw_found.values()),
            "distinct_manifest_draws_present": len(draws) - len(missing),
            "manifest_draws_total": len(draws),
            "missing_indices": [i for i, _ in missing],
            "first_draw_stream": prefix,
        },
        "push_constants": {
            "reference_valid": len(pushes),
            "payloads_present_in_dump": sum(1 for x in push_hits if x["count"]),
            "each": push_hits,
        },
        "fsh_archives": {
            "valid_in_memory": valid_fsh,
            "exact_capture_source_matches": fsh_matches,
        },
        "textures": {
            "reference_content_images": sum(
                1 for im in manifest["images"] if im["id"] not in (4513, 4476, 4480)
            ),
            "exact_mip0_raw_in_dump": exact_raw,
            "count_exact_mip0_raw": len(exact_raw),
        },
    }
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(report, indent=1))
    print(json.dumps({
        "bytes": report["source"]["bytes"],
        "ranges": report["source"]["ranges"],
        "va_span": [report["source"]["lowest_va"], report["source"]["highest_va_end"]],
        "driver_base": report["driver_base_inferred"],
        "driver_base_covered": report["driver_base_covered_by_dump"],
        "draw_tokens_found": report["draw_tokens"]["distinct_manifest_draws_present"],
        "draw_tokens_missing": len(missing),
        "first_draw_stream": prefix,
        "push_payloads_present": report["push_constants"]["payloads_present_in_dump"],
        "valid_fsh_archives": len(valid_fsh),
        "exact_fsh_matches": [m["image"] for m in fsh_matches],
        "exact_raw_textures": exact_raw,
        "out": str(args.out),
    }, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
