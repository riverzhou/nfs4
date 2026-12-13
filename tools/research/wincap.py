#!/usr/bin/env python3
"""Capture a window's pixels (PrintWindow with PW_RENDERFULLCONTENT).

Usage: python tools/research/wincap.py nfs4.exe build/game_shot.png
"""
import ctypes as C
import sys
from ctypes import wintypes as W
from PIL import Image

user32 = C.WinDLL("user32", use_last_error=True)
gdi32 = C.WinDLL("gdi32", use_last_error=True)

user32.GetWindowThreadProcessId.restype = W.DWORD
user32.PrintWindow.argtypes = [W.HWND, W.HDC, W.UINT]
user32.PrintWindow.restype = W.BOOL
user32.FindWindowW.restype = W.HWND
user32.GetWindowRect.argtypes = [W.HWND, C.POINTER(W.RECT)]

k32 = C.WinDLL("kernel32", use_last_error=True)
psapi = C.WinDLL("psapi", use_last_error=True)

PROCESS_QUERY_INFORMATION = 0x0400
# --- proper 64-bit signatures (ctypes defaults truncate handles) ---
k32.OpenProcess.argtypes = [W.DWORD, W.BOOL, W.DWORD]
k32.OpenProcess.restype = W.HANDLE
k32.CloseHandle.argtypes = [W.HANDLE]
k32.CloseHandle.restype = W.BOOL
psapi.EnumProcesses.argtypes = [C.POINTER(W.DWORD), W.DWORD, C.POINTER(W.DWORD)]
psapi.EnumProcesses.restype = W.BOOL
psapi.GetModuleBaseNameW.argtypes = [W.HANDLE, W.HMODULE, W.LPWSTR, W.DWORD]
psapi.GetModuleBaseNameW.restype = W.DWORD



def pid_of(name: str) -> int:
    arr = (W.DWORD * 4096)()
    size = W.DWORD()
    psapi.EnumProcesses(arr, C.sizeof(arr), C.byref(size))
    for i in range(size.value // 4):
        pid = arr[i]
        if not pid:
            continue
        h = k32.OpenProcess(PROCESS_QUERY_INFORMATION, False, pid)
        if not h:
            continue
        try:
            buf = C.create_unicode_buffer(1024)
            n = W.DWORD()
            if psapi.GetModuleBaseNameW(h, None, buf, 1024):
                if buf.value.lower() == name.lower():
                    return pid
        finally:
            k32.CloseHandle(h)
    raise SystemExit("process not found")


def capture(pid: int, dst: str) -> bool:
    hwnds = []

    @C.WINFUNCTYPE(W.BOOL, W.HWND, W.LPARAM)
    def cb(hwnd, _):
        got = W.DWORD()
        user32.GetWindowThreadProcessId(hwnd, C.byref(got))
        if got.value == pid and user32.IsWindowVisible(hwnd):
            hwnds.append(hwnd)
        return True

    user32.EnumWindows(cb, 0)
    if not hwnds:
        print("no visible window")
        return False
    hwnd = hwnds[0]
    rect = W.RECT()
    user32.GetWindowRect(hwnd, C.byref(rect))
    w, h = rect.right - rect.left, rect.bottom - rect.top
    print("window", hwnd, w, h)
    hdc = user32.GetWindowDC(hwnd)
    mem = gdi32.CreateCompatibleDC(hdc)
    bmp = gdi32.CreateCompatibleBitmap(hdc, w, h)
    gdi32.SelectObject(mem, bmp)
    ok = user32.PrintWindow(hwnd, mem, 0x2)
    if not ok:
        print("PrintWindow failed; trying bitblt from the screen")
        user32.ReleaseDC(hwnd, hdc)
        screen = user32.GetDC(0)
        mem2 = gdi32.CreateCompatibleDC(screen)
        bmp2 = gdi32.CreateCompatibleBitmap(screen, w, h)
        gdi32.SelectObject(mem2, bmp2)
        gdi32.BitBlt(mem2, 0, 0, w, h, screen, rect.left, rect.top, 0x00CC0020)
        mem, hdc = mem2, screen
    class BITMAPINFOHEADER(C.Structure):
        _fields_ = [("biSize", W.DWORD), ("biWidth", W.LONG), ("biHeight", W.LONG),
                    ("biPlanes", W.WORD), ("biBitCount", W.WORD), ("biCompression", W.DWORD),
                    ("biSizeImage", W.DWORD), ("biXPelsPerMeter", W.LONG),
                    ("biYPelsPerMeter", W.LONG), ("biClrUsed", W.DWORD), ("biClrImportant", W.DWORD)]
    bi = BITMAPINFOHEADER()
    bi.biSize = C.sizeof(bi)
    bi.biWidth = w
    bi.biHeight = -h
    bi.biPlanes = 1
    bi.biBitCount = 32
    buf = C.create_string_buffer(w * h * 4)
    gdi32.GetDIBits(mem, bmp, 0, h, buf, C.byref(bi), 0)
    img = Image.frombuffer("RGBA", (w, h), buf, "raw", "BGRA", 0, 1).convert("RGB")
    img.save(dst)
    print("saved", dst)
    return True


if __name__ == "__main__":
    arg = sys.argv[1]
    pid = int(arg) if arg.isdigit() else pid_of(arg)
    capture(pid, sys.argv[2])
