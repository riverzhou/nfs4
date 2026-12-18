# vulkana.dll 源码逆向分析报告

本文是对原版 NFS4 `vulkana.dll`（632,320 字节，image base `0x10000000`）的系统性逆向阅读，
不是对当前 Rust 驱动的功能说明。目标是把零售驱动的**设计、调用链、全局状态、补丁、输入、
渲染管线、MAD 处理、配置项**一次读通，作为之后兼容驱动的唯一实现依据。

## 0. 证据与方法

- IDA 数据库：`re/ida/bin/drivers/vulkan/vulkana.dll.i64`
- 已导出的反编译伪代码：`re/decompiled/vulkana/all/`，共 1525 个函数；
  - `re/decompiled/vulkana/exports.md`
  - `re/decompiled/vulkana/imports.md`
  - `re/decompiled/vulkana/functions.json`
  - `re/decompiled/vulkana/globals.csv`
  - `re/decompiled/vulkana/callgraph.json`
- 游戏侧地址来自 `re/decompiled/all/`（6369 个函数）以及 `nfs4.exe.i64`。
- 本文引用地址均为 `vulkana.dll` 的 VA（image base `0x10000000`）或 `nfs4.exe`
  的 VA（image base `0x400000`）。
- 「实锤」= 直接来自反编译代码/IDB 数据；「推断」= 由调用链和日志字符串推得，尚未用
  零售运行态验证。当前没有修改零售 exe/dll，全部为只读分析。

---

## 1. 全局结论

零售驱动不是「THRASH 导出函数的薄封装」，而是一个分成五层的大型兼容层：

1. **THRASH ABI 导出层**：42 个导出，NFS4 实际解析其中 33 个；另 9 个是兼容/内部导出。
2. **GPU 渲染层**：真正的 Vulkan 后端
   - 外部 `shader.vert.spv` / `shader.frag.spv`；
   - 顶点环形缓冲、动态状态缓存、纹理上传槽、swapchain、present 定时；
   - 不是 CPU 光栅器。
3. **显示/窗口层**：
   - `vulkan.ini` 的 `WindowMode`（默认 3 = 无边框全屏）、Monitor、Windowed*；
   - 4:3/16:9/4K/8K 模式表；
   - Widescreen / FrontEndStretch；
   - 自动清除 `WS_EX_TOPMOST`、加 `WS_EX_APPWINDOW`，修复 Alt+Tab；
   - DPI awareness 只在进程还没有窗口时尝试设置。
4. **游戏补丁/hook 层**：
   - 菜单/模式查找 4:3 过滤补丁；
   - VRAM 分辨率限制补丁；
   - 配置分辨率 tie-breaker；
   - Z-buffer/Headlights 选项禁用位清除；
   - 输入（DirectInput 鼠标回调、GetDeviceData vtable、race mouse、SetCursorPos）；
   - MAD 片头补丁和 stream 生命周期保护；
   - 可选的 FPS/镜头/车辆插值/HUD reflow 等大量性能/画质 hook。
5. **诊断层**：
   - `thrash_vulkan.log`、`vulkan.ini` 的 `LogLevel`；
   - 大量带前缀的结构化日志（`[DISPLAY]`、`[WINDOW]`、`[INPUT]`、`[VULKAN]`、
     `[NFS4_MOVIE]`、`[LOAD_SLIDE]`、`[LIFECYCLE]`、`[RESOLUTION]`、`[PERF]` 等）。

一句话：**零售驱动 = Vulkan 渲染器 + 游戏补丁器 + 输入/窗口兼容层 + 诊断系统**。
我们之前把很多精力放在 CPU 光栅器和临时鼠标箭头上，与零售实现方向不一致；正确的
目标应是逐层复刻上述五层。

### 0.1 已发生问题的根因归档

| 现象 | 根因（源码/实测） | 处理 |
|---|---|---|
| 4K/8K 消失 | 早期把 mode 表整体右移一格；4K 本应 mode18 | 已恢复零售 44 项表 |
| 选分辨率只有 4:3 | 未移植零售 `sub_1001D960` 的三条 4:3/VRAM patch | 已移植 `patches.rs` |
| 菜单不是 4:3 | mode1 被改成 800×600；零售 about 强制 mode1=640×480 | 已恢复 |
| 16-bit 选项消失/全 32-bit 崩溃 | 零售 descriptor 仍保留 16-bit 槽位，UI 自己过滤；改表破坏 index | 保留零售原表 |
| Alt+Tab 切不出 | 游戏窗口带 WS_EX_TOPMOST；零售 `sub_10024890` 会清 topmost + APPWINDOW | 已按零售移植 |
| 鼠标双箭头/巨大箭头/不动 | 零售驱动不画光标；游戏用 ShowCursor/SetCursor 隐藏/显示；我们画了 GetCursorPos 软件箭头且尺寸错误 | 应删除软件箭头，按 §5 重新实现输入 |
| 比赛黑屏/无画面 | 尚未定位完成；日志曾出现 race 转换 `pageflip 640x480 nonzero=0 draws=0 tris=0` 后 restore；当前实现是 CPU 光栅器而非零售 GPU 管线 | 按 §6 移植 GPU 渲染；先别把无画面归因于单一补丁 |
| 片头黑/花屏 | 零售 MAD 的 16 MiB stream/refill、三个生命周期 guard、CPU presenter/表面全局未全移植 | 见 §7.4 |
| 菜单 3D 背景黑/预览拼接 | P8 调色板/纹理格式/GPU 状态与零售不一致；当前 CPU 光栅器不是零售管线 | 纹理与 GPU 管线补齐后重测 |
| 4K 物理像素/200% DPI | 游戏窗口在当前进程是 DPI-unaware；零售只在无窗口时设 DPI 并应用 WindowMode | 见 §4.5/§4.3，尚未实现 |

---

## 2. 导出表与 NFS4 实际用到的接口

零售共 47 个导出名（含 5 组地址别名；去重名称 42 个）。NFS4 的 33 个
`GetProcAddress` 名字见 `docs/THRASH_API.md` §9；当前 Rust 驱动正好提供了这 33 个。

额外导出的 9 个（NFS4 不解析）：

- `_THRASH_createwindow@16` / `_THRASH_destroywindow@4`：返回 1，不做实际窗口创建。
- `_THRASH_drawsprite@8` / `_THRASH_drawspritemesh@12`：Expansion 实现存在，但 NFS4 不解析。
- `_THRASH_getstate@4`：返回状态缓存值；NFS4 不解析。
- `_THRASH_getwindowtexture@4`：返回 1；NFS4 不解析。
- `_THRASH_idle@0`：返回 1；NFS4 不解析。
- `_THRASH_tfree@4`：释放单个纹理；NFS4 不解析。
- `_THRASH_tupdaterect@36`：零售实现直接返回 1（不更新）；NFS4 不解析。

另有一个非 THRASH 导出：

- `NFS4_GetFrameProbeStats` @ `0x10012280`，cdecl，写 80 字节诊断结构；NFS4 不导入。

> 结论：当前驱动没有实现 9 个额外导出并不影响 NFS4 加载；但若宣称「完整替代
> vulkana.dll」，仍应补齐这些兼容导出。**鼠标问题不可能是缺失 drawsprite 造成的**，
> 因为 NFS4 没有解析它。

关键别名：

- `drawtrifan@12` 与 `drawtristrip@12` 共用 `0x1001EDE0`。
- `readrect@24` 与 `writerect@24` 共用 `0x1001EDF0`。
- `selectdisplay@4` 与 `unlockwindow@4` 共用 `0x10020290`（返回 1）。

完整导出表见附录 A。

### 2.1 导出行为速览（反编译结果）

| 导出 | 零售行为 |
|---|---|
| `about` | 建 descriptor、强制 mode1=640、dword6=3、安装显示补丁 |
| `clearwindow` | 通过实际渲染/帧流程清屏，不是直接 memset |
| `clip` | **直接返回 1，不设置裁剪** |
| `createwindow`/`destroywindow` | 返回 1 的兼容入口 |
| `drawline`/`drawlinemesh`/`drawlinestrip` | 图元提交（line 走 `sub_100381E0`） |
| `drawpoint*` | 零售对部分入口只做兼容/日志 |
| `drawquad*`/`drawtri*`/`drawtrimesh` | GPU 批次提交 |
| `drawsprite*` | 展开成 quad；NFS4 不解析 |
| `flushwindow` | `sub_100362A0` 刷新/提交批次 |
| `getstate` | 返回 `dword_11097278[state]` 缓存；>=0x400 返回 1 |
| `getwindowtexture` | 返回 1 |
| `idle` | 返回 1 |
| `init` | 日志、配置、补丁、可选 hook、MAD 安装 |
| `is` | 返回 **100**（不是 1） |
| `lockwindow` | 返回静态 20 字节描述符 `&off_1008F0F0` |
| `pageflip` | 帧结束、提交、present、pacing |
| `readrect` | 读回当前表面（截图/调试） |
| `restore` | 重置 limiter、abort 当前帧；不重建设备 |
| `selectdisplay`/`unlockwindow` | 共用 `0x10020290`，返回 1 |
| `setstate` | 0x400 项缓存；设置渲染/纹理状态 |
| `settexture` | 绑定/清除纹理 |
| `setvideomode` | 查 44 项模式表、widescreen、swapchain |
| `sync` | 等待队列/帧同步，处理 pacing |
| `talloc`/`tupdate`/`tfree`/`treset` | 纹理登记/上传/释放/重置（treset 把 handle 基数重置为 4096） |
| `tupdaterect` | 直接返回 1（不更新） |
| `window` | 捕获 HWND、Alt+Tab/窗口/swapchain 路径 |
| `writerect` | 写锁定表面 |

---

## 3. 启动顺序与描述符

### 3.1 `THRASH_about`（`0x1001DDB0`，`1001DDB0__THRASH_about_0.c`）

调用顺序（实锤）：

1. `sub_1001DC20()`：DPI awareness（仅当当前进程**没有顶层窗口**时尝试）。
2. `sub_100042B0()`：读 `vulkan.ini [Display]` 的 Widescreen / FrontEndStretch。
3. 强制 `mode 1 = 640×480`（如果当前不是）：
   ```
   if (dword_1008F148 != 640 || dword_1008F14C != 480) {
       width = 640; height = 480;
       log("[DISPLAY][FRONTEND_ADVERTISED] ... other mode entries unchanged");
   }
   ```
4. `sub_1001D960()`：游戏补丁（4:3 菜单/模式检查、VRAM 限制、配置分辨率、
   Z/Headlights 禁用位；详见 §7）。
5. `sub_1001B430()` / `sub_1001B3C0()`：透视/镜头光晕 hook 探测。
6. 一次初始化所有 mode 的 `dword6 = 3`：
   ```
   for (i = 10; i <= 440; i += 10) dword_1008F138[i] = 3;
   ```
   （即 44 个 40 字节 mode entry 的 `+0x18` 字段从 2 改为 3。）
7. 首次调用时清空/填入 descriptor `dword_110D8298`。
8. 打印 `[DIAG][ABOUT] ...`，返回 `&dword_110D8298`。

**DESCRIPTOR 字段（字节级，实锤）**：

| 偏移 | 值 | 含义 |
|---:|---|---|
| +0x00 | `0x44334438` | Signature |
| +0x04 | `208` | Size |
| +0x08 | `115` | Version |
| +0x0C | `0x121` | Caps（LINE_WIDTH + WINDOWED + 0x100） |
| +0x10 | `8` | MinTextureWidth |
| +0x14 | `0x2000` | MaxTextureWidth |
| +0x18 | `1` | MultipleTextureWidth |
| +0x1C | `8` | MinTextureHeight |
| +0x20 | `0x2000` | MaxTextureHeight |
| +0x24 | `1` | MultipleTextureHeight |
| +0x28 | `0` | ClipAlign |
| +0x2C | `34` | ActiveTextureFormatStatesCount |
| +0x30 | `0x10090180` | TextureFormatStates 指针 |
| +0x34 | `10` | ActiveUnknownValuesCount |
| +0x38 | `0x1008F888` | UnknownValues 指针 |
| +0x3C | `44` | ModeCount（dummy mode0 之外的有效条目数） |
| +0x40 | `0x1008F120` | Mode 数组指针（45 条：index 0 全零 dummy，1..44 有效） |
| +0x44 | `8` | MaximumSimultaneousTextures |
| +0x48 | `0` | 保留/未使用（`THRASH_about` 清零） |
| +0x4C | `0x20385844` | Name = `"DX8 "` |
| +0x6C | 0 | SubType |
| +0x70 | `0x40000000` | MemorySize |
| +0x74 | `0` | MemoryType |
| +0x78 | `0x40000000` | Author（观察到的哨兵值，游戏不 deref） |
| +0x7C | `8` | DXV |
| +0x80.. | 0 | DeviceName[80] |

**TextureFormatStates (`0x10090180`, 34 个 u32)**：当前 IDB 读出为
**32 个 `1` + 最后 2 个 `0`**。不要照抄文档里“全 1”的说法。
**UnknownValues (`0x1008F888`, 10 个 u32)**：全 1。

> 2026-12-17 审计校正：上面的字段偏移已按 `THRASH_about` 里的实际写地址
> （`dword_110D8298` 起）和 DLL 原始字节重新核对。早先表格在 +0x08..+0x44
> 一段整体错位了 4 字节（把 version 写成了 +0x0C），已修正。

> 当前 Rust 驱动差异：
> - `formats = vec![1u32; 34]`，最后两项应为 0；
> - `author = 0`，零售写 `0x40000000`；
> - 其余字段基本对齐。这些属于描述符精度差异，应在正式兼容阶段修正。

### 3.2 模式表（`0x1008F120`，stride 40 字节）

`0x1008F120` 处实际有 **45 条有效记录**（index 0..44），
`Mode { width,height,bits,format,is_active,dword5,dword6,unk[3] }`。
descriptor 的 `ModeCount=44` 是除 dummy mode 0 之外的有效模式数；
`THRASH_about` 的循环 `for (i=10; i<=440; i+=10) dword_1008F138[i]=3`
正好写 mode1..mode44 的 `+0x18` 字段（dword6）。静态初值中每条有效记录
dword5=3、dword6=2；about 把 dword6 改成 3。mode 0 整条全零。

- mode 0：全零；
- mode 1：640×480 32-bit fmt 6；
- mode 2：800×600 32-bit；
- …
- mode 10：1920×1080 32-bit；
- mode 12：1920×1440 32-bit；
- **mode 18：3840×2160 32-bit（4K）**；
- **mode 20：7680×4320 32-bit（8K）**；
- mode 21..40：与 1..20 对应尺寸的 16-bit fmt 4；
- mode 41：3840×1080 32-bit；
- mode 42：5120×1440 32-bit；
- mode 43：3840×1080 16-bit；
- mode 44：5120×1440 16-bit。

`THRASH_about` 会把 mode 1 固定为 640×480，并写 `+0x18`（dword6）为 3。
`THRASH_setvideomode` 直接按 **mode index** 查表，因此 index 不能平移。
早期提交 `cd9409f` 把整张表右移一格（mode0=640、mode1=800、4K 变 mode17），这是
4K 消失、菜单从 640 变成 800 的根因；现已恢复。

16-bit 条目在零售 descriptor 中确实存在（mode 21..40、43、44），但游戏自己构建
Screen Size UI 时只列 32-bit；不能把 16-bit 从表里删掉/改成全 32-bit，否则 index 语义
和游戏读取都会坏。之前实测全 32-bit 会让游戏 `screen.c(563)` 崩溃。

### 3.3 `THRASH_init`（`0x1001EF50`）

顺序（实锤）：

1. `sub_10021E40()`：**日志初始化**（不是 DPI）；读取 `Logging/LogLevel`、`Misc/LogLevel`，
   打开 `thrash_vulkan.log`。`THRASH_init` 这里检查 `dword_110B38A4`，若 DPI 设置失败
   打印 `[DISPLAY] Could not set Windows DPI scaling mode`。
2. `sub_100042B0()`：读 Widescreen/FrontEndStretch。
3. `sub_1001D960()`：游戏补丁（同 about）。
4. `sub_1001B4A0()`：可选性能/镜头/车辆/HUD hook 安装（按 ini 开关）。
5. MAD stream 补丁（`0x4E8EDA` / `0x4E8EFA`，16 MiB）。
6. MAD stream 生命周期 guard（`0x52E127/13B/263` → `sub_1001FD60/1FDF0/1FF10`）。
7. `sub_100238B0()`：镜头光晕 probe/其他初始化。
8. MAD CPU primary surface 补丁 `0x4E8117`。
9. MAD CPU presenter trampoline `0x4E8A9D`。
10. 返回 1。

当前 `mad.rs` 只做了第 8、9 步；第 5、6 步未做，所以片头仍然不对。

---

## 4. 显示、视频模式、窗口

### 4.1 `vulkan.ini [Display]`

零售默认值（来自零售 ini 与代码默认值）：

| 键 | 默认 | 用途 |
|---|---:|---|
| `WindowMode` | 3 | 0=保留原窗口；1=窗口化；2=无边框；3=无边框全屏；4=独占全屏 |
| `Monitor` | 0 | 0=自动；N=第 N 个显示器 |
| `WindowedWidth` | 1280（ini 可设 3840） | WindowMode 1/2 |
| `WindowedHeight` | 720（ini 可设 2160） | WindowMode 1/2 |
| `WindowedX/Y` | -1 | 1/2 时位置；-1 居中 |
| `AnisotropicFiltering` | ini 16 | 0..4 |
| `AntiAliasing` | ini 8 | 0..3 |
| `Widescreen` | 1 | 总开关 |
| `FrontEndStretch` | 0 | 0=主菜单 4:3；1=拉伸主菜单 |

`sub_100042B0()` 把 Widescreen 写到 `byte_11098281`、`byte_11098331`，把 FrontEndStretch
写到 `byte_110990E5`；并打印：
`[DISPLAY] WidescreenScaling=%u`、`[DISPLAY] Main menu: 4:3/stretched`、
`[DISPLAY] RaceWidescreenMode=...`。

### 4.2 `THRASH_setvideomode(mode, pending, depth)`（`0x10020D20`）

实锤流程：

1. 清帧状态/计数器，保存 `mode` 到 `dword_1008CF64`。
2. 默认 `w=640,h=480,bpp=32`。
3. 如果 `mode` 在约 `1..45` 且 `dword_1008F120[10*mode] != 0`：
   从 mode 表读 `w,h,bpp`；否则走默认 640×480×32。
4. `sub_1001EE60(mode, modeEntry)`：把 `mode-1` 写入游戏配置
   (`MEMORY[0x7C3D20]` 等)，并设置 `MEMORY[0x741D70]=1`；日志
   `[RESOLUTION][PERSIST] mode=... -> config index=...`。
5. 计算窗口/引擎尺寸：
   - `nativeWide = Widescreen && 3*w > 4*h`；
   - `legacyCompat = (mode == 2 || mode == 4 || mode == 20)`；
   - 设置 `dword_110CF2F4`（race widescreen 标志）；
   - `RaceWidescreen` 日志/`byte_11095B26`；
   - `FrontEndStretch = FrontEndStretch && mode==1 && 640×480 && raceFlag==0`；
   - 打印 `[DISPLAY][MODE_PATH]`。
6. 打印 `[INPUT][MODE_RANGE] physical=... engineCanvas=... mouse=...`（读游戏
   `MEMORY[0x9ED664]/[9ED668]`，不修改）。
7. 填 `off_1008F0F0` 指向的 lockwindow 结构：pitch = `w*(bpp/8)`，format=6/4/...，
   width/height。
8. 如果 swapchain 当前尺寸和 surface caps 兼容则 **复用**（`[PERF][MODE_REUSE]`）；
   否则 `vkDeviceWaitIdle`、销毁/重建 swapchain，必要时 `sub_100249E0`。
9. 返回 1。

重要：**零售驱动自己会把 mode1 强制 640×480**；`THRASH_setvideomode` 的 frontend
`FrontEndStretch` 也只在 mode1=640×480 时可能启用；默认 `FrontEndStretch=0`，因此主菜单
是 4:3。当前 Rust 驱动用 800×600 的 frontend 和按源宽高比 fit 的行为，与零售默认不完全
一致；先按零售 mode/配置与窗口逻辑对齐，再谈 4K 呈现。

### 4.3 零售窗口模式（`sub_10022FF0` / `sub_10023340`）

- `WindowMode` 默认 **3**。
- `sub_10023340()` 在 HWND 捕获时应用：
  - 选择 Monitor（`EnumDisplayMonitors`/`GetMonitorInfoA`）；
  - WindowMode 1：窗口化，`AdjustWindowRectEx`，client target = WindowedWidth/Height；
  - WindowMode 2：无边框窗口；
  - WindowMode 3：无边框全屏，覆盖 monitor rect；
  - WindowMode 4：独占全屏（Vulkan `VK_EXT_full_screen_exclusive` 路径）；
  - 设置 style/exstyle `0x40000`（APPWINDOW）并 `SetWindowPos(HWND_NOTOPMOST...)`。
- 这正是用户要求「能 Alt+Tab 切出去」的官方实现。我们已在 `win32.rs` 移植了
  `sub_10024890` 的 topmost/APPWINDOW 清理；**WindowMode 1/2/3/4 的窗口尺寸/样式切换
  尚未实现**，当前游戏窗口仍是游戏自己创建的大小。

### 4.4 Alt+Tab 修复（`sub_10024890`）

`THRASH_window` 调用 `sub_10024890(hwnd)`：

```
ex = GetWindowLongA(hwnd, GWL_EXSTYLE);
ex = (ex & 0xFFFBFF77) | 0x40000;      // 清 WS_EX_TOPMOST 等，加 WS_EX_APPWINDOW
SetWindowLongA(hwnd, GWL_EXSTYLE, ex);
SetWindowPos(hwnd, HWND_NOTOPMOST(-2), 0,0,0,0,
             SWP_NOSIZE|NOMOVE|NOACTIVATE|FRAMECHANGED /* 0x33 */);
log("[WINDOW] Enabled Alt+Tab/Desktop access for HWND ...");
```

另外它还会重建 surface/swapchain，日志 `[WINDOW] ...`。
我们的驱动之前用测试脚本强制置顶，导致切不出去；现在在 `present_shadow` 里按此清 topmost，
实测 exstyle 为 `0x40000`、`WS_EX_TOPMOST=False`。但未实现 `sub_10023340` 的
WindowMode 几何/样式，长期仍需补齐。

### 4.5 DPI（`sub_1001DC20`）

- 仅当进程当前没有顶层窗口时，尝试：
  - `SetProcessDpiAwarenessContext(-4)`（PER_MONITOR_AWARE_V2）；
  - 如果 ERROR_INVALID_PARAMETER(87)，再试 -3；
  - 再退回 `SetProcessDPIAware()`；
  - 保存错误到 `dword_110B38A4`，由 init 打印。
- 如果已经有本进程窗口（游戏窗口通常已由 NFS4 创建），**直接返回，不设置 DPI**。
- 这解释了为什么我们之前在 `init` 无条件设置 DPI 会让游戏 abort：零售的代码有
  “已有窗口就不动 DPI”的检查，且失败不是致命。

### 4.6 Vulkan swapchain / 全屏

`sub_100249E0` 负责：
- `vkCreateWin32SurfaceKHR`（懒创建，HWND 来自 `THRASH_window`）；
- surface support/queue family；
- `VK_EXT_full_screen_exclusive`（`vkGetPhysicalDeviceSurfaceCapabilities2KHR`、
  `vkAcquireFullScreenExclusiveModeEXT`、present modes2）；
- 选择 present mode（FIFO/MAILBOX/IMMEDIATE，受配置/扩展影响）；
- swapchain 创建、minImageCount、B8G8R8A8、transfer src/dst；
- 失败时 fallback 到 borderless；
- `sub_10034F40` 做 acquire/fence；`sub_1003D590` 结束 command buffer；
- Google display timing / present id / present wait 作为可选扩展。

当前 Rust 驱动只有简化的 surface/swapchain 与 `vkCmdBlitImage`，没有这些全屏/呈现策略。

---

## 5. 输入、鼠标与光标

这一节是之前判断错误的根因，必须和游戏侧代码一起看。

### 5.1 游戏侧（`re/decompiled/all/`，不是驱动）

- `sub_54E920`（创建窗口）：
  - 窗口类 `hCursor = LoadCursorA(nullptr, 0x7F00)`（IDC_ARROW）；
  - 若 `*(byte*)(state+1121)`（全屏标志）非零：`SetCursor(nullptr)` 且
    **`ShowCursor(false)`**，即游戏自己隐藏系统光标。
- `sub_54E220`（WM_ACTIVATE 消息 handler）：
  - 若 `LOWORD(wParam) != 0 && HIWORD(wParam) == 0`（WA_ACTIVE，Alt+Tab 激活）：
    走 `DefWindowProcA` 后 **直接 return**，**不调用 ShowCursor(true)**；
  - 其它激活（例如 WA_CLICKACTIVE，点击非活动窗口）才继续走到
    **`ShowCursor(true)`**。
- `sub_54EAD0`（消息循环）：每帧若全屏且 `sub_55B040()!=0 && sub_55AF90()==0`
  （没有菜单/模态状态），再次 `ShowCursor(false)`。
- `sub_54DCE0`：`ClientToScreen` 后 `SetCursorPos(...)`，然后 `SetCursor(nullptr)`。
- `sub_55CAA0`：把鼠标坐标 clamp 到矩形，调用 `sub_54DCE0`；坐标存在
  `dword_9EDAD4/9EDAD0`。
- `sub_55C9B0`：把上述坐标复制到 `dword_5C3910/5C3914`。
- `sub_55AF90`：`dword_9EDA8C != 0 || dword_5C5970 != 0`（菜单/模态状态）。
- `sub_55B040`：hWnd/启动状态。

**结论（实锤）**：零售**驱动不负责画菜单光标**。游戏自己用 Win32 的
`ShowCursor`/`SetCursor` 控制系统光标；全屏初始化会 `ShowCursor(false)`，只有在
`WA_CLICKACTIVE`（点击激活）或错误对话框等路径才 `ShowCursor(true)`。
所以：

- 菜单里“光标不显示/不动”可能是**游戏把系统光标 count 设为负**，加上用
  Alt+Tab 激活只产生 WA_ACTIVE，游戏没有把它加回来；
- 系统光标位置被游戏内部的 `sub_55CAA0`/`sub_54DCE0` 驱动，`SetCursor(nullptr)`
  只是隐藏，不改变坐标；
- 零售驱动**没有**软件光标，也没有 `ShowCursor`/`SetCursor`/`LoadCursor` 导入；
  我们之前自己画的软件箭头不是零售行为，而且当前实现还有缩放错误（16×16 的
  per-cell 尺寸被当成了 cell 大小，导致巨大箭头）。

### 5.2 驱动侧（`vulkana.dll`）的输入 hook

零售驱动只做**坐标映射/兼容**，不画光标：

1. `sub_10005860`（`10005860_sub_10005860.c`）：
   - 把游戏全局回调 `MEMORY[0x689528]` 从原函数替换为 `sub_100057C0`，
   - 保存原函数到 `dword_110B3A24`；
   - 日志 `[INPUT] DirectInput mouse callback hooked at ...`。
2. `sub_10005D30`：
   - 找到 `MEMORY[0x689440]`（DirectInput 设备对象），替换其 vtable `+40` 的
     `GetDeviceData` 为 `sub_10005900`；
   - 日志 `[INPUT] DirectInput GetDeviceData hook installed at ...`。
3. `sub_10005900`：
   - 调原 `GetDeviceData`；
   - 仅在 widescreen/legacy race 条件下，把 DirectInput 鼠标数据按 HUD/逻辑坐标映射
     重写；调用 `sub_100055F0` 计算内容矩形；
   - 处理 raw mouse data。
4. `sub_10005E30`：
   - 从 `MEMORY[0x689510]/[0x689514]`（游戏当前原生光标位置）读坐标；
   - clamp 到 engine canvas ±64，写 `dword_11096784/11096770`（驱动保存的光标位置）；
   - 打印 `[INPUT][NATIVE_CURSOR]`；
   - 按条件安装 `sub_10005D30`/`sub_10005860`，切换 race widescreen 标志。
5. `sub_10006230`：race mouse 物理→HUD→逻辑映射。
6. `sub_10006540`：WM mouse 回调观测日志。
7. `sub_1001A8C0`：补游戏两个 race mouse 调用点到 `sub_10019E90`（hooking
   logical coordinate mapping），日志 `NFS4 race mouse coordinate hook installed`。
8. `sub_1001AA00`：hook nfs4 IAT `SetCursorPos`（`0x58F7EC`）到 `sub_100065B0`：
   - 非 legacy race 时直接透传；
   - legacy race 时按 HUD 矩形重映射鼠标坐标，再调用原 `SetCursorPos`。
9. `THRASH_setvideomode` 只打印 `[INPUT][MODE_RANGE]` 并读取游戏 mouse range；
   真正的鼠标范围由游戏/上述 hook 维护。

### 5.3 对当前鼠标问题的直接结论

- 之前加 `ShowCursor(1)+SetCursor` 是错的：游戏自己在维护光标可见性；
- 之后完全删掉软件箭头导致“没有光标”，是因为游戏隐藏了系统光标且 Alt+Tab 激活
  不 `ShowCursor(true)`；
- 恢复软件箭头也不对：零售驱动不画光标，且当前软件箭头尺寸/位置算法错误；
- 正确方向：先不要动光标显示，按 §5.1 精确复现游戏/驱动输入路径：
  - 保留 `ShowCursor/SetCursor` 由游戏控制；
  - 如要兼容零售，在驱动里实现 §5.2 的 DirectInput/SetCursorPos 坐标 hook；
  - 菜单光标问题应先修游戏激活/菜单状态（例如 WA_CLICKACTIVE 路径、菜单标志），
    而不是在驱动里画箭头。

---

## 6. 渲染子系统（GPU）

### 6.1 顶点与图元

- 顶点布局 `Rvx` 32 字节：`x,y,z,rhw,color,specular,u,v`，屏幕空间、y 向下、
  `rhw=1/w`（见 `docs/THRASH_API.md` §4/§5）。
- 图元导出：`drawline*`、`drawpoint*`、`drawtri*`、`drawquad*`、`drawtristrip/fan`、
  `drawquadmesh`、`drawtrimesh`、`drawsprite*`。
- `_THRASH_drawsprite@8`（`0x1001E8E0`）：
  - `a1` 是 sprite 描述结构（宽/高/颜色/纹理坐标等字段）；
  - `a2` 是一个 Rvx；
  - 构造两个对角点，用 `sub_1003B640` 展开成 4 个顶点/一个 quad；
  - NFS4 不解析这个导出。
- `drawspritemesh` 通过 indices 逐个展开。
- 图元展开/批次提交由 `sub_1003B640` 及 0x1003xxxx 系列完成；最终走
  Vulkan command buffer + `vkCmdDraw`。
- 零售对 `drawpoint` 等个别导出可能只是日志/空实现；以反编译实际代码为准，
  不要仅按文档假设所有导出都画图。

### 6.2 状态机

- `THRASH_setstate@8`（`0x10020490`）：
  - 状态号 `<0x400`；用 `dword_11097278[state]` 做缓存（初始值/旧值）；
  - 高 16 位是 texture stage（见 `docs/THRASH_API.md` §7.1）；
  - 处理具体 state（颜色/深度/alpha/fog/纹理等），把状态写入驱动全局；
  - 部分诊断开关会打印 `[DIAG][STATE ...]`；
  - `getstate` 返回缓存值，>=0x400 返回 1。
- 具体 state ID 和语义见 `docs/THRASH_API.md` §7.2；这是目前最可靠的状态表。
- 实际 Vulkan pipeline 状态在渲染提交时按这些全局应用（不是每个 setstate 立即重建
  pipeline）。

### 6.3 纹理

- `talloc(w,h,fmt,palette,state)`：分配/登记纹理，返回递增 handle；记录
  `[NFS4_MOVIE][TALLOC]`（64×64 fmt 4 RGB565 的特殊用途）等日志。
- `tupdate(handle,pixels,palette)`：触发 `sub_10031E10` 纹理上传；
  上传走 staging buffer/槽、`vkMapMemory`/`vkCmdCopyBufferToImage` 一类的路径；
  NFS4 主要只传 level 0，真实驱动可自己生成 mip。
- `treset`：释放全部纹理，handle 计数重置为 **4096**（`dword_1008F87C=4096`）；
  `sub_10033AC0` 清理资源。
- `tfree`：从调试列表移除并释放。
- `tupdaterect`：零售**直接返回 1**（不改像素）；`createwindow`/`destroywindow` 也返回 1。
- `settexture(handle)`：更新绑定，`handle 0` 清除绑定。
- 格式表见 `docs/THRASH_API.md` §6；游戏实际用到 P8、R5G6B5、A8R8G8B8、R4G4B4、
  DXT1/3/5 等。**P8 调色板**需要按纹理格式支持处理（当前 Rust 的 P8 只是占位，
  很可能是菜单背景黑/预览异常的行为来源）。
- `lockwindow` 返回静态 descriptor（`off_1008F0F0`），字段由 `setvideomode` 更新：
  data/pitch/format/width/height，供 game 直接写像素；`unlockwindow` 返回 1。

### 6.4 帧、呈现、读回

- `THRASH_pageflip`（`0x1001FFB0`）：
  - 计数器/加载 trace；
  - 调用 `sub_1001DFF0`/`sub_10004190`/`sub_10003960` 等帧边界；
  - `sub_10034F40`：acquire next image、fence、readrect copy；
  - `sub_1003D590`：结束 command buffer、提交；
  - present、fence、帧 pacing；
  - 有可选的 `VK_KHR_present_wait` / `VK_GOOGLE_display_timing`。
- `THRASH_clearwindow`：走实际渲染清除（不是简单 CPU memset），内部调用
  `sub_1001E110`/`sub_1001DFF0`；与 material color/depth 相关。
- `THRASH_flushwindow`：`sub_100362A0`（flushing/batch）。
- `THRASH_clip`：零售实现**直接返回 1，不设置 clip**（实锤）；
  当前 Rust 驱动却在改变 clip，属于行为差异。游戏实际为什么仍能正确裁剪，需要看游戏
  自己是否用 scissor/其他状态；兼容时不要自行扩展零售没有的行为。
- `THRASH_restore`：只重置帧 limit/abort 当前帧（`sub_100370C0`）并 arm trace；
  **不重建 device/swapchain**；返回 1。
- `THRASH_sync`：等待 queue idle/帧同步，处理 pacing；不是空操作。
- `readrect`/`writerect`：读写锁定表面；`readrect` 支持截图/读回。
- `clip`、`createwindow`、`destroywindow`、`getwindowtexture`、`idle`、`tupdaterect`
  等是 no-op/兼容实现，不要过度实现。

### 6.5 渲染管线初始化

- `sub_1002F820` 从磁盘读 `shader.vert.spv` / `shader.frag.spv`：
  - 搜索路径包含 `drivers\vulkan\...`、`src\...` 等；
  - 失败日志 `[VULKAN] FATAL: Failed to read shader files!`；
  - 创建 `VkShaderModule`、pipeline layout、graphics pipelines。
- 顶点缓冲、descriptor set、dynamic UBO、push constants 在 `0x1002...`/`0x1003...`
  中被绑定。
- 当前 Rust 驱动是 **CPU rasterizer + `vkCmdBlitImage`**，没有这条 GPU 渲染链；
  这意味着：
  - 4K/8K 性能不可能与零售一致；
  - 状态、alpha test、fog、纹理格式、颜色空间等容易逐项偏离；
  - 继续在 CPU 光栅器上修局部 bug 是错误方向。要真正 100% 兼容，必须移植这条
    Vulkan 管线（也可以复用现有 `crates/nfs4-gfx` 的 Vulkan 基础设施，但 ABI/状态
    语义要按本报告逐项对齐）。

---

## 7. 对 nfs4.exe 的补丁与 hook（清单）

### 7.1 `sub_1001D960` 的显示补丁（Widescreen=1）

| 地址 | 原字节 | 补丁 | 目的 |
|---:|---|---|---|
| `0x51A4AF` | `0F 84 05 FF FF FF` (jz) | `E9 06 FF FF FF 90` (jmp) | 菜单下拉 4:3 检查改成总是跳过 |
| `0x51A677` | `0F 84 F6 FE FF FF` (jz) | `E9 F7 FE FF FF 90` (jmp) | 模式查找 4:3 检查改成总是跳过 |
| `0x51A4DA` | `0F 8F 08 FF FF FF` (jg) | `90 90 90 90 90 90` | 去掉 VRAM 分辨率上限 |

这三条是 16:9/4K/8K 进入 Screen Size 列表的必要条件；当前 Rust `patches.rs` 已移植。

### 7.2 其他显示/配置补丁

- `0x496364` / `0x49638D` / `0x4963CA` / `0x487AB2` / `0x487AD1`：
  清除 Z-buffer / Headlights 的 disabled 位（7 字节 patch，模板在
  `0x1007900C`/`0x10078FF4`/`0x10078FB4`）。当前 Rust 未移植。
- `0x4C2617` / `0x4C2BB5` / `0x5049A5`：把游戏的 `call sub_51A530` 改成 call
  驱动包装 `sub_10001510`，在解析配置分辨率时做 saved mode index tie-breaker。
  `sub_10001510` 先 call 原 `sub_51A530`，再调 `sub_10001420`。
  当前 Rust 未移植。

### 7.3 输入 hook

见 §5.2：
- `0x689528` 游戏鼠标回调 → `sub_100057C0`；
- DirectInput `GetDeviceData` vtable → `sub_10005900`；
- 游戏两个 race mouse 调用点 → `sub_10019E90`；
- nfs4 IAT `0x58F7EC` (`SetCursorPos`) → `sub_100065B0`。
当前 Rust **全部未移植**。

### 7.4 MAD 补丁

| 地址 | 内容 | 当前 Rust |
|---:|---|---|
| `0x4E8117` | CPU primary surface（`xor eax,eax; mov [0x81EB44],eax` 等 11 字节） | 已移植（`mad.rs`） |
| `0x4E8A9D` | `call 0x544FC0` → trampoline → CPU presenter | 已移植 |
| `0x4E8EDA` | MAD stream backing buffer 1 MiB → 16 MiB | 未移植 |
| `0x4E8EFA` | MAD stream refill window 1 MiB → 16 MiB | 未移植 |
| `0x52E127` | EOF transition → `sub_1001FD60` | 未移植 |
| `0x52E13B` | chunk transition → `sub_1001FDF0` | 未移植 |
| `0x52E263` | release transition → `sub_1001FF10` | 未移植 |

`sub_1001F340` 从驱动全局 `0x1008C5D4/5C8/5CC` 读取目的 surface 的
width/pitch/format，调用 `sub_10029270` 做 CPU 帧呈现；`sub_1001F3F0` 是
`0x4E8A9D` 的 CPU presenter 入口。当前 `mad.rs` 的 `present_dest` 只是按 640×480
16-bit 近似读，格式/尺寸依赖这些全局值；必须查明全局的填充逻辑，不能继续硬编码。
（注：之前把 `0x4E8A9D` 的 `a4` 误当成 MAD 表面指针；`sub_1001F340` 实际从
`0x1008C5C4/C5D0/C5D4/C5C8/C5CC` 取 surface/pitch/format，需按此重写。）

### 7.5 其他 hook（可选）

`sub_1001B4A0` 根据 `vulkan.ini [Performance]` 等安装大量可选 hook：

- 固定车/赛道 LOD（`FixedCarLOD`、`FixedTrackLOD`、`HighDetailCars` 等）；
- 解锁 Perspective 控件、镜头光晕/镜头 FOV（多个 call site）；
- 帧率：`UncappedFPS`、`FPSLimit`、`SmoothMainLoopClock`、`SmoothInputQueueAlignment`、
  `PresentWait`、`MailboxPresentation`、`CanonicalVisualTimeline` 等；
- 车辆/LOD/反射/阴影/轮胎烟的插值 hook；
- race UI viewport、HUD 4:3 reflow、race HUD stage、通用投影；
- 输入 native cursor / race mouse 坐标 hook（见 §5.2）。
当前 Rust 一个都没有；这些主要是画质/高性能/宽屏 HUD 兼容，不是最底层加载必需，
但目标是 100% 零售时最终要按配置逐项评估。

---

## 8. 配置、日志、诊断

### 8.1 `vulkan.ini`

- `[Display]`：见 §4.1。
- `[Misc]`：
  - `FixedCarLOD`（默认 1）
  - `FixedTrackLOD`（默认 1）
  - `LogLevel`（默认 0）
  - `MovieFixes`（默认 1）
  - `UncappedFPS`（默认 1）
  - `FPSLimit`（默认 0）
- `thrash.ini`（驱动目录）由游戏用来找 `File=vulkana.dll` / `Type=d3d`；不是本驱动主配置。
- 隐藏/可选性能键（来自 `sub_1001B4A0`）：
  `PresentWait`、`MailboxPresentation`、`PhasePacedFPS`、`PhasePacedUncapped`、
  `CameraInterpolation`、`VehicleInterpolation`、`CameraTickMultiplier`、
  `PresentationCoherentCamera`、`FPSCycleHotkey` 等。

### 8.2 日志

- `THRASH_init` 先调 `sub_10021E40`，读 `Logging/LogLevel` / `Misc/LogLevel`；
  `LogLevel=1` 打开 `thrash_vulkan.log`。
- 日志有 `[INFO]`/`[VERBOSE]`/`[ERROR]`、重复合并、64 MiB 上限等机制。
- 大量子系统前缀是阅读调用链的最好入口。当前 Rust 日志的 `[timestamp]` 与 per-frame
  draws/tris 是我们自己新增的调试设施，不是零售行为；正式兼容时应可关闭或对齐级别。

---

## 9. 游戏侧光标/输入完整链路（与当前 bug 的关系）

把 §5.1 和 §5.2 合起来，菜单鼠标的完整链路是：

1. 游戏创建全屏窗口 → `ShowCursor(false)`，系统光标 count 变负；
2. 游戏消息循环处理 DirectInput/消息，`sub_55CAA0` 更新内部鼠标坐标并
   `sub_54DCE0` 把系统光标位置 `SetCursorPos` 到内部坐标，同时 `SetCursor(nullptr)`
   （保持隐藏）；
3. 游戏菜单可能通过 `sub_55AF90` 的菜单/模态标志控制是否在每帧继续
   `ShowCursor(false)`；
4. 激活窗口：
   - Alt+Tab 走 `WM_ACTIVATE(WA_ACTIVE)` → 早退，不恢复 ShowCursor；
   - 鼠标点击非活动窗口走 `WA_CLICKACTIVE` → 才 `ShowCursor(true)`；
5. 零售驱动只在这些期间做坐标映射（DirectInput/SetCursorPos），**不画任何箭头**。

因此：

- 我们的软件箭头是**完全非零售**的；它既会双光标，也会因为使用了
  `GetCursorPos`（游戏会把系统光标位置锁在旧位置/隐藏）而“鼠标不动”；
- 当前巨大箭头是软件光标的 cell 缩放 bug（16×16 图元每个像素被画成 14×14 屏幕像素）；
- 正确修复顺序是：
  1. 删除软件箭头，不要用它判断鼠标；
  2. 观察/复现游戏在菜单下 `ShowCursor` 的 count 和 `dword_9EDA8C/5C5970` 菜单标志；
  3. 先通过**点击激活**或游戏菜单状态让系统光标显示，确认系统光标能移动；
  4. 再实现 §5.2 的输入 hook，保证 16:9/4K 的坐标映射与零售一致；
  5. 如最终确认游戏菜单依赖后端绘制（目前证据相反），才考虑按游戏绘制调用实现，
     而不是驱动里画固定箭头。

---

## 10. 当前 Rust 驱动与零售的差距矩阵

| 领域 | 零售实现 | 当前 Rust | 差距/风险 |
|---|---|---|---|
| 导出 | 42 名称（含 9 个 NFS4 不用） | 33 个 NFS4 用到的 | 非阻断；全兼容需补 9 个 |
| Descriptor | 见 §3 | 基本对齐 | formats 最后 2 项、author 值不一致 |
| 模式表 | mode1=640，4K=18，8K=20，44 项 | 已恢复 | 不要再平移 |
| about | 固定 mode1=640、dword6=3、补丁 | 表/字段部分对齐 | 补丁只 3 条，DPI/可选 hook 未做 |
| Widescreen/补丁 | 3 条 4:3/VRAM + Z/Headlight + config tie | 3 条 4:3/VRAM | 其余未做 |
| WindowMode | 0..4、Monitor、Windowed* | 无 | 窗口尺寸/全屏/多显示器不兼容 |
| Alt+Tab | 清 topmost/APPWINDOW | 已做 | 已解决切窗口（实测） |
| DPI | 无窗口时才设置 | 未按条件实现 | 4K 物理分辨率/鼠标坐标基础 |
| 输入 | DirectInput/GetDeviceData/race/SetCursorPos hooks | 无 | 鼠标/比赛坐标不兼容 |
| 光标 | 不画；游戏/OS 管理 | 画了错误的软件箭头 | 大箭头/不动；应删除并按 §9 重做 |
| 渲染 | Vulkan GPU：shader/pipeline/state/纹理 | 已开始切换到 ash GPU 后端（`nfs4-gfx` Renderer，Win32 surface；`gpu.rs`），旧 CPU 代码仍在但 GPU 渲染时不再使用 | 仍需补零售状态/输入/MAD/窗口；GPU 基础已跑通菜单 |
| 状态机 | 0x400 cache + GPU pipeline | HashMap + 局部 CPU 状态 | 语义/默认值/探测返回值差异 |
| 纹理 | 格式/调色板/staging/mip | 部分转换；P8 占位 | 菜单黑/预览花 |
| Present | swapchain/独占/呈现定时/readrect | 简化 blit | 4K/全屏/帧节奏 |
| MAD | CPU surface + 16MiB + guards + presenter | 2 个 patch | 片头坏 |
| 可选 hooks | FPS/LOD/镜头/HUD 等 | 无 | 100% 兼容后期项 |

已经核对到的**具体接口行为差异**（源码级）：

- `THRASH_is()` 零售返回 **100**；当前 Rust 返回 1。
- `THRASH_clip()` 零售是 no-op（返回 1）；当前 Rust 会修改 clip 矩形。
- `THRASH_restore()` 零售会 abort 当前帧/重置 limiter；当前只记录日志。
- `THRASH_sync()` 零售等待队列/帧同步；当前只记录日志返回 1。
- `THRASH_flushwindow()` 零售走 `sub_100362A0`；当前只记录日志。
- `THRASH_treset()` 零售把纹理 handle 基数重置为 4096；当前未按此实现。
- descriptor 的 texture format flags 最后两项、author 字段未对齐（§3.1）。

---

## 11. 建议的推进顺序

1. **先冻结功能改动，做「接口/行为基线」**：
   - 用本报告 §3/§4 对齐 descriptor、mode 表、mode1/dword6、WindowMode、DPI；
   - 删除软件光标（这是错误实现，不属于兼容层）；
   - `clip`、`restore`、`sync` 等 no-op/真实行为按零售修正。
2. **输入/光标**：
   - 按 §5 实现 DirectInput 回调和 GetDeviceData hook；
   - 复现游戏 `ShowCursor` 计数/菜单标志，确认系统光标行为；
   - 实现 race mouse/SetCursorPos 映射。
3. **渲染**：
   - 停止在 CPU 光栅器上堆功能；复用/移植 Vulkan 管线：
     顶点环、shader、状态到 pipeline、纹理格式（尤其 P8）、alpha/fog/z、staging；
   - 用零售 4K 帧对比作为唯一验收。
4. **窗口/呈现**：
   - WindowMode 0..4、Monitor、无边框/独占、present 模式、present timing；
   - 物理 4K 与 200% DPI 环境的坐标闭环。
5. **MAD**：
   - 16 MiB stream/refill、三个 guard、CPU surface 全局读取、presenter；
   - `NoMovies=0` 验证片头。
6. **可选 hooks/性能/画质**：
   - 按 `vulkan.ini` 默认值逐项评估；只有影响零售 1:1 体验的才保留。
7. **最后**才做目标 2（内存回放器）。

---

## 12. 关键函数索引

| 地址 | 函数 | 作用 |
|---:|---|---|
| `0x1001DDB0` | `THRASH_about` | descriptor、mode1/dword6、补丁、透视 hook |
| `0x1001EF50` | `THRASH_init` | 日志/配置/补丁/可选 hook/MAD |
| `0x10020D20` | `THRASH_setvideomode` | 模式表、widescreen、swapchain |
| `0x10020490` | `THRASH_setstate` | 状态缓存/管线状态 |
| `0x1001EE10` | `THRASH_getstate` | 状态缓存读取 |
| `0x1001E230` | `THRASH_clearwindow` | 清屏（GPU 帧） |
| `0x1001FFB0` | `THRASH_pageflip` | 帧提交/呈现 |
| `0x100201A0` | `THRASH_restore` | abort 当前帧/重置 limiter |
| `0x10021320` | `THRASH_sync` | 队列/帧同步 |
| `0x10021B90` | `THRASH_window` | HWND 捕获/窗口重建/Alt+Tab |
| `0x10021650` | `THRASH_talloc` | 纹理分配 |
| `0x10021940` | `THRASH_tupdate` | 纹理上传 |
| `0x10021780` | `THRASH_treset` | 纹理重置（handle base 4096） |
| `0x10021CA0` | `THRASH_writerect` | 写锁定表面 |
| `0x10020170` | `THRASH_readrect` | 读回表面/截图 |
| `0x10020290` | `THRASH_selectdisplay` / `unlockwindow` | 返回 1 的兼容入口 |
| `0x1001E590` / `0x1001E5B0` | `createwindow` / `destroywindow` | 返回 1 的兼容入口 |
| `0x10025...` 等 | 见 `sub_1001D960` | 补丁 |
| `0x10005860` | 鼠标回调 hook | `0x689528` → `sub_100057C0` |
| `0x10005D30` | GetDeviceData hook | vtable +40 → `sub_10005900` |
| `0x10005E30` | native cursor 捕获 | 0x689510/514 → 11096784/770 |
| `0x10006230` | race mouse mapping | 物理→HUD→逻辑 |
| `0x1001A8C0` | race mouse call hooks | 两个游戏调用点 → `sub_10019E90` |
| `0x1001AA00` | SetCursorPos IAT hook | 0x58F7EC → `sub_100065B0` |
| `0x1001B4A0` | 可选 hook 安装 | 性能/镜头/车辆/HUD/输入 |
| `0x10022FF0` | WindowMode 读取 | 默认 3 |
| `0x10023340` | WindowMode 应用 | 窗口样式/尺寸/显示器 |
| `0x10024890` | HWND 捕获/Alt+Tab | 清 topmost、APPWINDOW、swapchain |
| `0x100249E0` | swapchain/全屏 | surface、present mode、exclusive |
| `0x1001DC20` | DPI awareness | 仅无窗口时设置 |
| `0x100042B0` | Display 配置 | Widescreen/FrontEndStretch |
| `0x1001D960` | 游戏补丁 | 4:3/VRAM/Z 位/config |
| `0x1002F820` | shader/pipeline 初始化 | 读 SPIR-V |
| `0x10031E10` | 纹理上传 | staging/copy |
| `0x10034F40` | 帧 acquire/fence/readrect |  |
| `0x1003D590` | 结束 command buffer |  |
| `0x1001F340` | MAD CPU 帧呈现 | surface 全局→sub_10029270 |
| `0x1001F3F0` | MAD presenter trampoline |  |

---

## 13. 尚未完全确认/需要运行态验证的点

1. **游戏菜单光标到底由谁显示**：源码证据显示是游戏用 Win32 `ShowCursor/SetCursor`
   控制；但测试中 Alt+Tab 激活时 `GetCursorInfo.flags=0`，而菜单仍需要光标。必须在
   真实点击激活/菜单状态下逐步记录 `ShowCursor` 计数和 `dword_9EDA8C/5C5970`，
   不能靠驱动画箭头兜底。
2. `sub_1001F340` 使用的 `0x1008C5D4/5C8/5CC` 由谁填充（MAD 解码/表面表），
   需结合 `sub_100544FC0`/`sub_100555C10`/`sub_10029270` 继续读。
3. `sub_1001D960` 的 Z/Headlights 补丁模板精确字节和适用条件。
4. `sub_1001B4A0` 可选 hook 的完整开关/地址清单（当前只读了日志分类）。
5. `sub_100249E0` 的全屏 exclusive 实际路径与默认 WindowMode=3 在不同 Windows 版本
   的行为。
6. `sub_10015...`/`sub_1001...` 中配置 resolution tie-breaker（`sub_10001420`）的
   精确算法。
7. 当前 Rust 的 CPU 光栅器、P8 调色板、mipmap、alpha/fog 与零售 GPU 管线的逐项
   像素差；需要抓帧后按 `docs/LIVE_CAPTURE.md` 对齐。

---

## 附录 A：完整导出表

| 导出 | 地址 | NFS4 解析 |
|---|---:|---:|
| `_THRASH_about@0` | `0x1001DDB0` | yes |
| `_THRASH_clearwindow@0` | `0x1001E230` | yes |
| `_THRASH_clip@16` | `0x1001E540` | yes |
| `_THRASH_createwindow@16` | `0x1001E590` |  |
| `_THRASH_destroywindow@4` | `0x1001E5B0` |  |
| `_THRASH_drawline@8` | `0x1001E5D0` | yes |
| `_THRASH_drawlinemesh@12` | `0x1001E600` | yes |
| `_THRASH_drawlinestrip@12` | `0x1001EDC0` |  |
| `_THRASH_drawlinestrip@8` | `0x1001E620` | yes |
| `_THRASH_drawpoint@4` | `0x1001E640` | yes |
| `_THRASH_drawpointmesh@12` | `0x1001E660` | yes |
| `_THRASH_drawpointstrip@8` | `0x1001E680` | yes |
| `_THRASH_drawquad@16` | `0x1001E6A0` | yes |
| `_THRASH_drawquadmesh@12` | `0x1001E6F0` | yes |
| `_THRASH_drawsprite@8` | `0x1001E8E0` |  |
| `_THRASH_drawspritemesh@12` | `0x1001EA30` |  |
| `_THRASH_drawtri@12` | `0x1001EC10` | yes |
| `_THRASH_drawtrifan@12` | `0x1001EDE0` |  |
| `_THRASH_drawtrifan@8` | `0x1001EC30` | yes |
| `_THRASH_drawtrimesh@12` | `0x1001EC50` | yes |
| `_THRASH_drawtristrip@12` | `0x1001EDE0` |  |
| `_THRASH_drawtristrip@8` | `0x1001ED00` | yes |
| `_THRASH_flushwindow@0` | `0x1001EE00` | yes |
| `_THRASH_getstate@4` | `0x1001EE10` |  |
| `_THRASH_getwindowtexture@4` | `0x1001EE30` |  |
| `_THRASH_idle@0` | `0x1001EE50` |  |
| `_THRASH_init@0` | `0x1001EF50` | yes |
| `_THRASH_is@0` | `0x1001F330` | yes |
| `_THRASH_lockwindow@0` | `0x1001FFA0` | yes |
| `_THRASH_pageflip@0` | `0x1001FFB0` | yes |
| `_THRASH_readrect@20` | `0x10020170` | yes |
| `_THRASH_readrect@24` | `0x1001EDF0` |  |
| `_THRASH_restore@0` | `0x100201A0` | yes |
| `_THRASH_selectdisplay@4` | `0x10020290` | yes |
| `_THRASH_setstate@8` | `0x10020490` | yes |
| `_THRASH_settexture@4` | `0x10020CA0` | yes |
| `_THRASH_setvideomode@12` | `0x10020D20` | yes |
| `_THRASH_sync@4` | `0x10021320` | yes |
| `_THRASH_talloc@20` | `0x10021650` | yes |
| `_THRASH_tfree@4` | `0x10021720` |  |
| `_THRASH_treset@0` | `0x10021780` | yes |
| `_THRASH_tupdate@12` | `0x10021940` | yes |
| `_THRASH_tupdaterect@36` | `0x10021B80` |  |
| `_THRASH_unlockwindow@4` | `0x10020290` | yes |
| `_THRASH_window@4` | `0x10021B90` | yes |
| `_THRASH_writerect@20` | `0x10021C10` | yes |
| `_THRASH_writerect@24` | `0x1001EDF0` |  |

---

## 附录 B：关键源文件

- `re/decompiled/vulkana/all/1001DDB0__THRASH_about_0.c`
- `re/decompiled/vulkana/all/1001EF50__THRASH_init_0.c`
- `re/decompiled/vulkana/all/10020D20__THRASH_setvideomode_12.c`
- `re/decompiled/vulkana/all/1001D960_sub_1001D960.c`
- `re/decompiled/vulkana/all/100042B0_sub_100042B0.c`
- `re/decompiled/vulkana/all/1001DC20_sub_1001DC20.c`
- `re/decompiled/vulkana/all/1001B4A0_sub_1001B4A0.c`
- `re/decompiled/vulkana/all/10023340_sub_10023340.c`
- `re/decompiled/vulkana/all/10024890_sub_10024890.c`
- `re/decompiled/vulkana/all/100249E0_sub_100249E0.c`
- `re/decompiled/vulkana/all/10005860_sub_10005860.c`
- `re/decompiled/vulkana/all/10005D30_sub_10005D30.c`
- `re/decompiled/vulkana/all/10005900_sub_10005900.c`
- `re/decompiled/vulkana/all/10005E30_sub_10005E30.c`
- `re/decompiled/vulkana/all/10006230_sub_10006230.c`
- `re/decompiled/vulkana/all/100065B0_sub_100065B0.c`
- `re/decompiled/vulkana/all/1001A8C0_sub_1001A8C0.c`
- `re/decompiled/vulkana/all/1001AA00_sub_1001AA00.c`
- `re/decompiled/vulkana/all/1002F820_sub_1002F820.c`
- `re/decompiled/vulkana/all/10031E10_sub_10031E10.c`
- `re/decompiled/vulkana/all/1003B640_sub_1003B640.c`
- `re/decompiled/vulkana/all/10034F40_sub_10034F40.c`
- `re/decompiled/vulkana/all/1003D590_sub_1003D590.c`
- 游戏侧：
  `re/decompiled/all/0054E920_sub_54E920.c`、
  `0054E220_sub_54E220.c`、`0054EAD0_sub_54EAD0.c`、
  `0054DCE0_sub_54DCE0.c`、`0055CAA0_sub_55CAA0.c`、
  `0055C9B0_sub_55C9B0.c`、`0055AF90_sub_55AF90.c`、
  `0055B040_sub_55B040.c`。
