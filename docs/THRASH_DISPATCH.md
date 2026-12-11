# THRASH dispatch table (from 0x55A580)

The game resolves each export once and calls it through these globals. Call counts are literal references in the reference decompilation.

| global | export | call refs | top callers |
|---|---|---|---|
| `0x9E7FA0` | `_THRASH_drawpointmesh@12` | 3 | 0055A580_sub_55A580.c, 00573950_sub_573950.c, 00573B40_sub_573B40.c |
| `0x9E7FA4` | `_THRASH_drawpointstrip@8` | 3 | 0055A580_sub_55A580.c, 00573950_sub_573950.c, 00573B40_sub_573B40.c |
| `0x9E7FA8` | `_THRASH_drawlinestrip@8` | 3 | 0055A580_sub_55A580.c, 00573950_sub_573950.c, 00573B40_sub_573B40.c |
| `0x9E7FAC` | `_THRASH_drawlinemesh@12` | 6 | 004D2F10_sub_4D2F10.c, 004DE520_sub_4DE520.c, 004EC690_sub_4EC690.c |
| `0x9E7FB0` | `_THRASH_drawpoint@4` | 3 | 0055A580_sub_55A580.c, 00573950_sub_573950.c, 00573B40_sub_573B40.c |
| `0x9E7FB4` | `_THRASH_writerect@20` | 3 | 0055A580_sub_55A580.c, 00573950_sub_573950.c, 00573B40_sub_573B40.c |
| `0x9E7FB8` | `_THRASH_treset@0` | 4 | 00469100_sub_469100.c, 0055A580_sub_55A580.c, 00573950_sub_573950.c |
| `0x9E7FBC` | `_THRASH_drawtristrip@8` | 3 | 0055A580_sub_55A580.c, 00573950_sub_573950.c, 00573B40_sub_573B40.c |
| `0x9E7FC0` | `aThrashReadrect` | 5 | 0046CA20_sub_46CA20.c, 0051B750_sub_51B750.c, 0055A580_sub_55A580.c |
| `0x9E7FC4` | `_THRASH_drawtrimesh@12` | 4 | 004549C0_sub_4549C0.c, 0055A580_sub_55A580.c, 00573950_sub_573950.c |
| `0x9E7FC8` | `_THRASH_drawline@8` | 5 | 004543D0_sub_4543D0.c, 004D3CF0_sub_4D3CF0.c, 0055A580_sub_55A580.c |
| `0x9E7FCC` | `_THRASH_clip@16` | 4 | 0051A120_sub_51A120.c, 0055A580_sub_55A580.c, 00573950_sub_573950.c |
| `0x9E7FD0` | `_THRASH_drawquadmesh@12` | 12 | 00455C30_sub_455C30.c, 004D0D20_sub_4D0D20.c, 004D2960_sub_4D2960.c |
| `0x9E7FD4` | `_THRASH_restore@0` | 5 | 00504B00_sub_504B00.c, 0055A580_sub_55A580.c, 00573950_sub_573950.c |
| `0x9E7FD8` | `_THRASH_settexture@4` | 5 | 004E8A30_sub_4E8A30.c, 0055A580_sub_55A580.c, 0055B760_sub_55B760.c |
| `0x9E7FDC` | `_THRASH_window@4` | 19 | 0046CE10_sub_46CE10.c, 0046CF60_sub_46CF60.c, 004E7B80_sub_4E7B80.c |
| `0x9E7FE0` | `_THRASH_pageflip@0` | 15 | 0046CE10_sub_46CE10.c, 0046CF80_sub_46CF80.c, 004E74B0_sub_4E74B0.c |
| `0x9E7FE4` | `_THRASH_selectdisplay@4` | 4 | 005041C0_sub_5041C0.c, 0055A580_sub_55A580.c, 00573950_sub_573950.c |
| `0x9E7FE8` | `_THRASH_sync@4` | 6 | 0046CF60_sub_46CF60.c, 004E7B80_sub_4E7B80.c, 004E8920_sub_4E8920.c |
| `0x9E7FEC` | `_THRASH_drawquad@16` | 31 | 00454E60_sub_454E60.c, 00455600_sub_455600.c, 00456000_sub_456000.c |
| `0x9E7FF0` | `_THRASH_flushwindow@0` | 14 | 0046CE10_sub_46CE10.c, 0046CF80_sub_46CF80.c, 004E74B0_sub_4E74B0.c |
| `0x9E7FF4` | `_THRASH_lockwindow@0` | 6 | 0055A580_sub_55A580.c, 00573950_sub_573950.c, 00573B40_sub_573B40.c |
| `0x9E7FF8` | `_THRASH_setvideomode@12` | 6 | 005041C0_sub_5041C0.c, 0051A710_sub_51A710.c, 0055A580_sub_55A580.c |
| `0x9E7FFC` | `_THRASH_unlockwindow@4` | 6 | 0055A580_sub_55A580.c, 00573950_sub_573950.c, 00573B40_sub_573B40.c |

## Notes

- `0x55A580` also checks the descriptor signature (`D3D6/D3D7/3DFX`) and calls
  `setstate(31,104)` + `about()` after loading.
- 33 exports are resolved by retail `nfs4.exe`; the remaining 14 are present
  in driver DLLs but unused by the game (see docs/THRASH_API.md).
