#!/usr/bin/env python3
"""One-command live memory-replay acceptance run.

Launches the test copy, drives the recorded keyboard template into HILLS,
triggers an NFS4MEMJ snapshot, takes a full process memory dump while the
snapshot is retained in the driver heap, stops the game, replays the frame
from the raw dump only, and compares it with the same-frame live PNG.

    python tools/memory_recon/live_capture.py --name livecheck

Outputs:
    build/recon/journals/<name>.mfs{,.done,.live.png}   driver snapshot trigger
    build/rdc/<name>.full.bin + sidecars               raw process memory dump
    build/recon/journals/<name>.replay.png             memory-only replay
    build/recon/journals/<name>.metrics.json           parity metrics

The live PNG is an oracle for the comparison only; memory_replay reads the raw
dump and finds the embedded NFS4MEMJ block.  This runner assumes the same
fresh-launch menu state as docs/KEYBOARD_AUTOMATION.md.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOLS = Path(__file__).resolve().parent


def run(args: list[str], cwd: Path = ROOT, timeout: float | None = None) -> None:
    print("+", " ".join(args), flush=True)
    subprocess.run(args, cwd=cwd, timeout=timeout, check=True)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--name", default="livecheck")
    ap.add_argument("--game-dir", type=Path, default=ROOT / "build" / "game_test")
    ap.add_argument("--menu-settle", type=float, default=5.0)
    ap.add_argument("--race-load", type=float, default=15.0)
    ap.add_argument("--max-mae", type=float, default=0.05)
    ap.add_argument("--keep-game", action="store_true")
    args = ap.parse_args()

    game_dir = args.game_dir.resolve()
    exe = game_dir / "nfs4.exe"
    if not exe.exists():
        raise SystemExit(f"test game copy not found: {exe}")
    outdir = ROOT / "build" / "recon" / "journals"
    outdir.mkdir(parents=True, exist_ok=True)
    mfs = outdir / f"{args.name}.mfs"
    dump_prefix = ROOT / "build" / "rdc" / f"{args.name}.full"
    for p in list(outdir.glob(f"{args.name}.mfs*")) + list(
        (ROOT / "build" / "rdc").glob(f"{args.name}.full*")
    ):
        if p.is_file():
            p.unlink()

    env = os.environ.copy()
    env["NFS4_MEMORY_SNAPSHOT"] = str(mfs)
    env["NFS4_THRASH_LOG"] = str(outdir / f"{args.name}_driver.log")
    env.pop("NFS4_AUTORACE", None)
    proc = subprocess.Popen(
        [str(exe)],
        cwd=str(game_dir),
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    print(f"game pid {proc.pid}", flush=True)
    ok = False
    try:
        run(
            [
                sys.executable,
                str(TOOLS / "auto_race.py"),
                "--pid",
                str(proc.pid),
                "--trigger",
                str(mfs) + ".trigger",
                "--menu-settle",
                str(args.menu_settle),
                "--race-load",
                str(args.race_load),
            ]
        )
        run(
            [
                sys.executable,
                str(TOOLS / "full_dump.py"),
                str(proc.pid),
                "--out",
                str(dump_prefix),
            ]
        )
        ok = True
    finally:
        if not args.keep_game and proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                proc.kill()

    if not ok:
        return 1
    replay = outdir / f"{args.name}.replay.png"
    replay_exe = ROOT / "target" / "release" / (
        "memory_replay.exe" if sys.platform == "win32" else "memory_replay"
    )
    if not replay_exe.exists():
        run(["cargo", "build", "-p", "nfs4-tools", "--bin", "memory_replay", "--release"])
    run([str(replay_exe), str(dump_prefix) + ".bin", "--out", str(replay)])
    metrics = outdir / f"{args.name}.metrics.json"
    run(
        [
            sys.executable,
            str(TOOLS / "compare_replay.py"),
            str(mfs) + ".live.png",
            str(replay),
            "--max-mae",
            str(args.max_mae),
            "--json",
            str(metrics),
        ]
    )
    m = json.loads(metrics.read_text())
    print(
        f"PASS {args.name}: {m['live_size'][0]}x{m['live_size'][1]} "
        f"MAE={m['mae_8bit']:.6f} max={m['max_abs']} "
        f"diff={m['different_percent']:.4f}%"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
