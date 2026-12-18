# Retail vulkana.dll 函数清单与审计状态（附录）

> 本文件由 `tools/research/generate_driver_function_appendix.py` 从 IDA 函数索引
> 自动生成，覆盖 `re/decompiled/vulkana/all/` 中全部函数；
> 人工审计结论与差异见 `docs/DRIVER_AUDIT.md`、`docs/DRIVER_AUDIT_LEDGER.md`。
> 位置/大小来自零售 `vulkana.dll` 分析库（image base 0x10000000）。

## 分类统计

| 类别 | 数量 | 含义 |
|---|---:|---|
| core_driver | 455 | THRASH/Vulkan 驱动逻辑；其中 0 个尚未逐函数深入审计 |
| driver_support | 138 | 容器/缓冲/分配器/运行库辅助（由核心驱动调用） |
| cpp_runtime | 48 | MSVC C++ 运行库代码（异常/字符串/STL 支撑） |
| crt | 863 | MSVC CRT/系统库函数与初始化/静态析构注册 |
| cleanup | 21 | 静态析构/清理 thunk |

## 覆盖说明

- 直接导出：`re/decompiled/vulkana/exports.md` 中 48 个 `_THRASH_*` ABI 导出、
  `NFS4_GetFrameProbeStats` 和 `DllEntryPoint` 均已被 Batch 1 覆盖（地址见正文）。
- `核心驱动`：若 EA 出现在 `DRIVER_AUDIT.md` 或 `DRIVER_AUDIT_LEDGER.md` 中，
  标记为“正文已审/记录”或“Batch1 导出覆盖”；否则明确标为
  “仅索引（待深入）”，不把索引存在当成已深审。
- `driver_support`/`cpp_runtime`/`crt`/`cleanup` 为运行时/编译器支撑代码；
  它们不直接实现 THRASH ABI，但容器/缓冲相关行为随调用者审计。

## 待深入的核心驱动函数分布

| 子系统（按字符串/导出推断） | 函数数 |
|---|---:|

合计待深入：**0** 个；完整清单见下表的状态列。

## 全部函数（按 EA 排序）

| EA | 函数 | 大小 | 类别 | 直接导出 | 子系统/证据 | 审计状态 |
|---|---|---:|---|---|---|---|
| 0x10001000 | sub_10001000 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x10001010 | sub_10001010 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x10001020 | sub_10001020 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x10001030 | sub_10001030 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x10001040 | sub_10001040 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x10001050 | sub_10001050 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x10001060 | sub_10001060 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x10001070 | sub_10001070 | 40 | crt |  | CRT/系统库 — call 0x1004507e, 0x100453eb | 归档（运行时/清理） |
| 0x100010A0 | sub_100010A0 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x100010B0 | sub_100010B0 | 40 | crt |  | CRT/系统库 — call 0x1004507e, 0x100453eb | 归档（运行时/清理） |
| 0x100010E0 | sub_100010E0 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x100010F0 | sub_100010F0 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x10001100 | sub_10001100 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x10001110 | sub_10001110 | 40 | crt |  | CRT/系统库 — call 0x1004507e, 0x100453eb | 归档（运行时/清理） |
| 0x10001140 | sub_10001140 | 40 | crt |  | CRT/系统库 — call 0x1004507e, 0x100453eb | 归档（运行时/清理） |
| 0x10001170 | sub_10001170 | 40 | crt |  | CRT/系统库 — call 0x1004507e, 0x100453eb | 归档（运行时/清理） |
| 0x10001198 | sub_10001198 | 22 | crt |  | CRT/系统库 — call 0x10044392, 0x100453eb | 归档（运行时/清理） |
| 0x100011AE | sub_100011AE | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x100011BA | sub_100011BA | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x100011C6 | sub_100011C6 | 12 | crt |  | CRT/系统库 — call 0x100453eb | 归档（运行时/清理） |
| 0x100011D2 | sub_100011D2 | 22 | crt |  | CRT/系统库 — call 0x10044392, 0x100453eb | 归档（运行时/清理） |
| 0x100011F0 | sub_100011F0 | 44 | crt |  | CRT/系统库 — call 0x100658d0 | 归档（运行时/清理） |
| 0x10001220 | sub_10001220 | 387 | core_driver |  | 补丁/hook — NFS4 patch already active: %s at 0x%08X | 正文已审/记录 |
| 0x100013B0 | sub_100013B0 | 39 | core_driver |  | 未分类驱动辅助 — caller 0x100013e0 | 正文已审/记录 |
| 0x100013E0 | sub_100013E0 | 62 | core_driver |  | 未分类驱动辅助 — call 0x100013b0 | 正文已审/记录 |
| 0x10001420 | sub_10001420 | 238 | core_driver |  | 分辨率/配置 — [RESOLUTION][RESTORE] config index=%u width=%u bpp=%u; lookup %u -> %u (%ux%u). | 正文已审/记录 |
| 0x10001540 | sub_10001540 | 259 | core_driver |  | 未分类驱动辅助 — caller 0x1000a880, 0x1000b540, 0x10010740 | 正文已审/记录 |
| 0x10001650 | sub_10001650 | 213 | core_driver |  | Vulkan/渲染 — vulkan.ini | 正文已审/记录 |
| 0x10001730 | sub_10001730 | 221 | core_driver |  | Vulkan/渲染 — .\vulkan.ini | 正文已审/记录 |
| 0x10001810 | sub_10001810 | 172 | core_driver |  | 未分类驱动辅助 — caller 0x10001fb0 | 正文已审/记录 |
| 0x100018C0 | sub_100018C0 | 526 | core_driver |  | 未分类驱动辅助 — caller 0x10001ad0, 0x10001fb0 | 正文已审/记录 |
| 0x10001AD0 | sub_10001AD0 | 1244 | core_driver |  | 镜头/投影 — [PERF][NFS4_REPLAY_TIMING] window=%.3fs state=%u->%u replayMode=%u->%u pause=%u->%u change | 正文已审/记录 |
| 0x10001FB0 | sub_10001FB0 | 1311 | core_driver |  | 未分类驱动辅助 — call 0x10001810, 0x100018c0, 0x10001ad0 | 正文已审/记录 |
| 0x100024E0 | sub_100024E0 | 29 | core_driver |  | 未分类驱动辅助 — call 0x10001fb0 | 正文已审/记录 |
| 0x10002500 | sub_10002500 | 29 | core_driver |  | 未分类驱动辅助 — call 0x10001fb0 | 正文已审/记录 |
| 0x10002520 | sub_10002520 | 31 | core_driver |  | 未分类驱动辅助 — call 0x10001fb0 | 正文已审/记录 |
| 0x10002540 | sub_10002540 | 86 | core_driver |  | 未分类驱动辅助 — caller 0x100026b0, 0x10002ab0 | 正文已审/记录 |
| 0x100025A0 | sub_100025A0 | 268 | core_driver |  | 未分类驱动辅助 — call 0x100658d0 | 正文已审/记录 |
| 0x100026B0 | sub_100026B0 | 1011 | core_driver |  | 未分类驱动辅助 — call 0x10002540, 0x100658d0 | 正文已审/记录 |
| 0x10002AB0 | sub_10002AB0 | 1119 | core_driver |  | 未分类驱动辅助 — call 0x10002540, 0x10063f90, 0x100658d0 | 正文已审/记录 |
| 0x10002F10 | sub_10002F10 | 1278 | core_driver |  | 镜头/投影 — [PERF][NFS4_CAMERA_TRACE] window=%.3fs source=%u (%.1f/s) ringAdvance=%u ownerReset=%u sou | 正文已审/记录 |
| 0x10003410 | sub_10003410 | 86 | core_driver |  | 未分类驱动辅助 — caller 0x10003960, 0x10003cf0 | 正文已审/记录 |
| 0x100034F0 | sub_100034F0 | 170 | core_driver |  | 未分类驱动辅助 — caller 0x10003960, 0x10003cf0 | 正文已审/记录 |
| 0x100035A0 | sub_100035A0 | 119 | core_driver |  | 未分类驱动辅助 — caller 0x10003960, 0x10003cf0 | 正文已审/记录 |
| 0x10003620 | sub_10003620 | 819 | core_driver |  | 镜头/投影 — [PERF][NFS4_PACING] window=%.3fs pageflipEnterCalls=%u (%.1f/s) pageflipIntervals=%u avg=% | 正文已审/记录 |
| 0x10003960 | sub_10003960 | 904 | core_driver |  | 时基/节奏 — slow | 正文已审/记录 |
| 0x10003CF0 | sub_10003CF0 | 182 | core_driver |  | 未分类驱动辅助 — call 0x10003410, 0x100034f0, 0x100035a0 | 正文已审/记录 |
| 0x10003DB0 | sub_10003DB0 | 175 | core_driver |  | 未分类驱动辅助 — call 0x10063fe0 | 正文已审/记录 |
| 0x10003E60 | sub_10003E60 | 106 | core_driver |  | 未分类驱动辅助 — Performance | 正文已审/记录 |
| 0x10003ED0 | sub_10003ED0 | 217 | core_driver |  | 未分类驱动辅助 — Display | 正文已审/记录 |
| 0x10003FB0 | sub_10003FB0 | 96 | core_driver |  | 未分类驱动辅助 — caller 0x10004190 | 正文已审/记录 |
| 0x10004010 | sub_10004010 | 369 | core_driver |  | 时基/节奏 — kernel32.dll | 正文已审/记录 |
| 0x10004190 | sub_10004190 | 274 | core_driver |  | 时基/节奏 — limited | 正文已审/记录 |
| 0x100042B0 | sub_100042B0 | 366 | core_driver |  | HUD/界面 hook — Display | 正文已审/记录 |
| 0x10004420 | sub_10004420 | 98 | core_driver |  | 未分类驱动辅助 — caller 0x100055f0, 0x10005900, 0x10005e30 | 正文已审/记录 |
| 0x10004490 | sub_10004490 | 214 | core_driver |  | 未分类驱动辅助 — call 0x10049cb0 | 正文已审/记录 |
| 0x10004570 | sub_10004570 | 427 | core_driver |  | 未分类驱动辅助 — call 0x10004490, 0x10049cb0 | 正文已审/记录 |
| 0x10004720 | sub_10004720 | 187 | core_driver |  | HUD/界面 hook — [HUD][TACH] Native needle protection restore failed (%lu). | 正文已审/记录 |
| 0x100047E0 | sub_100047E0 | 844 | core_driver |  | HUD/界面 hook — [HUD][TACH] Native needle signature mismatch; reflow skipped. | 正文已审/记录 |
| 0x10004B30 | sub_10004B30 | 635 | core_driver |  | HUD/界面 hook — [HUD][SPEEDOMETER] Protection restore failed (%lu). | 正文已审/记录 |
| 0x10004DB0 | sub_10004DB0 | 361 | core_driver |  | HUD/界面 hook — [HUD][EVENT_TEXT] Protection change failed (%lu). | 正文已审/记录 |
| 0x10004F30 | sub_10004F30 | 1727 | core_driver |  | HUD/界面 hook — [HUD][FONT_4X3] logical=%ux%u scale=%.6f. | 正文已审/记录 |
| 0x100055F0 | sub_100055F0 | 458 | core_driver |  | 未分类驱动辅助 — call 0x10004420, 0x10045be0 | 正文已审/记录 |
| 0x100057C0 | sub_100057C0 | 158 | core_driver |  | 输入 — [INPUT][DINPUT] args=%08X,%08X,%08X,%08X,%08X,%08X. | 正文已审/记录 |
| 0x10005860 | sub_10005860 | 157 | core_driver |  | 输入 — [INPUT] DirectInput mouse callback hooked at 0x%08X. | 正文已审/记录 |
| 0x10005900 | sub_10005900 | 1069 | core_driver |  | 输入 — native | 正文已审/记录 |
| 0x10005D30 | sub_10005D30 | 249 | core_driver |  | 输入 — [INPUT] DirectInput GetDeviceData hook installed at 0x%08X. | 正文已审/记录 |
| 0x10005E30 | sub_10005E30 | 1016 | core_driver |  | 输入 — draw-state | 正文已审/记录 |
| 0x10006230 | sub_10006230 | 737 | core_driver |  | 输入 — [INPUT] Race mouse map: physical=%ux%u HUD=%d,%d %ux%u logical=%ux%u. | 正文已审/记录 |
| 0x10006520 | sub_10006520 | 21 | core_driver |  | 未分类驱动辅助 — call 0x10006230 | 正文已审/记录 |
| 0x10006540 | sub_10006540 | 103 | core_driver |  | 输入 — [INPUT] Native WM mouse callback observed; race=%u frontend=%u. | 正文已审/记录 |
| 0x100065B0 | sub_100065B0 | 796 | core_driver |  | 输入 — [INPUT] Race cursor warp: logical=%ux%u HUD=%d,%d %ux%u physical=%ux%u. | 正文已审/记录 |
| 0x100068D0 | sub_100068D0 | 675 | core_driver |  | 镜头/投影 — [DISPLAY] Race FOV after camera setup: %ux%u delta=%.6f H=%d%% scale=%.6f V=%d%% scale=%.6 | 正文已审/记录 |
| 0x10006B80 | sub_10006B80 | 171 | core_driver |  | 未分类驱动辅助 — caller 0x10019ec0 | 正文已审/记录 |
| 0x10006C30 | sub_10006C30 | 159 | core_driver |  | 未分类驱动辅助 — call 0x10004420 | 正文已审/记录 |
| 0x10006CD0 | sub_10006CD0 | 243 | core_driver |  | 未分类驱动辅助 — [DISPLAY][CACHE_POST] proj=%.6f,%.6f base=%.6f,%.6f aux=%.6f,%.6f. | 正文已审/记录 |
| 0x10006DD0 | sub_10006DD0 | 358 | core_driver |  | 镜头/投影 — [DISPLAY][CAMERA_PROJECTION] caller=0x%08X mode=%u slot=%u primary=0x%08X type=%u override | 正文已审/记录 |
| 0x10006F40 | sub_10006F40 | 345 | core_driver |  | 镜头/投影 — [DISPLAY] Lens projection normalized: type=%u H=%.6f->%.6f V=%.6f. | 正文已审/记录 |
| 0x100070A0 | sub_100070A0 | 445 | core_driver |  | 镜头/投影 — [DISPLAY][PROJECTION_POST] caller=0x%08X type=%u slot=%u lens=%.6f ctx=%.6f,%.6f,%.6f proj | 正文已审/记录 |
| 0x10007260 | sub_10007260 | 563 | core_driver |  | 镜头/投影 — [DISPLAY] Race camera lens: %ux%u slot=%u camera=0x%08X native=%.6f multiplier=%.6f. | 正文已审/记录 |
| 0x100074A0 | sub_100074A0 | 144 | core_driver |  | 未分类驱动辅助 — caller 0x10019da0 | 正文已审/记录 |
| 0x10007530 | sub_10007530 | 522 | core_driver |  | 镜头/投影 — [DISPLAY] Universal race projection FOV: %ux%u base=%u native=%u target=%u. | 正文已审/记录 |
| 0x10007740 | sub_10007740 | 384 | core_driver |  | 时基/节奏 — NFS4 phase gate disabled: QPC frequency unavailable. | 正文已审/记录 |
| 0x100078C0 | sub_100078C0 | 308 | core_driver |  | 未分类驱动辅助 — call 0x10063fe0 | 正文已审/记录 |
| 0x10007A00 | sub_10007A00 | 98 | core_driver |  | 未分类驱动辅助 — caller 0x10007a70, 0x10007d00, 0x1001b4a0 | 正文已审/记录 |
| 0x10007A70 | sub_10007A70 | 650 | core_driver |  | 未分类驱动辅助 — call 0x10007a00, 0x10045ba0, 0x10063fe0 | 正文已审/记录 |
| 0x10007D00 | sub_10007D00 | 723 | core_driver |  | 时基/节奏 — [PERF][MODE1_PACING] frontend=%u loading=%u loadingFrame=%u raceWorld=%u mode=%u. | 正文已审/记录 |
| 0x10007FF0 | sub_10007FF0 | 3381 | core_driver |  | 镜头/投影 — [PERF][NFS4_CENTRAL_POSE] window=%.3fs samples=%u (%.1f/s) interpolated=%u extrapolated=%u | 正文已审/记录 |
| 0x10008D30 | sub_10008D30 | 118 | core_driver |  | 未分类驱动辅助 — call 0x10003db0 | 正文已审/记录 |
| 0x10008DB0 | sub_10008DB0 | 141 | core_driver |  | 未分类驱动辅助 — caller 0x1001a880 | 正文已审/记录 |
| 0x10008E80 | sub_10008E80 | 166 | core_driver |  | 未分类驱动辅助 — caller 0x10009060, 0x1000da90, 0x1000f650 | 正文已审/记录 |
| 0x10008F30 | sub_10008F30 | 79 | core_driver |  | 未分类驱动辅助 — caller 0x100095a0 | 正文已审/记录 |
| 0x10008F80 | sub_10008F80 | 36 | core_driver |  | 未分类驱动辅助 — caller 0x10009060 | 正文已审/记录 |
| 0x10008FB0 | sub_10008FB0 | 134 | core_driver |  | 未分类驱动辅助 — caller 0x10009040 | 正文已审/记录 |
| 0x10009040 | sub_10009040 | 25 | core_driver |  | 未分类驱动辅助 — call 0x10008fb0 | 正文已审/记录 |
| 0x10009060 | sub_10009060 | 1132 | core_driver |  | 未分类驱动辅助 — call 0x10008e80, 0x10008f80, 0x10009820 | 正文已审/记录 |
| 0x100094D0 | sub_100094D0 | 208 | core_driver |  | 未分类驱动辅助 — caller 0x1000da90, 0x10018da0 | 正文已审/记录 |
| 0x100095A0 | sub_100095A0 | 15 | core_driver |  | 未分类驱动辅助 — call 0x10008f30 | 正文已审/记录 |
| 0x100095D0 | sub_100095D0 | 166 | core_driver |  | 未分类驱动辅助 — caller 0x1000da90, 0x10018da0 | 正文已审/记录 |
| 0x10009680 | sub_10009680 | 229 | core_driver |  | 未分类驱动辅助 — caller 0x1000da90, 0x1000eb60 | 正文已审/记录 |
| 0x10009770 | sub_10009770 | 166 | core_driver |  | 未分类驱动辅助 — caller 0x10018da0 | 正文已审/记录 |
| 0x10009820 | sub_10009820 | 166 | core_driver |  | 未分类驱动辅助 — caller 0x10009060, 0x1000cf10, 0x1000da90 | 正文已审/记录 |
| 0x100098D0 | sub_100098D0 | 332 | core_driver |  | 未分类驱动辅助 — call 0x10049cb0 | 正文已审/记录 |
| 0x10009A20 | sub_10009A20 | 249 | core_driver |  | 未分类驱动辅助 — call 0x10049cb0 | 正文已审/记录 |
| 0x10009B20 | sub_10009B20 | 166 | core_driver |  | 未分类驱动辅助 — caller 0x10014770, 0x10014860, 0x10015240 | 正文已审/记录 |
| 0x10009BD0 | sub_10009BD0 | 1495 | core_driver |  | 未分类驱动辅助 — call 0x100470c0 | 正文已审/记录 |
| 0x1000A1B0 | sub_1000A1B0 | 197 | core_driver |  | 未分类驱动辅助 — caller 0x1001a150 | 正文已审/记录 |
| 0x1000A280 | sub_1000A280 | 157 | core_driver |  | 未分类驱动辅助 — caller 0x1000a320, 0x1000c000 | 正文已审/记录 |
| 0x1000A320 | sub_1000A320 | 1368 | core_driver |  | 镜头/投影 — [PERF][NFS4_CADENCE_REBASE] camera/vehicle history rebased without resume extrapolation. | 正文已审/记录 |
| 0x1000A880 | sub_1000A880 | 471 | core_driver |  | 未分类驱动辅助 — call 0x10001540, 0x10045ba0, 0x10063fe0 | 正文已审/记录 |
| 0x1000AA60 | sub_1000AA60 | 320 | core_driver |  | 未分类驱动辅助 — call 0x10046b30, 0x10049cb0 | 正文已审/记录 |
| 0x1000ABA0 | sub_1000ABA0 | 251 | core_driver |  | 未分类驱动辅助 — call 0x1000aa60 | 正文已审/记录 |
| 0x1000ACA0 | sub_1000ACA0 | 82 | core_driver |  | 未分类驱动辅助 — caller 0x1000c000, 0x1000da90 | 正文已审/记录 |
| 0x1000AD00 | sub_1000AD00 | 154 | core_driver |  | 未分类驱动辅助 — call 0x10063fe0 | 正文已审/记录 |
| 0x1000ADB0 | sub_1000ADB0 | 830 | core_driver |  | 时基/节奏 — [PERF][NFS4_CLOCK_BOUNDARY] simulation callback gap=%llu ms; visual timestamps queued for  | 正文已审/记录 |
| 0x1000B0F0 | sub_1000B0F0 | 39 | core_driver |  | 未分类驱动辅助 — caller 0x10018da0 | 正文已审/记录 |
| 0x1000B120 | sub_1000B120 | 39 | core_driver |  | 未分类驱动辅助 — caller 0x10018da0 | 正文已审/记录 |
| 0x1000B150 | sub_1000B150 | 998 | core_driver |  | 未分类驱动辅助 — call 0x10045ba0, 0x10049c30, 0x10063f90 | 正文已审/记录 |
| 0x1000B540 | sub_1000B540 | 326 | core_driver |  | 未分类驱动辅助 — call 0x10001540, 0x1000b150 | 正文已审/记录 |
| 0x1000B690 | sub_1000B690 | 226 | core_driver |  | 未分类驱动辅助 — call 0x1000b150, 0x1000b540 | 正文已审/记录 |
| 0x1000B780 | sub_1000B780 | 42 | core_driver |  | 未分类驱动辅助 — caller 0x1000b910, 0x1000c000, 0x1000da90 | 正文已审/记录 |
| 0x1000B7B0 | sub_1000B7B0 | 196 | core_driver |  | 未分类驱动辅助 — caller 0x10014210, 0x10018da0 | 正文已审/记录 |
| 0x1000B880 | sub_1000B880 | 129 | core_driver |  | 未分类驱动辅助 — caller 0x1000b910, 0x1000c000 | 正文已审/记录 |
| 0x1000B910 | sub_1000B910 | 1773 | core_driver |  | 未分类驱动辅助 — call 0x1000b780, 0x1000b880, 0x100470c0 | 正文已审/记录 |
| 0x1000C000 | sub_1000C000 | 1482 | core_driver |  | 未分类驱动辅助 — call 0x1000a280, 0x1000aca0, 0x1000b780 | 正文已审/记录 |
| 0x1000C5D0 | sub_1000C5D0 | 67 | core_driver |  | 未分类驱动辅助 — caller 0x10014210, 0x10018da0 | 正文已审/记录 |
| 0x1000C620 | sub_1000C620 | 949 | core_driver |  | 未分类驱动辅助 — call 0x100470c0 | 正文已审/记录 |
| 0x1000C9E0 | sub_1000C9E0 | 266 | core_driver |  | 未分类驱动辅助 — caller 0x1000da90, 0x1000f650, 0x10018990 | 正文已审/记录 |
| 0x1000CAF0 | sub_1000CAF0 | 85 | core_driver |  | 未分类驱动辅助 — call 0x100470c0 | 正文已审/记录 |
| 0x1000CB50 | sub_1000CB50 | 952 | core_driver |  | 未分类驱动辅助 — call 0x1000caf0, 0x10046b30 | 正文已审/记录 |
| 0x1000CF10 | sub_1000CF10 | 2935 | core_driver |  | 未分类驱动辅助 — call 0x10009820, 0x10009a20, 0x1000aa60 | 正文已审/记录 |
| 0x1000DA90 | sub_1000DA90 | 4293 | core_driver |  | 未分类驱动辅助 — call 0x100024e0, 0x10002500, 0x100026b0 | 正文已审/记录 |
| 0x1000EB60 | sub_1000EB60 | 2790 | core_driver |  | 未分类驱动辅助 — call 0x10009680, 0x10009820, 0x1000b910 | 正文已审/记录 |
| 0x1000F650 | sub_1000F650 | 418 | core_driver |  | 未分类驱动辅助 — call 0x10008e80, 0x1000c9e0, 0x1000eb60 | 正文已审/记录 |
| 0x1000F800 | sub_1000F800 | 16 | core_driver |  | 未分类驱动辅助 — call 0x1000f650 | 正文已审/记录 |
| 0x1000F810 | sub_1000F810 | 419 | core_driver |  | 未分类驱动辅助 — call 0x10063f90 | 正文已审/记录 |
| 0x1000F9C0 | sub_1000F9C0 | 224 | core_driver |  | 未分类驱动辅助 — call 0x1000f810, 0x10063f90 | 正文已审/记录 |
| 0x1000FAA0 | sub_1000FAA0 | 158 | core_driver |  | 未分类驱动辅助 — call 0x100011f0 | 正文已审/记录 |
| 0x1000FB40 | sub_1000FB40 | 544 | core_driver |  | 未分类驱动辅助 — call 0x100011f0 | 正文已审/记录 |
| 0x1000FD60 | sub_1000FD60 | 995 | core_driver |  | 未分类驱动辅助 — call 0x100011f0 | 正文已审/记录 |
| 0x10010150 | sub_10010150 | 476 | core_driver |  | 未分类驱动辅助 — call 0x10063f90 | 正文已审/记录 |
| 0x10010330 | sub_10010330 | 452 | core_driver |  | 未分类驱动辅助 — call 0x1000fd60, 0x10010150 | 正文已审/记录 |
| 0x10010500 | sub_10010500 | 566 | core_driver |  | 未分类驱动辅助 — call 0x1000fd60, 0x10049cb0, 0x10063f90 | 正文已审/记录 |
| 0x10010740 | sub_10010740 | 70 | core_driver |  | 未分类驱动辅助 — call 0x10001540, 0x10063fe0 | 正文已审/记录 |
| 0x10010790 | sub_10010790 | 1636 | core_driver |  | 未分类驱动辅助 — call 0x1000b780, 0x1000fd60, 0x10010150 | 正文已审/记录 |
| 0x10010E00 | sub_10010E00 | 751 | core_driver |  | 未分类驱动辅助 — call 0x1000b780, 0x10010150, 0x10044e70 | 正文已审/记录 |
| 0x100110F0 | sub_100110F0 | 57 | core_driver |  | 未分类驱动辅助 — caller 0x10011130, 0x10012640 | 正文已审/记录 |
| 0x10011130 | sub_10011130 | 2930 | core_driver |  | 未分类驱动辅助 — call 0x1000b780, 0x1000fd60, 0x10010150 | 正文已审/记录 |
| 0x10011CB0 | sub_10011CB0 | 777 | core_driver |  | 未分类驱动辅助 — call 0x1000fd60, 0x10010150, 0x10010740 | 正文已审/记录 |
| 0x10011FC0 | sub_10011FC0 | 102 | core_driver |  | 未分类驱动辅助 — caller 0x10014210, 0x10018da0 | 正文已审/记录 |
| 0x10012030 | sub_10012030 | 589 | core_driver |  | 未分类驱动辅助 — call 0x10044e70, 0x100470c0, 0x10049cb0 | 正文已审/记录 |
| 0x10012280 | NFS4_GetFrameProbeStats | 196 | core_driver | NFS4_GetFrameProbeStats | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x10012350 | sub_10012350 | 466 | core_driver |  | 未分类驱动辅助 — call 0x10046b30, 0x10049cb0 | 正文已审/记录 |
| 0x10012530 | sub_10012530 | 272 | core_driver |  | 未分类驱动辅助 — call 0x10010150, 0x10049cb0 | 正文已审/记录 |
| 0x10012640 | sub_10012640 | 1734 | core_driver |  | 未分类驱动辅助 — call 0x1000b780, 0x1000faa0, 0x10010150 | 正文已审/记录 |
| 0x10012D10 | sub_10012D10 | 879 | core_driver |  | 未分类驱动辅助 — call 0x10010150, 0x10049cb0 | 正文已审/记录 |
| 0x10013080 | sub_10013080 | 1238 | core_driver |  | 未分类驱动辅助 — call 0x10001540, 0x1000caf0, 0x10011cb0 | 正文已审/记录 |
| 0x10013560 | sub_10013560 | 3238 | core_driver |  | 未分类驱动辅助 — call 0x1000cb50, 0x10010330, 0x10010740 | 正文已审/记录 |
| 0x10014210 | sub_10014210 | 1362 | core_driver |  | 未分类驱动辅助 — call 0x10008e80, 0x1000b7b0, 0x1000c5d0 | 正文已审/记录 |
| 0x10014770 | sub_10014770 | 229 | core_driver |  | 未分类驱动辅助 — call 0x10009b20 | 正文已审/记录 |
| 0x10014860 | sub_10014860 | 735 | core_driver |  | 未分类驱动辅助 — call 0x10009820, 0x10009b20, 0x1000b780 | 正文已审/记录 |
| 0x10014B40 | sub_10014B40 | 751 | core_driver |  | 未分类驱动辅助 — call 0x10009820, 0x1000b540, 0x1000b780 | 正文已审/记录 |
| 0x10014E30 | sub_10014E30 | 99 | core_driver |  | 未分类驱动辅助 — caller 0x10015350 | 正文已审/记录 |
| 0x10014EA0 | sub_10014EA0 | 332 | core_driver |  | 未分类驱动辅助 — call 0x10049cb0 | 正文已审/记录 |
| 0x10015020 | sub_10015020 | 539 | core_driver |  | 未分类驱动辅助 — call 0x10009820, 0x1000b540, 0x1000b780 | 正文已审/记录 |
| 0x10015240 | sub_10015240 | 265 | core_driver |  | 未分类驱动辅助 — call 0x10009b20 | 正文已审/记录 |
| 0x10015350 | sub_10015350 | 72 | core_driver |  | 未分类驱动辅助 — call 0x10014b40, 0x10014e30, 0x10015020 | 正文已审/记录 |
| 0x100153A0 | sub_100153A0 | 1367 | core_driver |  | 未分类驱动辅助 — call 0x10049cb0 | 正文已审/记录 |
| 0x10015900 | sub_10015900 | 724 | core_driver |  | 未分类驱动辅助 — call 0x10049cb0 | 正文已审/记录 |
| 0x10015BE0 | sub_10015BE0 | 97 | core_driver |  | 未分类驱动辅助 — caller 0x10015c50, 0x10016030, 0x10016180 | 正文已审/记录 |
| 0x10015C50 | sub_10015C50 | 979 | core_driver |  | 未分类驱动辅助 — call 0x10009820, 0x1000b780, 0x1000fb40 | 正文已审/记录 |
| 0x10016030 | sub_10016030 | 298 | core_driver |  | 未分类驱动辅助 — call 0x10015be0, 0x10015c50, 0x10044e70 | 正文已审/记录 |
| 0x10016160 | sub_10016160 | 25 | core_driver |  | 未分类驱动辅助 — call 0x10016030 | 正文已审/记录 |
| 0x10016180 | sub_10016180 | 266 | core_driver |  | 未分类驱动辅助 — call 0x10015be0, 0x10015c50 | 正文已审/记录 |
| 0x10016290 | sub_10016290 | 315 | core_driver |  | 未分类驱动辅助 — call 0x1000b780, 0x10015be0 | 正文已审/记录 |
| 0x100163D0 | sub_100163D0 | 25 | core_driver |  | 未分类驱动辅助 — call 0x10016180 | 正文已审/记录 |
| 0x100163F0 | sub_100163F0 | 33 | core_driver |  | 未分类驱动辅助 — call 0x10016290 | 正文已审/记录 |
| 0x10016420 | sub_10016420 | 43 | core_driver |  | 未分类驱动辅助 — caller 0x100164e0, 0x100169b0 | 正文已审/记录 |
| 0x10016450 | sub_10016450 | 136 | core_driver |  | 未分类驱动辅助 — call 0x100470c0 | 正文已审/记录 |
| 0x100164E0 | sub_100164E0 | 395 | core_driver |  | 未分类驱动辅助 — call 0x10016420, 0x100470c0 | 正文已审/记录 |
| 0x10016670 | sub_10016670 | 831 | core_driver |  | 未分类驱动辅助 — call 0x10046b30, 0x100470c0, 0x10049cb0 | 正文已审/记录 |
| 0x100169B0 | sub_100169B0 | 459 | core_driver |  | 未分类驱动辅助 — call 0x10010150, 0x10010740, 0x10015be0 | 正文已审/记录 |
| 0x10016B80 | sub_10016B80 | 20 | core_driver |  | 未分类驱动辅助 — call 0x10016450 | 正文已审/记录 |
| 0x10016BA0 | sub_10016BA0 | 26 | core_driver |  | 未分类驱动辅助 — call 0x100164e0 | 正文已审/记录 |
| 0x10016BF0 | sub_10016BF0 | 404 | core_driver |  | 未分类驱动辅助 — call 0x100470c0 | 正文已审/记录 |
| 0x10016D90 | sub_10016D90 | 385 | core_driver |  | 未分类驱动辅助 — caller 0x10017280 | 正文已审/记录 |
| 0x10016F20 | sub_10016F20 | 673 | core_driver |  | 未分类驱动辅助 — call 0x10044e70, 0x10049cb0, 0x10063f90 | 正文已审/记录 |
| 0x100171D0 | sub_100171D0 | 167 | core_driver |  | 未分类驱动辅助 — call 0x10010740, 0x10015be0, 0x10016f20 | 正文已审/记录 |
| 0x10017280 | sub_10017280 | 25 | core_driver |  | 未分类驱动辅助 — call 0x10016d90 | 正文已审/记录 |
| 0x100172A0 | sub_100172A0 | 25 | core_driver |  | 未分类驱动辅助 — call 0x100171d0 | 正文已审/记录 |
| 0x100172C0 | sub_100172C0 | 258 | core_driver |  | 未分类驱动辅助 — call 0x10015be0, 0x10015c50 | 正文已审/记录 |
| 0x100173D0 | sub_100173D0 | 24 | core_driver |  | 未分类驱动辅助 — call 0x100172c0 | 正文已审/记录 |
| 0x100173F0 | sub_100173F0 | 8 | core_driver |  | 未分类驱动辅助 — caller 0x10017400 | 正文已审/记录 |
| 0x10017400 | sub_10017400 | 541 | core_driver |  | 未分类驱动辅助 — call 0x10015be0, 0x10015c50, 0x100173f0 | 正文已审/记录 |
| 0x10017620 | sub_10017620 | 158 | core_driver |  | 未分类驱动辅助 — call 0x10015be0, 0x10017400 | 正文已审/记录 |
| 0x100176C0 | sub_100176C0 | 49 | core_driver |  | 未分类驱动辅助 — call 0x10017620 | 正文已审/记录 |
| 0x10017700 | sub_10017700 | 8 | core_driver |  | 未分类驱动辅助 — caller 0x10017710 | 正文已审/记录 |
| 0x10017710 | sub_10017710 | 201 | core_driver |  | 未分类驱动辅助 — call 0x10017700, 0x10044e70, 0x10049cb0 | 正文已审/记录 |
| 0x100177E0 | sub_100177E0 | 373 | core_driver |  | 未分类驱动辅助 — call 0x10015900, 0x10015be0, 0x10015c50 | 正文已审/记录 |
| 0x10017960 | sub_10017960 | 27 | core_driver |  | 未分类驱动辅助 — call 0x100177e0 | 正文已审/记录 |
| 0x10017980 | sub_10017980 | 69 | core_driver |  | 未分类驱动辅助 — caller 0x1001e230, 0x1001ffb0 | 正文已审/记录 |
| 0x100179D0 | sub_100179D0 | 225 | core_driver |  | 镜头/投影 — [GRAPHICS][PERSPECTIVE] config=%u; texture correction=%u. | 正文已审/记录 |
| 0x10017AC0 | sub_10017AC0 | 197 | core_driver |  | 窗口/呈现 — an extra present image | 正文已审/记录 |
| 0x10017B90 | sub_10017B90 | 572 | core_driver |  | 镜头/投影 — [LENS_FLARE][GATE %u/24] caps=0x%08X hwEligible=%u lightColor=0x%08X sourceDefined=%u cont | 正文已审/记录 |
| 0x10017DD0 | sub_10017DD0 | 234 | core_driver |  | 未分类驱动辅助 — call 0x10017eba | 正文已审/记录 |
| 0x10017EBA | sub_10017EBA | 104 | core_driver |  | 镜头/投影 — [LENS_FLARE][NATIVE_INPUT %u/24] radius=%g rhw=%g scale=%g center=(%g,%g) projection=(%g,% | 正文已审/记录 |
| 0x10017F40 | sub_10017F40 | 460 | core_driver |  | 镜头/投影 — [LENS_FLARE][NATIVE_PACKET %u/48] packet=0x%08X type=0x%04X tex=0x%08X v1=(%g,%g) v2=(%g,% | 正文已审/记录 |
| 0x100181D0 | sub_100181D0 | 170 | core_driver |  | 未分类驱动辅助 — caller 0x10018990 | 正文已审/记录 |
| 0x10018280 | sub_10018280 | 13 | core_driver |  | 未分类驱动辅助 — caller 0x10018990 | 正文已审/记录 |
| 0x10018290 | sub_10018290 | 776 | core_driver |  | 未分类驱动辅助 — call 0x1000fb40, 0x10044e70, 0x10046b30 | 正文已审/记录 |
| 0x100185A0 | sub_100185A0 | 415 | core_driver |  | 未分类驱动辅助 — call 0x10018290 | 正文已审/记录 |
| 0x10018740 | sub_10018740 | 17 | core_driver |  | 未分类驱动辅助 — caller 0x10018760 | 正文已审/记录 |
| 0x10018760 | sub_10018760 | 558 | core_driver |  | 未分类驱动辅助 — call 0x10008e80, 0x1000b780, 0x10010330 | 正文已审/记录 |
| 0x10018990 | sub_10018990 | 1035 | core_driver |  | 未分类驱动辅助 — call 0x100025a0, 0x10002ab0, 0x10008e80 | 正文已审/记录 |
| 0x10018DA0 | sub_10018DA0 | 3716 | core_driver |  | 镜头/投影 — [PERF][NFS4_CAMERA_TRANSITION] bridged type=%d -> type=%d | 正文已审/记录 |
| 0x10019C30 | sub_10019C30 | 136 | core_driver |  | 未分类驱动辅助 — call 0x10009bd0, 0x10018da0 | 正文已审/记录 |
| 0x10019CC0 | sub_10019CC0 | 142 | core_driver |  | 未分类驱动辅助 — caller 0x10019d60 | 正文已审/记录 |
| 0x10019D50 | sub_10019D50 | 11 | core_driver |  | 未分类驱动辅助 — call 0x10004420 | 正文已审/记录 |
| 0x10019D60 | sub_10019D60 | 52 | core_driver |  | 未分类驱动辅助 — call 0x10014210, 0x10019c30, 0x10019cc0 | 正文已审/记录 |
| 0x10019DA0 | sub_10019DA0 | 86 | core_driver |  | 未分类驱动辅助 — call 0x100068d0, 0x10006dd0, 0x10006f40 | 正文已审/记录 |
| 0x10019E00 | sub_10019E00 | 26 | core_driver |  | 未分类驱动辅助 — call 0x10007530 | 正文已审/记录 |
| 0x10019E20 | sub_10019E20 | 29 | core_driver |  | 未分类驱动辅助 — call 0x10006c30, 0x10006cd0 | 正文已审/记录 |
| 0x10019E40 | sub_10019E40 | 14 | core_driver |  | 未分类驱动辅助 — call 0x1002a930 | 正文已审/记录 |
| 0x10019E90 | sub_10019E90 | 34 | core_driver |  | 未分类驱动辅助 — call 0x10006520, 0x10006540 | 正文已审/记录 |
| 0x10019EC0 | sub_10019EC0 | 26 | core_driver |  | 未分类驱动辅助 — call 0x10006b80, 0x10014770, 0x10019e40 | 正文已审/记录 |
| 0x10019EE0 | sub_10019EE0 | 314 | core_driver |  | 未分类驱动辅助 — caller 0x1001b4a0 | 正文已审/记录 |
| 0x1001A020 | sub_1001A020 | 301 | core_driver |  | 未分类驱动辅助 — caller 0x1001a150 | 正文已审/记录 |
| 0x1001A150 | sub_1001A150 | 1411 | core_driver |  | 时基/节奏 — pause-flag | 正文已审/记录 |
| 0x1001A6E0 | sub_1001A6E0 | 81 | core_driver |  | 未分类驱动辅助 — call 0x1001a150 | 正文已审/记录 |
| 0x1001A740 | sub_1001A740 | 31 | core_driver |  | 未分类驱动辅助 — call 0x1001a6e0 | 正文已审/记录 |
| 0x1001A760 | sub_1001A760 | 222 | core_driver |  | 未分类驱动辅助 | 正文已审/记录 |
| 0x1001A860 | sub_1001A860 | 22 | core_driver |  | 未分类驱动辅助 — call 0x1000adb0 | 正文已审/记录 |
| 0x1001A880 | sub_1001A880 | 31 | core_driver |  | 未分类驱动辅助 — call 0x10008db0 | 正文已审/记录 |
| 0x1001A8C0 | sub_1001A8C0 | 320 | core_driver |  | 输入 — NFS4 race mouse hook skipped: 0x%08X is not CALL. | 正文已审/记录 |
| 0x1001AA00 | sub_1001AA00 | 244 | core_driver |  | 输入 — NFS4 race cursor warp hook installed. | 正文已审/记录 |
| 0x1001AB00 | sub_1001AB00 | 109 | core_driver |  | 补丁/hook — restore visual transforms after scene | 正文已审/记录 |
| 0x1001AB70 | sub_1001AB70 | 135 | core_driver |  | 未分类驱动辅助 — caller 0x1001afb0, 0x1001b0a0 | 正文已审/记录 |
| 0x1001AC00 | sub_1001AC00 | 135 | core_driver |  | 未分类驱动辅助 — caller 0x1001aec0 | 正文已审/记录 |
| 0x1001AC90 | sub_1001AC90 | 477 | core_driver |  | 未分类驱动辅助 — call 0x10047220 | 正文已审/记录 |
| 0x1001AEC0 | sub_1001AEC0 | 177 | core_driver |  | 未分类驱动辅助 — call 0x1001ac00, 0x1001ac90 | 正文已审/记录 |
| 0x1001AF80 | sub_1001AF80 | 40 | core_driver |  | 未分类驱动辅助 — call 0x1001aec0 | 正文已审/记录 |
| 0x1001AFB0 | sub_1001AFB0 | 185 | core_driver |  | 未分类驱动辅助 — call 0x1001ab70 | 正文已审/记录 |
| 0x1001B070 | sub_1001B070 | 34 | core_driver |  | 未分类驱动辅助 — call 0x1001afb0 | 正文已审/记录 |
| 0x1001B0A0 | sub_1001B0A0 | 161 | core_driver |  | 未分类驱动辅助 — call 0x1001ab70 | 正文已审/记录 |
| 0x1001B170 | sub_1001B170 | 163 | core_driver |  | 未分类驱动辅助 — caller 0x1001b220 | 正文已审/记录 |
| 0x1001B220 | sub_1001B220 | 416 | core_driver |  | Vulkan/渲染 — headlight render pose | 正文已审/记录 |
| 0x1001B3C0 | sub_1001B3C0 | 99 | core_driver |  | 镜头/投影 — advanced graphics Perspective/Lens Flare availability | 正文已审/记录 |
| 0x1001B430 | sub_1001B430 | 103 | core_driver |  | 镜头/投影 — GRAPH_PERSP availability callback | 正文已审/记录 |
| 0x1001B4A0 | sub_1001B4A0 | 9399 | core_driver |  | MAD/影片 — FixedCarLOD | 正文已审/记录 |
| 0x1001D960 | sub_1001D960 | 702 | core_driver |  | 分辨率/配置 — Patched NFS4 menu dropdown 4:3 aspect check at 0x%p | 正文已审/记录 |
| 0x1001DC20 | sub_1001DC20 | 397 | core_driver |  | 未分类驱动辅助 — nfs4.exe | 正文已审/记录 |
| 0x1001DDB0 | _THRASH_about@0 | 561 | core_driver | _THRASH_about@0 | THRASH ABI 导出 — [DISPLAY][FRONTEND_ADVERTISED] mode=1 engineCanvas=%ux%u; other mode entries unchanged. | Batch1 导出覆盖 |
| 0x1001DFF0 | sub_1001DFF0 | 169 | core_driver |  | 未分类驱动辅助 — caller 0x1001e0a0, 0x1001e230, 0x1001ffb0 | 正文已审/记录 |
| 0x1001E0A0 | sub_1001E0A0 | 107 | core_driver |  | 未分类驱动辅助 — call 0x1001dff0 | 正文已审/记录 |
| 0x1001E110 | sub_1001E110 | 282 | core_driver |  | 未分类驱动辅助 — caller 0x1001e230 | 正文已审/记录 |
| 0x1001E230 | _THRASH_clearwindow@0 | 772 | core_driver | _THRASH_clearwindow@0 | THRASH ABI 导出 — [LIFECYCLE][POST_RESTORE %u/%u] %s | Batch1 导出覆盖 |
| 0x1001E540 | _THRASH_clip@16 | 76 | core_driver | _THRASH_clip@16 | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x1001E590 | _THRASH_createwindow@16 | 30 | core_driver | _THRASH_createwindow@16 | THRASH ABI 导出 — Called createwindow | Batch1 导出覆盖 |
| 0x1001E5B0 | _THRASH_destroywindow@4 | 30 | core_driver | _THRASH_destroywindow@4 | THRASH ABI 导出 — Called destroywindow | Batch1 导出覆盖 |
| 0x1001E5D0 | _THRASH_drawline@8 | 36 | core_driver | _THRASH_drawline@8 | THRASH ABI 导出 — call 0x100381e0 | Batch1 导出覆盖 |
| 0x1001E600 | _THRASH_drawlinemesh@12 | 32 | core_driver | _THRASH_drawlinemesh@12 | THRASH ABI 导出 — call 0x10039100 | Batch1 导出覆盖 |
| 0x1001E620 | _THRASH_drawlinestrip@8 | 28 | core_driver | _THRASH_drawlinestrip@8 | THRASH ABI 导出 — call 0x10039060 | Batch1 导出覆盖 |
| 0x1001E640 | _THRASH_drawpoint@4 | 30 | core_driver | _THRASH_drawpoint@4 | THRASH ABI 导出 — Called drawpoint | Batch1 导出覆盖 |
| 0x1001E660 | _THRASH_drawpointmesh@12 | 30 | core_driver | _THRASH_drawpointmesh@12 | THRASH ABI 导出 — Called drawpointmesh | Batch1 导出覆盖 |
| 0x1001E680 | _THRASH_drawpointstrip@8 | 30 | core_driver | _THRASH_drawpointstrip@8 | THRASH ABI 导出 — Called drawpointstrip | Batch1 导出覆盖 |
| 0x1001E6A0 | _THRASH_drawquad@16 | 65 | core_driver | _THRASH_drawquad@16 | THRASH ABI 导出 — call 0x1003b640 | Batch1 导出覆盖 |
| 0x1001E6F0 | _THRASH_drawquadmesh@12 | 493 | core_driver | _THRASH_drawquadmesh@12 | THRASH ABI 导出 — call 0x10034f40, 0x1003a500, 0x1003b640 | Batch1 导出覆盖 |
| 0x1001E8E0 | _THRASH_drawsprite@8 | 322 | core_driver | _THRASH_drawsprite@8 | THRASH ABI 导出 — [SPRITE][EXPAND %u/12] first=(%.1f,%.1f,z=%g,rhw=%g) opposite=(%.1f,%.1f,z=%g,rhw=%g) rawA | Batch1 导出覆盖 |
| 0x1001EA30 | _THRASH_drawspritemesh@12 | 465 | core_driver | _THRASH_drawspritemesh@12 | THRASH ABI 导出 — [SPRITE][MESH %u/12] sprites=%u firstIndices=%u,%u. | Batch1 导出覆盖 |
| 0x1001EC10 | _THRASH_drawtri@12 | 32 | core_driver | _THRASH_drawtri@12 | THRASH ABI 导出 — call 0x1003cae0 | Batch1 导出覆盖 |
| 0x1001EC30 | _THRASH_drawtrifan@8 | 28 | core_driver | _THRASH_drawtrifan@8 | THRASH ABI 导出 — call 0x1003d310 | Batch1 导出覆盖 |
| 0x1001EC50 | _THRASH_drawtrimesh@12 | 168 | core_driver | _THRASH_drawtrimesh@12 | THRASH ABI 导出 — call 0x10034f40, 0x1003cae0, 0x1003e910 | Batch1 导出覆盖 |
| 0x1001ED00 | _THRASH_drawtristrip@8 | 179 | core_driver | _THRASH_drawtristrip@8 | THRASH ABI 导出 — call 0x10034f40, 0x1003cae0, 0x1003fc00 | Batch1 导出覆盖 |
| 0x1001EDC0 | _THRASH_drawlinestrip@12 | 28 | core_driver | _THRASH_drawlinestrip@12 | THRASH ABI 导出 — call 0x10039060 | Batch1 导出覆盖 |
| 0x1001EDE0 | _THRASH_drawtristrip@12 | 8 | core_driver | _THRASH_drawtrifan@12,_THRASH_drawtristrip@12 | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x1001EDF0 | _THRASH_writerect@24 | 8 | core_driver | _THRASH_readrect@24,_THRASH_writerect@24 | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x1001EE00 | _THRASH_flushwindow@0 | 16 | core_driver | _THRASH_flushwindow@0 | THRASH ABI 导出 — call 0x100362a0 | Batch1 导出覆盖 |
| 0x1001EE10 | _THRASH_getstate@4 | 29 | core_driver | _THRASH_getstate@4 | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x1001EE30 | _THRASH_getwindowtexture@4 | 30 | core_driver | _THRASH_getwindowtexture@4 | THRASH ABI 导出 — Called getwindowtexture | Batch1 导出覆盖 |
| 0x1001EE50 | _THRASH_idle@0 | 6 | core_driver | _THRASH_idle@0 | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x1001EE60 | sub_1001EE60 | 230 | core_driver |  | 分辨率/配置 — [RESOLUTION][PERSIST] mode=%u -> config index=%u; %ux%u@%u. | 正文已审/记录 |
| 0x1001EF50 | _THRASH_init@0 | 978 | core_driver | _THRASH_init@0 | THRASH ABI 导出 — [DISPLAY] Could not set Windows DPI scaling mode (error %lu); screen coordinates may be in | Batch1 导出覆盖 |
| 0x1001F330 | _THRASH_is@0 | 6 | core_driver | _THRASH_is@0 | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x1001F340 | sub_1001F340 | 163 | core_driver |  | MAD/影片 — [NFS4_MOVIE][CPU_FRAME_BEGIN %u/16] %ux%u pitch=%u fmt=%u. | 正文已审/记录 |
| 0x1001F3F0 | sub_1001F3F0 | 16 | core_driver |  | 未分类驱动辅助 — call 0x1001f340 | 正文已审/记录 |
| 0x1001F400 | sub_1001F400 | 53 | core_driver |  | MAD/影片 — [NFS4_MOVIE][STREAM_GET_SAFE %ld] caller=0x%08X reason=%s remaining=%u length=%u. | 正文已审/记录 |
| 0x1001F440 | sub_1001F440 | 199 | core_driver |  | 未分类驱动辅助 — caller 0x1001f840 | 正文已审/记录 |
| 0x1001F510 | sub_1001F510 | 206 | core_driver |  | 未分类驱动辅助 | 正文已审/记录 |
| 0x1001F5E0 | sub_1001F5E0 | 172 | core_driver |  | 未分类驱动辅助 — caller 0x1001f690, 0x1001f770 | 正文已审/记录 |
| 0x1001F690 | sub_1001F690 | 222 | core_driver |  | MAD/影片 — [NFS4_MOVIE][STREAM_WAIT %ld/%ld] empty-start caller=0x%08X status=%u remaining=%u current | 正文已审/记录 |
| 0x1001F770 | sub_1001F770 | 193 | core_driver |  | MAD/影片 — [NFS4_MOVIE][STREAM_WAIT] empty-end caller=0x%08X elapsed=%lums status=%u remaining=%u cur | 正文已审/记录 |
| 0x1001F840 | sub_1001F840 | 1306 | core_driver |  | MAD/影片 — [NFS4_MOVIE][STREAM_GET_SAFE %ld] caller=0x%08X reason=%s remaining=%u length=%u. | 正文已审/记录 |
| 0x1001FE60 | sub_1001FE60 | 162 | core_driver |  | MAD/影片 — [NFS4_MOVIE][STREAM_RELEASE_DUP %ld] caller=0x%08X chunk=0x%08X marker=0x%08X; preserving  | 正文已审/记录 |
| 0x1001FFA0 | _THRASH_lockwindow@0 | 6 | core_driver | _THRASH_lockwindow@0 | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x1001FFB0 | _THRASH_pageflip@0 | 440 | core_driver | _THRASH_pageflip@0 | THRASH ABI 导出 — [LOAD_SLIDE][PAGEFLIP_BEGIN %u] frame-boundary. | Batch1 导出覆盖 |
| 0x10020170 | _THRASH_readrect@20 | 35 | core_driver | _THRASH_readrect@20 | THRASH ABI 导出 — call 0x10037ab0 | Batch1 导出覆盖 |
| 0x100201A0 | _THRASH_restore@0 | 234 | core_driver | _THRASH_restore@0 | THRASH ABI 导出 — [LIFECYCLE] restore begin | Batch1 导出覆盖 |
| 0x10020290 | _THRASH_unlockwindow@4 | 8 | core_driver | _THRASH_selectdisplay@4,_THRASH_unlockwindow@4 | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x100202A0 | sub_100202A0 | 246 | core_driver |  | 镜头/投影 — UNKNOWN_STATE | 正文已审/记录 |
| 0x10020490 | _THRASH_setstate@8 | 1946 | core_driver | _THRASH_setstate@8 | THRASH ABI 导出 — [LOAD_SLIDE][STATE_CALL %u] state=%u value=%u return=0x%08X. | Batch1 导出覆盖 |
| 0x10020CA0 | _THRASH_settexture@4 | 121 | core_driver | _THRASH_settexture@4 | THRASH ABI 导出 — [LOAD_SLIDE][E%u][SETTEXTURE %u/32] handle=%u. | Batch1 导出覆盖 |
| 0x10020D20 | _THRASH_setvideomode@12 | 1528 | core_driver | _THRASH_setvideomode@12 | THRASH ABI 导出 — THRASH_setvideomode(%u,%u,%u) -> %ux%u @%ubpp | Batch1 导出覆盖 |
| 0x10021320 | _THRASH_sync@4 | 809 | core_driver | _THRASH_sync@4 | THRASH ABI 导出 — THRASH_sync queue wait | Batch1 导出覆盖 |
| 0x10021650 | _THRASH_talloc@20 | 196 | core_driver | _THRASH_talloc@20 | THRASH ABI 导出 — [LOAD_SLIDE][E%u][TALLOC %u/24] handle=%u size=%ux%u fmt=%u flags=%u,%u. | Batch1 导出覆盖 |
| 0x10021720 | _THRASH_tfree@4 | 93 | core_driver | _THRASH_tfree@4 | THRASH ABI 导出 — call 0x100338d0 | Batch1 导出覆盖 |
| 0x10021780 | _THRASH_treset@0 | 434 | core_driver | _THRASH_treset@0 | THRASH ABI 导出 — [LIFECYCLE][POST_RESTORE %u/%u] %s | Batch1 导出覆盖 |
| 0x10021940 | _THRASH_tupdate@12 | 567 | core_driver | _THRASH_tupdate@12 | THRASH ABI 导出 — [LIFECYCLE][POST_RESTORE %u/%u] %s | Batch1 导出覆盖 |
| 0x10021B80 | _THRASH_tupdaterect@36 | 8 | core_driver | _THRASH_tupdaterect@36 | THRASH ABI 导出 | Batch1 导出覆盖 |
| 0x10021B90 | _THRASH_window@4 | 122 | core_driver | _THRASH_window@4 | THRASH ABI 导出 — [WINDOW] further ID changes suppressed; use the targeted NFS4_MOVIE records for cinematic  | Batch1 导出覆盖 |
| 0x10021C10 | _THRASH_writerect@20 | 105 | core_driver | _THRASH_writerect@20 | THRASH ABI 导出 — [LOAD_SLIDE][E%u][WRITERECT %u/16] dst=%u,%u size=%ux%u source=%u locked=%ux%u pitch=%u fm | Batch1 导出覆盖 |
| 0x10021C80 | sub_10021C80 | 49 | core_driver |  | HUD/界面 hook — [INFO] THRASH DLL Attached natively. | 正文已审/记录 |
| 0x10021CC0 | sub_10021CC0 | 6 | core_driver |  | 未分类驱动辅助 — caller 0x10021cd0, 0x10021d20, 0x10045ea4 | 正文已审/记录 |
| 0x10021CD0 | sub_10021CD0 | 35 | core_driver |  | 未分类驱动辅助 — call 0x10021cc0, 0x1004df79 | 正文已审/记录 |
| 0x10021D00 | sub_10021D00 | 25 | core_driver |  | 未分类驱动辅助 — call 0x10021cd0 | 正文已审/记录 |
| 0x10021D20 | sub_10021D20 | 54 | core_driver |  | 未分类驱动辅助 — call 0x10021cc0, 0x1004e01d | 正文已审/记录 |
| 0x10021D60 | sub_10021D60 | 26 | core_driver |  | 未分类驱动辅助 — call 0x10021d20 | 正文已审/记录 |
| 0x10021D80 | sub_10021D80 | 118 | core_driver |  | 未分类驱动辅助 — call 0x1004b7b9 | 正文已审/记录 |
| 0x10021E00 | sub_10021E00 | 52 | core_driver |  | 未分类驱动辅助 — Unknown exception | 正文已审/记录 |
| 0x10021E40 | sub_10021E40 | 319 | core_driver |  | Vulkan/渲染 — Logging | 正文已审/记录 |
| 0x10021F80 | sub_10021F80 | 876 | core_driver |  | HUD/界面 hook — ERROR | 正文已审/记录 |
| 0x100222F0 | sub_100222F0 | 109 | core_driver |  | 未分类驱动辅助 — ERROR | 正文已审/记录 |
| 0x10022360 | sub_10022360 | 109 | core_driver |  | 未分类驱动辅助 — ERROR | 正文已审/记录 |
| 0x100223D0 | sub_100223D0 | 34 | core_driver |  | 未分类驱动辅助 — [VERBOSE] | 正文已审/记录 |
| 0x10022400 | sub_10022400 | 25 | core_driver |  | 未分类驱动辅助 — [ERROR] | 正文已审/记录 |
| 0x10022420 | sub_10022420 | 42 | driver_support |  | C++/容器运行时支持 — call 0x10046a1b | 归档（运行时支持，随调用者） |
| 0x10022450 | sub_10022450 | 14 | core_driver |  | 未分类驱动辅助 — Unknown exception | 正文已审/记录 |
| 0x10022460 | sub_10022460 | 45 | driver_support |  | C++/容器运行时支持 — call 0x100450ae, 0x10046a7e | 归档（运行时支持，随调用者） |
| 0x10022490 | sub_10022490 | 17 | driver_support |  | C++/容器运行时支持 — call 0x10046a7e | 归档（运行时支持，随调用者） |
| 0x100224B0 | sub_100224B0 | 24 | driver_support |  | C++/容器运行时支持 — bad array new length | 归档（运行时支持，随调用者） |
| 0x100224D0 | sub_100224D0 | 26 | driver_support |  | C++/容器运行时支持 — call 0x100224b0, 0x10046ac3 | 归档（运行时支持，随调用者） |
| 0x100224F0 | sub_100224F0 | 48 | driver_support |  | C++/容器运行时支持 — call 0x10046a1b | 归档（运行时支持，随调用者） |
| 0x10022520 | sub_10022520 | 48 | driver_support |  | C++/容器运行时支持 — call 0x10046a1b | 归档（运行时支持，随调用者） |
| 0x10022550 | sub_10022550 | 106 | core_driver |  | 未分类驱动辅助 — Display | 正文已审/记录 |
| 0x100225C0 | sub_100225C0 | 300 | core_driver |  | 窗口/呈现 — user32.dll | 正文已审/记录 |
| 0x100226F0 | sub_100226F0 | 79 | core_driver |  | 未分类驱动辅助 — caller 0x100249e0 | 正文已审/记录 |
| 0x10022740 | sub_10022740 | 165 | core_driver |  | 未分类驱动辅助 — call 0x10045be0, 0x100640b0 | 正文已审/记录 |
| 0x100227F0 | sub_100227F0 | 79 | core_driver |  | 未分类驱动辅助 — caller 0x100249e0 | 正文已审/记录 |
| 0x10022840 | sub_10022840 | 187 | core_driver |  | 未分类驱动辅助 — caller 0x100249e0, 0x10025de0 | 正文已审/记录 |
| 0x10022900 | sub_10022900 | 215 | core_driver |  | 未分类驱动辅助 — caller 0x100229e0, 0x100249e0 | 正文已审/记录 |
| 0x100229E0 | sub_100229E0 | 1546 | core_driver |  | 时基/节奏 — [PRESENT_TIMING] past timing data query failed: %d | 正文已审/记录 |
| 0x10022FF0 | sub_10022FF0 | 129 | core_driver |  | 未分类驱动辅助 — Display | 正文已审/记录 |
| 0x10023080 | sub_10023080 | 131 | core_driver |  | 未分类驱动辅助 — Display | 正文已审/记录 |
| 0x10023110 | fnEnum | 234 | core_driver |  | 未分类驱动辅助 — call 0x10044e70, 0x100470c0, 0x1004a9bf | 正文已审/记录 |
| 0x10023200 | sub_10023200 | 98 | core_driver |  | 未分类驱动辅助 — call 0x10044e70 | 正文已审/记录 |
| 0x10023270 | sub_10023270 | 36 | core_driver |  | 未分类驱动辅助 — call 0x10023200 | 正文已审/记录 |
| 0x100232A0 | sub_100232A0 | 151 | core_driver |  | 未分类驱动辅助 — call 0x10044e70 | 正文已审/记录 |
| 0x10023340 | sub_10023340 | 961 | core_driver |  | 窗口/呈现 — Display | 正文已审/记录 |
| 0x10023710 | sub_10023710 | 404 | core_driver |  | 窗口/呈现 — vkGetPhysicalDeviceSurfaceCapabilities2KHR | 正文已审/记录 |
| 0x100238B0 | sub_100238B0 | 4053 | core_driver |  | 时基/节奏 — ThrashVulkan | 正文已审/记录 |
| 0x10024890 | sub_10024890 | 332 | core_driver |  | 窗口/呈现 — [VULKAN] HWND captured/changed: 0x%08X (old: 0x%08X) | 正文已审/记录 |
| 0x100249E0 | sub_100249E0 | 4112 | core_driver |  | 时基/节奏 — [VULKAN] ERROR: vkCreateWin32SurfaceKHR failed! (VkResult: %d) | 正文已审/记录 |
| 0x100259F0 | EnumFunc | 64 | core_driver |  | 未分类驱动辅助 | 正文已审/记录 |
| 0x10025A30 | sub_10025A30 | 212 | driver_support |  | C++/容器运行时支持 — call 0x100261e0 | 归档（运行时支持，随调用者） |
| 0x10025B10 | sub_10025B10 | 188 | driver_support |  | C++/容器运行时支持 — call 0x100261e0, 0x100266c0, 0x100470c0 | 归档（运行时支持，随调用者） |
| 0x10025BD0 | sub_10025BD0 | 62 | driver_support |  | C++/容器运行时支持 — caller 0x100249e0 | 归档（运行时支持，随调用者） |
| 0x10025C10 | sub_10025C10 | 360 | core_driver |  | 窗口/呈现 — MAILBOX | 正文已审/记录 |
| 0x10025D80 | sub_10025D80 | 85 | core_driver |  | 窗口/呈现 — [WINDOW] exclusive release result=%d. | 正文已审/记录 |
| 0x10025DE0 | sub_10025DE0 | 1016 | core_driver |  | 时基/节奏 — [PRESENT_PACING] completed=%u (%.2f/s) timeouts=%u errors=%u wait(us avg/min/max)=%llu/%ll | 正文已审/记录 |
| 0x100261E0 | sub_100261E0 | 95 | driver_support |  | C++/容器运行时支持 — call 0x100266c0, 0x100470c0 | 归档（运行时支持，随调用者） |
| 0x10026240 | sub_10026240 | 90 | driver_support |  | C++/容器运行时支持 — call 0x100450ae, 0x1004e3b9 | 归档（运行时支持，随调用者） |
| 0x100262B0 | sub_100262B0 | 5 | driver_support |  | C++/容器运行时支持 — call 0x10026570 | 归档（运行时支持，随调用者） |
| 0x100262C0 | sub_100262C0 | 5 | driver_support |  | C++/容器运行时支持 — call 0x10026240 | 归档（运行时支持，随调用者） |
| 0x100262D0 | sub_100262D0 | 194 | driver_support |  | C++/容器运行时支持 — call 0x100224d0, 0x10026850, 0x1004507e | 归档（运行时支持，随调用者） |
| 0x100263B0 | sub_100263B0 | 5 | driver_support |  | C++/容器运行时支持 — call 0x10026650 | 归档（运行时支持，随调用者） |
| 0x100263C0 | sub_100263C0 | 323 | driver_support |  | C++/容器运行时支持 — call 0x100267f0, 0x10026850, 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10026570 | sub_10026570 | 104 | driver_support |  | C++/容器运行时支持 — call 0x100450ae, 0x1004e3b9 | 归档（运行时支持，随调用者） |
| 0x10026650 | sub_10026650 | 104 | driver_support |  | C++/容器运行时支持 — call 0x100450ae, 0x1004e3b9 | 归档（运行时支持，随调用者） |
| 0x100266C0 | sub_100266C0 | 290 | driver_support |  | C++/容器运行时支持 — call 0x100224d0, 0x10026850, 0x1004507e | 归档（运行时支持，随调用者） |
| 0x100267F0 | sub_100267F0 | 86 | driver_support |  | C++/容器运行时支持 — call 0x100224d0, 0x1004507e, 0x1004e3b9 | 归档（运行时支持，随调用者） |
| 0x10026850 | sub_10026850 | 10 | core_driver |  | 未分类驱动辅助 — vector too long | 正文已审/记录 |
| 0x10026860 | sub_10026860 | 58 | driver_support |  | C++/容器运行时支持 — call 0x10046a1b | 归档（运行时支持，随调用者） |
| 0x100268A0 | sub_100268A0 | 10 | driver_support |  | C++/容器运行时支持 — string too long | 归档（运行时支持，随调用者） |
| 0x100268B0 | sub_100268B0 | 48 | driver_support |  | C++/容器运行时支持 — call 0x10046a1b | 归档（运行时支持，随调用者） |
| 0x100268E0 | sub_100268E0 | 16 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x100268F0 | sub_100268F0 | 60 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10026930 | sub_10026930 | 36 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10026960 | sub_10026960 | 18 | driver_support |  | C++/容器运行时支持 — caller 0x100271e0 | 归档（运行时支持，随调用者） |
| 0x10026980 | sub_10026980 | 566 | driver_support |  | C++/容器运行时支持 — :  | 归档（运行时支持，随调用者） |
| 0x10026BC0 | sub_10026BC0 | 45 | driver_support |  | C++/容器运行时支持 — call 0x100450ae, 0x10046a7e | 归档（运行时支持，随调用者） |
| 0x10026BF0 | sub_10026BF0 | 68 | driver_support |  | C++/容器运行时支持 — call 0x10046a1b | 归档（运行时支持，随调用者） |
| 0x10026C40 | sub_10026C40 | 62 | driver_support |  | C++/容器运行时支持 — call 0x10046a1b | 归档（运行时支持，随调用者） |
| 0x10026C80 | sub_10026C80 | 6 | driver_support |  | C++/容器运行时支持 — iostream | 归档（运行时支持，随调用者） |
| 0x10026C90 | sub_10026C90 | 186 | driver_support |  | C++/容器运行时支持 — iostream stream error | 归档（运行时支持，随调用者） |
| 0x10026D70 | sub_10026D70 | 33 | driver_support |  | C++/容器运行时支持 — call 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10026DA0 | sub_10026DA0 | 160 | driver_support |  | C++/容器运行时支持 — bad locale name | 归档（运行时支持，随调用者） |
| 0x10026E50 | sub_10026E50 | 207 | driver_support |  | C++/容器运行时支持 — call 0x10044417, 0x100446d4, 0x10044e70 | 归档（运行时支持，随调用者） |
| 0x10026F30 | sub_10026F30 | 5 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10026F40 | sub_10026F40 | 17 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10026F60 | sub_10026F60 | 25 | driver_support |  | C++/容器运行时支持 — caller 0x10042c00, 0x100447d9, 0x10068a4e | 归档（运行时支持，随调用者） |
| 0x10026F80 | sub_10026F80 | 21 | driver_support |  | C++/容器运行时支持 — call 0x100449bb | 归档（运行时支持，随调用者） |
| 0x10026FA0 | sub_10026FA0 | 46 | driver_support |  | C++/容器运行时支持 — call 0x100449bb | 归档（运行时支持，随调用者） |
| 0x10026FD0 | sub_10026FD0 | 21 | driver_support |  | C++/容器运行时支持 — call 0x10044aa7 | 归档（运行时支持，随调用者） |
| 0x10026FF0 | sub_10026FF0 | 46 | driver_support |  | C++/容器运行时支持 — call 0x10044aa7 | 归档（运行时支持，随调用者） |
| 0x10027020 | sub_10027020 | 7 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10027030 | sub_10027030 | 31 | driver_support |  | C++/容器运行时支持 — call 0x10046b30 | 归档（运行时支持，随调用者） |
| 0x10027050 | sub_10027050 | 7 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10027060 | sub_10027060 | 31 | driver_support |  | C++/容器运行时支持 — call 0x10046b30 | 归档（运行时支持，随调用者） |
| 0x10027080 | sub_10027080 | 80 | driver_support |  | C++/容器运行时支持 — call 0x100450ae, 0x100450df, 0x1004ef60 | 归档（运行时支持，随调用者） |
| 0x100270D0 | sub_100270D0 | 258 | driver_support |  | C++/容器运行时支持 — call 0x10026980, 0x10040c60, 0x100426c0 | 归档（运行时支持，随调用者） |
| 0x100271E0 | sub_100271E0 | 119 | driver_support |  | C++/容器运行时支持 — ios_base::badbit set | 归档（运行时支持，随调用者） |
| 0x10027260 | sub_10027260 | 68 | driver_support |  | C++/容器运行时支持 — call 0x10046a1b | 归档（运行时支持，随调用者） |
| 0x100272B0 | sub_100272B0 | 96 | driver_support |  | C++/容器运行时支持 — call 0x100447d9, 0x10044e70, 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10027320 | sub_10027320 | 10 | core_driver |  | 未分类驱动辅助 — map/set too long | 正文已审/记录 |
| 0x10027330 | sub_10027330 | 109 | core_driver |  | 未分类驱动辅助 — call 0x10043700 | 正文已审/记录 |
| 0x100273A0 | sub_100273A0 | 40 | core_driver |  | 未分类驱动辅助 — caller 0x100362a0 | 正文已审/记录 |
| 0x100273D0 | sub_100273D0 | 112 | core_driver |  | 未分类驱动辅助 — caller 0x100278d0, 0x100316d0, 0x10031e10 | 正文已审/记录 |
| 0x10027440 | sub_10027440 | 188 | core_driver |  | 未分类驱动辅助 — call 0x10045be0, 0x100640b0 | 正文已审/记录 |
| 0x10027500 | sub_10027500 | 35 | core_driver |  | 未分类驱动辅助 — caller 0x10031e10, 0x100338d0, 0x10034f40 | 正文已审/记录 |
| 0x10027530 | sub_10027530 | 89 | core_driver |  | 未分类驱动辅助 — call 0x10027440 | 正文已审/记录 |
| 0x10027590 | sub_10027590 | 827 | core_driver |  | MAD/影片 — unknown | 正文已审/记录 |
| 0x100278D0 | sub_100278D0 | 1029 | core_driver |  | 未分类驱动辅助 — call 0x100273d0, 0x10027440 | 正文已审/记录 |
| 0x10027CE0 | sub_10027CE0 | 135 | core_driver |  | 未分类驱动辅助 — call 0x10027440 | 正文已审/记录 |
| 0x10027D70 | sub_10027D70 | 816 | core_driver |  | 未分类驱动辅助 — call 0x10044e70, 0x10050850, 0x10064400 | 正文已审/记录 |
| 0x100280A0 | sub_100280A0 | 253 | core_driver |  | 未分类驱动辅助 — call 0x10027d70 | 正文已审/记录 |
| 0x100281A0 | sub_100281A0 | 46 | core_driver |  | 未分类驱动辅助 — caller 0x10034f40 | 正文已审/记录 |
| 0x100281D0 | sub_100281D0 | 184 | core_driver |  | 纹理/图像 — [DIAG][SMALL_SUMMARY epoch=%u reason=%s] texture=0x%08X verts=%u class=0x%X count=%u first | 正文已审/记录 |
| 0x10028290 | sub_10028290 | 184 | core_driver |  | 纹理/图像 — [DIAG][UNOFFSET_SMALL_SUMMARY epoch=%u reason=%s] texture=0x%08X verts=%u class=0x%X count | 正文已审/记录 |
| 0x10028350 | sub_10028350 | 184 | core_driver |  | 纹理/图像 — [DIAG][ZWRITE_PRESET1_SUMMARY epoch=%u reason=%s] texture=0x%08X count=%u minVerts=%u maxV | 正文已审/记录 |
| 0x10028410 | sub_10028410 | 84 | core_driver |  | Vulkan/渲染 — unknown operation | 正文已审/记录 |
| 0x10028470 | sub_10028470 | 181 | core_driver |  | 未分类驱动辅助 — call 0x10044e70 | 正文已审/记录 |
| 0x10028530 | sub_10028530 | 152 | core_driver |  | 未分类驱动辅助 — caller 0x10029e80, 0x100347f0, 0x10034f40 | 正文已审/记录 |
| 0x100285D0 | sub_100285D0 | 480 | core_driver |  | 未分类驱动辅助 — call 0x100224d0, 0x100262c0, 0x100271e0 | 正文已审/记录 |
| 0x100287C0 | sub_100287C0 | 138 | core_driver |  | 未分类驱动辅助 — call 0x100418e0, 0x100447d9, 0x10044e70 | 正文已审/记录 |
| 0x10028850 | sub_10028850 | 557 | core_driver |  | 未分类驱动辅助 — call 0x10001650, 0x100285d0, 0x10040c60 | 正文已审/记录 |
| 0x10028A80 | sub_10028A80 | 84 | core_driver |  | 未分类驱动辅助 — caller 0x1002f820 | 正文已审/记录 |
| 0x10028AE0 | sub_10028AE0 | 57 | core_driver |  | 未分类驱动辅助 — caller 0x1002f820 | 正文已审/记录 |
| 0x10028B40 | sub_10028B40 | 523 | core_driver |  | 未分类驱动辅助 — caller 0x10037f40, 0x10037f80, 0x100381e0 | 正文已审/记录 |
| 0x10028D50 | sub_10028D50 | 1299 | core_driver |  | HUD/界面 hook — [DISPLAY][RACE_HUD_VERTEX] texture=0x%08X xy=%.1f,%.1f z=%.3f. | 正文已审/记录 |
| 0x10029270 | sub_10029270 | 1619 | core_driver |  | MAD/影片 — [NFS4_MOVIE][CPU_PRESENT_GAP %u/32] gap=%lluus before %ux%u frame. | 正文已审/记录 |
| 0x100298D0 | sub_100298D0 | 202 | core_driver |  | 未分类驱动辅助 — call 0x10045be0 | 正文已审/记录 |
| 0x100299A0 | sub_100299A0 | 60 | core_driver |  | 未分类驱动辅助 — caller 0x10029bb0, 0x1003a560, 0x1003abd0 | 正文已审/记录 |
| 0x100299E0 | sub_100299E0 | 173 | core_driver |  | 未分类驱动辅助 — call 0x100298d0 | 正文已审/记录 |
| 0x10029A90 | sub_10029A90 | 287 | core_driver |  | 未分类驱动辅助 — call 0x100299e0, 0x10044e70 | 正文已审/记录 |
| 0x10029BB0 | sub_10029BB0 | 496 | core_driver |  | 未分类驱动辅助 — [DISPLAY] Preserve4x3Aspect=%u | 正文已审/记录 |
| 0x10029DA0 | sub_10029DA0 | 202 | core_driver |  | 未分类驱动辅助 — call 0x10044e70 | 正文已审/记录 |
| 0x10029E80 | sub_10029E80 | 679 | core_driver |  | 未分类驱动辅助 — call 0x10028530, 0x100299e0, 0x10029da0 | 正文已审/记录 |
| 0x1002A130 | sub_1002A130 | 190 | core_driver |  | 未分类驱动辅助 — call 0x10029e80, 0x100362a0 | 正文已审/记录 |
| 0x1002A1F0 | sub_1002A1F0 | 432 | core_driver |  | 未分类驱动辅助 — call 0x10044e70 | 正文已审/记录 |
| 0x1002A3A0 | sub_1002A3A0 | 1204 | core_driver |  | 未分类驱动辅助 — [DISPLAY] RaceLayer=map-composited target=%ux%u surface=%ux%u. | 正文已审/记录 |
| 0x1002A860 | sub_1002A860 | 204 | core_driver |  | 未分类驱动辅助 — [DISPLAY][RACE_VIEWPORT] request=WORLD frame=%u. | 正文已审/记录 |
| 0x1002A930 | sub_1002A930 | 879 | core_driver |  | HUD/界面 hook — [DISPLAY][RACE_VIEWPORT] request=HUD frame=%u. | 正文已审/记录 |
| 0x1002ACA0 | sub_1002ACA0 | 129 | core_driver |  | 未分类驱动辅助 — call 0x10044e70 | 正文已审/记录 |
| 0x1002AD30 | sub_1002AD30 | 329 | core_driver |  | 未分类驱动辅助 — caller 0x1002ae80, 0x1002e5e0, 0x10031260 | 正文已审/记录 |
| 0x1002AE80 | sub_1002AE80 | 1139 | core_driver |  | 未分类驱动辅助 — [SCREENSHOT] frame-copy size overflow for %ux%u. | 正文已审/记录 |
| 0x1002B300 | sub_1002B300 | 211 | core_driver |  | 未分类驱动辅助 — caller 0x10037ab0 | 正文已审/记录 |
| 0x1002B3E0 | sub_1002B3E0 | 162 | core_driver |  | 未分类驱动辅助 — call 0x10045be0 | 正文已审/记录 |
| 0x1002B490 | sub_1002B490 | 994 | core_driver |  | 未分类驱动辅助 — call 0x10044e70, 0x100470c0 | 正文已审/记录 |
| 0x1002B880 | sub_1002B880 | 1157 | core_driver |  | 日志/诊断 — [READRECT] invalid capture rectangle %ux%u for logical %ux%u / surface %ux%u. | 正文已审/记录 |
| 0x1002BD10 | sub_1002BD10 | 1194 | core_driver |  | 窗口/呈现 — [LOAD_SLIDE][COPY_ATTEMPT %u/32] armed=%u image=%u. | 正文已审/记录 |
| 0x1002C1C0 | sub_1002C1C0 | 242 | core_driver |  | 纹理/图像 — [QUALITY] texture mip blit support=%u. | 正文已审/记录 |
| 0x1002C2C0 | sub_1002C2C0 | 153 | core_driver |  | 未分类驱动辅助 — caller 0x100338d0 | 正文已审/记录 |
| 0x1002C360 | sub_1002C360 | 208 | core_driver |  | 未分类驱动辅助 — call 0x10046b30 | 正文已审/记录 |
| 0x1002C430 | sub_1002C430 | 337 | core_driver |  | 未分类驱动辅助 — caller 0x1002c590, 0x10031e10 | 正文已审/记录 |
| 0x1002C590 | sub_1002C590 | 661 | core_driver |  | 纹理/图像 — [VULKAN] Texture upload ring ready (%u slots x %llu KiB) | 正文已审/记录 |
| 0x1002C830 | sub_1002C830 | 383 | core_driver |  | 纹理/图像 — [VULKAN] Frontend texture upload batch failed: %d | 正文已审/记录 |
| 0x1002C9B0 | sub_1002C9B0 | 208 | core_driver |  | 未分类驱动辅助 — call 0x100450df | 正文已审/记录 |
| 0x1002CA80 | sub_1002CA80 | 407 | core_driver |  | Vulkan/渲染 — [VULKAN] Could not create vertex buffer: %d. | 正文已审/记录 |
| 0x1002CC20 | sub_1002CC20 | 87 | core_driver |  | 未分类驱动辅助 — caller 0x1002cd50, 0x10034f40 | 正文已审/记录 |
| 0x1002CC80 | sub_1002CC80 | 196 | core_driver |  | 未分类驱动辅助 — call 0x1002ca80, 0x10043360 | 正文已审/记录 |
| 0x1002CD50 | sub_1002CD50 | 279 | core_driver |  | Vulkan/渲染 — [VULKAN] Vertex storage expanded to %u buffers (%llu bytes). | 正文已审/记录 |
| 0x1002CE70 | sub_1002CE70 | 64 | core_driver |  | 未分类驱动辅助 — caller 0x1002cf10, 0x10034f40 | 正文已审/记录 |
| 0x1002CF10 | sub_1002CF10 | 361 | core_driver |  | 未分类驱动辅助 — Display | 正文已审/记录 |
| 0x1002D080 | sub_1002D080 | 619 | core_driver |  | 未分类驱动辅助 — [QUALITY] Failed to create MSAA colour image. | 正文已审/记录 |
| 0x1002D2F0 | sub_1002D2F0 | 145 | core_driver |  | 未分类驱动辅助 — caller 0x1002e5e0 | 正文已审/记录 |
| 0x1002D390 | sub_1002D390 | 643 | core_driver |  | Vulkan/渲染 — [VULKAN] Failed to create depth image! | 正文已审/记录 |
| 0x1002D620 | sub_1002D620 | 145 | core_driver |  | 未分类驱动辅助 — caller 0x1002e5e0 | 正文已审/记录 |
| 0x1002D6C0 | sub_1002D6C0 | 201 | core_driver |  | 未分类驱动辅助 — caller 0x1002d790, 0x1002e5e0, 0x10031260 | 正文已审/记录 |
| 0x1002D790 | sub_1002D790 | 812 | core_driver |  | Vulkan/渲染 — [RACE_OVERLAY] failed to create layer image %ux%u. | 正文已审/记录 |
| 0x1002DAC0 | sub_1002DAC0 | 637 | core_driver |  | 未分类驱动辅助 — call 0x10044e70 | 正文已审/记录 |
| 0x1002DD40 | sub_1002DD40 | 746 | core_driver |  | 未分类驱动辅助 — call 0x10044e70, 0x100470c0 | 正文已审/记录 |
| 0x1002E030 | sub_1002E030 | 478 | core_driver |  | 未分类驱动辅助 — call 0x10044e70 | 正文已审/记录 |
| 0x1002E210 | sub_1002E210 | 429 | core_driver |  | 未分类驱动辅助 — call 0x10044e70 | 正文已审/记录 |
| 0x1002E3C0 | sub_1002E3C0 | 170 | core_driver |  | 未分类驱动辅助 — caller 0x1002e470 | 正文已审/记录 |
| 0x1002E470 | sub_1002E470 | 359 | core_driver |  | 窗口/呈现 — [VULKAN] failed to create acquire semaphore. | 正文已审/记录 |
| 0x1002E5E0 | sub_1002E5E0 | 3952 | core_driver |  | HUD/界面 hook — [SCREENSHOT] persistent frame copy unavailable: swapchain transfer-source usage is unsuppo | 正文已审/记录 |
| 0x1002F550 | sub_1002F550 | 713 | core_driver |  | 未分类驱动辅助 — [RACE_OVERLAY] layer descriptor allocation failed: %d. | 正文已审/记录 |
| 0x1002F820 | sub_1002F820 | 6711 | core_driver |  | HUD/界面 hook — shader.vert.spv | 正文已审/记录 |
| 0x10031260 | sub_10031260 | 1124 | core_driver |  | 未分类驱动辅助 — call 0x1002ad30, 0x1002d6c0 | 正文已审/记录 |
| 0x100316D0 | sub_100316D0 | 1851 | core_driver |  | 纹理/图像 — [QUALITY][MIP %u/24] handle=0x%08X size=%ux%u levels=%u cache=%u. | 正文已审/记录 |
| 0x10031E10 | sub_10031E10 | 6581 | core_driver |  | MAD/影片 — [NFS4_MOVIE][UPDATE_BEGIN %u/%u] handle=0x%08X update=%u size=%ux%u. | 正文已审/记录 |
| 0x100337D0 | sub_100337D0 | 183 | core_driver |  | 未分类驱动辅助 — call 0x10027330, 0x100362a0, 0x10043700 | 正文已审/记录 |
| 0x10033890 | sub_10033890 | 53 | core_driver |  | 未分类驱动辅助 — call 0x100337d0, 0x100362a0 | 正文已审/记录 |
| 0x100338D0 | sub_100338D0 | 493 | core_driver |  | 纹理/图像 — [VULKAN] Frontend texture release wait failed: %d | 正文已审/记录 |
| 0x10033AC0 | sub_10033AC0 | 3082 | core_driver |  | 时基/节奏 — [PERF][TEX_LIFECYCLE %u/16 %s] alloc=%u hits=%u new=%u alloc(c/t/m)=%u/%llu/%llu create(c/ | 正文已审/记录 |
| 0x100346D0 | sub_100346D0 | 271 | core_driver |  | 未分类驱动辅助 — call 0x100362a0 | 正文已审/记录 |
| 0x100347F0 | sub_100347F0 | 860 | core_driver |  | 未分类驱动辅助 — call 0x10028470, 0x10028530, 0x100346d0 | 正文已审/记录 |
| 0x10034B50 | sub_10034B50 | 62 | core_driver |  | 未分类驱动辅助 — call 0x100346d0, 0x100362a0 | 正文已审/记录 |
| 0x10034B90 | sub_10034B90 | 44 | core_driver |  | 未分类驱动辅助 — call 0x100346d0, 0x100362a0 | 正文已审/记录 |
| 0x10034BC0 | sub_10034BC0 | 44 | core_driver |  | 未分类驱动辅助 — call 0x100346d0, 0x100362a0 | 正文已审/记录 |
| 0x10034BF0 | sub_10034BF0 | 50 | core_driver |  | 未分类驱动辅助 — call 0x100362a0 | 正文已审/记录 |
| 0x10034C30 | sub_10034C30 | 440 | core_driver |  | 未分类驱动辅助 — call 0x10064400 | 正文已审/记录 |
| 0x10034DF0 | sub_10034DF0 | 333 | core_driver |  | 窗口/呈现 — [LIFECYCLE] rebuilding presentation chain (%s) | 正文已审/记录 |
| 0x10034F40 | sub_10034F40 | 4522 | core_driver |  | MAD/影片 — [NFS4_MOVIE][FRAME_FENCE_BEGIN %u/%u] frame=%llu. | 正文已审/记录 |
| 0x100360F0 | sub_100360F0 | 417 | core_driver |  | 未分类驱动辅助 — caller 0x100362a0 | 正文已审/记录 |
| 0x100362A0 | sub_100362A0 | 3088 | core_driver |  | 未分类驱动辅助 — background | 正文已审/记录 |
| 0x10036EC0 | sub_10036EC0 | 509 | core_driver |  | 未分类驱动辅助 — call 0x100280a0, 0x10044e70, 0x10045f20 | 正文已审/记录 |
| 0x100370C0 | sub_100370C0 | 768 | core_driver |  | 窗口/呈现 — [LOAD_SLIDE][ABORT_BEGIN] started=%u acquired=%u lost=%u. | 正文已审/记录 |
| 0x100373C0 | sub_100373C0 | 1769 | core_driver |  | 日志/诊断 — [SCREENSHOT] unsupported video depth %u. | 正文已审/记录 |
| 0x10037AB0 | sub_10037AB0 | 1159 | core_driver |  | 未分类驱动辅助 — [READRECT][%u/16] WSI lacks transfer-source support; no sample queued. | 正文已审/记录 |
| 0x10037F40 | sub_10037F40 | 50 | core_driver |  | 未分类驱动辅助 — call 0x10028b40 | 正文已审/记录 |
| 0x10037F80 | sub_10037F80 | 74 | core_driver |  | 未分类驱动辅助 — call 0x10028b40 | 正文已审/记录 |
| 0x10037FD0 | sub_10037FD0 | 521 | core_driver |  | 未分类驱动辅助 — call 0x1003b640, 0x10044e70, 0x10064400 | 正文已审/记录 |
| 0x100381E0 | sub_100381E0 | 386 | core_driver |  | 未分类驱动辅助 — call 0x10028b40, 0x10029e80, 0x1002a130 | 正文已审/记录 |
| 0x10038370 | sub_10038370 | 578 | core_driver |  | 未分类驱动辅助 — call 0x10037f40, 0x10064400 | 正文已审/记录 |
| 0x100385C0 | sub_100385C0 | 189 | core_driver |  | 未分类驱动辅助 — caller 0x100381e0, 0x10039100, 0x10039380 | 正文已审/记录 |
| 0x10038680 | sub_10038680 | 411 | core_driver |  | 未分类驱动辅助 — call 0x10064400 | 正文已审/记录 |
| 0x10038820 | sub_10038820 | 1584 | core_driver |  | 未分类驱动辅助 — call 0x10037f40, 0x10037f80, 0x10038e50 | 正文已审/记录 |
| 0x10038E50 | sub_10038E50 | 517 | core_driver |  | 未分类驱动辅助 — call 0x10029e80, 0x100362a0, 0x10037fd0 | 正文已审/记录 |
| 0x10039060 | sub_10039060 | 152 | core_driver |  | 未分类驱动辅助 — call 0x10028b40, 0x100381e0 | 正文已审/记录 |
| 0x10039100 | sub_10039100 | 638 | core_driver |  | 未分类驱动辅助 — call 0x10029e80, 0x1002a130, 0x10034f40 | 正文已审/记录 |
| 0x10039380 | sub_10039380 | 2453 | core_driver |  | 未分类驱动辅助 — call 0x10027330, 0x10028b40, 0x100385c0 | 正文已审/记录 |
| 0x10039D20 | sub_10039D20 | 2002 | core_driver |  | 未分类驱动辅助 — call 0x10027330, 0x10028b40, 0x100385c0 | 正文已审/记录 |
| 0x1003A500 | sub_1003A500 | 88 | core_driver |  | 未分类驱动辅助 — caller 0x1001e6f0, 0x1003a560, 0x1003abd0 | 正文已审/记录 |
| 0x1003A560 | sub_1003A560 | 1636 | core_driver |  | 未分类驱动辅助 — call 0x10027330, 0x10028b40, 0x100299a0 | 正文已审/记录 |
| 0x1003ABD0 | sub_1003ABD0 | 1350 | core_driver |  | 未分类驱动辅助 — call 0x10027330, 0x10028b40, 0x100299a0 | 正文已审/记录 |
| 0x1003B120 | sub_1003B120 | 52 | core_driver |  | 未分类驱动辅助 — caller 0x10005e30 | 正文已审/记录 |
| 0x1003B160 | sub_1003B160 | 1235 | core_driver |  | 未分类驱动辅助 — call 0x10044e70, 0x10064400 | 正文已审/记录 |
| 0x1003B640 | sub_1003B640 | 5276 | core_driver |  | 未分类驱动辅助 — call 0x10027330, 0x10028b40, 0x10028d50 | 正文已审/记录 |
| 0x1003CAE0 | sub_1003CAE0 | 2095 | core_driver |  | 未分类驱动辅助 — call 0x10028b40, 0x10028d50, 0x1002cd50 | 正文已审/记录 |
| 0x1003D310 | sub_1003D310 | 629 | core_driver |  | 未分类驱动辅助 — call 0x10034f40, 0x1003a500, 0x1003abd0 | 正文已审/记录 |
| 0x1003D590 | sub_1003D590 | 2872 | core_driver |  | MAD/影片 — [LOAD_SLIDE][END %u/32] started=%u acquired=%u copy=%u image=%u. | 正文已审/记录 |
| 0x1003E0D0 | sub_1003E0D0 | 381 | core_driver |  | 未分类驱动辅助 — call 0x10026da0, 0x10026e50, 0x100443bf | 正文已审/记录 |
| 0x1003E250 | sub_1003E250 | 1727 | core_driver |  | 未分类驱动辅助 — call 0x10028b40, 0x10028d50, 0x1002cd50 | 正文已审/记录 |
| 0x1003E910 | sub_1003E910 | 1583 | core_driver |  | 未分类驱动辅助 — call 0x10028b40, 0x10028d50, 0x1002cd50 | 正文已审/记录 |
| 0x1003EF40 | sub_1003EF40 | 3258 | core_driver |  | 未分类驱动辅助 — call 0x10028b40, 0x10028d50, 0x1002cd50 | 正文已审/记录 |
| 0x1003FC00 | sub_1003FC00 | 3276 | core_driver |  | 未分类驱动辅助 — call 0x10028b40, 0x10028d50, 0x1002cd50 | 正文已审/记录 |
| 0x100408E0 | sub_100408E0 | 60 | core_driver |  | 未分类驱动辅助 — call 0x10026240 | 正文已审/记录 |
| 0x10040920 | sub_10040920 | 77 | core_driver |  | 未分类驱动辅助 — call 0x10042300, 0x100450ae | 正文已审/记录 |
| 0x100409B0 | sub_100409B0 | 188 | core_driver |  | 未分类驱动辅助 — call 0x10027320, 0x10043310, 0x100437b0 | 正文已审/记录 |
| 0x10040A70 | sub_10040A70 | 57 | core_driver |  | 未分类驱动辅助 — call 0x10043360 | 正文已审/记录 |
| 0x10040AF0 | sub_10040AF0 | 55 | driver_support |  | C++/容器运行时支持 — call 0x10043700 | 归档（运行时支持，随调用者） |
| 0x10040B30 | sub_10040B30 | 77 | driver_support |  | C++/容器运行时支持 — call 0x10042300, 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10040B80 | sub_10040B80 | 191 | driver_support |  | C++/容器运行时支持 — call 0x10027320, 0x10043700, 0x100437b0 | 归档（运行时支持，随调用者） |
| 0x10040C40 | sub_10040C40 | 26 | driver_support |  | C++/容器运行时支持 — call 0x1004ef60 | 归档（运行时支持，随调用者） |
| 0x10040C60 | sub_10040C60 | 84 | driver_support |  | C++/容器运行时支持 — call 0x100450ae, 0x1004e3b9 | 归档（运行时支持，随调用者） |
| 0x10040CC0 | sub_10040CC0 | 27 | driver_support |  | C++/容器运行时支持 — call 0x10042750, 0x10042f50 | 归档（运行时支持，随调用者） |
| 0x10040CE0 | sub_10040CE0 | 48 | driver_support |  | C++/容器运行时支持 — call 0x1004b7b9 | 归档（运行时支持，随调用者） |
| 0x10040D10 | sub_10040D10 | 80 | driver_support |  | C++/容器运行时支持 — call 0x100430b0, 0x1004ef19 | 归档（运行时支持，随调用者） |
| 0x10040D60 | sub_10040D60 | 206 | driver_support |  | C++/容器运行时支持 — call 0x10042fd0, 0x1004f0cc | 归档（运行时支持，随调用者） |
| 0x10040E30 | sub_10040E30 | 261 | driver_support |  | C++/容器运行时支持 — call 0x10042fd0, 0x1004ecfc, 0x1004f707 | 归档（运行时支持，随调用者） |
| 0x10040F40 | sub_10040F40 | 446 | driver_support |  | C++/容器运行时支持 — call 0x10046b30, 0x1004ecc2 | 归档（运行时支持，随调用者） |
| 0x10041100 | sub_10041100 | 493 | driver_support |  | C++/容器运行时支持 — call 0x10046b30, 0x1004f2db | 归档（运行时支持，随调用者） |
| 0x100412F0 | sub_100412F0 | 833 | driver_support |  | C++/容器运行时支持 — call 0x100268a0, 0x10040c60, 0x10043750 | 归档（运行时支持，随调用者） |
| 0x10041640 | sub_10041640 | 61 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10041680 | sub_10041680 | 165 | driver_support |  | C++/容器运行时支持 — call 0x1004f059 | 归档（运行时支持，随调用者） |
| 0x10041730 | sub_10041730 | 398 | driver_support |  | C++/容器运行时支持 — call 0x10044e70, 0x1004e6f5, 0x1004ecc2 | 归档（运行时支持，随调用者） |
| 0x100418C0 | sub_100418C0 | 15 | driver_support |  | C++/容器运行时支持 — call 0x1004e9fc | 归档（运行时支持，随调用者） |
| 0x100418D0 | sub_100418D0 | 15 | driver_support |  | C++/容器运行时支持 — call 0x1004e9e8 | 归档（运行时支持，随调用者） |
| 0x100418E0 | sub_100418E0 | 158 | driver_support |  | C++/容器运行时支持 — call 0x10043190, 0x10044e70, 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10041990 | sub_10041990 | 248 | driver_support |  | C++/容器运行时支持 — call 0x10042150, 0x10042980, 0x10043290 | 归档（运行时支持，随调用者） |
| 0x10041A90 | sub_10041A90 | 398 | driver_support |  | C++/容器运行时支持 — call 0x100271e0, 0x10042150, 0x10042980 | 归档（运行时支持，随调用者） |
| 0x10041C20 | sub_10041C20 | 290 | driver_support |  | C++/容器运行时支持 — call 0x100271e0, 0x10042150, 0x10042980 | 归档（运行时支持，随调用者） |
| 0x10041D50 | sub_10041D50 | 28 | driver_support |  | C++/容器运行时支持 — caller 0x10042c00 | 归档（运行时支持，随调用者） |
| 0x10041D70 | nullsub_2 | 3 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10041D80 | sub_10041D80 | 3 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10041D90 | sub_10041D90 | 5 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10041DA0 | sub_10041DA0 | 42 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10041DD0 | sub_10041DD0 | 42 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10041E00 | sub_10041E00 | 222 | driver_support |  | C++/容器运行时支持 — call 0x10046b30 | 归档（运行时支持，随调用者） |
| 0x10041EE0 | sub_10041EE0 | 220 | driver_support |  | C++/容器运行时支持 — call 0x10046b30 | 归档（运行时支持，随调用者） |
| 0x10041FC0 | sub_10041FC0 | 37 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10041FF0 | sub_10041FF0 | 4 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10042000 | sub_10042000 | 5 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10042010 | sub_10042010 | 6 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10042020 | nullsub_1 | 3 | driver_support |  | C++/容器运行时支持 — caller 0x10044477, 0x1004458a, 0x10044617 | 归档（运行时支持，随调用者） |
| 0x10042030 | sub_10042030 | 71 | driver_support |  | C++/容器运行时支持 — call 0x100447d9, 0x10044e70, 0x100462d9 | 归档（运行时支持，随调用者） |
| 0x10042080 | sub_10042080 | 165 | driver_support |  | C++/容器运行时支持 — call 0x100418e0, 0x100447d9, 0x10044e70 | 归档（运行时支持，随调用者） |
| 0x10042130 | sub_10042130 | 32 | driver_support |  | C++/容器运行时支持 — call 0x100418e0, 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10042150 | sub_10042150 | 76 | driver_support |  | C++/容器运行时支持 — call 0x10044e70, 0x100462d9, 0x10051e8e | 归档（运行时支持，随调用者） |
| 0x100421B0 | sub_100421B0 | 125 | driver_support |  | C++/容器运行时支持 — call 0x100447d9, 0x10044e70, 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10042240 | sub_10042240 | 77 | driver_support |  | C++/容器运行时支持 — call 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10042290 | sub_10042290 | 96 | driver_support |  | C++/容器运行时支持 — call 0x100447d9, 0x10044e70, 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10042300 | sub_10042300 | 57 | driver_support |  | C++/容器运行时支持 — call 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10042340 | sub_10042340 | 57 | driver_support |  | C++/容器运行时支持 — call 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10042380 | sub_10042380 | 352 | driver_support |  | C++/容器运行时支持 — call 0x100224d0, 0x10026850, 0x1004507e | 归档（运行时支持，随调用者） |
| 0x100424E0 | sub_100424E0 | 282 | driver_support |  | C++/容器运行时支持 — call 0x10026850, 0x10043f00, 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10042600 | sub_10042600 | 96 | driver_support |  | C++/容器运行时支持 — call 0x100470c0 | 归档（运行时支持，随调用者） |
| 0x10042660 | sub_10042660 | 88 | driver_support |  | C++/容器运行时支持 — call 0x100470c0 | 归档（运行时支持，随调用者） |
| 0x100426C0 | sub_100426C0 | 142 | driver_support |  | C++/容器运行时支持 — call 0x100268a0, 0x10043750, 0x10046b30 | 归档（运行时支持，随调用者） |
| 0x10042750 | sub_10042750 | 328 | driver_support |  | C++/容器运行时支持 — call 0x10026da0, 0x10026e50, 0x100443bf | 归档（运行时支持，随调用者） |
| 0x10042910 | sub_10042910 | 20 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10042930 | sub_10042930 | 18 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10042950 | sub_10042950 | 28 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10042970 | sub_10042970 | 3 | driver_support |  | C++/容器运行时支持 | 归档（运行时支持，随调用者） |
| 0x10042980 | sub_10042980 | 69 | driver_support |  | C++/容器运行时支持 — call 0x10044e70, 0x100462d9 | 归档（运行时支持，随调用者） |
| 0x100429D0 | sub_100429D0 | 83 | driver_support |  | C++/容器运行时支持 — caller 0x10033ac0, 0x100439a0 | 归档（运行时支持，随调用者） |
| 0x10042A30 | sub_10042A30 | 106 | driver_support |  | C++/容器运行时支持 — call 0x10026850, 0x10043cc0, 0x10043d50 | 归档（运行时支持，随调用者） |
| 0x10042AA0 | sub_10042AA0 | 349 | driver_support |  | C++/容器运行时支持 — call 0x100268a0, 0x10043750, 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10042C00 | sub_10042C00 | 840 | driver_support |  | C++/容器运行时支持 — call 0x10026f60, 0x100271e0, 0x1003e0d0 | 归档（运行时支持，随调用者） |
| 0x10042F50 | sub_10042F50 | 117 | driver_support |  | C++/容器运行时支持 — caller 0x10040cc0, 0x10042c00 | 归档（运行时支持，随调用者） |
| 0x10042FD0 | sub_10042FD0 | 210 | driver_support |  | C++/容器运行时支持 — call 0x10044e70, 0x1004ecc2 | 归档（运行时支持，随调用者） |
| 0x100430B0 | sub_100430B0 | 215 | driver_support |  | C++/容器运行时支持 — call 0x1004e9a2 | 归档（运行时支持，随调用者） |
| 0x10043190 | sub_10043190 | 223 | driver_support |  | C++/容器运行时支持 — call 0x10042fd0, 0x1004b931 | 归档（运行时支持，随调用者） |
| 0x10043270 | sub_10043270 | 28 | driver_support |  | C++/容器运行时支持 — caller 0x10041c20 | 归档（运行时支持，随调用者） |
| 0x10043290 | sub_10043290 | 31 | driver_support |  | C++/容器运行时支持 — caller 0x10041990 | 归档（运行时支持，随调用者） |
| 0x100432B0 | sub_100432B0 | 35 | driver_support |  | C++/容器运行时支持 — call 0x100271e0 | 归档（运行时支持，随调用者） |
| 0x100432E0 | sub_100432E0 | 33 | driver_support |  | C++/容器运行时支持 — call 0x100450ae | 归档（运行时支持，随调用者） |
| 0x10043310 | sub_10043310 | 77 | driver_support |  | C++/容器运行时支持 — caller 0x100362a0, 0x100409b0 | 归档（运行时支持，随调用者） |
| 0x10043360 | sub_10043360 | 434 | driver_support |  | C++/容器运行时支持 — call 0x100224d0, 0x10026850, 0x1004507e | 归档（运行时支持，随调用者） |
| 0x10043520 | sub_10043520 | 469 | driver_support |  | C++/容器运行时支持 — call 0x100224d0, 0x10026850, 0x1004507e | 归档（运行时支持，随调用者） |
| 0x10043700 | sub_10043700 | 77 | driver_support |  | C++/容器运行时支持 — caller 0x10027330, 0x100316d0, 0x10031e10 | 归档（运行时支持，随调用者） |
| 0x10043750 | sub_10043750 | 93 | driver_support |  | C++/容器运行时支持 — call 0x100224d0, 0x1004507e, 0x1004e3b9 | 归档（运行时支持，随调用者） |
| 0x100437B0 | sub_100437B0 | 489 | driver_support |  | C++/容器运行时支持 — caller 0x100362a0, 0x100409b0, 0x10040b80 | 归档（运行时支持，随调用者） |
| 0x100439A0 | sub_100439A0 | 788 | driver_support |  | C++/容器运行时支持 — call 0x100429d0, 0x10043f80, 0x10043fe0 | 归档（运行时支持，随调用者） |
| 0x10043CC0 | sub_10043CC0 | 138 | driver_support |  | C++/容器运行时支持 — call 0x100224d0, 0x1004507e, 0x1004e3b9 | 归档（运行时支持，随调用者） |
| 0x10043D50 | sub_10043D50 | 69 | driver_support |  | C++/容器运行时支持 — call 0x100450ae, 0x1004e3b9 | 归档（运行时支持，随调用者） |
| 0x10043DA0 | sub_10043DA0 | 139 | driver_support |  | C++/容器运行时支持 — call 0x100271e0, 0x10044030, 0x10044e70 | 归档（运行时支持，随调用者） |
| 0x10043E30 | sub_10043E30 | 84 | driver_support |  | C++/容器运行时支持 — caller 0x10042c00 | 归档（运行时支持，随调用者） |
| 0x10043E90 | sub_10043E90 | 104 | driver_support |  | C++/容器运行时支持 — caller 0x10042c00 | 归档（运行时支持，随调用者） |
| 0x10043F00 | sub_10043F00 | 86 | driver_support |  | C++/容器运行时支持 — call 0x100224d0, 0x1004507e, 0x1004e3b9 | 归档（运行时支持，随调用者） |
| 0x10043F80 | sub_10043F80 | 83 | driver_support |  | C++/容器运行时支持 — caller 0x100439a0 | 归档（运行时支持，随调用者） |
| 0x10043FE0 | sub_10043FE0 | 79 | driver_support |  | C++/容器运行时支持 — caller 0x100439a0 | 归档（运行时支持，随调用者） |
| 0x10044030 | sub_10044030 | 318 | driver_support |  | C++/容器运行时支持 — call 0x100271e0, 0x10042980, 0x100432b0 | 归档（运行时支持，随调用者） |
| 0x10044170 | sub_10044170 | 96 | driver_support |  | C++/容器运行时支持 — call 0x100441e0, 0x100447a1, 0x10044e70 | 归档（运行时支持，随调用者） |
| 0x100441E0 | sub_100441E0 | 129 | driver_support |  | C++/容器运行时支持 — call 0x100271e0, 0x10044e70, 0x100462d9 | 归档（运行时支持，随调用者） |
| 0x10044266 | sub_10044266 | 8 | cpp_runtime |  | C++/容器运行时支持 — call 0x10042080 | 归档（运行时/清理） |
| 0x1004426E | sub_1004426E | 8 | cpp_runtime |  | C++/容器运行时支持 — call 0x100421b0 | 归档（运行时/清理） |
| 0x10044276 | sub_10044276 | 30 | cpp_runtime |  | C++/容器运行时支持 — bad allocation | 归档（运行时/清理） |
| 0x10044294 | sub_10044294 | 27 | cpp_runtime |  | C++/容器运行时支持 — call 0x10022420 | 归档（运行时/清理） |
| 0x100442AF | sub_100442AF | 31 | cpp_runtime |  | C++/容器运行时支持 — call 0x10026860 | 归档（运行时/清理） |
| 0x100442CE | sub_100442CE | 27 | cpp_runtime |  | C++/容器运行时支持 — call 0x10022420 | 归档（运行时/清理） |
| 0x100442E9 | sub_100442E9 | 31 | cpp_runtime |  | C++/容器运行时支持 — call 0x10026860 | 归档（运行时/清理） |
| 0x10044308 | sub_10044308 | 45 | cpp_runtime |  | C++/容器运行时支持 — call 0x100450ae, 0x10046a7e | 归档（运行时/清理） |
| 0x10044335 | sub_10044335 | 29 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044276, 0x10046ac3 | 归档（运行时/清理） |
| 0x10044352 | sub_10044352 | 32 | cpp_runtime |  | C++/容器运行时支持 — call 0x100442af, 0x10046ac3 | 归档（运行时/清理） |
| 0x10044372 | sub_10044372 | 32 | cpp_runtime |  | C++/容器运行时支持 — call 0x100442e9, 0x10046ac3 | 归档（运行时/清理） |
| 0x10044392 | sub_10044392 | 45 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044ba1 | 归档（运行时/清理） |
| 0x100443BF | sub_100443BF | 49 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044bb6, 0x1004f81b | 归档（运行时/清理） |
| 0x10044417 | sub_10044417 | 31 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044bc4, 0x1004f804 | 归档（运行时/清理） |
| 0x10044436 | sub_10044436 | 65 | cpp_runtime |  | C++/容器运行时支持 — call 0x100444ec | 归档（运行时/清理） |
| 0x10044477 | sub_10044477 | 49 | cpp_runtime |  | C++/容器运行时支持 — call 0x10042020 | 归档（运行时/清理） |
| 0x100444CC | sub_100444CC | 32 | cpp_runtime |  | C++/容器运行时支持 — call 0x10040c40, 0x10044617 | 归档（运行时/清理） |
| 0x100444EC | sub_100444EC | 73 | cpp_runtime |  | C++/容器运行时支持 — call 0x10040c40, 0x10046b30, 0x1004f840 | 归档（运行时/清理） |
| 0x10044535 | sub_10044535 | 34 | cpp_runtime |  | C++/容器运行时支持 — call 0x100444cc, 0x100450ae | 归档（运行时/清理） |
| 0x10044557 | sub_10044557 | 44 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044335, 0x1004f840 | 归档（运行时/清理） |
| 0x10044584 | sub_10044584 | 6 | cpp_runtime |  | C++/容器运行时支持 — caller 0x1003e0d0, 0x10042750 | 归档（运行时/清理） |
| 0x1004458A | sub_1004458A | 141 | cpp_runtime |  | C++/容器运行时支持 — call 0x10042020, 0x100443bf, 0x10044417 | 归档（运行时/清理） |
| 0x10044617 | sub_10044617 | 113 | cpp_runtime |  | C++/容器运行时支持 — call 0x10042020, 0x100443bf, 0x10044417 | 归档（运行时/清理） |
| 0x10044688 | sub_10044688 | 76 | cpp_runtime |  | C++/容器运行时支持 — call 0x100444ec, 0x1004faa0 | 归档（运行时/清理） |
| 0x100446D4 | sub_100446D4 | 26 | cpp_runtime |  | C++/容器运行时支持 — call 0x1004faa0 | 归档（运行时/清理） |
| 0x100446EE | sub_100446EE | 35 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044436, 0x1004507e | 归档（运行时/清理） |
| 0x10044711 | sub_10044711 | 40 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044c3a | 归档（运行时/清理） |
| 0x10044739 | sub_10044739 | 59 | cpp_runtime |  | C++/容器运行时支持 — call 0x10042020 | 归档（运行时/清理） |
| 0x10044774 | sub_10044774 | 45 | cpp_runtime |  | C++/容器运行时支持 — call 0x100443bf, 0x10044417, 0x10044739 | 归档（运行时/清理） |
| 0x100447A1 | sub_100447A1 | 5 | cpp_runtime |  | C++/容器运行时支持 — call 0x100470a4 | 归档（运行时/清理） |
| 0x100447A6 | sub_100447A6 | 51 | cpp_runtime |  | C++/容器运行时支持 — call 0x10042020 | 归档（运行时/清理） |
| 0x100447D9 | sub_100447D9 | 64 | cpp_runtime |  | C++/容器运行时支持 — call 0x10026f60, 0x10044819, 0x100450ae | 归档（运行时/清理） |
| 0x10044819 | sub_10044819 | 124 | cpp_runtime |  | C++/容器运行时支持 — call 0x100447a6, 0x10044e70, 0x100450ae | 归档（运行时/清理） |
| 0x1004489A | sub_1004489A | 133 | cpp_runtime |  | C++/容器运行时支持 — call 0x1004b488, 0x1004b931, 0x1004f741 | 归档（运行时/清理） |
| 0x1004491F | sub_1004491F | 9 | cpp_runtime |  | C++/容器运行时支持 — call 0x1004489a | 归档（运行时/清理） |
| 0x10044928 | sub_10044928 | 37 | cpp_runtime |  | C++/容器运行时支持 — success | 归档（运行时/清理） |
| 0x1004494D | sub_1004494D | 110 | cpp_runtime |  | C++/容器运行时支持 — call 0x1004fad8, 0x1004fafc, 0x1004fb21 | 归档（运行时/清理） |
| 0x100449BB | sub_100449BB | 236 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044c82, 0x1004e510, 0x1004fad8 | 归档（运行时/清理） |
| 0x10044AA7 | sub_10044AA7 | 236 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044c82, 0x1004e3f0, 0x1004fad8 | 归档（运行时/清理） |
| 0x10044B93 | sub_10044B93 | 14 | cpp_runtime |  | C++/容器运行时支持 — caller 0x10068a3a, 0x10068a62 | 归档（运行时/清理） |
| 0x10044BA1 | sub_10044BA1 | 21 | cpp_runtime |  | C++/容器运行时支持 — caller 0x10044392 | 归档（运行时/清理） |
| 0x10044BB6 | sub_10044BB6 | 14 | cpp_runtime |  | C++/容器运行时支持 — caller 0x100443bf | 归档（运行时/清理） |
| 0x10044BC4 | sub_10044BC4 | 14 | cpp_runtime |  | C++/容器运行时支持 — caller 0x10044417 | 归档（运行时/清理） |
| 0x10044BD2 | sub_10044BD2 | 99 | cpp_runtime |  | C++/容器运行时支持 — call 0x10042020, 0x10044e70, 0x100462d9 | 归档（运行时/清理） |
| 0x10044C3A | sub_10044C3A | 47 | cpp_runtime |  | C++/容器运行时支持 — call 0x1005086c | 归档（运行时/清理） |
| 0x10044C69 | sub_10044C69 | 25 | cpp_runtime |  | C++/容器运行时支持 — call 0x1004ef60 | 归档（运行时/清理） |
| 0x10044C82 | sub_10044C82 | 464 | cpp_runtime |  | C++/容器运行时支持 — call 0x10044c69, 0x10044e70, 0x10045850 | 归档（运行时/清理） |
| 0x10044E52 | sub_10044E52 | 30 | cpp_runtime |  | C++/容器运行时支持 — call 0x1004ef60 | 归档（运行时/清理） |
| 0x10044E70 | @__security_check_cookie@4 | 14 | crt |  | CRT/系统库 — call 0x10044ea6 | 归档（运行时/清理） |
| 0x10044E7E | sub_10044E7E | 40 | crt |  | CRT/系统库 — caller 0x10044ea6, 0x10044fae | 归档（运行时/清理） |
| 0x10044EA6 | sub_10044EA6 | 251 | crt |  | CRT/系统库 — call 0x10044e7e | 归档（运行时/清理） |
| 0x10044FA1 | sub_10044FA1 | 13 | crt |  | CRT/系统库 — call 0x10044fae | 归档（运行时/清理） |
| 0x10044FAE | sub_10044FAE | 208 | crt |  | CRT/系统库 — call 0x10044e7e | 归档（运行时/清理） |
| 0x1004507E | sub_1004507E | 48 | crt |  | CRT/系统库 — call 0x10044335, 0x10045c48, 0x1004f840 | 归档（运行时/清理） |
| 0x100450AE | sub_100450AE | 14 | crt |  | CRT/系统库 — call 0x10045c65 | 归档（运行时/清理） |
| 0x100450BC | sub_100450BC | 35 | crt |  | CRT/系统库 — call 0x100450ae | 归档（运行时/清理） |
| 0x100450DF | sub_100450DF | 5 | crt |  | CRT/系统库 — call 0x10045c65 | 归档（运行时/清理） |
| 0x100450E4 | sub_100450E4 | 66 | crt |  | CRT/系统库 — caller 0x100452e1 | 归档（运行时/清理） |
| 0x10045126 | sub_10045126 | 50 | crt |  | CRT/系统库 — call 0x10045c6e | 归档（运行时/清理） |
| 0x10045158 | sub_10045158 | 43 | crt |  | CRT/系统库 — call 0x1004587c, 0x10045c6a, 0x10045c6e | 归档（运行时/清理） |
| 0x10045183 | sub_10045183 | 14 | crt |  | CRT/系统库 — call 0x1004525a | 归档（运行时/清理） |
| 0x10045191 | sub_10045191 | 31 | crt |  | CRT/系统库 — call 0x100486b0, 0x100486bb, 0x10051de0 | 归档（运行时/清理） |
| 0x100451B0 | sub_100451B0 | 13 | crt |  | CRT/系统库 — call 0x100486bb, 0x10051deb | 归档（运行时/清理） |
| 0x100451BD | sub_100451BD | 52 | crt |  | CRT/系统库 — call 0x10042020, 0x10045c6e, 0x10050ff7 | 归档（运行时/清理） |
| 0x100451F1 | sub_100451F1 | 35 | crt |  | CRT/系统库 — call 0x10045c6e, 0x10051292, 0x10051476 | 归档（运行时/清理） |
| 0x10045214 | sub_10045214 | 13 | crt |  | CRT/系统库 — call 0x10048893, 0x10051e23 | 归档（运行时/清理） |
| 0x10045221 | sub_10045221 | 57 | crt |  | CRT/系统库 — call 0x1004587c, 0x10048691, 0x100486c3 | 归档（运行时/清理） |
| 0x1004525A | sub_1004525A | 135 | crt |  | CRT/系统库 — call 0x10045c6e, 0x10045c7a, 0x10051c77 | 归档（运行时/清理） |
| 0x100452E1 | sub_100452E1 | 151 | crt |  | CRT/系统库 — call 0x100450e4, 0x10045da0 | 归档（运行时/清理） |
| 0x10045378 | sub_10045378 | 29 | crt |  | CRT/系统库 — call 0x10045c6e | 归档（运行时/清理） |
| 0x10045395 | sub_10045395 | 40 | crt |  | CRT/系统库 — call 0x100486c3, 0x10051df3 | 归档（运行时/清理） |
| 0x100453BD | sub_100453BD | 46 | crt |  | CRT/系统库 — call 0x10051c23, 0x10051ca0 | 归档（运行时/清理） |
| 0x100453EB | sub_100453EB | 21 | crt |  | CRT/系统库 — call 0x100453bd | 归档（运行时/清理） |
| 0x10045400 | sub_10045400 | 83 | crt |  | CRT/系统库 — call 0x10044e70, 0x10045de5, 0x100462d9 | 归档（运行时/清理） |
| 0x10045458 | sub_10045458 | 83 | crt |  | CRT/系统库 — call 0x10045191, 0x100451b0, 0x100454ab | 归档（运行时/清理） |
| 0x100454AB | sub_100454AB | 266 | crt |  | CRT/系统库 — call 0x10042020, 0x10045126, 0x10045158 | 归档（运行时/清理） |
| 0x100455B5 | sub_100455B5 | 183 | crt |  | CRT/系统库 — call 0x10045126, 0x100451f1, 0x10045214 | 归档（运行时/清理） |
| 0x1004566C | sub_1004566C | 270 | crt |  | CRT/系统库 — call 0x10021c80, 0x100451bd, 0x10045458 | 归档（运行时/清理） |
| 0x1004577A | sub_1004577A | 43 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x100457A5 | DllEntryPoint | 35 | crt | DllEntryPoint | THRASH ABI 导出 — call 0x1004566c, 0x10045e3b | 归档（运行时/清理） |
| 0x100457C8 | __EH_epilog3 | 20 | crt |  | CRT/系统库 — caller 0x1004458a, 0x1005192a, 0x10051c39 | 归档（运行时/清理） |
| 0x100457DC | __EH_prolog3 | 51 | crt |  | CRT/系统库 — caller 0x1004458a, 0x1005192a, 0x10051c39 | 归档（运行时/清理） |
| 0x1004580F | __EH_prolog3_catch | 54 | crt |  | CRT/系统库 — caller 0x100493a5 | 归档（运行时/清理） |
| 0x10045850 | __alloca_probe_16 | 22 | crt |  | CRT/系统库 — call 0x10045f20 | 归档（运行时/清理） |
| 0x10045866 | __alloca_probe_8 | 22 | crt |  | CRT/系统库 — call 0x10045f20 | 归档（运行时/清理） |
| 0x1004587C | sub_1004587C | 794 | crt |  | CRT/系统库 — caller 0x10045158, 0x10045221 | 归档（运行时/清理） |
| 0x10045BA0 | sub_10045BA0 | 52 | crt |  | CRT/系统库 — caller 0x10002f10, 0x10007a70, 0x10007d00 | 归档（运行时/清理） |
| 0x10045BE0 | sub_10045BE0 | 104 | crt |  | CRT/系统库 — caller 0x100055f0, 0x10006230, 0x100065b0 | 归档（运行时/清理） |
| 0x10045C48 | sub_10045C48 | 29 | crt |  | CRT/系统库 — call 0x100224b0, 0x10046ac3 | 归档（运行时/清理） |
| 0x10045C65 | sub_10045C65 | 5 | crt |  | CRT/系统库 — call 0x1004ef60 | 归档（运行时/清理） |
| 0x10045C6A | sub_10045C6A | 4 | crt |  | CRT/系统库 — caller 0x10045158 | 归档（运行时/清理） |
| 0x10045C6E | sub_10045C6E | 12 | crt |  | CRT/系统库 — caller 0x10045126, 0x10045158, 0x100451bd | 归档（运行时/清理） |
| 0x10045C7A | sub_10045C7A | 277 | crt |  | CRT/系统库 — call 0x10045d8f, 0x100470c0 | 归档（运行时/清理） |
| 0x10045D8F | sub_10045D8F | 11 | crt |  | CRT/系统库 — caller 0x10045c7a, 0x1004e1ad | 归档（运行时/清理） |
| 0x10045DA0 | __SEH_prolog4 | 69 | crt |  | CRT/系统库 — caller 0x100452e1, 0x100454ab, 0x100455b5 | 归档（运行时/清理） |
| 0x10045DE5 | sub_10045DE5 | 9 | crt |  | CRT/系统库 — call 0x1004507e | 归档（运行时/清理） |
| 0x10045DEE | sub_10045DEE | 77 | crt |  | CRT/系统库 — caller 0x10045e3b | 归档（运行时/清理） |
| 0x10045E3B | sub_10045E3B | 75 | crt |  | CRT/系统库 — call 0x10045dee | 归档（运行时/清理） |
| 0x10045E86 | sub_10045E86 | 12 | crt |  | CRT/系统库 — caller 0x100454ab | 归档（运行时/清理） |
| 0x10045E92 | sub_10045E92 | 12 | crt |  | CRT/系统库 — call 0x1004871e | 归档（运行时/清理） |
| 0x10045E9E | sub_10045E9E | 6 | crt |  | CRT/系统库 — caller 0x10045ea4 | 归档（运行时/清理） |
| 0x10045EA4 | sub_10045EA4 | 29 | crt |  | CRT/系统库 — call 0x10021cc0, 0x10045e9e | 归档（运行时/清理） |
| 0x10045EC1 | sub_10045EC1 | 6 | crt |  | CRT/系统库 — caller 0x100454ab | 归档（运行时/清理） |
| 0x10045EC7 | sub_10045EC7 | 44 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x10045EF3 | sub_10045EF3 | 44 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x10045F20 | __alloca_probe | 43 | crt |  | CRT/系统库 — caller 0x1000cf10, 0x10013560, 0x10036ec0 | 归档（运行时/清理） |
| 0x10045F4B | sub_10045F4B | 110 | crt |  | CRT/系统库 — call 0x1005086c | 归档（运行时/清理） |
| 0x10045FBA | sub_10045FBA | 96 | crt |  | CRT/系统库 — call 0x10049600 | 归档（运行时/清理） |
| 0x1004601A | sub_1004601A | 255 | crt |  | CRT/系统库 — call 0x10048788, 0x10051eca, 0x1006437c | 归档（运行时/清理） |
| 0x10046119 | ?_JumpToContinuation@@YGXPAXPAUEHRegistrationNode@@@Z | 43 | crt |  | CRT/系统库 — caller 0x10048a8b | 归档（运行时/清理） |
| 0x10046149 | sub_10046149 | 84 | crt |  | CRT/系统库 — caller 0x1004623a, 0x10048a8b, 0x10048b0c | 归档（运行时/清理） |
| 0x1004619D | sub_1004619D | 49 | crt |  | CRT/系统库 — call 0x10044e70, 0x10049175 | 归档（运行时/清理） |
| 0x100461CE | __CreateFrameInfo | 36 | crt |  | CRT/系统库 — call 0x10048788 | 归档（运行时/清理） |
| 0x100461F2 | sub_100461F2 | 71 | crt |  | CRT/系统库 — call 0x10048788, 0x1005086c | 归档（运行时/清理） |
| 0x1004623A | sub_1004623A | 159 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004601a, 0x10046149 | 归档（运行时/清理） |
| 0x100462D9 | ___CxxFrameHandler3 | 54 | crt |  | CRT/系统库 — call 0x10049175 | 归档（运行时/清理） |
| 0x10046310 | sub_10046310 | 50 | crt |  | CRT/系统库 — call 0x10044e70 | 归档（运行时/清理） |
| 0x10046350 | SEH_10013560 | 350 | crt |  | CRT/系统库 — call 0x10042020, 0x10046310, 0x100464ae | 归档（运行时/清理） |
| 0x100464AE | sub_100464AE | 168 | crt |  | CRT/系统库 — call 0x10042020, 0x10045da0, 0x10046556 | 归档（运行时/清理） |
| 0x10046556 | sub_10046556 | 13 | crt |  | CRT/系统库 — caller 0x100464ae | 归档（运行时/清理） |
| 0x10046563 | sub_10046563 | 87 | crt |  | CRT/系统库 — call 0x10048788, 0x10051e8e | 归档（运行时/清理） |
| 0x100465BB | sub_100465BB | 38 | crt |  | CRT/系统库 — call 0x10048788 | 归档（运行时/清理） |
| 0x100465E1 | sub_100465E1 | 37 | crt |  | CRT/系统库 — caller 0x100488b1, 0x100489ef | 归档（运行时/清理） |
| 0x10046606 | sub_10046606 | 85 | crt |  | CRT/系统库 — call 0x10048788, 0x10051e8e | 归档（运行时/清理） |
| 0x10046670 | sub_10046670 | 311 | crt |  | CRT/系统库 — caller 0x10001650, 0x1001dc20, 0x10028850 | 归档（运行时/清理） |
| 0x100467B0 | sub_100467B0 | 619 | crt |  | CRT/系统库 — call 0x1004985e | 归档（运行时/清理） |
| 0x10046A1B | sub_10046A1B | 99 | crt |  | CRT/系统库 — call 0x10049da0, 0x1004ef60, 0x1004f840 | 归档（运行时/清理） |
| 0x10046A7E | sub_10046A7E | 34 | crt |  | CRT/系统库 — call 0x1004ef60 | 归档（运行时/清理） |
| 0x10046AA0 | sub_10046AA0 | 7 | crt |  | CRT/系统库 — caller 0x10046aa7 | 归档（运行时/清理） |
| 0x10046AA7 | sub_10046AA7 | 27 | crt |  | CRT/系统库 — call 0x10042020, 0x10046aa0, 0x1005086c | 归档（运行时/清理） |
| 0x10046AC3 | sub_10046AC3 | 109 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x10046B30 | sub_10046B30 | 1396 | crt |  | CRT/系统库 — caller 0x10001220, 0x1000aa60, 0x1000cb50 | 归档（运行时/清理） |
| 0x100470A4 | sub_100470A4 | 20 | crt |  | CRT/系统库 — call 0x10048828 | 归档（运行时/清理） |
| 0x100470C0 | sub_100470C0 | 346 | crt |  | CRT/系统库 — caller 0x10001650, 0x10001730, 0x10007740 | 归档（运行时/清理） |
| 0x10047220 | sub_10047220 | 173 | crt |  | CRT/系统库 — caller 0x1001ac90 | 归档（运行时/清理） |
| 0x100472CD | sub_100472CD | 4929 | crt |  | CRT/系统库 — caller 0x10054568 | 归档（运行时/清理） |
| 0x10048691 | sub_10048691 | 31 | crt |  | CRT/系统库 — call 0x10048860, 0x1004991b, 0x10049957 | 归档（运行时/清理） |
| 0x100486B0 | sub_100486B0 | 11 | crt |  | CRT/系统库 — call 0x10048796 | 归档（运行时/清理） |
| 0x100486BB | sub_100486BB | 8 | crt |  | CRT/系统库 — call 0x1004875d | 归档（运行时/清理） |
| 0x100486C3 | sub_100486C3 | 23 | crt |  | CRT/系统库 — call 0x10048893, 0x10049957 | 归档（运行时/清理） |
| 0x100486E2 | sub_100486E2 | 60 | crt |  | CRT/系统库 — caller 0x100491b7 | 归档（运行时/清理） |
| 0x1004871E | sub_1004871E | 35 | crt |  | CRT/系统库 — call 0x1004ef60 | 归档（运行时/清理） |
| 0x10048741 | sub_10048741 | 28 | crt |  | CRT/系统库 — call 0x1004ef60 | 归档（运行时/清理） |
| 0x1004875D | sub_1004875D | 43 | crt |  | CRT/系统库 — call 0x10048741, 0x10049ae7, 0x10049b22 | 归档（运行时/清理） |
| 0x10048788 | sub_10048788 | 14 | crt |  | CRT/系统库 — call 0x10048796, 0x1005086c | 归档（运行时/清理） |
| 0x10048796 | sub_10048796 | 146 | crt |  | CRT/系统库 — call 0x10049ae7, 0x10049b22, 0x1004ef60 | 归档（运行时/清理） |
| 0x10048828 | sub_10048828 | 56 | crt |  | CRT/系统库 — call 0x10049ae7 | 归档（运行时/清理） |
| 0x10048860 | sub_10048860 | 51 | crt |  | CRT/系统库 — call 0x10048893, 0x10049a71, 0x10049b22 | 归档（运行时/清理） |
| 0x10048893 | sub_10048893 | 30 | crt |  | CRT/系统库 — call 0x10049aac | 归档（运行时/清理） |
| 0x100488B1 | sub_100488B1 | 318 | crt |  | CRT/系统库 — call 0x10042020, 0x10045da0, 0x100465e1 | 归档（运行时/清理） |
| 0x100489EF | sub_100489EF | 156 | crt |  | CRT/系统库 — call 0x10045da0, 0x100465e1, 0x100488b1 | 归档（运行时/清理） |
| 0x10048A8B | sub_10048A8B | 129 | crt |  | CRT/系统库 — call 0x10046119, 0x10046149, 0x100489ef | 归档（运行时/清理） |
| 0x10048B0C | sub_10048B0C | 930 | crt |  | CRT/系统库 — call 0x10045f4b, 0x10046149, 0x100464ae | 归档（运行时/清理） |
| 0x10048EAF | sub_10048EAF | 309 | crt |  | CRT/系统库 — call 0x10045f4b, 0x1004601a, 0x10048788 | 归档（运行时/清理） |
| 0x10048FE5 | sub_10048FE5 | 142 | crt |  | CRT/系统库 — caller 0x10048b0c, 0x10049537 | 归档（运行时/清理） |
| 0x10049073 | sub_10049073 | 258 | crt |  | CRT/系统库 — call 0x10042020, 0x10048788, 0x10048b0c | 归档（运行时/清理） |
| 0x10049175 | sub_10049175 | 9 | crt |  | CRT/系统库 — call 0x10049073 | 归档（运行时/清理） |
| 0x1004917E | sub_1004917E | 27 | crt |  | CRT/系统库 — call 0x10022420 | 归档（运行时/清理） |
| 0x10049199 | sub_10049199 | 30 | crt |  | CRT/系统库 — bad exception | 归档（运行时/清理） |
| 0x100491B7 | sub_100491B7 | 31 | crt |  | CRT/系统库 — call 0x100486e2 | 归档（运行时/清理） |
| 0x100491D6 | sub_100491D6 | 463 | crt |  | CRT/系统库 — call 0x10045da0, 0x10045fba, 0x100461ce | 归档（运行时/清理） |
| 0x100493A5 | sub_100493A5 | 60 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004580f, 0x100462d9 | 归档（运行时/清理） |
| 0x100493E7 | sub_100493E7 | 74 | crt |  | CRT/系统库 — call 0x10048788 | 归档（运行时/清理） |
| 0x10049431 | sub_10049431 | 24 | crt |  | CRT/系统库 — call 0x10049449 | 归档（运行时/清理） |
| 0x10049449 | sub_10049449 | 238 | crt |  | CRT/系统库 — call 0x10045da0, 0x10046606, 0x10048788 | 归档（运行时/清理） |
| 0x10049537 | sub_10049537 | 153 | crt |  | CRT/系统库 — call 0x10048fe5, 0x1005086c | 归档（运行时/清理） |
| 0x100495D1 | sub_100495D1 | 16 | crt |  | CRT/系统库 — caller 0x100489ef | 归档（运行时/清理） |
| 0x100495E1 | sub_100495E1 | 19 | crt |  | CRT/系统库 — caller 0x100489ef | 归档（运行时/清理） |
| 0x100495F4 | sub_100495F4 | 11 | crt |  | CRT/系统库 — caller 0x10048b0c | 归档（运行时/清理） |
| 0x10049600 | sub_10049600 | 76 | crt |  | CRT/系统库 — call 0x10049bf0 | 归档（运行时/清理） |
| 0x1004964C | sub_1004964C | 48 | crt |  | CRT/系统库 — caller 0x10046350, 0x10049073 | 归档（运行时/清理） |
| 0x10049680 | sub_10049680 | 159 | crt |  | CRT/系统库 — call 0x10049c00, 0x10049c20 | 归档（运行时/清理） |
| 0x10049720 | sub_10049720 | 70 | crt |  | CRT/系统库 — call 0x10044e70, 0x10049680 | 归档（运行时/清理） |
| 0x10049770 | sub_10049770 | 23 | crt |  | CRT/系统库 — caller 0x10046350 | 归档（运行时/清理） |
| 0x10049790 | sub_10049790 | 25 | crt |  | CRT/系统库 — call 0x10049c00 | 归档（运行时/清理） |
| 0x100497B0 | sub_100497B0 | 26 | crt |  | CRT/系统库 — caller 0x10046350 | 归档（运行时/清理） |
| 0x100497D0 | sub_100497D0 | 23 | crt |  | CRT/系统库 — call 0x10049680 | 归档（运行时/清理） |
| 0x1004985E | sub_1004985E | 189 | crt |  | CRT/系统库 — caller 0x100467b0 | 归档（运行时/清理） |
| 0x1004991B | sub_1004991B | 60 | crt |  | CRT/系统库 — call 0x10049957, 0x10049b60 | 归档（运行时/清理） |
| 0x10049957 | sub_10049957 | 47 | crt |  | CRT/系统库 — caller 0x10048691, 0x100486c3, 0x1004991b | 归档（运行时/清理） |
| 0x10049986 | sub_10049986 | 160 | crt |  | CRT/系统库 — call 0x10049a26 | 归档（运行时/清理） |
| 0x10049A26 | sub_10049A26 | 75 | crt |  | CRT/系统库 — api-ms- | 归档（运行时/清理） |
| 0x10049A71 | sub_10049A71 | 59 | crt |  | CRT/系统库 — FlsAlloc | 归档（运行时/清理） |
| 0x10049AAC | sub_10049AAC | 59 | crt |  | CRT/系统库 — FlsFree | 归档（运行时/清理） |
| 0x10049AE7 | sub_10049AE7 | 59 | crt |  | CRT/系统库 — FlsGetValue | 归档（运行时/清理） |
| 0x10049B22 | sub_10049B22 | 62 | crt |  | CRT/系统库 — FlsSetValue | 归档（运行时/清理） |
| 0x10049B60 | sub_10049B60 | 71 | crt |  | CRT/系统库 — InitializeCriticalSectionEx | 归档（运行时/清理） |
| 0x10049BA7 | sub_10049BA7 | 28 | crt |  | CRT/系统库 — call 0x10042020, 0x10048788, 0x10051e8e | 归档（运行时/清理） |
| 0x10049BC4 | sub_10049BC4 | 29 | crt |  | CRT/系统库 — caller 0x10048b0c, 0x100491d6, 0x10049449 | 归档（运行时/清理） |
| 0x10049BE1 | sub_10049BE1 | 14 | crt |  | CRT/系统库 — caller 0x10048a8b, 0x10049449 | 归档（运行时/清理） |
| 0x10049BF0 | sub_10049BF0 | 12 | crt |  | CRT/系统库 — call 0x10049c00 | 归档（运行时/清理） |
| 0x10049C00 | sub_10049C00 | 31 | crt |  | CRT/系统库 — caller 0x10049680, 0x10049790, 0x10049bf0 | 归档（运行时/清理） |
| 0x10049C20 | sub_10049C20 | 3 | crt |  | CRT/系统库 — caller 0x10049680 | 归档（运行时/清理） |
| 0x10049C30 | sub_10049C30 | 117 | crt |  | CRT/系统库 — call 0x10051fe0, 0x100521f0, 0x10052a70 | 归档（运行时/清理） |
| 0x10049CB0 | sub_10049CB0 | 31 | crt |  | CRT/系统库 — caller 0x10004490, 0x10004570, 0x100047e0 | 归档（运行时/清理） |
| 0x10049CD0 | sub_10049CD0 | 193 | crt |  | CRT/系统库 — call 0x10050140 | 归档（运行时/清理） |
| 0x10049DA0 | sub_10049DA0 | 143 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x10049E30 | sub_10049E30 | 41 | crt |  | CRT/系统库 — call 0x10052cd0 | 归档（运行时/清理） |
| 0x10049E59 | sub_10049E59 | 52 | crt |  | CRT/系统库 — caller 0x10049ea8, 0x1004a0f3, 0x1004bbf9 | 归档（运行时/清理） |
| 0x10049E8D | sub_10049E8D | 27 | crt |  | CRT/系统库 — caller 0x1004a9bf | 归档（运行时/清理） |
| 0x10049EA8 | sub_10049EA8 | 587 | crt |  | CRT/系统库 — call 0x10049e59, 0x1004a86c, 0x1004a8d0 | 归档（运行时/清理） |
| 0x1004A0F3 | sub_1004A0F3 | 1571 | crt |  | CRT/系统库 — call 0x10049e59, 0x1004a895, 0x1004a8d0 | 归档（运行时/清理） |
| 0x1004A720 | sub_1004A720 | 93 | crt |  | CRT/系统库 — caller 0x1004a9bf, 0x1004b360, 0x1004b3a1 | 归档（运行时/清理） |
| 0x1004A780 | sub_1004A780 | 60 | crt |  | CRT/系统库 — call 0x1004a810 | 归档（运行时/清理） |
| 0x1004A7C0 | sub_1004A7C0 | 77 | crt |  | CRT/系统库 — call 0x100535df | 归档（运行时/清理） |
| 0x1004A810 | sub_1004A810 | 91 | crt |  | CRT/系统库 — call 0x1005086c, 0x100535df | 归档（运行时/清理） |
| 0x1004A86C | sub_1004A86C | 41 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1004A895 | sub_1004A895 | 46 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1004A8D0 | sub_1004A8D0 | 91 | crt |  | CRT/系统库 — call 0x1004a810, 0x10053049, 0x100530a7 | 归档（运行时/清理） |
| 0x1004A92B | sub_1004A92B | 27 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1004A946 | sub_1004A946 | 34 | crt |  | CRT/系统库 — caller 0x1004a968, 0x1004c87a, 0x1004cb22 | 归档（运行时/清理） |
| 0x1004A968 | sub_1004A968 | 87 | crt |  | CRT/系统库 — call 0x1004a946, 0x1004fad8, 0x10052f51 | 归档（运行时/清理） |
| 0x1004A9BF | sub_1004A9BF | 70 | crt |  | CRT/系统库 — call 0x10049e8d, 0x10049ea8, 0x1004a720 | 归档（运行时/清理） |
| 0x1004AA10 | sub_1004AA10 | 147 | crt |  | CRT/系统库 — call 0x1005301c, 0x1005307a, 0x10053502 | 归档（运行时/清理） |
| 0x1004AAB0 | sub_1004AAB0 | 40 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1004AAE0 | sub_1004AAE0 | 120 | crt |  | CRT/系统库 — call 0x1004aab0, 0x1004ab60 | 归档（运行时/清理） |
| 0x1004AB60 | sub_1004AB60 | 288 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x1005301c | 归档（运行时/清理） |
| 0x1004AC80 | sub_1004AC80 | 128 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004ad93, 0x1004e32c | 归档（运行时/清理） |
| 0x1004AD00 | sub_1004AD00 | 147 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004adc5, 0x1004e32c | 归档（运行时/清理） |
| 0x1004AD93 | sub_1004AD93 | 50 | crt |  | CRT/系统库 — call 0x1004adc5 | 归档（运行时/清理） |
| 0x1004ADC5 | sub_1004ADC5 | 417 | crt |  | CRT/系统库 — call 0x1004af66, 0x1004b131, 0x1004b2f7 | 归档（运行时/清理） |
| 0x1004AF66 | sub_1004AF66 | 459 | crt |  | CRT/系统库 — call 0x1004b2f7, 0x10054d40, 0x10054f4f | 归档（运行时/清理） |
| 0x1004B131 | sub_1004B131 | 454 | crt |  | CRT/系统库 — call 0x10044e70, 0x10045f20, 0x10054d40 | 归档（运行时/清理） |
| 0x1004B2F7 | sub_1004B2F7 | 105 | crt |  | CRT/系统库 — caller 0x1004adc5, 0x1004af66 | 归档（运行时/清理） |
| 0x1004B360 | sub_1004B360 | 54 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004ad00 | 归档（运行时/清理） |
| 0x1004B396 | sub_1004B396 | 11 | crt |  | CRT/系统库 — call 0x1004adc5 | 归档（运行时/清理） |
| 0x1004B3A1 | sub_1004B3A1 | 48 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004ac80 | 归档（运行时/清理） |
| 0x1004B3D1 | sub_1004B3D1 | 183 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e3a9, 0x1004e9fc | 归档（运行时/清理） |
| 0x1004B488 | sub_1004B488 | 11 | crt |  | CRT/系统库 — call 0x1004b3d1 | 归档（运行时/清理） |
| 0x1004B493 | sub_1004B493 | 23 | crt |  | CRT/系统库 — call 0x1004b3d1 | 归档（运行时/清理） |
| 0x1004B4AA | sub_1004B4AA | 140 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004b68e, 0x1004b74b | 归档（运行时/清理） |
| 0x1004B536 | sub_1004B536 | 172 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004b4aa, 0x1004b68e | 归档（运行时/清理） |
| 0x1004B5E2 | sub_1004B5E2 | 96 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004b74b, 0x1004e9e8 | 归档（运行时/清理） |
| 0x1004B642 | sub_1004B642 | 76 | crt |  | CRT/系统库 — call 0x1004b536 | 归档（运行时/清理） |
| 0x1004B68E | sub_1004B68E | 49 | crt |  | CRT/系统库 — call 0x1004b6bf | 归档（运行时/清理） |
| 0x1004B6BF | sub_1004B6BF | 35 | crt |  | CRT/系统库 — caller 0x1004b68e, 0x1004b7b9 | 归档（运行时/清理） |
| 0x1004B6E2 | sub_1004B6E2 | 105 | crt |  | CRT/系统库 — call 0x10054d40, 0x10056988 | 归档（运行时/清理） |
| 0x1004B74B | sub_1004B74B | 101 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004b642 | 归档（运行时/清理） |
| 0x1004B7B0 | sub_1004B7B0 | 9 | crt |  | CRT/系统库 — call 0x1004b642 | 归档（运行时/清理） |
| 0x1004B7B9 | sub_1004B7B9 | 83 | crt |  | CRT/系统库 — call 0x1004b5e2, 0x1004b642, 0x1004b6bf | 归档（运行时/清理） |
| 0x1004B80C | sub_1004B80C | 151 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004b8a3, 0x1004e32c | 归档（运行时/清理） |
| 0x1004B8A3 | sub_1004B8A3 | 142 | crt |  | CRT/系统库 — call 0x1004b6e2, 0x1004e32c, 0x10054d40 | 归档（运行时/清理） |
| 0x1004B931 | sub_1004B931 | 48 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004b80c | 归档（运行时/清理） |
| 0x1004B961 | sub_1004B961 | 91 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004c65f, 0x1004e9e8 | 归档（运行时/清理） |
| 0x1004B9BC | sub_1004B9BC | 372 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004c5ba, 0x1004c621 | 归档（运行时/清理） |
| 0x1004BB30 | sub_1004BB30 | 24 | crt |  | CRT/系统库 — caller 0x1004be0c, 0x1004c2d1, 0x1004c333 | 归档（运行时/清理） |
| 0x1004BB48 | sub_1004BB48 | 128 | crt |  | CRT/系统库 — call 0x1004c63b, 0x10056cc0, 0x10056f50 | 归档（运行时/清理） |
| 0x1004BBC8 | sub_1004BBC8 | 49 | crt |  | CRT/系统库 — caller 0x1004d932, 0x1004db5c, 0x1004dca0 | 归档（运行时/清理） |
| 0x1004BBF9 | sub_1004BBF9 | 531 | crt |  | CRT/系统库 — call 0x10049e59, 0x1004a86c, 0x1004a92b | 归档（运行时/清理） |
| 0x1004BE0C | sub_1004BE0C | 30 | crt |  | CRT/系统库 — call 0x1004bb30 | 归档（运行时/清理） |
| 0x1004BE2A | sub_1004BE2A | 397 | crt |  | CRT/系统库 — call 0x1004bb48, 0x1004c2d1, 0x1004c42e | 归档（运行时/清理） |
| 0x1004BFB7 | sub_1004BFB7 | 397 | crt |  | CRT/系统库 — call 0x1004bb48, 0x1004c333, 0x1004c4a2 | 归档（运行时/清理） |
| 0x1004C144 | sub_1004C144 | 397 | crt |  | CRT/系统库 — call 0x1004bb48, 0x1004c3b2, 0x1004c534 | 归档（运行时/清理） |
| 0x1004C2D1 | sub_1004C2D1 | 98 | crt |  | CRT/系统库 — call 0x1004bb30 | 归档（运行时/清理） |
| 0x1004C333 | sub_1004C333 | 127 | crt |  | CRT/系统库 — call 0x1004bb30 | 归档（运行时/清理） |
| 0x1004C3B2 | sub_1004C3B2 | 124 | crt |  | CRT/系统库 — call 0x1004bb30 | 归档（运行时/清理） |
| 0x1004C42E | sub_1004C42E | 116 | crt |  | CRT/系统库 — call 0x1004bb30 | 归档（运行时/清理） |
| 0x1004C4A2 | sub_1004C4A2 | 146 | crt |  | CRT/系统库 — call 0x1004bb30, 0x10063d80 | 归档（运行时/清理） |
| 0x1004C534 | sub_1004C534 | 134 | crt |  | CRT/系统库 — call 0x1004bb30 | 归档（运行时/清理） |
| 0x1004C5BA | sub_1004C5BA | 103 | crt |  | CRT/系统库 — caller 0x1004b9bc, 0x1004c65f | 归档（运行时/清理） |
| 0x1004C621 | sub_1004C621 | 26 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x1004C63B | sub_1004C63B | 36 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x1004C65F | sub_1004C65F | 156 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004c5ba, 0x1004c621 | 归档（运行时/清理） |
| 0x1004C6FB | sub_1004C6FB | 106 | crt |  | CRT/系统库 — caller 0x1004d9a5 | 归档（运行时/清理） |
| 0x1004C765 | sub_1004C765 | 59 | crt |  | CRT/系统库 — caller 0x1004c87a, 0x1004cb22 | 归档（运行时/清理） |
| 0x1004C7A0 | sub_1004C7A0 | 98 | crt |  | CRT/系统库 — caller 0x1004d9a5 | 归档（运行时/清理） |
| 0x1004C802 | sub_1004C802 | 120 | crt |  | CRT/系统库 — call 0x1004bbf9 | 归档（运行时/清理） |
| 0x1004C87A | sub_1004C87A | 645 | crt |  | CRT/系统库 — call 0x1004a8d0, 0x1004a946, 0x1004c765 | 归档（运行时/清理） |
| 0x1004CB22 | sub_1004CB22 | 692 | crt |  | CRT/系统库 — call 0x1004a8d0, 0x1004a946, 0x1004c765 | 归档（运行时/清理） |
| 0x1004CDF6 | sub_1004CDF6 | 345 | crt |  | CRT/系统库 — call 0x1004d0a8, 0x1004e32c | 归档（运行时/清理） |
| 0x1004CF4F | sub_1004CF4F | 345 | crt |  | CRT/系统库 — call 0x1004d49f, 0x1004e32c | 归档（运行时/清理） |
| 0x1004D0A8 | sub_1004D0A8 | 1010 | crt |  | CRT/系统库 — call 0x10044e70, 0x100462d9, 0x1004a8d0 | 归档（运行时/清理） |
| 0x1004D49F | sub_1004D49F | 1082 | crt |  | CRT/系统库 — call 0x10044e70, 0x100462d9, 0x1004a8d0 | 归档（运行时/清理） |
| 0x1004D8DE | sub_1004D8DE | 49 | crt |  | CRT/系统库 — caller 0x1004be2a, 0x1004bfb7, 0x1004c144 | 归档（运行时/清理） |
| 0x1004D932 | sub_1004D932 | 115 | crt |  | CRT/系统库 — (null) | 归档（运行时/清理） |
| 0x1004D9A5 | sub_1004D9A5 | 439 | crt |  | CRT/系统库 — call 0x1004a8d0, 0x1004bb30, 0x1004bb48 | 归档（运行时/清理） |
| 0x1004DB5C | sub_1004DB5C | 140 | crt |  | CRT/系统库 — call 0x1004bb30, 0x1004bbc8, 0x10057ad0 | 归档（运行时/清理） |
| 0x1004DBE8 | sub_1004DBE8 | 133 | crt |  | CRT/系统库 — call 0x1004d8de, 0x1004e32c, 0x1005818b | 归档（运行时/清理） |
| 0x1004DC6D | sub_1004DC6D | 29 | crt |  | CRT/系统库 — call 0x1004be2a | 归档（运行时/清理） |
| 0x1004DC8A | sub_1004DC8A | 22 | crt |  | CRT/系统库 — call 0x1004c144 | 归档（运行时/清理） |
| 0x1004DCA0 | sub_1004DCA0 | 115 | crt |  | CRT/系统库 — (null) | 归档（运行时/清理） |
| 0x1004DD13 | sub_1004DD13 | 56 | crt |  | CRT/系统库 — call 0x1004dd7c, 0x1004e32c | 归档（运行时/清理） |
| 0x1004DD4B | sub_1004DD4B | 49 | crt |  | CRT/系统库 — call 0x1004e32c | 归档（运行时/清理） |
| 0x1004DD7C | sub_1004DD7C | 135 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x10054d40 | 归档（运行时/清理） |
| 0x1004DE03 | sub_1004DE03 | 34 | crt |  | CRT/系统库 — call 0x1004de25 | 归档（运行时/清理） |
| 0x1004DE25 | sub_1004DE25 | 58 | crt |  | CRT/系统库 — call 0x1004e6c8 | 归档（运行时/清理） |
| 0x1004DE5F | sub_1004DE5F | 44 | crt |  | CRT/系统库 — call 0x1004defa | 归档（运行时/清理） |
| 0x1004DE8B | sub_1004DE8B | 111 | crt |  | CRT/系统库 — call 0x10046b30 | 归档（运行时/清理） |
| 0x1004DEFA | sub_1004DEFA | 127 | crt |  | CRT/系统库 — call 0x1004de25 | 归档（运行时/清理） |
| 0x1004DF79 | sub_1004DF79 | 164 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004b961 | 归档（运行时/清理） |
| 0x1004E01D | sub_1004E01D | 65 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004b9bc | 归档（运行时/清理） |
| 0x1004E060 | sub_1004E060 | 292 | crt |  | CRT/系统库 — caller 0x10021f80 | 归档（运行时/清理） |
| 0x1004E184 | sub_1004E184 | 41 | crt |  | CRT/系统库 — caller 0x1004e32c | 归档（运行时/清理） |
| 0x1004E1AD | sub_1004E1AD | 313 | crt |  | CRT/系统库 — call 0x10044e70, 0x10045d8f, 0x100470c0 | 归档（运行时/清理） |
| 0x1004E2E6 | sub_1004E2E6 | 15 | crt |  | CRT/系统库 — caller 0x10051d02 | 归档（运行时/清理） |
| 0x1004E2F5 | sub_1004E2F5 | 55 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004e32c | 归档（运行时/清理） |
| 0x1004E32C | sub_1004E32C | 125 | crt |  | CRT/系统库 — call 0x10042020, 0x1004a7c0, 0x1004e184 | 归档（运行时/清理） |
| 0x1004E3A9 | sub_1004E3A9 | 16 | crt |  | CRT/系统库 — call 0x1004e2f5 | 归档（运行时/清理） |
| 0x1004E3B9 | sub_1004E3B9 | 52 | crt |  | CRT/系统库 — call 0x1004e1ad | 归档（运行时/清理） |
| 0x1004E3F0 | sub_1004E3F0 | 132 | crt |  | CRT/系统库 — call 0x10052f51, 0x1005301c, 0x10053502 | 归档（运行时/清理） |
| 0x1004E480 | sub_1004E480 | 132 | crt |  | CRT/系统库 — call 0x10052f51, 0x1005301c, 0x10053502 | 归档（运行时/清理） |
| 0x1004E510 | sub_1004E510 | 132 | crt |  | CRT/系统库 — call 0x10052f51, 0x1005301c, 0x10053502 | 归档（运行时/清理） |
| 0x1004E594 | sub_1004E594 | 308 | crt |  | CRT/系统库 — call 0x10045da0, 0x10049680, 0x1004e32c | 归档（运行时/清理） |
| 0x1004E6C8 | sub_1004E6C8 | 45 | crt |  | CRT/系统库 — call 0x1005851e | 归档（运行时/清理） |
| 0x1004E6F5 | sub_1004E6F5 | 52 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004e594 | 归档（运行时/清理） |
| 0x1004E729 | sub_1004E729 | 60 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x100586b4 | 归档（运行时/清理） |
| 0x1004E765 | sub_1004E765 | 281 | crt |  | CRT/系统库 — call 0x10045da0, 0x10049680, 0x1004e3a9 | 归档（运行时/清理） |
| 0x1004E87E | sub_1004E87E | 200 | crt |  | CRT/系统库 — call 0x10056cc0, 0x100586c0, 0x10058c37 | 归档（运行时/清理） |
| 0x1004E946 | sub_1004E946 | 16 | crt |  | CRT/系统库 — caller 0x100581a0, 0x100581de | 归档（运行时/清理） |
| 0x1004E956 | sub_1004E956 | 76 | crt |  | CRT/系统库 — call 0x1004b7b0, 0x10056cc0, 0x10056f0a | 归档（运行时/清理） |
| 0x1004E9A2 | sub_1004E9A2 | 70 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1004E9E8 | sub_1004E9E8 | 20 | crt |  | CRT/系统库 — caller 0x100418d0, 0x1004ac80, 0x1004ad00 | 归档（运行时/清理） |
| 0x1004E9FC | sub_1004E9FC | 20 | crt |  | CRT/系统库 — caller 0x100418c0, 0x1004ac80, 0x1004ad00 | 归档（运行时/清理） |
| 0x1004EA10 | sub_1004EA10 | 91 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e9e8, 0x1004e9fc | 归档（运行时/清理） |
| 0x1004EA6B | sub_1004EA6B | 76 | crt |  | CRT/系统库 — call 0x1004eb2e, 0x100581de, 0x10058289 | 归档（运行时/清理） |
| 0x1004EAB7 | sub_1004EAB7 | 119 | crt |  | CRT/系统库 — call 0x1004e32c, 0x1004ea10 | 归档（运行时/清理） |
| 0x1004EB2E | sub_1004EB2E | 404 | crt |  | CRT/系统库 — call 0x10046b30, 0x1004b6e2, 0x1004e32c | 归档（运行时/清理） |
| 0x1004ECC2 | sub_1004ECC2 | 58 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004eab7 | 归档（运行时/清理） |
| 0x1004ECFC | sub_1004ECFC | 89 | crt |  | CRT/系统库 — call 0x1004b360, 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1004ED55 | sub_1004ED55 | 91 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e9e8, 0x1004e9fc | 归档（运行时/清理） |
| 0x1004EDB0 | sub_1004EDB0 | 160 | crt |  | CRT/系统库 — call 0x1004b6e2, 0x1004eee6, 0x10056cc0 | 归档（运行时/清理） |
| 0x1004EE50 | sub_1004EE50 | 150 | crt |  | CRT/系统库 — call 0x1004e32c, 0x1004ed55 | 归档（运行时/清理） |
| 0x1004EEE6 | sub_1004EEE6 | 51 | crt |  | CRT/系统库 — caller 0x1004edb0 | 归档（运行时/清理） |
| 0x1004EF19 | sub_1004EF19 | 58 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004ee50 | 归档（运行时/清理） |
| 0x1004EF60 | sub_1004EF60 | 5 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x1004EF65 | sub_1004EF65 | 244 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x10054d40 | 归档（运行时/清理） |
| 0x1004F059 | sub_1004F059 | 115 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e3a9, 0x1004e9e8 | 归档（运行时/清理） |
| 0x1004F0CC | sub_1004F0CC | 59 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x1004f707, 0x10050305 | 归档（运行时/清理） |
| 0x1004F107 | sub_1004F107 | 468 | crt |  | CRT/系统库 — call 0x100470c0, 0x1004e3a9, 0x1004f395 | 归档（运行时/清理） |
| 0x1004F2DB | sub_1004F2DB | 29 | crt |  | CRT/系统库 — call 0x1004f2f8 | 归档（运行时/清理） |
| 0x1004F2F8 | sub_1004F2F8 | 157 | crt |  | CRT/系统库 — call 0x10045da0, 0x100470c0, 0x1004e3a9 | 归档（运行时/清理） |
| 0x1004F395 | sub_1004F395 | 129 | crt |  | CRT/系统库 — call 0x10046b30, 0x100470c0, 0x1004e3a9 | 归档（运行时/清理） |
| 0x1004F416 | sub_1004F416 | 130 | crt |  | CRT/系统库 — caller 0x1004f542 | 归档（运行时/清理） |
| 0x1004F498 | sub_1004F498 | 170 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e32c, 0x1004e9e8 | 归档（运行时/清理） |
| 0x1004F542 | sub_1004F542 | 217 | crt |  | CRT/系统库 — call 0x1004f416, 0x10054f6d | 归档（运行时/清理） |
| 0x1004F61B | sub_1004F61B | 236 | crt |  | CRT/系统库 — call 0x1004b396, 0x1004b6e2, 0x1004f542 | 归档（运行时/清理） |
| 0x1004F707 | sub_1004F707 | 58 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004f498 | 归档（运行时/清理） |
| 0x1004F741 | sub_1004F741 | 58 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x1004f498 | 归档（运行时/清理） |
| 0x1004F77B | sub_1004F77B | 65 | crt |  | CRT/系统库 — call 0x1004f7d3, 0x10058c37 | 归档（运行时/清理） |
| 0x1004F7BC | sub_1004F7BC | 23 | crt |  | CRT/系统库 — caller 0x1004b536, 0x1004f81b, 0x1004f84b | 归档（运行时/清理） |
| 0x1004F7D3 | sub_1004F7D3 | 49 | crt |  | CRT/系统库 — caller 0x1004f77b | 归档（运行时/清理） |
| 0x1004F804 | sub_1004F804 | 23 | crt |  | CRT/系统库 — caller 0x10044417, 0x1004b536, 0x1004f84b | 归档（运行时/清理） |
| 0x1004F81B | sub_1004F81B | 14 | crt |  | CRT/系统库 — call 0x1004f7bc, 0x10058d53 | 归档（运行时/清理） |
| 0x1004F840 | sub_1004F840 | 11 | crt |  | CRT/系统库 — call 0x10056f50 | 归档（运行时/清理） |
| 0x1004F84B | sub_1004F84B | 91 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x1004F8A6 | sub_1004F8A6 | 351 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x1004fa05, 0x10053502 | 归档（运行时/清理） |
| 0x1004FA05 | sub_1004FA05 | 155 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x10054058, 0x10056cc0 | 归档（运行时/清理） |
| 0x1004FAA0 | sub_1004FAA0 | 56 | crt |  | CRT/系统库 — call 0x1004f84b, 0x10058d53 | 归档（运行时/清理） |
| 0x1004FAD8 | sub_1004FAD8 | 36 | crt |  | CRT/系统库 — call 0x1005301c, 0x10053502 | 归档（运行时/清理） |
| 0x1004FAFC | sub_1004FAFC | 37 | crt |  | CRT/系统库 — call 0x1005301c, 0x10053502 | 归档（运行时/清理） |
| 0x1004FB21 | sub_1004FB21 | 39 | crt |  | CRT/系统库 — call 0x1005301c, 0x10053502 | 归档（运行时/清理） |
| 0x1004FB48 | sub_1004FB48 | 1124 | crt |  | CRT/系统库 — call 0x10044e70, 0x100470c0, 0x10056cc0 | 归档（运行时/清理） |
| 0x1004FFB0 | sub_1004FFB0 | 11 | crt |  | CRT/系统库 — call 0x100586c0 | 归档（运行时/清理） |
| 0x1004FFC0 | sub_1004FFC0 | 100 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x1004f840, 0x10059b80 | 归档（运行时/清理） |
| 0x10050030 | sub_10050030 | 270 | crt |  | CRT/系统库 — call 0x10064090 | 归档（运行时/清理） |
| 0x10050140 | sub_10050140 | 114 | crt |  | CRT/系统库 — caller 0x10049cd0, 0x10062ee0 | 归档（运行时/清理） |
| 0x100501C0 | sub_100501C0 | 11 | crt |  | CRT/系统库 — call 0x10059c20 | 归档（运行时/清理） |
| 0x100501CB | sub_100501CB | 127 | crt |  | CRT/系统库 — caller 0x1005024a | 归档（运行时/清理） |
| 0x1005024A | sub_1005024A | 95 | crt |  | CRT/系统库 — call 0x100501cb | 归档（运行时/清理） |
| 0x100502A9 | sub_100502A9 | 35 | crt |  | CRT/系统库 — call 0x1005024a, 0x100502f0, 0x10050305 | 归档（运行时/清理） |
| 0x100502CC | sub_100502CC | 36 | crt |  | CRT/系统库 — call 0x1005024a | 归档（运行时/清理） |
| 0x100502F0 | sub_100502F0 | 21 | crt |  | CRT/系统库 — call 0x10053553 | 归档（运行时/清理） |
| 0x10050305 | sub_10050305 | 21 | crt |  | CRT/系统库 — call 0x10053553 | 归档（运行时/清理） |
| 0x10050320 | sub_10050320 | 1239 | crt |  | CRT/系统库 — call 0x10045ba0, 0x10045be0, 0x1004f395 | 归档（运行时/清理） |
| 0x10050850 | sub_10050850 | 28 | crt |  | CRT/系统库 — call 0x10051fe0 | 归档（运行时/清理） |
| 0x1005086C | sub_1005086C | 68 | crt |  | CRT/系统库 — call 0x1004e1ad, 0x10051460, 0x10059d71 | 归档（运行时/清理） |
| 0x100508B0 | sub_100508B0 | 30 | crt |  | CRT/系统库 — caller 0x10044c82, 0x10059941 | 归档（运行时/清理） |
| 0x100508CE | sub_100508CE | 178 | crt |  | CRT/系统库 — call 0x100502a9, 0x10050305, 0x10050a83 | 归档（运行时/清理） |
| 0x10050980 | sub_10050980 | 194 | crt |  | CRT/系统库 — call 0x100502a9, 0x10050305, 0x10050a5f | 归档（运行时/清理） |
| 0x10050A42 | sub_10050A42 | 29 | crt |  | CRT/系统库 — call 0x100508ce | 归档（运行时/清理） |
| 0x10050A5F | sub_10050A5F | 36 | crt |  | CRT/系统库 — call 0x1005a0fa | 归档（运行时/清理） |
| 0x10050A83 | sub_10050A83 | 26 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x10050A9D | sub_10050A9D | 39 | crt |  | CRT/系统库 — call 0x10050305 | 归档（运行时/清理） |
| 0x10050AC4 | sub_10050AC4 | 63 | crt |  | CRT/系统库 — call 0x10050a83, 0x10050b03 | 归档（运行时/清理） |
| 0x10050B03 | sub_10050B03 | 33 | crt |  | CRT/系统库 — call 0x10056f50 | 归档（运行时/清理） |
| 0x10050B24 | sub_10050B24 | 20 | crt |  | CRT/系统库 — caller 0x10050980 | 归档（运行时/清理） |
| 0x10050B40 | sub_10050B40 | 352 | crt |  | CRT/系统库 — caller 0x1004dca0 | 归档（运行时/清理） |
| 0x10050CA0 | sub_10050CA0 | 469 | crt |  | CRT/系统库 — caller 0x1004dca0, 0x100539d3, 0x10060f92 | 归档（运行时/清理） |
| 0x10050E80 | sub_10050E80 | 44 | crt |  | CRT/系统库 — call 0x10042020, 0x10050ee0 | 归档（运行时/清理） |
| 0x10050EC0 | sub_10050EC0 | 15 | crt |  | CRT/系统库 — caller 0x10051d02 | 归档（运行时/清理） |
| 0x10050EE0 | sub_10050EE0 | 87 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x10050F40 | sub_10050F40 | 101 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x10050FBD | sub_10050FBD | 27 | crt |  | CRT/系统库 — caller 0x10050ee0, 0x10050f40, 0x100511aa | 归档（运行时/清理） |
| 0x10050FD8 | sub_10050FD8 | 31 | crt |  | CRT/系统库 — caller 0x10050f40, 0x10051a36 | 归档（运行时/清理） |
| 0x10050FF7 | sub_10050FF7 | 32 | crt |  | CRT/系统库 — call 0x10051017 | 归档（运行时/清理） |
| 0x10051017 | sub_10051017 | 326 | crt |  | CRT/系统库 — call 0x10042020, 0x10053553 | 归档（运行时/清理） |
| 0x1005115D | sub_1005115D | 77 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x100511AA | sub_100511AA | 232 | crt |  | CRT/系统库 — call 0x10042020, 0x10045da0, 0x10050fbd | 归档（运行时/清理） |
| 0x10051292 | sub_10051292 | 184 | crt |  | CRT/系统库 — call 0x10044e70, 0x100462d9, 0x1005115d | 归档（运行时/清理） |
| 0x10051350 | sub_10051350 | 45 | crt |  | CRT/系统库 — call 0x100513c0 | 归档（运行时/清理） |
| 0x1005137E | sub_1005137E | 66 | crt |  | CRT/系统库 — caller 0x10051292 | 归档（运行时/清理） |
| 0x100513C0 | sub_100513C0 | 125 | crt |  | CRT/系统库 — mscoree.dll | 归档（运行时/清理） |
| 0x10051442 | sub_10051442 | 15 | crt |  | CRT/系统库 — caller 0x10051d02 | 归档（运行时/清理） |
| 0x10051460 | sub_10051460 | 22 | crt |  | CRT/系统库 — call 0x10051292 | 归档（运行时/清理） |
| 0x10051476 | sub_10051476 | 7 | crt |  | CRT/系统库 — caller 0x100451f1 | 归档（运行时/清理） |
| 0x1005147D | sub_1005147D | 317 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x100515ba | 归档（运行时/清理） |
| 0x100515BA | sub_100515BA | 370 | crt |  | CRT/系统库 — call 0x1005b3d1 | 归档（运行时/清理） |
| 0x1005172C | sub_1005172C | 79 | crt |  | CRT/系统库 — call 0x10056cc0, 0x100586c0 | 归档（运行时/清理） |
| 0x1005177B | sub_1005177B | 11 | crt |  | CRT/系统库 — call 0x1005147d | 归档（运行时/清理） |
| 0x10051786 | sub_10051786 | 90 | crt |  | CRT/系统库 — call 0x100517e0, 0x10056cc0, 0x1005b121 | 归档（运行时/清理） |
| 0x100517E0 | sub_100517E0 | 229 | crt |  | CRT/系统库 — call 0x10049da0, 0x1004e3b9, 0x100518c5 | 归档（运行时/清理） |
| 0x100518C5 | sub_100518C5 | 47 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x100518F4 | sub_100518F4 | 27 | crt |  | CRT/系统库 — call 0x100518c5 | 归档（运行时/清理） |
| 0x1005190F | sub_1005190F | 27 | crt |  | CRT/系统库 — call 0x100518c5 | 归档（运行时/清理） |
| 0x1005192A | sub_1005192A | 76 | crt |  | CRT/系统库 — call 0x10044e70, 0x100457c8, 0x100457dc | 归档（运行时/清理） |
| 0x1005197B | sub_1005197B | 5 | crt |  | CRT/系统库 — call 0x10051786 | 归档（运行时/清理） |
| 0x10051980 | sub_10051980 | 91 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x100519DB | sub_100519DB | 91 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x10051A36 | sub_10051A36 | 275 | crt |  | CRT/系统库 — call 0x10050fd8, 0x10056cc0, 0x1005b4e0 | 归档（运行时/清理） |
| 0x10051B49 | sub_10051B49 | 218 | crt |  | CRT/系统库 — call 0x10042020, 0x10056cc0 | 归档（运行时/清理） |
| 0x10051C23 | sub_10051C23 | 22 | crt |  | CRT/系统库 — call 0x10051ca0 | 归档（运行时/清理） |
| 0x10051C39 | sub_10051C39 | 57 | crt |  | CRT/系统库 — call 0x10044e70, 0x100457c8, 0x100457dc | 归档（运行时/清理） |
| 0x10051C77 | sub_10051C77 | 41 | crt |  | CRT/系统库 — caller 0x1004525a, 0x10051ce0 | 归档（运行时/清理） |
| 0x10051CA0 | sub_10051CA0 | 51 | crt |  | CRT/系统库 — call 0x100519db | 归档（运行时/清理） |
| 0x10051CD3 | sub_10051CD3 | 13 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x10051CE0 | sub_10051CE0 | 26 | crt |  | CRT/系统库 — call 0x10051c77 | 归档（运行时/清理） |
| 0x10051CFA | sub_10051CFA | 8 | crt |  | CRT/系统库 — call 0x1005192a | 归档（运行时/清理） |
| 0x10051D02 | sub_10051D02 | 46 | crt |  | CRT/系统库 — call 0x1004e2e6, 0x10050ec0, 0x10051442 | 归档（运行时/清理） |
| 0x10051D30 | sub_10051D30 | 9 | crt |  | CRT/系统库 — call 0x100486c3 | 归档（运行时/清理） |
| 0x10051D39 | sub_10051D39 | 23 | crt |  | CRT/系统库 — call 0x10051da0 | 归档（运行时/清理） |
| 0x10051D50 | sub_10051D50 | 80 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x10051DA0 | sub_10051DA0 | 46 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x10051DCE | sub_10051DCE | 18 | crt |  | CRT/系统库 — call 0x1005b5b6 | 归档（运行时/清理） |
| 0x10051DE0 | sub_10051DE0 | 11 | crt |  | CRT/系统库 — call 0x10053553 | 归档（运行时/清理） |
| 0x10051DEB | sub_10051DEB | 8 | crt |  | CRT/系统库 — call 0x100534be | 归档（运行时/清理） |
| 0x10051DF3 | sub_10051DF3 | 48 | crt |  | CRT/系统库 — call 0x1004b7b0, 0x1005b61e | 归档（运行时/清理） |
| 0x10051E23 | sub_10051E23 | 18 | crt |  | CRT/系统库 — call 0x1005365e | 归档（运行时/清理） |
| 0x10051E35 | sub_10051E35 | 43 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x10051E60 | sub_10051E60 | 46 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x10051E8E | sub_10051E8E | 60 | crt |  | CRT/系统库 — call 0x10042020, 0x10045da0, 0x1005086c | 归档（运行时/清理） |
| 0x10051ECA | j_nullsub_1 | 6 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x10051ED0 | sub_10051ED0 | 63 | crt |  | CRT/系统库 — call 0x1004a0f3, 0x1004a720, 0x1004a780 | 归档（运行时/清理） |
| 0x10051F10 | sub_10051F10 | 120 | crt |  | CRT/系统库 — caller 0x10055ca9 | 归档（运行时/清理） |
| 0x10051F90 | sub_10051F90 | 67 | crt |  | CRT/系统库 — caller 0x10049a26, 0x10054278, 0x10058a5a | 归档（运行时/清理） |
| 0x10051FE0 | sub_10051FE0 | 106 | crt |  | CRT/系统库 — caller 0x10049c30, 0x10050850, 0x10052cd0 | 归档（运行时/清理） |
| 0x10052050 | sub_10052050 | 84 | crt |  | CRT/系统库 — caller 0x10064400 | 归档（运行时/清理） |
| 0x100520B0 | sub_100520B0 | 310 | crt |  | CRT/系统库 — call 0x10044e70, 0x10050305, 0x100522a0 | 归档（运行时/清理） |
| 0x100521F0 | sub_100521F0 | 168 | crt |  | CRT/系统库 — call 0x10050305, 0x1005b6c0, 0x1005b700 | 归档（运行时/清理） |
| 0x100522A0 | sub_100522A0 | 809 | crt |  | CRT/系统库 — call 0x10050030, 0x10052c50, 0x10059c90 | 归档（运行时/清理） |
| 0x100525D0 | sub_100525D0 | 35 | crt |  | CRT/系统库 — call 0x10052600 | 归档（运行时/清理） |
| 0x10052600 | sub_10052600 | 785 | crt |  | CRT/系统库 — call 0x10052c00, 0x10052cb0 | 归档（运行时/清理） |
| 0x10052930 | sub_10052930 | 49 | crt |  | CRT/系统库 — call 0x10050305 | 归档（运行时/清理） |
| 0x10052970 | sub_10052970 | 255 | crt |  | CRT/系统库 — call 0x10050305, 0x10052c20, 0x1005b680 | 归档（运行时/清理） |
| 0x10052A70 | sub_10052A70 | 162 | crt |  | CRT/系统库 — call 0x10064090 | 归档（运行时/清理） |
| 0x10052B20 | sub_10052B20 | 222 | crt |  | CRT/系统库 — caller 0x10062690 | 归档（运行时/清理） |
| 0x10052C00 | sub_10052C00 | 19 | crt |  | CRT/系统库 — caller 0x10052600 | 归档（运行时/清理） |
| 0x10052C20 | sub_10052C20 | 44 | crt |  | CRT/系统库 — caller 0x100520b0, 0x10052970, 0x10062ee0 | 归档（运行时/清理） |
| 0x10052C50 | sub_10052C50 | 91 | crt |  | CRT/系统库 — caller 0x100522a0 | 归档（运行时/清理） |
| 0x10052CB0 | sub_10052CB0 | 18 | crt |  | CRT/系统库 — caller 0x10052600 | 归档（运行时/清理） |
| 0x10052CD0 | sub_10052CD0 | 536 | crt |  | CRT/系统库 — call 0x10051fe0, 0x100521f0, 0x1005bdb0 | 归档（运行时/清理） |
| 0x10052EE8 | sub_10052EE8 | 105 | crt |  | CRT/系统库 — call 0x1005c007 | 归档（运行时/清理） |
| 0x10052F51 | sub_10052F51 | 203 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004aa10, 0x10059843 | 归档（运行时/清理） |
| 0x1005301C | sub_1005301C | 45 | crt |  | CRT/系统库 — call 0x1005c2e9 | 归档（运行时/清理） |
| 0x10053049 | sub_10053049 | 49 | crt |  | CRT/系统库 — call 0x1005c2e9 | 归档（运行时/清理） |
| 0x1005307A | sub_1005307A | 45 | crt |  | CRT/系统库 — call 0x1005b169 | 归档（运行时/清理） |
| 0x100530A7 | sub_100530A7 | 49 | crt |  | CRT/系统库 — call 0x1005b169 | 归档（运行时/清理） |
| 0x100530D8 | sub_100530D8 | 82 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x1005312A | sub_1005312A | 107 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x10053195 | sub_10053195 | 85 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x100531EA | sub_100531EA | 90 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x10053244 | sub_10053244 | 153 | crt |  | CRT/系统库 — call 0x100530d8, 0x100531ea | 归档（运行时/清理） |
| 0x100532DD | sub_100532DD | 33 | crt |  | CRT/系统库 — call 0x100532fe, 0x10056cc0 | 归档（运行时/清理） |
| 0x100532FE | sub_100532FE | 205 | crt |  | CRT/系统库 — call 0x1005312a, 0x10053195, 0x10056cc0 | 归档（运行时/清理） |
| 0x100533CB | sub_100533CB | 168 | crt |  | CRT/系统库 — call 0x10053244, 0x10056cc0, 0x100586c0 | 归档（运行时/清理） |
| 0x10053473 | sub_10053473 | 75 | crt |  | CRT/系统库 — call 0x1005c020, 0x1005c09d, 0x1005c268 | 归档（运行时/清理） |
| 0x100534BE | sub_100534BE | 63 | crt |  | CRT/系统库 — call 0x10044e70, 0x100457c8, 0x100457dc | 归档（运行时/清理） |
| 0x10053502 | sub_10053502 | 14 | crt |  | CRT/系统库 — call 0x1005086c, 0x10053553 | 归档（运行时/清理） |
| 0x10053510 | sub_10053510 | 61 | crt |  | CRT/系统库 — call 0x10044e70, 0x100457c8, 0x100457dc | 归档（运行时/清理） |
| 0x10053553 | sub_10053553 | 135 | crt |  | CRT/系统库 — call 0x10044e70, 0x100457c8, 0x100457dc | 归档（运行时/清理） |
| 0x100535DF | sub_100535DF | 68 | crt |  | CRT/系统库 — call 0x10044e70, 0x100457c8, 0x100457dc | 归档（运行时/清理） |
| 0x10053628 | sub_10053628 | 54 | crt |  | CRT/系统库 — call 0x10053553, 0x1005365e, 0x10058b7f | 归档（运行时/清理） |
| 0x1005365E | sub_1005365E | 26 | crt |  | CRT/系统库 — call 0x10058b8b | 归档（运行时/清理） |
| 0x10053678 | sub_10053678 | 77 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x100536C5 | sub_100536C5 | 69 | crt |  | CRT/系统库 — call 0x10045da0, 0x100537f2 | 归档（运行时/清理） |
| 0x1005370A | sub_1005370A | 110 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x10053778 | sub_10053778 | 74 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x1005d080 | 归档（运行时/清理） |
| 0x100537C2 | sub_100537C2 | 48 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x1005d080 | 归档（运行时/清理） |
| 0x100537F2 | sub_100537F2 | 106 | crt |  | CRT/系统库 — call 0x10053678, 0x10056cc0, 0x100586c0 | 归档（运行时/清理） |
| 0x1005385C | sub_1005385C | 254 | crt |  | CRT/系统库 — call 0x10053c12, 0x10054278, 0x1005c09d | 归档（运行时/清理） |
| 0x1005395A | sub_1005395A | 68 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x1005399e, 0x1005d080 | 归档（运行时/清理） |
| 0x1005399E | sub_1005399E | 53 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x1005d080 | 归档（运行时/清理） |
| 0x100539D3 | sub_100539D3 | 96 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x10050ca0, 0x10056f50 | 归档（运行时/清理） |
| 0x10053A33 | sub_10053A33 | 11 | crt |  | CRT/系统库 — caller 0x1005af2c | 归档（运行时/清理） |
| 0x10053A3E | sub_10053A3E | 39 | crt |  | CRT/系统库 — call 0x1005370a | 归档（运行时/清理） |
| 0x10053A65 | sub_10053A65 | 112 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x10054017, 0x10059b80 | 归档（运行时/清理） |
| 0x10053AD5 | sub_10053AD5 | 317 | crt |  | CRT/系统库 — _., | 归档（运行时/清理） |
| 0x10053C12 | sub_10053C12 | 47 | crt |  | CRT/系统库 — call 0x1005c020 | 归档（运行时/清理） |
| 0x10053C41 | sub_10053C41 | 982 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004e3b9, 0x10053502 | 归档（运行时/清理） |
| 0x10054017 | sub_10054017 | 65 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x1005cea0 | 归档（运行时/清理） |
| 0x10054058 | sub_10054058 | 131 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x10053502 | 归档（运行时/清理） |
| 0x100540DB | sub_100540DB | 413 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x10054017, 0x10056cc0 | 归档（运行时/清理） |
| 0x10054278 | sub_10054278 | 752 | crt |  | CRT/系统库 — =; | 归档（运行时/清理） |
| 0x10054568 | sub_10054568 | 945 | crt |  | CRT/系统库 — call 0x10042020, 0x10044e70, 0x100472cd | 归档（运行时/清理） |
| 0x10054919 | sub_10054919 | 47 | crt |  | CRT/系统库 — call 0x10058bbc | 归档（运行时/清理） |
| 0x10054948 | sub_10054948 | 474 | crt |  | CRT/系统库 — -_. | 归档（运行时/清理） |
| 0x10054B22 | sub_10054B22 | 63 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x1005d080 | 归档（运行时/清理） |
| 0x10054B61 | sub_10054B61 | 114 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x10054d01, 0x1005d080 | 归档（运行时/清理） |
| 0x10054BD3 | sub_10054BD3 | 190 | crt |  | CRT/系统库 — call 0x1004a946, 0x1004e3b9, 0x1004fad8 | 归档（运行时/清理） |
| 0x10054C91 | sub_10054C91 | 112 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x10054d01, 0x1005cf50 | 归档（运行时/清理） |
| 0x10054D01 | sub_10054D01 | 63 | crt |  | CRT/系统库 — call 0x1004a946, 0x1004fad8 | 归档（运行时/清理） |
| 0x10054D40 | sub_10054D40 | 39 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x10054D67 | sub_10054D67 | 293 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e32c, 0x10054e8c | 归档（运行时/清理） |
| 0x10054E8C | sub_10054E8C | 131 | crt |  | CRT/系统库 — call 0x100502cc, 0x1005e848 | 归档（运行时/清理） |
| 0x10054F0F | sub_10054F0F | 64 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x10054d67 | 归档（运行时/清理） |
| 0x10054F4F | sub_10054F4F | 30 | crt |  | CRT/系统库 — call 0x10054d67 | 归档（运行时/清理） |
| 0x10054F6D | sub_10054F6D | 64 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x10054e8c | 归档（运行时/清理） |
| 0x10054FAD | sub_10054FAD | 30 | crt |  | CRT/系统库 — call 0x10054e8c | 归档（运行时/清理） |
| 0x10054FCB | sub_10054FCB | 339 | crt |  | CRT/系统库 — call 0x10054f6d | 归档（运行时/清理） |
| 0x1005511E | sub_1005511E | 448 | crt |  | CRT/系统库 — call 0x10054f6d | 归档（运行时/清理） |
| 0x100552DE | sub_100552DE | 343 | crt |  | CRT/系统库 — call 0x100502a9, 0x10050305, 0x10054f6d | 归档（运行时/清理） |
| 0x10055435 | sub_10055435 | 125 | crt |  | CRT/系统库 — caller 0x100555cb | 归档（运行时/清理） |
| 0x100554B2 | sub_100554B2 | 281 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e3a9, 0x100502f0 | 归档（运行时/清理） |
| 0x100555CB | sub_100555CB | 908 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x100502a9, 0x100502f0 | 归档（运行时/清理） |
| 0x10055957 | sub_10055957 | 176 | crt |  | CRT/系统库 — call 0x1005e52e | 归档（运行时/清理） |
| 0x10055A07 | sub_10055A07 | 176 | crt |  | CRT/系统库 — caller 0x10055ab7 | 归档（运行时/清理） |
| 0x10055AB7 | sub_10055AB7 | 96 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x10055B17 | sub_10055B17 | 44 | crt |  | CRT/系统库 — call 0x1005e4f9 | 归档（运行时/清理） |
| 0x10055B43 | sub_10055B43 | 105 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x10055BAC | sub_10055BAC | 59 | crt |  | CRT/系统库 — caller 0x1004b3d1, 0x1004b80c, 0x1004b8a3 | 归档（运行时/清理） |
| 0x10055BE7 | sub_10055BE7 | 194 | crt |  | CRT/系统库 — call 0x1004e9e8, 0x1004e9fc, 0x10056cc0 | 归档（运行时/清理） |
| 0x10055CA9 | sub_10055CA9 | 577 | crt |  | CRT/系统库 — ccs | 归档（运行时/清理） |
| 0x10055EEA | sub_10055EEA | 131 | crt |  | CRT/系统库 — call 0x10055ca9, 0x1005f3de | 归档（运行时/清理） |
| 0x10055F6D | sub_10055F6D | 27 | crt |  | CRT/系统库 — caller 0x10055ca9 | 归档（运行时/清理） |
| 0x10055F88 | sub_10055F88 | 31 | crt |  | CRT/系统库 — caller 0x10055ca9 | 归档（运行时/清理） |
| 0x10055FA7 | sub_10055FA7 | 32 | crt |  | CRT/系统库 — caller 0x10055ca9 | 归档（运行时/清理） |
| 0x10055FC7 | sub_10055FC7 | 34 | crt |  | CRT/系统库 — caller 0x10055ca9 | 归档（运行时/清理） |
| 0x10055FE9 | sub_10055FE9 | 34 | crt |  | CRT/系统库 — caller 0x10055ca9 | 归档（运行时/清理） |
| 0x1005600B | sub_1005600B | 54 | crt |  | CRT/系统库 — caller 0x10055ca9 | 归档（运行时/清理） |
| 0x10056041 | sub_10056041 | 32 | crt |  | CRT/系统库 — caller 0x10055ca9 | 归档（运行时/清理） |
| 0x10056061 | sub_10056061 | 32 | crt |  | CRT/系统库 — caller 0x10055ca9 | 归档（运行时/清理） |
| 0x10056081 | sub_10056081 | 11 | crt |  | CRT/系统库 — call 0x10055eea | 归档（运行时/清理） |
| 0x1005608C | sub_1005608C | 162 | crt |  | CRT/系统库 — call 0x10045da0, 0x100502f0, 0x10050305 | 归档（运行时/清理） |
| 0x1005612E | sub_1005612E | 125 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x1005608c | 归档（运行时/清理） |
| 0x100561AB | sub_100561AB | 966 | crt |  | CRT/系统库 — call 0x10044e70, 0x100462d9, 0x10046b30 | 归档（运行时/清理） |
| 0x10056576 | sub_10056576 | 104 | crt |  | CRT/系统库 — call 0x1005f729 | 归档（运行时/清理） |
| 0x100565DE | sub_100565DE | 125 | crt |  | CRT/系统库 — call 0x1004a8d0, 0x1005e8b2 | 归档（运行时/清理） |
| 0x1005665B | sub_1005665B | 219 | crt |  | CRT/系统库 — call 0x10044e70, 0x10045f20 | 归档（运行时/清理） |
| 0x10056736 | sub_10056736 | 233 | crt |  | CRT/系统库 — call 0x10044e70, 0x10045f20 | 归档（运行时/清理） |
| 0x1005681F | sub_1005681F | 306 | crt |  | CRT/系统库 — call 0x10044e70, 0x10045f20, 0x1005a0fa | 归档（运行时/清理） |
| 0x10056951 | sub_10056951 | 55 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x10056988 | 归档（运行时/清理） |
| 0x10056988 | sub_10056988 | 273 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e32c, 0x10056a99 | 归档（运行时/清理） |
| 0x10056A99 | sub_10056A99 | 540 | crt |  | CRT/系统库 — call 0x1004e32c, 0x100502cc, 0x10054fad | 归档（运行时/清理） |
| 0x10056CC0 | sub_10056CC0 | 58 | crt |  | CRT/系统库 — call 0x1005024a, 0x10050305 | 归档（运行时/清理） |
| 0x10056D00 | sub_10056D00 | 6 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x10056D06 | sub_10056D06 | 145 | crt |  | CRT/系统库 — call 0x10045da0, 0x10056e6a, 0x1005e5cc | 归档（运行时/清理） |
| 0x10056D97 | sub_10056D97 | 163 | crt |  | CRT/系统库 — call 0x1004e32c, 0x10056d06 | 归档（运行时/清理） |
| 0x10056E3A | sub_10056E3A | 48 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x10056e6a | 归档（运行时/清理） |
| 0x10056E6A | sub_10056E6A | 160 | crt |  | CRT/系统库 — call 0x100502cc, 0x1005e7b7, 0x1005e848 | 归档（运行时/清理） |
| 0x10056F0A | sub_10056F0A | 64 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x10056F50 | sub_10056F50 | 81 | crt |  | CRT/系统库 — call 0x10050305, 0x10050e80, 0x1005f760 | 归档（运行时/清理） |
| 0x10056FA1 | sub_10056FA1 | 98 | crt |  | CRT/系统库 — caller 0x10057950, 0x1005f949 | 归档（运行时/清理） |
| 0x10057003 | sub_10057003 | 178 | crt |  | CRT/系统库 — call 0x10064130 | 归档（运行时/清理） |
| 0x100570B5 | sub_100570B5 | 828 | crt |  | CRT/系统库 — call 0x10046670, 0x100470c0, 0x1004a8d0 | 归档（运行时/清理） |
| 0x100573F1 | sub_100573F1 | 144 | crt |  | CRT/系统库 — call 0x10057481, 0x1005f850, 0x1005f949 | 归档（运行时/清理） |
| 0x10057481 | sub_10057481 | 323 | crt |  | CRT/系统库 — e+000 | 归档（运行时/清理） |
| 0x100575C4 | sub_100575C4 | 137 | crt |  | CRT/系统库 — call 0x1005764d, 0x1005f850, 0x1005f949 | 归档（运行时/清理） |
| 0x1005764D | sub_1005764D | 224 | crt |  | CRT/系统库 — call 0x100470c0, 0x1004a8d0, 0x10057889 | 归档（运行时/清理） |
| 0x1005772D | sub_1005772D | 199 | crt |  | CRT/系统库 — call 0x10057481, 0x1005764d, 0x1005f850 | 归档（运行时/清理） |
| 0x100577F4 | sub_100577F4 | 149 | crt |  | CRT/系统库 — call 0x10049da0, 0x1004e3b9 | 归档（运行时/清理） |
| 0x10057889 | sub_10057889 | 52 | crt |  | CRT/系统库 — call 0x10046b30 | 归档（运行时/清理） |
| 0x100578BD | sub_100578BD | 147 | crt |  | CRT/系统库 — call 0x10057003, 0x10059c90, 0x10064130 | 归档（运行时/清理） |
| 0x10057950 | sub_10057950 | 384 | crt |  | CRT/系统库 — call 0x1004e32c, 0x10056fa1, 0x100570b5 | 归档（运行时/清理） |
| 0x10057AD0 | sub_10057AD0 | 356 | crt |  | CRT/系统库 — call 0x100470c0, 0x1004a8d0, 0x1004e32c | 归档（运行时/清理） |
| 0x10057C34 | sub_10057C34 | 304 | crt |  | CRT/系统库 — call 0x1004a8d0, 0x10058035, 0x1005a040 | 归档（运行时/清理） |
| 0x10057D64 | sub_10057D64 | 65 | crt |  | CRT/系统库 — caller 0x10057da5 | 归档（运行时/清理） |
| 0x10057DA5 | sub_10057DA5 | 441 | crt |  | CRT/系统库 — call 0x10044e70, 0x10057d64, 0x10060ec5 | 归档（运行时/清理） |
| 0x10057F5E | sub_10057F5E | 171 | crt |  | CRT/系统库 — call 0x10060e17, 0x10060ec5, 0x10060ed9 | 归档（运行时/清理） |
| 0x10058009 | sub_10058009 | 44 | crt |  | CRT/系统库 — caller 0x10058078 | 归档（运行时/清理） |
| 0x10058035 | sub_10058035 | 67 | crt |  | CRT/系统库 — call 0x10057da5 | 归档（运行时/清理） |
| 0x10058078 | sub_10058078 | 275 | crt |  | CRT/系统库 — call 0x10057da5, 0x10058009 | 归档（运行时/清理） |
| 0x1005818B | sub_1005818B | 21 | crt |  | CRT/系统库 — caller 0x1004dbe8 | 归档（运行时/清理） |
| 0x100581A0 | sub_100581A0 | 62 | crt |  | CRT/系统库 — call 0x1004e946, 0x10054d40, 0x1005e8b2 | 归档（运行时/清理） |
| 0x100581DE | sub_100581DE | 171 | crt |  | CRT/系统库 — call 0x1004e946, 0x10056cc0, 0x10056f50 | 归档（运行时/清理） |
| 0x10058289 | sub_10058289 | 62 | crt |  | CRT/系统库 — call 0x1004b6e2 | 归档（运行时/清理） |
| 0x100582C7 | sub_100582C7 | 246 | crt |  | CRT/系统库 — call 0x10054d40, 0x100581a0, 0x100583bd | 归档（运行时/清理） |
| 0x100583BD | sub_100583BD | 210 | crt |  | CRT/系统库 — call 0x10054d40, 0x10054f0f, 0x10056988 | 归档（运行时/清理） |
| 0x1005848F | sub_1005848F | 143 | crt |  | CRT/系统库 — call 0x1005e848 | 归档（运行时/清理） |
| 0x1005851E | sub_1005851E | 11 | crt |  | CRT/系统库 — call 0x100582c7 | 归档（运行时/清理） |
| 0x10058529 | sub_10058529 | 395 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x10054d40 | 归档（运行时/清理） |
| 0x100586B4 | sub_100586B4 | 11 | crt |  | CRT/系统库 — call 0x10058529 | 归档（运行时/清理） |
| 0x100586C0 | sub_100586C0 | 96 | crt |  | CRT/系统库 — call 0x10050305, 0x10050e80, 0x1005f760 | 归档（运行时/清理） |
| 0x10058720 | LocaleEnumProc | 34 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x10058742 | sub_10058742 | 115 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x100587B5 | sub_100587B5 | 42 | crt |  | CRT/系统库 — AreFileApisANSI | 归档（运行时/清理） |
| 0x100587DF | sub_100587DF | 43 | crt |  | CRT/系统库 — CompareStringEx | 归档（运行时/清理） |
| 0x1005880A | sub_1005880A | 43 | crt |  | CRT/系统库 — EnumSystemLocalesEx | 归档（运行时/清理） |
| 0x10058835 | sub_10058835 | 43 | crt |  | CRT/系统库 — GetDateFormatEx | 归档（运行时/清理） |
| 0x10058860 | sub_10058860 | 43 | crt |  | CRT/系统库 — GetLocaleInfoEx | 归档（运行时/清理） |
| 0x1005888B | sub_1005888B | 43 | crt |  | CRT/系统库 — GetTimeFormatEx | 归档（运行时/清理） |
| 0x100588B6 | sub_100588B6 | 43 | crt |  | CRT/系统库 — GetUserDefaultLocaleName | 归档（运行时/清理） |
| 0x100588E1 | sub_100588E1 | 43 | crt |  | CRT/系统库 — IsValidLocaleName | 归档（运行时/清理） |
| 0x1005890C | sub_1005890C | 43 | crt |  | CRT/系统库 — LCIDToLocaleName | 归档（运行时/清理） |
| 0x10058937 | sub_10058937 | 43 | crt |  | CRT/系统库 — LCMapStringEx | 归档（运行时/清理） |
| 0x10058962 | sub_10058962 | 43 | crt |  | CRT/系统库 — LocaleNameToLCID | 归档（运行时/清理） |
| 0x1005898D | sub_1005898D | 204 | crt |  | CRT/系统库 — call 0x1004f7bc, 0x1004f804, 0x1005086c | 归档（运行时/清理） |
| 0x10058A5A | sub_10058A5A | 99 | crt |  | CRT/系统库 — api-ms- | 归档（运行时/清理） |
| 0x10058ABD | sub_10058ABD | 79 | crt |  | CRT/系统库 — AppPolicyGetProcessTerminationMethod | 归档（运行时/清理） |
| 0x10058B0C | sub_10058B0C | 31 | crt |  | CRT/系统库 — call 0x10042020, 0x100587b5 | 归档（运行时/清理） |
| 0x10058B2B | sub_10058B2B | 84 | crt |  | CRT/系统库 — call 0x10042020, 0x10058742, 0x1005880a | 归档（运行时/清理） |
| 0x10058B7F | sub_10058B7F | 12 | crt |  | CRT/系统库 — caller 0x10053628 | 归档（运行时/清理） |
| 0x10058B8B | sub_10058B8B | 12 | crt |  | CRT/系统库 — caller 0x1005365e | 归档（运行时/清理） |
| 0x10058B97 | sub_10058B97 | 13 | crt |  | CRT/系统库 — caller 0x10053553 | 归档（运行时/清理） |
| 0x10058BA4 | sub_10058BA4 | 12 | crt |  | CRT/系统库 — caller 0x100534be, 0x10053510, 0x10053553 | 归档（运行时/清理） |
| 0x10058BB0 | sub_10058BB0 | 12 | crt |  | CRT/系统库 — caller 0x100533cb, 0x100534be | 归档（运行时/清理） |
| 0x10058BBC | sub_10058BBC | 63 | crt |  | CRT/系统库 — call 0x10042020, 0x10058860, 0x10058d17 | 归档（运行时/清理） |
| 0x10058BFB | sub_10058BFB | 60 | crt |  | CRT/系统库 — call 0x10042020, 0x100588b6, 0x10058c7b | 归档（运行时/清理） |
| 0x10058C37 | sub_10058C37 | 12 | crt |  | CRT/系统库 — caller 0x1004e87e, 0x1004f77b, 0x10055be7 | 归档（运行时/清理） |
| 0x10058C43 | sub_10058C43 | 56 | crt |  | CRT/系统库 — call 0x10042020, 0x100588e1, 0x10058d17 | 归档（运行时/清理） |
| 0x10058C7B | sub_10058C7B | 63 | crt |  | CRT/系统库 — call 0x10042020, 0x1005890c, 0x10060f92 | 归档（运行时/清理） |
| 0x10058CBA | sub_10058CBA | 93 | crt |  | CRT/系统库 — call 0x10042020, 0x10058937, 0x10058d17 | 归档（运行时/清理） |
| 0x10058D17 | sub_10058D17 | 49 | crt |  | CRT/系统库 — call 0x10042020, 0x10058962, 0x10061010 | 归档（运行时/清理） |
| 0x10058D48 | sub_10058D48 | 11 | crt |  | CRT/系统库 — call 0x100587df | 归档（运行时/清理） |
| 0x10058D53 | sub_10058D53 | 55 | crt |  | CRT/系统库 — call 0x100587b5, 0x100587df, 0x1005880a | 归档（运行时/清理） |
| 0x10058D8A | sub_10058D8A | 35 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x10058DAD | sub_10058DAD | 49 | crt |  | CRT/系统库 — FlsGetValue2 | 归档（运行时/清理） |
| 0x10058DDE | sub_10058DDE | 54 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x10058E14 | sub_10058E14 | 171 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004b931, 0x1004f7bc | 归档（运行时/清理） |
| 0x10058EBF | sub_10058EBF | 92 | crt |  | CRT/系统库 — call 0x10056cc0, 0x100586c0 | 归档（运行时/清理） |
| 0x10058F1B | sub_10058F1B | 221 | crt |  | CRT/系统库 — call 0x1004e32c, 0x10058ff8 | 归档（运行时/清理） |
| 0x10058FF8 | sub_10058FF8 | 452 | crt |  | CRT/系统库 — call 0x10044e70, 0x100462d9, 0x1004a8d0 | 归档（运行时/清理） |
| 0x100591C1 | sub_100591C1 | 61 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x10058f1b | 归档（运行时/清理） |
| 0x100591FE | sub_100591FE | 214 | crt |  | CRT/系统库 — call 0x1004e32c, 0x100592d4 | 归档（运行时/清理） |
| 0x100592D4 | sub_100592D4 | 673 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004a8d0, 0x1004e32c | 归档（运行时/清理） |
| 0x10059575 | sub_10059575 | 62 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x100591fe | 归档（运行时/清理） |
| 0x100595B3 | sub_100595B3 | 224 | crt |  | CRT/系统库 — call 0x10044e52, 0x10044e70, 0x10045850 | 归档（运行时/清理） |
| 0x10059693 | sub_10059693 | 432 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004e3b9, 0x10056cc0 | 归档（运行时/清理） |
| 0x10059843 | sub_10059843 | 254 | crt |  | CRT/系统库 — call 0x10044e52, 0x10044e70, 0x10045850 | 归档（运行时/清理） |
| 0x10059941 | sub_10059941 | 493 | crt |  | CRT/系统库 — call 0x10044e52, 0x10044e70, 0x10045850 | 归档（运行时/清理） |
| 0x10059B2E | sub_10059B2E | 73 | crt |  | CRT/系统库 — call 0x1004aa10, 0x10059941 | 归档（运行时/清理） |
| 0x10059B80 | sub_10059B80 | 149 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x10059C20 | sub_10059C20 | 105 | crt |  | CRT/系统库 — call 0x10050305, 0x10050e80, 0x10056cc0 | 归档（运行时/清理） |
| 0x10059C90 | sub_10059C90 | 15 | crt |  | CRT/系统库 — call 0x1005b770, 0x1005b7a0 | 归档（运行时/清理） |
| 0x10059C9F | sub_10059C9F | 104 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x10059D07 | sub_10059D07 | 66 | crt |  | CRT/系统库 — caller 0x10059db6 | 归档（运行时/清理） |
| 0x10059D49 | sub_10059D49 | 40 | crt |  | CRT/系统库 — caller 0x10059db6 | 归档（运行时/清理） |
| 0x10059D71 | sub_10059D71 | 39 | crt |  | CRT/系统库 — call 0x10059c9f | 归档（运行时/清理） |
| 0x10059D98 | sub_10059D98 | 30 | crt |  | CRT/系统库 — caller 0x10051d02 | 归档（运行时/清理） |
| 0x10059DB6 | sub_10059DB6 | 498 | crt |  | CRT/系统库 — call 0x10042020, 0x10045da0, 0x1004e3a9 | 归档（运行时/清理） |
| 0x10059FA8 | sub_10059FA8 | 152 | crt |  | CRT/系统库 — caller 0x1005a040 | 归档（运行时/清理） |
| 0x1005A040 | sub_1005A040 | 42 | crt |  | CRT/系统库 — call 0x10059fa8 | 归档（运行时/清理） |
| 0x1005A06A | sub_1005A06A | 144 | crt |  | CRT/系统库 — caller 0x1005a0fa | 归档（运行时/清理） |
| 0x1005A0FA | sub_1005A0FA | 106 | crt |  | CRT/系统库 — call 0x1005a06a | 归档（运行时/清理） |
| 0x1005A170 | sub_1005A170 | 75 | crt |  | CRT/系统库 — caller 0x1005a1c0, 0x1005a210 | 归档（运行时/清理） |
| 0x1005A1C0 | sub_1005A1C0 | 70 | crt |  | CRT/系统库 — call 0x1004aab0, 0x1005a170, 0x1005a210 | 归档（运行时/清理） |
| 0x1005A210 | sub_1005A210 | 425 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x1005301c | 归档（运行时/清理） |
| 0x1005A3B9 | sub_1005A3B9 | 53 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x1005A3EE | sub_1005A3EE | 63 | crt |  | CRT/系统库 — call 0x1004aa10, 0x10058b0c | 归档（运行时/清理） |
| 0x1005A42D | sub_1005A42D | 18 | crt |  | CRT/系统库 — caller 0x10051292 | 归档（运行时/清理） |
| 0x1005A43F | sub_1005A43F | 19 | crt |  | CRT/系统库 — caller 0x1005a452 | 归档（运行时/清理） |
| 0x1005A452 | sub_1005A452 | 39 | crt |  | CRT/系统库 — call 0x10058abd, 0x1005a43f | 归档（运行时/清理） |
| 0x1005A479 | sub_1005A479 | 24 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x1005A491 | sub_1005A491 | 198 | crt |  | CRT/系统库 — call 0x100502a9, 0x10050305, 0x10050a5f | 归档（运行时/清理） |
| 0x1005A557 | sub_1005A557 | 381 | crt |  | CRT/系统库 — *? | 归档（运行时/清理） |
| 0x1005A6D4 | sub_1005A6D4 | 177 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x10056cc0, 0x100586c0 | 归档（运行时/清理） |
| 0x1005A785 | sub_1005A785 | 652 | crt |  | CRT/系统库 — call 0x10044e70, 0x10050a42, 0x10056cc0 | 归档（运行时/清理） |
| 0x1005AA11 | sub_1005AA11 | 37 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x1005AA36 | sub_1005AA36 | 60 | crt |  | CRT/系统库 — call 0x10050a83, 0x10050b03 | 归档（运行时/清理） |
| 0x1005AA72 | sub_1005AA72 | 135 | crt |  | CRT/系统库 — call 0x10056cc0, 0x100586c0, 0x1005b4e0 | 归档（运行时/清理） |
| 0x1005AAF9 | sub_1005AAF9 | 11 | crt |  | CRT/系统库 — call 0x1005a557 | 归档（运行时/清理） |
| 0x1005AB04 | sub_1005AB04 | 161 | crt |  | CRT/系统库 — call 0x10044e70, 0x100502a9, 0x10050980 | 归档（运行时/清理） |
| 0x1005ABA5 | sub_1005ABA5 | 77 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x1005ABF2 | sub_1005ABF2 | 131 | crt |  | CRT/系统库 — call 0x1004f395, 0x10056cc0 | 归档（运行时/清理） |
| 0x1005AC75 | sub_1005AC75 | 62 | crt |  | CRT/系统库 — ja-JP | 归档（运行时/清理） |
| 0x1005ACB3 | sub_1005ACB3 | 113 | crt |  | CRT/系统库 — call 0x1004aa10 | 归档（运行时/清理） |
| 0x1005AD24 | sub_1005AD24 | 99 | crt |  | CRT/系统库 — call 0x100470c0 | 归档（运行时/清理） |
| 0x1005AD87 | sub_1005AD87 | 421 | crt |  | CRT/系统库 — call 0x10044e70, 0x10059843, 0x10059b2e | 归档（运行时/清理） |
| 0x1005AF2C | sub_1005AF2C | 341 | crt |  | CRT/系统库 — call 0x10050305, 0x10053a33, 0x10056cc0 | 归档（运行时/清理） |
| 0x1005B081 | sub_1005B081 | 160 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x1005B121 | sub_1005B121 | 72 | crt |  | CRT/系统库 — call 0x10053510, 0x1005af2c | 归档（运行时/清理） |
| 0x1005B169 | sub_1005B169 | 19 | crt |  | CRT/系统库 — call 0x10053502, 0x1005b081 | 归档（运行时/清理） |
| 0x1005B17C | sub_1005B17C | 517 | crt |  | CRT/系统库 — call 0x10044e70, 0x100470c0, 0x1005ac75 | 归档（运行时/清理） |
| 0x1005B381 | sub_1005B381 | 80 | crt |  | CRT/系统库 — call 0x1004aa10 | 归档（运行时/清理） |
| 0x1005B3D1 | sub_1005B3D1 | 24 | crt |  | CRT/系统库 — call 0x1005b381 | 归档（运行时/清理） |
| 0x1005B3E9 | sub_1005B3E9 | 25 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x1005B402 | sub_1005B402 | 55 | crt |  | CRT/系统库 — caller 0x1005b439 | 归档（运行时/清理） |
| 0x1005B439 | sub_1005B439 | 160 | crt |  | CRT/系统库 — call 0x10056cc0, 0x10056f50, 0x1005a0fa | 归档（运行时/清理） |
| 0x1005B4E0 | sub_1005B4E0 | 109 | crt |  | CRT/系统库 — call 0x100470c0, 0x10050305, 0x10059c20 | 归档（运行时/清理） |
| 0x1005B560 | sub_1005B560 | 11 | crt |  | CRT/系统库 — call 0x1005b4e0 | 归档（运行时/清理） |
| 0x1005B570 | sub_1005B570 | 6 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x1005B580 | sub_1005B580 | 17 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x1005B5A0 | sub_1005B5A0 | 10 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x1005B5B0 | sub_1005B5B0 | 6 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x1005B5B6 | sub_1005B5B6 | 104 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x1005B61E | sub_1005B61E | 49 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x1005B650 | sub_1005B650 | 29 | crt |  | CRT/系统库 — caller 0x100520b0, 0x10063af0 | 归档（运行时/清理） |
| 0x1005B670 | sub_1005B670 | 15 | crt |  | CRT/系统库 — caller 0x10051d02 | 归档（运行时/清理） |
| 0x1005B680 | sub_1005B680 | 57 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x1005B6C0 | sub_1005B6C0 | 54 | crt |  | CRT/系统库 — call 0x1005b980, 0x1005b9a0 | 归档（运行时/清理） |
| 0x1005B700 | sub_1005B700 | 102 | crt |  | CRT/系统库 — call 0x1005b980, 0x1005b9a0, 0x1005bca0 | 归档（运行时/清理） |
| 0x1005B770 | sub_1005B770 | 38 | crt |  | CRT/系统库 — caller 0x10059c90 | 归档（运行时/清理） |
| 0x1005B7A0 | sub_1005B7A0 | 471 | crt |  | CRT/系统库 — caller 0x10059c90, 0x10061f70 | 归档（运行时/清理） |
| 0x1005B980 | sub_1005B980 | 26 | crt |  | CRT/系统库 — caller 0x100521f0, 0x1005b6c0, 0x1005b700 | 归档（运行时/清理） |
| 0x1005B9A0 | sub_1005B9A0 | 172 | crt |  | CRT/系统库 — caller 0x1005b6c0, 0x1005b700, 0x10061f70 | 归档（运行时/清理） |
| 0x1005BA50 | sub_1005BA50 | 578 | crt |  | CRT/系统库 — caller 0x10061f90 | 归档（运行时/清理） |
| 0x1005BCA0 | sub_1005BCA0 | 265 | crt |  | CRT/系统库 — caller 0x1005b700, 0x10061f90 | 归档（运行时/清理） |
| 0x1005BDB0 | sub_1005BDB0 | 404 | crt |  | CRT/系统库 — call 0x100618d0, 0x10064090, 0x10064130 | 归档（运行时/清理） |
| 0x1005BF50 | sub_1005BF50 | 183 | crt |  | CRT/系统库 — call 0x100618d0 | 归档（运行时/清理） |
| 0x1005C007 | sub_1005C007 | 25 | crt |  | CRT/系统库 — caller 0x10052ee8 | 归档（运行时/清理） |
| 0x1005C020 | sub_1005C020 | 125 | crt |  | CRT/系统库 — call 0x1005c1e5 | 归档（运行时/清理） |
| 0x1005C09D | sub_1005C09D | 328 | crt |  | CRT/系统库 — call 0x10056cc0, 0x1005c20e, 0x1005c3ba | 归档（运行时/清理） |
| 0x1005C1E5 | sub_1005C1E5 | 41 | crt |  | CRT/系统库 — caller 0x1005c020 | 归档（运行时/清理） |
| 0x1005C20E | sub_1005C20E | 49 | crt |  | CRT/系统库 — call 0x10056cc0, 0x1005cd40 | 归档（运行时/清理） |
| 0x1005C23F | sub_1005C23F | 41 | crt |  | CRT/系统库 — caller 0x1005c268, 0x1005ce24 | 归档（运行时/清理） |
| 0x1005C268 | sub_1005C268 | 129 | crt |  | CRT/系统库 — call 0x1005c23f | 归档（运行时/清理） |
| 0x1005C2E9 | sub_1005C2E9 | 129 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x1005C36A | sub_1005C36A | 80 | crt |  | CRT/系统库 — call 0x1005c020, 0x1005c09d, 0x1005c268 | 归档（运行时/清理） |
| 0x1005C3BA | sub_1005C3BA | 254 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x1005C4B8 | sub_1005C4B8 | 865 | crt |  | CRT/系统库 — call 0x10056cc0, 0x100586c0, 0x10059693 | 归档（运行时/清理） |
| 0x1005C819 | sub_1005C819 | 105 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x1005C882 | sub_1005C882 | 541 | crt |  | CRT/系统库 — call 0x10056cc0, 0x10056f50, 0x100586c0 | 归档（运行时/清理） |
| 0x1005CA9F | sub_1005CA9F | 37 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x1005CAC4 | sub_1005CAC4 | 636 | crt |  | CRT/系统库 — call 0x100539d3, 0x10059693 | 归档（运行时/清理） |
| 0x1005CD40 | sub_1005CD40 | 228 | crt |  | CRT/系统库 — call 0x10056cc0, 0x1005ca9f | 归档（运行时/清理） |
| 0x1005CE24 | sub_1005CE24 | 123 | crt |  | CRT/系统库 — call 0x10056cc0, 0x100586c0, 0x1005c23f | 归档（运行时/清理） |
| 0x1005CEA0 | sub_1005CEA0 | 161 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1005CF50 | sub_1005CF50 | 302 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1005D080 | sub_1005D080 | 263 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1005D190 | sub_1005D190 | 71 | crt |  | CRT/系统库 — call 0x100642e2 | 归档（运行时/清理） |
| 0x1005D1E0 | sub_1005D1E0 | 63 | crt |  | CRT/系统库 — call 0x100642e2 | 归档（运行时/清理） |
| 0x1005D21F | sub_1005D21F | 135 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004e3b9, 0x10058bfb | 归档（运行时/清理） |
| 0x1005D2A6 | sub_1005D2A6 | 153 | crt |  | CRT/系统库 — call 0x10058b2b, 0x1005d398 | 归档（运行时/清理） |
| 0x1005D33F | sub_1005D33F | 89 | crt |  | CRT/系统库 — call 0x10058b2b, 0x1005d398 | 归档（运行时/清理） |
| 0x1005D398 | sub_1005D398 | 52 | crt |  | CRT/系统库 — caller 0x1005d2a6, 0x1005d33f, 0x1005d3cc | 归档（运行时/清理） |
| 0x1005D3CC | sub_1005D3CC | 736 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004e3b9, 0x10053502 | 归档（运行时/清理） |
| 0x1005D6AC | sub_1005D6AC | 186 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004e3b9, 0x10053502 | 归档（运行时/清理） |
| 0x1005D766 | sub_1005D766 | 240 | crt |  | CRT/系统库 — ACP | 归档（运行时/清理） |
| 0x1005D856 | sub_1005D856 | 77 | crt |  | CRT/系统库 — call 0x10044e70, 0x10051f90, 0x10058bbc | 归档（运行时/清理） |
| 0x1005D8A3 | sub_1005D8A3 | 109 | crt |  | CRT/系统库 — call 0x1005a1c0 | 归档（运行时/清理） |
| 0x1005D910 | sub_1005D910 | 527 | crt |  | CRT/系统库 — utf8 | 归档（运行时/清理） |
| 0x1005DB1F | sub_1005DB1F | 163 | crt |  | CRT/系统库 — call 0x10044e70, 0x10053502, 0x1005a1c0 | 归档（运行时/清理） |
| 0x1005DBC2 | sub_1005DBC2 | 75 | crt |  | CRT/系统库 — call 0x10053502 | 归档（运行时/清理） |
| 0x1005DC0D | sub_1005DC0D | 155 | crt |  | CRT/系统库 — call 0x10053502, 0x1005dd07 | 归档（运行时/清理） |
| 0x1005DCA8 | sub_1005DCA8 | 95 | crt |  | CRT/系统库 — call 0x10053502, 0x1005dd07 | 归档（运行时/清理） |
| 0x1005DD07 | sub_1005DD07 | 44 | crt |  | CRT/系统库 — caller 0x1005dc0d, 0x1005dca8, 0x1005e1b2 | 归档（运行时/清理） |
| 0x1005DD33 | sub_1005DD33 | 596 | crt |  | CRT/系统库 — call 0x10044e70, 0x10053502, 0x1005a1c0 | 归档（运行时/清理） |
| 0x1005DF87 | sub_1005DF87 | 209 | crt |  | CRT/系统库 — call 0x10044e70, 0x10053502, 0x1005a1c0 | 归档（运行时/清理） |
| 0x1005E058 | sub_1005E058 | 84 | crt |  | CRT/系统库 — caller 0x1005db1f, 0x1005dd33, 0x1005df87 | 归档（运行时/清理） |
| 0x1005E0AC | sub_1005E0AC | 225 | crt |  | CRT/系统库 — ACP | 归档（运行时/清理） |
| 0x1005E18D | sub_1005E18D | 37 | crt |  | CRT/系统库 — caller 0x1005db1f, 0x1005dd33 | 归档（运行时/清理） |
| 0x1005E1B2 | sub_1005E1B2 | 117 | crt |  | CRT/系统库 — call 0x10053502, 0x1005dd07 | 归档（运行时/清理） |
| 0x1005E227 | sub_1005E227 | 103 | crt |  | CRT/系统库 — call 0x1005a1c0 | 归档（运行时/清理） |
| 0x1005E28E | sub_1005E28E | 496 | crt |  | CRT/系统库 — call 0x10044e70, 0x10053502, 0x10058c7b | 归档（运行时/清理） |
| 0x1005E47E | sub_1005E47E | 123 | crt |  | CRT/系统库 — call 0x10056cc0, 0x100586c0, 0x10058c37 | 归档（运行时/清理） |
| 0x1005E4F9 | sub_1005E4F9 | 53 | crt |  | CRT/系统库 — call 0x10056cc0 | 归档（运行时/清理） |
| 0x1005E52E | sub_1005E52E | 158 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e3a9, 0x1004f7bc | 归档（运行时/清理） |
| 0x1005E5CC | sub_1005E5CC | 35 | crt |  | CRT/系统库 — caller 0x10054d67, 0x100554b2, 0x1005608c | 归档（运行时/清理） |
| 0x1005E5EF | sub_1005E5EF | 146 | crt |  | CRT/系统库 — call 0x100502f0, 0x10050305, 0x10061ac6 | 归档（运行时/清理） |
| 0x1005E681 | sub_1005E681 | 35 | crt |  | CRT/系统库 — caller 0x10054d67, 0x100554b2, 0x1005608c | 归档（运行时/清理） |
| 0x1005E6A4 | sub_1005E6A4 | 275 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004f7bc, 0x1004f804 | 归档（运行时/清理） |
| 0x1005E7B7 | sub_1005E7B7 | 145 | crt |  | CRT/系统库 — call 0x100502f0, 0x10050305, 0x10061ac6 | 归档（运行时/清理） |
| 0x1005E848 | sub_1005E848 | 106 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x100502f0, 0x10050305 | 归档（运行时/清理） |
| 0x1005E8B2 | sub_1005E8B2 | 86 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1005E910 | sub_1005E910 | 103 | crt |  | CRT/系统库 — caller 0x1005e980, 0x1005e9d0, 0x10060f3e | 归档（运行时/清理） |
| 0x1005E980 | sub_1005E980 | 73 | crt |  | CRT/系统库 — call 0x1004aab0, 0x1005e910, 0x1005e9d0 | 归档（运行时/清理） |
| 0x1005E9D0 | sub_1005E9D0 | 437 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x1005301c | 归档（运行时/清理） |
| 0x1005EB90 | sub_1005EB90 | 49 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1005EBD0 | sub_1005EBD0 | 89 | crt |  | CRT/系统库 — call 0x1005eb90, 0x1005ec30, 0x10061ad0 | 归档（运行时/清理） |
| 0x1005EC30 | sub_1005EC30 | 343 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x1005301c | 归档（运行时/清理） |
| 0x1005ED87 | sub_1005ED87 | 219 | crt |  | CRT/系统库 — call 0x10045da0, 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1005EE62 | sub_1005EE62 | 598 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x10050305, 0x10054f6d | 归档（运行时/清理） |
| 0x1005F0B8 | sub_1005F0B8 | 37 | crt |  | CRT/系统库 — caller 0x1005f3fe | 归档（运行时/清理） |
| 0x1005F0DD | sub_1005F0DD | 112 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1005F14D | sub_1005F14D | 377 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x1004e3b9, 0x10050305 | 归档（运行时/清理） |
| 0x1005F2C6 | sub_1005F2C6 | 170 | crt |  | CRT/系统库 — call 0x100502f0, 0x10050305, 0x10054f6d | 归档（运行时/清理） |
| 0x1005F370 | sub_1005F370 | 110 | crt |  | CRT/系统库 — call 0x10050a42, 0x10056cc0, 0x1005a3ee | 归档（运行时/清理） |
| 0x1005F3DE | sub_1005F3DE | 32 | crt |  | CRT/系统库 — call 0x1005ed87 | 归档（运行时/清理） |
| 0x1005F3FE | sub_1005F3FE | 811 | crt |  | CRT/系统库 — call 0x100502a9, 0x100502f0, 0x10050305 | 归档（运行时/清理） |
| 0x1005F729 | sub_1005F729 | 50 | crt |  | CRT/系统库 — call 0x10061e69, 0x10061e9f | 归档（运行时/清理） |
| 0x1005F760 | sub_1005F760 | 7 | crt |  | CRT/系统库 — caller 0x10056f50, 0x100586c0, 0x10059c20 | 归档（运行时/清理） |
| 0x1005F770 | sub_1005F770 | 47 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x1005F79F | sub_1005F79F | 35 | crt |  | CRT/系统库 — caller 0x1005f7c2 | 归档（运行时/清理） |
| 0x1005F7C2 | sub_1005F7C2 | 142 | crt |  | CRT/系统库 — call 0x10059c90, 0x1005f79f | 归档（运行时/清理） |
| 0x1005F850 | sub_1005F850 | 249 | crt |  | CRT/系统库 — call 0x10046b30, 0x1004e32c, 0x1005f7c2 | 归档（运行时/清理） |
| 0x1005F949 | sub_1005F949 | 5326 | crt |  | CRT/系统库 — 1#INF | 归档（运行时/清理） |
| 0x10060E17 | sub_10060E17 | 174 | crt |  | CRT/系统库 — call 0x10060ec5, 0x10060ed9 | 归档（运行时/清理） |
| 0x10060EC5 | sub_10060EC5 | 20 | crt |  | CRT/系统库 — caller 0x10057da5, 0x10057f5e, 0x10060e17 | 归档（运行时/清理） |
| 0x10060ED9 | sub_10060ED9 | 34 | crt |  | CRT/系统库 — caller 0x10057da5, 0x10057f5e, 0x10060e17 | 归档（运行时/清理） |
| 0x10060EFB | sub_10060EFB | 67 | crt |  | CRT/系统库 — caller 0x10060f92 | 归档（运行时/清理） |
| 0x10060F3E | sub_10060F3E | 84 | crt |  | CRT/系统库 — call 0x1005e910 | 归档（运行时/清理） |
| 0x10060F92 | sub_10060F92 | 126 | crt |  | CRT/系统库 — call 0x1004e3b9, 0x10050ca0, 0x10059b80 | 归档（运行时/清理） |
| 0x10061010 | sub_10061010 | 44 | crt |  | CRT/系统库 — call 0x10060f3e | 归档（运行时/清理） |
| 0x1006103C | sub_1006103C | 263 | crt |  | CRT/系统库 — call 0x10044e70, 0x10046b30, 0x10057f5e | 归档（运行时/清理） |
| 0x10061150 | sub_10061150 | 242 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x10061242 | sub_10061242 | 212 | crt |  | CRT/系统库 — call 0x1004aa10, 0x1006243d | 归档（运行时/清理） |
| 0x10061320 | sub_10061320 | 1084 | crt |  | CRT/系统库 — call 0x10044e70, 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x10061760 | sub_10061760 | 64 | crt |  | CRT/系统库 — caller 0x1005a557 | 归档（运行时/清理） |
| 0x100617A0 | sub_100617A0 | 23 | crt |  | CRT/系统库 — call 0x100617b7 | 归档（运行时/清理） |
| 0x100617B7 | sub_100617B7 | 141 | crt |  | CRT/系统库 — call 0x1004aa10, 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x10061844 | sub_10061844 | 12 | crt |  | CRT/系统库 — call 0x1005b121 | 归档（运行时/清理） |
| 0x10061850 | sub_10061850 | 51 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x10061890 | sub_10061890 | 11 | crt |  | CRT/系统库 — call 0x10061850 | 归档（运行时/清理） |
| 0x100618A0 | sub_100618A0 | 38 | crt |  | CRT/系统库 — call 0x1005b6c0 | 归档（运行时/清理） |
| 0x100618D0 | sub_100618D0 | 159 | crt |  | CRT/系统库 — caller 0x1005bdb0, 0x1005bf50 | 归档（运行时/清理） |
| 0x1006196F | sub_1006196F | 178 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x10061A21 | sub_10061A21 | 114 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x1006196f | 归档（运行时/清理） |
| 0x10061A93 | sub_10061A93 | 51 | crt |  | CRT/系统库 — call 0x10061a21 | 归档（运行时/清理） |
| 0x10061AC6 | sub_10061AC6 | 6 | crt |  | CRT/系统库 — caller 0x1005e5ef, 0x1005e7b7 | 归档（运行时/清理） |
| 0x10061AD0 | sub_10061AD0 | 97 | crt |  | CRT/系统库 — caller 0x1005ebd0 | 归档（运行时/清理） |
| 0x10061B31 | sub_10061B31 | 45 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305 | 归档（运行时/清理） |
| 0x10061B5E | sub_10061B5E | 209 | crt |  | CRT/系统库 — caller 0x10061cb3 | 归档（运行时/清理） |
| 0x10061C2F | sub_10061C2F | 77 | crt |  | CRT/系统库 — call 0x10054f6d | 归档（运行时/清理） |
| 0x10061C7C | sub_10061C7C | 55 | crt |  | CRT/系统库 — call 0x1004a720, 0x1004a780, 0x10061cb3 | 归档（运行时/清理） |
| 0x10061CB3 | sub_10061CB3 | 407 | crt |  | CRT/系统库 — call 0x10054f6d, 0x10056a99, 0x10056cc0 | 归档（运行时/清理） |
| 0x10061E4A | sub_10061E4A | 31 | crt |  | CRT/系统库 — CONOUT$ | 归档（运行时/清理） |
| 0x10061E69 | sub_10061E69 | 31 | crt |  | CRT/系统库 — call 0x10061e4a | 归档（运行时/清理） |
| 0x10061E88 | sub_10061E88 | 23 | crt |  | CRT/系统库 — caller 0x10061e9f | 归档（运行时/清理） |
| 0x10061E9F | sub_10061E9F | 85 | crt |  | CRT/系统库 — call 0x10061e4a, 0x10061e88 | 归档（运行时/清理） |
| 0x10061F00 | sub_10061F00 | 108 | crt |  | CRT/系统库 — call 0x1004e3a9, 0x10050305, 0x10062690 | 归档（运行时/清理） |
| 0x10061F70 | sub_10061F70 | 29 | crt |  | CRT/系统库 — call 0x1005b7a0, 0x1005b9a0 | 归档（运行时/清理） |
| 0x10061F90 | sub_10061F90 | 84 | crt |  | CRT/系统库 — call 0x1005ba50, 0x1005bca0, 0x10061f70 | 归档（运行时/清理） |
| 0x10061FF0 | sub_10061FF0 | 94 | crt |  | CRT/系统库 — call 0x10061f70, 0x10061f90, 0x10062570 | 归档（运行时/清理） |
| 0x10062050 | sub_10062050 | 675 | crt |  | CRT/系统库 — call 0x10062b20, 0x10062e0f | 归档（运行时/清理） |
| 0x10062340 | sub_10062340 | 253 | crt |  | CRT/系统库 — call 0x10062b20, 0x10062ee0 | 归档（运行时/清理） |
| 0x1006243D | sub_1006243D | 62 | crt |  | CRT/系统库 — call 0x10050ca0, 0x10058cba | 归档（运行时/清理） |
| 0x1006247B | sub_1006247B | 22 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x100624A0 | sub_100624A0 | 199 | crt |  | CRT/系统库 — caller 0x10062690 | 归档（运行时/清理） |
| 0x10062570 | sub_10062570 | 281 | crt |  | CRT/系统库 — caller 0x10061ff0 | 归档（运行时/清理） |
| 0x10062690 | sub_10062690 | 906 | crt |  | CRT/系统库 — call 0x10052b20, 0x100624a0, 0x10062a20 | 归档（运行时/清理） |
| 0x10062A20 | sub_10062A20 | 242 | crt |  | CRT/系统库 — caller 0x10062690 | 归档（运行时/清理） |
| 0x10062B20 | sub_10062B20 | 539 | crt |  | 日志/诊断 — log10 | 归档（运行时/清理） |
| 0x10062E0F | sub_10062E0F | 193 | crt |  | 日志/诊断 — log10 | 归档（运行时/清理） |
| 0x10062ED0 | sub_10062ED0 | 16 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x10062EE0 | sub_10062EE0 | 243 | crt |  | CRT/系统库 — call 0x10050140, 0x100520b0, 0x10052c20 | 归档（运行时/清理） |
| 0x10062FFE | sub_10062FFE | 614 | crt |  | CRT/系统库 — call 0x10062b20 | 归档（运行时/清理） |
| 0x10063264 | sub_10063264 | 131 | crt |  | CRT/系统库 — call 0x100633cd, 0x10063410, 0x100636a3 | 归档（运行时/清理） |
| 0x100633C0 | sub_100633C0 | 13 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x100633CD | sub_100633CD | 67 | crt |  | CRT/系统库 — caller 0x10063264 | 归档（运行时/清理） |
| 0x10063410 | sub_10063410 | 52 | crt |  | CRT/系统库 — caller 0x10063264 | 归档（运行时/清理） |
| 0x10063444 | sub_10063444 | 50 | crt |  | CRT/系统库 — call 0x100636a3, 0x100638f0 | 归档（运行时/清理） |
| 0x10063480 | sub_10063480 | 117 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x100634F5 | sub_100634F5 | 154 | crt |  | CRT/系统库 — call 0x10042020 | 归档（运行时/清理） |
| 0x100635E0 | sub_100635E0 | 43 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x100636A3 | sub_100636A3 | 10 | crt |  | CRT/系统库 — caller 0x10063264, 0x10063444 | 归档（运行时/清理） |
| 0x100636E0 | sub_100636E0 | 21 | crt |  | CRT/系统库 — caller 0x10065eb4 | 归档（运行时/清理） |
| 0x100636F5 | sub_100636F5 | 23 | crt |  | CRT/系统库 — caller 0x10065eb4, 0x10067984 | 归档（运行时/清理） |
| 0x1006370C | sub_1006370C | 25 | crt |  | CRT/系统库 — caller 0x10062e0f, 0x10065c8f, 0x10067984 | 归档（运行时/清理） |
| 0x10063725 | sub_10063725 | 67 | crt |  | CRT/系统库 — caller 0x10062e0f, 0x10065c8f, 0x10065d6f | 归档（运行时/清理） |
| 0x10063768 | sub_10063768 | 22 | crt |  | CRT/系统库 — caller 0x10067970 | 归档（运行时/清理） |
| 0x100637B5 | sub_100637B5 | 20 | crt |  | CRT/系统库 — call 0x100637c9 | 归档（运行时/清理） |
| 0x100637C9 | sub_100637C9 | 163 | crt |  | CRT/系统库 — call 0x10063870, 0x10063887 | 归档（运行时/清理） |
| 0x10063870 | sub_10063870 | 23 | crt |  | CRT/系统库 — call 0x10063887 | 归档（运行时/清理） |
| 0x10063887 | sub_10063887 | 60 | crt |  | CRT/系统库 — call 0x10063af0 | 归档（运行时/清理） |
| 0x100638D0 | sub_100638D0 | 23 | crt |  | CRT/系统库 — caller 0x10062ee0, 0x100638f0 | 归档（运行时/清理） |
| 0x100638F0 | sub_100638F0 | 499 | crt |  | CRT/系统库 — call 0x10049cd0, 0x100638d0 | 归档（运行时/清理） |
| 0x10063AF0 | sub_10063AF0 | 277 | crt |  | CRT/系统库 — call 0x10044e70, 0x100522a0, 0x100525d0 | 归档（运行时/清理） |
| 0x10063C30 | sub_10063C30 | 67 | crt |  | CRT/系统库 — caller 0x10063c80 | 归档（运行时/清理） |
| 0x10063C80 | sub_10063C80 | 186 | crt |  | CRT/系统库 — call 0x10063c30, 0x10063d40 | 归档（运行时/清理） |
| 0x10063D40 | sub_10063D40 | 49 | crt |  | CRT/系统库 — caller 0x10063c80 | 归档（运行时/清理） |
| 0x10063D80 | sub_10063D80 | 149 | crt |  | CRT/系统库 — caller 0x1004c4a2, 0x10050320 | 归档（运行时/清理） |
| 0x10063E20 | sub_10063E20 | 105 | crt |  | CRT/系统库 — caller 0x10007530, 0x10038820 | 归档（运行时/清理） |
| 0x10063ED8 | sub_10063ED8 | 54 | crt |  | CRT/系统库 — caller 0x10049c30 | 归档（运行时/清理） |
| 0x10063F40 | sub_10063F40 | 73 | crt |  | CRT/系统库 — caller 0x100229e0, 0x100249e0, 0x10025de0 | 归档（运行时/清理） |
| 0x10063F90 | sub_10063F90 | 66 | crt |  | CRT/系统库 — caller 0x10001ad0, 0x10002ab0, 0x10002f10 | 归档（运行时/清理） |
| 0x10063FE0 | sub_10063FE0 | 170 | crt |  | CRT/系统库 — caller 0x10003960, 0x10003db0, 0x10007740 | 归档（运行时/清理） |
| 0x10064090 | sub_10064090 | 31 | crt |  | CRT/系统库 — caller 0x10050030, 0x10050320, 0x10052a70 | 归档（运行时/清理） |
| 0x100640B0 | sub_100640B0 | 117 | crt |  | CRT/系统库 — caller 0x10021320, 0x10022740, 0x10027440 | 归档（运行时/清理） |
| 0x10064130 | sub_10064130 | 31 | crt |  | CRT/系统库 — caller 0x10057003, 0x100570b5, 0x100578bd | 归档（运行时/清理） |
| 0x10064150 | sub_10064150 | 223 | crt |  | CRT/系统库 — caller 0x100570b5 | 归档（运行时/清理） |
| 0x10064230 | sub_10064230 | 178 | crt |  | CRT/系统库 — caller 0x100570b5 | 归档（运行时/清理） |
| 0x100642E2 | sub_100642E2 | 154 | crt |  | CRT/系统库 — caller 0x1005d190, 0x1005d1e0, 0x1005d910 | 归档（运行时/清理） |
| 0x1006437C | sub_1006437C | 119 | crt |  | CRT/系统库 — caller 0x1004601a, 0x10046350 | 归档（运行时/清理） |
| 0x10064400 | sub_10064400 | 26 | crt |  | CRT/系统库 — call 0x10052050 | 归档（运行时/清理） |
| 0x10064420 | sub_10064420 | 747 | crt |  | CRT/系统库 — call 0x10065c8f | 归档（运行时/清理） |
| 0x10064710 | sub_10064710 | 440 | crt |  | CRT/系统库 — call 0x10065d6f | 归档（运行时/清理） |
| 0x100648D0 | sub_100648D0 | 726 | crt |  | CRT/系统库 — call 0x10062b20, 0x10065e4b | 归档（运行时/清理） |
| 0x10064BB0 | sub_10064BB0 | 2887 | crt |  | CRT/系统库 — call 0x10062b20, 0x10065eb4 | 归档（运行时/清理） |
| 0x10065700 | sub_10065700 | 453 | crt |  | CRT/系统库 — call 0x100660ff | 归档（运行时/清理） |
| 0x100658D0 | sub_100658D0 | 254 | crt |  | CRT/系统库 — call 0x10062b20, 0x100661a0 | 归档（运行时/清理） |
| 0x100659D0 | sub_100659D0 | 605 | crt |  | CRT/系统库 — call 0x100661ff | 归档（运行时/清理） |
| 0x10065C8F | sub_10065C8F | 139 | crt |  | CRT/系统库 — atan | 归档（运行时/清理） |
| 0x10065D6F | sub_10065D6F | 147 | crt |  | CRT/系统库 — call 0x10063725, 0x10063887 | 归档（运行时/清理） |
| 0x10065E4B | sub_10065E4B | 10 | crt |  | CRT/系统库 — call 0x10066c08 | 归档（运行时/清理） |
| 0x10065EB4 | sub_10065EB4 | 461 | crt |  | CRT/系统库 — call 0x100636e0, 0x100636f5, 0x10063725 | 归档（运行时/清理） |
| 0x10066081 | sub_10066081 | 40 | crt |  | CRT/系统库 — caller 0x10065eb4 | 归档（运行时/清理） |
| 0x100660FF | sub_100660FF | 147 | crt |  | CRT/系统库 — call 0x10063725, 0x10063887 | 归档（运行时/清理） |
| 0x100661A0 | sub_100661A0 | 14 | crt |  | CRT/系统库 — call 0x10063725, 0x10067984 | 归档（运行时/清理） |
| 0x100661FF | sub_100661FF | 151 | crt |  | CRT/系统库 — call 0x10063725, 0x10063887 | 归档（运行时/清理） |
| 0x100662BE | sub_100662BE | 681 | crt |  | CRT/系统库 | 归档（运行时/清理） |
| 0x1006658E | sub_1006658E | 395 | crt |  | CRT/系统库 — call 0x10065d6f | 归档（运行时/清理） |
| 0x1006673E | sub_1006673E | 671 | crt |  | CRT/系统库 — call 0x10062b20 | 归档（运行时/清理） |
| 0x10066ABA | sub_10066ABA | 7 | crt |  | CRT/系统库 — caller 0x10066c08 | 归档（运行时/清理） |
| 0x10066AC1 | sub_10066AC1 | 327 | crt |  | CRT/系统库 — call 0x10063af0 | 归档（运行时/清理） |
| 0x10066C08 | sub_10066C08 | 51 | crt |  | CRT/系统库 — call 0x10063480, 0x10066aba, 0x10066c3b | 归档（运行时/清理） |
| 0x10066C3B | sub_10066C3B | 60 | crt |  | CRT/系统库 — caller 0x10066c08 | 归档（运行时/清理） |
| 0x10066C99 | sub_10066C99 | 2822 | crt |  | CRT/系统库 — call 0x10062b20 | 归档（运行时/清理） |
| 0x100677BE | sub_100677BE | 425 | crt |  | CRT/系统库 — call 0x100660ff | 归档（运行时/清理） |
| 0x10067970 | sub_10067970 | 20 | crt |  | CRT/系统库 — call 0x10063768, 0x10067984 | 归档（运行时/清理） |
| 0x10067984 | sub_10067984 | 157 | crt |  | CRT/系统库 — sqrt | 归档（运行时/清理） |
| 0x10067A4E | sub_10067A4E | 564 | crt |  | CRT/系统库 — call 0x100661ff | 归档（运行时/清理） |
| 0x10068500 | sub_10068500 | 103 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x10068570 | sub_10068570 | 102 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x100685E0 | sub_100685E0 | 102 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x10068650 | sub_10068650 | 102 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x100686C0 | sub_100686C0 | 102 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x10068730 | sub_10068730 | 102 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x100687A0 | sub_100687A0 | 102 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x10068810 | sub_10068810 | 10 | cleanup |  | 静态析构/清理 — call 0x10042300, 0x100450ae | 归档（运行时/清理） |
| 0x10068820 | sub_10068820 | 99 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x10068890 | sub_10068890 | 10 | cleanup |  | 静态析构/清理 — call 0x10042340, 0x100450ae | 归档（运行时/清理） |
| 0x100688A0 | sub_100688A0 | 122 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x10068920 | sub_10068920 | 102 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x10068990 | sub_10068990 | 114 | cleanup |  | 静态析构/清理 — call 0x100450ae, 0x1004e3b9 | 归档（运行时/清理） |
| 0x10068A10 | sub_10068A10 | 10 | cleanup |  | 静态析构/清理 — call 0x10042340, 0x100450ae | 归档（运行时/清理） |
| 0x10068A20 | sub_10068A20 | 10 | cleanup |  | 静态析构/清理 — call 0x10042340, 0x100450ae | 归档（运行时/清理） |
| 0x10068A30 | sub_10068A30 | 10 | cleanup |  | 静态析构/清理 — call 0x10042300, 0x100450ae | 归档（运行时/清理） |
| 0x10068A3A | sub_10068A3A | 10 | cleanup |  | 静态析构/清理 — call 0x10044b93 | 归档（运行时/清理） |
| 0x10068A44 | sub_10068A44 | 10 | cleanup |  | 静态析构/清理 — call 0x10044477, 0x1004ef60 | 归档（运行时/清理） |
| 0x10068A4E | sub_10068A4E | 10 | cleanup |  | 静态析构/清理 — call 0x10026f60 | 归档（运行时/清理） |
| 0x10068A58 | sub_10068A58 | 10 | cleanup |  | 静态析构/清理 — call 0x10044bd2 | 归档（运行时/清理） |
| 0x10068A62 | sub_10068A62 | 10 | cleanup |  | 静态析构/清理 — call 0x10044b93 | 归档（运行时/清理） |
