#!/usr/bin/env python3
"""Send a key to a window (default F12) via SendInput, after focusing it.

Usage: python tools/research/sendkey.py <pid> [key]
"""
import ctypes as C
import sys
import time
from ctypes import wintypes as W

user32 = C.WinDLL("user32", use_last_error=True)

VK = {"f12": 0x7B, "f11": 0x7A, "enter": 0x0D, "space": 0x20, "esc": 0x1B}

user32.EnumWindows.argtypes = [C.c_void_p, W.LPARAM]
user32.GetWindowThreadProcessId.argtypes = [W.HWND, C.POINTER(W.DWORD)]
user32.SetForegroundWindow.argtypes = [W.HWND]
user32.ShowWindow.argtypes = [W.HWND, C.c_int]
user32.keybd_event.argtypes = [W.BYTE, W.BYTE, W.DWORD, C.c_size_t]
user32.IsWindowVisible.argtypes = [W.HWND]


def find_window(pid: int):
    found = []

    @C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
    def cb(hwnd, _):
        p = W.DWORD()
        user32.GetWindowThreadProcessId(hwnd, C.byref(p))
        if p.value == pid and user32.IsWindowVisible(hwnd):
            found.append(hwnd)
        return True

    user32.EnumWindows(cb, 0)
    return found[0] if found else None


def main() -> int:
    pid = int(sys.argv[1])
    key = (sys.argv[2] if len(sys.argv) > 2 else "f12").lower()
    vk = VK.get(key, int(key, 16) if key.startswith("0x") else 0x7B)
    hwnd = find_window(pid)
    if not hwnd:
        print("window not found")
        return 1
    user32.ShowWindow(hwnd, 9)  # SW_RESTORE
    user32.SetForegroundWindow(hwnd)
    time.sleep(0.4)
    KEYUP = 0x0002
    user32.keybd_event(vk, 0, 0, 0)
    time.sleep(0.15)
    user32.keybd_event(vk, 0, KEYUP, 0)
    print("sent", key, "to", hwnd)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
