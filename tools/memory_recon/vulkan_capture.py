#!/usr/bin/env python3
"""Same-frame complete memory dump + RenderDoc Vulkan draw capture.

The run:
  1. launches the test copy through RenderDoc 1.47's capture executable,
     with RenderDoc's Vulkan layer forced on for this process;
  2. replays the historical keyboard sequence into HILLS;
  3. presses F12, waits for RenderDoc's *Starting capture* log line, writes
     the NFS4MEMJ trigger, then takes one extra snapshot on the immediately
     following frame.  The first trigger lands one frame before RenderDoc's
     capture (observed as a tiny 1-LSB sky difference); advancing exactly
     once with the existing .done handshake puts snapshot and .rdc on the
     same frame.  `--advance-frames 0` disables this calibration;
  4. dumps the complete process memory while the journal is still in heap;
  5. extracts the presented swapchain image from the .rdc at 3840x2160;
  6. replays the frame from the raw memory dump only and compares it with
     the Vulkan capture PNG.

The test-copy nfs4.exe is made large-address-aware before a full-quality
(MSAA 8x, 16x anisotropy) capture: the 32-bit game's 2 GB user address space
cannot hold RenderDoc's 4K capture bookkeeping otherwise.  A backup is left
in build/tmp/nfs4_before_laa.exe.

Usage:
    python tools/memory_recon/vulkan_capture.py --name vulpair
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import time
from pathlib import Path

import psutil

ROOT = Path(__file__).resolve().parents[2]
TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import auto_race  # noqa: E402

RD_DIR = ROOT / "build" / "tools" / "RenderDoc_1.47_64"
RD_CMD = RD_DIR / "renderdoccmd.exe"
QRENDER = RD_DIR / "qrenderdoc.exe"
TMP_RD = Path(os.environ.get("TEMP", r"C:\Windows\Temp")) / "RenderDoc"


def ensure_laa(exe: Path) -> bool:
    b = bytearray(exe.read_bytes())
    e = struct.unpack_from("<I", b, 0x3C)[0]
    c = struct.unpack_from("<H", b, e + 22)[0]
    if c & 0x20:
        return False
    backup = ROOT / "build" / "tmp" / "nfs4_before_laa.exe"
    backup.parent.mkdir(parents=True, exist_ok=True)
    if not backup.exists():
        shutil.copy2(exe, backup)
    struct.pack_into("<H", b, e + 22, c | 0x20)
    exe.write_bytes(b)
    return True


def kill_game_processes() -> None:
    for p in psutil.process_iter(["pid", "name"]):
        n = (p.info["name"] or "").lower()
        if n in ("nfs4.exe", "renderdoccmd.exe", "qrenderdoc.exe"):
            try:
                p.kill()
            except (psutil.NoSuchProcess, psutil.AccessDenied):
                pass


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--name", default="vulpair")
    ap.add_argument("--game-dir", type=Path, default=ROOT / "build" / "game_test")
    ap.add_argument("--menu-settle", type=float, default=5.0)
    ap.add_argument("--race-load", type=float, default=15.0)
    ap.add_argument(
        "--trigger-delay",
        type=float,
        default=0.0,
        help="seconds to wait after RenderDoc reports 'Starting capture' before writing the first memory trigger",
    )
    ap.add_argument(
        "--advance-frames",
        type=int,
        default=1,
        help="after the first snapshot.done, take this many immediately following snapshots (default 1; aligns with RenderDoc frame)",
    )
    ap.add_argument("--max-mae", type=float, default=0.05)
    args = ap.parse_args()
    game = args.game_dir.resolve()
    exe = game / "nfs4.exe"
    if not exe.exists():
        raise SystemExit(f"test game copy missing: {exe}")
    exe_patched = ensure_laa(exe)
    outj = ROOT / "build" / "recon" / "journals"
    outj.mkdir(parents=True, exist_ok=True)
    rddir = ROOT / "build" / "rdc"
    rddir.mkdir(parents=True, exist_ok=True)
    name = args.name
    for pat in (f"{name}*",):
        for p in outj.glob(pat):
            if p.is_file():
                p.unlink()
        for p in rddir.glob(pat):
            if p.is_file():
                p.unlink()
    mfs = outj / f"{name}.mfs"
    env = os.environ.copy()
    env["ENABLE_VULKAN_RENDERDOC_CAPTURE"] = "1"
    env["VK_LAYER_PATH"] = str(RD_DIR) + ";" + str(RD_DIR / "x86")
    env.pop("NFS4_AUTORACE", None)
    env["NFS4_MEMORY_SNAPSHOT"] = str(mfs)
    env["NFS4_THRASH_LOG"] = str(outj / f"{name}_driver.log")
    launch_log = open(ROOT / "build" / "recon" / f"{name}_launch.log", "wb")
    rdc_new = None
    subprocess.Popen(
        [str(RD_CMD), "capture", "-d", str(game), str(exe)],
        cwd=ROOT,
        env=env,
        stdout=launch_log,
        stderr=subprocess.STDOUT,
    )
    try:
        pid = None
        for _ in range(80):
            time.sleep(0.5)
            ps = [p for p in psutil.process_iter(["pid", "name"])
                  if (p.info["name"] or "").lower() == "nfs4.exe"]
            if ps:
                pid = ps[0].info["pid"]
                break
        if not pid:
            raise SystemExit("game process did not start")
        print("game pid", pid, "LAA patched" if exe_patched else "", flush=True)
        time.sleep(args.menu_settle)
        hwnd = auto_race.game_window(pid)
        if not hwnd:
            raise SystemExit("game window not found")
        auto_race.focus_window(hwnd)
        time.sleep(0.6)
        t0 = time.time()
        for delay, vk in auto_race.SEQUENCE:
            while time.time() - t0 < delay:
                time.sleep(0.01)
            auto_race.send_key(vk)
        time.sleep(args.race_load)

        applogs = sorted(TMP_RD.glob("RenderDoc_app_*.log"), key=lambda x: x.stat().st_mtime)
        applog = applogs[-1]
        ndc0 = {p.name for p in TMP_RD.glob("*.rdc")}
        base_len = applog.stat().st_size

        sys.path.insert(0, str(ROOT / "tools" / "research"))
        import retail_snap
        if not retail_snap.send_capture_key():
            raise SystemExit("could not send F12")
        started = False
        t0 = time.time()
        while time.time() - t0 < 20:
            try:
                if "Starting capture" in applog.read_text(errors="ignore")[base_len:]:
                    started = True
                    break
            except OSError:
                pass
            time.sleep(0.01)
        print("RenderDoc starting capture:", started, flush=True)
        if args.trigger_delay > 0:
            time.sleep(args.trigger_delay)
        done = mfs.parent / (mfs.name + ".done")
        trigger = mfs.parent / (mfs.name + ".trigger")
        for advance in range(args.advance_frames + 1):
            if advance > 0 and done.exists():
                done.unlink()
            trigger.write_text("go\n")
            t0 = time.time()
            while time.time() - t0 < 20 and not done.exists():
                time.sleep(0.05)
            if not done.exists():
                raise SystemExit("NFS4MEMJ snapshot was not written")
            print("snapshot", done.read_text().strip(), flush=True)

        # Let RenderDoc finish serialising its frame, then take the complete
        # process dump while LAST_SNAPSHOT still holds the same frame.
        rdc_new = None
        t0 = time.time()
        while time.time() - t0 < 30:
            ns = [TMP_RD / n for n in ({p.name for p in TMP_RD.glob("*.rdc")} - ndc0)]
            if ns:
                cand = max(ns, key=lambda p: p.stat().st_mtime)
                if "Written to disk" in applog.read_text(errors="ignore"):
                    rdc_new = cand
                    break
            time.sleep(0.2)
        if rdc_new is None:
            raise SystemExit("RenderDoc .rdc was not written")
        print("capture:", rdc_new, flush=True)
        time.sleep(1.0)
        subprocess.run(
            [sys.executable, str(TOOLS / "full_dump.py"), str(pid),
             "--out", str(rddir / f"{name}.full")],
            cwd=ROOT,
            check=True,
        )
        time.sleep(1.0)
    finally:
        kill_game_processes()

    # Keep the capture container next to the dump and the 4K comparison frame.
    kept_rdc = rddir / f"{name}.rdc"
    shutil.copy2(rdc_new, kept_rdc)
    xml = rddir / f"{name}.xml"
    subprocess.run(
        [str(RD_CMD), "convert", "-f", str(kept_rdc), "-o", str(xml), "-c", "xml"],
        cwd=ROOT, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    s = xml.read_text(encoding="utf-8", errors="replace")
    pos = [m.start() for m in re.finditer("vkQueuePresentKHR", s)][-1]
    seg = s[s.rfind("<chunk ", 0, pos):pos + 2000]
    event = re.search(r'chunkIndex="(\d+)"', seg).group(1)
    resource = re.search(
        r'<ResourceId name="PresentedImage"[^>]*>(\d+)</ResourceId>', seg
    ).group(1)
    png = outj / f"{name}.rdc_4k.png"
    save_log = outj / f"{name}.rdc_save.log"
    if save_log.exists():
        save_log.unlink()
    qenv = os.environ.copy()
    qenv.update(
        RDC_CAPTURE=str(kept_rdc), RDC_OUT=str(png), RDC_EVENT=event,
        RDC_RESOURCE=f"ResourceId::{resource}", RDC_LOG=str(save_log),
    )
    subprocess.Popen(
        [str(QRENDER), "--ui-python", str(ROOT / "tools/frame_recon/rdc_save_4k.py"),
         str(kept_rdc)],
        cwd=ROOT, env=qenv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
    )
    t0 = time.time()
    while time.time() - t0 < 60 and not (png.exists() and png.stat().st_size > 0):
        time.sleep(0.2)
    kill_game_processes()
    if not png.exists():
        raise SystemExit(f"RenderDoc 4K PNG was not saved; see {save_log}")

    replay = outj / f"{name}.replay.png"
    replay_exe = ROOT / "target" / "release" / (
        "memory_replay.exe" if sys.platform == "win32" else "memory_replay"
    )
    if not replay_exe.exists():
        subprocess.run(
            ["cargo", "build", "-p", "nfs4-tools", "--bin", "memory_replay", "--release"],
            cwd=ROOT, check=True,
        )
    subprocess.run(
        [str(replay_exe), str(rddir / f"{name}.full.bin"), "--out", str(replay)],
        cwd=ROOT, check=True,
    )
    metrics = outj / f"{name}.metrics.json"
    cp = subprocess.run(
        [sys.executable, str(TOOLS / "compare_replay.py"), str(png), str(replay),
         "--max-mae", str(args.max_mae), "--json", str(metrics)],
        cwd=ROOT,
    )
    (outj / f"{name}.pair.json").write_text(json.dumps(
        {
            "name": name, "renderdoc_rdc": str(kept_rdc), "rdc_present_event": int(event),
            "rdc_presented_image": int(resource), "renderdoc_frame_file": rdc_new.name,
            "rdc_4k_png": str(png), "full_memory_dump": str(rddir / f"{name}.full.bin"),
            "memory_replay_png": str(replay), "metrics": str(metrics),
        }, indent=1) + "\n")
    return cp.returncode


if __name__ == "__main__":
    raise SystemExit(main())
