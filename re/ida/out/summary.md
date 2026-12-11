# NFS4 static analysis summary

- input: `D:\GitHub\nfs4\re\ida\bin\nfs4.exe`
- image base: `0x400000`
- processor: `metapc`
- functions: **6369**
- strings: **5932**
- call edges: **14160**

## Imports

- ADVAPI32: 5
- DDRAW: 2
- DINPUT: 1
- GDI32: 2
- KERNEL32: 122
- SHELL32: 1
- USER32: 52
- VERSION: 3
- WINMM: 11
- WSOCK32: 25

## Segments

- .code (CODE) 0x401000-0x58F000
- .idata (DATA) 0x58F000-0x591000
- .data (DATA) 0x591000-0x5CB000
- .bss (BSS) 0x5CB000-0xA1F000
