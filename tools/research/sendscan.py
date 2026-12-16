import ctypes as C, sys, time
from ctypes import wintypes as W
u=C.WinDLL('user32',use_last_error=True)
class KEYBDINPUT(C.Structure):
    _fields_=[('wVk',W.WORD),('wScan',W.WORD),('dwFlags',W.DWORD),('time',W.DWORD),('dwExtraInfo',C.c_size_t)]
class MOUSEINPUT(C.Structure):
    _fields_=[('dx',W.LONG),('dy',W.LONG),('mouseData',W.DWORD),('dwFlags',W.DWORD),('time',W.DWORD),('dwExtraInfo',C.c_size_t)]
class HARDWAREINPUT(C.Structure):
    _fields_=[('uMsg',W.DWORD),('wParamL',W.WORD),('wParamH',W.WORD)]
class INPUT_UNION(C.Union):
    _fields_=[('ki',KEYBDINPUT),('mi',MOUSEINPUT),('hi',HARDWAREINPUT)]
class INPUT(C.Structure):
    _fields_=[('type',W.DWORD),('u',INPUT_UNION)]
u.SendInput.argtypes=[W.UINT,C.POINTER(INPUT),C.c_int]
u.MapVirtualKeyW.argtypes=[W.UINT,W.UINT]; u.MapVirtualKeyW.restype=W.UINT
def key(vk):
    scan=u.MapVirtualKeyW(vk,0)
    for flags in (0x0008,0x0008|0x0002): # SCANCODE, down/up
        inp=INPUT(type=1); inp.u.ki=KEYBDINPUT(0,scan,flags,0,0)
        u.SendInput(1,C.byref(inp),C.sizeof(INPUT))
        time.sleep(0.35)
if __name__=='__main__':
    vk=int(sys.argv[1],0)
    key(vk)
