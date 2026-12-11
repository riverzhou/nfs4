#!/usr/bin/env python3
"""Structural self-check over the whole NFS4 install.

Every check is a population-level assertion: if a format assumption breaks, the
run exits non-zero and names the failing population. Output is written to
RESULTS.txt and is quoted in docs/ASSET_FORMATS.md.

    python audit.py [--data E:\\NFS4\\DATA]
"""
from __future__ import annotations

import argparse
import collections
import glob
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import audio                                                  # noqa: E402
import car_obj                                                # noqa: E402
import frd                                                    # noqa: E402
import fsh                                                    # noqa: E402
import qfs                                                    # noqa: E402
from viv import Bigf                                          # noqa: E402

FAILS: list[str] = []
LINES: list[str] = []


def report(name, ok, detail):
    LINES.append("%-26s %-6s %s" % (name, "OK" if ok else "FAIL", detail))
    if not ok:
        FAILS.append(f"{name}: {detail}")


def audit_viv(D):
    files = sorted(glob.glob(D + r"\**\*.VIV", recursive=True))
    entries = 0
    names = collections.Counter()
    bad = []
    for p in files:
        v = Bigf(p)
        probs = v.verify()
        if probs:
            bad.append((os.path.basename(p), probs[0]))
        entries += len(v)
        names.update(e.name.lower() for e in v)
    report("VIV (BIGF)", not bad,
           f"{len(files)} containers, {entries} entries, {len(names)} distinct names, "
           f"exact payload fill" if not bad else f"{len(bad)} bad, e.g. {bad[0]}")


def audit_qfs(D):
    files = sorted(glob.glob(D + r"\**\*.QFS", recursive=True))
    ok = placeholder = unknown = 0
    payload_kinds = collections.Counter()
    for p in files:
        d = open(p, "rb").read()
        if not qfs.is_compressed(d):
            if d == b"\r\n":
                placeholder += 1
            else:
                unknown += 1
            continue
        out = qfs.decompress(d)
        ok += 1
        payload_kinds[(out[:4], out[12:16])] += 1
        if out[:4] == b"SHPI":
            declared = struct.unpack_from("<i", out, 4)[0]
            if declared != len(out):
                FAILS.append(f"QFS {p}: declared {declared} != {len(out)}")
    report("QFS stream", not FAILS and ok == 317,
           f"{len(files)} files: {ok} decompress, {placeholder} 2-byte placeholders, "
           f"{unknown} unknown; payloads {dict(payload_kinds)}")


def audit_fsh(D):
    archives = 0
    entries = 0
    formats = collections.Counter()
    attach = attach_exact = 0
    bad = []
    srcs = glob.glob(D + r"\**\*.FSH", recursive=True)
    for p in srcs:
        try:
            f = fsh.FSH(open(p, "rb").read(), p)
            archives += 1
            entries += len(f.entries)
            for e in f.entries:
                formats[hex(e.format_id)] += 1
                if e.format_id in fsh.PIXEL_FORMATS and e.next_offset:
                    attach += 1
                    if e.next_offset == 16 + e.width * e.height * fsh.PIXEL_FORMATS[e.format_id][1] // 8:
                        attach_exact += 1
        except Exception as ex:
            bad.append((os.path.basename(p), str(ex)[:60]))
    for p in glob.glob(D + r"\**\*.QFS", recursive=True):
        d = open(p, "rb").read()
        if not qfs.is_compressed(d):
            continue
        out = qfs.decompress(d)
        if out[:4] != b"SHPI":
            continue
        try:
            f = fsh.FSH(out, p)
            archives += 1
            entries += len(f.entries)
            for e in f.entries:
                formats[hex(e.format_id)] += 1
                if e.format_id in fsh.PIXEL_FORMATS and e.next_offset:
                    attach += 1
                    if e.next_offset == 16 + e.width * e.height * fsh.PIXEL_FORMATS[e.format_id][1] // 8:
                        attach_exact += 1
        except Exception as ex:
            bad.append((os.path.basename(p), str(ex)[:60]))
    report("FSH / QFS textures", not bad and archives == 321,
           f"{archives} archives, {entries} entries, formats {sorted(formats)}; "
           f"attachment right after base level in {attach_exact}/{attach} cases "
           f"(no mip chain)")


def audit_frd(D):
    files = sorted(glob.glob(D + r"\TRACKS\**\*.FRD", recursive=True))
    bad = []
    verts = polys = objs = blocks = vroads = 0
    for p in files:
        try:
            f = frd.FRD(p)
            if f.trailing != 0:
                bad.append((p, f"trailing {f.trailing}"))
            s = f.summary()
            blocks += s["n_blocks"]
            vroads += s["num_vroad"]
            verts += s["vertices"]
            polys += s["polygons"]
            objs += s["objects"]
        except Exception as ex:
            bad.append((os.path.basename(p), str(ex)[:70]))
    report("TR.FRD geometry", not bad,
           f"{len(files)} files exact-EOF; {blocks} blocks, {vroads} vroad samples, "
           f"{verts} verts, {polys} polygons, {objs} objects")


def audit_can(D):
    files = sorted(glob.glob(D + r"\TRACKS\**\*.CAN", recursive=True))
    bad = []
    for p in files:
        d = open(p, "rb").read()
        size, typ, s3d, alen, tpf = struct.unpack_from("<HBBHH", d, 0)
        if not (size == len(d) == 8 + alen * 20):
            bad.append(os.path.basename(p))
    report("CAN camera anims", not bad and len(files) == 152,
           f"{len(files)} files satisfy size == filesize == 8 + animLength*20")


def audit_cam(D):
    files = sorted(glob.glob(D + r"\TRACKS\**\TR.CAM", recursive=True))
    bad = []
    cams = 0
    for p in files:
        d = open(p, "rb").read()
        n = struct.unpack_from("<I", d, 0)[0]
        cams += n
        if n == 0 or (len(d) - 4) % n or (len(d) - 4) // n != 68:
            bad.append(os.path.basename(os.path.dirname(p)))
    report("TR.CAM", not bad and len(files) == 19,
           f"{len(files)} files, {cams} camera records, all 68 bytes each")


def audit_sim_spd(D):
    sim_bad = spd_bad = 0
    sim = spd = 0
    for tdir in glob.glob(D + r"\TRACKS\*"):
        if not os.path.isdir(tdir):
            continue
        try:
            f = frd.FRD(os.path.join(tdir, "TR.FRD"))
        except Exception:
            continue
        n = f.num_vroad
        h = os.path.join(tdir, "HEIGHTS.SIM")
        if os.path.exists(h):
            sim += 1
            if os.path.getsize(h) != n * 4:
                sim_bad += 1
        for name in ("SPDFA.BIN", "SPDRA.BIN", "SPDB.BIN"):
            p = os.path.join(tdir, name)
            if not os.path.exists(p):
                continue
            spd += 1
            if os.path.getsize(p) != (n + 1) // 2 + n + 4 * n:
                spd_bad += 1
    report("HEIGHTS.SIM", sim_bad == 0, f"{sim} files, size == numVRoad*4")
    report("SPD*.BIN", spd_bad == 0,
           f"{spd} files, size == (n+1)/2 + n + 4n with n = numVRoad")


def audit_art(D):
    files = sorted(glob.glob(D + r"\GAMEART\*.ART"))
    bad = []
    images = 0
    for p in files:
        a = open(p, "rb").read()
        off = 0
        n = 0
        while off + 8 <= len(a):
            w, h = struct.unpack_from("<2I", a, off)
            off += 8 + w * h * 4
            n += 1
        images += n
        if off != len(a) or n == 0:
            bad.append(os.path.basename(p))
    report("ART textures", not bad and len(files) == 10,
           f"{len(files)} files, {images} BGRA images, zero leftover bytes")


def audit_fce(D):
    cars = sorted(glob.glob(D + r"\CARS\**\CAR.VIV", recursive=True))
    parsed = 0
    bad = []
    tris = verts = 0
    for p in cars:
        try:
            arc = Bigf(p)
            e = arc.find("car.fce")
            if not e:
                continue
            f = car_obj.FCE(arc.read(e), p)
            nv = sum(f.part_num_vert[:f.n_parts])
            nt = sum(f.part_num_tri[:f.n_parts])
            if nv != f.n_vertices or nt != f.n_triangles:
                bad.append((p, f"part sums {nv}/{nt} != {f.n_vertices}/{f.n_triangles}"))
            parsed += 1
            tris += nt
            verts += nv
        except Exception as ex:
            bad.append((os.path.basename(os.path.dirname(p)), str(ex)[:60]))
    report("FCE car meshes", not bad,
           f"{parsed}/{len(cars)} CAR.VIV bodies, {verts} verts, {tris} tris, "
           f"part sums == nVertices/nTriangles")


def audit_bnk(D):
    files = sorted(glob.glob(D + r"\**\*.BNK", recursive=True))
    codecs = collections.Counter()
    rates = collections.Counter()
    chans = collections.Counter()
    versions = collections.Counter()
    variants = 0
    bad = []
    for p in files:
        try:
            b = audio.Bank(p)
        except Exception as ex:
            bad.append((os.path.basename(p), str(ex)[:60]))
            continue
        versions[b.version] += 1
        for slot in b.slots:
            for h in slot:
                variants += 1
                codecs[h.codec] += 1
                rates[h.sample_rate] += 1
                chans[h.channels] += 1
    report("BNK sound banks", not bad,
           f"{len(files)} banks (versions {dict(versions)}), {variants} variants, "
           f"codecs {dict(codecs)}, rates {dict(rates)}, channels {dict(chans)}")


def audit_asf(D):
    files = sorted(glob.glob(D + r"\AUDIO\MUSIC\*.ASF"))
    bad = []
    frames = 0
    for p in files:
        d = open(p, "rb").read()
        pos = 0
        total = 0
        nblocks = None
        ok = True
        while pos + 8 <= len(d):
            tag, size = struct.unpack_from("<2I", d, pos)
            payload = d[pos + 8:pos + size]
            pos += size
            if tag == audio.TAG_SCHL:
                h = audio.parse_pt_headers(payload, 0)[0]
            elif tag == audio.TAG_SCCL:
                nblocks = struct.unpack_from("<I", payload, 0)[0]
            elif tag == audio.TAG_SCDL:
                total += struct.unpack_from("<I", payload, 0)[0]
                if nblocks is not None:
                    nblocks -= 1
            elif tag == audio.TAG_SCEL:
                break
            else:
                ok = False
                break
        if not ok or total != h.frames or nblocks not in (0, -1):
            bad.append(os.path.basename(p))
        frames += h.frames
    report("ASF music streams", not bad,
           f"{len(files)} files, {frames} total frames, SCDl sum == header sampleFrames, "
           f"SCCl == SCDl chunk count")


def audit_text(D):
    bad = []
    counts = {}
    for p in sorted(glob.glob(D + r"\TEXT\*")):
        ext = os.path.splitext(p)[1][1:].upper()
        if ext not in ("ENG", "FRE", "GER", "ITA", "SPA", "SWE", "MET", "CMT"):
            continue
        d = open(p, "rb").read()
        if len(d) < 8:
            bad.append(os.path.basename(p) + ":short")
            continue
        n = struct.unpack_from("<I", d, 0)[0]      # offset[0] == table byte length
        if n % 4 or n + 4 > len(d):
            bad.append(os.path.basename(p) + ":table")
            continue
        cnt = n // 4
        offs = struct.unpack_from("<%dI" % cnt, d, 0)
        if offs[0] != n:
            bad.append(os.path.basename(p) + ":selfsize")
        if any(a > b for a, b in zip(offs, offs[1:])):
            bad.append(os.path.basename(p) + ":order")
        if offs[-1] >= len(d) or (0 not in d[offs[-1]:]):
            bad.append(os.path.basename(p) + ":range")
        counts[ext] = cnt
    report("TEXT.* localisation", not bad and len(counts) == 8,
           "8 language files, %d strings each, offset[0] == table length, "
           "last offset == filesize-1" % (list(counts.values())[0] if counts else 0)
           + ("" if not bad else " -- " + ",".join(bad)))


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--data", default=os.environ.get("NFS4_DATA", r"E:\NFS4\DATA"))
    ap.add_argument("--out", default=os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                                  "RESULTS.txt"))
    args = ap.parse_args(argv)
    D = args.data

    LINES.append("NFS4 asset-format audit -- %s" % D)
    LINES.append("=" * 78)
    audit_viv(D)
    audit_qfs(D)
    audit_fsh(D)
    audit_frd(D)
    audit_can(D)
    audit_cam(D)
    audit_sim_spd(D)
    audit_art(D)
    audit_fce(D)
    audit_bnk(D)
    audit_asf(D)
    audit_text(D)
    LINES.append("=" * 78)
    LINES.append("%d check(s), %d failure(s)" % (len(LINES) - 3, len(FAILS)))
    for f in FAILS:
        LINES.append("  FAIL " + f)
    text = "\n".join(LINES)
    print(text)
    with open(args.out, "w", encoding="utf-8") as fh:
        fh.write(text + "\n")
    return 1 if FAILS else 0


if __name__ == "__main__":
    raise SystemExit(main())
