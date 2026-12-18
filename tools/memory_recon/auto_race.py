#!/usr/bin/env python3
"""Drive the running retail game into a race via the historical key sequence.

This is the sequence from the previously working ``replay.py`` helper on the
development machine (the same relative timings also appear throughout
``build/keylog.txt``).  The important distinction from the first attempt in
this session is that it uses Win32 ``keybd_event`` virtual-key events, not
SendInput scan-code events: the front end consumed the virtual-key route and
this exact sequence reaches the start grid of HILLS / Celtic Ruins.

It does not use the autorace thread (which crashes) and it does not read or
capture a frame.  Game launch is left to the caller so the caller can set
``NFS4_MEMORY_SNAPSHOT`` and logging environment variables.

Usage::

    python tools/memory_recon/auto_race.py --pid 1234 \
        --trigger build/recon/journals/race.mfs.trigger
"""

from __future__ import annotations

import argparse
import ctypes as C
import ctypes.wintypes as W
import time
from pathlib import Path

user32 = C.WinDLL("user32", use_last_error=True)

# (delay after previous DOWN, virtual-key, scan code), from the recorded
# session at keylog time ~16592 s.  Hold time 45 ms matches the recorded events.
SEQUENCE = [
    (0.00, 0x28),  # Down
    (0.44, 0x26),  # Left x4
    (0.62, 0x26),
    (0.80, 0x26),
    (1.37, 0x26),
    (2.48, 0x0D),  # Enter x2
    (3.59, 0x0D),
    (5.76, 0x28),  # Down x10
    (5.95, 0x28),
    (6.12, 0x28),
    (6.29, 0x28),
    (6.47, 0x28),
    (6.64, 0x28),
    (6.81, 0x28),
    (6.98, 0x28),
    (7.16, 0x28),
    (7.59, 0x28),
    (8.94, 0x0D),  # Enter -> start game/race load
]


class KEYBDINPUT(C.Structure):
    _fields_ = [
        ("wVk", W.WORD),
        ("wScan", W.WORD),
        ("dwFlags", W.DWORD),
        ("time", W.DWORD),
        ("dwExtraInfo", C.c_size_t),
    ]


class MOUSEINPUT(C.Structure):
    _fields_ = [
        ("dx", W.LONG),
        ("dy", W.LONG),
        ("mouseData", W.DWORD),
        ("dwFlags", W.DWORD),
        ("time", W.DWORD),
        ("dwExtraInfo", C.c_size_t),
    ]


class HARDWAREINPUT(C.Structure):
    _fields_ = [("uMsg", W.DWORD), ("wParamL", W.WORD), ("wParamH", W.WORD)]


class INPUT_UNION(C.Union):
    _fields_ = [("ki", KEYBDINPUT), ("mi", MOUSEINPUT), ("hi", HARDWAREINPUT)]


class INPUT(C.Structure):
    _fields_ = [("type", W.DWORD), ("u", INPUT_UNION)]


user32.SendInput.argtypes = [W.UINT, C.POINTER(INPUT), C.c_int]
user32.SendInput.restype = W.UINT
user32.EnumWindows.argtypes = [C.c_void_p, W.LPARAM]
user32.GetWindowThreadProcessId.argtypes = [W.HWND, C.POINTER(W.DWORD)]
user32.GetWindowTextW.argtypes = [W.HWND, W.LPWSTR, C.c_int]
user32.IsWindowVisible.argtypes = [W.HWND]
user32.SetForegroundWindow.argtypes = [W.HWND]
user32.ShowWindow.argtypes = [W.HWND, C.c_int]
user32.keybd_event.argtypes = [W.BYTE, W.BYTE, W.DWORD, C.c_size_t]
user32.GetWindowThreadProcessId.restype = W.DWORD
kernel32 = C.WinDLL("kernel32")
kernel32.GetCurrentThreadId.restype = W.DWORD


def game_window(pid: int) -> int | None:
    found: list[int] = []
    cb_type = C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)

    def cb(hwnd: int, _lp: int) -> bool:
        p = W.DWORD()
        user32.GetWindowThreadProcessId(hwnd, C.byref(p))
        if p.value != pid or not user32.IsWindowVisible(hwnd):
            return True
        n = user32.GetWindowTextLengthW(hwnd)
        b = C.create_unicode_buffer(n + 1)
        user32.GetWindowTextW(hwnd, b, n + 1)
        if "Need for Speed" in b.value or "Need For Speed" in b.value:
            found.append(hwnd)
            return False
        return True

    user32.EnumWindows(cb_type(cb), 0)
    return found[0] if found else None


def send_key(vk: int, hold: float = 0.05) -> None:
    """The historical working route: keybd_event virtual key down/up."""
    user32.keybd_event(vk, 0, 0, 0)
    time.sleep(hold)
    user32.keybd_event(vk, 0, 2, 0)


def focus_window(hwnd: int) -> None:
    """Same AttachThreadInput focus recipe as the previous working script."""
    fg = user32.GetForegroundWindow()
    fg_pid = W.DWORD()
    fg_tid = user32.GetWindowThreadProcessId(fg, C.byref(fg_pid))
    cur = kernel32.GetCurrentThreadId()
    user32.AttachThreadInput.argtypes = [W.DWORD, W.DWORD, W.BOOL]
    user32.AttachThreadInput(cur, fg_tid, True)
    user32.ShowWindow(hwnd, 5)
    user32.SetForegroundWindow(hwnd)
    user32.AttachThreadInput(cur, fg_tid, False)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--pid", type=int, required=True)
    ap.add_argument("--trigger", type=Path, required=True)
    ap.add_argument("--wait-window", type=float, default=20.0)
    ap.add_argument("--menu-settle", type=float, default=4.5)
    ap.add_argument("--race-load", type=float, default=18.0)
    ap.add_argument("--snapshot-timeout", type=float, default=15.0)
    args = ap.parse_args()

    deadline = time.time() + args.wait_window
    hwnd = None
    while time.time() < deadline:
        hwnd = game_window(args.pid)
        if hwnd:
            break
        time.sleep(0.25)
    if not hwnd:
        raise SystemExit(f"game window for pid {args.pid} not found")

    time.sleep(args.menu_settle)
    # Focus changes are intentional: this script exists for the automated
    # capture test, and DirectInput only sees input for the foreground window.
    focus_window(hwnd)
    time.sleep(0.6)

    t0 = time.time()
    for delay, vk in SEQUENCE:
        target = t0 + delay
        while time.time() < target:
            time.sleep(min(0.02, target - time.time()))
        send_key(vk)
        print(f"key vk={vk:#04x} t={time.time() - t0:.2f}s", flush=True)

    print(f"sequence sent; waiting {args.race_load:.1f}s for race load", flush=True)
    time.sleep(args.race_load)
    args.trigger.parent.mkdir(parents=True, exist_ok=True)
    args.trigger.write_text("go\n")
    done = Path(str(args.trigger)[:-len(".trigger")] + ".done") if str(args.trigger).endswith(".trigger") else Path(str(args.trigger) + ".done")
    # The driver writes .done after saving.  Wait for it rather than guessing.
    end = time.time() + args.snapshot_timeout
    while time.time() < end:
        if done.exists():
            print("snapshot written:", done, flush=True)
            return 0
        time.sleep(0.2)
    print("trigger sent; snapshot not confirmed before timeout", flush=True)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
