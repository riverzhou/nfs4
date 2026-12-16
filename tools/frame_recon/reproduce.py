#!/usr/bin/env python3
"""Reproduce the ready1 frame reconstruction end to end.

    python tools/frame_recon/reproduce.py

Requires:
  build/rdc/ready1.xml, ready1.bin, ready1.bin.ranges.json, ready1.rdc,
  thumb1.png, and E:/NFS4/drivers/vulkan/shader.{vert,frag}.spv.

The script never writes outside build/ (except nothing), never touches E:/NFS4,
and never invokes RenderDoc replay.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOLS = ROOT / "tools" / "frame_recon"
BUILD = ROOT / "build"
FRAME = BUILD / "frame" / "ready1"
RECON = BUILD / "recon"


def run(args: list[str], cwd: Path = ROOT) -> None:
    print("+", " ".join(args), flush=True)
    subprocess.run(args, cwd=cwd, check=True)


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--skip-extract", action="store_true")
    ap.add_argument("--release", action="store_true")
    ap.add_argument("--out", type=Path, default=RECON / "frame_576.png")
    args = ap.parse_args(argv[1:])

    rdc = BUILD / "rdc"
    needed = [rdc / "ready1.xml", rdc / "ready1.bin", rdc / "ready1.bin.ranges.json",
              rdc / "ready1.rdc", rdc / "thumb1.png"]
    missing = [p for p in needed if not p.exists()]
    if missing:
        print("missing capture inputs:", file=sys.stderr)
        for p in missing:
            print("  ", p, file=sys.stderr)
        return 2
    shaders = Path("E:/NFS4/drivers/vulkan/shader.vert.spv")
    if not shaders.exists():
        print("retail shaders not found at E:/NFS4/drivers/vulkan", file=sys.stderr)
        return 2

    FRAME.mkdir(parents=True, exist_ok=True)
    RECON.mkdir(parents=True, exist_ok=True)

    if not args.skip_extract:
        run([sys.executable, str(TOOLS / "extract_frame.py")])
        run([sys.executable, str(TOOLS / "rdc_extract.py")])
    else:
        # rdc_extract owns the capture-side files; ensure they exist too.
        if not (FRAME / "push_constants.json").exists():
            run([sys.executable, str(TOOLS / "rdc_extract.py")])

    run([sys.executable, str(TOOLS / "build_manifest.py")])

    profile = "release" if args.release else "debug"
    run(["cargo", "build", "-p", "nfs4-tools", "--bin", "frame_replay"] +
        (["--release"] if args.release else []))
    exe = ROOT / "target" / profile / ("frame_replay.exe" if sys.platform == "win32" else "frame_replay")
    run([str(exe), "--manifest", str(FRAME / "manifest.json"),
         "--out", str(args.out)])

    run([sys.executable, str(TOOLS / "compare.py"), "--replay", str(args.out)])
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
