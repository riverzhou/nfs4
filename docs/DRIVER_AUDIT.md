# THRASH 驱动审计：零售 `vulkana.dll` ↔ `crates/nfs4-thrash-driver`

状态：**进行中**（目标 `goal-d72edff2-26ce-45d4-9638-960a703b2125`）

## 0. 审计纪律（硬约束）

本审计按用户要求执行，任何后续修复或运行验证都必须遵守：

1. **先读源码、后动手**：逐函数阅读 `re/decompiled/vulkana/all/`，与
   `crates/nfs4-thrash-driver/src/` 及 `crates/nfs4-gfx/` 对应实现核对，再参考日志。
2. **禁止试错**：没有把原理、调用链、输入前提和预期结果写清楚之前，不运行游戏/驱动、
   不改参数、不打补丁。不得用“试试看/屏蔽掉看现象”的方式定位问题。
3. **证据优先**：每个结论必须落到具体反编译文件/地址、DLL 原始字节、日志行或我方
   源码行号。推断必须标 `INFERRED`，未确认必须标 `UNVERIFIED`。
4. **日志有出处**：引用日志前先确认它由哪一版二进制、哪个配置、哪次运行产生；
   过期或被改动过的日志只能作为线索，不能当作当前代码的实测结论。

证据来源：

- 零售反编译：`re/decompiled/vulkana/all/*.c`（含 `.asm` 兜底）、`functions.json`、
  `callgraph.json`、`strings.json`、`exports.md`、`imports.md`。
- 零售原始镜像（只读）：`re/ida/bin/drivers/vulkan/vulkana.dll`
  （SHA-256 `9c5afe…be9f`，与 `E:\NFS4\drivers\vulkan\vulkana.dll` 一致）。
- IDA 数据库（可按需查询）：`re/ida/bin/drivers/vulkan/vulkana.dll.i64`。
- 我方实现：`crates/nfs4-thrash-driver/src/*.rs`、`crates/nfs4-gfx/src/*.rs`。
- 日志：`build/game_test/thrash_vulkan.log`（零售）、`build/thrash_driver.log`（我方）。

可复现索引脚本：`tools/research/vulkana_audit_index.py`。它生成
`tools/research/out/vulkana_audit_index.json` 与
`tools/research/out/vulkana_function_index.tsv`（均在 gitignore 的 `out/` 下），
记录每个函数的 EA、大小、分类、直接调用者/被调用者、可达的导出入口、字符串、
外部 API 和全局变量。

## 1. 范围与计数

`re/decompiled/vulkana` 共 **1525** 个函数（`functions.json`）。按地址与内容分为：

| 类别 | 数量 | 说明 |
|---|---:|---|
| `driver`（0x10001220..0x10044E52 内的自研逻辑） | 待精确剔除库代码后统计 | 导出层、Vulkan 渲染器、窗口/输入、补丁/hook、MAD、诊断 |
| `driver_cleanup`（≥0x10068500） | 21 | 静态全局析构（std::string/vector 等） |
| `crt`（其余地址） | 863 | MSVC CRT 初始化 thunk、CRT 库函数；被驱动调用但不含驱动业务逻辑 |

注意：0x10001220..0x10044E52 区间**混有 C++ 标准库/iostream/locale 代码**
（例如 0x10026850..0x10027320、0x100285D0/0x100287C0、0x1003E0D0、
0x100408E0..0x10044E52 等）。这些函数会在函数台账中逐条标为 `cxx_runtime`，
不把它们当作驱动业务逻辑，但必须保留在清单里，不能静默漏掉。

已确认的原始数据事实（由 `vulkana.dll` 原始字节核对）：

- 描述符 `ModeCount=44`，但模式表 `0x1008F120` 实际有 **45 条**
  （index 0 为全零 dummy，1..44 有效；mode44 = 5120×1440 16-bit fmt 4）。
  `THRASH_about` 的循环 `for (i=10;i<=440;i+=10) dword_1008F138[i]=3`
  正好把 mode1..mode44 的 dword6 从静态初值 2 改为 3，dword5 静态初值为 3。
- `TextureFormatStates`（0x10090180，34 项）= 32 个 1 + 2 个 0；
  `UnknownValues`（0x1008F888，10 项）= 全 1。
- 描述符 `+0x08` 是 Version=115、`+0x0C` 是 Caps=0x121，`+0x78` 是
  Author=0x40000000。`docs/VULKANA_SOURCE_REPORT.md` 原先把
  +0x08..+0x44 一段整体写错 4 字节，已在该文档修正并标注。
- `THRASH_talloc` 的句柄计数器初值 `dword_1008F87C=4096`，函数**先自增再返回**，
  因此零售第一次 `talloc` 返回 **4097**（零售日志也印证：
  `[LOAD_SLIDE][E2][TALLOC 1/24] handle=4097`）。

## 2. 导出层审计（Batch 1）

零售 48 个导出（含别名）+ `DllEntryPoint`（0x100457A5，→ 0x1004566C 的 CRT
入口 → 0x10021C80 驱动 DllMain）。我方当前只导出 NFS4 实际解析的 33 个
`_THRASH_*@N`，没有为其余 15 个兼容导出提供符号。

### 2.1 逐导出结论

图例：`MATCH`=行为一致（已核对源码）；`PARTIAL`=有对应实现但缺关键副作用/路径；
`DIFF`=两边都有但行为不同；`MISSING`=零售有、我方无。

| 导出 | 零售入口与行为（证据） | 我方实现 | 结论 |
|---|---|---|---|
| `about@0` | 0x1001DDB0：DPI（0x1001DC20）、读 Widescreen/FrontEndStretch（0x100042B0）、强制 mode1=640×480、显示补丁（0x1001D960）、视角/镜头光晕 hook（0x1001B430/0x1001B3C0）、写 mode1..44 dword6=3、建描述符、日志 | `lib.rs::about`（692）：Once 内做 DPI、读若干 ini 键、应用部分补丁、建描述符 | **DIFF**：详见 F1–F6 |
| `clearwindow@0` | 0x1001E230：返回地址/栈扫描判定 load-slide（0x1001DFF0/0x1001E110）；维护多个全局状态；调用 0x10017980/0x10005E30/0x10007A00/0x1002C830/0x10034F40；返回 1 | `lib.rs::clearwindow_impl`（1142）→ `gpu::clearwindow`（616） | **PARTIAL/DIFF**：F7 |
| `clip@16` | 0x1001E540：`return 1`，纯粹 no-op | `lib.rs::clip`（985）：GPU active 返回 1，否则写 CPU clip | **DIFF**（GPU 未激活时改变状态）：F8 |
| `createwindow@16` | 0x1001E590：仅日志 `Called createwindow`，返回 1 | 无导出、无实现 | **MISSING** |
| `destroywindow@4` | 0x1001E5B0：仅日志，返回 1 | 无 | **MISSING** |
| `drawline@8` | 0x1001E5D0 → 0x100381E0(retaddr)，返回 1 | `gpu::draw_line`（1097）/CPU fallback | **PARTIAL**：批次/状态路径不同，见渲染批次 |
| `drawlinemesh@12` | 0x1001E600 → 0x10039100(indices,retaddr) | `gpu::draw_linemesh`（1153） | **PARTIAL** |
| `drawlinestrip@8` | 0x1001E620 → 0x10039060(retaddr) | `gpu::draw_linestrip`（1125） | **PARTIAL** |
| `drawlinestrip@12` | 0x1001EDC0 → 0x10039060(retaddr) | 无导出 | **MISSING**（NFS4 不解析） |
| `drawpoint@4` | 0x1001E640：日志（level≥2），返回 1 | `log_draw`，返回 1 | **MATCH**（仅日志差异） |
| `drawpointmesh@12` | 0x1001E660：日志，返回 1 | `log_draw`，返回 1 | **MATCH** |
| `drawpointstrip@8` | 0x1001E680：日志，返回 1 | `log_draw`，返回 1 | **MATCH** |
| `drawquad@16` | 0x1001E6A0 → 0x1003B640(a3,a4,0,retaddr,savedregs+8)，返回 1 | `gpu::draw_quad`（967） | **PARTIAL** |
| `drawquadmesh@12` | 0x1001E6F0：大量返回地址判定；小批量逐 quad 走 0x1003B640，大批量走 0x1003E250；栈检测 load-slide | `gpu::draw_quadmesh`（1034） | **PARTIAL/DIFF** |
| `drawsprite@8` | 0x1001E8E0：展开两角成 quad（含日志） | 无导出/实现 | **MISSING** |
| `drawspritemesh@12` | 0x1001EA30：sprite 索引展开 | 无 | **MISSING** |
| `drawtri@12` | 0x1001EC10 → 0x1003CAE0 | `gpu::draw_tri`（999） | **PARTIAL** |
| `drawtrifan@8` | 0x1001EC30 → 0x1003D310(retaddr) | `gpu::draw_trifan`（1059） | **PARTIAL** |
| `drawtrifan@12` | 0x1001EDE0：stub `return 1` | 无导出 | **MISSING**（兼容 stub） |
| `drawtrimesh@12` | 0x1001EC50：count≥16 走 0x1003E910；否则逐三角 0x1003CAE0 | `gpu::draw_trimesh`（1019） | **PARTIAL/DIFF** |
| `drawtristrip@8` | 0x1001ED00：count<2 逐段 0x1003CAE0；否则 0x1003FC00 | `gpu::draw_tristrip`（1076） | **PARTIAL/DIFF** |
| `drawtristrip@12` | 0x1001EDE0：stub `return 1` | 无导出 | **MISSING** |
| `flushwindow@0` | 0x1001EE00 → `sub_100362A0()`，返回 1 | `lib.rs::flushwindow`（1201）：只写日志，返回 1 | **DIFF**：F9 |
| `getstate@4` | 0x1001EE10：`a1>=0x400 ? 1 : dword_11097278[a1]`；读状态缓存 | 无导出；`gpu::getstate` 未导出 | **MISSING** |
| `getwindowtexture@4` | 0x1001EE30：日志（level≥2），返回 1 | 无 | **MISSING** |
| `idle@0` | 0x1001EE50：返回 1 | 无 | **MISSING** |
| `init@0` | 0x1001EF50：日志初始化 0x10021E40、DPI 错误检查、0x100042B0、`MEMORY[0x8287D4]=1`、0x1001D960、0x1001B4A0、MAD 补丁组、0x100238B0 渲染器初始化 | `lib.rs::init`（821）：日志、`mad::install`（可选 env 关闭）、可选 autorace、`gpu::window(0)`、置 initialized | **DIFF**：F3/F6/F10 |
| `is@0` | 0x1001F330：返回 100 | `lib.rs::is`（839）：返回 100 | **MATCH** |
| `lockwindow@0` | 0x1001FFA0：返回静态 `&off_1008F0F0`（20 字节：Data/Stride/Format/Width/Height；Data=&unk_10095A50；经 setvideomode 更新） | `lib.rs::lockwindow`（917）：每次从 State 构造/复用 Box，Data=CPU shadow，返回动态指针 | **DIFF**：F11 |
| `pageflip@0` | 0x1001FFB0：load-slide 计数与日志、0x10004190/0x10003960、0x10017980/0x100179D0/0x10017B90/0x10007D00、0x1003D590（提交/呈现）、清标志、0x10008D30、返回 1 | `lib.rs::pageflip`（1231）→ `gpu::pageflip`（685）：ensure、可选统计、load 阶段启发式、present | **PARTIAL/DIFF**：F12 |
| `readrect@20` | 0x10020170 → 0x10037AB0(a4,a5,this,a6)：GPU/swapchain 回读（含 transfer 支持检查） | `lib.rs::readrect`（943）：从 CPU shadow 拷贝；GPU 路径不更新 shadow | **DIFF**：F13 |
| `readrect@24` | 0x1001EDF0：stub 返回 1 | 无导出 | **MISSING**（兼容 stub） |
| `restore@0` | 0x100201A0：重置 limiter、0x100370C0 abort、恢复追踪计数、日志 | `lib.rs::restore`（1252）：只写日志，返回 1 | **DIFF**：F14 |
| `selectdisplay@4` | 0x10020290（与 unlockwindow 同址）：返回 1，无副作用 | `lib.rs::selectdisplay`（910）：保存 display 并返回 1 | **DIFF（低影响）** |
| `setstate@8` | 0x10020490：0x400 缓存 + 逐 state 分支（1/2/3/4/6/13/14/15/18/21/22/23/24/36/40/56/57/64/66/96/104/106/706 等）、范围钳制/倒数编码、状态变化触发 0x100362A0/0x100337D0/0x100346D0 等 | `lib.rs::setstate`（843）→ `gpu::setstate`（879）：日志、key3 设清屏色、key1 绑纹理、其余透传 `set_state` | **DIFF**：F15 |
| `settexture@4` | 0x10020CA0：变化时写 0x1008BD0C、调用 0x100362A0、0x100337D0 | `gpu::settexture`（905）：设置当前 handle/纹理 | **PARTIAL/DIFF**：F16 |
| `setvideomode@12` | 0x10020D20：表查/回退、宽屏标志、写 0x9ED664/668、更新锁描述符、0x100370C0、等待 idle、按物理尺寸复用或重建 swapchain | `lib.rs::setvideomode`（873）→ `gpu::set_videomode`（860）：只更新逻辑 mode（w/h）与 layout；非法 index 返回 0 | **DIFF**：F17 |
| `sync@4` | 0x10021320：a1==0 走 load 计数/返回地址处理并返回 0；非 0 等待队列 `vkQueueWaitIdle` 并统计，返回 0 | `lib.rs::sync`（1265）：只日志，返回 0 | **DIFF**：F18 |
| `talloc@20` | 0x10021650：`v5=++dword_1008F87C`，以 handle,width,height,format 调 0x100316D0 创建 image/view/双 descriptor set；日志；返回句柄 | `lib.rs::talloc`（996）/`gpu::talloc`（917）：next_handle 初值 4097（Fix-007），立即创建 GPU 纹理 | **PARTIAL**：句柄/创建时机已对齐，缺缓存复用/双 descriptor set |
| `tfree@4` | 0x10021720：从 movie 列表移除并 0x100338D0(handle)，返回 1 | 无导出（`gpu::tfree` 内部存在但未导出） | **MISSING** |
| `treset@0` | 0x10021780：清同步统计/日志计数、调用 0x10033AC0、句柄计数器重置 4096 | `lib.rs::treset`（1256）/`gpu::treset`（938）：清 HashMap/GPU 纹理并把 next_handle=4096 | **PARTIAL**（下一次返回 4096 vs 零售 4097） |
| `tupdate@12` | 0x10021940：日志统计、movie 调色板统计、`sub_10031E10(palette)` 转换上传，返回 1 | `lib.rs::tupdate`（1017）/`gpu::tupdate`（924）：解码后上传 GPU | **PARTIAL**（格式转换需与 0x10031E10 逐格式核对） |
| `tupdaterect@36` | 0x10021B80：stub 返回 1 | 无导出 | **MISSING**（兼容 stub） |
| `unlockwindow@4` | 0x10020290：返回 1，无副作用 | `lib.rs::unlockwindow`（928）：若 shadow 非零会调用 `present_current()` | **DIFF**：F20（有额外呈现副作用） |
| `window@4` | 0x10021B90：记录 ID；`hwnd>0x1000 && IsWindow` 时调用 0x10024890（捕获 HWND/重建 surface/swapchain/Alt+Tab 修复） | `lib.rs::window`（896）→ `gpu::window`（460）：无条件 `ensure()`；只保存 index | **DIFF**：F21 |
| `writerect@20` | 0x10021C10：仅日志，返回 1（不写像素） | `lib.rs::writerect`（964）：写 CPU shadow | **DIFF（副作用）** |
| `writerect@24` | 0x1001EDF0：stub 返回 1 | 无导出 | **MISSING** |
| `NFS4_GetFrameProbeStats` | 0x10012280 cdecl(out,size==80)：写 80 字节诊断结构，返回 1/0 | 无 | **MISSING**（诊断扩展） |
| `DllEntryPoint` / DllMain | 0x100457A5/0x1004566C/0x10021C80：CRT 入口，驱动 DllMain 在 reason==1 时 `DisableThreadLibraryCalls`、初始化日志、写 `[INFO] THRASH DLL Attached natively.` | Rust cdylib 默认 DllMain，无日志初始化/无 thrash_vulkan.log | **DIFF**（日志/生命周期） |

### 2.2 本轮确认的差异（按影响排序）

#### F1 模式表少一条且 mode0 被污染（高）

零售 `0x1008F120` 有 45 条：index 0 全零；index 1..44 有效，其中
index 44 = 5120×1440 16-bit fmt 4。`THRASH_about` 写 mode1..44 的
`dword6=3`。我方 `lib.rs::descriptor`（229..305）：
- `modes = vec![Mode::zero(); 44]`，只有 index 0..43；
- `SPECS` 最后一项是 mode43，**没有 mode44**；
- 循环对包括 mode0 在内的 44 条全部写 `is_active=1, unk=[3,3,0,0,0]`，
  而零售 mode0 全零。
如果游戏按零售语义遍历 index 1..44（descriptor 的 `mode_count=44`），
我方 index 44 已越界读取 44 条 Vec 之后的内存，属于潜在崩溃/脏数据风险。

#### F2 描述符/模式表细节差异（中）

- `TextureFormatStates`：我方 `vec![1u32; 34]`；零售 32 个 1 + 2 个 0。
- `Author`：我方 0；零售 0x40000000。
- `MemorySize`/`MemoryType`/`Dxv` 等其余字段已核对一致；
  descriptor 结构布局本身与零售字节偏移一致（+0x08=version 等）。

#### F3 about/init 配置与初始化时序差异（高）

- 零售配置读取集中在 `sub_100042B0`（约在 about/init 调用）和
  `sub_1001B4A0`（init 内）；我方在 `about` 的 `Once` 中读了一批键，且
  **init 不再读配置**。两边的调用时机、默认值、section 回退顺序不同。
- 我方 `about` 把 `MailboxPresentation`/`UncappedFPS` 等多个跨 section 的键
  合并为“是否用 mailbox”，并把 `FPSLimit` 与 `PhasePacedFPS` 合并；零售在这些
  键上有明确分支（`sub_1001B4A0` 内），需要逐项对照（配置/hook 批次）。
- 零售 `about` 固定 mode1=640×480 并调用 `sub_1001D960`、`sub_1001B430`、
  `sub_1001B3C0`；我方未移植 perspective/lens-flare 可用性 hook（0x487645/
  0x487665/0x4962E1），也未安装 Z/Headlights 禁用位和三条 config resolution
  lookup 补丁；我方 `apply_widescreen` 无条件打三条补丁，而零售受
  `Widescreen` 开关控制（Widescreen=0 时不打）。
- 零售 `init` 写 `MEMORY[0x8287D4]=1`（FogSupport 等游戏标志）、调用
  `sub_1001D960`、`sub_1001B4A0`、`sub_100238B0`；我方当前源码没有
  `FogSupport` 写入，也没有对应 `sub_100238B0` 的显式初始化。
- 零售 `sub_1001DC20` 只在进程名为 nfs4.exe/nfshsgame.exe/nfshs.exe 且当前进程
  还没有顶层窗口时设置 DPI；失败按 error 87 再试 -3；我方
  `win32::ensure_dpi_aware` 无条件尝试 -4 再回退 `SetProcessDPIAware`，
  不检查进程名/已有窗口，也不试 -3。

#### F4 日志系统差异（中）

零售日志由 `sub_10021E40` 初始化到 `thrash_vulkan.log`，带
`[INFO]/[VERBOSE]/[ERROR]` 等级前缀、每类 diag 计数上限和速率限制；
我方用 `D:/GitHub/nfs4/build/thrash_driver.log`（可 `NFS4_THRASH_LOG` 覆盖），
没有等级过滤，`setstate` 每次调用都写，日志量与零售完全不同。
另外：`build/game_test/thrash_vulkan.log` 头部写 `LogLevel: 2` 且包含
level≥2 日志，但当前 `vulkana.dll` 的 `sub_10021E40` 反汇编在
`cmp esi,1` 处只有 `LogLevel==1` 才打开日志，否则把等级清零。这说明该日志
**不是当前未改动二进制在 `LogLevel=2` 下产生的**（可能是调试版/改过判断的
副本，或配置当时不同）。它的消息文本和流程仍可作线索，但引用时必须注明
该出处问题，不能把它当“零售当前二进制的可选 LogLevel=2 行为”证据。

#### F5 我方日志是过期构建产物（必须标注）

`build/thrash_driver.log` 实测时间 06:10:50，而当前源码 mtime 06:10:32 且
`git log` 最新 commit（06:11:03）是回滚到 `3edd41c`。日志里有
`display: HudFit(reflow)=false`、`retail-patch: stage marker` 等当前源码已不存在的
输出。因此本文件**不能**用来证明当前代码行为；后续需在审计出明确原理后，
按固定配置重新采集。

#### F6 导出符号覆盖不完整（中）

我方只导出 33 个 NFS4 使用的符号；零售的其余兼容导出（含 alias/stub）未导出：
`createwindow@16`、`destroywindow@4`、`drawsprite@8`、`drawspritemesh@12`、
`drawlinestrip@12`、`drawtrifan@12`、`drawtristrip@12`、`getstate@4`、
`getwindowtexture@4`、`idle@0`、`readrect@24`、`writerect@24`、`tfree@4`、
`tupdaterect@36`、`NFS4_GetFrameProbeStats`。NFS4 当前只解析 33 个，所以
不是最紧急，但要“完整替代 vulkana.dll”必须补齐。

#### F7 clearwindow 语义（高）

零售不是“清屏”而是帧/加载过渡状态机的一部分：用返回地址识别 load-slide
（`0x1001E110` 精确地址；`0x1001DFF0` 栈扫描），维护 `byte_11098286`、
`dword_110CF2F0`、`byte_110D7DDD/DDE` 等状态，并调用输入采样、窗口/呈现相关
子函数和 `sub_10034F40`。我方 `clearwindow_impl` 额外接受了 0x40 偏移的地址
（0x4E7A53/6F/8B 与栈上的 0x4E7A4D/69/85），还叠加了一个
“load phase 持续到 scene 出现”的启发式状态机（`gpu::LOAD_PHASE`），并把
`install_input_hooks/sample_native_cursor` 直接放在 clearwindow 每个非 load 帧。
这些都必须对照游戏侧实际调用地址和零售状态机逐条核实；不能保留“多接受几个
地址”而不证明该游戏构建对应地址。

#### F8 clip（低）

零售 0x1001E540 完全 no-op；我方仅在 GPU 已激活时短路返回 1，否则写 CPU
`State.clip`。GPU 未初始化阶段调用会改变状态，与零售不一致。

#### F9 flushwindow（高）

零售 `flushwindow` 直接调用 `sub_100362A0()`。该函数（0x100362A0，643 行）
不是日志函数：它根据帧内顶点缓冲、纹理句柄、宽屏/HUD 状态设置深度 bias、
push constants、绑定 descriptor set 并 `vkCmdDraw`，是批次/诊断绘制或状态提交
的一部分。我方 `flushwindow` 只写日志并返回 1，没有等价动作。需在渲染批次
中确定它到底提交哪类几何（避免误归类为 HUD）并核对 `nfs4-gfx` 的对应行为。

#### F10 init/渲染器创建时序（高）

零售 `init` 末尾显式调用 `sub_100238B0` 初始化 Vulkan 渲染器（日志中
`Vulkan API ...`/`Vulkan device ready`/`Static pipelines created...` 出现在 init
补丁日志之后）。我方 `gpu::ensure()` 会在第一个 `setstate`/`window` 等调用时
惰性创建 `ThrashDriver`（当前过期日志显示 `gpu: Vulkan renderer ready` 早于
`init`，但那是旧构建；源码确实允许 setstate 触发）。需要核对游戏实际调用
顺序和零售在 renderer 未就绪时各 API 的处理。

#### F11 lockwindow（中）

零售返回固定静态 20 字节描述符，`Data=&unk_10095A50`，由
`setvideomode` 更新 Stride/Format/Width/Height（32bpp 时 Format=6，
16bpp 时 Format=4，15bpp 时 Format=3），`unlockwindow` 不做事。
我方返回每帧可变的 Box 描述符，Data 指 CPU shadow，Format 取我方 state，
Stride 恒 width*4，且 `unlockwindow` 会额外 present。需要确认游戏是否通过
`Data`/Stride 直接读写像素（若是，则 CPU shadow 与 GPU 呈现不一致会造成问题）。

#### F12 pageflip（高）

零售依次执行 load-slide 日志、同步/QPC/呈现调度、0x10017980/0x100179D0/
0x10017B90/0x10007D00、0x1003D590 的提交呈现、清标志、0x10008D30 等。
我方 `gpu::pageflip` 只有 `ensure`、统计开关、基于 `draws>120` 持续 8 帧退出
LOAD_PHASE 的启发式、`gpu.present()`。缺少零售的帧边界处理和 `sub_1003D590`
的提交路径；`gpu: load phase end (scene)` 的判据是纯启发式，需要按零售
实际状态机替换。

#### F13 readrect（高）

零售 `readrect@20` 调 `sub_10037AB0` 做 GPU 回读，内部检查 swapchain
transfer-source 支持，日志前缀 `[READRECT]`/`[SCREENSHOT]`。我方从 CPU shadow
拷贝，而 GPU 路径下 shadow 未随绘制更新（仅 CPU fallback 才画 shadow）。
这是行为级差异，NFS4 的截图/加载抓帧可能拿到错误数据。

#### F14 restore（高）

零售 `restore` 重置 limiter、调用 `sub_100370C0`（abort 当前帧）、清
`qword_110B3878`、重设 post-restore trace 计数。我方只写日志。

#### F15 setstate（高）

零售逐 state 处理：缓存 `dword_11097278[0x400]`；state 3 写 3 个归一化浮点
颜色；state 4 调 0x100347F0；state 6 特殊；state 14 对小整数取倒数
（`1.0/value`，0 或 >0xFFFF 直接用位模式）；state 21 只接受 0/1/2/4/8；
state 24/102 值钳制到 16；state 40 钳制到 8（+1）；state 56/104 等触发
0x100362A0；1/2/13 等各有 flush/纹理绑定副作用。我方仅把 key/value 发给
`nfs4-gfx`，缺缓存、逐 state 语义、钳制和触发的批次/管线副作用。
`getstate` 也未导出。

#### F16 settexture（中）

零售：若 handle 变化，写 `dword_1008BD0C`、调 0x100362A0；然后无论是否变化都
调 0x100337D0。我方仅更新当前纹理句柄/纹理。缺少 0x100362A0 的批次处理与
状态联动。

#### F17 setvideomode（高）

零售支持表外的 `a2` fallback（bits 1..3 查 0x10078E04），写游戏全局
0x9ED664/0x9ED668、计算 race/front-end 宽屏标志（0x110CF2F4、0x11095B26 等）、
更新静态锁描述符、通过 0x100370C0 abort、按当前 surface caps 决定复用或
重建 swapchain。我方只把 mode 宽高写入 GPU layout，非法 mode 返回 0（零售对
表外/无效 index 有 fallback 路径并返回 1）；没有写游戏全局/宽屏标志/锁描述符，
也没有 swapchain 重建逻辑（依赖 nfs4-gfx 固定窗口 extent）。

#### F18 sync（中）

零售既做 load-slide 计数和返回地址处理（a1==0），也在 a1!=0 时等待
`vkQueueWaitIdle`、用 QPC 统计等待时间并处理 VK_ERROR_DEVICE_LOST。我方恒返回 0
且不做队列等待，属于同步语义缺失。

#### F19 talloc/treset 句柄与分配时机（中）

零售 talloc 先 `++dword_1008F87C`（首次 4097），并调用
0x100316D0(handle,width,height,format) 创建 texture record（image/view/双
descriptor set/mip 计算），0x10031E10 才写像素；我方 `gpu::talloc` 同样立即
创建纹理，但原先返回 4096 起（已由 Fix-007 改为 4097 起，treset 后同样 4097）。
我方仍缺 cache 复用（0x1002C360）、双 descriptor set 和 part 日志；需要确认游戏
是否依赖句柄数值/0 失败语义。

#### F20 unlockwindow（中）

零售与 selectdisplay 共址，纯 `return 1`；我方 nonzero shadow 时调用
`present_current()`，会额外触发一次呈现。即使目前 shadow 只由 CPU fallback 写入，
但仍是一处行为差异；需要移除或严格按零售语义替换。

#### F21 window（中）

零售只在 `hwnd>0x1000 && IsWindow(hwnd)` 时调 `sub_10024890`；该函数捕获传入
HWND、销毁旧 surface/swapchain、调用 0x10023340 配置窗口模式、Alt+Tab 修复并
重建窗口呈现链。我方 `window` 先无条件 `gpu::ensure()`（内部用 EnumWindows
自行寻找本进程最大可见窗口，不一定是传入 HWND），再在 >0x1000 时仅保存 index。

## 3. 日志对照（初始）

### 3.1 零售日志结构

`build/game_test/thrash_vulkan.log`（18,430 行）按标签统计：

- `[LOAD_SLIDE]` 17,605 行（含 `PAGEFLIP_BEGIN/END`、`E2/E3/E4` 计时、
  `TALLOC/TUPDATE/TEXTURE` 计数、`ABORT_*`/`RESTORE_*`、`CLEAR_*` 等）
- `[NFS4_MOVIE]` 751 行（`UPDATE_BEGIN/END`、`FRAME_FENCE`、`ACQUIRE`、
  `SUBMIT`、`PRESENT`、`CPU_*`）
- `[VULKAN]` 19 行、`[DISPLAY]` 30 行、`[WINDOW]` 5 行、`[GRAPHICS]` 4 行、
  `[MISC]` 4 行、`[LIFECYCLE]` 3 行、`[TRIPLE_BUFFER]` 2 行、`[RESOLUTION]` 1 行、
  `[QUALITY]` 1 行等。

关键顺序（可用于校验我方初始化/呈现时序）：

1. Dll 附着日志 → Widescreen/FrontEndStretch 配置日志 → 两个 graphics
   perspective/lens-flare hook 日志 → FixedCarLOD/FixedTrackLOD → MAD 补丁组
   → `Vulkan API 1.4`/`Vulkan device ready`。
2. `TRIPLE_BUFFER`/`WINDOW` 配置、Framebuffers/Shader/pipelines 创建、
   `[VULKAN] Texture upload ring ready (8 slots x 2048 KiB)`。
3. `[NFS4_MOVIE]` 初始化阶段大量 `UPDATE_END` 与 64 帧为一组的
   `FRAME_FENCE/ACQUIRE/SUBMIT/PRESENT`；期间伴随 `TALLOC/TUPDATE`。
4. 进入 race 后 `[DISPLAY][RACE_VIEWPORT] request=WORLD/HUD`、
   `[DISPLAY][COUNTDOWN_CENTER]` 等。
5. 结尾 `[NFS4_MOVIE]` 仍停止，最后是 `[LIFECYCLE] restore begin/complete`。

### 3.2 我方日志结构（过期构建，仅供参照）

`build/thrash_driver.log` 共 1,206,682 行，其中 `setstate` 1,090,175 行、
`settexture` 72,397 行、`clip` 19,757 行等；绝大多数为逐调用明文日志，
没有零售的等级/限速。由于 F5 已确认该日志来自回滚前构建，且与当前源码差异
很大（HudFit/stage markers 等已不存在），本审计只把它当历史线索，不作为当前
实现的行为证据。后续若需新日志，必须先写明实验原理/配置/判据。

## 4. 后续批次（待执行）

- [x] Batch 2：`setstate` 全状态表、`getstate`、状态→pipeline/sampler 映射、
      0x100362A0/0x100337D0/0x100346D0/0x100347F0/0x10034BC0 等辅助函数。
      详见 §2.3。
- [x] Batch 3：绘制入口 → 0x1003xxx 批处理/顶点路径/着色器契约/深度/混合/
      剔除/α测试/雾/宽屏 viewport；对照 `nfs4-gfx` 渲染器（详见 §2.4）。
- [x] Batch 4：纹理子系统 0x100316D0/0x10031E10/0x10033AC0/0x100338D0、
      格式解码、MIP/采样器/上传环/延迟创建/句柄生命周期（详见 §2.5）。
- [x] Batch 5：设备/实例/swapchain/present/pacing/readrect/window/
      setvideomode 的 0x100238B0 起整条初始化与呈现链（详见 §2.6）。
- [x] Batch 6：补丁与 hook（0x1001D960、0x1001B4A0 全量、0x1001A... 系列、
      输入 0x100057C0..、DPI/窗口 sub_10024890/0x100225C0/0x10023340；详见 §2.7）。
- [x] Batch 7：MAD（0x1001F340..、0x10029270、0x1001F3F0 等）与
      `mad.rs` 逐函数对照（详见 §2.8）。
- [x] Batch 8：日志/配置/INI 解析（0x10001650/0x10001730/0x10021E40/
      0x10021D00..）逐项配置键与默认值（详见 §2.9）。
- [x] Batch 9：CRT/C++ runtime 清单与剩余函数逐条归档，生成完整
      `docs/DRIVER_FUNCTION_APPENDIX.md`（1525 函数；Batch25 后 202 个 core_driver 待深入，详见 §2.10）。

## 5. 已登记问题（待修复，按优先级）

| ID | 领域 | 问题 | 证据 | 优先级 |
|---|---|---|---|---|
| A-001 | 描述符/模式表 | 缺 mode44、mode0 被写成 active=1/unk 3 | 0x1001DDB0:25-26；DLL 0x1008F120+44*40；`lib.rs:228-290` | P0 |
| A-002 | 描述符 | formats 全 1（应 32×1+2×0）、author=0（应 0x40000000） | DLL 0x10090180；`lib.rs:291,319` | P1 |
| A-003 | clearwindow | 额外地址/启发式 load 状态机，未复刻零售状态机 | 0x1001E230；`lib.rs:1142-1200`；`gpu.rs:491-635` | P0 |
| A-004 | 呈现/生命周期 | flushwindow/restore/pageflip/sync/readrect 与零售差异 | 见上表 F9/F12/F13/F14/F18 | P0 |
| A-005 | 状态机 | setstate 缺逐 state 语义/缓存/触发副作用 | 0x10020490；`lib.rs:843`；`gpu.rs:879` | P0 |
| A-006 | 视频模式/窗口 | setvideomode/window/lockwindow/描述符更新缺失 | 0x10020D20/0x10021B90/0x10024890 | P0 |
| A-007 | 补丁/初始化 | about/init 配置键、hook、补丁、DPI 差异 | 0x1001DDB0/0x1001EF50/0x1001D960/0x1001DC20 | P0 |
| A-008 | 导出兼容 | 15 个兼容导出缺失 | `exports.md`；`lib.rs:1429-1519` | P1 |
| A-009 | 纹理 | talloc 句柄 4096 vs 4097、tfree 未导出、treset/转换细节 | 0x10021650/0x10021780；DLL 0x1008F87C=4096 | P1 |
| A-010 | 日志/配置 | 无零售日志系统、无 thrash_vulkan.log、配置解析差异 | 0x10021E40/0x10001730；`lib.rs:608` | P2 |

## 5.1 修复记录

### Fix-001：描述符模式表/格式位改正（A-001、A-002）

- 原理/证据：零售 DLL 原始字节 0x1008F120 起共 45 条记录；mode0 全零，
  mode1..44 有效（mode44=5120×1440 16-bit fmt4），static dword5=3/dword6=2，
  about 把 dword6 改 3；`0x10090180` 为 32×1 + 2×0；author=0x40000000。
- 修改：`crates/nfs4-thrash-driver/src/lib.rs::descriptor`：模式数组改为 45 条，
  跳过 mode0 赋值，补 mode44；formats 改为 32 个 1 + 2 个 0；author=0x40000000。
- 预期结果：游戏按 index 1..44 读模式表不再越界；descriptor 与零售 about 结果一致。
- 判据/验证：新增单测 `descriptor_matches_retail_about_state`
  （`cargo test -p nfs4-thrash-driver descriptor_matches_retail_about_state`，1 passed）。
  未运行游戏。

### Fix-002：状态语义修正（A-004 的状态部分）

- 状态 0x15（`state::FOG`）按 `10020490:215-261` 拆分 enable 与 type：
  0 关、1 开（保留类型）、2/4/8 改类型（保留开关）；内部映射到渲染器的
  1=linear/2=exp/3=exp2，类型 2/4/8 直接对应。
- 状态 0x18/0x66（`DEPTH_BIAS`）：u32 路径按 `min(raw,16)/32768` 转成深度偏置；
  旧 f32 路径仅保留给 64 位 host（状态值类型可由 `StateValue` 区分）。
- 状态 2（`CULL_MODE`）：值 >2 按 0（不剔除）处理，符合 `100346D0:21-24`。
- 状态 0x24（`ALPHA_TEST_ENABLE`）：alpha reference 使用 value 低 8 位/255，
  符合 `10034C30:40`。
- 状态 0x2E（`GAMMA`）：u32 路径不再直接设置 renderer gamma（零售从游戏
  全局 0x7C3D60 取值）；f32 路径保留给 64 位 host。
- 预期结果：批处理 2 中 F22/F24/F31/F33 对应的状态编码与零售一致；不改变
  64 位 host 主动使用 `set_fog/set_alpha_test/set_gamma` 的路径。
- 判据/验证：`cargo test -p nfs4-gfx --lib`（6 passed，含新增
  `retail_state_encodings_match_vulkana`）；未运行游戏。

## 2.3 Batch 2：状态机/`setstate`（已审，2026-12-17）

零售状态名来自 `sub_100202A0`；逐 case 行为来自
`re/decompiled/vulkana/all/10020490__THRASH_setstate_8.c`。我方状态机在
`crates/nfs4-thrash-driver/src/lib.rs::setstate`（843）→
`gpu.rs::setstate`（879）→ `crates/nfs4-gfx/src/thrash.rs::set_state`（467）。

### 2.3.1 逐状态对照表

| 状态 | 零售名称（0x100202A0） | 零售 `setstate` 行为 | 我方行为 | 结论 |
|---:|---|---|---|---|
| 1 | TEXTURE_HANDLE | 值变化：`0x100362A0()`、写 `dword_1008BD0C`；无论变化都 `sub_100337D0(!changed)` 更新纹理 descriptor set | `gpu::set_texture_handle` 设当前纹理；无 descriptor set 切换/预 flush | PARTIAL |
| 2 | CULL_MODE | 值变化才 flush、写 `dword_110967A4`、`sub_100346D0()` 选管线；`sub_100346D0` 仅在 `value<=2` 时使用值，否则按 0（不剔除） | `value.min(2)`，>2 被当成 2（CW 剔除） | DIFF（F31） |
| 3 | MATERIAL_COLOR | 把 ARGB 的 R/G/B 字节各除 255 存到 3 个 float（`11097184/88/8C`），不直接设置交换链清屏色；至少 `1109718C` 在 0x10034F40 中参与清屏/覆盖色 | `gpu.material=value; driver.set_clear_color(value)`，渲染器 never 读取三 float 材质色 | DIFF（F29） |
| 4 | Z_ENABLE | `sub_100347F0(value!=0)`：切换 Z 开关、必要时结束/重开 render pass、改深度 bias/push constants；值变化前 flush | `depth_test = value != 0`，改 view key 选管线 | PARTIAL |
| 5 | DITHER_ENABLE | 只写 0x400 缓存，无渲染动作 | 缓存到 HashMap，无渲染动作 | MATCH（缓存差异见 F30） |
| 6 | LIGHTING_SHADING | `value==2` 才置 `byte_11095B25=1`，变化时 flush；该位进 push constants flags bit3（加 specular） | 无任何处理，flags 恒为默认 2 | DIFF（F26/F27） |
| 7 | FILTER_MODE | **只写缓存**：零售代码中没有任何读取者；只有 repeat/clamp 两种 sampler | 映射为 `point/linear`，切换 `set_point_filter` | DIFF/额外行为（F17 相关） |
| 8 | ANISOTROPY | 只写缓存，无渲染动作 | 只存 HashMap | MATCH |
| 0x0A(10) | ALPHABLEND_ENABLE | `sub_10034BC0(value!=0)`：变化时 flush、写 `byte_11095B16`、重选管线 | `alpha_blend = value != 0`，进入 view key | MATCH（语义近似） |
| 0x0C(12) | CHROMA_COLOR | 只写缓存 | 只存 HashMap | MATCH |
| 0x0D(13) | TEXTURE_ADDRESS_WRAP | 值变化写 `dword_1008BD04` 并 `sub_100337D0(1)`。`sub_100337D0` 在 `value==1` 时选纹理记录 +40 的 descriptor set，否则选 +48；`sub_100316D0` 创建的 +40 绑定 repeat sampler，+48 绑定 clamp sampler（`0x1002F820:456/476` 分别日志 repeat/clamp）。即 **13==1 → REPEAT，其它 → CLAMP** | `thrash.rs` 定义了 `TEXTURE_ADDRESS=13` 但 `set_state` 无 13 分支；`renderer.rs:673-681` 的默认/point sampler 都固定 CLAMP_TO_EDGE；state 13 值只存 HashMap | DIFF（F23） |
| 0x0E(14) | FOG_DENSITY | `1..0xFFFF` 存 `1.0/value`，否则按 float 位模式；变化且雾启用时 flush | 同样在 `1..=0xFFFF` 取倒数，否则 `f32::from_bits`；立即 apply | MATCH（无 flush 对应，见 F32） |
| 0x0F(15) | FOG_COLOR | 值变化且雾启用时 flush；`dword_11095AE0 = value & 0xFFFFFF`；push constants 按 R=bits16..23/G=bits8..15/B=0..7 归一化 | `[r,g,b]` 从同样字节序取，立即 apply | MATCH |
| 0x12(18) | TEXTURE_PERSPECTIVE | 只写缓存（透视/仿射由游戏全局 `0x7C3D58` + `0x100179D0` 驱动，不读该 state） | 只存 HashMap | MATCH |
| 0x13(19) | FOG_CONFIG | 只写缓存；但 `LABEL_144` 对 state 19/25 的 value 做 `>0x1000 && IsWindow(value)` 并调用 `sub_10024890` 捕获 HWND | 只存 HashMap；窗口靠 `gpu::window`/EnumWindows | DIFF（F30c） |
| 0x14(20)/0x69(105) | FOG_LUT | 只写缓存 | 只存 HashMap | MATCH |
| 0x15(21) | FOG_MODE | 见 F22：0.0 关雾；1 开雾（保留原类型）；2/4/8 改类型（保留原开关）；其它忽略。类型值直接进入 push constant `fogMode`；片元 shader 按 2=linear、4=exp、8=exp2，其他不雾化 | `match value {2=>linear,4=>exp,8=>exp2,1=>linear,_=>0}`：把 1 当 linear 且把 4/8 直接当开启 | DIFF（F22） |
| 0x16(22) | FOG_NEAR | 存 `f32::from_bits` 到 `1109712C`，变化且雾启用时 flush | `fog_near=from_bits`，立即 apply | PARTIAL（F32） |
| 0x17(23) | FOG_FAR | 存 `f32::from_bits` 到 `1008C118`，变化且雾启用时 flush | `fog_far=from_bits`，立即 apply | PARTIAL（F32） |
| 0x18(24)/0x66(102) | DEPTH_BIAS | 值钳制为 `min(value,16)` 存 `dword_1109715C`，变化且 Z 启用时 flush；push constant `depthBiasRaw`；顶点 shader `f32(min(raw,16))/32768` 加到 z | 状态 24 被当作 `f32::from_bits(value)` 经 `set_depth_bias` 直接作为 NDC 偏置；状态 0x66 未处理 | DIFF（F24） |
| 0x19(25) | HWND | 只缓存；`LABEL_144` 对 >0x1000 且 IsWindow 调 `sub_10024890` | 未在 setstate 中处理；`window` 导出另走 ensure | DIFF（F30c） |
| 0x24(36) | ALPHA_TEST_ENABLE | `sub_10034BF0(value)`：`byte_11095ACC = (value!=0)`、`dword_110971B8=value`；push constant flags bit1=enable、alphaRef=低 8 位/255；变化时 flush | `alpha_test = value!=0; alpha_ref = value as f32/255`；不使用低 8 位 | PARTIAL/DIFF（F33） |
| 0x28(40) | Z_FUNC | 钳制 `value<=7 ? value : 3` 写 `dword_1008BB4C`，变化且 Z 启用时 flush、`sub_100346D0`；8 种管线表 | 无处理；渲染器固定深度比较 `LESS_OR_EQUAL`（深度关则 ALWAYS） | DIFF（F25） |
| 0x29(41) | TEXTURE_OPERATION | 只写缓存 | 只存 HashMap | MATCH |
| 0x2A(42) | VERTEX_FORMAT | 只写缓存 | 只存 HashMap | MATCH |
| 0x2E(46) | GAMMA_CORRECTION | 只写缓存；零售 shader 的 gamma 来自游戏全局 `MEMORY[0x7C3D60]`（[0.25,4.0] 否则 1.0），由 0x10034C30/0x10034F40 填入 | `value` 作为 f32 位模式写入 renderer gamma 并 clamp 到 [0.1,4.0] | DIFF（F28） |
| 0x38(56)/0x68(104) | ALPHA_BLEND_PRESET | 值变化时：若 ALPHABLEND_ENABLE 开着则 flush；写 `dword_110967A0`，开着时 `sub_100346D0` 选管线 | 映射成 4 种 blend_mode（1 additive/2 modulate/3 darken/默认 alpha），进入 view key | UNVERIFIED（F34：需对照 0x1002F820 管线表） |
| 0x39(57)/0x6A(106) | Z_WRITE_ENABLE | `sub_10034B50(value!=0)`：变化且 Z 启用时 flush、写 `byte_1008BB58`、选管线 | `depth_write = value != 0`，进入 view key | MATCH（语义近似） |
| 0x40(64) | ALPHA_FUNC | `value<=7 ? value+1 : 8`，变化且 alpha test 开着时 flush | `alpha_func=(value.min(7)+1).max(1)`，立即 apply | MATCH |
| 0x43(67) | ALPHA_REF | **只写缓存**；没有读取该 state 的渲染代码（alpha ref 来自 0x24 的值低 8 位） | 无 0x43 分支；用 state 0x24 值作 ref | PARTIAL（与 F33 一起核对） |
| 0x4B(75) | FOG_DEPTH_NEAR | 存 float 到 `11095B68`，变化且雾启用时 flush；push constant offset 48 | `fog_depth_near=from_bits`，立即 apply | MATCH（无 flush） |
| 0x4C(76) | FOG_DEPTH_FAR | 存 float 到 `1008BD08`，变化且雾启用时 flush；push constant offset 52 | `fog_depth_far=from_bits`，立即 apply | MATCH（无 flush） |
| 0x2C2(706) | PRIVATE_STATE_706 | 不进 0x400 缓存；置 `byte_11095B27=value!=0`，变化 flush；push constants flags bit0（color-key 黑/透明丢弃） | HashMap 存 706；渲染器完全不读 | DIFF（F26/F27） |
| 其它 | UNKNOWN_STATE | 只写 0x400 缓存（`a1<0x400`）；不触碰渲染状态 | `thrash.rs` 用 `state & 0xFFFF` 为 key 存入 HashMap；不触碰渲染 | PARTIAL（F30） |

### 2.3.2 批次 2 确认的问题

#### F22 FOG_MODE 把“开关”和“雾类型”混成一个值（高）

证据：`10020490:215-261` 中 state 0x15 分两条：
`value==0` 只关 `byte_11095ACE`，`value==1` 只开 `byte_11095ACE`，
`value==2/4/8` 写 `dword_1008BB50` 并保留原开关；`10034C30:49`
把 `dword_1008BB50` 直接放进 push constant `fogMode`（offset 28），
`shader.frag.spvasm` 中 FogVisibility 对 `fogMode==2` 走线性、
`==4` 走 exp、`==8` 走 exp2，其余直接返回无雾。我方
`thrash.rs:489-500` 把 1 映射成 linear，且在 0 时把类型也清掉。
过期日志里游戏先发 `setstate 21 4`（设 exp），随后反复发
`setstate 21 1/0` 开关雾；按我方当前映射，开雾时会变成 linear，
与零售 exp 雾不一致。**结论：零售语义的两个独立量必须分开实现。**

#### F23 TEXTURE_ADDRESS_WRAP（state 13）被完全忽略（高）

证据链：
- `10020490:293-300`：state 13 变化写 `dword_1008BD04`，调用 `sub_100337D0(1)`。
- `100337D0:18`：按 `dword_1008BD04 == 1` 选纹理记录 `+40`，否则 `+48`。
- `100316D0:212-243`：创建两个 descriptor set；`+40` 绑定
  `dword_110971C0`（`1002F820:456` 日志 "repeat sampler created"），
  `+48` 绑定 `qword_11095B18`（`1002F820:476` 日志 "clamp sampler created"）。
- 因此 **state 13==1 用 REPEAT，其它值（含 0）用 CLAMP**。
我方 `renderer.rs` 只有固定 CLAMP（point sampler 也 CLAMP），state 13
根本不进入渲染；游戏在过期日志里把 state 13 在 0/1 之间切换 14 万次，
其中 1 的路径本应重复平铺。**修复方向已明确（不是试参数）：为每种纹理
保存两套 descriptor set 或两套 sampler，按 state 13 选择。**

#### F24 DEPTH_BIAS（state 0x18/0x66）单位/别名错误（高）

零售 `sub_10020490:183-194` 把值 `min(value,16)` 存入 `dword_1109715C`；
`sub_10034C30:45` 将其写入 push constant offset 20（`depthBiasRaw`）；
顶点 shader `shader.vert.wgsl:47-55` 计算
`depthBias = f32(min(raw,16)) / 32768.0` 后加到 z。我方
`thrash.rs:525` 把 state 24 的 value 当作 f32 位模式直接传给
`renderer.set_depth_bias`，`renderer.rs:1731`/`thrash.wgsl:62` 直接加到
NDC z，量级完全不同；且 0x66 别名未处理。**结论：应把 state 0x18/0x66
保存为 0..16 的整数 raw，再按 `raw/32768` 应用。**

#### F25 Z_FUNC（state 0x28）未实现（中）

零售支持 8 种深度比较模式（value>7 取默认 3），通过
`dword_1008BB4C` 进入管线表与 `sub_100346D0`；我方固定
`LESS_OR_EQUAL`/`ALWAYS`。需要从 `0x1002F820` 的管线创建循环
（及 `0x10095C30` 表）核对 0..7 对应的 `VkCompareOp` 后再实现。

#### F26/F27 flags push constant 缺位（高）

零售 `sub_10034C30` 构造的 fragment flags：

- bit0 = `byte_11095B27`（state 706；shader 做黑/透明 color-key discard）
- bit1 = `byte_11095ACC`（state 0x24；alpha test）
- bit2 = `byte_1008BB59`（`sub_100179D0` 从游戏全局 `MEMORY[0x7C3D58]`
  设的 perspective/texture-correction；shader 选择透视除法 UV 或仿射 UV）
- bit3 = `byte_11095B25`（state 6==2；shader 加 specular）
- bit4 = `byte_110CF76E && !byte_11095B16`（race overlay/强制不透明）
- bit5 = Z 开启 && `byte_1008BB58`(Z write) && alpha blend 开 &&
  `dword_110967A0 != 3`（shader 丢弃 alpha==0 片段）

我方 `thrash.rs::set_state` 没有调用 `set_flags`，`renderer.rs:725` 的
`flags` 恒为初始值 2（bit1）。因此 state 706、state 6、perspective
correction、Z/alpha 相关 discard、overlay opaque 全部未进入 shader；
我方 shader 中还有零售 shader 没有的额外 discard 规则
（`a<0.005 && rgb sum<0.005`）。这是状态层和 shader 层的双重差异。

#### F28 gamma 来源错误（中）

零售 shader 的 gamma 不是来自 THRASH state 46：`10034C30:71-74` 与
`10034F40:472-474` 从游戏全局 `MEMORY[0x7C3D60]` 取值，不在
[0.25,4.0] 则用 1.0，再写入 push constant offset 56。state 46 在
setstate 中只有缓存（没有任何特殊分支）。我方却由 state 46 的 f32
位模式设置 renderer gamma（`thrash.rs:526`），并 clamp 到 [0.1,4.0]；
同时不会读取游戏全局 0x7C3D60。**结论：需确认我方 GPU 路径如何获得
游戏 Graphics gamma 选项（应读 0x7C3D60 并按零售钳制），而不是依赖 state 46。**

#### F29 MATERIAL_COLOR（state 3）语义未证实（中）

零售把 R/G/B 归一化为三个 float（`11097184/88/8C`），不直接修改
swapchain clear color；我方把整个 ARGB 写入 `gpu.material` 并作为
clear color 使用。需要继续在 0x10034F40 / 0x100362A0 / 清屏路径中
核对这三个 float 的实际用途和是否参与清屏，再决定映射。

#### F30 状态缓存/HWND 特殊路径差异（中）

- 零售只在 `a1 < 0x400` 时写 `dword_11097278[a1]`，并按**原始 a1**
  索引；`getstate` 对 `a1>=0x400` 返回 1。我方 `thrash.rs` 用
  `state & 0xFFFF` 存 HashMap，706 也会被存入；`getstate` 导出缺失。
- 零售 `setstate` 尾部对所有非 return 分支检查：`a1 == 19 || a1 == 25`
  且 value 是窗口（`>0x1000 && IsWindow`）时调用 `sub_10024890`
  捕获 HWND；我方完全没有此路径。过期日志里 state 25 的值
  `0x1860AB8` 正好是我方窗口句柄，说明游戏确实用 state 25 传 HWND。
- 零售 state 2 的管线选择对 >2 按 0 处理（`100346D0:21-24`）；我方
  `.min(2)` 会错误地变成 CW cull。
- state 0x15/0x16/0x17/0x4B/0x4C/14/15 的数值语义基本一致，但零售
  在雾未启用时不一定 flush，我方是立即写 uniform；需要在渲染批次确认
  GPU 状态应用时机。

### 2.3.3 Batch 2 新增台账条目（摘要）

本轮已逐条阅读并登记：`0x100202A0`（state 名表）、`0x10020490`
（全部 case）、`0x100337D0`（纹理 descriptor set 切换）、
`0x100346D0`（管线选择）、`0x100347F0`（Z/render pass 切换）、
`0x10034B50/BC0/BF0/B90`（Z write/blend/alpha/pipeline 状态设置）、
`0x10034C30`（push constant 构造）、`0x100179D0`
（perspective/texture correction 标志）、`0x1002F820` 的 sampler 创建段、
`0x100316D0` 的 descriptor set 创建段、`shader.vert.wgsl` 与
`shader.frag.spvasm` 的 push constant/flags/fog/gamma 实际读取逻辑。
详细条目见 `docs/DRIVER_AUDIT_LEDGER.md` 的 Batch 2 段。

## 2.4 Batch 3：绘制入口、顶点管线与 shader 契约（已审，2026-12-17）

本批阅读了导出包装（0x1001E5D0..0x1001EDC0）、线/三角/四边形/索引网格核心
（0x10037FD0、0x100381E0、0x10039060、0x10039100、0x1003B640、0x1003CAE0、
0x1003D310、0x1003E250、0x1003E910、0x1003EF40、0x1003FC00）、宽屏/HUD 顶点
变换（0x10028D50、0x10028B40、0x1003A500、0x1003ABD0、0x1003A560、
0x10039380、0x10039D20、0x1003B160）、overlay/render pass 切换
（0x10029E80、0x1002A130、0x1002A3A0、0x10029BB0）、顶点存储
（0x1002CD50）以及零售顶点/片元 shader。

### 2.4.1 零售绘制架构（证据链）

1. 每个绘制导出通过寄存器传前两个参数，并把**自身返回地址**压栈传给核心：
   `0x1001E620`（drawlinestrip）、`0x1001ED00`（drawtristrip）、
   `0x1001E6A0`（drawquad，额外读 `[savedregs+8]`）、`0x1001E5D0`
   （drawline）等都读取 `[esp]` 返回地址并压栈。许多核心函数按返回地址
   分支到 race HUD、宽屏、overlay 或普通路径（例如 0x1003B640 的
   `a6==5051743`、`a6==5617681 && a7==5103476` 分支；0x100381E0 的
   `retaddr==4539864/4540843`；0x1003D310 的 `retaddr==4554455`）。
   我方 Rust 导出没有返回地址参数，因此这些分支全部缺失（F39）。
2. 32 字节输入顶点（RVX）在提交前被展开成 **40 字节 GPU 顶点**（10 个 float）：
   `0x10028D50` 输出 NDC x/y、z、rhw、color、specular、u*rhw、v*rhw、u、v；
   `0x1003CAE0`/`0x1003B640` 把三个/四个这样的顶点写入
   `dword_11095AF8` 与 `dword_110D8004` 两份批处理缓冲，并递增
   `dword_11095A98`（顶点数）。普通路径还会跳过 0x10028D50 的宽屏/窗口分支，
   直接做 `x/(logicalW)*2-1`、z 钳制 `[0,1]`、`u*rhw/v*rhw`。
   **我方没有 40 字节展开顶点，也没有 CPU 端宽屏/HUD 顶点变换**（F35）。
3. 批处理在 `0x10034F40`（race flush）与 `0x100362A0`（状态/覆盖层 flush）
   才 `vkCmdDraw`；状态变化（setstate/settexture）会调用 0x100362A0 切分帧内
   批次。我方 `gpu.rs` 每次 draw 立即 `draw_mesh`→`push_vertices/draw_range`，
   没有对应的状态切分/覆盖层提交路径（F39）。
4. overlay/HUD 层由 `0x10029E80(1/2)`、`0x1002A130(1/2)` 切换 render pass，
   `0x10039380`/`0x10039D20`/`0x1003A560`/`0x1003ABD0`/`0x1003B160` 识别
   特定返回地址的矩形/三角形，绘制到 race overlay；这些函数涉及
   `byte_110CF76E`、`byte_110D7DAE`、`byte_110D7DDC` 等状态，我方未实现。
5. 顶点缓冲上限与批量：零售 `0x1002CD50` 在 `dword_11095A98 > 99994 - needed`
   时 flush（必要时扩展 `[VULKAN] Vertex storage expanded...`）；我方每个
   in-flight frame 固定 32 MiB 顶点缓冲，`renderer.rs:1630-1645` 空间不足时
   **直接丢弃 draw** 并告警（F40）。

### 2.4.2 顶点/坐标/shader 契约对照

| 项 | 零售（vulkana.dll / 原版 shader） | 我方（nfs4-gfx） | 结论 |
|---|---|---|---|
| 顶点输入 | 32 字节 RVX：x,y,z,rhw,color,specular,u,v | 同布局 `Rvx`（32 字节，单测已验证） | MATCH |
| GPU 顶点 | 40 字节：NDC x/y（CPU 0x10028D50 完成）、z（钳制 0..1）、rhw、color、spec、u*rhw、v*rhw、u、v | 32 字节 + 顶点 shader 做屏幕→NDC | DIFF（F35） |
| NDC/宽屏/HUD 变换 | 0x10028D50 按 `0x10028B40` 的 widescreen 结构处理 race HUD、窗口 client rect、legacy 4:3/Hor+，并在特定返回地址做缩放 | `gpu.rs::scaled` 只对 x/y 乘视口等比 `sx/sy`；shader 用 `viewport` 做 `x/viewport*2-1`；无 HUD/宽屏分支 | DIFF（F35） |
| z | 展开时 `fmax(0,z)` 后 `fmin(1,z)` | shader 直接使用 `in.pos.z`，未钳制 | DIFF（F36） |
| rhw | `0x10028D50`：无效或 `<=0.000001` 时按 `1.0` 处理；正常 rhw 用于展开 u*rhw/v*rhw | shader：`abs(rhw)>1e-9` 时 `w=1/rhw`，否则 `w=1`；负 rhw 与极小正 rhw 处理不同 | DIFF（F36）；我方工程文档把负 rhw 用于近平面裁剪，共享 core 需明确分流 |
| 透视/仿射 UV | CPU 提供两套 UV；`flags bit2`（来自游戏全局 0x7C3D58，经 0x100179D0）为 1 时 fragment 做 `fragUvRhw.xy / interpolatedRhw`，否则用 `fragUvAffine` | 始终用 GPU 硬件透视插值 `uv`；没有 affine 路径、没有 flag bit2 | DIFF（F36） |
| clip.w | 零售顶点 shader 的 `gl_Position.w=1.0`（`shader.vert.wgsl`），rhw 作为单独插值属性 | 我方 `gl_Position.w=1/rhw`，由硬件透视校正所有属性 | DIFF（F36）：UV 在透视路径数学上等价，但 color/specular/fog 等插值不同（零售线性 vs 我方透视校正） |
| flags | 由 `0x10034C30` 构造 6 bit（见 Batch 2） | renderer `flags` 恒默认 2；`set_flags` 无调用者 | DIFF（F27/F36） |
| 片元 discard | flag bit0 color-key、bit5 alpha==0；无“a<0.005 && rgb sum<0.005”规则 | 我方 shader 有额外 `a<0.005 && rgb sum<0.005` discard | DIFF（F36） |
| fog | 零售 shader 用 fogMode 2/4/8 + density/near/far/fogColor/fogDepthNear/Far；公式需以 SPIR-V 精确核对 | 我方按 mode 1/2/3 近似实现，含额外公式/钳制 | UNVERIFIED/DIFF（F36，待精确 decode） |
| gamma | 游戏全局 0x7C3D60，钳制 [0.25,4.0] | 由 state 46（u32 已改为不生效；f32 仍供 host）或 host 设置；未读游戏全局 | DIFF（F28） |
| depthBias | 顶点 shader `min(depthBiasRaw,16)/32768` | 已按 Fix-002 把状态 raw 转为同值 `params.x`，shader 直接加；数值一致 | MATCH（shader 端深度偏置公式一致） |

### 2.4.3 线绘制与图元入口对照

- **线**：零售 `drawline` 把 32 字节顶点 A/B 和默认宽度（`dword_1007D738`）
  交给 `0x100381E0`；`0x100381E0` 有返回地址特判与 widescreen 宽度放大，
  并调用 `0x10037FD0`：按线段方向计算垂直偏移，复制两端完整顶点
  （z/rhw/颜色/高光/UV 均保留），再交给 0x1003B640 生成带纹理和颜色的线宽矩形。
  我方 `gpu::draw_line` 只取两端 x/y/color，交给 `ThrashDriver::draw_line`，
  后者固定 `z=0, rhw=1, uv=0`、临时 `set_texture(None)`、宽度固定 1px，
  还忽略高光/UV/端点颜色差异（F37）。
- **线带**：零售 0x10039060(count,verts,retaddr) 明确把 `count` 当**顶点数**：
  `for (i=count-1; i!=0; --i)` 画 `count-1` 段（`v[i]` 对 `v[i-1]`）。
  我方原实现读 `count+2` 个顶点并画 `count` 段（多读 2 个顶点、多画 1 段），
  已按 Fix-003 修正为读 `count` 个顶点、画 `count-1` 段
  （`gpu.rs::draw_linestrip`）。该结论只针对零售驱动行为；`docs/THRASH_API.md`
  §8 的“count 段”写法与零售实现不一致，已在台账中标注。
- **线网格**：零售 0x10039100 每段读取 8 字节索引对，画 `(v[a],v[b])`；
  我方读取 `count*2` 个 u32 并按对画线，拓扑一致，但仍用固定宽度/无完整顶点的
  简化线路径（F37）。
- **三角/三角扇/三角带/三角网格/四边形/四边形网格**：
  - `drawtri` → 0x1003CAE0(三个完整顶点指针, retaddr)：展开 3 个 40 字节顶点，
    3 顶点/次写入批缓冲。
  - `drawtrifan` → 0x1003D310(count, verts, retaddr)：`count` 是**三角形数**，
    需要 count+2 个顶点；我方 `draw_trifan` 的 `count+2` 展开一致（拓扑）。
  - `drawtristrip` → count 是**三角形数**，需要 count+2 个顶点；
    零售 count>=2 走 0x1003FC00 快路径，count<2 走逐三角 0x1003CAE0；
    我方直接展开为 `count` 个三角形（拓扑一致，但顺序/快速路径/返回地址分支
    和宽屏逻辑未复刻，winding 需在实现 cull 前再核对）。
  - `drawtrimesh`：count>=16 走 0x1003E910(index 数组)，否则逐三角 0x1003CAE0；
    我方 `gpu::draw_trimesh` 总是读 `count*3` 索引并一次提交，拓扑一致，
    但无阈值分支/宽屏/overlay（F39）。
  - `drawquadmesh`：零售小批量逐 quad 0x1003B640，特定条件走 0x1003E250；
    我方展开 `count` 个 quad 为 2 三角形/quad，拓扑一致，缺少阈值/返回地址/
    overlay 分支（F39）。
  - `drawquad`：零售 0x1003B640 有 a6 返回地址分支、overlay/宽屏顶点变换/
    40 字节展开；我方只按 A,B,C,D 四个指针画两三角，无这些分支（F39）。
- **点**：零售 drawpoint/drawpointmesh/drawpointstrip 只做日志/返回 1；
  我方与零售行为一致（日志内容不同）。

### 2.4.4 Batch 3 新发现

#### F35 顶点展开与宽屏/HUD 变换缺失（高）

零售所有真正绘制的入口最终走 0x10028D50/0x1003CAE0/0x1003B640 的展开路径：
- 生成 40 字节 GPU 顶点（NDC x/y、clamp z、rhw、color、spec、u*rhw、v*rhw、u、v）；
- 按 `0x10028B40` 的 widescreen 结构（逻辑宽高、窗口 client、legacy/原生/HUD 标志、
  4/3 中心偏移、宽高比缩放）调整 NDC 位置；
- 满足条件时输出 6 个/3 个顶点到批处理数组，等 0x10034F40/0x100362A0 提交。
我方只做 32 字节顶点上传和统一 `sx/sy` 缩放，既没有 CPU NDC 变换，也没有
HUD/widescreen 分支，且 z/rhw 的特殊值处理不同。**这会影响所有 3D/菜单/比赛
画面的顶点位置、UV、深度与 HUD 对齐。**

#### F36 shader 契约差异（高）

1. 零售顶点 shader `gl_Position.w=1.0`，把 rhw 作为插值数据；
   我方 `gl_Position.w=1/rhw`，用硬件透视插值所有属性。UV 透视路径数学上
   可等价，但 color/specular（以及 fog 的插值链）插值方式不同。
2. 零售 fragment 通过 flags bit2 在“透视 UV（fragUvRhw.xy/fragUvRhw.z）”
   与“仿射 UV（fragUvAffine）”间切换；我方永远透视 UV，且无 bit2。
3. 零售在展开时把 z 钳制到 [0,1]；我方 shader 不钳制。
4. 零售对无效/极小 rhw 回退 1.0；我方按 `abs(rhw)>1e-9` 取 `1/rhw`，
   负 rhw/极小正值分支不同（与工程文档的负 rhw 裁剪约定冲突，需设计 retail
   与 host 两套路径，不能直接全局改）。
5. 我方 shader 存在零售没有的额外 discard（a<0.005 且 rgb 和<0.005），
   且 flags 6 bit 从未被驱动写入（见 Batch 2）。

#### F37 线绘制（高）

见 §2.4.3：我方固定 z=0/rhw=1/uv=0/无纹理/单色/1px 宽度，忽略返回地址宽度
特判；零售保留完整顶点，用 0x10037FD0 生成带方向的宽度矩形并走 0x1003B640
的状态/宽屏/overlay 路径。需要先完整移植 0x10037FD0+0x1003B640 的普通路径，
再处理返回地址特判。

#### F38 drawlinestrip 计数（已修复，Fix-003）

零售 0x10039060 的 count 是顶点数，画 count-1 段；我方原来按 count+2/count 段。
已修改并按此写注释；后续若需要严格包围盒/宽屏宽度行为，仍须与 0x10037FD0
一起复刻。

#### F39 返回地址分支与 overlay/HUD/race 渲染链缺失（高）

零售驱动把游戏调用点分成普通、race HUD、race overlay、widescreen 等路径，
由返回地址常量决定（如 0x4D14DF、0x55B811、0x4D155F、0x457ED7、0x4DDF74、
0x4EC6D7 等）；这些路径会切换 render pass、在 overlay target 上合成、
使用 0x10028B40/0x10028D50 调整顶点、处理 Hud 4:3 reflow 和宽屏相机缩放。
我方没有捕获返回地址的导出包装，也没有 overlay/HUD 合成路径；`nfs4-gfx`
只有单一 swapchain render pass 的立即绘制。当前日志里能看到的 HUD/预览/赛道
差异，与这一结构性缺失有关，不能归因于单个状态参数。

#### F40 批处理容量/提交边界（中）

零售顶点计数上限（99994）触发 flush/扩展，状态与纹理变化触发 0x100362A0；
我方每帧 32 MiB 固定缓冲，超限直接丢弃 draw（`renderer.rs:1630-1645`），
且不在状态/纹理变化时切分批次。正常帧可能未触发，但满载场景行为不同。

### Fix-003：drawlinestrip 计数语义

- 证据：零售 `0x10039060` 中 `count` 是顶点数，循环 `count-1` 次画相邻段；
  `docs/THRASH_API.md` §8 的“count 段”与零售实现不一致。
- 修改：`crates/nfs4-thrash-driver/src/gpu.rs::draw_linestrip` 改为读取
  `count` 个顶点，`i=1..count-1` 画 `(v[i],v[i-1])`。
- 预期：与零售线带的顶点数和段数一致；不改变其他图元。
- 验证：代码静态核对 + `cargo check/test`（未运行游戏；线宽/返回地址特判仍待
  F37 修复）。

## 2.5 Batch 4：纹理子系统（已审，2026-12-17）

本批完整/重点阅读了 `0x100316D0`（纹理记录+image/view/descriptor set）、
`0x10031E10`（格式转换+上传+mip）、`0x1002C1C0`（mip 策略）、
`0x1002C360`（纹理缓存命中）、`0x1002C590`（上传环）、`0x1002C830`
（前端上传批提交）、`0x1002C2C0`（销毁单纹理）、`0x100338D0`
（单纹理释放）、`0x10033AC0`（treset 全量清理），以及我方
`gpu.rs::decode_texture/talloc/tupdate/treset/tfree` 与
`nfs4-gfx::renderer` 的 `create_texture/update_texture/upload_image/
record_pending_uploads/reset_textures`。

### 2.5.1 零售纹理生命周期（证据链）

1. **talloc**（0x10021650）：`v5 = ++dword_1008F87C`（初值 4096 → 首次 4097），
   然后调用 `sub_100316D0(v5, width, height, format)`（IDA 汇编确认 ecx=handle、
   edx=width、栈=height/format；先前反编译因 fastcall 丢参而误看成只记录）。
   `0x100316D0`：
   - 在纹理 map 中查 handle；未命中则建立 record（宽高至少 1）；
   - `sub_1002C1C0(width,height)` 决定 mip 层数：
     **宽或高 ≤64 → 1 层**；否则检查 R8G8B8A8_UNORM 的
     `SAMPLED_IMAGE_FILTER_LINEAR`，支持时按每维右移直到 1×1（256×256 → 9 层），
     不支持仍为 1 层；日志 `[QUALITY][MIP ...]`；
   - `sub_1002C360` 查 56 字节 cache（最多 512 项/8MB），命中可复用 image/view；
   - 创建 `VK_FORMAT_R8G8B8A8_UNORM`(37) image，usage=7
     (TRANSFER_DST|TRANSFER_SRC|SAMPLED)，tiling=OPTIMAL，mipLevels 如上；
   - 创建 view；
   - 分配 **两个** descriptor set：+40 绑 repeat sampler、+48 绑 clamp sampler
     （0x1002F820 创建两种 sampler）；
   - 记录 map、日志 `[VULKAN] Allocated texture ...`。
2. **tupdate**（0x10021940 → 0x10031E10(handle, pixels, palette)）：
   - 校验 handle 存在、设备未丢、像素非空；
   - **palette 非空时优先走索引路径**：用 pixels 的 8 位索引查 palette
     （0xAARRGGBB）并输出 RGBA；
   - palette 为空时按 format switch 转换（见 §2.5.2）；
   - 输出 4 字节/像素 RGBA 到 staging/上传环，然后
     `vkCmdCopyBufferToImage` 拷贝 level0，再对 mipLevel>1 逐层
     `vkCmdBlitImage(LINEAR)`，并做 layout barrier；
   - 上传路径分三种：
     a) 前端小纹理（`byte_110CF76D != 0 && w<=64 && h<=64 && mipLevels==1`）
        写入一个共享 command buffer，由 `sub_1002C830()` 在安全点统一提交；
     b) 普通纹理走 8 × 2MiB 上传环（`sub_1002C590`），每个 slot 有 fence，
        复用前 `vkWaitForFences`，提交后不等（fence 留给复用）；
     c) 超过 2MiB 的纹理临时分配 staging buffer，提交并等待完成；
   - 日志 `[LOAD_SLIDE][UPLOAD ...]`/`[VIDEO][TEXTURE_UPDATE ...]`/
     `[DIAG][TEX ...]` 及 movie 计时日志。
3. **tfree**（0x10021720 → 0x100338D0(handle)）：先等待引用该 handle 的上传
   slot fence；从 map 删除；如果当前纹理就是它则清当前绑定；调用
   `0x1002C2C0` 销毁 `vkDestroyImageView`/`vkDestroyImage`/`vkFreeMemory`；
   减少统计并可能释放 record。
4. **treset**（0x10021780 → 0x10033AC0）：先 flush 前端上传批
   (`sub_1002C830`)，调用 `sub_100370C0` abort 当前帧（必要时
   `vkQueueWaitIdle`），遍历全部纹理销毁（可保留少量进入 56 字节 cache），
   重置 descriptor pool，清空当前绑定/状态缓存，然后创建 handle 0 的
   1×1 format 6 默认纹理（像素 0xFFFFFFFF）并重新绑定（必要时 flush）；
   日志 `[VULKAN] Textures reset OK.` 与 `[PERF][TRESET ...]`。

### 2.5.2 格式转换逐项对照（0x10031E10）

| 格式 | 零售 0x10031E10 行为 | 我方 Fix 前 | 我方 Fix 后 |
|---:|---|---|---|
| palette != null（任意格式） | 8 位索引查 0xAARRGGBB palette → RGBA | 仅 format 2 使用 palette | 任意格式都优先 palette（Fix-004） |
| 1 / 2（无 palette） | 单字节灰度 → (v,v,v,255) | 1 落入 default 黑；2 灰度 | 1/2 均灰度不透明（Fix-004） |
| 3 / 5 | 16-bit **A1R5G5B5**，bit15=alpha，5 位左移+右移复制扩展 | 3 正确；**5 误按 24-bit BGR** | 3/5 统一 A1R5G5B5（Fix-004） |
| 4 / 11 / 未知 default | 16-bit **R5G6B5** 不透明（switch 没有 4/11 分支，全部进 default） | 4 正确；11 按 A1R5G5B5；未知黑 | 4/11/未知统一 R5G6B5（Fix-004） |
| 6 | 32-bit BGRA(0xAARRGGBB 内存 B,G,R,A) → RGBA | 正确 | 保持 |
| 7 | A4R4G4B4（nibble×17，含 alpha） | 正确 | 保持 |
| 8 | A4L4：低 nibble→RGB、高 nibble→alpha，均×17 | 正确 | 保持 |
| 9 | 单字节 → (v,v,v,v)（含 alpha 的灰度） | 落入 default 黑 | 已实现（Fix-004） |

### 2.5.3 Batch 4 新发现与修复

#### F41 格式转换与零售不一致（高，已修复 Fix-004）

见 §2.5.2。特别是 format 5 被误作 24 位、format 1/9 缺失、palette 只在
format 2 生效、format 11 与 default 分支不同。已按 retail switch 精确修改
`crates/nfs4-thrash-driver/src/gpu.rs::decode_texture`，并新增单测
`retail_texture_formats_decode_like_sub_10031e10`。
**遗留**：`lib.rs` 的 CPU fallback `tupdate` 仍使用旧的 BGRA 布局/格式表
（GPU 未激活时才会走），需在后续清理 CPU fallback 时统一。

#### F42 mip 层数策略（中，已修复 Fix-005）

零售 `sub_1002C1C0`：任一维 ≤64 时不生成 mip；否则仅当格式支持线性 blit
才生成完整链。我方 `renderer.rs` 原先对所有尺寸都用
`32 - max(w,h).leading_zeros()`（例如 32×32 也生成 6 层）。已新增
`retail_mip_levels`，在 `create_texture` 与 `record_pending_uploads` 两处统一
使用，并新增单测（128×128=8、256×256=9、64×64=1 等）。
说明：我方未查询 `VkFormatProperties` 的线性 blit 位；在所有当前目标 GPU 上
R8G8B8A8_UNORM 线性采样/blit 可用，若未来出现不支持设备需补该查询。

#### F43 纹理销毁/生命周期（高，已修复 Fix-006 基础路径）

我方原 `ThrashDriver::reset_textures` 只清空 `texture_slots`/当前纹理，
`Renderer` 的 image/view/memory/descriptor set **从不销毁**，`tfree` 也只删
HashMap。零售 treset 会 abort 帧、等待队列、销毁全部纹理、重置 descriptor
pool 并重建默认 1×1 纹理。已实现
`Renderer::reset_textures`（`device_wait_idle` → 释放 point descriptor set →
释放所有纹理 descriptor set → 销毁 image/view/memory → 过滤 pending/uploaded
→ 清空 freeze 快照），并由 `ThrashDriver::reset_textures` 调用。
遗留：未实现零售的 56 字节纹理 cache（最多 512 项/8MB）、`tfree` 尚未导出
且 `gpu::tfree` 仍未销毁单个 GPU 纹理、默认 1×1 纹理未按零售 handle 0 语义
创建（我方用渲染器 white_texture，视觉 fallback 等效但 handle/descriptor 不同）。

#### F44 句柄计数（中，已修复 Fix-007）

零售初值 4096、`++` 后返回 4097；treset 置 4096、下一次仍 4097。我方
`gpu.rs` 的 `next_handle` 已把初始值和 reset 后值都改为 4097，
`Gpu::talloc` 返回后自增，行为对齐。treset 同时清 `movie_tex/movie_size`。

#### F45 上传时点/上传环与零售差异（高，未修复）

零售：
- 普通纹理通过 8 个 2MiB ring slot：独立 CB、提交后靠 slot fence 复用；
  因此 tupdate 返回后纹理在后续同一帧绘制可见（同队列顺序）；
- 小前端纹理（≤64×64、mips1）批量写共享 CB，`sub_1002C830()` 在明确安全点
  flush；
- >2MiB 纹理走临时 staging + queue wait。
我方：
- 单个 16MiB 线性 `upload_buffer`/`upload_cursor`，无 slot 级 fence；
- `update_texture` 只把 `PendingUpload` 追加到 `pending_uploads`，真正
  `vkCmdCopyBufferToImage` 只在 `begin_frame` 的
  `record_pending_uploads` 里录制到该帧的 CB；
- 因此**帧中 tupdate 的新像素要等下一次 begin_frame 才可见**，与零售 ring
  立即提交不同；同时 `upload_buffer` 跨两个 in-flight frame 共享，回绕时缺少
  与在飞帧的同步；>16MiB 或超 ring 空间没有零售的临时 staging 回退。
这是需要在后续按原理重做的上传调度（不能继续用“试提交”方式修）。

#### F46 纹理缓存与资源复用（低）

零售 0x1002C360/0x10033AC0 维护 56 字节 texture cache（最多 512 项/8MB），
treset/tfree 时可把最近纹理放入 cache 供下次同规格复用（`[QUALITY][MIP]`
日志含 `cache=`）。我方无 texture cache，每次 talloc 都新分配 image；
只影响分配/释放性能与长时间运行的显存碎片，不影响单帧正确性。

### Batch 4 修复记录

#### Fix-004 纹理解码格式（见 F41）

- 原理/证据：0x10031E10 switch 分支（palette 优先；1/2 灰度；3/5 A1R5G5B5；
  default/4/11 R5G6B5；6 BGRA；7 A4R4G4B4；8 A4L4；9 灰度+alpha）。
- 修改：`crates/nfs4-thrash-driver/src/gpu.rs::decode_texture` 重写匹配；
  新增 `retail_texture_formats_decode_like_sub_10031e10`。
- 预期：所有 retail 支持格式输出与 0x10031E10 相同的 RGBA 字节；
  palette 路径对任意格式优先。
- 验证：`cargo test -p nfs4-thrash-driver --lib`（未运行游戏）。

#### Fix-005 mip 层数策略（见 F42）

- 修改：`crates/nfs4-gfx/src/renderer.rs` 新增 `retail_mip_levels` 并在创建与
  上传两处使用；新增 `mip_policy_matches_retail_sub_1002c1c0`。
- 验证：`cargo test -p nfs4-gfx --lib` 7 passed（含新测试）。

#### Fix-006 纹理 reset 销毁（见 F43）

- 修改：`Renderer::reset_textures` + `ThrashDriver::reset_textures` 调用链。
- 验证：编译与 `cargo test -p nfs4-gfx --lib` 通过；未做运行时显存观测。

#### Fix-007 纹理句柄 4097（见 F44）

- 修改：`gpu.rs` next_handle 初始/reset 均 4097；treset 清 movie。
- 验证：`cargo check -p nfs4-thrash-driver --lib` 通过；未运行游戏。

## 2.6 Batch 5：设备/实例/呈现/窗口链（已审，2026-12-17）

本批阅读了 `0x100238B0`（实例/物理设备/逻辑设备）、`0x100249E0`
（surface/swapchain/present mode/minImageCount/FSE）、`0x10025C10`
（exclusive fallback 重建）、`0x10025DE0`（present wait/pacing 统计）、
`0x1003D590`（帧提交/呈现）、`0x10034DF0`（呈现链重建）、`0x100370C0`
（abort）、`0x10037AB0`/`0x100373C0`（readrect/screenshot）、
`0x10022FF0`/`0x10023340`（WindowMode/Monitor 窗口布局）、
`0x10024890`（HWND 捕获/重建）以及我方 `nfs4-gfx::renderer` 的
`new_inner/create_swapchain/recreate_swapchain/begin_frame/end_frame`
和 `nfs4-thrash-driver` 的 `gpu.rs`/`win32.rs`/`lib.rs::about`。

### 2.6.1 零售初始化与呈现链（证据链）

1. **实例**（0x100238B0）：
   - `VkApplicationInfo` 名称 `"ThrashVulkan"`、引擎 `"No Engine"`；
   - 默认请求 Vulkan **1.4**（0x404000），先查 `vkEnumerateInstanceVersion`，
     再读 `[Vulkan] ApiVersion`，并按 loader/device 支持降级（1.0..1.4）；
     失败时逐级降低 API 版本重试 `vkCreateInstance`；
   - 枚举实例扩展：`VK_KHR_surface`、`VK_KHR_win32_surface`；仅当
     `WindowMode==4`（exclusive）时探测并启用
     `VK_KHR_get_surface_capabilities2`；
   - 日志 `[VULKAN] Vulkan API %u.%u; graphics device supports ...`。
2. **物理设备/逻辑设备**：
   - 取第一个物理设备；读取 features/properties；
   - `[Display] AnisotropicFiltering`：默认 4（16x），0/1/2/3 → 1x/2x/4x/8x；
     仅当设备支持 samplerAnisotropy 时启用并钳制到设备 max；写
     `[QUALITY] anisotropic filtering=...`；
   - 选择第一个有 GRAPHICS 位的 queue family；
   - 枚举设备扩展：`VK_GOOGLE_display_timing`、`VK_KHR_present_id`、
     `VK_KHR_present_wait`、`VK_EXT_full_screen_exclusive`；始终启用
     `VK_KHR_swapchain`。若 load 的 present_id/present_wait 特性可用且请求，
     用 `VkPhysicalDeviceFeatures2` 链启用；
   - 日志 `[PRESENT_TIMING] ...`、`[WINDOW] exclusive requested=...`；
   - 解析 FSE/GOOGLE/present-wait 函数指针；`vkWaitForPresentKHR` 不可用则禁用
     PresentWait；日志 `Vulkan device ready.`。
   - 注意：本构建 `0x1001B4A0` 末尾会把 `byte_110A516E=0`、
     `byte_11098455=byte_11098450`（UncappedFPS），所以零售日志出现
     `presentWaitRequested=0`、`Presentation mode: MAILBOX`（因为
     `UncappedFPS=1`）。
3. **surface/swapchain**（0x100249E0）：
   - 创建 Win32 surface，查 format/colorSpace；优先精确选择
     VkFormat 44 (B8G8R8A8_UNORM) + colorSpace 0，找不到才取第一个；
   - present mode：
     * `byte_110B3B6F(=UncappedFPS)==0` → FIFO；
     * 非 0 → 有 MAILBOX 用 MAILBOX，否则有 IMMEDIATE 用 IMMEDIATE，否则 FIFO；
   - minImageCount：基础 = (uncapped 且 present mode 为 MAILBOX/IMMEDIATE) ? 3 : 2；
     若 maxImageCount==1 则 1；不小于 surface minImageCount；若开启
     triple buffer 再 +1；最后钳制到 maxImageCount；
   - imageUsage：COLOR_ATTACHMENT + 若 surface caps 支持则加
     TRANSFER_SRC / TRANSFER_DST（日志 `[READRECT] swapchain transfer-source
     support=...; loading transfer-dest support=...`）；
   - compositeAlpha 根据 caps 支持的位选择；preTransform 取 caps；
   - 支持 `VK_EXT_full_screen_exclusive` 时尝试 acquire exclusive；
     失败按 MAILBOX/IMMEDIATE/FIFO 顺序重建 fallback；
   - 日志 `[WINDOW] Presentation mode: ...`、`[TRIPLE_BUFFER] enabled/minImages/
     requestedImages/maxImages`、`[TRIPLE_BUFFER] active/actualImages`。
4. **帧提交/呈现**（0x1003D590）：
   - 进入时检查 load slide/计时，`sub_1002C830()` flush 前端纹理批；
   - `vkEndCommandBuffer` → 取 acquired image 对应的 present semaphore →
     `vkResetFences` → `vkQueueSubmit`（可选 google display timing 结构）；
   - `vkQueuePresentKHR`（等待 present semaphore，可选 present_id /
     GOOGLE timing）；错误分派：
     * OUT_OF_DATE/SUBOPTIMAL → `sub_10034DF0("present", ...)` 重建呈现链；
     * DEVICE_LOST → `sub_10028410` + 标记 lost；
     * SURFACE_LOST → 销毁/重建 surface/swapchain；
     * exclusive lost → 重新 acquire FSE；
   - 调用 `sub_10025DE0(present_id)` 做 present-wait/GOOGLE timing 统计；
     present-id wait 后记录 pacing；清帧顶点计数。
5. **呈现链重建**（0x10034DF0）：`vkDeviceWaitIdle` →（DEVICE_LOST 则标记
   suspended）→ `sub_10031260` 清 renderer 状态/旧 swapchain → 按需销毁 surface
   → `0x100249E0` 重建；日志 `[LIFECYCLE] rebuilding presentation chain`。
6. **窗口/显示**（0x10022FF0/0x10023340/0x10024890）：
   - `WindowMode` 默认 3，钳制 0..4；0 保留游戏原窗口，1 窗口，2 无边框窗口，
     3 无边框全屏，4 exclusive；
   - `Monitor` 默认 0 自动，>0 用 EnumDisplayMonitors 匹配；
     `WindowedWidth/Height` 默认 1280×720，`WindowedX/Y` 默认 -1（居中）；
   - 设置 window style/exstyle 并 `SetWindowPos`；日志 `[WINDOW] WindowMode=...`；
   - HWND 变化/捕获（0x10024890）会销毁旧 surface/swapchain、调用
     0x10023340 应用窗口模式、清除 topmost/加 APPWINDOW、重建呈现链。
7. **readrect/screenshot**（0x10037AB0/0x100373C0）：
   - 2×2 请求走 `byte_11095ABE` 的兼容像素缓存/异步 native-pixel 采样（需要
     swapchain TRANSFER_SRC、2×2 staging buffer 与 pending/inflight 状态）；
   - 其它矩形走 0x100373C0：等待上一帧 fence、重置/begin command buffer、
     `vkCmdCopyImageToBuffer` 从 swapchain 图像拷贝到 staging、提交并
     `vkQueueWaitIdle`，然后按视频深度 32/24/16/15 转换并写入调用方缓冲区；
   - 若 WSI 不支持 TRANSFER_SRC/未启用则记录并返回失败。

### 2.6.2 我方实现对照与新发现

| 项 | 零售 | 我方（审计时） | 结论 |
|---|---|---|---|
| Vulkan API 版本 | 默认 1.4，按 loader/device/ini 降级 | 固定 1.3.0（`renderer.rs:395`） | DIFF（F47） |
| App/Engine 名 | ThrashVulkan / No Engine | NFS4 Rust / nfs4-thrash | 非行为差异（诊断） |
| 实例扩展 | surface/win32_surface；WindowMode=4 时 get_surface_capabilities2 | 仅 surface/win32_surface（macOS 额外 portability） | DIFF（F47/F51） |
| 设备扩展/特性 | 可选 GOOGLE_display_timing/present_id/present_wait/FSE；anisotropy 受 ini 控制 | 仅 swapchain（+portability）；anisotropy 无条件按设备能力启用并取最大 | DIFF（F47） |
| 物理设备选择 | 第一个设备，queue 取第一个 GRAPHICS 位 | 第一个同时 GRAPHICS+present 的设备 | 差异较小 |
| 呈现模式 | 默认 FIFO；UncappedFPS=1 时 MAILBOX→IMMEDIATE→FIFO | 原代码 `MailboxPresentation` 或 `UncappedFPS` 都能触发 MAILBOX，无 IMMEDIATE 回退 | 已修 Fix-009 |
| minImageCount | 公式含 uncapped/present mode + triple buffer + min/max 钳制 | 原代码只看 triple buffer，且未钳制 max | 已修 Fix-009 |
| swapchain imageUsage | COLOR_ATTACHMENT + 按 caps 加 TRANSFER_SRC/DST | 仅 COLOR_ATTACHMENT | 已修 Fix-008 |
| swapchain 重建 | 保留 present mode/重算 minImageCount；处理 SURFACE_LOST/DEVICE_LOST/FSE | 原文 recreate 固定 FIFO；仅 OUT_OF_DATE 重建 | 部分已修（Fix-009）；SURFACE_LOST/device lost 重建仍缺 |
| 帧同步/帧数 | 1 个 acquire semaphore、3 个 present semaphore（log `acquire=1 present=3`），acquired image 对应 present semaphore；末尾 present-wait/GOOGLE timing | 2 frames in flight；image_available[2]/render_finished[2]/in_flight[2]；无 present_id/wait/timing | DIFF（F49） |
| present 错误处理 | 分派 OUT_OF_DATE/SUBOPTIMAL/SURFACE_LOST/DEVICE_LOST/FSE lost，带重建链 | Ok(true)/OUT_OF_DATE 重建；其他直接 Err；无 device lost 恢复/FSE | DIFF（F49） |
| present pacing/FPS limit | `0x10025DE0` 统计 present wait；`0x10004190`/`0x10003960` 热键/节奏；present_wait 可用时才启用 | `end_frame` 末尾用 `std::thread::sleep` 做 FPS 限制；无 present_wait | DIFF（F49） |
| readrect | GPU swapchain→staging 回读（0x10037AB0/0x100373C0）+ 2×2 兼容采样 | 从不走 GPU，仅从 CPU shadow 拷贝 | DIFF（F50，未修） |
| WindowMode/Monitor/Windowed* | 0x10022FF0/0x10023340 完整实现 | 完全未读取这些 ini 键；只用 EnumWindows 找最大可见窗口 + enable_alt_tab | DIFF（F51，未修） |
| FSE exclusive | 探测/启用 FSE 扩展，WindowMode=4 尝试 acquire/release/重试 | 完全无 FSE | DIFF（F51，未修） |
| HWND 捕获/切换 | 0x10024890 按传入 HWND 重建 surface/swapchain + 窗口模式 + Alt+Tab | `gpu::ensure` 只首次用 EnumWindows 找窗口；后续不重建 | DIFF（F52，见 F21） |
| 呈现链重建 | 0x10034DF0 完整：wait idle、清状态、销毁/重建 surface/swapchain；DEVICE_LOST 挂起 | `recreate_swapchain` 只处理 OUT_OF_DATE/true；无 surface 销毁重建/device lost 状态 | DIFF（F52） |
| DPI/窗口日志 | 零售 0x100225C0 输出 dpi/window/client/style 日志 | 我方仅 `win32: DPI ...` 一行 | 诊断差异 |

#### F47 实例/设备配置差异（中）

零售默认请求 Vulkan 1.4（失败降级），我方固定 1.3.0；零售支持
`[Vulkan] ApiVersion`、`[Display] AnisotropicFiltering`、
present_id/present_wait/GOOGLE timing/FSE 探测与启用，我方都没有。
我方 `ANISOTROPY_ENABLED` 只要硬件支持就启用并使用设备最大各向异性；
零售默认 16x 并受 ini 值/设备上限双重限制。**注意**：在 RTX4090 上
16x 与设备最大可能同为 16x，但不同 GPU 上会超出零售配置。

#### F48 呈现模式/minImageCount/swapchain 用法（中，已修 Fix-008/Fix-009）

见表格与 §2.6.1。原实现：
- create_swapchain 只请求 COLOR_ATTACHMENT，却在 end_frame 的冻结/截图路径
  对 swapchain image 做 TRANSFER_SRC/TRANSFER_DST 转换，违反 Vulkan 用法约定，
  在严格驱动/验证层会失败；已按 caps 添加支持位。
- `MailboxPresentation` 被当成 present mode 开关，但零售最终用 UncappedFPS
  覆盖它（`byte_11098455 = byte_11098450`），且 UncappedFPS=0 时 Mailbox
  不生效；已在 `about` 改为仅用 UncappedFPS，并让 renderer 支持
  MAILBOX→IMMEDIATE→FIFO 顺序。
- minImageCount 原先 `triple ? (min+1).max(3) : min.max(2)`，既不随
  uncapped/present mode 变 3，也没钳制 maxImageCount；已按零售公式重写
  （Fix-009），并在 recreate_swapchain 中重算而不再固定 FIFO。

#### F49 帧同步/呈现语义差异（高，未修）

零售 `0x1003D590` 的完整提交/呈现/错误恢复语义和我方 `nfs4-gfx::end_frame`
不同：我方没有 present semaphore 池与 present_id/present_wait/GOOGLE timing，
没有 SURFACE_LOST/DEVICE_LOST/FSE lost 分支与 `0x10034DF0` 重建流程；
`end_frame` 用单帧 fence 等待（2s 超时）与 2 frames in flight，零售日志显示
acquire=1/present=3 semaphores。需要按 `0x1003D590` 逐函数移植，不能用试参数。

#### F50 readrect GPU 回读（高，未修）

零售 0x10037AB0/0x100373C0 的读回路径已在 §2.6.1 给出；我方
`lib.rs::readrect` 只从 CPU shadow 拷贝，GPU 模式下几乎没有内容；
另外 `writerect` 只写 CPU shadow，也与零售只日志返回1（见 F7/导出表）不同。
需实现 swapchain→staging 的同步回读/格式转换（先确认 NFS4 调用点与
2×2 兼容采样需求），这属于后续 Batch 5/渲染整体重做项。

#### F51 WindowMode/Monitor/FSE 缺失（高，未修）

零售的窗口模式和显示器选择在 `0x10022FF0`/`0x10023340` 完整实现并影响
surface/swapchain 尺寸与独占全屏；我方代码完全不读 `WindowMode`/`Monitor`/
`WindowedWidth/Height/X/Y`，也不请求 FSE 扩展。当前测试只在 3840×2160
无边框/窗口环境碰巧可行，但不同 ini/多显示器/WindowMode=1/4 会失败或行为不同。

#### F52 呈现链重建/HWND 切换（高，未修）

零售 0x10024890/0x10034DF0 支持 HWND 改变、SURFACE_LOST、DEVICE_LOST、
FSE 丢失的完整重建；我方 `gpu::ensure` 只首次捕获窗口，renderer 仅对
OUT_OF_DATE/true 做局部 recreate，且不重建 surface/device lost 状态。

### Batch 5 修复记录

#### Fix-008 swapchain usage 按 caps 添加 TRANSFER_SRC/DST

- 证据：零售 0x100249E0 设置 imageUsage=(v33?1:0)|(v32?2:0)|0x10 并日志
  `support=...`；我方原固定 COLOR_ATTACHMENT，却在 end_frame 冻结/截图路径使用
  TRANSFER_SRC/DST（`renderer.rs` 的 freeze/capture 分支）。
- 修改：`create_swapchain` 根据 `caps.supported_usage_flags` 添加
  TRANSFER_SRC/TRANSFER_DST。
- 预期：swapchain 用法符合 Vulkan 规范，冻结/截图/后续 readback 可用；
  在支持的 GPU 上与零售 usage 一致。
- 验证：编译 + 现有单测；未运行游戏。

#### Fix-009 present mode/minImageCount/recreate 保持

- 证据：§2.6.1 0x100249E0 的 present mode 与 minImageCount 公式；0x1001B4A0
  末尾 `byte_11098455 = byte_11098450` 覆盖 Mailbox 配置；我方旧
  `recreate_swapchain` 固定 FIFO。
- 修改：
  * `renderer.rs` 新增纯函数 `choose_present_mode`、
    `desired_swapchain_images` 并在初始化与 recreate 中使用；
  * Renderer 保存 `present_mode`，recreate 沿用（不再固定 FIFO）；
  * `lib.rs::about` 仅用 `Performance/Misc UncappedFPS` 设置 present 偏好。
  * 新增单测 `present_mode_and_image_count_match_retail_100249e0`。
- 验证：`cargo test -p nfs4-gfx --lib` 8 passed；`cargo check -p
  nfs4-thrash-driver --lib` 通过；未运行游戏。

## 2.7 Batch 6：配置/补丁/输入 hook（已审，2026-12-17）

本批以 `0x1001B4A0`（1412 行配置+hook 总安装器）为中心，核对
`0x10003E60`（Performance 布尔读）、`0x10003ED0`（LOD 配置读）、
`0x100042B0`（Widescreen 配置）、`0x1001D960`（exe 静态补丁）、
`0x10004010`/`0x10007A00`/`0x10007A70`（pacer）、
`0x1001B430`/`0x1001B3C0`（Perspective 解锁）、
`0x1001A740`/`0x1001A6E0`/`0x1001A150`（smooth clock），以及输入链
`0x100057C0`/`0x10005860`/`0x10005900`/`0x10005D30`/`0x10005E30`/
`0x10006230`/`0x100065B0`/`0x1001A8C0`/`0x1001AA00`；对照我方
`lib.rs::about`、`patches.rs`、`win32.rs` 输入/DPI 部分。

### 2.7.1 零售配置键的最终生效语义（重点）

`0x1001B4A0` 先把各个 `[Performance]` 键读入 `byte_110984B4` 等全局标志，
但在函数后半段（IDA 行 520–541）**无条件覆盖**了这些标志：

```
byte_110984B4 (CameraInterpolation)       = UncappedFPS
byte_110A517B (VehicleInterpolation)      = 0
byte_110B3887 (CoherentRenderInterpolation)= UncappedFPS
byte_110A5178 (CentralRenderPoseSampling) = UncappedFPS
byte_110B3B68 / byte_110B385D / byte_110A5144 = 0
byte_11098287 (CameraSource128)           = 0
byte_110A5146 / byte_110984B5 (CameraSource128Replay/CameraExtrapolation) = 0
dword_1008F884 = 1
byte_11098280 (CameraShadowWorldPose)     = 0
byte_110B385F (PresentationCoherentCamera)= UncappedFPS
byte_110A516E (PresentWait)               = 0
byte_11098455 (MailboxPresentation)       = UncappedFPS
byte_110990E6 (SimulationTiming)          = UncappedFPS
byte_110990E4 (SmoothMainLoopClock)       = UncappedFPS
byte_110B3987 (SmoothInputQueueAlignment) = 0
byte_11098285 (SmoothInputQueueGate)      = UncappedFPS
byte_11098284 (CanonicalVisualTimeline)   = UncappedFPS
byte_110A516F = 0
byte_1008C5DC (MenuFramePacing)           = 1
```

因此在本零售构建中，**UncappedFPS 是唯一的总开关**：它决定 present mode、
平滑主循环时钟、simulation timing、相机插值/中心姿态采样、coherent render、
input queue gate、canonical timeline 等 hook 是否安装；而
CameraInterpolation/VehicleInterpolation/SmoothMainLoopClock/
SmoothInputQueueAlignment/SmoothInputQueueGate/PresentWait/MailboxPresentation/
PhasePacedFPS/PhasePacedUncapped/各 telemetry 键的显式值都被覆盖（见上表）。
FPSLimit 独立读取并按 1..=10000 钳制；`MenuFramePacing` 被强制为 1。

`0x10004010`（pacer）：
- `FPSLimit==0` 且 `MenuFramePacing!=0`（本构建恒真）→ 创建 64 Hz front-end
  pacer（waitable timer/QPC），日志 `NFS4 front-end pacer: 64 FPS (...)`；
- `FPSLimit!=0` → 创建以 FPSLimit 为目标的 limiter，日志
  `NFS4 FPS limiter: %u FPS (...)`；
- `0x10007A70` 在 present 前调用；只有 `FPSLimit==0` 且
  `sub_10007A00()`（MenuFramePacing=1、`dword_1008CF64==1`、无 pending 标志）
  为真时按 64 Hz 预测等待；`0x10007D00` 处理 FPSLimit 路径。

其他配置：
- `Widescreen`（默认 1，`0x100042B0`）：决定 `byte_11098281` 及 3 个 4:3
  过滤补丁；日志 `[DISPLAY] Widescreen=0; native 4:3 resolution filters left
  unchanged.`。
- `FixedCarLOD`（`0x10003ED0`）：显示默认键 `Display/HighDetailCars`(默认1)，
  然后 `Display/FixedCarLOD`、`Misc/FixedCarLOD` 依次覆盖；值必须 ==1。
  安装两处 hook：`0x50FC97`→`sub_1001B070`（visible vehicle model detail）、
  `0x50D158`→`sub_1001B150`（auxiliary car model detail，7 字节）。
- `FixedTrackLOD`：默认来自 `FixedObjectLOD`/`HighDetailObjects`（默认1，
  再 `Display/FixedObjectLOD`、`Misc/FixedObjectLOD` 覆盖），
  再被 `Display/FixedTrackLOD`、`Misc/FixedTrackLOD` 覆盖；值==1；
  安装 `0x50F43B`→`sub_1001AF80`。
- `MovieFixes`（`Misc`，默认0）：在 `0x1001EF50` 初始化里控制
  `[NFS4_MOVIE]` stream lifecycle guards 是否安装（流缓冲扩容等补丁不受此开关）。
- `Perspective` 解锁：`0x1001B430`（0x487645/0x487665 两个 availability callback
  改成跳转）与 `0x1001B3C0`（0x4962E1 改跳转，使 Perspective 与 Lens Flare
  独立可用）在 about 阶段调用。
- 日志级别 >=2 时 `0x1001B4A0` 还安装 3 个 Lens Flare probe
  （0x4CD092/0x4E4D52/0x4E4D5C），只记录不改渲染。

### 2.7.2 静态 exe 补丁（0x1001D960）

1. **Widescreen 三补丁**（仅 `Widescreen=1`）：
   - 0x51A4AF `0F 84 F6 FE FF FF` → `E9 06 FF FF FF 90`
   - 0x51A677 `0F 84 F7 FE FF FF` → `E9 F7 FE FF FF 90`
   - 0x51A4DA `0F 8F 08 FF FF FF` → 6×`90`
2. **无条件 5 个 7 字节 graphics 补丁**（模板取自 vulkana.dll
   0x1007900C=`83 3D CC 87 82 00 00`）：
   - 0x496364、0x49638D → `EB 07 90 90 90 90 90`（模板 0x10078FF4）
   - 0x4963CA、0x487AB2、0x487AD1 → `EB 10 90 90 90 90 90`（模板 0x10078FB4）
   对应清除 Z Buffer/Headlights 的 graphics disabled bit 检查。
3. **分辨率 tie-breaker**：0x4C2617、0x4C2BB5、0x5049A5 三处 E8 重定向到
   `sub_10001510`（保存的 mode-index 查找），我方尚未移植 `sub_10001510`。

### 2.7.3 Hook 清单与我方实现状态

零售 `0x1001B4A0` 还按最终 flag 安装（全部发生在 about）：
- `0x51C7F4` → `sub_1001A740`/`sub_1001A6E0`/`sub_1001A150`：smooth main-loop
  QPC 64Hz 时钟，并写 `MEMORY[0x853B30]`/`dword_11097274`（`0x10019EE0` QPC 初始化）；
- `0x51C9B4`（8字节）→ 绕过 skip-render limiter
  (`bypass skip-render limiter`)；`0x51CB64` / `0x51C9B4` 可安装 native-gate
  telemetry probes（`0x1001A880` 等）；
- `0x51BD74` → `sub_1001A860` simulation timing hook；
- `0x51114B` → `sub_10019D60` pre-context camera interpolation，以及
  `0x51BD38`/`0x44166A`/`0x441086` 三处 camera update 记录、`0x51CB5A`→
  `sub_1000F800` pause camera sampling；
- 相机/车辆/阴影/轮胎喷雾/大灯等额外 hook（`0x100095A0`/`sub_100095B0`、
  `0x50ED00`、`0x4F0E00`、`0x50F...` 等）及 race UI viewport
  (`0x5111DE`→`sub_10019E50`)、HUD stage viewport (`0x5114DE`→`sub_10019E60`)、
  universal projection/FOV (`0x51A2EF` 等)、HUD 4:3 reflow、map-text queue
  producer、legacy race mouse coordinate/cursor warp hooks。

我方对照：
- `patches.rs` 实现：Widescreen 3 补丁（原为无条件）、graphics 5 补丁（本轮
  新增）、FixedTrackLOD(0x50F43B) 与 FixedCarLOD(0x50FC97) 两个简化 redirect
  （缺 0x50D158 auxiliary；未移植 0x1001AEC0/0x1001AC90 精确 LOD 谓词）、
  smooth clock stub、input queue gate、camera hook pass-through scaffold、
  input alignment 旧入口；
- **未实现**：0x1001B430/0x1001B3C0 Perspective 解锁、0x1001D960 的
  resolution tie-breaker（sub_10001510）、bypass skip-render limiter、simulation
  timing hook、pre-context camera interpolation 及其全部 camera/vehicle hook、
  race UI/HUD viewport/FOV/reflow/map-text/legacy mouse hooks、Lens Flare probes。

### 2.7.4 输入链对照

- 零售 `0x10005E30`（每次 clearwindow 调用）：
  - 先按 `byte_11098281(Widescreen) && byte_11098331==0 && dword_110CF2F4!=0`
    或 `sub_10004420()`（race 阶段判定）决定是否需要输入缩放；
  - 从游戏 draw-state 坐标 `0x689510/0x689514` 采样，超出
    `[-64, logical+64]` 时回退 WM 坐标 `0x9EDAD4/0x9EDAD0`，满足范围后写
    `byte_11095A9D` 并日志 `[INPUT][NATIVE_CURSOR ...]`；
  - 仅在需要时调用 `0x10005D30`（安装 GetDeviceData vtable hook，替换
    IDirectInputDevice8 vtable+40，保存原函数到 `dword_110CF300`）和
    `0x10005860`（mouse callback `0x689528` → `sub_100057C0`）；
  - 维护 `byte_11095B26` race widescreen 状态与
    `[DISPLAY] RaceWidescreen=...` / `[INPUT][DINPUT_SCALE]` /
    `[INPUT][DINPUT_MAP]` / `[INPUT][NATIVE_CURSOR]` 日志。
- `0x10005900`：只有前面 gating 为真时，才按 `sub_100055F0` 算出的物理/逻辑
  content rect 对 GetDeviceData 返回的事件 (ofs 0=x, 4=y) 做比例缩放，并用
  `qword_10095750`/`qword_10095A40` 保存小数余量；前台/非 race 返回原数据。
- `0x10006230`：legacy 模式把绝对坐标按 content rect 映射到逻辑分辨率；
  `0x100065B0`：legacy 模式把 SetCursorPos 的屏幕坐标转 client→逻辑→screen
  再调用原函数；`0x1001A8C0`/`0x1001AA00` 负责安装相应 hook。
- 我方 `win32.rs`：
  - `install_input_hooks` 在每次 clearwindow **无条件**安装 GetDeviceData、
    mouse callback hook，并额外 hook `SetCooperativeLevel`/`Acquire`/
    `Unacquire`，还会主动对每个设备调用
    `SetCooperativeLevel(hwnd, 5)` + `Acquire()`（零售没有这一步）；
  - `get_device_data_hook` 只在 `gpu::race_mouse_mapping()` 为真时缩放，
    而 `race_mouse_mapping()` 当前恒为 false，因此实际不缩放；缺少
    sub_100055F0/0x10005900 的 mode 判定和逐事件细节日志；
  - `set_cursor_pos_hook` 在 mapping 为真时也仅调用原函数（映射体未实现）；
  - `sample_native_cursor` 只复刻 0x10005E30 的采样区间与回退，未更新
    `byte_11095A9D`/race 状态，也未根据 race gating 决定是否启用。

#### F53 配置键最终覆盖语义未对齐（高，本轮修复 Fix-011）

我方 `about` 此前直接按多个键的 OR 决定行为，未实现零售后段的强制覆盖，
例如：
- SmoothMainLoopClock / SmoothInputQueueGate 不再看键值，实际由 UncappedFPS 控制；
- SmoothInputQueueAlignment 被强制关闭（我方仍可能安装）；
- FPSLimit 的读取顺序/钳制/与 UncappedFPS 关系错误，且 PhasePacedFPS 被零售
  解析后实际不生效，我方却把它当 FPSLimit 回退；
- LOD 键的 fallback（HighDetailCars/HighDetailObjects、FixedObjectLOD）与
  覆盖顺序未对齐；
- CameraInterpolation 等键本构建实际上由 UncappedFPS 覆盖，我方仍按单键判断
  （这一项因我方相机 hook 仍为 pass-through scaffold，暂不默认启用，留待
  Batch 7 完整移植相机插值后处理）。

#### F54 Widescreen/静态补丁缺失（中，本轮修复 Fix-010）

我方原 `about` 无条件执行 Widescreen 三补丁（零售 `Widescreen=0` 应跳过），
且缺少 0x1001D960 的 5 个 Z-buffer/Headlights 补丁；本轮已补。
仍缺 3 处 config resolution tie-breaker（需移植 sub_10001510）。

#### F55 Perspective 解锁 hook 缺失（中，未修）

零售 about 调用 0x1001B430/0x1001B3C0 解除 Perspective 与 Lens Flare 能力锁；
我方无对应补丁，且 Batch 1 已记录为 F3。

后续：Batch 10 已补上 `0x1001B430` 的两个 availability NOP 补丁
（Fix-016）；Batch 15 已补上 `0x1001B3C0` 的 6 字节 call 重定向
（sub_10018180 等价 stub，Fix-019）。

#### F56 大量 gameplay/camera/HUD hook 未移植（高，未修）

见 §2.7.3 清单。零售在 UncappedFPS=1 时安装 smooth clock、simulation timing、
skip-render bypass、pre-context camera interpolation、HUD/race viewport/FOV/
reflow 等大量 hook；我方仅实现了 smooth clock/简化 LOD/部分输入 hook。当前
不能把"配置键可读"当成"行为已对齐"。

#### F57 输入 hook 安装条件与额外 Acquire 干预（高，未修）

见 §2.7.4。零售只在 race/Widescreen 兼容条件满足时安装 DInput hook，并且
从不主动调用 SetCooperativeLevel/Acquire；我方无条件安装且主动 Acquire。
这属于为运行环境加的 workaround，需在按 0x10005900/0x100065B0/0x10005E30
完整移植并验证游戏自身 DInput 初始化后移除，不能继续叠加新的试错补丁。

#### F58 64 FPS front-end pacer / FPSLimit 路径（高，未修）

零售 `0x10004010`+`0x10007A70` 实现 64 Hz（或 FPSLimit）pacer，且通过
`sub_10007A00` 按 mode/pacing 标志门控；我方目前只在 renderer `end_frame`
末尾用 `sleep` 做简单的 FPSLimit，没有前段 64Hz pacer，也没有
`0x10007D00` 的 limit/phase 逻辑。本轮仅修正 FPSLimit 的读取/钳制语义
（Fix-011），pacer 本身留到 timing/pacing 专门修复。

### Batch 6 修复记录

#### Fix-010 Widescreen 开关与 graphics bits 静态补丁

- 证据：0x100042B0（Widescreen 默认1）、0x1001D960（Widescreen 三补丁 +
  5 个无条件 graphics 补丁，模板字节已从 vulkana.dll 0x1007900C/0x10078FF4/
  0x10078FB4 实读确认）。
- 修改：`lib.rs::about` 读取 `Display/Widescreen`（默认 true），为 false 时
  跳过 Widescreen 三补丁并记录日志；`patches.rs` 新增
  `apply_graphics_bits()`，在 about 中无条件调用。
- 预期：Widescreen=0 时保留游戏原生 4:3 过滤；Z/Headlights 选项检查被清除，
  与零售静态补丁一致（patch() 仍做签名校验，不匹配则不写）。
- 验证：`cargo check/test -p nfs4-thrash-driver --lib` 通过；未运行游戏。

#### Fix-011 配置读取语义（FPSLimit/LOD/Smooth 最终覆盖/Alignment）

- 证据：§2.7.1 的 0x1001B4A0 读键与末尾覆盖代码；0x10003ED0/0x10003E60
  的默认与覆盖规则。
- 修改：`lib.rs::about`
  * FPSLimit 按 Performance→Misc 覆盖读取并钳制 1..=10000；不再静默按
    uncapped 清零，不再用 Graphics 或 PhasePacedFPS 回退；
  * LOD 按 HighDetailCars/HighDetailObjects→各覆盖键→值==1 规则计算；
  * SmoothMainLoopClock/InputQueueGate 由最终覆盖的 UncappedFPS 控制，
    SmoothInputQueueAlignment 不再安装。
- 预期：与零售最终生效标志一致（相机插值 hook 因未完整移植仍保留单独
  开关，见 F53/F56）。
- 验证：`cargo test -p nfs4-thrash-driver --lib` 2 passed；
  `cargo check -p nfs4-thrash-driver --lib` 通过；未运行游戏。

## 2.8 Batch 7：MAD 影片路径（已审，2026-12-17）

本批阅读了 `0x1001EF50`（THRASH_init 中的 MAD 安装）、`0x1001F340`
（CPU 帧 begin/end 统计）、`0x1001F3F0`（CPU presenter hook 包装）、
`0x1001F400`/`0x1001F690`/`0x1001F770`/`0x1001F840`/`0x1001FE60`
（流安全/等待/释放守卫），`0x10027590`（movie candidate 性能统计）、
`0x10029270`（CPU 帧复制/上传/THRASH 呈现），以及游戏侧
`0x544FC0`/`0x4E8A30` 反编译；对照我方 `crates/nfs4-thrash-driver/src/mad.rs`
与 `gpu.rs::present_cpu_surface`。

### 2.8.1 零售 MAD 安装与运行链（证据链）

1. **`0x1001EF50`（THRASH_init）**：
   - `sub_100042B0()`（Widescreen）、`MEMORY[0x8287D4]=1`（游戏 FogSupport
     全局）、`sub_1001D960()`（静态补丁）、`sub_1001B4A0()`（配置/hook）；
   - 无条件替换 `0x4E8EDA`：
     原 `BA 00 00 10 00`（mov eax,0x100000）→ `BA 00 00 00 01`
     （mov eax,0x1000000，16MiB backing buffer）；
     替换 `0x4E8EFA`：原 `68 00 00 10 00` → `68 00 00 00 01`
     （push 0x1000000，refill window）；
   - 仅当 `[Misc] MovieFixes !=0`（`byte_11098452`）时，在
     `0x52E127`/`0x52E13B`/`0x52E263` 安装 3 个流生命周期守卫：
     `sub_1001FD60`（EOF transition）、`sub_1001FDF0`（chunk transition）、
     `sub_1001FF10`（release transition）；日志
     `[NFS4_MOVIE] stream lifecycle guards installed (get/release).`；
   - 无条件替换 `0x4E8117`（11 字节）：
     `8B 45 14 A3 44 EB 81 00 8B 45 10`（原）→
     `31 C0 A3 44 EB 81 00 8B 45 10 90`（CPU primary-surface presenter），
     日志 `tiled MAD presenter disabled; CPU primary-surface presenter selected.`；
   - 初始化渲染器（`sub_100238B0`）后，在 **call-site** `0x4E8A9D`
     把 `call 0x544FC0`（`E8 1E C5 05 00`）改为 `call sub_1001F3F0`；
     日志 `[NFS4_MOVIE] CPU MAD presenter hook installed at 0x4E8A9D.`。
2. **`0x1001F3F0`（CPU presenter wrapper）**：
   - 保存 EFLAGS，调用原游戏 `0x544FC0`（EAX 传输入，返回值保存在
     v3），再调用 `sub_1001F340()`，恢复 EFLAGS 和原返回值返回；
   - 即零售**保留原游戏 CPU presenter 的解码/表面写入**，只在其后追加
     CPU framebuffer 上传/呈现。
3. **游戏 `0x544FC0`/`0x4E8A30`**：
   - `0x4E8A30` 在 `dword_81EB44==0` 时调用 `sub_544FC0()`；
     否则走 tiled/多纹理 GPU 路径；
   - `0x544FC0` 以 EAX 接收帧数据指针：mode !=2 调 `sub_544AF0(result)`；
     mode==2 调 `sub_54CA10(v1)`、`sub_555C10(height,format)`、`sub_54CA30()`，
     将解码结果写入游戏 CPU primary surface。
4. **`0x1001F340`（CPU 帧统计/切换）**：
   - 先调用 `sub_10007A00()`（MenuFramePacing 状态）；
   - 读取驱动全局 `dword_1008C5D0`（width）、`dword_1008C5D4`（height）、
     `dword_1008C5C8`（pitch）、`dword_1008C5CC`（fmt），日志
     `[NFS4_MOVIE][CPU_FRAME_BEGIN]`，调用
     `sub_10029270(width/height/pitch/fmt)`，再日志 `CPU_FRAME_END`。
5. **`0x10029270`（CPU frame -> THRASH texture -> present）**：
   - 记录 CPU present 间隔（`[NFS4_MOVIE][CPU_PRESENT_GAP]`）；
   - 检查 `byte_11095A9E==0`、源指针/宽高非零、format ∈ {3,4,5,6}；
     每像素字节数 `2*(fmt==6)+2`（3/4/5 为 2bpp，6 为 4bpp），
     按 pitch 逐行转换/复制到 `dword_11097234` 的 CPU surface buffer
     （必要时 `sub_10042380` 扩容），再通过 `sub_10040AF0` 查找/创建
     THRASH 纹理 **handle -3840**，更新该纹理（`sub_10031E10(-3840)`）；
   - 会保存/恢复一批 THRASH/窗口状态并调用 `sub_100370C0` abort 当前帧、
     `sub_10034F40` 重置/设置状态，然后在 `byte_11095A9C` 有效时以
     `sub_1003B640` + `sub_1003D590` 走正常 THRASH 呈现；
   - 当 logical 宽高 > 640×480 且源为 640×480 时设置
     `byte_11095B34/byte_11095B17`（frontend movie canvas），日志
     `[DISPLAY][FRONTEND_MOVIE_CANVAS]`；最终日志
     `[NFS4_MOVIE][CPU_PRESENT] %ux%u pitch=%u fmt=%u`。
6. **流守卫**：
   - `0x1001F840`（GetDeviceData 经 protected Get 路径的核心）：
     chunk 边界等待最多 2000ms、递归重扫、`chunk-boundary-wait/pending`、
     `broken-chain`/`chunk-scan-limit` 诊断；与 `0x1001F400` 统一日志；
   - `0x1001F690`/`0x1001F770`：STREAM_WAIT empty-start/end 日志；
   - `0x1001FE60`：重复 release 时记录并保留 native abort；
   - `0x10027590`：movie candidate 性能统计（classes/handles/fps/flip/
     wait/fence/acq/sub/pres 等），日志上限 8 次。

### 2.8.2 我方实现对照

| 项 | 零售 | 我方 mad.rs/gpu.rs | 结论 |
|---|---|---|---|
| MAD stream backing buffer 16MiB | 0x4E8EDA `BA 00 00 10 00`→`BA 00 00 00 01` | 同 expected/patch（常量已核对） | 一致 |
| MAD stream refill window 16MiB | 0x4E8EFA `68 00 00 10 00`→`68 00 00 00 01` | 同 expected/patch | 一致 |
| CPU primary surface 选择 | 0x4E8117 11 字节模板 | 同模板 | 一致 |
| CPU presenter hook 位置 | 0x4E8A9D call-site → sub_1001F3F0 | 直接 JMP 改写 0x544FC0 函数入口 → trampoline | **DIFF F59** |
| 原游戏 presenter 是否仍执行 | sub_1001F3F0 先调 0x544FC0 再 sub_1001F340 | 完全跳过 0x544FC0，自行调用 0x56070C/0x5559A0 做 YUV 转换 | **DIFF F59** |
| 返回/EFLAGS 保存 | 保存返回值+EFLAGS 并恢复 | trampoline pushad/popad，无明确返回值/EFlags 保存 | DIFF |
| 帧格式/stride/转换 | 0x29270 按 fmt 3/4/5(2bpp)/6(4bpp) 和 pitch 复制；THRASH texture -3840 | present_movie 假定 YUV422 行宽=width*2、输出 RGB565；忽略 GAME_MOVIE_FORMAT | **DIFF F64** |
| 呈现方式 | 通过 THRASH text -3840 + 状态保存/恢复 + 0x1003B640/0x1003D590；前端 canvas 标志 | 直接 renderer 上传 movie texture、begin_frame/draw/end_frame，不触碰 THRASH 状态/不设 canvas 标志 | **DIFF F61** |
| MovieFixes 流守卫 | 读 [Misc] MovieFixes；安装 0x52E127/13B/263 -> sub_1001FD60/FDF0/FF10 | 完全不读 MovieFixes、不安装守卫（仅 buffer 扩容） | **DIFF F60** |
| MAD 流等待/日志/诊断 | 0x1F400/1F690/1F770/1F840/1FE60/27590 完整 | 仅 `THRASH_MAD_FILES` 下额外 CreateFileA 探针 | DIFF F60 |
| THRASH_init 其他初始化 | 强制 `MEMORY[0x8287D4]=1`（FogSupport）；DPI 错误日志；Widescreen/MAD/renderer 顺序固定 | init 未设 0x8287D4；mad::install 在 `gpu::window` 之前，顺序与零售不同 | **DIFF F62** |
| 调试开关 | 无 THRASH_MAD_GPU/THRASH_MAD_NOHOOK（零售自身不走 GPU） | 我方有额外交互开关与未使用 PATCH_MOVIE_CALL/movie_helper/present_dest | 非零售行为/死代码 F63 |

#### F59 MAD presenter hook 架构（高，未修）

我方把 `0x544FC0` 函数入口直接改成 JMP trampoline，既不调用原函数，也不在
`0x4E8A9D` call-site 安装；零售在 call-site 安装 `sub_1001F3F0` 包装器，先调用
原 `0x544FC0` 再执行 CPU present。这会导致：
- `0x544FC0` 的所有其他调用者都被我方钩住，行为不可控；
- 原函数内部 `sub_544AF0/sub_54CA10/sub_555C10/sub_54CA30` 及 CPU surface 更新
  被跳过；
- 返回值/EFLAGS 不保留。
在未按 `0x1001F3F0` 原理重做前，不应声称 MAD 路径与零售等价。

#### F60 MovieFixes 流生命周期守卫缺失（高，未修）

零售 `[Misc] MovieFixes=1` 时安装 3 个流生命周期补丁；我方完全不读取该键，
`mad.rs` 仅做 buffer/CPU presenter 补丁。`0x1001F840` 的 chunk 等待、
`0x1001FE60` 的 release duplicate 等保护也没有对应实现。断流/EOF 时可能出现
不同的卡死或静音行为。

#### F61 CPU present 走 THRASH 状态链 vs renderer 直连（中，未修）

零售 CPU present 使用 THRASH 纹理句柄 -3840、保存/恢复状态、调用
`sub_1003B640`+`sub_1003D590` 正常提交，并设置 frontend movie canvas
（640×480 且 logical>640×480 时）标志；我方 `present_cpu_surface` 直接
renderer 纹理+begin/end_frame，不更新 THRASH 状态与 canvas 标志。虽然我方注释
认为直连避免状态泄漏，但这与零售行为不同，且会让 movie 帧之后 HUD/画布
状态不一致。需在理解 0x10029270 状态保存/恢复后实现等价路径。

#### F62 THRASH_init 顺序/全局初始化差异（中，未修）

零售 init 设置 game `MEMORY[0x8287D4]=1`（FogSupport），并按
`Widescreen→静态补丁→hook/MAD→renderer→CPU presenter hook` 顺序初始化；
我方 init 先安装 MAD（含 CPU presenter hook），再 `gpu::window`，也未写
0x8287D4。需在 Batch 8/设备链完成后统一初始化顺序。

#### F63 mad.rs 中的非零售调试代码/死代码（低）

`PATCH_MOVIE_CALL`、`ORIGINAL_PRESENT`、`movie_helper`、`present_dest` 未被
当前 install 路径使用；`THRASH_MAD_GPU/NOHOOK/FILES` 与 `CreateFileA` 探针
是诊断用额外行为，不应作为默认零售等价路径。

#### F64 movie 源格式/stride 假设（高，未修）

我方 `present_movie` 对所有尺寸固定按 YUV422 行宽 `width*2` 调
`sub_56070C` 并输出 RGB565；零售 `0x10029270` 明确按 fmt 3/4/5/6 区分
2bpp/4bpp 并按 pitch 行复制。若影片不是该 YUV422 布局，我方画面会错位/花屏。
需先以游戏 `0x544FC0` 的格式状态和 `dword_1008C5C8/CC` 实测含义为依据再改。

### Batch 7 修复记录

本轮 MAD 未做行为修改：现有 buffer/CPU 选择补丁字节与零售一致；presenter
hook、MovieFixes 守卫和 CPU present 状态链需要在理解原游戏 `0x544FC0` 与
THRASH 状态恢复后整体重做，未采用试错式修改。

## 2.9 Batch 8：日志/配置/INI（已审，2026-12-17）

本批阅读了 `0x10001650`（vulkan.ini 路径）、`0x10001730`
（GetPrivateProfileString 读取）、`0x10001810`（游戏全局快照）、
`0x100018C0`、`0x1004A9BF`（atoi）、`0x10021E40`（日志初始化）、
`0x10021D00`/`0x10021D20`/`0x10021D60`/`0x10021D80`（格式化/写入/flush）、
`0x10021E00`（日志标记过滤）、`0x10021F80`（日志核心）、
`0x100222F0`/`0x10022360`/`0x100223D0`/`0x10022400`（INFO/VERBOSE/
ERROR 包装）、`0x10023080`/`0x10022550`（WindowedWidth/Height/X/Y）、
`0x1002CF10`（AntiAliasing/MSAA 选择）和 `0x100238B0` 的
AnisotropicFiltering 选择。

### 2.9.1 零售 INI 读取语义

- 路径（0x10001650/0x10001730）：取**当前模块（vulkana.dll）所在目录**
  的 `vulkan.ini`；若该文件不存在或读取失败，回退到进程当前目录的
  `.\vulkan.ini`；用 `GetPrivateProfileStringA`（缓冲 0x20 字节、默认空串）
  读取；section/key 大小写不敏感；值按 `sub_1004A9BF`（`atoi`）转整数。
- `sub_1004A9BF` 是 `atoi`：前导空白、可选负号、十进制前缀；非数字返回 0；
  调用方再按 `!=0` 或 `==1` 判断。
- 零售实际读取的键（全量扫描）：
  * `[Display]`：`WindowMode`、`Monitor`、`WindowedWidth/Height/X/Y`、
    `AnisotropicFiltering`、`AntiAliasing`、`Widescreen`、`FrontEndStretch`、
    `FixedTrackLOD`、`HighDetailCars`、`HighDetailObjects`、`FixedObjectLOD`；
  * `[Performance]`：`UncappedFPS`、`FPSLimit`、`PresentWait`、
    `MailboxPresentation`、`PhasePacedFPS`、`PhasePacedUncapped`、
    `SmoothMainLoopClock`、`SmoothInputQueueAlignment`、
    `SmoothInputQueueGate`、`SimulationTiming`、`CameraInterpolation`、
    `VehicleInterpolation`、`VehicleRenderLocalInterpolation`、
    `CoherentRenderInterpolation`、`CentralRenderPoseSampling`、
    `CameraExtrapolation`、`CameraNativeRefresh`、`CameraSource128`、
    `CameraSource128Replay`、`CameraShadowWorldPose`、
    `PresentationCoherentCamera`、`CanonicalVisualTimeline`、
    `RenderVehicleTranslationPrototype`、`VehicleDrawContextInterpolation`、
    `CameraTickMultiplier`、`FPSCycleHotkey`、`FPSTelemetry`、
    `LegacyFPSLogs`、`PresentationTimingTelemetry`、`LoopPacingTelemetry`、
    `ReplayTimingTelemetry`、`MenuFramePacing`；
  * `[Misc]`：`LogLevel`、`FPSLimit`、`UncappedFPS`、`MovieFixes`、
    `FixedTrackLOD`、`FixedCarLOD`、`FixedObjectLOD`；
  * `[Logging]`：`LogLevel`；
  * `[Vulkan]`：`ApiVersion`。
- 注释/格式由 Windows INI API 决定；值可带首尾引号；同一键重复时以 API
  首次返回为准；每次调用 API 都会重新读文件（无缓存）。
- 注意：`sub_1001B4A0` 后段会覆盖多数 `[Performance]` 键的结果，实际最终
  行为见 §2.7.1；`FPSLimit` 单独按 1..=10000 钳制；`MenuFramePacing` 被强制 1。

### 2.9.2 零售日志系统

- 初始化（0x10021E40）：
  - 读 `[Logging] LogLevel`，再用 `[Misc] LogLevel` 覆盖，缺省 0；
  - **当前二进制只有 LogLevel==1 才打开日志**：
    `fopen("thrash_vulkan.log", "w")`（相对进程当前目录，截断），写
    `=== ThrashVulkan Log Started (LogLevel: 1) ===\n`；
  - 其他值（包括 2）把全局日志级别置 0，不创建文件；
  - 日志文件打开后 `sub_10021D80` 负责 flush：非 verbose 日志每条后强制
    flush；verbose 级别下最多每 250ms 或累计 64KiB flush 一次。
- 输出（0x10021F80）：
  - INFO 通过 0x10022360（前缀 `[INFO]`）或 0x100222F0（无前缀）；
    VERBOSE 通过 0x100223D0（仅 level>=2，前缀 `[VERBOSE]`）；
    ERROR 通过 0x10022400（前缀 `[ERROR]`）。
  - INFO 先用 `0x10021E00` 检查消息是否包含允许标记（off_10079500 的
    window/quality/display/misc/vulkan/lifecycle 列表），或包含
    `ERROR`/`Failed`/`failed`；错误消息不受该过滤；
  - 写入前还会经过 off_100794C0 列表（`[DIAG]`、`[PERF]`、`[LENS_FLARE]`、
    `[QUALITY][MIP]`、`[RACE_HUD_VERTEX]`、`[FOG_STATE]`、`[READRECT]`、
    `THRASH_`、`Patched NFS4`、`patch already active`、`hook installed`、
    `probe installed`、`thunk`、`native-gate telemetry` 等）与
    `[WINDOW] bounds=` 特判；
  - 连续重复日志只计数，下一条不同日志前输出
    `  [Last message repeated xN times]\n`；
  - 非错误 INFO 超过 2MiB（level>=2 时 16MiB）后写一次
    `[INFO] Log cap reached (2 MiB); further non-error messages are suppressed.`
    并抑制后续 INFO；ERROR 仍继续写。
- 备注：仓库里的 `build/game_test/thrash_vulkan.log` 头为
  `LogLevel: 2` 且有大量 `[LOAD_SLIDE]` 日志，而当前 `vulkana.dll` 的
  `0x10021E40` 只允许 ==1、0x10022360 又有标记过滤，因此该日志不是当前
  二进制的原样输出（来自调试/修改副本），不能作为当前日志过滤的实测依据。

### 2.9.3 我方对照与本轮修复

我方原实现：
- `log_line` 固定写 `D:/GitHub/nfs4/build/thrash_driver.log`（或
  `NFS4_THRASH_LOG`），无 `LogLevel` 配置、无头部、追加模式、32MiB 上限、
  无标记过滤/无重复压缩、每行 `[ms]` 前缀；
- `retail_ini_*` 只查 exe 目录下 `drivers/vulkan/vulkan.ini`，无 DLL 目录
  优先和无 `.\vulkan.ini` 回退；u32 只识别纯数字且不剥离 `;` 注释；
  bool 只识别 `1/true/on`，与 atoi 语义不一致；读取后缓存，不重新加载；
- `about` 未读 `AntiAliasing`/`AnisotropicFiltering`：渲染器固定使用
  设备最高 MSAA（RTX4090 为 8x）和设备最大各向异性，而零售默认 4x/16x
  并按 ini 值选择。

本轮修改：
1. **Fix-012 日志系统**：实现 LogLevel（Logging→Misc 覆盖，当前二进制
   仅 ==1 开启）、`thrash_vulkan.log` 相对 CWD 截断打开、头部、级别/错误
   前缀、INFO 标记过滤、重复消息压缩、2MiB INFO 上限（错误不再受上限）
   ；`NFS4_THRASH_LOG` 保留为开发用强制全量日志覆盖。
2. **Fix-013 INI 读取**：共享 `retail_ini_text()`，路径顺序
   `vulkana.dll 目录/vulkan.ini` → `exe 目录/drivers/vulkan/vulkan.ini` →
   `./vulkan.ini`；统一解析器处理 `//`/`;` 注释、首尾引号、section/key
   大小写、atoi 风格有符号整数前缀；u32/bool/i32 助手共享同一缓存文本。
3. **Fix-014 MSAA/各向异性配置**：`nfs4-gfx` 新增 `set_msaa_config`、
   `set_anisotropy_config`；about 读取
   `Display/AntiAliasing`（默认2→4x；0/1/2/>=3→1/2/4/8x）与
   `Display/AnisotropicFiltering`（默认4→16x；0..3→1/2/4/8x），
   `pick_sample_count` 在设备支持的交集内选择不高于请求的最高采样数，
   sampler 使用 min(requested, device max) 的各向异性。

#### F65 日志系统差异（中，已修 Fix-012）

见 §2.9.2/2.9.3。剩余近似点：我方用单一 `log_line` 入口按消息内容判断
ERROR 并把 INFO/ERROR 合并，未区分 `[VERBOSE]` 与 verbose 级别（当前二进制
==1 开启后也没有 verbose 输出）；未实现 250ms/64KiB flush 节流（直接每行
write）；标记过滤采用两数组并集，而不是零售两阶段过滤的精确规则；
`NFS4_THRASH_LOG` 全量输出为非零售调试通道。

#### F66 INI 路径/解析差异（中，已修 Fix-013）

见 §2.9.1/2.9.3。剩余近似点：我方一次读取缓存文本，零售每次调用
GetPrivateProfileStringA 重新读文件；我方用 Rust 解析而非 Windows API，
对 32 字节截断、重复键/节、编码/BOM、INI 转义等极端情形未必完全一致；
`retail_ini_u32` 对负数返回 None 由调用方用默认值，而零售 atoi 会产生负数
（多数消费方随后把它钳制/当作关），需逐个键核对（当前用到的键值都非负）。

#### F67 质量配置（MSAA/各向异性）未生效（中，已修 Fix-014）

零售 `0x1002CF10` 默认 4x MSAA（键缺失）、`AntiAliasing>=3` 才 8x；
`0x100238B0` 默认 16x 各向异性并按 0/1/2/3/>=4 映射。我方原先无条件取
设备最高 MSAA 与最大各向异性。已按零售规则接入配置；确认
`pick_sample_count` 同时检查 color/depth sample counts 交集。

#### F68 仍有零售配置键未被驱动消费（高，未修）

我方 `about`/其他代码目前仍未读取或仅部分读取：
- `Display/WindowMode`、`Monitor`、`WindowedWidth/Height/X/Y`（窗口/FSE 链
  未实现，见 F51）；
- `Vulkan/ApiVersion`（我方项目不变量固定 Vulkan 1.3，零售默认 1.4；见 F47，
  两者为有意的项目约束差异）；
- `Misc/MovieFixes`（流守卫未实现，F60）；
- `Performance/PresentWait`、`MailboxPresentation`、`PhasePacedFPS`、
  `PhasePacedUncapped`、`CameraTickMultiplier`、`FPSTelemetry`、
  `LegacyFPSLogs`、`PresentationTimingTelemetry`、`LoopPacingTelemetry`、
  `ReplayTimingTelemetry`、`MenuFramePacing` 等（零售最终覆盖或未实现）；
- `Display/FixedObjectLOD` 已通过 LOD 链条读取；`FixedObjectLOD`/`FixedTrackLOD`
  的精确 LOD 谓词仍未移植（F56）。

#### F69 我方额外接受的键（低）

我方原先读取 `Graphics/FPSLimit`、`Graphics/TripleBuffer`、
`Graphics/UncappedFPS`、`Misc/SmoothMainLoopClock`、`Misc/CameraInterpolation`、
`Misc/SmoothInputQueueAlignment`、`Misc/SmoothInputQueueGate` 等零售不读/
已被覆盖的键；Fix-011 已移除大部分，但 `about` 的配置报告列表和
`TripleBuffer` 仍保留 `Graphics` 键兼容。

需要特别指出：零售代码中没有 `TripleBuffer` 这个 ini 键字符串；
`0x10017AC0` 是从游戏全局 `MEMORY[0x7C3D54]` 取 triple-buffer 状态写入
`byte_1008C5DD`，并在 swapchain 创建时读取。我方读取
`Misc/TripleBuffer`/`Graphics/TripleBuffer` 属于非零售配置入口，且未读取
游戏全局，存在行为差异（F70）。

#### F70 triple-buffer 状态来源差异（中，未修）

零售 `0x10017AC0`：`byte_1008C5DD = MEMORY[0x7C3D54] != 0`（游戏选项），
随后在 `0x100249E0` 用于 minImageCount 与 `byte_1008C5DE`；
我方 `about` 读 `Misc/TripleBuffer` OR `Graphics/TripleBuffer` 设置独立的
`TRIPLE_BUFFER` 静态量，与游戏全局 `0x7C3D54` 无关联。需在确认
`0x10017AC0` 调用时机（视频模式/配置切换）后改为读取游戏全局或同步状态。

### Batch 8 修复记录

#### Fix-012 日志（见 F65）

- 原理/证据：§2.9.2 的 0x10021E40/0x10021F80/0x10022360 等。
- 修改：`lib.rs` 的 `log_line` 重写为 `LogState`（INI LogLevel、CWD
  `thrash_vulkan.log`、截断/头部、INFO/ERROR 前缀、标记过滤、重复压缩、
  2MiB 上限、错误绕过上限；`NFS4_THRASH_LOG` 强制全量调试）。
- 预期：默认日志行为与当前零售二进制一致（Level!=1 不生成日志）；需要
  调试时可显式设置 `NFS4_THRASH_LOG` 路径。
- 验证：`cargo test -p nfs4-thrash-driver --lib` 4 passed（含 atoi/日志
  标记单测）；未运行游戏。

#### Fix-013 INI（见 F66）

- 修改：`retail_ini_text`/`ini_lookup`/`ini_atoi` 统一路径与解析；
  新增 `retail_ini_i32`。
- 验证：上述 driver 测试通过。

#### Fix-014 MSAA/各向异性（见 F67）

- 修改：`nfs4-gfx/src/renderer.rs` 新增配置静态与 `retail_msaa_samples`/
  `retail_anisotropy_level`、`set_msaa_config`/`set_anisotropy_config`，
  重写 `pick_sample_count` 与 sampler 的 max_anisotropy 计算；
  `nfs4-thrash-driver/src/lib.rs::about` 读取并传递
  `Display/AntiAliasing`、`Display/AnisotropicFiltering`。
- 验证：`cargo test -p nfs4-gfx --lib` 9 passed（含质量配置单测）；
  `cargo test -p nfs4-thrash-driver --lib` 4 passed；未运行游戏。

## 2.10 Batch 9：CRT/C++ runtime 归档与全函数清单（已审，2026-12-17）

为满足“覆盖全部零售函数/导出”的交付要求，本批没有只挑大函数，而是把
`re/decompiled/vulkana/all/` 的 1525 个函数全部纳入可复核清单，并生成：

- 人工审计正文：本文档；
- 关键函数/子系统对照：`docs/DRIVER_AUDIT_LEDGER.md`；
- 全函数附录（1525 行）：`docs/DRIVER_FUNCTION_APPENDIX.md`；
- 可复现生成器：`tools/research/generate_driver_function_appendix.py`；
- 机器可读状态：`tools/research/out/vulkana_function_audit_status.tsv`（gitignored out）。

### 2.10.1 分类结果

| 类别 | 函数数 | 判定依据 |
|---|---:|---|
| core_driver | 455 | 0x10001220..0x10040AEF 等驱动逻辑；其中 **455 个全部已在正文/台账记录，0 个仅索引待深入** |
| driver_support | 138 | 0x10040AF0..0x10044265 及核心地址段中的 STL/container/string/iostream/locale 辅助（见 Batch 26 重分类依据）；被驱动逻辑调用 |
| cpp_runtime | 48 | 0x10044266..0x10044E52：MSVC C++ 运行库（std::bad_alloc、字符串/块释放、异常/线程支撑等） |
| crt | 863 | 0x10001000..0x100011F0 初始化/atexit thunk、0x10044E70..0x10067A4E MSVC CRT/系统库 |
| cleanup | 21 | 0x10068500..0x10068A62 静态析构/清理 thunk |
| **合计** | **1525** | 与 `vulkana_audit_index.json` 条目数一致 |

分类边界证据：
- `0x10001000` 等是一组初始化 thunk，例如 `{ return sub_100453EB(sub_10068500); }`
  （注册清理函数），不实现任何 THRASH ABI；
- `0x10044276` 构造 `std::bad_alloc` vftable 并写 `"bad allocation"`；
  `0x10044E52` 是带块头的释放辅助（调用 `0x1004EF60`），均属 C++ runtime；
- `0x10040AF0` 为树查找辅助（被 `0x10029270` 的纹理 handle -3840 查找调用），
  `0x10042380` 为 CPU surface buffer 扩容（被 `0x10029270` 调用），
  `0x10043700` 为树节点操作（被 `0x100316D0/0x10031E10/0x100337D0` 调用），
  因此归为 driver_support 而不是 CRT；
- `0x10068500` 等清理函数释放 driver 全局容器/字符串，属于静态析构链。

### 2.10.2 导出覆盖

`re/decompiled/vulkana/exports.md` 共 49 条导出记录：
- 48 个 `_THRASH_*@N` 兼容 ABI 名称；
- `NFS4_GetFrameProbeStats`、`DllEntryPoint`。
其中 3 组地址别名共用实现（`0x1001EDE0` drawtrifan@12/drawtristrip@12、
`0x1001EDF0` readrect@24/writerect@24、`0x10020290`
selectdisplay/unlockwindow@4），实现与别名语义已在 Batch 1 导出表逐条记录；
所有导出地址均出现在审计文档中。附录的“直接导出”列给出每个 EA 的导出名。

### 2.10.3 审计进度（诚实状态）

- **已深入/已记录**：455 个 core_driver 函数（Batch 1–8 正文和台账逐条对照；
  Batch 10–33 又记录了 261 个），
  覆盖导出层、状态机、顶点/shader、纹理、设备/呈现、配置/补丁/输入、
MAD、日志/INI/质量配置；
- **仅索引待深入**：0 个 core_driver 函数（附录状态列已全部标注为正文
  已审/记录或运行时归档）；
- **运行时归档**：863 CRT + 21 cleanup + 48 C++ runtime + 138 driver_support
  函数不直接实现 THRASH ABI，其内部行为随调用者审计。

因此函数级清单与差异台账已覆盖全部 1525 个零售函数；但行为差异仍未全部
修复（F45..F93 中未关闭项），目标保持 active，后续按证据链继续修复。

### Batch 9 修复记录

本轮未修改运行时代码；新增附录生成器和全函数附录，更新台账。验证：
`python tools/research/generate_driver_function_appendix.py` 生成
1525 行清单；此前 `cargo test -p nfs4-gfx --lib` 9 passed、
`cargo test -p nfs4-thrash-driver --lib` 4 passed 仍成立。

## 2.11 Batch 10：模式/显示状态与分辨率持久化（已审，2026-12-17）

本批从剩余 core_driver 中抽取了与模式、分辨率、显示选项直接相关的一组：
`0x10020D20`（THRASH_setvideomode 全流程）、`0x10017AC0`（triple-buffer
配置）、`0x1001EE60`（分辨率持久化）、`0x10001420`（配置恢复查找）、
`0x10001540`（显示快照）、`0x100179D0`（Perspective 配置轮询）。

### 2.11.1 零售行为（证据）

1. **`0x10020D20` setvideomode**：
   - 清 pacer/timing 状态，调用 `sub_10017AC0()`；
   - 写 `dword_1008CF64 = mode`（pacer 的 mode 门控），读 44 条模式表，
     调 `sub_1001EE60(mode, &mode_table[mode])` 持久化配置；
   - 根据 `byte_11098331`（=Widescreen）与 `3*w > 4*h`、mode 2/4/20
     设置 `byte_11095B26`（RaceWidescreen）、`dword_110CF2F4`（race widescreen
     兼容门控）、`byte_11095B24`；清除 frontend center/native vertex 标志；
   - 写游戏/驱动全局：`dword_1008BB3C/38`、`MEMORY[0x9ED664/8]`、
     `dword_1008F880/868/F11C`、输入模式范围，以及
     `off_1008F0F0` 的模式描述结构（宽度、stride/format 字段）；
   - 若 swapchain 存在且 surface caps 仍匹配当前窗口尺寸、且
     `byte_1008C5DE == byte_1008C5DD`（triple-buffer 状态未变），只做
     `sub_100370C0()` abort，跳过重建并记 `[PERF][MODE_REUSE]`；
     否则 `vkDeviceWaitIdle` → 清 renderer/swapchain → 销毁重建 window/
     swapchain（`sub_100249E0`）。
2. **`0x10017AC0`**：`byte_1008C5DD = MEMORY[0x7C3D54] != 0`；状态变化时日志
   `[GRAPHICS][TRIPLE_BUFFER] config=%u; FIFO swapchain will use %s at the next
   safe video-mode boundary.`。由 setvideomode 开头调用，是 swapchain
   minImageCount 的 triple-buffer 输入。
3. **`0x1001EE60`**：仅 mode 2..44 时，将 `mode-1`/width/bpp 写入游戏全局
   `MEMORY[0x7C3D20/24/28]`，任一变化时置 `MEMORY[0x741D70]=1`（设置已改），
   verbose 日志 `[RESOLUTION][PERSIST] ...`。
4. **`0x10001420`**：若 `0x7C3D24/28` 与给定 width/bpp 相同，且
   `0x7C3D20+1` 在模式表内且该表项 width/bpp 匹配，则返回 `index+1`，
   否则原样返回；用于启动/读取配置时把 width/bpp 映射回正确的 mode index
   （`0x1001D960` 的 3 处 `sub_10001510` hook 即调用该类逻辑）。
5. **`0x100179D0`**：读 `MEMORY[0x7C3D58]`（Perspective config），写入
   `byte_1008BB08`/`byte_1008BB59`，变化时调用 `sub_100362A0` flush；
   在 `0x10034C30` 中 `byte_1008BB59 !=0` 对应 fragment flags bit2
   （透视纹理校正）。
6. **`0x10001540`**：从游戏全局 `0x8290A0/0x8290B0/0x853B24/0x7C4BEC`
   构造显示/Perspective 快照（启用、格式、深度、stencil/比较等），供
   `0x100291...`/present 路径使用。

### 2.11.2 我方状态与修复

我方原先：
- `about` 读取 `Misc/TripleBuffer`/`Graphics/TripleBuffer` ini 键，与游戏
  `MEMORY[0x7C3D54]` 无关联（F70）；
- `setvideomode` 只做模式表读取、`gpu::set_videomode` 和 CPU shadow resize，
  **未写** `0x7C3D20/24/28`、`0x741D70`，没有模式复用判断，也不重建
  swapchain；pacer mode (`0x1008CF64`)、RaceWidescreen/输入范围等均未实现；
- Perspective 轮询（0x100179D0）和 flags bit2/仿射 UV 路径未实现（F71）。

本轮 **Fix-015**：
- 32-bit `about` 改为读 `patches::game_global_u32(0x7C3D54)` 决定
  `nfs4_gfx::set_triple_buffer`（64-bit host 保持 ini 回退，因无 nfs4.exe
  全局）；`setvideomode` 开头按零售顺序再次读取并更新 triple 状态；
- 32-bit `setvideomode` 按 `0x1001EE60` 写 `0x7C3D20/24/28`，变化时写
  `0x741D70=1`；新增 `patches::game_global_u32`/`game_set_u32`。

#### F70 triple-buffer 来源（已修 Fix-015，部分）

triple-buffer 状态现在来自游戏全局；但 mid-run 配置变更后我们的 swapchain
仍不会在 `setvideomode` 时自动重建（Renderer 没有暴露“应用 triple 配置并
recreate swapchain”的入口），所以仅在下次正常 recreate 时生效；零售会在
setvideomode 的安全边界重建。列为 F72/F73 后续项。

后续：Batch 16 已增加 `Renderer::request_swapchain_recreate` 与
`triple_buffer_active`，about/setvideomode 检测 triple 状态变化时请求在下一次
end_frame 重建 swapchain（Fix-020）。

#### F71 Perspective 配置与 flags bit2（高，未修）

零售从 `MEMORY[0x7C3D58]` 轮询 Perspective，并在 0x10034C30 把它编码为
flags bit2；我方 renderer 的 flags 固定为 2（bit1），shader 也没有真正的
透视/仿射 UV 双路径。需要和 Batch 3 的顶点/shader 契约一起修复。

后续：Batch 18 已实现双 UV 插值与 0x7C3D58 轮询（Fix-021）；其余 flags
位（bit0/bit3/bit4/bit5 的零售语义）与顶点 ABI 差异仍待修复。

#### F72 setvideomode/模式复用/呈现链重建（高，未修）

见 §2.11.1：我方缺少 RaceWidescreen/输入范围/flags、pacer mode、surface
caps 模式复用判断和失败时的 device wait/swapchain rebuild。仅写模式表与
viewport 布局不足以对齐零售；电影/加载切换和全屏模式变化会表现出不同。

#### F73 分辨率 tie-breaker hook（中，未修）

零售 0x1001D960 把 0x4C2617/0x4C2BB5/0x5049A5 三处 E8 重定向到
`sub_10001510`（基于 0x10001420 逻辑从 width/bpp 恢复 mode index）；我方
仅补了持久化写入，未装 3 处 hook，重启读取配置时可能选错模式。

后续：Batch 14 已按 `sub_10001510`/`sub_10001420` 完整实现
（Fix-018，见 §2.15）。

### Batch 10 修复记录

#### Fix-015 游戏全局 triple-buffer + 分辨率持久化

- 证据：0x10017AC0（`MEMORY[0x7C3D54]`）、0x1001EE60
  （`0x7C3D20/24/28`、`0x741D70`）、0x10020D20 开头调用顺序。
- 修改：`patches.rs` 新增 `game_global_u32`/`game_set_u32`；
  `lib.rs::about` 32-bit 分支读取 0x7C3D54；`lib.rs::setvideomode`
  更新 triple 并写 0x7C3D20/24/28/0x741D70。
- 预期：32-bit 驱动首次创建 swapchain 时的 triple-buffer 与游戏选项一致；
  setvideomode 后游戏配置全局与零售一致，设置持久化可被游戏保存。
- 验证：`cargo check -p nfs4-thrash-driver --lib` 通过；
  `cargo check --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib`
  通过（修复了 apply_graphics_bits 在 32-bit 编译下的 unsafe 调用错误）；
  `cargo test -p nfs4-thrash-driver --lib` 4 passed；未运行游戏。

#### Fix-016 Perspective availability callbacks（F55 部分）

- 证据：`sub_1001B430`（0x487645/0x487665，4 字节 `80 48 08 01`/`80 48 08 80`
  → `90 90 90 90`，模板在 vulkana.dll 0x10078F40/0x10078F88→0x10078F84）。
- 修改：`patches.rs` 新增 `apply_perspective_availability()`，在 `about`
  （x86）调用；未改 `0x1001B3C0`（需移植 sub_10018180 hook）。
- 验证：64-bit 与 i686 目标 `cargo check` 通过；Rust 单测保持通过。

## 2.12 Batch 11：LOD 包装器/模型谓词簇（已审，2026-12-17）

本批阅读并对照了零售 LOD 相关的最小完整簇：
`0x1001AF80`/`0x1001AEC0`（track wrapper/clamp）、
`0x1001B070`/`0x1001AFB0`（visible car wrapper/clamp）、
`0x1001B150`/`0x1001B0A0`（auxiliary car wrapper/clamp）、
`0x1001AC90`（模型名表谓词）、`0x1001AC00`（View Distance 读取）、
`0x1001AB70`（Car Detail 读取）、`0x1001AB00`（scene restore hook 安装）
以及 `0x1001B170`（游戏内存哈希校验）。

### 2.12.1 零售语义

- `0x1001AB70`：`MEMORY[0x7C3D2C] <= 2` 返回该 Car Detail 值，否则 -1；
  `0x1001AC00`：同理读 `0x7C3D3C`（View Distance，<=3）。
- `0x1001AEC0`（track）：仅 `byte_110B3915`（FixedTrackLOD 成功标志）且
  result==2、两个参数非空时；若 `sub_1001AC00()!=0 || *a2>1` 返回 2；
  否则返回 `!sub_1001AC90(a3)+1`（模型符合则 1，否则 2）。
- `0x1001AFB0`（car）：result>3、参数为空、`byte_110B3914`(FixedCarLOD) 为 0、
  `*a2>1` 或 `sub_1001AB70()<0` 时返回原 result，否则返回 Car Detail 值。
- `0x1001AC90`（模型名表）：`model+1100` 取 table、`table+284` 取 count；
  count 必须在 **1..=64**（`count-1 <= 0x3F`），且 table+3624+count*64 不得
  32 位地址回绕；遍历 64 字节条目：
  * `:Lmain\0`/`:Ltail\0` 分别置标志；
  * `body\0`/`main\0`/`tail\0` 分别置标志；
  * 其他任何条目（含未知 `:`、已知首字母但不匹配者、default）都必须满足
    `memchr(entry, 0, 64) != NULL`（即 64 字节内存在 NUL），否则返回 false；
  * 最终返回 `has_body && (!has_Lmain || has_main) && (!has_Ltail || has_tail)`。
- 三个 wrapper 均在调用原游戏函数后，调用 clamp 并用其返回值替换 EAX 返回
  （反编译器因 pusha/popa 看不到，IDA 汇编确认）；`0x1001B150` 还通过
  `jmp ds:50CE24h[eax*4]` 跳回原模型的跳转表分发。

### 2.12.2 我方对照与修复

我方 `patches.rs` 已有：
- `lod_adjust_car` 对应 `sub_1001AFB0`/`sub_1001B0A0`，逻辑/参数映射已核对；
- `lod_adjust_track` 对应 `sub_1001AEC0`；
- `lod_model_predicate` 对应 `sub_1001AC90`，但此前实现与零售有两处实质差异：
  1. 对未知/不匹配条目错误地检查“全 64 字节为 0”而非 `memchr(entry,0,64)`；
  2. count 上界写成 63（零售接受 64），且未做 table+count*64 的 32 位回绕检查；
  名称匹配也用了 `starts_with` 而不是精确 `body\0`/`main\0`/`tail\0`。
- 我方只安装了 `0x50FC97` 的 visible car hook，缺少 `0x50D158` 的
  `jmp ds:50CE24h[eax*4]` auxiliary car hook（零售 `0x1001B150`）。

本轮 **Fix-017**：
- 重写 `lod_model_predicate` 精确匹配、memchr 语义、count 1..=64 与回绕检查；
- 新增 `_thrash_lod_aux_hook` global_asm（读取 `[ebp+0x5E]`、调用
  `lod_adjust_car`、写回 pushad 的 EAX 槽、`jmp [eax*4+0x50CE24]`），
  并在 `apply_lod_fixes` 的 car 分支安装 `0x50D158` 的 7 字节
  `E8 rel32 90 90` 补丁（expected `FF 24 85 24 CE 50 00`，要求 visible
  hook 成功）。

#### F74 LOD 谓词/memchr 语义（中，已修 Fix-017）

见上。该 bug 会让带零名条目或垃圾条目的模型被错误判定为非法/合法，
影响 FixedTrackLOD 的模型细分。

#### F75 auxiliary car LOD hook 缺失（中，已修 Fix-017）

零售为 FixedCarLOD 安装 visible+auxiliary 两处 hook；我方原先只装 visible，
辅助车模路径会继续按原始 LOD 选择。

#### F76 scene restore / 更多 hook 尚未移植（中，未修）

`0x1001AB00`（0x5111A9/0x5111CF 场景恢复 hook）、`0x1001B170` 哈希校验等
仍在待办；LOD 名称条目的更多安全性边界仍需 x86 运行时验证。

### Batch 11 修复记录

#### Fix-017 LOD 谓词修复 + auxiliary car hook

- 证据：`sub_1001AC90`（count 1..=64、memchr、精确名称）、
  `sub_1001AEC0`/`sub_1001AFB0`/`sub_1001B0A0`、`0x1001B4A0` 的
  `0x50D158` 7 字节补丁模板、`sub_1001B150` 汇编（EBP+0x5E 与跳转表）。
- 修改：`patches.rs` 的 `lod_model_predicate`、新增 aux global_asm 与
  FixedCarLOD 第二 hook 安装；无运行时试参。
- 验证：`cargo check --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib`
  通过；64-bit `cargo check` 与既有单测保持通过；未运行游戏。

## 2.13 Batch 12：smooth clock / 时基与输入队列门控簇（已审，2026-12-17）

本批围绕 `UncappedFPS` 下的 64Hz 平滑时钟，阅读了
`0x10019EE0`（QPC 初始化）、`0x1001A6E0`/`0x1001A740`
（hook 入口/写回）、`0x1001A150`（核心预测）、`0x1000A1B0`
（模式切换重置）、`0x1000AD00`（source-gap 判定）、
`0x1001A020`（输入队列门控）、`0x1001A760`（模拟输入槽 producer/consumer
修正）、`0x1001A860`/`0x1001A880`（simulation timing/skip-render trace hooks）、
`0x1001A8C0`/`0x1001AA00`（legacy race mouse/cursor hook 安装）。

### 2.13.1 零售完整 smooth clock 语义

1. **初始化 `0x10019EE0`**：QPC frequency 写入 `qword_11098318`，写初始
   `qword_110984B8`/`dword_110B38E0`/`qword_11098448`/`dword_11097274` 等
   anchor，并清零 hold/gap 状态；`0x1001B4A0` 在安装 smooth clock 前调用它，
   失败则放弃安装。
2. **`0x1001A740`**：hook 在 0x51C7F4；保存 EFLAGS → `sub_1001A6E0()` →
   `MEMORY[0x853B30] = dword_11097274` → 跳回 0x51C7F9。`sub_1001A6E0` 仅在
   `byte_110990E4`（SmoothMainLoopClock/UncappedFPS）且 `qword_11098318>0`
   时读 QPC 调 `sub_1001A150`。
3. **`0x1001A150` 核心**：
   - `v3 = MEMORY[0x853B30]`（native target），`dword_110990E0 = v3`；
   - 模式切换检测：`MEMORY[0x7C4BEC]` 变化时调用 `0x1000A1B0()` 重置所有 anchor；
     若该值 >1，重新锚定并直接发布 native target；
   - 暂停/边界 hold：`MEMORY[0x853B24]` 暂停标志、`byte_11098283` 与
     `qword_110B3988`/`qword_110986D8` source-gap 状态、`sub_1000AD00(a2)`
     判定进入 hold；hold 时保存 anchor、`byte_110B3984=1`、直接发布 native
     target（不推进平滑 tick）；退出 hold 时记录日志/重置状态后再按 native
     或正常预测发布；
   - 正常预测：用 anchor `qword_11098448`/`v8` 与当前 QPC 差计算
     `v11 = dword_110B38E0 + (elapsed*64)/freq`；当 `(v3-v11 >= -8 || 大间隔)`
     且 `v3-v11 <= 8` 时，把 `sub_1001A020(v11)`（输入队列门控结果）发布到
     `dword_11097274`；否则重置 anchor、增加 resync 计数并发布 native target；
     负 elapsed 时禁用预测 `byte_110A517E=0`；
   - 日志 `[NFS4_QPC_BOUNDARY] hold enter/exit`（level>=2）。
4. **`0x1001A020` 输入队列门控**：已与我方 `patches.rs::input_queue_gate` 逐条
   对照（`byte_11098285`、0x7C4BEC>1、0x7C4D48!=1、0x8290A0==2/3、0x853B34 槽位、
   0x8574D4-D0 队列深度、`v1+2*v3-1`/`v1-1` 调整），逻辑一致；
   我方额外写了命中计数/日志，并额外检查 `INPUT_GATE_ENABLED`（由 about 按最终
   UncappedFPS 设置，对应 `byte_11098285`）。
5. **`0x1001A760`**：模拟输入槽消费修正（0x7C4BEC>1/0x7C4D48!=1/槽位未写/不是
   当前 0x8574D4 槽则原样返回；否则返回 `(0x8574D4-1)&0x7F`）——由
   `sub_1001A840` hook（0x51C9FF）使用，但 `byte_110B3987` 在 0x1001B4A0 末尾
   被强制 0，所以该 hook 在本构建不安装。
6. **`0x1001A860`/`0x1001A880`**：分别安装到 0x51BD74（simulation timing）与
   0x51C9B4/0x51CB64（skip-render gate/telemetry）；`0x1001A860` 会增加
   `MEMORY[0x853B5C]` 并调 `0x1000ADB0` 更新 clock boundary 时间戳；
   `0x1001A880` 调 `0x10008DB0`/写 `MEMORY[0x853B7C]`。

### 2.13.2 我方对照与遗留

我方 `patches.rs::smooth_tick_rust` 目前只实现：
- QPC/64Hz 预测、±8 tick 窗口、失败重锚、调用 `input_queue_gate`、写回
  `0x853B30`、resync 计数/日志；
- **未实现**：`0x10019EE0` 的全局 anchor/频率初始化、`0x7C4BEC` 模式切换
  `0x1000A1B0`、暂停标志 `0x853B24` 与 source-gap/hold 状态机
  (`0x1000AD00`/`0x110B3988`)、大间隔 `v21` 分支、`dword_110990E0`/
  `dword_11097274` 同步、`0x1000ADB0`/`0x1001A860` simulation timing hook
  与 `0x51C9B4` skip-render bypass/telemetry、`0x1001A760`/0x51C9FF 输入槽
  修正（最终构建本来禁用）；
- 因此暂停、模式切换、加载/切场和大 QPC gap 情况下，我方平滑时钟会继续
  按预测推进或过早重锚，而零售会 hold 到边界恢复。

#### F77 smooth clock 简化/边界状态缺失（高，未修）

见 §2.13.2。该差异影响 UncappedFPS 下暂停/加载/模式切换的模拟 tick，
需要与 0x1000ADB0/0x1001A860 simulation timing hook 一起完整移植；
仅靠局部补丁无法保证语义，未在未理解全状态机前改动。

#### F78 simulation timing / skip-render bypass / 输入槽 hook 缺失（高，未修）

`0x1001A860`（0x51BD74）、`0x1001A880`（0x51C9B4/0x51CB64）以及
0x1001A760/0x1001A840（输入槽修正，当前构建最终禁用）均未安装；这是我方
无法精确复现 retail 的 QPC boundary 与 skip-render 行为的原因之一。

#### F79 输入槽 modifier 未接入（低，当前构建禁用）

`0x1001A760` 语义已理解，但 `byte_110B3987=0` 使其在本零售构建不安装；
我方 about 也按 Fix-011 不再安装 alignment，仅保留代码待将来构建/配置使用。

### Batch 12 修复记录

本轮未修改 smooth clock 代码（避免在边界状态机未完整移植前做试错式改动）；
完成函数级证据与遗留登记。

## 2.14 Batch 13：MAD 流安全守卫与设备基础资源辅助（已审，2026-12-17）

本批补齐了 Batch 7 中只能看到补丁入口的 MAD 流安全函数（通过 IDA 对
`vulkana.dll` 中未导出函数直接反编译取得），并核对了若干设备资源辅助：

- MAD：`0x1001FD60`（EOF transition 守卫）、`0x1001FDF0`（chunk transition
  守卫）、`0x1001FF10`（release transition 守卫）、`0x1001F440`
  （清流状态）、`0x1001F510`（空流等待）、`0x1001F5E0`（流状态快照）、
  `0x1001F690`/`0x1001F770`（STREAM_WAIT 日志）、`0x1001F400`（统一日志）、
  `0x1001F840`（chunk 边界等待/扫描）、`0x1001FDF0`/`0x1001FE60`（release dupe）；
- 设备辅助：`0x1002D390`（depth image）、`0x1002D080`（MSAA colour image）、
  `0x1002CA80`（vertex storage）、`0x1002E470`（acquire/present semaphores）、
  `0x100281D0`/`0x10028290`/`0x10028350`（纹理 reset 时的 DIAG summary）。

### 2.14.1 MAD 流安全守卫（F60 补全）

这些函数不是普通导出函数，而是被 `0x1001EF50` 以 5 字节 E8 注入到**游戏
MPEG 流函数内部**的片段；它们依赖该游戏函数的 EBP 栈帧局部变量和原
return address：

- **`0x1001FD60`（0x52E127，EOF transition）**：
  - 取 `return_address = [EBP+24]`（见 `v2`），若属于 4 个已知调用点
    （0x4E8xxx/0x52Axxx 范围）且流当前块为空（`[EAX+8]==0`），先调用
    `0x1001F690`（STREAM_WAIT empty-start），再调 `0x1001F510(a1,a2,a3)`
    等待最多 2000ms 或 Sleep(1)，若下一块仍为空则跳回原游戏地址 0x52E12F；
    否则调用 `0x1001F770`（STREAM_WAIT empty-end）并跳到 0x52E138。
- **`0x1001FDF0`（0x52E13B，chunk transition）**：
  - 对上述 4 个已知调用点，调用 `0x1001F840`（安全获取/扫描 chunk 链）并
    返回其结果/跳到 0x52E1F0；其他调用点保持原 chunk 切换逻辑
    （`chunk=[cur+12]`、`remaining=[chunk+4]&0xFFFFFF`，跳 0x52E12F/0x52E14F）。
- **`0x1001FF10`（0x52E263，release transition）**：
  - 对 8 个已知调用点检查 `marker == -2`：若 marker==-2 且不是特殊调用点，
    调用 `0x1001FE60` 记录 STREAM_RELEASE_DUP 并保留游戏原 abort 路径；
    其余情况跳到原 0x52E27C/0x52E2F0。
- **`0x1001F840`**：
  - 空 chunk→调用 `0x1001F440` 清状态并返回 0；chunk 长度 0→同样清状态；
  - `chunk_len > remaining` 时进入 chunk-boundary-wait：最多轮询 2000ms
    （Sleep(1)）等待 chunk 头更新后递归重扫，超时返回 0；
  - 锁定 stream critical section 后扣减 remaining，按 0x4000 步上限扫描
    chunk 链直到 marker 匹配或链结束；失败返回 `chunk-scan-limit`/
    `broken-chain` 诊断，成功返回 `[chunk+4]` 原值（含 marker）。
  - `0x1001F440` 在 critical section 中清 `[state+8]` 与 `[state+40]`；
    `0x1001F5E0` 读取 `[state+40]`/`[chunk+8]`/`[chunk+12]` 供日志。
- 由于这些守护代码必须读取**游戏函数栈帧**（EBP 偏移）并跳回游戏内部
  continuation 地址，不能简单改成 Rust 普通函数；需要专用的 x86 汇编
  trampoline（保存 EAX/EBP/EFLAGS、按原偏移读取、调用日志/等待 helper、
  再 jmp 到游戏地址）。零售 `MovieFixes`（`[Misc]`，默认 0）控制是否安装。

### 2.14.2 设备基础资源辅助对照

- **`0x1002D390` depth image**：固定 `VK_FORMAT_D32_SFLOAT`（126），
  usage `DEPTH_STENCIL_ATTACHMENT`，sample count 来自 `dword_1008BB5C`；
  创建/分配/绑定失败分别日志 `[VULKAN] Failed ... depth ...`；我方
  `pick_depth_format` 优先 D32 并回退 D24/D16（比零售更宽容），MSAA 样本数
  已按 Fix-014 对齐。
- **`0x1002D080` MSAA colour image**：`VK_FORMAT_B8G8R8A8_UNORM`(44)、
  usage 含 COLOR_ATTACHMENT（0x11 还含 TRANSFER_SRC），sample count 同
  dword_1008BB5C；失败日志 `[QUALITY] Failed to create MSAA colour image...`；
  我方 `create_color_target` 使用 swapchain format（通常为 B8G8R8A8_UNORM）
  与 sample_count，功能一致。
- **`0x1002CA80` vertex storage**：初始 4,000,000 字节、usage/映射内存创建，
  日志 `[VULKAN] Could not create vertex buffer...` 和
  `[VULKAN] Vertex storage expanded to %u bytes`；我方每帧 32MiB 静态
  vertex buffer，不需要动态扩容；行为上更冗余但无每帧上限差异（除非
  超过 32MiB，零售也会按增长规则处理）。
- **`0x1002E470` acquire/present semaphores**：创建 1 个 acquire semaphore +
  `max(1, (image_count-?))` 个 present semaphore（零售日志
  `[VULKAN] presentation semaphores: acquire=1 present=3.`）；我方使用
  MAX_FRAMES_IN_FLIGHT=2 的 image_available/render_finished 各 2 个；
  功能正确但数量/资源生命周期不同（F49 的一部分）。
- **`0x100281D0`/`0x10028290`/`0x10028350`**：在 texture reset 时输出
  `[DIAG][SMALL_SUMMARY]`/`[DIAG][UNOFFSET_SMALL_SUMMARY]`/
  `[DIAG][ZWRITE_PRESET1_SUMMARY]` 摘要并清零 16/8/4 项统计表；纯诊断，
  我方无对应统计。

#### F80 MAD 流守卫无法直接 Rust 语义移植（高，未修）

见 §2.14.1。`MovieFixes=1` 时需要 3 个游戏栈帧级 trampoline；未实现前
断流/EOF/chunk 边界等待、release duplicate 诊断均缺失，已作为 F60 的详细
证据补全。仍不进行无证据的试错式 patch。

#### F81 设备资源数量/统计诊断差异（低，未修）

depth/MSAA/vertex/semaphore 的创建策略与零售大体等价；差异在 semaphore
数量（F49）、vertex storage 静态 32MiB vs 动态 4MB 扩容、以及 texture
reset summary 诊断日志。对单帧正确性影响低，保持登记。

### Batch 13 修复记录

本轮只补全 MAD 流安全与设备辅助的源码证据，未修改运行时代码；原因是
MAD 守卫需要游戏栈帧级汇编 trampoline，而设备辅助差异属于资源策略/诊断，
不具备可单点验证的安全修复条件。

## 2.15 Batch 14：分辨率 tie-breaker hook（已审，2026-12-17）

本批补全 F73：

- 游戏 `0x51A530`（EAX=a1、EDX=a2 的 usercall）按当前显示/位深/缓冲配置
  从游戏 mode 表选择最接近的模式索引并返回 EAX；
- 零售 `0x10001510` 以如下汇编包装三处调用：
  `push edx; push eax; mov ecx,[0x10078E50](=0x51A530); call ecx;`
  然后保留原始 EAX/EDX 并调用 `sub_10001420(result, saved_EAX, saved_EDX)`，
  最后清理 24 字节栈并返回调整后的索引；
- `sub_10001420(index, width, bpp)`：若 `0x7C3D24/28` 与 width/bpp 匹配，
  且 `0x7C3D20+1` 在模式表范围内且该模式 width/bpp 也匹配，则返回该
  mode index，否则原样返回；
- 0x1001D960 把 0x4C2617/0x4C2BB5/0x5049A5 三处 `call 0x51A530` 的
  5 字节 E8 重定向到 `0x10001510`。

### Fix-018 分辨率 tie-breaker hook

- 证据：`sub_10001510` 反汇编（push edx/eax→call 0x51A530→3 参数调用
  sub_10001420）、`sub_10001420` 反编译、`0x1001D960` 的 3 处 E8 模板：
  0x10078F2C=`E8 14 7F 05 00`、0x10078DD4=`E8 76 79 05 00`、
  0x10078DEC=`E8 86 5B 01 00`。
- 修改：`patches.rs` 新增 `resolution_tiebreak`、`_thrash_resolution_tiebreak`
  global_asm 与 `apply_resolution_tiebreak()`（三处 E8 patch，校验 expected
  字节）；`lib.rs::about`（x86）调用。helper 使用我方 descriptor 模式表校验
  mode index 并写回相同结果。
- 预期：游戏在 reset/load/startup 三处按保存的 width/bpp 恢复 `0x7C3D20+1`
  mode index；与零售 `sub_10001420` 一致；若表项不匹配则保持原查找结果。
- 验证：`cargo check --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib`
  通过；64-bit check/测试保持通过；未运行游戏。

## 2.16 Batch 15：Perspective/Lens Flare 解锁 hook（已审，2026-12-17）

补齐 0x1001B3C0 的 6 字节 call 重定向：

- 零售 sub_1001B3C0 把 0x4962E1 的 6 字节
  `80 48 08 01 83 3D` 改成 `E8 rel32 90`，目标 sub_10018180；
- sub_10018180（IDA 汇编/反编译确认）在游戏函数 0x496260 的栈帧中：
  - 用 `[EBP-8]` 作为 a1，调用游戏选项查找函数 0x47EE80（EAX=对象，
    EDX=字符串指针）分别查 `0x597549`、`0x597555`（Perspective 与
    Perspective-Cascade 选项），若返回非空则清除 `[obj+8]` 的 bit0
    （disabled）；
  - 恢复 ECX/EDX/EAX/ESI/EDI，执行被覆盖的
    `cmp dword ptr [0x8287D4], 0`（FogSupport），再跳到 0x4962EC 继续。

### Fix-019 Perspective/Lens Flare 解锁（F55 完成）

- 修改：`patches.rs` 新增 `_thrash_perspective_unlock_hook` global_asm，
  按上述寄存器/调用/比较/跳转顺序实现；`apply_perspective_unlock()`
  校验 0x4962E1 的 6 字节并写入 `E8 rel32 90`；`about`（x86）调用。
- 预期：游戏选项 `GRAPH_PERSP`/`GRAPH_PERSP_CASCADE` 的 disabled 位被清除，
  Perspective 与 Lens Flare 控制项独立可用；FogSupport 分支沿用原逻辑。
- 验证：i686 与 x86_64 `cargo check` 通过；Rust 单测保持通过；未运行游戏。

## 2.17 Batch 16：相机/投影/FOV hook 与 triple-buffer 重建联动（已审，2026-12-17）

本批阅读了零售相机投影补丁簇：
`0x100068D0`（Race FOV after camera setup）、`0x10006B80`（恢复原始
projection）、`0x10006C30`（camera slot 类型检测）、`0x10006CD0`
（CACHE_POST 日志）、`0x10006DD0`（CAMERA_PROJECTION 日志）、
`0x10006F40`（lens projection 归一化）、`0x100070A0`
（PROJECTION_POST 日志）、`0x10007260`（Race camera lens 缩放）、
`0x100074A0`（lens 恢复）、`0x10007530`（Universal race projection FOV）。

### 2.17.1 零售相机/投影 hook 语义

- `0x100068D0`：当 race widescreen 激活（`byte_110984B6`、`sub_10004420()`）
  时，按逻辑宽高比计算 `delta=(w*3)/(h*4)-1`，缩放
  `MEMORY[0x5B0950/5B0954]` 投影 X/Y 为
  `1+(clamp(-90/delta,0,200)/100)*delta` / `1.0`，保存原值并于退出时由
  `0x10006B80` 恢复；日志 `[DISPLAY] Race FOV after camera setup ...`。
- `0x10006C30`：race 状态下检查 camera slot 对象类型是否为 8，设置
  `dword_110B384C` 供 `0x10006CD0` 输出 CACHE_POST 日志。
- `0x10006CD0`/`0x10006DD0`/`0x100070A0`：level>=2 诊断日志
  `CACHE_POST`/`CAMERA_PROJECTION`/`PROJECTION_POST`（caller/mode/slot/
  primary/override/type/lens 等）。
- `0x10006F40`：lens 对象存在且投影有效时，把 `MEMORY[0x5B0950]` 的
  符号/幅值归一化为 ±`abs(MEMORY[0x5B0954])`（日志
  `[DISPLAY] Lens projection normalized ...`）。
- `0x10007260`：按 `clamp(0.35,1.5, h*4/(w*3))` 计算 race camera lens
  倍率，保存原值 `dword_110CF2FC` 并写入 lens 对象 `+84`；`0x100074A0`
  离开 race 时恢复；日志 `[DISPLAY] Race camera lens ...`。
- `0x10007530`：race 宽屏且宽高比 >4:3 时，按 `0x7C3D5C` 选项将 FOV
  90/105 减 15，限制在 30..140，调用 0x100659D0/0x10064420/0x10063E20
  调整投影并日志 `[DISPLAY] Universal race projection FOV ...`。
- 这些 hook 由 0x1001B4A0 安装，受 Widescreen/RaceWidescreen 状态
  （`byte_11098281` 等）门控。

### 2.17.2 我方对照与新增修复

我方目前没有 race camera/FOV/lens hook、没有
`0x5B0950/0x5B0954` 投影缩放/恢复、没有 Race camera lens 与 Universal FOV
调整（F82）。这需要与 Widescreen/RaceWidescreen 模式状态（F51/F72）一起移植。

本轮同时完成 **Fix-020**：
- `nfs4-gfx` 新增 `triple_buffer_active()` 与
  `Renderer::request_swapchain_recreate()`；
- `about`/`setvideomode` 检测游戏全局 `0x7C3D54` 导致的 triple 状态变化，
  请求在下一次 `end_frame` 重建 swapchain；重建仍按 Fix-009 公式。

#### F82 Race camera/FOV/lens hooks 缺失（高，未修）

见 §2.17.1。宽屏 race 下相机投影/FOV/镜头倍率与零售不同。

#### Fix-020 triple-buffer 变更联动 swapchain 重建

- 证据：`0x10020D20` 开头 `sub_10017AC0` 更新 `byte_1008C5DD`，
  `0x100249E0` 在下一个 mode boundary 用其计算 minImageCount；
  我方此前仅更新静态量。
- 修改：`triple_buffer_active` + `request_swapchain_recreate`；
  about/setvideomode 检测变化并请求重建。
- 验证：64-bit/i686 `cargo check` 与既有单测通过；未运行游戏。

## 2.18 Batch 17：HUD 4:3 reflow 与 race viewport（已审，2026-12-17）

本批阅读了 retail 的 HUD 缩放/重排与 race 视图簇：
`0x10004490`/`0x10004570`（游戏浮点常量签名校验）、
`0x10004720`/`0x100047E0`（Tach needle）、`0x10004B30`（Speedometer）、
`0x10004DB0`（Event text）、`0x10004F30`（HUD 全局 4:3 reflow）、
`0x1002A930`（Race viewport/HUD area/race layer）。

### 2.18.1 零售 HUD 重排机制

- `0x10004570`：读取游戏浮点常量 `0x599953/0x599997/0x59999B`
  （期望 0.0015625 / 21.333334 / 4.0 等），用于确认 HUD 原生数据未被修改；
  `0x10004490` 做带容差的签名比较。
- `0x100047E0`（Tach needle）：以传入 scale 和游戏 Tach 原生常量计算新的
  innerW/length/needleW，经 `0x10004720`（VirtualProtect 写
  `0x599953/0x599997/0x59999B`）写回；保存原值到 driver 全局并日志
  `[HUD][TACH_4X3]`；保存/恢复由 `0x10004F30` 的非宽屏分支负责。
- `0x10004B30`（Speedometer）：校验游戏 `0x5998CB` 原生表盘宽度
  （期望 0.0015625）与指令签名 `0x4D3458`，按 scale 缩放并写回
  `0x5998CB`；失败日志 `[HUD][SPEEDOMETER] ...`。
- `0x10004DB0`（Event text）：读取 `0x59F8D6` 的原生 auto-text scale，
  保存到 `dword_110D7B90`，按逻辑分辨率和 scale 写回；日志
  `[HUD][EVENT_TEXT_4X3]`。
- `0x10004F30`（HUD 全局 reflow）：
  - 仅当 `byte_11098331`（=Widescreen=1）且
    `3*w > 4*h` 时，计算 `scale = h*4/(w*3)`；
  - 依次调用 `0x100047E0`（Tach）、`0x10004B30`（Speedometer）、
    `0x10004DB0`（Event text），并缩放游戏常量 `0x7CB084/0x7CB088`
    以及 0x7CB0BC 起的字体度量数组（按 0.33/0.67 中心权重重排）；
  - 日志 `[HUD][FONT_4X3] logical=... scale=...` 与
    `[HUD][4X3_REFLOW] ... xUnit=...`；宽高比恢复/关闭时执行反向恢复；
  - 需要逐字节 signature 校验（0x4D3458 等）防止改动非目标 exe。
- `0x1002A930`（Race viewport）：
  - 当 `byte_11095B26`（RaceWidescreen）或 `byte_11095ACF` 活跃时，
    `byte_11095B24=1`，通过 `0x10029A90`/`0x100299E0` 计算 HUD area；
  - 若宽高比 >4:3、且 split race-overlay 资源/描述符齐全，
    调 `0x1002F550` 判定并切换 `byte_110CF76E`/render pass，
    用 `0x10029E80(2)` 走分屏 overlay；否则用 `0x10029DA0` 直接设置
    HUD viewport；
  - 日志 `[DISPLAY][RACE_VIEWPORT] request=HUD frame=%u`、
    `[DISPLAY] RaceLayer=split/direct ...`、
    `[DISPLAY] Race HUD vertex-fit ...`。

### 2.18.2 我方对照

我方 `nfs4-gfx` 使用 `fit_rect` 按逻辑画布绘制 HUD，**不修改游戏 HUD
常量/字体表**，也没有 split race-overlay layer（`0x1002F550`、`0x1002A930`、
`0x10029E80`）；`about` 也不执行 `0x10004F30` 的 4:3 reflow。
因此：

#### F83 HUD 4:3 reflow / race viewport 未实现（高，未修）

零售在 Widescreen=1 且 16:9 下会重排 Tach/Speedometer/Event text/Font
常量，并在宽屏 race 中切换 split HUD layer/viewport；我方当前通过 renderer
逻辑视口适配，游戏内 HUD 仍按原始 4:3 数据布局，可能与零售的 HUD 位置/
尺寸不同。相关逻辑依赖 0x1002F550 split overlay、0x10029A90/299E0 HUD
area、以及大量 `byte_11098331`/`byte_11095B26` 状态；未在未完整理解
状态机前做试错式修改。

#### F84 HUD/字体常量签名校验缺失（中，未修）

零售每次应用 HUD reflow 前用 `0x10004570`/`0x10004580` 校验游戏常量
（0.0015625/21.333334/4.0 等）及 0x4D3458 指令签名，失败则跳过并报
`[HUD][TACH] Native needle signature mismatch`；我方无对应 hook/校验。

### Batch 17 修复记录

本轮未修改运行时代码；仅登记 HUD/视图证据与差异。

## 2.19 Batch 18：Perspective texture correction 双 UV 路径（已审，2026-12-17）

本批完成了 F71 的 Perspective 配置/UV 部分：

- 零售 `0x100179D0` 在 pageflip 中读取游戏全局 `MEMORY[0x7C3D58]`，
  写入 `byte_1008BB08`/`byte_1008BB59`，变化时调用 `0x100362A0` flush；
- `0x10034C30` 把 `byte_1008BB59` 编码为 fragment flags bit2；
- 零售 fragment shader 按 bit2 选择透视 UV（`fragUvRhw.xy/fragUvRhw.z`）
  或 affine UV（`fragUv`）。

我方修复 **Fix-021**：
- `crates/nfs4-gfx/shaders/thrash.wgsl`：
  - 新增 `@location(4) @interpolate(linear) uv_linear`，顶点阶段同时输出
    原始 UV 与屏幕空间线性 UV；
  - fragment 阶段按 `flags & 4` 选择透视 UV 或 affine UV（`select`）；
- `renderer.rs`：
  - 默认 flags 从 2 改为 6（保留 bit1 alpha test，默认打开 bit2 perspective，
    与原硬件透视行为一致）；
  - 新增 `set_perspective_correction(bool)` 切换 bit2；
- `gpu.rs::ensure_frame`：x86 下通过 `patches::game_global_u32(0x7C3D58)`
  读取游戏 Perspective 配置，在帧边界更新 renderer bit2（非 x86 host 保持
  默认 perspective）。

#### F71 Perspective 配置与 flags bit2（部分修复）

Perspective=0/1 现在能切换到 affine/透视 UV，且轮询来源与零售一致。
仍遗留：我方 flags 其他位与零售 bit0(state706)/bit3(state6==2)/bit4/bit5 的
编码差异、顶点 ABI（我方 32B + w=1/rhw，零售 40B 展开 + gl_Position.w=1）
以及 z clamp/rhw 分流等 Batch 3 差异。

### Batch 18 修复记录

#### Fix-021 Perspective 双 UV 路径

- 证据：0x100179D0（读 0x7C3D58 写 byte_1008BB59）、0x10034C30 flags bit2、
  零售 shader 的透视/affine UV 选择。
- 修改：shader 双 UV 插值 + renderer flags bit2 接口 + gpu 帧边界轮询。
- 验证：`cargo test -p nfs4-gfx --lib` 9 passed（shader 构建通过）；
  i686 `cargo check` 通过；未运行游戏。

## 2.20 Batch 19：FPS 限制/前端 64Hz pacer/时基遥测（已审，2026-12-17）

本批阅读了 `0x10004010`（pacer 初始化）、`0x10004190`（FPS 热键）、
`0x10007A00`（mode1/menu pacing 门控）、`0x10007A70`（64Hz pacer 等待）、
`0x10007D00`（FPSLimit pacer）、`0x10003960`（cadence boundary）、
`0x10003620`（NFS4_PACING 遥测）、`0x10007740`（phase gate）、
`0x100078C0`（phase wait）及 `0x1001FFB0` pageflip 调用顺序。

### 2.20.1 零售逻辑

- **pacer 初始化 `0x10004010`**：`FPSLimit!=0` 时创建以 FPSLimit 为间隔的
  limiter；否则 MenuFramePacing（本构建强制 1）决定 64Hz front-end pacer；
  设置 `dword_110D8188 = sub_10007A70`。
- **FPS 热键 `0x10004190`**：仅 `UncappedFPS` 时生效，按 `GetAsyncKeyState`
  在 60/64/73/unlimited 间循环，更新 `dword_110B3844` 并重新初始化 pacer。
- **`0x10007A00`**：返回真需 `byte_1008C5DC`（MenuFramePacing=1）、
  `dword_1008CF64==1`（当前 mode index 为 1）且
  `dword_11098320`/`dword_110990F8`/`dword_110B3894` 三个 pending 标志均为 0。
- **`0x10007A70`**：仅 `dword_110B3844==0 && sub_10007A00() && QPC frequency>0`
  时按 64Hz 预测目标等待；复用 `qword_110CF758`/`byte_110CF760` 保存上一目标，
  5ms 容差内顺延，使用 waitable timer 或 Sleep/pause 等待。
- **`0x10007D00`**：`dword_110B3844!=0` 时按该 FPS 间隔等待；否则若
  `sub_10007A00` 为 0 则清空 waitable timer 状态，并输出 MODE1_PACING 日志。
- **`0x10003960` / `0x10003620` / `0x10007740` / `0x100078C0`**：
  cadence-boundary/phase-gate/遥测逻辑，受 `byte_1109913C`/
  `byte_110B3916`/`byte_110990FE`/`byte_110A516F` 等开关控制；这些开关在
  0x1001B4A0 末尾（本构建）被清零，因此默认不产生实际等待或日志。
- **pageflip 顺序 `0x1001FFB0`**：
  `0x10004190` → `0x10003960` → `0x10017980` → `0x100179D0` →
  `0x10017B90` → `0x10007D00` → `0x1003D590`（submit/present）；
  present 后再清 `dword_11098320`/`dword_110990F8`。

### 2.20.2 我方对照与修复

我方 renderer `end_frame` 末尾按 `set_frame_limit_fps()` 用
`std::thread::sleep` 限速；`about` 设置 `FPSLimit`（Fix-011 后按 cap 读取），
没有：
- `0x10004010` 的 waitable timer 64Hz/MenuFramePacing 初始化与
  `sub_10007A70` 的 mode1 64Hz 预测等待（F58 仍在）；
- FPS 热键 `0x10004190`；
- `0x10003960`/`0x10003620` 的 cadence/遥测（最终构建本来关闭）；
- pageflip 中精确的 0x10007D00 调用顺序（我方在 end_frame 末尾 sleep）。

本轮 **Fix-022**（smooth clock 大间隔分支，Batch 12 遗留 F77 部分）：
- 我方 `smooth_tick_rust` 增加 `big_gap = elapsed > freq/8`：当 QPC gap
  超过 125ms 时允许 `delta < -8` 的预测被接受（仍要求 `delta <= 8`），
  对应零售 `sub_1001A150` 的 `v21` 条件；
- 仍缺 pause/source-gap hold 的完整状态机与 mode1 pacer。

#### F85 Mode1/front-end 64Hz pacer 未移植（高，Batch 20 部分修复）

`0x10007A70`/`0x10007A00` 在 mode==1 且 pending 标志清零时以 64Hz 等待；
我方原只有通用 FPSLimit sleep。Batch 20 已按 mode index==1 + FPSLimit==0 +
非加载阶段近似 64Hz 限速（Fix-023）；仍缺 pending 标志精确语义、
waitable timer/QPC 预测和 FPS 热键。

#### Fix-022 smooth clock 大间隔接受分支

- 证据：`sub_1001A150` 中 `v21` 由
  `sub_10063FE0(qword_11098318,...,8)`（频率/8）比较当前 QPC 与 anchor 得到，
  条件 `(v3-v11 >= -8 || v21) && v3-v11 <= 8`。
- 修改：`patches.rs::smooth_tick_rust` 增加 `big_gap = elapsed > freq/8`，
  接受条件改为 `delta <= 8 && (delta >= -8 || big_gap)`。
- 验证：i686/64-bit `cargo check` 与既有单测通过；未运行游戏。

### Batch 19 修复记录

#### Fix-022 smooth clock 大间隔分支

见上。未修改 pacing/遥测 hook。

## 2.21 Batch 20：mode1/front-end 64Hz pacer 落地（已审，2026-12-17）

基于 §2.20 的 `0x10007A00`/`0x10007A70` 证据，实现 **Fix-023**：

- `nfs4-thrash-driver::gpu` 新增：
  - `FPS_LIMIT_CONFIG`（about 读取的原始 `FPSLimit`）；
  - `MODE_INDEX`（`THRASH_setvideomode` 写入的 mode index）；
  - `effective_frame_limit(fps_limit, mode_index, loading)`：
    `FPSLimit>0` 直接使用 FPSLimit；否则 mode_index==1 且不在加载阶段时 64，
    其他情况 0（≈ `sub_10007A70`/`sub_10007A00` 的 64Hz front-end pacer）；
  - `Gpu::present` 在 `end_frame` 前调用 `nfs4_gfx::set_frame_limit_fps(...)`；
- `lib.rs::about` 写 `gpu::set_fps_limit_config(fps_limit)`；
  `lib.rs::setvideomode` 调用 `gpu::set_mode_index(mode)`。

验证：`cargo test -p nfs4-thrash-driver --lib` 5 passed（新增
`frontend_mode1_pacing_matches_sub_10007a70`）；i686/64-bit check 通过。

### Batch 20 修复记录

#### Fix-023 64Hz front-end pacing 近似
- 证据：0x10007A00/0x10007A70（mode index 1 + FPSLimit=0 + pending(=加载)
  时 64Hz）以及 0x1001B4A0 中 MenuFramePacing 强制 1。
- 预期：FPSLimit=0、菜单 mode1、非加载阶段时 renderer 以 64 FPS 限速；
  FPSLimit 非零时保持原限速；race/其他 mode 不限速。
- 遗留：未读取零售三个 pending 标志（用我方 LOAD_PHASE 近似），
  未实现 waitable timer/QPC 预测与 FPS 热键。

## 2.22 Batch 21：Vulkan 基础资源/清理辅助（已审，2026-12-17）

本批对照了 retail 的 Vulkan 资源辅助：
`0x1002ACA0`（memory type 选择）、`0x1002CA80`（vertex storage 创建）、
`0x1002CC20`/`0x1002CC80`/`0x1002CD50`（vertex storage 选择/扩容）、
`0x1002C9B0`（vertex buffer 销毁）、`0x1002C430`（8 个 upload slot 的
unmap/cmd buffer/fence/buffer/memory 清理）、`0x1002CE70`（sample count
枚举映射）、`0x1002D2F0`（MSAA colour 销毁）、`0x1002D620`（depth 销毁）、
`0x1002D6C0`（render target 销毁）、`0x1002E030`/`0x1002E210`（两个
render pass 创建）、`0x1002DAC0`/`0x1002DD40`（pipeline create info）、
`0x1002E3C0`/`0x1002E470`（semaphore 清除/创建）。

### 2.22.1 对照要点

- **memory type**（`0x1002ACA0`）：`vkGetPhysicalDeviceMemoryProperties` 后
  返回第一个 `(1<<i)&memoryTypeBits && (required & propertyFlags)==required`
  的类型；找不到返回 0。我方 `allocate_memory` 做相同匹配，但找不到返回
  `Err` 而不是回退 type0（更安全，正常设备无影响）。
- **vertex storage**：初始 4,000,000 字节映射缓冲（`0x1002CA80`），
  draw 数接近 99994 时在 `0x1002CD50` 扩容 buffer 并重新绑定；
  我方每帧 32MiB 静态缓冲（无需扩容），差异仅在超大量 draw 的极端情形。
- **sample count**（`0x1002CE70`）：把 2/4/8/16/32/64 原样映射，未知→1；
  我方 `pick_sample_count` 按配置请求与设备 color∩depth mask 选
  8/4/2/1（Fix-014），语义等价于 retail 0x1002CF10 的可支持降级。
- **render pass**（`0x1002E030`/`0x1002E210`）：分别创建带/不带
  depth、resolve、load/store 的 render pass；我方 `create_render_pass`
  固定包含 MSAA colour(attachment2 resolve)、MSAA depth、swapchain resolve，
  对应 retail 的默认 MSAA 路径；无 MSAA 的 `0x1002E210` 简单路径我方未使用。
- **清理**（`0x1002D2F0`/`0x1002D620`/`0x1002D6C0`/`0x1002C430`/`0x1002E3C0`）：
  零售显式销毁 MSAA colour/depth/framebuffer/upload-slot/semaphore；
  我方 Renderer Drop 原先遗漏 MSAA colour image/view/memory、point_sampler
  与 upload_buffer，属于资源泄漏。

### 2.22.2 本轮修复

#### Fix-024 Renderer Drop 资源清理

- 证据：retail 0x1002D2F0（MSAA view/image/memory 销毁）、0x1002D620
  （depth 销毁）、0x1002E3C0（acquire/present semaphore 销毁）、
  0x1002C430（upload slot 清理）。
- 修改：`nfs4-gfx/src/renderer.rs` 的 `Drop` 增加销毁
  `msaa_color_view`/`msaa_color_image`/`msaa_color_memory`、
  `point_sampler` 与 `upload_buffer`（放在 device 销毁之前）。
- 预期：进程退出/重建 renderer 时不再泄漏上述 Vulkan 对象；正常渲染路径
  不受影响。
- 验证：`cargo test -p nfs4-gfx --lib` 9 passed；
  `cargo test -p nfs4-thrash-driver --lib` 5 passed；未运行游戏。

#### F86 memory type 失败回退差异（低）
零售找不到匹配 memory type 时返回 0 并继续尝试分配；我方返回错误并终止
该资源创建。对支持标准 Vulkan 内存类型的设备无影响，保持登记。

#### F87 vertex storage 策略差异（低）
零售 4,000,000 字节初始 + 按需扩容；我方每帧 32MiB 静态 buffer。正常
draw 数下两者行为等价，超出 retail 扩容边界时资源策略不同。

## 2.23 Batch 22：shader/render pass/pipeline 辅助（已审，2026-12-17）

本批对照 `0x10028850`（读取 SPIR-V 文件）、`0x10028A80`
（vkCreateShaderModule）、`0x10028AE0`（D3D blend→VkBlendFactor 映射）、
`0x100280A0`/`0x10027D70`（顶点平面距离/裁剪调整辅助）、
`0x1002DAC0`（带 MSAA/depth/resolve 的 render pass 构造）。

- **shader 读取**：`0x10028850` 用当前模块目录（`sub_10001650` 得到
  vulkan.ini 路径再取目录）拼接 shader 文件名，读取为
  `std::string`/字节数组后交给 `0x10028A80` 创建 shader module；失败时
  返回空数据。我方 `renderer.rs` 通过 `include_bytes!(OUT_DIR/thrash.spv)`
  内嵌编译后的 WGSL/SPIR-V，不依赖外部 shader 文件；这是有意的工程差异，
  功能等价，不修改。
- **blend 映射**：`0x10028AE0` 将内部枚举 0/1/2/4/5/6/7 原样映射为
  VkBlendFactor 枚举，其他值回退 3（ONE_MINUS_SRC_COLOR）。我方
  `create_pipelines` 按四种预设直接给出 SRC_ALPHA/ONE/ONE_MINUS_SRC_ALPHA/
  DST_COLOR 等组合（注释对应零售 preset）；已核对的预设与 retail 一致，
  但未保留通用枚举映射入口。
- **render pass**：`0x1002DAC0` 使用 color format 44、depth format 126、
  sample count `dword_1008BB5C`，构造 MSAA color/depth/resolve attachment；
  与 §2.22 中 `0x1002E030` 对应。我方 `create_render_pass` 同样使用
  MSAA color+depth+resolve，但始终走 MSAA 路径，不使用 `0x1002E210` 的
  非 MSAA 简化 render pass。
- **顶点辅助 0x10027D70/0x100280A0**：按 30-float 顶点步长遍历，计算点到
  平面/视线距离并调整 z/相关分量（最小 clamp 0.000030517578），用于近裁剪/
  顶点修正；我方顶点由游戏 TLVertex 直接输入并走 shader，不包含该 CPU
  预处理 pass（与 Batch 3 顶点 ABI 差异一起登记）。

### Batch 22 修复记录

本轮未修改 shader/render pass 代码；仅记录差异与对照证据。

## 2.24 Batch 23：readrect/screenshot 持久帧拷贝链（已审，2026-12-17）

本批补齐 F50 的 GPU 回读实现链：
`0x1002AE80`（persistent frame image + full staging）、
`0x1002B490`（copy swapchain image → persistent image）、
`0x1002B880`（2x2 兼容采样 copy）、`0x1002B300`/`0x1002AD30`
（staging/persistent 资源销毁）、`0x1002B3E0`（物理/逻辑坐标映射 helper），
以及已有的 `0x10037AB0`/`0x100373C0`。

### 2.24.1 零售持久帧拷贝/回读链

- `0x1002AE80(w,h)`：
  - 检查 WSI `byte_11095A65`（transfer source 支持）与宽高非零；
  - 需要时销毁旧资源，创建 `VK_FORMAT_B8G8R8A8_UNORM`(44) 的 persistent frame
    image `qword_11096788`（usage 含 TRANSFER_SRC/DST），分配/绑定 device
    memory；创建 4*w*h 字节的 full-frame staging buffer 并映射；
  - 日志 `[SCREENSHOT] persistent frame copy ready surface=%ux%u bytes=%llu.`；
  - 尺寸/溢出/失败分别记录 `[SCREENSHOT] frame-copy size overflow`、
    `failed to create persistent frame image`、`failed to create full-frame
    staging buffer`、`failed to allocate mapped full-frame staging memory`。
- `0x1002B490`：当 `byte_11095B6D`（load-slide/静帧拷贝请求）置位且 persistent
  image/staging 有效时，对当前 acquired swapchain image 做
  pipeline barrier（TRANSFER_DST_OPTIMAL）、`vkCmdCopyImage` 到 persistent
  image、再 barrier 到 shader read/通用布局，置 `byte_11095A9F=1`；
  这条路径同时服务 load slide 的静帧背景保留。
- `0x1002B880`（2x2 兼容 readrect）：从 persistent image 取 2x2 区域，
  构造最多 4 个 image copy 矩形拷贝到 2x2 staging（`qword_110971B0`），
  带 staging buffer/fence/pending 状态；矩形非法日志
  `[READRECT] invalid capture rectangle ...`。
- `0x1002B300`：销毁 2x2 staging（unmap/destroy buffer/free memory），
  清 `byte_11095B6C/3F6E/7C/ABE`、`xmmword_11097118`；
  `0x1002AD30`：销毁 persistent frame image + full-frame staging。
- `0x100373C0`：等待 prior-frame fence、重置/录制命令 buffer、
  `vkCmdCopyImageToBuffer(persistent image -> full-frame staging)`、
  submit、queueWaitIdle，再按 video depth 32/24/16/15 转换到调用方缓冲。
- 我方当前只实现 CPU shadow 的 `readrect`（且 GPU 模式下 shadow 不含绘制结果）
  和 renderer 内部的 freeze/capture 拷贝；没有零售的 persistent frame image、
  full-frame staging、2x2 staging 与 `0x10037AB0`/`0x100373C0` 同步回读链。

#### F50 readrect/screenshot GPU 回读（高，证据已补全，仍未实现）

见 §2.24.1。实现需要在 renderer 中增加 persistent frame copy image+
full-frame staging+2x2 staging，并在 load-slide/readrect 请求时执行
swapchain→persistent→staging 同步拷贝；还要处理页面切换、尺寸变化和视频
深度转换。在未完整移植前不改变 `readrect` 的 CPU shadow 行为。

### Batch 23 修复记录

本轮未修改运行时代码；登记 F50 的完整实现链与资源生命周期证据。

## 2.25 Batch 24：Widescreen 状态模型校正（已审，2026-12-17）

本批重新核对 `0x100042B0`、`0x10020D20`（setvideomode 的 widescreen 分支）、
`0x10004420` 以及所有 `byte_11098281`/`byte_11098331`/`dword_110CF2F4`/
`byte_11095B26` 的引用后，校正此前文档中的状态解释：

- `0x100042B0` 只执行一次，读 `[Display] Widescreen`（默认 1），
  同时写 `byte_11098281 = Widescreen` 和 `byte_11098331 = Widescreen`；
  **本构建中两者永远相等**（没有其他写入点）。
  日志 `[DISPLAY] RaceWidescreenMode=2 (native logical resolution with race
  HUD/input scaling)` 即 Widescreen=1；不存在“legacy 4:3 Hor+”运行时路径
  （那是两者不相等时才会走的分支）。
- `0x10020D20`：
  - `v7 = byte_11098331 && w!=0 && h!=0 && 3*w > 4*h`；
  - `v8 = mode in {2,4,20}`；
  - Widescreen=1 且 (`v8 || v7`) 时 `dword_110CF2F4 = 1`；
  - `byte_11095B26 = Widescreen && (byte_11098331==0) && v8`，在本构建恒 0；
  - `byte_11095ACF = sub_10004420()`，其中
    `sub_10004420 = byte_11098331 && dword_110CF2F4 && 3*logicalW > 4*logicalH`。
- 因此：
  - **native race widescreen** 条件（`sub_10004420()`）是
    `Widescreen && raceFlag && 3*logicalW > 4*logicalH`；
  - 输入链中 `byte_11098281 && byte_11098331==0 && dword_110CF2F4` 的
    “legacy”分支在本构建恒为假；实际生效的是第二项 `sub_10004420()`；
  - HUD 4:3 reflow（0x10004F30）在本构建由 **Widescreen=1 且 16:9** 触发；
  - `0x100057C0` 的 legacy 日志/映射、`0x10006230`/`0x100065B0` legacy
    分支、0x10019E40/0x1001A8C0/0x1001AA00 的一部分 legacy 门控在此构建
    不会生效（除非 Widescreen=0，此时整个 widescreen 功能关闭）。

我方 `about` 只把 Widescreen 用于 3 个静态补丁门控；没有维护
`byte_11098281/byte_11098331/dword_110CF2F4` 状态，`race_mouse_mapping()`
恒 false，因此 native race 输入缩放/legacy 路径均未接通（F57/F88）。

#### F88 Widescreen 状态未建模（高，未修）

我方未跟踪 Widescreen/raceFlag/logical size 状态，导致输入映射、HUD reflow、
相机 FOV、窗口/swapchain 状态均无法按零售 native race widescreen 条件启用。
在未完整移植输入缩放的 native 分支前，没有把 `race_mouse_mapping()` 直接改为
Widescreen 判定（避免引入错误的 4:3 content-rect 缩放）。

### Batch 24 修复记录

本轮修正审计文档中的 widescreen 状态语义，未修改运行时代码。

## 2.26 Batch 25：车辆/相机局部插值 hook 簇（已审，2026-12-17）

本批阅读了 retail 在 UncappedFPS 模式下安装的 render-pose 插值钩子：
`0x10015BE0`（总闸门）、`0x10015C50`（渲染 pose 计算/缓存）、
`0x10016030`/`0x10016160`（3x3 矩阵拷贝与游戏调用包装）、
`0x10016180`/`0x10016290`（对象→HMODULE 查找）、
`0x100163D0`/`0x100163F0`（跳回游戏 0x50CC62/0x50CDC8 的 stub）、
`0x10016420`/`0x10016450`/`0x100164E0`（对象槽映射、pose 状态、ring 更新）、
`0x10016670`（0x258×184 姿态历史环）、`0x100169B0`（按阈值插值 pose）、
`0x10016B80`/`0x10016BA0`（包装原游戏函数）、`0x10016BF0`（1024 项 pose
缓存更新）、`0x10016D90`（按返回地址记录 52 字节条目）、`0x10016F20`
（历史/时间查找辅助）、`0x100171D0`（pose 辅助）、
`0x10017280`/`0x100172A0`（调用 pose 更新后转原游戏函数）、
`0x100172C0`/`0x100173D0`（缓存 0x13C 字节并跳回 0x509BE0）、
`0x10017400`（从对象/缓存取渲染 pose）、`0x10017620`/`0x100176C0`
（FXSAVE/FNINIT 保护下替换 pose 并调用原 dword_110CF304）、
`0x10017710`/`0x100177E0`/`0x10017960`（pose 差值计算、缓存应用并跳回
0x50DFB1）、`0x10017980`（SEH 辅助）。

### 2.26.1 机制要点

- **总闸门 `0x10015BE0`**：要求 `byte_110A5147`（车辆局部插值）、
  `byte_110990E6`（SimulationTiming）、`byte_110A5178`
  （CentralRenderPoseSampling）、`qword_110B3878>0`、游戏状态标志
  `byte_10094488`/`byte_100944AC`、`dword_10094490 != 23` 且
  `qword_10094498 == qword_110B3878`。
- **渲染 pose 缓存 `0x10015C50`**：以模块（HMODULE）+ 游戏时钟为键，
  在 3448 字节槽中保存对象变换/前帧姿态，并用 0x10009820/0x10010330/
  0x100153A0 等计算当前和上一 tick 的矩阵。
- **对象/历史**：`0x10016670` 为最多 0x258 个对象各维护 8 槽历史（184 字节）；
  `0x100169B0` 用 0x10010150 在历史区间插值 3D 位置；`0x10016D90` 会在
  特定游戏返回地址（0x8AE...）记录 52 字节条目到 1024 项环。
- **Hook 形态**：大量函数是保存 EFLAGS 后调用插值 helper、再调用原游戏
  函数（如 dword_1008F918、dword_1008CF68、dword_1008F118、dword_10094484、
  dword_110CF304），或直接 `JUMPOUT` 回游戏 continuation
  （0x50CC62/0x50CDC8/0x509BE0/0x50DFB1/0x4F02B0）；因此依赖游戏 EBP
  调用帧和返回地址，不能简单替换为 Rust 普通函数。
- 这些 hook 与 `CameraInterpolation`/`VehicleInterpolation`/
  `CoherentRenderInterpolation`/`VehicleRenderLocalInterpolation`/
  `VehicleDrawContextInterpolation` 配置键相关；本构建多数键值由
  UncappedFPS 最终覆盖（见 §2.7.3）。

### 2.26.2 我方对照

我方没有上述车辆/相机局部插值 hook，也未读取对应配置键；UncappedFPS 下
只有 smooth clock、simulation timing 的少量 hook（F77/F78）和 FPS 限速。
因此在 uncapped 渲染时，游戏侧的车辆/相机 render pose 不会被插值到显示帧
时间，视觉上会出现 tick 对齐的抖动/步进（F89）。

#### F89 Vehicle/Camera render-pose interpolation hook 缺失（高，未修）

见 §2.26.1。需要按零售 EBP/返回地址/原函数调用约定逐点移植，且必须先
理解 0x10015BE0 状态机与 pose 历史/缓存生命周期，不能在未验证前试参数。

### Batch 25 修复记录

本轮未修改运行时代码；补充 F89 及该簇 20 余个函数的源码证据。

## 2.27 Batch 26：运行时支持函数重分类（已审，2026-12-17）

本批把核心地址段 0x10022420..0x100267F0 中确认属于 MSVC STL
vector/string/allocator 的实现，以及 0x10026860..0x100272FF 的
iostream/locale/string 支撑代码，从 `core_driver` 重分类为
`driver_support`：

- 依据一：IDA 字符串证据直接包含 `bad array new length`、
  `iostream stream error`、`bad locale name`、`ios_base::badbit set`、
  `string too long` 等 C++ 运行库/标准库消息；
- 依据二：调用图集中在 `0x100450AE/0x10046A1B/0x10046A7E/0x100470C0/
  0x1004E3B9` 等 C++ runtime/容器辅助，而不是 THRASH ABI 或 Vulkan API；
- 依据三：0x10025A30/0x10025B10/0x100261E0/0x100262D0/0x100263C0/
  0x100266C0/0x100267F0 是 surface format/present mode 列表的 vector
  append/reserve/scan 辅助；驱动决策逻辑仍在 0x100249E0/0x10025D80 等
  core 函数中，已单独审计。

结果（生成器输出，函数附录同步刷新）：
- core_driver 508 → **455**（记录 455，待深入 **0**）；
- driver_support 85 → **138**；
- cpp_runtime 48、crt 863、cleanup 21 不变；总数 1525。

此重分类不把未审计的驱动逻辑标成已完成：被移动的函数都是标准库/容器
支撑，其调用者（surface 列表/format 查询/`itoa` 字符串等）的行为仍按
driver_support 随调用者审计。

## 2.28 Batch 27：窗口/监视器/独占全屏/present timing 辅助（已审，2026-12-17）

本批阅读了 retail 窗口与呈现时序辅助：
`0x100226F0`/`0x100227F0`（QPC 频率缓存）、`0x10022840`/`0x10022900`
（present timing 状态初始化）、`0x100229E0`（query past present timing）、
`0x10023110`（监视器枚举报回调）、`0x10023200`/`0x10023270`/
`0x100232A0`（监视器有效性/选择/工作区）、`0x10023710`
（vkGetPhysicalDeviceSurfaceCapabilities2KHR 查询独占全屏支持）、
`0x100259F0`（按进程 PID 查找可见窗口）、`0x10025D80`
（VK_EXT_full_screen_exclusive acquire/release 的 release 日志）。

### 2.28.1 零售机制

- `0x100226F0`/`0x100227F0`：分别懒加载 QPC 频率到 `xmmword_10094530` /
  `xmmword_100944F8`（返回是否可用）。
- `0x10022840`/`0x10022900`：初始化 present-timing 统计结构（采样计数、
  最小/最大/平均间隔、窗口时间戳等），并保存传入的 QPC 频率。
- `0x100229E0`：通过 `dword_110D7DC0`（VK_EXT/NV present timing 查询函数
  指针）查询 past timing 数据：先取 count，分配 40*count 字节数组，再取
  数据；统计 present 完成时间与间隔；失败日志
  `[PRESENT_TIMING] past timing count/data query failed`。
- `0x10023110`：EnumDisplayMonitors 回调；读取监视器名称末尾十进制编号，
  与配置的 monitor index 比较，匹配则保存 HMONITOR 并停止枚举。
- `0x10023200`/`0x10023270`/`0x100232A0`：检查已选 hMonitor 是否仍有效，
  无效时 `MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)`，并取
  `mi.rcMonitor`，失败用 `GetSystemMetrics(SM_CXSCREEN/SM_CYSCREEN)`。
- `0x10023710`：在 `byte_110B3B6C`、surface、hwnd 有效时通过
  `vkGetPhysicalDeviceSurfaceCapabilities2KHR` 查询
  VK_EXT_full_screen_exclusive 的 `VkSurfaceFullScreenExclusiveWin32InfoEXT`
  与 `VkSurfaceFullScreenExclusiveInfoEXT`，检查 Win32 支持；
  日志 `[WINDOW] exclusive surface query result=%d supported=%u.`。
- `0x100259F0`：EnumWindows 回调，找当前进程 PID 下第一个可见窗口（用于
  在无外部传入 HWND 时定位游戏窗口）。
- `0x10025D80`：若 `byte_110CF70F` 表示独占全屏仍持有，则调用
  `dword_110D7DBC`（vkReleaseFullScreenExclusiveModeEXT），日志
  `[WINDOW] exclusive release result=%d.`，并清标志。

### 2.28.2 我方对照

我方 renderer 只用 `vkGetPhysicalDeviceSurfaceCapabilitiesKHR`（没有
`Capabilities2KHR` / full-screen-exclusive 扩展），窗口由 host 创建并通过
`window(hwnd)` 传入，不做 PID 枚举、不选择/校验监视器，也未查询 present
timing 扩展；独占全屏/WindowMode/FSE 仍未实现（F51/F52）。
`gpu.rs::window` 只在首次 ensure 时捕获 HWND，后续 HWND 改变不重建
surface/swapchain（F52）。

#### F90 Present timing 与独占全屏查询辅助缺失（中，未修）

零售通过 `VK_EXT/NV present timing` 统计真实呈现间隔（日志
`[PRESENT_TIMING]`）、通过 `VK_EXT_full_screen_exclusive` 查询/释放独占
全屏；我方无这两类扩展查询。它们不影响默认 windowed/mailbox 路径的帧
正确性，但影响遥测与 FSE 行为（F51/F52）。

### Batch 27 修复记录

本轮未修改运行时代码；补充窗口/FSE/present timing 的源码证据。

## 2.29 Batch 28：race overlay/viewport 渲染链与 camera/lens-flare 包装（已审，2026-12-17）

本批补齐了 race HUD overlay、camera hook 包装与 lens-flare 探针函数：
`0x10017DD0`/`0x10017EBA`/`0x10017F40`（lens flare native input/packet
探针）、`0x10019C30`/`0x10019CC0`/`0x10019D50`/`0x10019DA0`/
`0x10019E00`/`0x10019E20`（camera/transition/FOV 包装）、
`0x100298D0`（aspect-fit rect 计算）、`0x100299A0`（Logical>4:3 判定）、
`0x10028530`（60 字节 push constant 去重与提交）、`0x1002A1F0`（HUD quad
draw）、`0x1002A860`（race world viewport 请求）、`0x1002D790`（race
overlay layer image 创建）、`0x10033890`（切换 render layer）、
`0x100360F0`（顶点包围盒/距离计算）、`0x10036EC0`（顶点槽处理与
`0x100280A0` 调用）、`0x10038E50`（overlay render pass 切换）。

### 2.29.1 关键行为

- **Lens flare 探针**：
  - `0x10017DD0` 在 level>=2 且探针计数<0x18 时调用 `0x10017EBA`；
  - `0x10017EBA` 记录 `[LENS_FLARE][NATIVE_INPUT %u/24] radius/rhw/scale/
    center/projection/bits` 并跳回 0x10017F22；
  - `0x10017F40` 记录 `[LENS_FLARE][NATIVE_PACKET %u/48]` 的 packet/type/
    tex/v1..v4 或 no packet（compositeColor/trackColor）。
- **Camera 包装**：
  - `0x10019D50`：`byte_110984B6 = sub_10004420()`（race widescreen 状态）；
  - `0x10019DA0`：保存 EFLAGS，调用 0x10006DD0/0x10007260，转
    原游戏函数 `dword_1008F90C`，再调用 0x10006F40/0x100070A0/0x100074A0/
    0x100068D0（lens 归一化、恢复、Race FOV 缩放）；依赖游戏 EBP/返回地址；
  - `0x10019E00`：调用 0x10007530 后 JUMPOUT 0x539E60；
  - `0x10019E20`：调用 0x10006C30，转原函数 dword_110CF2F8，再调
    0x10006CD0；
  - `0x10019C30`：调用 0x10018DA0(MEMORY[0x828FE8])（camera transition）；
  - `0x10019CC0`：mode index==1 且 MEMORY[0x828FE8]==0 时清
    dword_110B3894 并置 dword_11098320，与 front-end pacing 门控关联。
- **Race HUD/overlay 链**：
  - `0x100299A0` 判定 logical `3*W > 4*H`；`0x100298D0` 按目标/屏幕宽高比
    计算 aspect-fit 矩形；
  - `0x10028530` 对 60 字节 push constant 做缓存比较，变化时
    vkCmdPushConstants（offset 17）；
  - `0x1002A1F0` 绑定 descriptor+push constants 后 draw 6 顶点（HUD quad）；
  - `0x1002A860`：当 race/flags 激活时结束当前 render pass（0x100362A0），
    记录 `[DISPLAY][RACE_VIEWPORT] request=WORLD frame=%u`，并通过
    `0x10029BB0`/`0x10029DA0` 设置 world viewport；
  - `0x1002D790`：按 logical/render size 创建 race overlay layer image，
    失败日志 `[RACE_OVERLAY] failed to create layer image %ux%u`；
  - `0x10033890`：切换当前 viewport/layer（dword_1008BD0C），必要时
    0x100362A0 flush；
  - `0x100360F0`：按最多 16 个点计算包围盒/范围；
  - `0x10036EC0`：复制/更新顶点槽并在有旧/新顶点时调用 0x100280A0；
  - `0x10038E50`：根据 `byte_110CF76E`/`byte_110D7DAE` 结束/重启 render
    pass，并调用 0x10029E80(1/2) 切换 split layer 或 0x10037FD0。

### 2.29.2 我方对照

我方 renderer 只有一个 color render pass 与 32B Rvx 顶点流，没有：
- race overlay layer image/render pass 切换（0x1002D790/0x10038E50/0x10029E80）；
- race world viewport 请求（0x1002A860）、60 字节 HUD push constants
  （0x10028530/0x1002A1F0，我们的 push constant 结构不同）；
- camera wrapper 链（0x10019DA0/0x10019E20 等）与 lens-flare 探针；
- race HUD reflow/FOV 链路（F82/F83）。

新增 **F91 Race overlay / race viewport 渲染链未实现（高，未修）**：
我方当前只用逻辑视口缩放绘制全部顶点，没有零售的 split overlay layer、
world viewport 请求与 overlay render pass 切换；宽屏 race 画面/HUD 分层与
零售不同。它与 F82/F83 共用 Widescreen/race 状态（F88），需一起移植。

### Batch 28 修复记录

本轮未修改运行时代码；补充 race overlay/viewport 与 camera/lens-flare 包装
的源码证据。

## 2.30 Batch 29：剩余时序/输入/资源辅助（已审，2026-12-17）

本批补齐了剩余的小型驱动辅助：

- **输入/状态 hook**：`0x100013B0`/`0x100013E0`（保存 `0x89A338` 状态并按
  特定返回地址写 `byte_110984C0`，转原 0x52F420）、`0x10006520`（0x10006230
  包装）、`0x10006540`（level>=2 时最多 4 次记录
  `[INPUT] Native WM mouse callback observed; race=%u frontend=%u`）。
- **replay/camera trace 遥测**：`0x10001AD0`（`[PERF][NFS4_REPLAY_TIMING]`，
  受 byte_1109913C 等门控）、`0x10001FB0`（状态快照/时钟，调用
  0x10001810/0x100018C0/0x10001AD0）、`0x100024E0`/`0x10002500`/`0x10002520`
  （转调 0x10001FB0(1/2/3)）、`0x100025A0`（三维向量距离）、
  `0x100026B0`/`0x10002AB0`（相机 trace 统计，受 byte_110B3916 门控）、
  `0x10002F10`（`[PERF][NFS4_CAMERA_TRACE]`）。
- **QPC/cadence**：`0x10002540`（缓存 QPC frequency 到 qword_110B2900）、
  `0x10003410`（缓存到 qword_110B3998）、`0x100034F0`（清 cadence 统计）、
  `0x100035A0`/`0x10003CF0`/`0x10003DB0`（间隔累计/min/max/查询）、
  `0x10003FB0`（关闭 waitable timer 并清 pacer 状态）。
- **窗口/资源**：`0x1003B120`（设置 dword_1008C110 与 dword_1008BB54，
  范围校验 `a1+32<=0x40`、`a2∈[-32,32]`，越界写错误码 7）；
  `0x10021CC0`/`0x10021CD0`（返回 unk_110D8240 并转 0x1004DF79）；
  `0x10022740`/`0x100273D0`/`0x10027440`/`0x10027500`/`0x10027530`
  （QPC 时间差转换为 ns/us、统计累计与最大间隔、present timing 状态）；
  `0x10027330`/`0x100273A0`/`0x100278D0`/`0x10027CE0`/`0x100281A0`/
  `0x10028470`（descriptor/present timing 记录、初始化和
  vkCmdClearAttachments 清屏）；
  `0x10040920`/`0x100409B0`/`0x10040A70`（descriptor 树节点释放/插入与
  descriptor set 数组分配）。

### 2.30.1 我方对照

- 我方 renderer 每帧 `begin_frame` 时在 render pass 内调用
  `vkCmdClearAttachments`（color0+depth1），对应零售 `0x10028470` 的
  clear-attachment 路径（零售按 clear 请求标志去重，我方每帧在 clear_enabled
  时清屏，语义等价）。
- 我方无 `[PERF]` replay/camera trace/cadence 遥测与 waitable timer pacer
  （QPC 仅用于 smooth clock 和帧限速）；无 `0x1003B120` 的输入/视口范围
  状态。
- descriptor pool/sets 由 renderer 自管理（每帧 MAX_DRAWS_PER_FRAME 固定池），
  没有零售的按需树/数组分配器；`0x10021CC0/21CD0` 为 C++ runtime 包装，
  无对应 THRASH 行为。

#### F92 遥测/输入状态辅助未实现（低，未修）

`0x10001AD0`/`0x10002F10`/`0x100026B0` 等 `[PERF]` 遥测与
`0x100013B0`/`0x10006540` 输入诊断未移植；默认 final 构建多数遥测开关
关闭（见 §2.20），对画面/输入功能影响低，但日志输出不同。

### Batch 29 修复记录

本轮未修改运行时代码；登记上述辅助函数证据与 F92。

## 2.31 Batch 30：Central render pose 采样/记录/重置辅助（已审，2026-12-17）

本批阅读了 uncapped 相机/车辆插值框架中的 central-pose 采样与状态层：
`0x10007FF0`（`[PERF][NFS4_CENTRAL_POSE]` 遥测）、`0x10008E80`
（复制 pose 结构）、`0x10008F30`（门控复位）、`0x10008F80`（类型集合判定）、
`0x10008FB0`（记录当前对象槽）、`0x10009040`（包装原函数并记录对象）、
`0x10009060`（pose 采样登记核心）、`0x100094D0`（按对象/类型/模式查表）、
`0x100095D0`/`0x10009680`（类型/字段查询）、`0x10009770`（写回 pose 结构）、
`0x100098D0`（相机基向量校验）、`0x10009A20`（读取额外标量）、
`0x10009B20`（复制 pose 到目标偏移）、`0x10009BD0`（重置全部插值状态）。

### 2.31.1 机制

- **门控与类型**：`0x10008F30` 将 `byte_110B385C` 置为
  `byte_110990FD && byte_110990E6 && byte_110A5178`（CentralRenderPoseSampling
  相关）；`0x10008F80` 接受类型 1/2/7/24/3..6。
- **pose 结构拷贝**：`0x10008E80` 将对象偏移 +20..+76 的 12 个 float/矩阵
  字段复制到 48 字节 pose 结构（+0/+8/+12/+28/+44）；`0x10009770` 为反向写回。
- **采样登记 `0x10009060`**：
  - 要求 `byte_110B385C`、`byte_1109913E==0`、对象非空、类型<=0x1F、槽<=1；
  - 特殊类型 9 在 `byte_110B3885` 时要求 `dword_110B3A1C[slot]==obj` 并清槽；
  - 用 `0x10008E80` 取 pose，拒绝含 NaN 值；
  - 在 16 项表 `unk_1008C5E0`（stride 152）中按（对象,类型,槽）查找/追加，
    记录对象/类型/槽、pose、时间戳、若干游戏字段（+80/+84 的 float 以 NaN/
    范围检查，类型 1..6/10/22/26/29 读 `0x661968[slot]`，类型 9 读
    `0x660F88[slot]`/`MEMORY[0x65A9D0]`），类型属于 `0x10008F80` 时通过
    `0x10009820` 获取有效 pose 并复制到该条目的 +68 偏移；
  - 第 17 个不同类型时置 `byte_1109913E=1`（进入 fallback/停止记录）。
- **查询/校验**：
  - `0x100094D0`：按（对象、类型、`MEMORY[0x7C4BEC]==1` 时的
    `MEMORY[0x828FEC]&1`）查 16 项表；
  - `0x100095D0`：类型属于 1..9/24 等返回对象 +4 字段；`0x10009680`：更宽
    类型集合（3..9/11..14/16..18/23/24），部分要求 +228 非 0，返回 +8 字段；
  - `0x100098D0`：从 +2364/+2380/+2396/+2400/+2408 读取 12 个 float 与三个
    3D 基向量，验证全部非 NaN 且每向量长度平方在 [0.25,4.0]；
  - `0x10009A20`：读取 +2460/+2464 两个 float 并验证非 NaN；
  - `0x10009B20`：把 48 字节 pose 写入目标对象 +8/+16/+52/+68/+84。
- **重置 `0x10009BD0`**：清零 `unk_1008F920`（0x? 结构）、`unk_110986E0`
  (2048)、`unk_11099140` (49152 = 1024*48)、`unk_110B3B70`
  (110400 = 600*184)、`unk_1008CF70` (8576)、pose 表计数
  `dword_110B3850=0`、`byte_110B385C=0`、`byte_1109913E=0`，以及
  `unk_110A5180` (55168)、`dword_110CEAB0` (2112)、`unk_110CF780`
  (33792)、`byte_10094488` 起 104 字节和一系列插值/时钟全局。
- **遥测 `0x10007FF0`**：仅 `byte_110B3916`/`byte_1109913C` 时工作；查询 QPC、
  调用 0x10002520/0x10003DB0/0x10002F10，按窗口统计并输出
  `[PERF][NFS4_CENTRAL_POSE]`（samples/interpolated/extrapolated/fallback/
  transientMiss/noHistory/alpha/extra/max）。

### 2.31.2 我方对照

我方没有 central pose 采样表、pose 结构校验/查询/写回与插值状态重置；
`nfs4-thrash-driver` 只有 smooth clock，不记录/插值游戏 render pose。
`0x10007FF0` 的遥测也未实现（F92）。

新增 **F93 Central pose 采样/状态层缺失（高，未修）**：这是 F89 车辆/相机
render-pose 插值的数据基础；没有这一层，即使安装后续 hook 也无法得到合法
pose 或按 retail 规则做 fallback/error 处理。

### Batch 30 修复记录

本轮未修改运行时代码；补充 central-pose 采样/状态层的源码证据。

## 2.32 Batch 31：Pose 历史/时间重基/camera 对象选择辅助（已审，2026-12-17）

本批阅读了 central-pose 插值框架的中段：
`0x1000A280`（历史时间戳偏移）、`0x1000A320`（`[PERF][NFS4_CADENCE_REBASE]`
相机/车辆历史重基）、`0x1000A880`（canonical timeline 时间校正）、
`0x1000AA60`/`0x1000ABA0`（8 槽 pose 历史追加、按模块扫描）、
`0x1000ACA0`（历史环回绕检查）、`0x1000B0F0`/`0x1000B120`（SimulationTiming
时间源选择）、`0x1000B150`（时间/速度平滑校正）、`0x1000B540`/`0x1000B690`
（canonical visual timeline epoch）、`0x1000B780`（HMODULE 槽查找）、
`0x1000B7B0`（current object 类型 19 探测）、`0x1000B880`（mode<=1）、
`0x1000B910`/`0x1000C000`（快照/实例状态初始化与校验）、
`0x1000C5D0`（状态复位）、`0x1000C620`（按 mode 初始化模块槽）、
`0x1000C9E0`（取当前对象/类型）、`0x1000CAF0`（清实例历史）、
`0x1000CB50`（推入 8 槽 pose 历史）。

### 2.32.1 机制要点

- **历史环**：`0x1000AA60` 把 pose（12 float）与时间戳加入对象 `+1880/+1984`
  起的 8 槽环（>=8 时移动）；`0x1000ABA0` 遍历 `unk_110CF780` 的 528 个
  HMODULE 槽（每槽 2112 字节），在 `byte_110A5147 && byte_110A5178` 时对有效
  车辆对象调用 0x1000AA60；`0x1000CB50` 向实例 +344/728/1112/1120/1152/
  1160/1192/1584/1592 等字段维护 8 槽 pose/矩阵/标志并做回绕移位。
- **时间重基 `0x1000A320`**：当 `byte_110A517C`（cadence epoch 活跃）且时间
  窗口>0 时，按 QPC/32、QPC/64 计算偏移，调用 `0x1000A280` 平移所有历史
  时间戳并重置 `dword_1008B...` 计数；`0x1000A280` 对对象 +1592 起 8 个
  qword 及 +1824 起若干 qword 加/减时间差。
- **时间源选择**：
  - `0x1000B0F0`：SimulationTiming 且 `qword_110CF778>0` 时返回
    qword_110CF778（否则返回输入时间）；
  - `0x1000B120`：同理返回 qword_110CF710；
  - `0x1000B150`：基于 QPC/频率的指数平滑时间校正（窗口 QPC/4、QPC/8），
    按 ±1/4/8 tick 限制，写入历史状态 qword；`0x1000B540` 处理 canonical
    visual timeline 的 epoch 比较并调用 0x1000B150；`0x1000B690` 有类型 23
    的特殊分支。
  - `0x1000A880`：canonical visual timeline 校正，若时间戳/EPOCH 变化且
    差值在 QPC/4 内则按 QPC/64 累加；否则重置基准。
- **对象/模块槽**：
  - `0x1000B780` 在 528 槽中查找 HMODULE 或返回第一个空槽；
  - `0x1000C620` 按 `MEMORY[0x7C4BEC]`（mode）初始化 2 个模块组的槽位；
  - `0x1000C9E0` 取当前 slot 对象（mode1 时含 `MEMORY[0x828FEC]&1`），
    对象类型<=0x1F，类型 19 时通过 `0x660E88` 二次取对象；
  - `0x1000B7B0` 判断当前对象类型是否为 19；
  - `0x1000B910`/`0x1000C000` 校验/初始化 `unk_1008F920` 快照（首字段/
    时间戳/对象/场景匹配），`0x1000C5D0`/`0x1000CAF0` 清状态。
- 这些函数整体构成 uncapped 模式下 **camera/vehicle pose 历史与时间轴**
  子系统，与 §2.26/§2.31 的 hook/采样层配套。

### 2.32.2 我方对照

我方无上述 pose 历史/cadence 重基/模块槽/canonical timeline 代码，也没有
`[PERF][NFS4_CADENCE_REBASE]` 遥测；UncappedFPS 下无法做 retail 的
time-rebase 与历史插值。继续归入 **F89/F93/F92**，不改变运行时。

### Batch 31 修复记录

本轮未修改运行时代码；补充历史/时间重基与对象选择层的源码证据。

## 2.33 Batch 32：Pose 历史插值/查询/写回与相机钩子包装（已审，2026-12-17）

本批阅读了 central-pose/vehicle 插值框架的后段约 30 个函数：

- **主更新与查询**：`0x1000CF10`（pose 查询/准备）、`0x1000DA90`
  （每帧 pose 更新，调用 replay timing 0x100024E0/2500/2520 与 camera trace
  0x100026B0）、`0x1000EB60`（相机/车辆 pose 插值）、`0x1000F650`
  （type23 车辆快照更新）、`0x10010500`（时间窗口 alpha 计算）、
  `0x10010790`（type4/6 车辆 pose 插值）、`0x10010E00`（车辆 pose 采样）、
  `0x10011130`（type 1/2/7/24 中央 pose 插值）、`0x10011CB0`
  （时间点车辆 pose 查询）、`0x10012640`（主车辆 pose 查询/插值）、
  `0x10012D10`（实例朝向插值）、`0x10014210`（将计算结果写回当前车辆）。
- **时间/基向量/姿态数学**：`0x1000F810`/`0x1000F9C0`（0..1 alpha 计算）、
  `0x1000FAA0`（3D 向量归一化）、`0x1000FB40`（3x3 基向量正交化）、
  `0x1000FD60`（按 alpha 插值 pose/矩阵）、`0x10010740`（tick 间隔：
  默认 QPC/64，VehicleInterpolation 分支 QPC/16 或 QPC/32）、
  `0x100110F0`（实例历史有效性）、`0x10012030`（12-float pose 校验与
  位姿展开）、`0x10012350`（按历史与时间应用 pose）、`0x10012530`
  （插值附加 3D 向量）、`0x10015900`（由基向量构造相机朝向矩阵）。
- **实例/快照/写回**：
  - `0x10011FC0`：在 8 个 `unk_10090200` 实例（每项 532 qword 级）中按时间
    选取，返回 `dword_110CEAB0` 或实例；
  - `0x10013080`：从 `unk_1008F9B0`/`unk_1008CF70` 重建模块实例；
  - `0x10013560`：维护实例 pose/时间历史；
  - `0x10014770`：遍历模块槽，将待写回的 pose 通过 `0x10009B20` 写到对象并
    清标志；
  - `0x10014860`：按模块/时间/对象生成 pose 与时间戳；
  - `0x10014B40`/`0x10015020`：把模块当前 pose 捕获到全局
    `xmmword_11099124`/`qword_11099134`；`0x10014E30` 复位，`0x10014EA0`
    在特定调用地址范围（`a1-5299552 <= 0xF81`）把偏移加到捕获 pose 并返回；
  - `0x10015240`：从模块槽恢复对象 pose 并清槽标志；
  - `0x10015350`：包装原 `dword_110B3994`：先捕获 0x10014B40/0x10015020，
    调用原函数，再 0x10015240/0x10014E30。

### 2.33.1 机制总结

- 该子系统按 QPC/64（或 VehicleInterpolation 下 QPC/16 或 QPC/32）窗口，
  用 `0x10010150` 在两个历史采样之间求插值 alpha，用 `0x1000FD60`/`0x10009B20`
  等以线性/矩阵插值求出显示帧的相机/车辆 pose，并在 0x10014770/0x10015350
  的写回路径把结果应用到游戏对象。
- 多数函数都依赖 `byte_110A5147`（VehicleInterpolation）、`byte_110990E6`
  （SimulationTiming）、`byte_110A5178`（CentralRenderPoseSampling）、
  `byte_110984B4`/`byte_110984B5`（Camera/Vehicle interpolation 子开关）、
  以及 `unk_1008F920`/`unk_1008CF70`/`unk_110B3B70` 等状态表；全部由
  uncapped FPS 配置最终覆盖（见 §2.7.3）。

### 2.33.2 我方对照

我方没有上述任何 pose 查询/插值/写回/捕获包装；UncappedFPS 下只有 smooth
clock、simulation timing 的少量 hook 和 FPS 限速。继续归入 **F89/F93**；
遥测 `[PERF][NFS4_CENTRAL_POSE]`/replay timing 缺失归入 F92。

### Batch 32 修复记录

本轮未修改运行时代码；补充 pose 历史插值/查询/写回链的源码证据。

## 2.34 Batch 33：最后 10 个 core_driver 函数（已审，2026-12-17）

本批补齐函数附录中最后 10 个待深入 core_driver 函数：

- **相机历史中点重基/捕获**：
  - `0x100173F0`：`JUMPOUT(0x44E620)`，纯跳转 thunk；
  - `0x100181D0`：按 `MEMORY[0x7C4BEC]` 的 slot 数遍历 `0x661950` 当前对象，
    若对象类型为 9/19 返回 0，否则 1；
  - `0x10018280`：保存 EFLAGS 后调用原游戏 `MEMORY[0x441A00]`；
  - `0x10018290`：相机/车辆历史中点插入：要求 `byte_110CEAC0==0`、
    `byte_110CEB7C!=0`、历史计数 2..8、当前时间等于最后条目且间隔
    ≤QPC/16；把最后 pose 复制并取 midpoint（时间 + 间隔/2，12 float 取
    前后平均），用 `0x1000FB40` 归一化基向量后插入（满 8 时移动），
    计数+1；
  - `0x100185A0`：门控包装：`byte_11098287`、SimulationTiming、无重入、
    qword_110CF770>0、时间>0、`dword_110D7B84` 变化、游戏状态
    `0x8290A0/0x8290B0`、暂停标志 `MEMORY[0x853B24]==0` 等；设置
    `byte_11098453` 守卫后调用 0x10018290，成功记录 byte_11098454/
    dword_110D7B84；
  - `0x10018740`：保存 EFLAGS 后调用原游戏 `dword_1008CF6C`；
  - `0x10018760`：type4/6 对象的 pose 捕获 hook：`byte_11098280` 打开且
    模块槽有效时，以 `qword_11098308`（缺省 QPC/32）为时间调用
    `0x10010330` 采样 pose，复制对象 0x200 字节到 `unk_11098EE0`、模块
    0xA20 字节到 `unk_110B2E20`，写 pose 字段/指针，再调用 0x10018740
    并通过 0x10008E80 输出 pose；
  - `0x10018990`：相机 pose/alpha 捕获入口：非空 this 检查
    byte_110A5144/1109913F/110A5145；空 this 时在 SimulationTiming 下用
    0x100181D0 判定、0x1000C9E0/0x10008E80 取当前 pose、0x10018280 更新
    游戏侧数据、0x100025A0 统计移动距离；若 byte_110984B5 且历史>=2，
    用 QPC + 0x1000B540 + 0x10010500 计算当前显示时间 pose/alpha，
    保存 byte_110CF2BC、word_110CF2EC/byte_110A5145，并用 0x10002AB0
    更新相机 trace。
- **load-slide 静帧与交换链重建**：
  - `0x1002BD10`：load-slide backdrop copy：当 `byte_110D7DDF`（armed）且
    transfer-dst 支持/单采样时，把 `qword_11095B70` 持久 backdrop image
    通过 barrier + `vkCmdCopyImage`（TRANSFER_DST_OPTIMAL）复制到当前
    acquired swapchain image，记录 COPY_ATTEMPT/COPY_SKIP/COPY/unavailable
    （最多32/16/4 次限流）；要求在 staging/image/image view/当前 image 有效；
  - `0x1002E5E0`：完整的 swapchain/device 资源重建：
    * `vkGetSwapchainImagesKHR` 重建 image list + image views；
    * transfer-source 支持时 0x1002AE80 创建 persistent frame image+staging，
      否则 `[SCREENSHOT] persistent frame copy unavailable`；
    * `0x1002D2F0`/`0x1002D620` 销毁旧 MSAA/depth；
      `0x1002CF10` 重新计算 MSAA sample count；`0x1002D080`/`0x1002D390`
      创建 MSAA color/depth；
    * 创建多条 render pass：`qword_11095A80`（主/backdrop）、
      `0x1002DD40(1,1)`/`(0,0)`（depth/depthless）、`0x1002DAC0(0/1)`
      （loading 两变体）、`0x1002E030(0/1)`（race overlay layer/composite）、
      `0x1002E210`（direct composite）；
    * 为每个 swapchain image 创建各 render pass 的 framebuffer
      （`dword_110971E8/11097228/11097240/1109724C`）；
      single-copy 时创建 persistent framebuffer `dword_11097210`；
    * `0x1002D6C0` 清旧 overlay 资源；`0x1002D790` 创建两层 race overlay
      layer image；失败时 `[RACE_OVERLAY] ... using the native direct HUD
      path`；
    * `0x1002F550`/`0x1002E470` 重建布局/semaphore；最终
      `[VULKAN] Framebuffers with Depth created OK.`。

### 2.34.1 我方对照

- 我方 `Renderer::recreate_swapchain` 只重建 swapchain images/views、
  MSAA color+depth、单一 render pass 的 framebuffers 与 semaphore/fence，
  不重建多套 render pass、persistent backdrop image/staging、race overlay
  layer image 与 2x2 readrect staging；`0x1002BD10`/`0x1002E5E0` 也没有
  对应实现（F50/F91）。
- camera 历史中点插入/hook 捕获/移动统计与 display-time alpha 采样均无
  对应实现（F89/F93）。
- 至此附录中 1,525 个零售函数全部落入：已审/已记录 core_driver 455、
  driver_support 138、cpp_runtime 48、crt 863、cleanup 21；无“仅索引待深入”
  条目。仍未修复的行为差异见差异清单（F45..F93 中未关闭项）。

### Batch 33 修复记录

本轮未修改运行时代码；完成最后 10 个 core_driver 函数的审计归档。

## 2.35 Batch 34：FogSupport 初始化与 FPS 热键状态校正（已审，2026-12-17）

### 2.35.1 FPS 热键在本构建中不可用

重新核对 `0x1001B4A0`：
- `[Performance] FPSCycleHotkey` 只被解析后丢弃（`sub_1004A9BF` 的返回值未
  写入任何变量）；
- `vKey = 0` 固定初始化，`0x10004190` 首行检查 `(vKey-1) <= 0xFE` 失败，
  因此 `[PERF][NFS4_FPS_HOTKEY]` 轮转在本构建永远不会触发。
  §2.20 中“热键在 60/64/73/unlimited 间循环”只描述函数本身；本构建未启用。
- 我方无需实现热键；F58 的剩余差异仅为 pending 标志/等待计时器语义。

### 2.35.2 Fix-025 MEMORY[0x8287D4]=1

- 证据：`0x1001EF50`（THRASH_init）在 `sub_100042B0()` 后紧接着执行
  `MEMORY[0x8287D4] = 1`；`0x496260` 的选项初始化及 `0x1001B3C0` 解锁
  stub 都以该全局判断 FogSupport 路径。
- 修改：`patches.rs` 新增 `set_game_fog_support()`（`game_set_u32(0x8287D4,1)`）；
  `lib.rs::about` 的 x86 初始化块在应用 widescreen/graphics 补丁前调用。
- 预期：FogSupport 全局与零售一致为 1，`0x496260`/Perspective 解锁中的
  `cmp [0x8287D4],0` 分支按 retail 走 Fog 已支持路径。
- 验证：i686 `cargo check` 通过；Rust 测试保持；未运行游戏。

#### F62 初始化顺序/MEMORY[0x8287D4]（部分修复）

全局值已补齐；其余 init 顺序差异（DPI/配置日志/patch 安装次序、MAD 安装
与 renderer 初始化的先后）仍需在完整移植 init 时继续对齐。

## 2.36 Batch 35：Present semaphore 按 swapchain image 数量分配（已审，2026-12-17）

零售 `0x1002E470` 在创建/重建呈现资源时：
- 创建 1 个 acquire semaphore（`qword_11095AE8`）；
- 按 swapchain image 向量长度创建 present semaphores
  （日志 `[VULKAN] presentation semaphores: acquire=1 present=3.`）；
- `0x1002E5E0` 重建 swapchain 时销毁旧 semaphores 并重新创建。

我方此前：
- `render_finished` 始终为 `MAX_FRAMES_IN_FLIGHT`（2）个，按 frame-in-flight
  索引；swapchain 重建或 triple-buffer 改变 image 数量时不重建；
- 当 triple-buffer 从 2 张切到 3 张时，present semaphore 数量与 image 数量
  不一致，且 semaphore 生命周期不随 image 重建。

### Fix-026 present semaphores per swapchain image

- 修改：`nfs4-gfx/src/renderer.rs`
  - 初始化时 `render_finished` 按 `swapchain_images.len().max(1)` 创建；
  - `end_frame` 的 `signal_semaphores` 改为 `render_finished[self.current_image]`；
  - `recreate_swapchain` 中 `device_wait_idle` 后销毁并重建
    `render_finished`，数量与新 swapchain image 数一致。
- 预期：present wait semaphore 始终与 acquired image 一一对应；triple buffer
  变更触发 rebuild 后不会越界/复用未等待的 present semaphore；与零售
  present semaphore 数量模型一致。
- 验证：`cargo test -p nfs4-gfx --lib` 9 passed；
  i686 `cargo check` 通过；未运行游戏。

#### F49 呈现同步/错误处理（部分修复）

Present semaphore 数量/索引已对齐零售；仍缺：
- retail 的 1 个 acquire semaphore + per-image present semaphore 精确模型
  （我方 acquire 仍为 2 个 frame 槽位）；
- 0x1003D590 的 present 结果处理/重建时机与零售完全一致；
- 0x1003D590 的 fence/timeout 日志与错误路径。

### Batch 35 修复记录

#### Fix-026 present semaphore per image

见上。

## 2.37 Batch 36：native race 输入缩放落地（已审，2026-12-17）

### 2.37.1 零售 native 缩放公式确认

`0x10005900` 在成功调用原 `GetDeviceData` 后：
- 仅当 `byte_11098281 != 0` 且 race 标志/或 `sub_10004420()` 时启用；
  本构建 `byte_11098331=Widescreen`，legacy 分支
  `byte_11098281 && byte_11098331==0` 不可达，实际走 native；
- native 分支（`v29 = sub_10004420() != 0`）：
  - 物理矩形直接取全 client/surface（不调用 0x100055F0）；
  - `logicalHeight = dword_1008BB38`（缺省 480）；
  - `scaleX = scaleY = logicalHeight / 480.0`；
  - 分别用 `qword_10095750`（X）与 `qword_10095A40`（Y）保存小数余量，
    当 race 关闭时清 0；
  - 只处理事件偏移 0（X）与 4（Y），值为
    `trunc(delta * scale + frac)`，余量 `v - trunc(v)`。
- legacy 分支才使用 0x100055F0 content rect 与
  `logicalW/physicalW`、`logicalH/physicalH` 比例；`0x10006230`（鼠标绝对
  坐标回调）与 `0x100065B0`（SetCursorPos warp）都只在 legacy/old 条件
  生效，本构建 Widescreen=1 时不安装/不变换。

### 2.37.2 Fix-027 native race DInput 缩放 + Widescreen 状态

- `gpu.rs` 新增 `WIDESCREEN` 静态量与 `set_widescreen(bool)`；
  `race_mouse_mapping()` 由固定 false 改为：
  `WIDESCREEN && modeW != 0 && modeH != 0 && 3*modeW > 4*modeH`
  （等价于本构建 `sub_10004420()` 的 race widescreen 条件）；
- `lib.rs::about` 读取 `[Display] Widescreen` 后调用 `gpu::set_widescreen`；
- `win32.rs::get_device_data_hook`：
  - race 关闭时清零余量并保持原样通过；
  - race 开启时按零售 native 分支以
    `scaleX=scaleY=logicalHeight/480` 缩放 offset 0/4，保留小数余量。
- `set_cursor_pos_hook`/`mouse_callback_hook` 保持 native 模式的原样通过
  （零售在本构建同样不执行 legacy warp / absolute remap）。

预期：Widescreen=1 且逻辑分辨率宽于 4:3 时，DirectInput 相对鼠标事件按
零售 native 比例缩放；frontend/4:3/关闭 Widescreen 时不再缩放；余量在
模式切换时清零。

### 2.37.3 遗留

- 我方仍无条件安装 GetDeviceData hook（零售仅在 0x10005E30 的 race 条件
  成立时安装），但 race 关闭时行为为纯 pass-through，功能等价；是否
  严格延迟安装留待后续。
- legacy 输入/warp/absolute 分支在本零售构建不可达，未实现。

### Batch 36 修复记录

#### Fix-027 native race mouse scaling + Widescreen state

见上。

## 2.38 Batch 37：MAD stream lifecycle guards 移植（已审，2026-12-17）

### 2.38.1 零售证据补齐

通过 IDA 反汇编确认三处注入 guard 的精确行为：
- `sub_1001FD60`（0x52E127）：`[ebp+24]` 为 caller return address，仅
  `4E8E32/4E8E62/52A242/52A272` 走完整等待；`[eax+8]`（chunk remaining）为 0
  时调用 0x1001F690（empty-start）与 0x1001F510（最多等待 2000ms，仅
  0x4E8E32/0x4E8E62 阻塞，其余 Sleep(1)）；仍为空则清 EAX 并跳
  0x52E12F（函数 epilogue 返回），否则 0x1001F770（empty-end）并跳
  0x52E138 继续 STREAM_get；
- `sub_1001FDF0`（0x52E13B）：已知 caller 调用 `0x1001F840(state,chunk,caller)`
  写回 `[ebp-18h]` 并跳 0x52E1F0；未知 caller 取 `chunk+12`，为 0 则
  0x52E12F，否则写 `[ebp-18h]`、`[ebp-10h]=*(current+4)&0xFFFFFF` 并跳
  0x52E14F；
- `sub_1001FF10`（0x52E263）：`chunk=[ebp-20h]`、caller=[ebp+10h]；已知
  caller 白名单（4E8E46/4E8EA5/52A256/52A2AF/4E9113/4E9259/4E92B5/4E93D4）；
  marker==-2 时已知 caller 跳 0x52E2F0，未知 caller 调用 0x1001FE60 记录
  duplicate release 后跳 0x52E268；marker!=-2 跳 0x52E27C。
- `sub_1001F840`：安全 chunk 获取（空 remaining/current/length 清状态并记录；
  length>remaining 时最多 2000ms 轮询后递归；critical section 内扣减
  remaining；0xFF 哨兵跳到 state+32；最多 0x4000 步扫描 marker，失败清状态
  并记录 broken-chain/chunk-scan-limit；返回原 current 指针）。

### 2.38.2 Fix-028 MAD stream guards

- `patches.rs` 实现：
  - `stream_clear`（critical section 清 chunk+8/state+40）；
  - `stream_get_safe`（以上安全扫描/等待/日志）；
  - `stream_wait_start`/`stream_wait`/`stream_wait_end`（empty-start/等待/
    empty-end，计数上限与状态比较同零售）；
  - `stream_guard_eof`/`stream_guard_chunk`/`stream_guard_release`，返回
    packed `(continuation<<32)|eax`；
  - `global_asm` 三个 wrapper：push EBP（及 EAX）→调用 Rust helper→`jmp edx`
    跳到零售 continuation，保留游戏 EBP 帧和栈布局；
  - `apply_movie_stream_guards()`：校验并写入 3 处 5 字节 E8：
    0x52E127 (`83 78 08 00 75`)、0x52E13B (`8B 40 0C 89 45`)、
    0x52E263 (`83 38 FE 75 14`)；
- `about`（x86）在 `[Misc] MovieFixes` 为真时调用安装（对应 retail
  0x1001EF50 的 `byte_11098452` 门控）。

预期：MovieFixes=1 时 MAD 流 EOF/chunk/release 转换获得与零售相同的空流
等待、chunk 安全扫描和 duplicate-release 保护；MovieFixes=0 时保持原
unpatched 行为。

### 2.38.3 遗留

- 我方日志走 `log_line` 的 marker 过滤（`[NFS4_MOVIE]` 不在当前
  allowlist，默认 LogLevel1 不输出；`NFS4_THRASH_LOG` 可全量观察），与零售
  level>=2 条件并非逐条一致；保护行为本身已移植。
- `stream_get_safe` 的 chunk-boundary-wait/pending 日志、STREAM_GET_SAFE
  计数器（我方使用独立静态计数）未做逐条字节级日志对齐。

### Batch 37 修复记录

#### Fix-028 MAD stream lifecycle guards

见上。

## 2.39 Batch 38：Persistent frame copy 与 GPU readrect（已审，2026-12-17）

### 2.39.1 实现依据

- 零售 `0x1002AE80` 创建 persistent frame image（`B8G8R8A8_UNORM`，usage
  TRANSFER_SRC/DST）与 full-frame staging；
- `0x1002B490` 在 load-slide 请求时把 swapchain image copy 到 persistent image；
- `0x100373C0` 在 readrect 时：等待 prior frame fence、`vkCmdCopyImageToBuffer`
  从 persistent image 到 staging、`vkQueueWaitIdle`，再按 video depth
  32/24/16/15 转换输出；`0x10037AB0` 为 2x2 兼容/全屏 readrect 入口；
- `0x1002E5E0` 在 swapchain 重建时重建 persistent copy 并只在
  `byte_11095A65`（swapchain transfer-source 支持）时启用；
- `0x1002E5E0` 的 swapchain usage 检查与我们的 Fix-008 一致。

### 2.39.2 Fix-029 persistent frame copy + readrect GPU path

- `nfs4-gfx/src/renderer.rs`：
  - 新增 `frame_copy_image`/`frame_copy_memory`/`frame_copy_extent`/
    `frame_copy_layout`/`frame_copy_format`/`swapchain_transfer_src`；
  - `create_frame_copy` 创建与 swapchain 同格式、同 extent 的
    TRANSFER_SRC|TRANSFER_DST image（DEVICE_LOCAL）；初始化、swapchain
    重建时重建，Drop 时销毁；
  - `end_frame` 在 render pass 结束后将当前 swapchain image copy 到
    persistent image（PRESENT→TRANSFER_SRC，copy，恢复 PRESENT→PRESENT_SRC），
    使用 transfer/write barrier 保护；
  - 新增 `read_frame_bgra()`：`device_wait_idle`、分配临时 TRANSFER_DST
    staging buffer、一次性 command buffer 执行 image→buffer copy、
    `queue_wait_idle`、映射读回，并根据 swapchain format 转为 BGRA（alpha
    归一化 0xFF）；只在 `frame_copy_layout == TRANSFER_SRC` 时有效；
- `nfs4-thrash-driver/src/gpu.rs`：
  - 新增 `readrect(x,y,w,h,pixels)`：按 `layout()` 的 logical content rect
    将逻辑坐标映射到 persistent image 像素（与 retail 0x100373C0 的
    content-rect 采样一致），填充调用方 32-bit 缓冲区；
- `nfs4-thrash-driver/src/lib.rs::readrect`：
  - 在 GPU 活跃且不在 frame-active 时优先走 GPU readrect，失败才回退到
    原 CPU shadow 路径。

预期：readrect@20 在 GPU 渲染时返回当前帧（持久副本）采样后的 32bpp BGRA
像素，而不是原先的空/陈旧 CPU shadow；swapchain 不支持 TRANSFER_SRC 时
自动回退 CPU shadow。

### 2.39.3 遗留（F50 仍部分）

- 未实现 retail 的 2x2 专用 staging/copy 快路径与 readrect@24 stride 变体；
- 仅支持 32bpp 输出（16/24bpp 转换未移植）；
- load-slide `0x1002BD10` 的 persistent backdrop image（`qword_11095B70`）
  与 swapchain copy 路径仍用我方 freeze_tex 启发式，不等价；
- readrect 使用临时 command buffer + wait idle，未做 retail 的 8-slot
  upload/readback ring。

### Batch 38 修复记录

#### Fix-029 persistent frame copy + GPU readrect

见上。

## 2.40 Batch 39：兼容 ABI 导出补齐与 readrect alpha 修正（已审，2026-12-17）

### 2.40.1 零售兼容导出事实

`re/decompiled/vulkana/exports.md` 的 49 条导出中包含 3 组地址别名：
- `0x1001EDC0`：`_THRASH_drawlinestrip@12`（stub return 1）；
- `0x1001EDE0`：`_THRASH_drawtrifan@12` / `_THRASH_drawtristrip@12`
  （stub return 1）；
- `0x1001EDF0`：`_THRASH_readrect@24` / `_THRASH_writerect@24`
  （stub return 1）。
我方此前只导出 @8 的 drawlinestrip/drawtrifan/drawtristrip 与 @20 的
readrect/writerect，这 5 个 @12/@24 名称缺失；若游戏导入这些兼容 ABI，
`GetProcAddress` 会失败。

### 2.40.2 Fix-030 兼容 ABI 导出

在 `lib.rs`（x86）新增：
- `_THRASH_drawlinestrip@12`（3 args，return 1）；
- `_THRASH_drawtrifan@12`、`_THRASH_drawtristrip@12`（3 args，return 1）；
- `_THRASH_readrect@24`、`_THRASH_writerect@24`（6 args，return 1）。
行为与零售 0x1001EDC0/EDE0/EDF0 的 stub 一致；x86_64 host 仍按项目既有
无修饰名导出（游戏 exe 为 x86）。

### 2.40.3 readrect alpha 保留

`Renderer::read_frame_bgra` 在 R8G8B8A8→BGRA 转换时此前强制把 alpha 设为
0xFF；零售 0x100373C0 的 32bpp 路径直接复制 persistent image 的 4 字节，
保留 alpha。本批已改为只交换 R/B 通道、保留 alpha。

### Batch 39 修复记录

#### Fix-030 兼容 ABI 导出补齐 + readrect alpha 保留

见上。

## 2.41 Batch 40：WindowMode/Monitor/Windowed* 配置落地（已审，2026-12-17）

### 2.41.1 零售逻辑

- `0x10022FF0`：`[Display] WindowMode` 缺省 3，负值→0，>4→4；
- `0x10023080`：`WindowedWidth/Height` 缺省 1280/720，钳制 640..7680；
- `0x10022550`：`WindowedX/Y` 缺省 -1（居中）；
- `0x10023340`：
  - `WindowMode==0` 保留 NFS4 原始窗口；
  - `==1` 使用 `WS_OVERLAPPEDWINDOW` 风格（style 0x14CF0000、exstyle
    0x40000），`AdjustWindowRectEx` 把 client 目标 1280x720 换算成 outer 尺寸；
  - `==2` 无边框窗口（style 0x94000000、exstyle 0x40000），client 尺寸直接
    为 WindowedWidth/Height；1/2 若 X/Y<0 则在所选 monitor 内居中；
  - `==3/4` 使用所选 monitor 全屏矩形（borderless；4 零售还会尝试
    FSE exclusive）；
  - 读取 `Display/Monitor`，通过 EnumDisplayMonitors/GetMonitorInfo 按
    monitor 名称末尾编号匹配，找不到回退当前窗口 monitor；
  - 设置 window style/exstyle 后 `SetWindowPos(hwnd, HWND_TOPMOST, x,y,w,h,
    SWP_FRAMECHANGED|SWP_SHOWWINDOW)`。

### 2.41.2 Fix-031 WindowMode/Monitor/Windowed* 落地

- `win32.rs`：
  - 新增 `set_window_config(mode, monitor, width, height, x, y)`；
  - `apply_window_mode(hwnd)` 在每个 HWND 首次捕获时应用上述 0..4 逻辑；
    模式 4 因未实现 FSE 扩展而退化为 borderless monitor-sized（日志注明）；
  - 新增 monitor 枚举/选择/rect 辅助，回退规则与零售一致；
  - `ensure_dpi_aware` 改为 OnceLock 幂等，并在 GPU ensure 前调用；
- `about`（`0x1001B4A0` 对应）读取并记录上述 5 个配置键，调用
  `win32::set_window_config`；
- `gpu::ensure()` 在查询 client size/创建 Vulkan surface 前调用
  `apply_window_mode(hwnd)`，与零售窗口捕获后再建 swapchain 的顺序一致。

预期：WindowMode=0/1/2/3 时窗口样式/位置/尺寸与零售配置一致；Monitor/
Windowed* 键被消费；WindowMode=4 至少保持 borderless fullscreen（FSE 仍
缺失）；WindowMode=0 保持原窗口不变。

### 2.41.3 遗留

- FSE exclusive（WindowMode=4 的 acquire/release 扩展）未实现，已有 F51；
- HWND 改变（0x10024890）后重新应用窗口/重建 swapchain 仍未实现（F52）；
- Monitor 名称匹配用 szDevice 尾部十进制编号模拟零售 fnEnum，已按
  1-based 设备名处理；未做多显示器实机验证。

### Batch 40 修复记录

#### Fix-031 WindowMode/Monitor/Windowed* 配置

见上。

## 2.42 Batch 41：剩余 THRASH ABI 导出补齐（已审，2026-12-17）

对照 `re/decompiled/vulkan/exports.md` 发现我方仍缺少 9 个 `_THRASH_*`
导出（`clearwindow` 为手工导出已存在）：

- `createwindow@16`、`destroywindow@4`、`getwindowtexture@4`：
  零售仅 level>=2 日志后返回 1；
- `idle@0`：返回 1；
- `getstate@4`：`key < 0x400` 返回状态表值，否则返回 1；
- `tfree@4`：移出 movie 列表并调用 0x100338D0 销毁；返回 1；
- `tupdaterect@36`：零售 stub 返回 1；
- `drawsprite@8`：由对象角点（+0 x、+4 y、+24 u、+28 v）与传入 Rvx 顶点
  展开为矩形 quad；
- `drawspritemesh@12`：按索引对逐个展开为 sprite quad。

### Fix-032 剩余导出实现

- `lib.rs` 新增并导出（x86 带 `@N` 后缀）：
  - `createwindow@16`、`destroywindow@4`、`getwindowtexture@4`、`idle@0`
    （返回 1，匹配零售 stub）；
  - `getstate@4`：key>=0x400 返回 1，否则返回 `gpu::getstate(key)` 或 0；
  - `tfree@4`：调用 `gpu::tfree(handle)` 返回 1；
  - `tupdaterect@36`：返回 1（零售同为 stub）；
  - `drawsprite@8` / `drawspritemesh@12`：调用 `gpu::draw_sprite` /
    `gpu::draw_spritemesh`，返回 1。
- `gpu.rs` 新增 sprite 展开实现：
  - `draw_sprite(obj, vertex)`：读取顶点 P（x1,y1,u1,v1）及对象角点
    (x0,y0,u0,v0)，构造 quad `[P,(x0,y1,u0,v1),(x0,y0,u0,v0),(x1,y0,u1,v1)]`；
  - `draw_spritemesh(count, verts, indices)`：对每对索引读取对象顶点与第二个
    顶点，展开为 4 顶点/6 索引并一次提交。
- 现在 `exports.md` 中 42 个具名 `_THRASH_*` 导出全部有实现（另
  `NFS4_GetFrameProbeStats`、`DllEntryPoint` 原有覆盖）。

### 2.42.1 遗留

- sprite 展开未完整复刻 0x1003B640 内部的裁剪/纹理坐标 wrap/屏幕投影细节；
  目标是保持角点插值与顶点属性语义一致，后续需与零售像素级对照；
- `tfree` 目前只清游戏 handle 映射与当前绑定，未在 renderer 中销毁 Vulkan
  纹理（已有 F? 资源生命周期差距）。

### Batch 41 修复记录

#### Fix-032 剩余 THRASH ABI 导出与 sprite 展开

见上。

## 2.43 Batch 42：HWND 变更时保留设备的 surface/swapchain 重建（已审，2026-12-17）

### 2.43.1 零售逻辑

- `_THRASH_window@4`（0x10021B90）记录传入 ID；当 `id > 0x1000` 且
  `IsWindow(id)` 时调用 `0x10024890(id)`；
- `0x10024890`：
  - 比较新 HWND 与当前 hwnd（或 swapchain 为空），不同才处理；
  - 日志 `[VULKAN] HWND captured/changed: ...`；
  - `vkDeviceWaitIdle`，销毁旧 swapchain 并清 `byte_11095A65/66`，
    销毁旧 surface；
  - 设置 `hwnd=this`，调用 `0x10023340`（WindowMode/Monitor/Windowed*）、
    Alt+Tab 修复，再调用 `0x100249E0` 重建 swapchain/renderer surface 资源；
- 设备、render pass/pipeline、纹理等**不销毁**，只重建 surface/swapchain
  与相关 attachment/framebuffer。

### 2.43.2 Fix-033 HWND 变更保护

- `nfs4-gfx/src/renderer.rs`：
  - 新增 `#[cfg(windows)] Renderer::replace_win32_window(hwnd,w,h)`：
    `device_wait_idle` → 创建新 Win32 surface 并校验 format 支持 →
    重新查询 caps/present modes → 销毁旧 framebuffer/views/swapchain/
    depth/MSAA/frame_copy/render_finished/surface → 创建新 swapchain、
    image views、depth、MSAA、frame copy、semaphores、framebuffers；
    保留 instance/device/render pass/pipelines/descriptors/纹理；
- `win32.rs`：新增 `is_window`、`client_size_of`；`client_size` 复用后者；
- `gpu.rs`：
  - 新增 `TARGET_HWND` 静态量；`window(index)` 在
    `index > 0x1000 && IsWindow(index)` 时记录目标 HWND；
  - GPU 已存在且 `gpu.hwnd != target` 时（且不在 frame_active），应用
    WindowMode、调用 `Renderer::replace_win32_window`、更新 layout 与
    Alt+Tab 状态；若正在 frame 内则跳过本次替换（不破坏指令缓冲）；
  - `ensure()` 优先使用有效 TARGET_HWND，否则继续用 PID 窗口枚举。

### 2.43.3 遗留

- WindowMode=4 的 FSE 扩展 acquire/release 仍未实现（F51）；
- 更换 HWND 时未执行 `0x10025D80` 的 exclusive release（当前无 FSE 状态）；
- 如果 HWND 变更发生在 frame_active 内，本实现选择跳过以避免破坏正在录制
  的 render pass，游戏需在下一帧再次调用 window()；零售在
  vkDeviceWaitIdle 后直接重建，后续可改为在 end_frame 后再处理。

### Batch 42 修复记录

#### Fix-033 HWND 变更 surface 重建

见上。

## 2.44 Batch 43：纹理上传屏障与未就绪采样保护（已审，2026-12-17）

### 2.44.1 问题证据

- `record_pending_uploads` 的最终布局转换使用 `transition_image`，其
  `dstAccessMask` 为 `TRANSFER_WRITE`，没有把纹理写入对后续 fragment
  shader 采样变成可见（应为 SHADER_READ / FRAGMENT_SHADER 依赖）；
- mipmap 链的 `transition_range` 只用 `srcAccess=TRANSFER_READ`、
  `dstAccess=TRANSFER_WRITE`，对 copy->blit 的写后读缺少 proper access；
- 同一帧中新建/更新的纹理在 `begin_frame` 之后才入队，若立即绘制，
  图像仍为 UNDEFINED 布局（首次使用），或使用上一帧内容（已就绪纹理）。

### 2.44.2 Fix-034 上传同步修正

- 新增 `ready_images` 集合：只有在上传命令记录并完成到
  SHADER_READ_ONLY 布局后才标记为可采样；
- `record_pending_uploads`：
  - 首次布局转换按 first_use 选择 UNDEFINED/空访问或
    SHADER_READ_ONLY + SHADER_READ/FRAGMENT_SHADER 源依赖；
  - 最终转换使用 srcAccess `TRANSFER_WRITE|TRANSFER_READ`、dstAccess
    `SHADER_READ`、srcStage TRANSFER→dstStage FRAGMENT_SHADER；
  - 上传完成插入 `ready_images`；
- `draw_range`：若纹理所对应的 image 在 `pending_uploads` 中且不在
  `ready_images`，跳过该次绘制，避免采样 UNDEFINED 布局图像；已就绪纹理
  可安全使用上一帧内容；
- `transition_range`：非 UNDEFINED 时 srcAccess 使用
  `TRANSFER_WRITE|TRANSFER_READ`，dstAccess 同时含 read/write，修复 mipmap
  copy→blit 的依赖；
- reset_textures 同步清理 ready_images。

预期：上传纹理对同帧后续 fragment 采样具备正确的内存可见性；首次使用且
未完成上传的纹理不会以未定义布局被采样；mipmap 生成依赖链更完整。

### 2.44.3 遗留（F45 仍部分）

- 纹理上传仍延迟到下一帧 `begin_frame` 批量记录，未实现零售 8-slot
  异步上传 ring；首次使用若发生在 frame 内会跳过该次绘制（下一帧可用），
  更新型纹理则显示上一帧数据；F45 的即时可见性尚未完全解决。

### Batch 43 修复记录

#### Fix-034 纹理上传屏障与 ready 状态

见上。

## 2.45 Batch 44：THRASH 状态层 fragment flags 接线（已审，2026-12-17）

### 2.45.1 证据

零售 `sub_10034C30` 从状态/全局构造 fragment flags：
- bit0 = state 706（color key/黑透明 discard）；
- bit1 = state 0x24 alpha test enable；
- bit2 = game global `0x7C3D58` perspective（0x100179D0 轮询）；
- bit3 = state 6 == 2（加 specular）；
- bit4 = race overlay force opaque（`byte_110CF76E && !byte_11095B16`）；
- bit5 = Z enable && byte_11095B58(Z write) && alpha blend && preset != 3。
我方 `ThrashDriver::set_state` 从未构造/写入 flags；renderer flags 只在
Fix-021 后默认 6（bit1+bit2）并由 perspective poll 维护 bit2，状态 706、
state6、alpha test、bit5 均未进入 shader。

### 2.45.2 Fix-035 fragment flags 状态接线

- `Renderer::set_non_perspective_flags(bits)`：保留 bit2，替换其他位；
- `ThrashDriver::set_state` 末尾调用 `apply_flags()`：
  - bit0：state 706 !=0；
  - bit1：`state.alpha_test`（state 0x24 !=0）；
  - bit3：state 6 == 2；
  - bit4：暂置 0（race overlay 未实现，F91）；
  - bit5：`depth_test && depth_write && alpha_blend && blend_mode != 3`；
- bit2 继续由 `gpu::ensure_frame` 读取游戏全局 `0x7C3D58`，通过
  `set_perspective_correction` 独立维护，不会被状态更新覆盖；
- shader 已有对应 bit0/1/3/5 分支，现在可以被实际触发。

预期：color-key、alpha test、specular、Z/alpha discard flags 按 THRASH
状态驱动；perspective 配置仍独立生效。F26/F27/F71 的 flags 部分关闭。

### 2.45.3 遗留

- bit4（race overlay force opaque）仍为 0，随 F91 一起实现；
- F28 gamma 来源（游戏全局 0x7C3D60 vs state 46）、F24 depth bias 浮点/整数
  分支、F23 texture address repeat/clamp、F25 Z_FUNC 仍未关闭；
- 状态 0x24 alphaRef 使用低 8 位已实现；state 0x43 只缓存与零售一致。

### Batch 44 修复记录

#### Fix-035 fragment flags 状态接线

见上。

## 2.46 Batch 45：纹理寻址 repeat/clamp 与 gamma 来源修正（已审，2026-12-17）

### 2.46.1 F23 texture address

- 零售 state 13：`sub_100337D0` 在 value==1 时选纹理记录 +40 的 descriptor
  set（repeat sampler），否则选 +48（clamp sampler）；`sub_100316D0` 创建的
  +40/+48 分别日志 repeat/clamp；
- 我方此前所有 sampler 固定 CLAMP_TO_EDGE，state 13 无处理。

#### Fix-036 texture address repeat/clamp

- `renderer.rs`：
  - 新增 `repeat_sampler`（linear/repeat，参数同 default_sampler，包括
    anisotropy/mip bias）与 `point_repeat_sampler`（nearest/repeat）；
  - 新增 `repeat_descriptors` 缓存（key = texture id + point），按需用当前
    纹理创建 repeat sampler 的 descriptor set；
  - 新增 `set_texture_address_repeat(bool)` 与 `use_repeat`；
  - `draw_range` 选择顺序：repeat 请求时用 repeat descriptor（可按 point 选择
    对应 sampler），否则 point/clamp 或默认 clamp descriptor；
  - reset_textures 释放 repeat_descriptors；Drop 销毁两个 repeat sampler；
- `thrash.rs`：新增 state 13 分支，value==1 → repeat，否则 clamp。

### 2.46.2 F28 gamma 来源

- 零售 `sub_10034C30`/`sub_10034F40`：gamma 取自游戏全局
  `MEMORY[0x7C3D60]`，不在 [0.25,4.0] 时用 1.0；THRASH state 46 仅缓存；
- 我方此前 state 46 的 f32 写入 renderer gamma（clamp 0.1..4.0），且不读
  游戏全局。

#### Fix-037 gamma 来源

- `thrash.rs`：x86 retail driver 构建忽略 state 46 对 renderer gamma 的
  写入（仅缓存）；64-bit host 保留原 state 46 行为（项目既有约定）；
- `gpu.rs::ensure_frame`（x86）：读取 `MEMORY[0x7C3D60]` 的 f32 位模式，
  finite 且位于 [0.25,4.0] 才采用，否则 1.0，并调用
  `renderer.set_gamma()`。

预期：纹理 state 13 可切换 repeat/clamp 采样；x86 驱动 gamma 按游戏界面
Gamma 选项（0x7C3D60）生效并正确回退 1.0。

### 2.46.3 遗留

- 我方 state 7 的 point filter 仍是零售不消费的额外行为（F34/其他）；
- F25 Z_FUNC、F24 64-bit host depth-bias 分支等仍未关闭。

### Batch 45 修复记录

#### Fix-036 texture address repeat/clamp

#### Fix-037 gamma source 0x7C3D60

见上。

## 2.47 Batch 46：Z_FUNC（state 0x28）深度比较管线（已审，2026-12-17）

### 2.47.1 证据

- 零售 state 40：`dword_1008BB4C = (value <= 7) ? value : 3`，变化且 Z
  启用时 flush 并调用 `sub_100346D0` 选择管线；
- `sub_100346D0` 的索引由 `dword_1008BB4C`（0..7）构成，并通过
  `sub_100362A0` 的 fast path 检查 `dword_1008BB4C != 3`，说明 0..7 直接
  对应 VkCompareOp 原始值（3 = LESS_OR_EQUAL 为默认）；
- `sub_1002F820` 用 `dword_1008BB4C` 索引 30 项管线表项。

### 2.47.2 Fix-038 Z_FUNC 管线

- `thrash.rs`：
  - `state::Z_FUNC = 40`；
  - `ThrashState` 新增 `zfunc: u8`，默认 3（LESS_OR_EQUAL）；
  - state 40 分支：`value<=7` 取 value，否则 3；
  - `ViewStateKey` 新增 `zfunc`，深度关闭时归一化为 0；
- `renderer.rs`：
  - `create_pipelines` 对 depth=true 创建 zfunc 0..7 全部 8 种比较模式
    （depth=false 仅生成 zfunc=0），总管线 60 → 270；
  - `depth_compare_op` 按 `zfunc` 映射 NEVER/LESS/EQUAL/LESS_OR_EQUAL/
    GREATER/NOT_EQUAL/GREATER_OR_EQUAL/ALWAYS；
- 现有默认 depth=true/zwrite=true/cull=0/blend=1/zfunc=3 管线与原行为
  一致。

预期：state 40 的深度比较函数按零售 0..7 语义生效；深度关闭时仍固定
ALWAYS。

### 2.47.3 遗留

- 270 条预创建管线增加初始化开销；尚未改为按需/懒创建（零售使用查表
  索引管线数组）；
- F24 64-bit host depth bias 分支、F34 blend preset 细节等仍未关闭。

### Batch 46 修复记录

#### Fix-038 Z_FUNC 深度比较管线

见上。

## 2.48 Batch 47：THRASH_setstate 的 HWND 值路由（已审，2026-12-17）

### 2.48.1 证据

- 零售 `0x10020490`（THRASH_setstate）在 `LABEL_144` 对 state 0x13 与
  state 0x19 的 `value` 检查：`value > 0x1000 && IsWindow(value)` 时调用
  `0x10024890` 捕获/切换 HWND；
- 我方 `setstate` 只把 key/value 传给状态缓存，HWND 路由只走
  `_THRASH_window@4`，因此通过 state 0x13/0x19 传入窗口句柄的路径缺失。

### 2.48.2 Fix-039 setstate HWND 路由

- `lib.rs::setstate`（Windows）：在调用 `gpu::setstate` 前，若
  `(key == 19 || key == 25) && value > 0x1000 && win32::is_window(value as isize)`，
  调用 `gpu::window(value)` 触发与 `_THRASH_window` 相同的窗口捕获/替换逻辑；
- 其余状态值仍正常写入驱动态缓存。

预期：游戏通过 state 0x13/0x19 传入有效 HWND 时，窗口切换/重建路径与零售
`LABEL_144` 一致；非窗口指针值（如 fog config 指针）不会误触发。

### 2.48.3 遗留

- state 19/25 的其他游戏逻辑/存储语义仍需与驱动状态表对齐（目前仍存入
  HashMap）；
- FSE release/WindowMode=4 仍未实现（F51）。

### Batch 47 修复记录

#### Fix-039 setstate HWND 值路由

见上。

## 2.49 Batch 48：THRASH_init 配置/DPI 顺序对齐（已审，2026-12-17）

### 2.49.1 证据

零售 `0x1001EF50`（THRASH_init）先执行 `sub_10021E40` 日志初始化、DPI
设置、`sub_100042B0` Widescreen 配置、`MEMORY[0x8287D4]=1`、widescreen/
Perspective 补丁（0x1001D960）、`sub_1001B4A0` 配置与 hook 安装，然后才做
MAD 相关补丁/安装；`about` 是后续游戏查询模式的入口。我方此前 `init()`
只调用 `mad::install()`，把所有配置/补丁放在 `about()` 中；如果游戏在
调用 `about()` 之前先调 `init()`，MAD 安装前会缺少配置/补丁状态。

### 2.49.2 Fix-040 init 顺序

- `lib.rs::init` 在 `log_line("init")` 后：
  -（Windows）调用 `win32::ensure_dpi_aware()`；
  - 调用 `about()`（其 `CONFIGURED: OnceLock` 保证只执行一次；
    若 game 已先调 about，则为 no-op）；
  - 之后再执行 `mad::install()`、auto-race、gpu::window(0) 和初始状态设置；
- 保持 `about` 的配置读取/patch 幂等：后续游戏调用 about 只返回 descriptor。

预期：无论游戏先调 `about` 还是先调 `init`，DPI、WindowMode/MovieFixes/
Widescreen/图形补丁与 FPS/MSAA/各向异性配置都会在 MAD 与首帧渲染前生效，
顺序与零售 THRASH_init 一致。

### 2.49.3 遗留

- 我方 init 仍未执行 retail 的 `sub_10021E40` 日志 header/全局初始化函数体
  （日志在首次 log_line 惰性初始化，语义等价）；
- 零售 init 中部分诊断/遥测开关（level>=2 日志）仍省略。

### Batch 48 修复记录

#### Fix-040 THRASH_init 配置/DPI 顺序

见上。

## 2.50 Batch 49：顶点 z 钳制与去除额外 discard（已审，2026-12-17）

### 2.50.1 证据

- 零售顶点展开（0x10028D50/0x1003CAE0/0x1003B640）对 z 做
  `fmax(0,z)` 后 `fmin(1,z)`，再交给顶点 shader 加深度偏置；
- 零售 fragment shader 只在 flag bit0（color-key）与 bit5（alpha==0）时
  discard，不存在我方额外的 `a<0.005 && (rgb 和)<0.005` 规则。

### 2.50.2 Fix-041 shader z 钳制与额外 discard 清理

- `crates/nfs4-gfx/shaders/thrash.wgsl`：
  - `let z = (clamp(in.pos.z,0.0,1.0) + push.params.x) * w;`
    （先钳制原始 z，再加 depthBias，与零售 CPU 先 clamp 后 shader 加 bias
    的链一致）；
  - 删除不属于零售 shader 的
    `if a < 0.005 && (rgb.r+rgb.g+rgb.b) < 0.005 { discard; }` 规则；
  - 保留 bit0 color-key、bit1 alpha test、bit5 alpha==0 discard。

预期：z 落在零售钳制范围；透明片段的丢弃完全由零售定义的 flags 控制，
不再额外丢弃近透明非黑片段。

### 2.50.3 遗留

- F36 仍有：零售 CPU 40B 顶点展开（NDC/rhw/双 UV）、w=1 与硬件透视插值
  差异、negligible rhw 分支、fog 公式未逐条核对；
- F28 gamma 已修（Batch45），F27 flags 已修（Batch44）。

### Batch 49 修复记录

#### Fix-041 shader z clamp + remove non-retail discard

见上。

## 2.51 Batch 50：fragment fog 公式按零售 SPIR-V 对齐（已审，2026-12-17）

### 2.51.1 证据

用 `spirv-dis` 解码 `re/ida/bin/drivers/vulkan/shader.frag.spv`：
- 仓内 `re/decompiled/vulkan/shader.frag.spvasm` 的若干 OpExtInst 行丢失了
  result type/id，不能直接按文本还原；重新反汇编后确认：
  - PushConstants 成员偏移：fogMode @28、density @32、fogNear @36、
    fogFar @40、fogColor @44、fogDepthNear @48、fogDepthFar @52、gamma @56；
  - FogVisibility：
    - fogMode==0 返回 1.0；
    - fogCoordinate = 1 / max(abs(rhw), 1e-6)；
    - depthRange = fogDepthFar - fogDepthNear；若
      `(fogDepthNear != 0 || fogDepthFar != 1) && depthRange > 0`，则
      `fogCoordinate = (fogCoord - fogDepthNear) / depthRange`；
    - mode 2（linear）：若 `(fogNear != 0 || fogFar != 1) && (fogFar - fogNear) > 0`
      才 `clamp((fogFar - d)/(fogFar - fogNear), 0, 1)`，否则返回 1.0；
    - mode 4（exp）：`exp(-max(density * d, 0))`；
    - mode 8（exp2）：`exp(-(density*d)^2)`；
  - main：`finalColor.rgb = FMix(fogColor, finalColor.rgb, visibility)`；
  - gamma：`finalColor.rgb = pow(clamp(rgb,0,1), 1/max(gamma,0.25))`
    （gamma!=1 时）。

### 2.51.2 Fix-042 fog 公式

- 我方 shader 的 fog 内部编码 mode 1/2/3 对应零售 2/4/8，混合时使用
  “fog amount”而非 retail “visibility”，因此关系为 `amount = 1 - visibility`；
- 修改 linear 分支严格使用 retail 条件与公式（near/far 不满足时 visibility=1）；
- exp 分支改为 `1 - exp(-max(density*d, 0))`（原实现没有 max 0）；
- exp2 分支保持 `1 - exp(-(density*d)^2)`，与 retail `visibility=exp(-x^2)` 等价；
- depthRange 预处理与 retail 一致（已有条件不变）。

预期：线性雾在 near/far 未设置时不再误雾化；指数雾对负/异常 density*d
与零售 max(0) 保护一致；混合结果与 retail FMix 等价。

### Batch 50 修复记录

#### Fix-042 fragment fog 公式对齐

见上。

## 2.52 Batch 51：线绘制保留完整端点顶点属性（已审，2026-12-17）

### 2.52.1 证据

- 零售 `0x10037FD0` 由线段方向计算垂直偏移并复制两端完整 32B RVX
  （z/rhw/颜色/高光/UV 全部保留），再交给 `0x1003B640` 按当前纹理/渲染
  状态生成线宽矩形；默认宽度 `dword_1007D738 = 1.0`（从 DLL 数据读取确认）；
- `THRASH_drawline`/`drawlinestrip`/`drawlinemesh` 都走该路径；我方的
  `gpu::draw_line` 之前只取 x/y/color，固定 z=0/rhw=1/uv=0，并临时清空纹理，
  丢弃了高光、UV、端点属性差异和当前纹理绑定。

### 2.52.2 Fix-043 完整顶点线展开

- `nfs4-gfx/src/thrash.rs` 新增 `ThrashDriver::draw_line_vertices(a,b,width,tint)`：
  - 以端点 x/y 计算方向和垂直偏移，构造 4 顶点/6 索引；
  - 每个顶点通过结构更新保留 endpoint 的 z/rhw/color/specular/u/v；
  - 使用 `draw_mesh`（当前纹理与深度/混合状态，不临时清空纹理）；
- `gpu.rs` 的 `draw_line`、`draw_linestrip`、`draw_linemesh` 改为读取完整
  RVX 并调用 `draw_line_vertices(...,1.0,[1;4])`；
- 保持 `drawlinestrip` 的 count-1 段与 `(v[i],v[i-1])` 顺序。

预期：线的 z/rhw/颜色/高光/UV 与零售顶点复制语义一致，使用当前纹理状态；
默认线宽 1.0 与零售 `dword_1007D738` 一致。

### 2.52.3 遗留（F37 部分）

- 仍未复刻 retail 按返回地址的线宽特判、widescreen 宽度放大、
  0x1003B640 的曲面/裁剪/overlay 分支；线宽目前固定 1.0；
- 线图元仍逐段生成 4 顶点，未进入零售批处理数组。

### Batch 51 修复记录

#### Fix-043 线绘制保留完整端点属性

见上。

## 2.53 Batch 52：THRASH_tfree 真正销毁 Vulkan 纹理（已审，2026-12-17）

### 2.53.1 证据

- 零售 `THRASH_tfree@4`（0x10021720）移除 movie 列表项后调用
  `0x100338D0`；`0x100338D0` 等待上传 slot fence、删除纹理 map 项、
  若当前绑定则清绑定、调用 `0x1002C2C0` 销毁纹理资源并更新统计；
- 我方 Fix-032 导出的 `tfree` 之前只从 `gpu.textures` 移除 handle 映射，
  renderer 的 Vulkan image/memory/view/descriptor 从未释放（资源泄漏，
  F43 的 tfree 路径）。

### 2.53.2 Fix-044 tfree 资源销毁

- `nfs4-gfx/src/renderer.rs`：
  - `Texture` 新增 `dead` tombstone 字段；`TextureId` 索引保持稳定；
  - 新增 `free_texture(id)`：
    - `device_wait_idle`；
    - 回收该纹理的默认 descriptor、point/repeat 懒创建 descriptor 到
      descriptor pool；
    - 销毁 image_view/image 并 free memory；
    - 清 pending/uploaded/ready/freeze 等引用；
    - 槽位标记 dead/清空字段/宽高 0；
  - `texture_size`、`update_texture`、`update_texture_rect`、draw_range、
    point/repeat descriptor 对 dead 槽做保护（draw_range 回退白纹理）；
  - `reset_textures`/Drop 跳过 dead 槽，避免重复销毁；
- `nfs4-gfx/src/thrash.rs`：新增 `ThrashDriver::free_texture(Texture)`，
  清 texture_slots/current_texture/scratch 并调用 renderer.free_texture；
- `nfs4-thrash-driver/src/gpu.rs::tfree`：从 handle map 取出 TexInfo 后调用
  `driver.free_texture(info.tex)`，再清理当前 handle 绑定。

预期：游戏调用 tfree 后对应 Vulkan 纹理资源被释放，不再泄漏；后续
talloc 获得的新 handle 仍按自增序号管理，旧槽位不会被误用。

### 2.53.3 遗留

- 未实现零售 0x100338D0 的上传 slot fence 等待粒度（我方 device_wait_idle
  更粗但安全）；
- 统计字段/日志与零售细节仍有差异。

### Batch 52 修复记录

#### Fix-044 THRASH_tfree 释放 Vulkan 纹理资源

见上。

## 2.54 Batch 53：MAD presenter 改为 call-site hook（已审，2026-12-17）

### 2.54.1 证据

- 零售 `0x1001EF50` 在 **call-site** `0x4E8A9D` 安装 `sub_1001F3F0`：该包装
  保存调用现场、执行原 `0x544FC0`、再调用 `sub_1001F340` → `0x10029270`
  完成 CPU surface → THRASH 纹理上传/呈现；
- 我方此前把 `0x544FC0` 函数入口改写为 JMP trampoline，影响所有调用者，
  且与零售的 hook 位置不同；反编译 grep 确认当前 nfs4.exe 只有
  `0x4E8A30` 一处直接调用 `0x544FC0`，但函数入口 hook 仍不应扩散到其他
  （未来/间接）调用者。

### 2.54.2 Fix-045 MAD call-site hook

- `mad.rs::install`：
  - 不再 patch `MOVIE_PRESENT`（0x544FC0）入口；
  - 计算 trampoline 相对 0x4E8A9D 的 rel32，调用 `patch` 改写
    `EXPECTED_MOVIE_CALL = E8 1E C5 05 00` 为 `E8 rel32`；
  - trampoline 仍保存 incoming EAX（游戏调用约定中的源帧指针）后调用
    `present_movie`，保持返回地址/栈平衡（pushad/popad/ret）；
- 原 0x544FC0 保持原字节，任何其他/间接调用者走游戏原逻辑。

预期：电影呈现只拦截 retail 指定的 call-site；表达式/返回地址与调用栈
恢复与修正前一致，游戏其他调用 0x544FC0 的行为不再被劫持。

### 2.54.3 遗留（F59 仍未完全关闭）

- 我方 `present_movie` 仍不调用原 `0x544FC0`，也不执行
  `sub_1001F340`/`0x10029270` 的 CPU surface 复制格式链；这属于 F59/F61/F64；
- trampoline 未按零售保存/恢复 EFLAGS/返回值；当前调用者忽略返回值，
  但完整对齐仍需 wrapper 化。

### Batch 53 修复记录

#### Fix-045 MAD presenter call-site hook

见上。

## 2.55 Batch 54：drawline 返回地址宽度特判（已审，2026-12-17）

### 2.55.1 证据

- 零售 `THRASH_drawline` → `0x100381E0`：默认宽度 `dword_1007D738 = 1.0`；
- `0x100381E0` 当 `byte_11095ACD !=0`（race widescreen）且返回地址为
  `0x4545D8` 或 `0x4549AB`、两端点颜色低 24 位均为 `0x00FF00` 时：
  - 取 `0x10028B40` widescreen 结构偏移 +56 的 double，
    该字段为 `logicalHeight / 480.0`（源码中 `qword_100945C8 = v3 / 480.0`）；
  - 若该比例 > 1.001，则 `width *= scale`；
- 其它返回地址/颜色/非 widescreen 时宽度仍为 1.0；
- 返回地址 `0x4EC6D7` 是 tach needle 特殊 overlay 分支（F84/F91），不改宽度，
  但仍属未复刻 overlay 逻辑。

### 2.55.2 Fix-046 drawline caller/width 特判

- `gpu.rs`：
  - 新增 `draw_line_caller(a,b,caller)`；`draw_line` 为其 `None` 包装；
  - 当 caller 为 `0x4545D8`/`0x4549AB`、WIDESCREEN、逻辑宽高满足
    `3*mode_w > 4*mode_h`、两端 `color & 0xFFFFFF == 0xFF00` 时，
    宽度 = `mode_h / 480.0`（仅 >1.001 时采用）；
  - width 传入 `ThrashDriver::draw_line_vertices`；
- `lib.rs`：
  - `_THRASH_drawline@8` 改用 `#[unsafe(naked)]` naked 导出，
    在栈上读取游戏返回地址，push b/a/caller 调 `draw_line_with_caller`
    （cdecl），`add esp,12; ret 8` 保持 stdcall 栈平衡；
  - 64-bit `THRASH_drawline` 仍走原 `draw_line`。

预期：仅 race widescreen 下上述两条 HUD 黄色线按 `logicalHeight/480` 放粗，
与零售 0x100381E0 的返回地址/颜色条件一致；其余线宽保持 1.0。

### 2.55.3 遗留

- `0x4EC6D7` tach needle 的 overlay render pass 切换/`sub_100385C0` 判定仍未
  实现（F84/F91）；
- 0x1003B640 的裁剪/线宽变换细节未完全复刻。

### Batch 54 修复记录

#### Fix-046 drawline 返回地址宽度特判

见上。

## 2.56 Batch 55：frame_active 内 HWND 变更延迟到下一帧（已审，2026-12-17）

### 2.56.1 背景

Fix-033 的 `gpu::window` 在 GPU 正在录制 render pass（`frame_active`）时
会跳过 surface 替换，原实现只有日志外的静默跳过；游戏若在绘制中调用
window()/setstate(HWND)，新 HWND 不会生效。

### 2.56.2 Fix-047 延迟 HWND 替换

- `gpu.rs` 新增 `PENDING_HWND` 静态量；
- `window(index)`：若目标 HWND 不同且 `gpu.frame_active`：
  - 记录 `PENDING_HWND=target`，日志 deferred，直接返回；
  - 不再在 render pass 进行中调用 `device_wait_idle`/销毁旧 surface；
- `Gpu::ensure_frame`（每帧首次绘制前、frame 未激活）：
  - `PENDING_HWND.swap(0)` 取出待处理 HWND；
  - 有效且与当前不同 → `apply_window_mode` → `replace_win32_window`
    （保留设备/纹理）→ 更新 `hwnd`/layout → `enable_alt_tab`，日志；
  - 失败记录错误并清除 pending（避免每帧重复失败日志）。

预期：录制中的 HWND 变更安全延迟到下一帧边界，保留 retail 的“设备不重建、
纹理不丢失”的 surface 重建语义；不再静默丢弃窗口变更。

### 2.56.3 遗留

- 若窗口在游戏完全退出前才变更且没有下一帧，pending 不会应用（无意义）；
- F51 的 FSE exclusive release 仍未实现。

### Batch 55 修复记录

#### Fix-047 deferred HWND surface replacement

见上。

## 2.57 Batch 56：nfs4-thrash-host ABI 冒烟与零售导出核对（已审，2026-12-17）

### 2.57.1 证据

- `crates/nfs4-thrash-host/src/main.rs` 是 64/32-bit THRASH ABI 冒烟宿主；
- 零售 `_THRASH_is@0`（0x1001F330）返回 **100**，我方 `is()` 也返回 100；
  但宿主冒烟断言写成 `is() == 1`，与零售/驱动不一致；
- 其余 42 个具名 THRASH 导出中，Fix-032 新增的
  `idle/createwindow/destroywindow/getwindowtexture/getstate/tfree/tupdaterect`
  尚无宿主冒烟覆盖。

### 2.57.2 Fix-048 host 冒烟对齐

- 修正 `is()` 断言为 `100`；
- 增加新导出 ABI 冒烟：
  - `idle()==1`；
  - `createwindow(0,0,0,0)==1`、`destroywindow(0)==1`、
    `getwindowtexture(0)==1`；
  - `getstate(0x400)==1`（越界返回 1）；
  - `tfree(0)==1`；
  - `tupdaterect(0..9 args)==1`（零售 stub 行为）；
- 运行 64-bit 宿主（无游戏窗口）冒烟：init/is/setvideomode/about/lockwindow/
  unlockwindow 及上述检查全部通过，输出：
  - descriptor signature=0x44334438 size=240 version=115 modes=44 mode1=640x480@32；
  - lock stride=2560 format=6 640x480。

### 2.57.3 遗留

- 32-bit host 需要 i686 target 运行环境；本轮只验证了 64-bit host 冒烟；
- host `--modes`/`--replay` 路径未改变，仍沿用原 driver replay 逻辑。

### Batch 56 修复记录

#### Fix-048 nfs4-thrash-host ABI 冒烟期望与覆盖

见上。

## 2.58 Batch 57：readrect 15/16/24/32bpp 输出转换（已审，2026-12-17）

### 2.58.1 证据

零售 `0x10037AB0`（2x2 快速路径）与 `0x100373C0`（通用回读）按当前视频
深度转换：
- 32bpp：直接复制 4 字节 BGRA；
- 24bpp：复制前 3 字节 B/G/R；
- 16bpp：`(B>>3) | ((G>>2)<<5) | ((R>>3)<<11)`（RGB565 LE）；
- 15bpp：`(B>>3) | ((G>>3)<<5) | ((R>>3)<<10)`（RGB555 LE）；
- 我方 `readrect` 之前始终输出 4 字节/像素，在 16/24/15bpp 模式下会越界写
  或让游戏读到错误格式。

### 2.58.2 Fix-049 readrect bpp conversion

- `State` 新增 `bits`（默认 32），`setvideomode` 写入 `m.bits`；
- `lib.rs` 新增 `readrect_bpp` 与 `store_readrect_pixel`，按 bits 生成
  32/24/16/15bpp 输出；
- `readrect`：
  - bits==32 时 GPU 路径直接写调用方 buffer；
  - bits!=32 时 GPU 读到临时 32bpp buffer，再按行转换到调用方 bpp buffer；
  - CPU shadow 回退路径同样按 bpp 转换，并校验源矩形边界；
- 新增单测 `readrect_pixel_packing_matches_retail` 验证 32/24/16/15 打包
  （含 0xF8FC F8→0xFFFF、G=0x80→0x0400 等）。

预期：游戏在 16/15/24bpp 模式下调用 readrect 会得到与零售一致的像素格式，
不再总是写入 4 字节/像素；32bpp 默认路径行为不变。

### 2.58.3 遗留

- 零售 2x2 readrect 的异步 staging/缓存快路径未实现；我方 2x2 仍走完整
  GPU 回读（`device_wait_idle` + 临时 staging），高频调用时性能不同；
- writerect 的 bpp 转换/GPU 呈现路径仍未接上（F50/F12 相关）。

### Batch 57 修复记录

#### Fix-049 readrect bpp 转换

见上。

## 2.59 Batch 58：THRASH_writerect 恢复零售 log-only 行为（已审，2026-12-17）

### 2.59.1 证据

- 零售 `_THRASH_writerect@20`（0x10021C10）：
  - level>=2 且计数<16 时记录
    `[LOAD_SLIDE][E%u][WRITERECT %u/16] dst=... source=...`
  - **不写任何像素**，直接返回 1；
- 零售 `_THRASH_writerect@24`（0x1001EDF0，别名 readrect@24）直接返回 1；
- 我方 `lib.rs::writerect` 之前把传入 32bpp 像素复制进 CPU shadow，属于零售
  没有的副作用（Fix-030 已补 @24 stub，但 @20 行为未对齐）。

### 2.59.2 Fix-050 writerect log-only

- `writerect@20` 改为仅 `log_line` 并返回 1，不再读取/写入像素 buffer，
  不再因空指针/尺寸越界返回 0；
- 与零售 load-slide writerect 的日志语义一致（不实现 level 计数细节）。

预期：writerect 调用不再修改 CPU shadow 或触碰像素内存，返回始终为 1；
后续 load-slide 路径的帧内容由 readrect/GPU 呈现决定，与零售一致。

### Batch 58 修复记录

#### Fix-050 writerect log-only 行为

见上。

## 2.60 Batch 59：clip/selectdisplay/sync 导出行为对齐（已审，2026-12-17）

### 2.60.1 证据

- `_THRASH_clip@16`（0x1001E540）：纯 no-op，返回 1；我方在 GPU 未激活时
  会把 clip 写进 State，属于额外副作用；
- `_THRASH_selectdisplay@4`（0x10020290）：返回 1，无副作用；我方保存到
  State.display（未被使用）；
- `_THRASH_sync@4`（0x10021320）：`a1==0` 走 load-slide 计数/返回地址处理，
  `a1!=0` 调用 `vkQueueWaitIdle` 并统计，二者都返回 0；我方此前只日志，
  不等队列空闲。

### 2.60.2 Fix-051 export 对齐

- `lib.rs::clip` 改为纯 `log_line` + return 1，不写 State.clip；
- `lib.rs::selectdisplay` 改为 `log_line` + return 1，不写 State.display；
- 新增 `Renderer::wait_idle()`（`vkDeviceWaitIdle`）；
- `gpu.rs::sync_wait_idle()`：GPU active 时取 renderer 调用 wait_idle；
- `lib.rs::sync(kind)`：kind!=0 时调用 `gpu::sync_wait_idle()`，仍返回 0；
- 64-bit host 冒烟增加 clip/selectdisplay/sync(0)/sync(1) 断言，运行通过。

预期：clip/selectdisplay 不再修改任何状态；sync(nonzero) 在 GPU 激活时
真正等待队列空闲，返回 0 与零售一致；sync(0) 保持 load-slide 快速返回。

### 2.60.3 遗留

- sync(0) 的 load-slide 计数/返回地址统计未与零售日志细节对齐；
- sync 的 `byte_1008BB60`/计时统计未实现（性能遥测差异）。

### Batch 59 修复记录

#### Fix-051 clip/selectdisplay/sync 对齐

见上。

## 2.61 Batch 60：NFS4_GetFrameProbeStats 诊断导出补齐（已审，2026-12-17）

### 2.61.1 证据

- `vulkana.dll` 除 42 个 `_THRASH_*` 外还导出 cdecl
  `NFS4_GetFrameProbeStats`（0x10012280）；
- 函数要求 `out != NULL && size == 80 && byte_110110A516C != 0`
  （`byte_110A516C` 由 `0x1001B4A0` 设置：环境变量
  `THRASH_FRAME_HASH_LOG` 存在时为 1），否则返回 0；
- 成功时写 80 字节：
  - dword0 = 2；
  - dword1 = flags：`byte_11098450`（UncappedFPS）| `byte_110984B4`<<1 |
    `byte_110990E6`<<2 | `byte_110A5147`<<3；0x1001B4A0 把这 4 个字节
    都赋成 `byte_11098450`，因此 flags = UncappedFPS ? 0xF : 0；
  - qword@8 = `qword_11098468`（frame probe counter，仅 hook 时增长）；
  - 随后 4 个 16 字节统计块（xmmword_11098470..A0），我方未安装
    frame-hash hook，保持 0；
- 我方此前未导出该符号（审计表旧记录为 MISSING）。

### 2.61.2 Fix-052 NFS4_GetFrameProbeStats

- `lib.rs` 新增 `UNCAPPED_FPS` 静态量并在 about 中按
  `Performance/Misc UncappedFPS` 写入；
- 新增 `nfs4_get_frame_probe_stats(out,size)`：空指针/size!=80/环境变量
  `THRASH_FRAME_HASH_LOG` 不存在时返回 0；否则写 80 字节，dword0=2，
  dword1=flags，其余为 0，并返回 1；
- 在 x86/x86_64 以 `#[export_name = "NFS4_GetFrameProbeStats"]` 导出 cdecl；
- host 冒烟增加 size=79/80 且无环境变量时返回 0 的检查。

预期：该诊断导出可被游戏/工具解析；默认（无 THRASH_FRAME_HASH_LOG）
行为与零售相同返回 0；启用环境变量后返回 80 字节结构，UncappedFPS
对应 flags=0xF/0。

### Batch 60 修复记录

#### Fix-052 NFS4_GetFrameProbeStats cdecl 导出

见上。

## 2.62 Batch 61：THRASH_restore 生命周期重置（已审，2026-12-17）

### 2.62.1 证据

- 零售 `_THRASH_restore@0`（0x100201A0）：
  - 日志 `[LIFECYCLE] restore begin/complete`、`[LOAD_SLIDE][RESTORE_*]`；
  - 重置 pacing limiter 状态（qword_110A5150/qword_110CF758 等）；
  - 调用 `0x100370C0`：若帧已开始/已 acquire 则完成/呈现，否则 reset command
    buffer；随后 `vkQueueWaitIdle`，处理 abandoned-acquire/orphaned-acquire；
  - 返回 1；
- 我方此前 `restore` 只写一条日志，没有等待 GPU 队列或重置限速器状态。

### 2.62.2 Fix-053 restore_reset

- `nfs4-gfx/src/renderer.rs` 新增 `restore_reset(&mut self)`：
  - `vkDeviceWaitIdle`；
  - 清空 `last_present`（FPS 限速器 baseline）；
- `nfs4-thrash-driver/src/gpu.rs` 新增 `restore_reset()`，GPU active 时调用
  renderer.restore_reset；
- `lib.rs::restore`：
  - 输出 `[LIFECYCLE] restore begin`；
  - 调用 `gpu::restore_reset()`；
  - 输出 `[LIFECYCLE] restore complete`；
  - 返回 1；
- host 冒烟增加 `restore()==1` 检查。

预期：restore 调用后 GPU 队列空闲、帧限速 baseline 清零，下一帧不会沿用
旧 pacing 间隔；生命周期日志与零售前缀一致。

### 2.62.3 遗留

- 我方未有可中止的 “started/acquired” 帧状态机（渲染器在 end_frame 前不会
  submit/acquire），因此未实现零售 0x100370C0 的 abandoned/orphaned 分支与
  swapchain rebuild；仅以等待 idle + pacing baseline 清零对应普通路径；
- post-restore trace arming（dword_110B3A18 事件计数）未实现。

### Batch 61 修复记录

#### Fix-053 THRASH_restore 生命周期重置

见上。

## 2.63 Batch 62：FrontEndStretch 生效条件对齐（已审，2026-12-17）

### 2.63.1 证据

- 零售 `0x100042B0` 把 `[Display] FrontEndStretch` 读入
  `byte_110990E5`；
- `0x10020D20`（THRASH_setvideomode）中：
  ```
  v12 = byte_110990E5 != 0 && a1 == 1 && v3 == 640 && v4 == 480 && v11 == 0
  ```
  其中 `v11 = dword_110CF2F4`（race-widescreen latch）；
  `byte_11095A67 = v12`（FrontEndStretch 生效标志）；
- 我方此前 `gpu.rs::layout` 用 `FRONTEND_STRETCH && mode_w<=800 && mode_h<=600`，
  会把 mode 800x600 等也拉伸，与零售仅 mode1 640x480 不符。

### 2.63.2 Fix-054 FrontEndStretch 条件

- `gpu.rs::layout` 改为：
  `FRONTEND_STRETCH && MODE_INDEX == 1 && mode_w == 640 && mode_h == 480`；
- 保持 `stretch` 时 viewport 铺满整个窗口；其他 mode 仍用等比 fit/letterbox；
- 64-bit host / i686 编译通过。

预期：只有 mode index 1 且 640x480、配置 FrontEndStretch=1 时前端全屏拉伸；
800x600 等其他前端分辨率恢复等比适配，与零售 byte_11095A67 条件一致。

### 2.63.3 遗留

- 零售条件还要求 `dword_110CF2F4 == 0`（race widescreen latch）；我方尚未
  维护该 latch，mode1 640x480 下通常为 0（3*640 == 4*480），但若从其他模式
  切换且 latch 残留，行为可能不同（F72/F88）；
- 未实现零售 setvideomode 的非法 mode 回退（a2 1..3 选 8/16/32bpp 的
  640x480 fallback）。

### Batch 62 修复记录

#### Fix-054 FrontEndStretch 条件对齐

见上。

## 2.64 Batch 63：race-widescreen latch 建模（已审，2026-12-17）

### 2.64.1 证据

- 零售 `0x10020D20` 在 Widescreen（`byte_11098281`/`byte_11098331`）开启时：
  - `v7 = 3*logicalW > 4*logicalH`；
  - `v8 = mode in {2,4,20}`；
  - 当 `v8 || v7` 时 `dword_110CF2F4 = 1`（InterlockedExchange），并清
    `dword_11099118`；
  - `byte_11095A67`（FrontEndStretch）要求 `dword_110CF2F4 == 0`；
  - `sub_10004420()`（native race widescreen）要求 Widescreen &&
    dword_110CF2F4 && 3*logicalW > 4*logicalH；输入 native 缩放依赖该值；
- 我方 Fix-054 只按 mode1/640x480 判断 FrontEndStretch，未维护 latch；
  `race_mouse_mapping` 也直接按 WIDESCREEN+aspect 判断，未走 latch。

### 2.64.2 Fix-055 race latch

- `gpu.rs` 新增 `RACE_WIDESCREEN_LATCH`（AtomicBool，对应
  dword_110CF2F4）；
- `set_mode(width,height)`（setvideomode 路径）：
  - `wide_mode = index in {2,4,20}`；
  - `aspect_wide = 3*w > 4*h`；
  - 当 WIDESCREEN 且 (wide_mode || aspect_wide) 时置 latch=true；
- `layout` 的 FrontEndStretch 条件追加 `!RACE_WIDESCREEN_LATCH`；
- `race_mouse_mapping()` 追加 latch 条件（等价于 sub_10004420）；
- 保留 latch 初始 false 与非 widescreen 模式不主动清除的近似（见遗留）。

预期：进入指定宽屏/超宽模式后 race latch 置位；frontend 拉伸不再在 latch
残留时误启用；native 输入缩放条件与零售 sub_10004420 结构一致。

### 2.64.3 遗留

- 零售在部分模式切换路径可能清除 latch（见 0x10020D20 的
  `dword_11099118` 计数/条件分支），我方尚未完整移植该条件与计数器；
- latch 持久化跨模式切换的边界行为仍需实机日志核对。

### Batch 63 修复记录

#### Fix-055 race-widescreen latch 建模

见上。

## 2.65 Batch 64：THRASH_setvideomode 非法模式回退（已审，2026-12-17）

### 2.65.1 证据

- 零售 `0x10020D20`：
  - 若 `a1` 在 1..0x2C 且表项非空，使用表项 width/height/bpp；
  - 否则：
    - 若 `a2` 在 1..3，bpp = `dword_10078E04[a2]`（DLL 数据确认
      `[0,8,16,32]`），否则 bpp=32；
    - width/height 固定 640x480；
    - 仍继续设置 active mode、写逻辑宽高、返回 1（不是返回 0）；
- 我方此前对 mode==0/越界/空表项直接返回 0，与零售回退行为不一致。

### 2.65.2 Fix-056 setvideomode 回退

- `lib.rs::setvideomode(mode,pending,depth)`：
  - 合法表项使用原 width/height/bits/format；
  - 否则按 `pending` 1/2/3 选 8/16/32bpp，默认 32bpp；
  - fallback 为 640x480；format 按零售规则：
    - 32bpp → 6；15bpp → 3；其他（8/16/24）→ 4；
  - 后续 persistence（2..=44）、gpu::set_videomode、State.format/bits/
    resize 和返回 1 均在 fallback 下继续执行；
- 合法 mode 路径保持原行为。

预期：游戏传入非法/空表模式时，驱动按零售 640x480 + 参数 bpp 回退并
正常更新逻辑模式/窗口，不再返回 0 中断游戏流程。

### 2.65.3 遗留

- 零售还会更新 `dword_1008CF64`、写 `dword_1008F0F0` 表字段、做 surface
  caps/mode reuse 判断；我方由 gpu/renderer 路径近似；
- fallback 路径未写 mode index 的持久化（零售 sub_1001EE60 传 null 表项，
  不改写配置）。

### Batch 64 修复记录

#### Fix-056 setvideomode 模式回退

见上。

## 2.66 Batch 65：清理非零售 MAD 死代码（已审，2026-12-17）

### 2.66.1 证据

- Fix-045 后 MAD presenter 已在 retail call-site 0x4E8A9D 安装，
  `present_movie` 直接完成 YUY2→RGB565→GPU upload；
- `mad.rs` 中旧的 `movie_helper(dest)` / `present_dest` 只被
  `NFS4_MAD_OVERLAY` 调试开关引用，从未被安装的 trampoline 调用；
  它们读取假定 640x480/2bpp 的 CPU surface 并手工缩放阴影，属于非零售
  遗留路径（F63）；
- `MOVIE_PRESENT`、`GAME_WIDTH/HEIGHT/FORMAT`、`ORIGINAL_PRESENT` 常量随
  函数入口 hook 移除后不再使用。

### 2.66.2 Fix-057 清理

- 删除 `mad.rs` 的 `movie_helper`、`present_dest` 及上述未使用常量；
- 保留 `present_movie`、`trampoline`、call-site patch、`ensure_yuv_tables`、
  `call_yuv_row`、文件探针等实际运行路径；
- i686/64-bit 编译通过，host 冒烟通过。

预期：不再保留未安装的旧 CPU present 调试路径，减少与零售架构的差异和
误用风险；实际 MAD 呈现仍走 Fix-045 的 call-site trampoline。

### Batch 65 修复记录

#### Fix-057 清理非零售 MAD 死代码

见上。

## 2.67 Batch 66：unlockwindow 的额外呈现副作用收敛（已审，2026-12-17）

### 2.67.1 证据

- 零售 `_THRASH_unlockwindow@4` 与 `_THRASH_selectdisplay@4` 同址
  `0x10020290`：只返回 1，不调用呈现/不接触 swapchain；
- 我方 `unlockwindow` 此前在 CPU shadow 非零时调用 `present_current()`，
  在 GPU 渲染器激活时会额外提交一帧；旧日志显示游戏启动阶段只调用过
  两次 lock/unlock，不构成每帧行为，但仍与零售副作用不一致；
- 我方 CPU fallback（GPU 未激活）仍需要把 shadow 显示出来。

### 2.67.2 Fix-058 unlockwindow GPU 路径无额外呈现

- `lib.rs::unlockwindow`：
  - 保留日志与返回 1；
  - 仅在 `#[cfg(windows)] && !gpu::is_active()` 时检查 shadow 非零并调用
    `present_current()`（CPU fallback 路径）；
  - GPU 渲染器激活时不再额外呈现，遵循零售无副作用语义。

预期：GPU 模式下 unlockwindow 只记录日志并返回 1，帧呈现完全由游戏后续
THRASH 绘制/pageflip 完成；CPU fallback 仍可显示 shadow 内容。

### Batch 66 修复记录

#### Fix-058 unlockwindow GPU 路径去除额外呈现

见上。

## 2.68 Batch 67：VK_EXT_full_screen_exclusive 支持（已审，2026-12-17）

### 2.68.1 证据

零售 `0x100238B0`：
- 当实例支持 `VK_EXT_full_screen_exclusive` 时在加载器日志请求该扩展
  （`VK_KHR_surface` 基础上依赖 `VK_KHR_get_surface_capabilities2`）；
- 设备扩展列表包含 `VK_EXT_full_screen_exclusive`，创建设备后
  `vkGetDeviceProcAddr` 获取 `vkAcquireFullScreenExclusiveModeEXT` /
  `vkReleaseFullScreenExclusiveModeEXT`；
- `0x100249E0`：WindowMode=4 且扩展可用、`0x10023710` surface caps2 查询
  支持 FSE 时，交换链创建使用 `VkSurfaceFullScreenExclusiveInfoEXT`
  （`VK_FULL_SCREEN_EXCLUSIVE_ALLOWED`）+ `VkSurfaceFullScreenExclusiveWin32InfoEXT`
  （hmonitor）；创建成功后 acquire，失败则尝试备用 present mode / borderless；
- `0x10025D80`：释放 FSE 并记录 `[WINDOW] exclusive release result=%d.`；
- 我方此前 WindowMode=4 直接 fallback borderless，从未启用 FSE。

### 2.68.2 Fix-059 FSE 扩展与生命周期

- `nfs4-gfx/src/renderer.rs`：
  - 新增 `FULLSCREEN_EXCLUSIVE_REQUESTED` 与
    `set_fullscreen_exclusive_requested(bool)`；
  - Win32 实例创建：若实例扩展同时存在 `VK_KHR_get_surface_capabilities2`
    与 `VK_EXT_full_screen_exclusive`，启用两者；
  - 设备扩展：若实例可用且设备支持，启用
    `VK_EXT_full_screen_exclusive`；
  - `create_swapchain` 新增 `fse_hwnd` 参数：非零时构造
    `SurfaceFullScreenExclusiveWin32InfoEXT`（`MonitorFromWindow(...,2)`）和
    `SurfaceFullScreenExclusiveInfoEXT(ALLOWED)` 的 pNext 链；
  - 创建后调用 `acquire_full_screen_exclusive_mode`，成功记录
    “full-screen exclusive active”，失败记录 warning 并保持 borderless fallback；
  - 新增 `release_fullscreen_exclusive()` / `acquire_fullscreen_exclusive()`，
    在 `recreate_swapchain`、`replace_win32_window` 和 Drop 中先 release，
    再创建/销毁 swapchain 并重新 acquire；
  - Renderer 新增 `hwnd`、`fse_supported`、`fse_active` 字段；
- `nfs4-thrash-driver`：
  - `win32.rs` 新增 `window_mode()` getter；
  - `gpu.rs::ensure` 调用 `nfs4_gfx::set_fullscreen_exclusive_requested(window_mode()==4)`；
  - `nfs4-gfx/src/lib.rs` 重导出 setter。

预期：`[Display] WindowMode=4` 且驱动支持 FSE 时按零售请求独占全屏，
创建/重建/切换窗口后重新 acquire及释放；驱动不支持时保持 borderless
fallback 并日志告警。

### 2.68.3 遗留

- 未实现 `0x10023710` 的 surface caps2 兼容查询（`GetPhysicalDeviceSurfaceCapabilities2KHR`
  with FSE Win32 info）与 `0x10025C10` 的备用 present mode/重建回退；
- 未实现 `0x100249E0` 的 acquire 失败前景窗口重试（-3 时等待 250ms）；
- host（SDL）路径不请求 FSE。

### Batch 67 修复记录

#### Fix-059 VK_EXT_full_screen_exclusive 支持

见上。

## 2.69 Batch 68：纹理上传 staging 环溢出保护（已审，2026-12-17）

### 2.69.1 证据

- 零售纹理上传使用 8 个 upload slot（每 slot 2048 KiB）并在 slot 上建
  command buffer/fence；单帧可分批提交（0x1002C430/0x10034F40），不会让
  未提交的纹理数据相互覆盖；
- 我方 `Renderer::upload_image` 使用单一 16 MiB staging buffer + cursor：
  - cursor 越界时直接 `upload_cursor = 0` 覆盖；
  - 若此时 `pending_uploads` 仍有尚未在 command buffer 中记录的纹理数据，
    之前的 `PendingUpload` 仍指向被覆盖的区间 → 纹理内容损坏；
  - 即使 pending 为空，直接回绕也可能覆盖上一帧仍在执行的 upload read
    （共享 staging buffer），需要先保证 GPU 不再读旧数据。

### 2.69.2 Fix-060 staging 溢出/回绕安全

- `upload_image` 越界处理：
  - `pending_uploads.is_empty()`：先 `vkDeviceWaitIdle`，再把 cursor 置 0
    复用 staging buffer；
  - `pending_uploads` 非空：先 `vkDeviceWaitIdle`，按 4 MiB 粒度扩到
    `max(cursor+size, 2*旧容量)`，新建 TRANSFER_SRC buffer，复制已暂存的
    prefix（cursor 字节），替换并销毁旧 buffer；所有 PendingUpload offset
    保持有效，不丢数据；
- 其余上传/记录/ready 逻辑不变（Fix-034）。

预期：大加载批次（>16MiB 待上传纹理）不再因 ring 回绕覆盖未记录数据或
与上一帧 GPU 读取竞争；小批次行为不变，不会无谓扩容。

### 2.69.3 遗留

- 仍未实现零售 8-slot 每 slot 独立 fence/command buffer 的异步上传模型；
  扩容后 staging buffer 容量只增不减，极端加载场景可能占用较大 host
  memory，后续可改为分批同步 flush。

### Batch 68 修复记录

#### Fix-060 纹理上传 staging 环溢出保护

见上。


## 2.70 Batch 69：审计状态汇总文档（已审，2026-12-17）

- 新增 `docs/DRIVER_AUDIT_STATUS.md`：
  - 汇总审计覆盖范围、可复核产物、导出层状态；
  - 由 `DRIVER_AUDIT.md` 自动提取 Fix-001..Fix-060 索引；
  - 列出当前未关闭的高/中/低风险差异集群（F35/F36/F39/F40/F45/F49/F50/F51/F56/F58/F59/F61/F64/F72/F77/F78/F82/F83/F84/F85/F89/F90/F91/F92/F93 等）；
  - 记录最新验证矩阵（driver 6 passed、gfx 9 passed、i686 check、64-bit host 冒烟、i686 host check）。
- 早期 §2.1 的 Batch1 导出表为历史基线，后续 Batch 41/52/60 等已补齐对应导出；当前准确状态以本状态文档与各 Batch 记录为准。

## 2.71 Batch 70：mode1 pacer pending flags 建模（已审，2026-12-17）

### 2.71.1 证据

- 零售 mode1 64Hz pacer `0x10007A00` 仅当 `byte_1008C5DC !=0`、
  `dword_1008CF64==1` 且三个 pending 标志都为 0 时返回真：
  - `dword_11098320`（pre-context hook 0x10019CC0 设置；默认未安装
    interpolation hook 时为 0）；
  - `dword_110990F8`（load-slide pending）；
  - `dword_110B3894`（load/mode transition pending）；
- 写入点：
  - `THRASH_clearwindow`（0x1001E230）：load-slide 检测成功时同时置
    `110990F8`/`110B3894`=1；否则若 `110B3894` 非零则清 0；
  - `THRASH_pageflip`（0x1001FFB0）：清 `11098320`/`110990F8`；
    load-slide 返回地址检测可置 `110B3894`；
  - `THRASH_setvideomode`（0x10020D20）：清 `110B3894`/`110990F8`；
  - `THRASH_sync(0)`（0x10021320）：`sub_1001E0A0()!=0` 时置
    `110B3894`=1；
- 我方此前仅用 `LOAD_PHASE` 启发式（setvideomode/绘制数阈值），
  未维护两个 pending 标志。

### 2.71.2 Fix-061 pending flags

- `gpu.rs` 新增 `PENDING_LOAD`/`PENDING_MODE`：
  - `clearwindow_pending_flags(load_slide)`：load-slide 时置两者=1，
    否则若 MODE=1 清 MODE；
  - `sync0_pending_mode()`：若 LOAD_PHASE/PENDING_* 活跃则置 MODE=1；
  - `clear_pending_flags()`：pageflip 与 setvideomode 清两者；
  - `current_frame_limit()` 的 loading 条件改为
    `LOAD_PHASE || PENDING_LOAD || PENDING_MODE`；
- `lib.rs`：
  - `clearwindow_impl` 调用 `gpu::clearwindow_pending_flags(load_slide)`；
  - `setvideomode` 开头调用 `gpu::clear_pending_flags()`；
  - `sync(0)` 调用 `gpu::sync0_pending_mode()`（kind!=0 仍 wait idle）；
- `dword_11098320`（pre-context）因我方未安装对应 interpolation hook 保持
  0，与零售默认未安装 hook 时一致。

预期：load-slide/模式切换期间 clearwindow/pageflip/sync 会按零售语义更新
pending 标志，mode1 pacer 在 pending 非零时不施加 64Hz 限速；pageflip/
setvideomode 后标志清零，pacer 恢复。

### 2.71.3 遗留

- 未实现 pre-context hook 的 11098320 写入（依赖 F82/F89 的 hook 安装）；
- 未实现 0x10007A70 的 waitable timer/QPC 预测细节；
- `sub_1001E0A0` 精确 load-slide 判定采用 LOAD_PHASE/pending 近似。

### Batch 70 修复记录

#### Fix-061 mode1 pacer pending flags 建模

见上。

## 2.72 Batch 71：pre-context pending 条件轮询（已审，2026-12-17）

### 2.72.1 证据

- 零售 `0x10019CC0`（由 pre-context interpolation hook `0x10019D60` 调用）：
  ```
  if (dword_1008CF64 == 1 && MEMORY[0x828FE8] == 0) {
      dword_110B3894 = 0;
      dword_11098320 = 1;
  }
  ```
- `0x1001B4A0` 在 `byte_110984B4 || byte_11098287 || byte_110A5144 ||
  byte_110B3916 || byte_11098281` 任一非零时安装该 hook；默认
  `byte_11098281`（Widescreen）=1，因此默认安装；
- 我方未安装 pre-context hook，Batch70 假设 `dword_11098320` 恒为 0；
  默认 Widescreen=1 时这会与零售不符。

### 2.72.2 Fix-062 precontext pending 轮询

- `gpu.rs::precontext_pending()`（x86 Windows）：
  - WIDESCREEN 开启且 `MODE_INDEX == 1` 且
    `patches::game_global_u32(0x828FE8) == Some(0)` 时返回 true；
  - 对应零售 hook 将 dword_11098320 置 1 的效果（等价于 mode1 pacer 遇到
    pending 时不限速）；
- `current_frame_limit()` 的 loading/pending 条件追加 `precontext_pending()`；
- 其他平台返回 false。

预期：默认 Widescreen + mode1 下，若游戏全局 0x828FE8==0，pacer 与零售
pre-context hook 行为一致跳过 64Hz 限速；该全局非 0 时恢复原有 pacer 路径。

### 2.72.3 遗留

- 未实际安装 0x10019D60 hook 及 0x10019C30/0x1002A860/0x10019D50/0x10014210
  调用链（F56/F82/F89）；
- 轮询点仅在 current_frame_limit（present 时），零售 hook 在 pre-context
  每帧更新；两者在帧内变化时序上可能有一帧差异。

### Batch 71 修复记录

#### Fix-062 pre-context pending 条件轮询

见上。

## 2.73 Batch 72：state 7 FILTER_MODE 恢复 write-only 语义（已审，2026-12-17）

### 2.73.1 证据

- 零售 `0x10020490` state 7（FILTER_MODE）：只写 0x400 状态缓存，没有渲染
  读取者；
- 零售 `0x1002F820:383-476` 创建的两个 sampler：
  - `dword_110971C0`（repeat）：日志 `linear, anisotropy=..., max=...`；
  - `qword_11095B18`（clamp）：日志 `linear, anisotropy=...`；
  两者 mag/min 都是 linear；采样器选择只由 state 13 的 repeat/clamp 控制；
- 我方 `thrash.rs` state 7 分支此前把值映射成 `set_point_filter`，属于
  零售不存在的额外行为（F17/F34）。

### 2.73.2 Fix-063 state 7 write-only

- `nfs4-gfx/src/thrash.rs` state 7 分支改为仅更新
  `state.texture_filter_linear` 缓存，不再调用 `renderer.set_point_filter`；
- `Renderer::set_point_filter` / `ThrashDriver::set_point_filter` 保留给
  64-bit host engine 直接控制 HUD/字体采样（host 是多处显式调用，不经过
  retail setstate path）；
- 零售 x86 game 的纹理采样恢复“linear + repeat/clamp”与零售一致。

预期：游戏通过 setstate 7 发送 0/1 不再改变 GPU sampler；仅 state 13
（repeat/clamp）切换采样器地址模式；host engine 的 point HUD 增强不受影响。

### Batch 72 修复记录

#### Fix-063 state 7 FILTER_MODE write-only

见上。

## 2.74 Batch 73：HUD 4:3 reflow 常量缩放（已审，2026-12-17）

### 2.74.1 证据

- 零售 `0x1001B4A0` 在 Widescreen（`byte_11098331`）开启时安装 HUD reflow
  hook 到游戏 call-site `0x4CE7AB`，`0x10019E70` 先调用原游戏函数再调用
  `sub_10004F30(1)`；
- `0x10004F30` 逻辑（已逐行读取）：
  - 条件：Widescreen && `3*w > 4*h`；scale = `h*4/(w*3)`；
  - 读取游戏 `0x853A98/0x853A9C` 必须等于逻辑 w/h，否则跳过；
  - Tach（0x100047E0）：校验 0x599953/0x599997/0x59999B 原生常量
    `0.0015625 / 21.333334 / 4.0`，只把 innerW 按 scale 缩放，length/needle
    写回原值；
  - Speedometer（0x10004B30）：校验 0x4D3458 指令签名
    (`dword==0x98CB05D9`、byte@0x4D345C==0x59) 与 0x5998CB 原生
    0.0015625，写回 `orig*scale`；
  - Event text（0x10004DB0）：0x59F8D6 原生 auto scale (0,1] 保存并按
    logical w/h 变化写回 `orig*scale`；
  - Font：0x7CB084/0x7CB088 乘 scale；0x7CB0BC 起 16×5×32 字节字体度量
    表按 5 段中心权重重排（[0.33,0.67] 以 0.5 为中心，>0.67 以 1.0 为中心，
    <0.33 从 0 直接缩放）；
  - 非宽屏分支恢复 Tach/Speedometer/Event native 值（字体表不恢复）。
- 我方此前未实现任何 HUD reflow/签名校验（F83/F84）。

### 2.74.2 Fix-064 HUD reflow 模块

- 新增 `crates/nfs4-thrash-driver/src/hud.rs`（x86 Windows）：
  - 实现 Tach/Speedometer/Event/Font 的签名校验与缩放逻辑；
  - 用 Mutex<HudState> 保存原始值/上次 logical 尺寸，行为与零售 a1=0
    路径一致（pageflip 调用 force=false，尺寸不变时快速返回）；
  - `patches.rs` 新增 `game_set_u32_protected`（VirtualProtect 写
    .rdata 常量）；0x7CB084/88/表使用直接写（零售同样直写）；
  - 非宽屏分支恢复 tach/speed/event 并重置缓存；
- `gpu.rs` 新增 `widescreen_enabled()` getter；
- `lib.rs::pageflip` 在 x86 下先调用
  `hud::reflow(gpu::widescreen_enabled(), mode_size, false)`；
- 未安装游戏 call-site hook，改为每次 pageflip 幂等调用（尺寸变化才执行
  缩放），避免在未验证 hook 时序前改写游戏指令。

预期：Widescreen=1 且逻辑分辨率 >4:3 时，Tach innerW、Speedometer 表盘宽、
Event auto scale、Font 单位/字体表按零售公式缩放；签名不符时跳过并记录
[HUD] 错误日志；切回 4:3/关闭 Widescreen 时恢复 tach/speed/event。

### 2.74.3 遗留

- 未安装 0x4CE7AB hook；调用点在 pageflip 而非 HUD position load 之后，
  极端情况下首帧 HUD 位置可能使用旧常量（下一帧生效）；
- 字体表在非宽屏分支未恢复（与零售 0x10004F30 一致，但游戏是否能自行
  恢复取决于游戏逻辑）；
- 零售 `0x10004F30` 的 a1=1 强制路径未使用（改 force=false 以保持幂等）。

### Batch 73 修复记录

#### Fix-064 HUD 4:3 reflow 与常量签名校验

见上。

## 2.75 Batch 74：HUD reflow call-site hook 安装（已审，2026-12-17）

### 2.75.1 证据

- 零售 `0x1001B4A0` 在 `byte_11098331`（Widescreen）非零时检查：
  - `MEMORY[0x4CE7AB] == 0xE8`，`MEMORY[0x4CE7AC] == 0x1B60`
    （即 `call 0x4D0310`）；
  - 通过 `0x10001220` 把该 call 重定向到 `sub_10019E70`；
- `sub_10019E70` 汇编：
  ```
  call ds:dword_10078EA4   ; 原 0x4D0310
  pushf / pusha
  push 1
  call sub_10004F30
  add esp,4 / popa / popf
  ret
  ```
  即每次游戏 HUD 布局初始化（0x4CE720 → 0x4D0310 完成后）以 a1=1 调用 reflow；
- 我方 Batch73 仅在 pageflip 调 `hud::reflow(force=false)`，若游戏在
  track/菜单切换时重置 HUD 字体常量（0x4CE720/0x4D0310），我方可能因
  layout_w/h 未变而不再缩放。

### 2.75.2 Fix-065 HUD hook

- `hud.rs` 新增 `install_hook()`（x86 Windows）：
  - 检查 0x4CE7AB 字节为 E8 且 rel32 指向 `0x4D0310`；
  - `VirtualAlloc` 生成 trampoline：
    `call original` → `pushfd/pushad` → `call hud_reflow_hook` →
    `popad/popfd/ret`；
  - `VirtualProtect` 改写 call-site rel32 到 trampoline，并 FlushInstructionCache；
  - `hud_reflow_hook` 调用 `reflow(widescreen, mode_size, force=true)`，
    与零售 a1=1 语义一致；失败时记录 `[HUD]` 日志并保持未 hook；
- `patches.rs` 新增 `game_module_base()` 供 hook 计算游戏地址；
- `lib.rs::about` 在 Widescreen 开启时调用 `hud::install_hook()`；
- 保留 pageflip 的 `reflow(force=false)` 作为 fallback（hook 未安装或非
  Widescreen 时仍可恢复/应用）。

预期：Widescreen=1 时游戏每次重载 HUD（0x4CE720）并在 0x4D0310 后调用
驱动 reflow(force=true)，与零售 hook 时序一致；切换 track/菜单后字体和
HUD 常量重新按当前逻辑分辨率缩放。

### 2.75.3 遗留

- 我方 trampoline 不调用原函数指针 `dword_10078EA4`，直接 call 0x4D0310；
  当前游戏二进制该 call target 固定为 0x4D0310（已在检查中约束）；
- 未实现零售 `0x10001220` 的通用 trampoline 分配器/其它 hook 安装；
- 非 Widescreen 时零售不安装 hook；我方同样只在 about 的 widescreen 分支
  调用。

### Batch 74 修复记录

#### Fix-065 HUD reflow call-site hook

见上。

## 2.76 Batch 75：MAD trampoline 恢复调用原游戏 presenter（已审，2026-12-17）

### 2.76.1 证据

- 零售 `0x1001F3F0`（call-site 0x4E8A9D hook 包装器）先 `call [0x544FC0]`
  执行游戏原 presenter，再保存返回值/EFLAGS，调用
  `sub_1001F340 → 0x10029270` 上传 CPU surface；
- 我方 Fix-045 把 hook 移到 call-site 并保留 0x544FC0 原字节，但 trampoline
  仍只调用 `present_movie`，完全跳过原 presenter（F59 主要差异）；
- 游戏原 presenter 在 CPU primary surface 模式下更新游戏 CPU surface、
  mode/format 状态及 YUV 转换表初始化；这些副作用是零售 wrapper 所保留的。

### 2.76.2 Fix-066 trampoline 调用原 presenter

- `mad.rs::trampoline` 生成代码改为：
  ```
  pushad
  mov eax, [esp+28]     ; 保存的源帧 EAX
  push eax              ; present_movie 的 cdecl 参数
  call 0x544FC0         ; 原游戏 presenter
  call present_movie    ; 我方 YUY2→GPU upload
  add esp,4
  popad
  ret
  ```
- 修正两处 rel32：
  - call 原 presenter（代码偏移6，next ip 11）；
  - call present_movie（偏移11，next ip 16）；
- 恢复 `ORIGINAL_PRESENT` 常量；popad 保留调用现场。

预期：每次电影呈现与原 presenter 的 CPU surface/mode 状态更新先执行，再由
我方转换源帧并上传 GPU；其他调用路径仍不受 hook 影响（call-site hook）。
F59 的“原函数是否执行”差异关闭，F61/F64 的 CPU surface→THRASH 纹理链仍
使用我方直接 YUY2 转换替代。

### Batch 75 修复记录

#### Fix-066 MAD trampoline 调用原游戏 presenter

见上。

## 2.77 Batch 76：FPS/mode1 pacer 高精度 waitable timer（已审，2026-12-17）

### 2.77.1 证据

- 零售 `0x10004010` 初始化 waitable timer：优先
  `CreateWaitableTimerExW(..., 2, 1048578)`（高分辨率标志），失败则
  `CreateWaitableTimerW`；
- `0x10007A70`（mode1 64Hz pacer）与 `0x10007D00`（FPS 限速）在 QPC
  目标时间上调用 `SetWaitableTimer` + `WaitForSingleObject`；waitable
  timer 不可用时退化为 Sleep 循环；
- 我方 renderer FPS 限速此前直接 `std::thread::sleep`；Windows 默认
  timer 粒度约 15.6ms，1ms/64Hz 限速精度不足（retail 使用高分辨率 timer）。

### 2.77.2 Fix-067 sleep_precise

- `renderer.rs` 新增 `sleep_precise(Duration)`：
  - Windows：一次性创建 `CreateWaitableTimerExW(..., 2, 0x1F0003)`；
    失败回退 `CreateWaitableTimerW`；
  - 每次用负的 100ns 相对 due time 调用 `SetWaitableTimer` 并
    `WaitForSingleObject(INFINITE)`；失败回退 `std::thread::sleep`；
  - 非 Windows 保持 `std::thread::sleep`；
- end_frame 的 FPS/mode1 限速预算等待从 `thread::sleep` 改为
  `sleep_precise`；其他逻辑不变。

预期：Windows 下 FPSLimit/mode1 64Hz 的帧间隔等待使用高分辨率 waitable
timer，抖动显著低于默认 Sleep 粒度；高分辨率 timer 创建/设置失败时仍能
安全退化。

### 2.77.3 遗留

- 零售 0x10007A70 的 QPC 预测/相位/大间隔补偿状态机与
  `0x10007D00` 的 PresentWait 精确分支仍未逐行移植；我方仍按相邻帧预算
  等待；
- 未实现 `dword_110B3844` FPS 热键（vKey=0 本构建不会触发）。

### Batch 76 修复记录

#### Fix-067 FPS pacer 高精度 waitable timer

见上。

## 2.78 Batch 77：FSE surface caps2 支持查询（已审，2026-12-17）

### 2.78.1 证据

- 零售 `0x10023710` 在 WindowMode=4 且 FSE 扩展可用时：
  - 取 `vkGetPhysicalDeviceSurfaceCapabilities2KHR`；
  - 构造 `VkPhysicalDeviceSurfaceInfo2KHR` + `VkSurfaceFullScreenExclusiveWin32InfoEXT`
    （`MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)`）；
  - 通过 `VkSurfaceCapabilities2KHR` pNext 传入
    `VkSurfaceCapabilitiesFullScreenExclusiveEXT`，检查
    `fullScreenExclusiveSupported`；
  - 不支持则 `[WINDOW] exclusive surface query ... supported=0`，
    回退 borderless；
- 我方 Fix-059 直接尝试 acquire，未先查询 caps2；对不支持 FSE 的
  surface 会走一次失败的 acquire。

### 2.78.2 Fix-068 caps2 查询

- `renderer.rs::new_inner` 在 `fse_requested` 为真且 Win32 HWND 非零时：
  - `ash::khr::get_surface_capabilities2::Instance` 调用
    `get_physical_device_surface_capabilities2(physical, surface_info, caps2)`；
  - surface_info 的 pNext 指向
    `VkSurfaceFullScreenExclusiveWin32InfoEXT{hmonitor}`；
  - caps2.p_next 指向 `VkSurfaceCapabilitiesFullScreenExclusiveEXT`；
  - 若 `full_screen_exclusive_supported != VK_TRUE`、MonitorFromWindow=0
    或查询失败，则清 `fse_requested`，日志并保留 borderless fallback；
- 最终 `fse_supported` 以查询结果为准，避免 recreate/replace/acquire 继续尝试
  不支持 FSE 的 surface。

预期：WindowMode=4 且 surface 支持 FSE 时继续走 Fix-059 的 pNext+acquire；
不支持时不再调用 acquire，保持 borderless fallback 并记录原因。

### 2.78.3 遗留

- 仍未实现零售 `0x10025C10` 的备用 present mode/重建回退；
- 仍未实现 `0x100249E0` 在 acquire 返回 -3 时的前景窗口 250ms 重试。

### Batch 77 修复记录

#### Fix-068 FSE surface caps2 支持查询

见上。

## 2.79 Batch 78：FSE acquire 前景窗口重试（已审，2026-12-17）

### 2.79.1 证据

- 零售 `0x100249E0` 在调用 `vkAcquireFullScreenExclusiveModeEXT` 后：
  - 若返回 `-3`（VK_ERROR_INITIALIZATION_FAILED）且
    `GetForegroundWindow() != hwnd`、`IsWindowVisible(hwnd)` 且
    `!IsIconic(hwnd)`；
  - 循环 `Sleep(10)` 最多 40 次等待窗口成为前台；
  - 成功后再次调用 acquire，并记录
    `[WINDOW] exclusive foreground retry result=%d waitedMs=%u.`；
- 我方 Fix-059/068 只调用一次 acquire，失败后直接 borderless fallback。

### 2.79.2 Fix-069 FSE foreground retry

- `renderer.rs` 新增 `#[cfg(windows)] acquire_fse_with_retry(instance,device,swapchain,hwnd)`：
  - 获取 `ash::ext::full_screen_exclusive::Device`；
  - 第一次 acquire；若返回 `ERROR_INITIALIZATION_FAILED` 且窗口可见、
    非最小化、当前不是前台：
    - 最多 40 次 `Sleep(10)` 等待 `GetForegroundWindow()==hwnd`；
    - 前台后重试一次 acquire，日志 result/waitedMs；
  - 成功 true/失败 false 并记录 warning；
- 新增 user32 `GetForegroundWindow`/`IsWindowVisible`/`IsIconic` 和
  kernel32 `Sleep` 声明；
- `new_inner` 初始 acquire 与 `Renderer::acquire_fullscreen_exclusive`
  （recreate/replace）统一改为调用该 helper。

预期：WindowMode=4 且 FSE 首次 acquire 因窗口未前台失败时，等待最多 250ms
后重试一次，与零售 0x100249E0 行为一致；仍失败则安全回退 borderless。

### 2.79.3 遗留

- 未实现 `0x10025C10` 的备用 present mode 重建回退；
- 未实现 `0x10023710` 的完整 surface caps2 查询日志格式（已实现 query 本身）。

### Batch 78 修复记录

#### Fix-069 FSE acquire 前景窗口重试

见上。

## 2.80 Batch 79：universal race projection FOV hook（已审，2026-12-17）

### 2.80.1 证据

- 零售 `0x1001B4A0` 在 Widescreen 开启时把游戏 call-site `0x51A2EF`
  （`call 0x539E60`）重定向到 `sub_10019E00`；
- `sub_10019E00` 汇编：
  ```
  pushf / pusha
  push [esp+arg_0]      ; FOV 参数
  call sub_10007530
  add esp,4
  mov [esp+arg_0],eax   ; 替换 FOV
  popa / popf
  jmp [dword_10078EF4]  ; 原 0x539E60
  ```
- `sub_10007530`（反汇编确认）：
  - 仅当 `sub_10004420()`（race widescreen）为真且
    `3*w > 4*h` 时变换；
  - 若游戏全局 `0x7C3D5C !=0` 且 FOV=90/105，先将 FOV-15；
  - 仅处理 FOV∈[30,140]；
  - `half = fov*0.5*(π/180)`；
  - 调用 `sub_100659D0`（tan）、乘 `(w*3)/(h*4)`、调用
    `sub_10064420`（atan）、`*2` 转度（57.29578）；
  - 结果 clamp [30,150]，+0.5 后 `sub_10063E20`（ftol）。
- 我方此前未安装此 hook（F82），race 宽屏 FOV 不做水平角补偿。

### 2.80.2 Fix-070 universal projection hook

- 新增 `crates/nfs4-thrash-driver/src/fov.rs`（x86 Windows）：
  - `fov_reflow_hook(a1)` 按上述 tan/atan 公式变换；使用
    `gpu::race_mouse_mapping()`/`mode_size()` 等价 `sub_10004420` 与逻辑尺寸；
  - `install_hook()`：校验 0x51A2EF 为 E8 且目标 0x539E60；分配 trampoline：
    `pushfd/pushad → push [esp+0x28] → call helper → add esp,4 →
    mov [esp+0x28],eax → popad/popfd → jmp original`；
    修改 call-site rel32 并 FlushInstructionCache；
- `lib.rs` 新增 `mod fov`，`about` 的 widescreen 分支调用
  `fov::install_hook()`（与 `hud::install_hook()` 并列）。

预期：Widescreen + race (>4:3) 下游戏每次调用 0x539E60 时 FOV 参数先按
tan/atan 水平角补偿再进入原函数，与零售 0x10007530 一致；非宽屏/4:3
返回原参数；签名不匹配时跳过并记录日志。

### 2.80.3 遗留

- 尚未移植其余 camera FOV/lens hook（0x10019DA0 的 5 个相机投影 call-site、
  0x10019E20 cached finalizer、0x100068D0 Race FOV after camera setup、
  0x10007260 camera lens、0x100074A0 restore）；这些仍属 F82。
- 我方 tan/atan 使用 Rust f64 数学库，需与零售 CRT 数学函数在边界 FOV
  上做数值一致性核对（clamp 后取整一般相同）。

### Batch 79 修复记录

#### Fix-070 universal race projection FOV hook

见上。


## 2.81 Batch 80：状态文档刷新（Fix-070 后的当前状态，2026-12-17）

- `docs/DRIVER_AUDIT_STATUS.md` 重新生成，Fix 索引更新到当前最新
  Fix-070，并更新未关闭/部分关闭差异清单（HUD reflow、universal FOV、
  FSE caps2/前景重试、MAD 原 presenter、pending flags、waitable timer 等
  已完成项已从主要风险清单移除或降级为“部分”）。

## 2.82 Batch 81：THRASH_getstate CPU 状态表回退（已审，2026-12-17）

### 2.82.1 证据

- 零售 `_THRASH_getstate@4`（0x1001EE10）：`a1<0x400` 直接返回
  `dword_11097278[a1]`，否则返回 1；
- `THRASH_setstate` 在 `a1<0x400` 时总是写该表，即使渲染器尚未初始化/CPU
  fallback 路径也如此；
- 我方 `lib.rs::setstate` 在 GPU 不可用时写入 `State.states`，但
  `getstate()` 以前只查询 `gpu::getstate`，GPU 未激活时恒返回 0，读不到
  CPU 状态缓存；host 冒烟/初始化早期可能观察到差异。

### 2.82.2 Fix-071 getstate 回退

- `lib.rs::getstate`：
  - key>=0x400 返回 1；
  - 先查 `gpu::getstate`（GPU active 时来自 ThrashDriver states）；
  - GPU 未激活时回退读取 `State.states`，缺失返回 0；
- host 冒烟增加：`setstate(4,1)` → `getstate(4)==1`；
  `setstate(4,0)` → `getstate(4)==0`（无游戏窗口/CPU fallback 路径）。

预期：初始化早期与 CPU fallback 下 getstate 与 setstate 的 0x400 缓存一致；
GPU 激活后仍返回渲染器状态表值；越界仍返回 1。

### Batch 81 修复记录

#### Fix-071 THRASH_getstate CPU fallback

见上。

## 2.83 Batch 82：i686 cdylib 实际构建修复与 PE 导出校验（已审，2026-12-17）

### 2.83.1 发现

- 之前仅运行 `cargo check --target i686-pc-windows-msvc`，check 不汇编
  `global_asm!`；实际 `cargo build --target i686-pc-windows-msvc
  -p nfs4-thrash-driver --lib` 在 Perspective 解锁 stub 的
  `"jmp 0x4962EC"` 处失败（LLVM 不接受绝对地址 jmp immediate）；
- 该 stub 会在运行时由补丁 call 进入并跳回游戏 0x4962EC；绝对地址 jmp 若
  无法汇编，则整个 i686 驱动无法构建/加载，属 P0 级问题；
- 额外检查 PE 导出表（不是字符串清单）确认：
  - 零售 `vulkana.dll` 实际导出 **48** 个名字：
    47 个 `_THRASH_*@N`（42 个唯一实现名 + 5 个 @12/@24 兼容别名/stub）
    + `NFS4_GetFrameProbeStats`；
  - `DllEntryPoint` 是 PE 入口点，不在导出表中；
  - 我方此前补的显式 `DllEntryPoint` 导出是多余项。

### 2.83.2 Fix-072

- `patches.rs` Perspective 解锁 stub 末尾由
  `"jmp 0x4962EC"` 改为：
  ```
  "push 0x4962EC",
  "ret",
  ```
  push/ret 不改变标志位，保留 cmp 的 EFLAGS，且无需 clobber 寄存器；
- 移除 `lib.rs` 中多余的 `DllEntryPoint` 导出（保持与零售 PE 导出表一致）；
- 实际执行 `cargo build --target i686-pc-windows-msvc -p nfs4-thrash-driver
  --lib`：**构建成功**（cdylib 链接通过）；
- 解析 `nfs4_thrash_driver.dll` 与零售 `vulkana.dll` 的 PE export directory
  （按名字排序比较）：
  ```
  retail 48  ours 48  missing []  extra []
  ```
  导出集合完全一致。

预期：i686 驱动可实际构建为 DLL 并被游戏加载；Perspective 解锁 stub 可正确
保留条件标志跳回 0x4962EC；导出集合与零售逐名一致。

### Batch 82 修复记录

#### Fix-072 i686 实际构建修复 + 导出集合校验

见上。

## 2.84 Batch 83：无 nfs4.exe 时补丁/钩子安全化与 32-bit host 冒烟（已审，2026-12-17）

### 2.84.1 发现

- `patches.rs::game_base()` 在 `GetModuleHandleW("nfs4.exe")==0` 时回退
  `IMAGE_BASE=0x400000`；在 32-bit host 进程中 0x400000 通常属于宿主的
  自身映像，补丁函数会读取/写入错误内存甚至崩溃；
- `about`/`init`/`mad::install` 在 32-bit host（无 nfs4.exe）仍会调用
  `apply_*`/`install_*`/`patch()`，直接基于错误基址读写；
- 32-bit host 之前只做 `cargo check`，未实际运行；修复 game_base 后需要
  让所有游戏补丁在 nfs4.exe 未加载时安全 no-op。

### 2.84.2 Fix-073 无游戏模块安全化

- `patches.rs`：
  - `game_base()` 找不到 nfs4.exe 时返回 **0**（不再回退 IMAGE_BASE）；
  - 新增 `pub fn game_loaded() -> bool { game_base() != 0 }`；
  - `patch()`、`redirect_call()` 在 base==0 时直接返回 false；
  - `apply_widescreen`/`apply_graphics_bits`/`apply_perspective_availability`/
    `apply_perspective_unlock`/`apply_resolution_tiebreak`/
    `apply_movie_stream_guards`/`apply_lod_fixes` 入口 base==0 直接返回；
  - `install_smooth_clock`/`install_camera_hook`/`install_input_alignment`
    入口 base==0 返回 false；
- `mad.rs::install`：开头检查 `!patches::game_loaded()` 则记录日志并返回；
- `game_global_u32`/`game_set_u32`/`game_set_u32_protected` 已有 base==0
  安全检查，保持；
- 修复后实际运行 32-bit host：
  ```
  cargo run --target i686-pc-windows-msvc -p nfs4-thrash-host
  descriptor: signature=0x44334438 size=208 version=115 modes=44 mode1=640x480@32
  lock: data=0x... stride=2560 format=6 640x480
  ```
  全部断言通过、exit 0（无崩溃/无越界写）。

预期：32-bit host/CPU fallback 在未加载 nfs4.exe 时所有游戏补丁、hook、
MAD 安装均安全跳过；真实 nfs4.exe 进程中 `game_loaded()==true`，行为与
之前一致。

### Batch 83 修复记录

#### Fix-073 无 nfs4.exe 时补丁/钩子安全化 + 32-bit host 冒烟

见上。

## 2.85 Batch 84：universal projection FOV 数学可测试化与 x86 单测（已审，2026-12-17）

### 2.85.1 证据与目的

- 零售 `sub_10007530` 的 FOV 变换是纯数学：输入 FOV 度、逻辑宽高、
  `MEMORY[0x7C3D5C]` 选项；已由反汇编/常量核对（0.5、π/180、3/4、
  57.29578、clamp 30..150、+0.5 ftol）；
- 之前 Fix-070 的实现内嵌在 hook 中，无法在 host/x86 单测中验证；
- x86 构建修复后可以实际运行 `cargo test --target i686-pc-windows-msvc`
  （此前只跑 64-bit host 的 6 个单测，x86-only 模块的单测未执行）。

### 2.85.2 Fix-074 抽取 adjust_fov + 测试

- `fov.rs` 抽取纯函数 `adjust_fov(a1,w,h,pc_7c3d5c_nonzero)`：
  - 90/105 在选项开启时 -15；
  - 仅处理 [30,140]；
  - `half = fov*0.5*0.017453292`；`tan(half)*(w*3)/(h*4)`；
    `atan*2*57.29578`；clamp [30,150]；`+0.5` 后截断；
- `fov_reflow_hook` 保留 race_widescreen/`3*w>4*h` 条件后调用纯函数；
- 新增 `#[cfg(test)] mod tests`：
  - 4:3 `(90,640,480)` → 90；
  - 16:9 `(90,1920,1080)` → 106；`(60,1920,1080)` → 75；
  - 选项开启 `(90)->91`、`(105)->106`；
  - 越界 `20`/`141` 原样返回；
- 实际执行：
  ```
  cargo test --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib
  test result: ok. 7 passed
  ```
  其中包含新增 FOV 测试，证明 x86-only 模块可在真实 x86 目标下编译、链接并
  通过单测。

预期：FOV 数学公式与零售常量/取整边界可回归验证；x86 目标不再仅靠
`cargo check`，而可实际运行该目标的 lib 单测。

### Batch 84 修复记录

#### Fix-074 universal projection FOV 纯函数与 x86 单测

见上。

## 2.86 Batch 85：HUD reflow 数学抽取与 x86 单测（已审，2026-12-17）

### 2.86.1 证据

- `0x10004F30` 的 scale 计算：仅在逻辑分辨率 >4:3 时
  `scale = h*4/(w*3)`，有限且 0<scale<1；2.74 已逐行对照；
- 字体表 16×5 每项 +4/+12 的变换区间：
  - center=(b+d)/2 <0.33：`(b*scale, d*scale)`；
  - 0.33≤center≤0.67：`((b-0.5)*scale+0.5, (d-0.5)*scale+0.5)`；
  - center>0.67：`(1-(1-b)*scale, 1-(1-d)*scale)`；
- 这些是纯数学分支，之前内嵌在读写游戏内存的 `reflow()` 中无法单测。

### 2.86.2 Fix-075 抽取 reflow_scale / remap_font_segment

- `hud.rs` 新增纯函数：
  - `reflow_scale(w,h) -> Option<f32>`：w/h 非零、`3*w>4*h`、
    finite 且 0<scale<1，否则 None；
  - `remap_font_segment(b,d,scale) -> (f32,f32)`：三区间映射；
- `reflow()`/`font_reflow()` 改为调用这两个纯函数（行为不变）；
- 新增 x86 单测：
  - `reflow_scale(1920,1080)=0.75`、`(1280,720)=0.75`、
    `(640,480)=None`、`(0,1080)=None`；
  - remap：`(0,0.2)->(0,0.15)`、`(0.4,0.6)->(0.425,0.575)`、
    `(0.8,1.0)->(0.85,1.0)`（scale 0.75）；
- 实际执行：
  ```
  cargo test --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib
  test result: ok. 8 passed
  ```
  （64-bit host lib 仍 6 passed；x86-only 测试新增 1 项，x86 总计 8）。

预期：HUD 4:3 scale 与字体度量三段重排公式可回归验证；重构未改变
`reflow()` 对游戏全局的读写顺序/条件。

### Batch 85 修复记录

#### Fix-075 HUD reflow 纯函数与 x86 单测

见上。

## 2.87 Batch 86：CPU fallback 纹理句柄初始化/重置（已审，2026-12-17）

### 2.87.1 证据

- 零售 `THRASH_talloc` 使用全局 `dword_1008F87C`（初始/`treset` 后为
  4096），分配时 pre-increment 后作为句柄，首个句柄为 4097；
- 零售 `THRASH_treset` 清空纹理表并重置句柄计数为 4096（下一次 talloc
  仍得 4097）；
- 我方 `gpu.rs` GPU 路径已按 4097/重置 4097 处理，但 `lib.rs` 的 CPU
  fallback：
  - `State::new().next_texture` 初始为 1（首个 talloc 返回 1，与零售 4097
    不同）；
  - `THRASH_treset` 在 GPU 不可用时只返回 1，未清空 `textures`/
    `current_texture`，也未重置 `next_texture`。

### 2.87.2 Fix-076

- `State::new()` 的 `next_texture` 初始值改为 4097；
- `lib.rs::treset` 在 `gpu::treset()` 不可用/返回 false 时：
  - `textures.clear()`；
  - `current_texture=0`；
  - `next_texture=4097`；
- host 冒烟增加（CPU fallback 路径）：
  ```
  talloc(4,4,6,0,0) == 4097
  treset() == 1
  talloc(4,4,6,0,0) == 4097
  ```
  64-bit 与 32-bit host 均通过。

预期：无 GPU 的 CPU fallback 下首次 talloc 与 treset 后的句柄均为 4097，
treset 清空旧纹理记录，与零售 `THRASH_talloc`/`THRASH_treset` 句柄生命周期
一致。

### Batch 86 修复记录

#### Fix-076 CPU fallback tslot 初始值/treset 清理

见上。

## 2.88 Batch 87：CPU fallback 纹理解码与零售/GPU 对齐（已审，2026-12-17）

### 2.88.1 证据

- 零售 `sub_10031E10`（以及我方 `gpu.rs::decode_texture`）规则：
  1. 若 palette 指针非空：无论格式，源像素按 8-bit 索引读 palette
     （0xAARRGGBB），输出 RGBA；
  2. 无 palette：fmt 1/2 = 8-bit 灰度不透明；fmt 3/5 = A1R5G5B5
     （bit15 alpha，5->8 用 `(x*255+15)/31`）；
  3. fmt 6 = 4bpp（源 BGRA）；fmt 7 = A4R4G4B4；fmt 8 = A4L4；
     fmt 9 = 8-bit 灰度 alpha=自身；
  4. 其余格式（4/11/未知）= R5G6B5 不透明（6->8 用 `(x*255+31)/63`）；
- 我方 CPU fallback `lib.rs::tupdate` 之前使用另一套转换：
  - 无 palette 支持；
  - fmt 5 错当 24bpp、fmt 11 错当 A1R5G5B5、fmt 9 落入 4bpp copy；
  - 5/6 bit 扩展未做舍入（`<<3` 而非 `(x*255+15)/31`）；
  - 仅 GPU 路径使用正确 `decode_texture`。

### 2.88.2 Fix-077 CPU fallback 解码器

- `lib.rs` 新增 `decode_cpu_texture(fmt,w,h,pixels,palette)`（输出 BGRA，
  与 CPU 光栅器采样约定一致）：
  - palette 非空优先；
  - fmt 1/2/3/5/6/7/8/9 与默认 R5G6B5 全部按零售分支；
  - 使用 `expand5_cpu((x*255+15)/31)`、`expand6_cpu((x*255+31)/63)`；
  - fmt 6 原样复制 BGRA；其他未知格式走 R5G6B5；
- `tupdate` CPU fallback 改为调用该函数并替换 `tex.pixels`；
- 新增 `cpu_texture_tests::cpu_decode_matches_retail_formats_bgra`：
  - fmt 3/5/4/11/1/2/9/6 及 palette 优先级；
  - 校验 BGRA 输出顺序与舍入值（fmt11 0x8000 -> R=132 等）；
- 64-bit lib 测试 7 passed；x86 lib 测试 9 passed。

预期：无 GPU/CPU fallback 下纹理解码与 GPU `decode_texture`/零售
`sub_10031E10` 一致（仅字节序按 CPU 采样器使用 BGRA），palette/格式/扩展
舍入不再有差异。

### Batch 87 修复记录

#### Fix-077 CPU fallback 纹理解码对齐

见上。

## 2.89 Batch 88：CPU fallback tfree 清理绑定纹理（已审，2026-12-17）

### 2.89.1 证据

- 零售 `THRASH_tfree` 调 `sub_100338D0(handle)`：释放/移除纹理记录，
  并在 `dword_1008BD0C == handle` 时调用 `sub_10033890(nullptr)` 清除
  当前绑定纹理；
- 我方 `gpu.rs::tfree` 已做纹理表移除与 current_handle 清除；
- 但 `lib.rs::tfree` CPU fallback 之前只调用 `gpu::tfree` 后直接返回 1，
  未从 `State.textures` 移除，也未在 `State.current_texture` 匹配时清零；
  无 GPU/host 冒烟下释放纹理后仍保留失效记录/绑定。

### 2.89.2 Fix-078

- `lib.rs::tfree(handle)` 在 `handle != 0` 时：
  - `state().lock().textures.remove(&handle)`；
  - 若 `current_texture == handle`，设为 0；
  - 仍返回 1（与零售无论是否存在都返回 1 一致）；
- `tfree(0)` 不触碰绑定状态（零售 `sub_100338D0` 对 a1==0 直接返回）。

预期：CPU fallback 释放纹理后记录从表移除；若释放的是当前绑定纹理则解除
绑定；空句柄/不存在句柄仍安全返回 1。

### Batch 88 修复记录

#### Fix-078 CPU fallback tfree 清理

见上。


## 2.90 Batch 89：状态文档刷新至 Fix-078（2026-12-17）

- 重新生成 `docs/DRIVER_AUDIT_STATUS.md`：
  - 修复索引更新到 Fix-078；
  - 导出层改为实际 PE export directory 验证结果（零售/我方均 48 个名字、逐名一致；
    `DllEntryPoint` 非导出）；
  - 补充 i686 实际构建、i686/64-bit host 冒烟、x86 lib 单测状态；
  - 风险清单同步：HUD reflow/FOV/FSE/前景重试、MAD 原 presenter、pending flags、
    waitable timer、CPU fallback 纹理解码/句柄生命周期等已实现项降级。

## 2.91 Batch 90：setstate 4/7 清除 mode pending 标志（已审，2026-12-17）

### 2.91.1 证据

- 零售 `_THRASH_setstate@8`（0x10020490）开头：
  `if ((a1==4 || a1==7) && dword_110B3894 != 0 && sub_1001E0A0()==0)
  dword_110B3894 = 0;`
  即非 load-slide 阶段设置深度测试/深度写状态时清除 mode/load pending；
- 我方 Fix-061 用 `PENDING_MODE` 近似 `dword_110B3894`，但 `setstate`
  未实现该清除条件，导致从 load 过渡回普通渲染时 mode1 pacer 可能仍认为
  处于 pending。

### 2.91.2 Fix-079

- `gpu.rs` 新增 `maybe_clear_pending_mode_on_state(key)`：
  - key==4 或 7；
  - `PENDING_MODE` 为真；
  - 当前不在 `LOAD_PHASE`；
  - 则清除 `PENDING_MODE`；
- `lib.rs::setstate` 在日志后调用该函数（Windows 路径）。

预期：退出 load-slide 后首次设置深度测试/写状态（4/7）清除 pending mode，
mode1 pacer 立即恢复正常 64Hz 边界，与零售 0x10020490 一致；load-slide 中
设置 4/7 不会提前清除（`sub_1001E0A0()!=0`）。

### Batch 90 修复记录

#### Fix-079 setstate 4/7 清除 pending mode

见上。

## 2.92 Batch 91：THRASH_setvideomode 模式 44 上界修复（已审，2026-12-17）

### 2.92.1 证据

- 零售 `_THRASH_setvideomode@12`（0x10020D20）：
  - 对 `a1-1 <= 0x2C`（模式索引 1..44/45 范围）检查
    `dword_1008F120[10*a1] != 0`，命中则使用表中 width/height/bits；
  - 描述符 `mode_count=44`，实际模式表索引 1..=44（index0 为全零 dummy），
    测试已确认 mode[44]={5120,1440,16,fmt4}；
- 我方 `lib.rs::setvideomode` 之前条件为
  `mode >= 1 && mode < d.mode_count`，只接受 1..43，导致选择最后一个
  广告模式 44（5120x1440@16）时错误回退 640x480。

### 2.92.2 Fix-080

- 条件改为 `mode >= 1 && mode <= d.mode_count`（1..=44）；
- 仍对 width/height==0 的条目回退 640x480 + pending/深度格式映射。

预期：选择模式 44 按广告表得到 5120x1440@16、format4；1..=43 行为不变；
越界/零条目仍安全回退 640x480。

### Batch 91 修复记录

#### Fix-080 setvideomode 模式 44 上界

见上。

## 2.93 Batch 92：clearwindow 材质色 gamma 校正与 alpha=1（已审，2026-12-17）

### 2.93.1 证据

- 零售 `_THRASH_setstate@8` state 3（0x10020490）：
  - `dword_11097184 = (value>>16 & 0xFF)/255.0`；
  - `dword_11097188 = (value>>8 & 0xFF)/255.0`；
  - `dword_1109718C = (value & 0xFF)/255.0`；
  - 即 0x00RRGGBB，无 alpha 字节；
- 零售 `0x10034F40` clear/attachment 路径反汇编确认：
  - `xmm4 = max(0.25, gamma)`，gamma 来自 `MEMORY[0x7C3D60]`，
    非 (0.25..4] 时回落 1.0；
  - 每通道 clamp 到 [0,1]，`pow(c, 1/xmm4)`（与 shader 的 inverse-gamma
    指数相同），再由 1/xmm4 计算；
  - clear color 第 4 分量为 1.0；特殊无视口匹配路径使用常量
    `{0,0,0,1}`；
- 我方 `ThrashDriver::clear_window` 之前：
  - 直接使用 R/255,G/255,B/255，**alpha 取 (argb>>24)/255**（state3
    高字节通常为 0 → clear alpha 错为 0）；
  - 未按 gamma 对 clear color 做 pow；
  - 只在 shader 顶点/片元路径通过 renderer.gamma 使用 gamma。

### 2.93.2 Fix-081 clear color gamma

- `nfs4-gfx/src/thrash.rs`：
  - 新增 `pub(crate) fn gamma_clear_color(argb,gamma) -> [f32;4]`：
    RGB 从 0x00RRGGBB 解码，clamp [0,1]，按
    `pow(c, 1/max(gamma,0.25))`，alpha 固定 1.0；gamma 非法时用 1.0；
  - `ThrashDriver` 增加 `clear_gamma`（默认 1.0）与
    `set_clear_gamma(gamma)`；
  - `clear_window()` 改用 `gamma_clear_color(self.clear_color, self.clear_gamma)`；
- `nfs4-thrash-driver/src/gpu.rs` begin_frame 读取
  `MEMORY[0x7C3D60]` 后除 `renderer.set_gamma` 外同步调用
  `driver.set_clear_gamma(gamma)`；
- 新增 `clear_color_matches_sub_10034f40_gamma` 单测（gamma=1、gamma=2、
  非法 gamma 回落/下限 0.25、alpha=1）；gfx lib 10 passed。

预期：TRASH clearwindow 的背景色与零售一样按游戏 gamma 做 inverse gamma，
且 alpha 恒为 1；state 3 默认为黑色不透明；shader 路径与 clear 路径使用同一
gamma 值。

### Batch 92 修复记录

#### Fix-081 clearwindow 材质色 gamma/alpha

见上。

## 2.94 Batch 93：THRASH_about 描述符 size 字段固定 208（已审，2026-12-17）

### 2.94.1 证据

- 零售 `_THRASH_about@0`（0x1001DDB0）首次初始化描述符时直接写
  `dword_110D829C = 208`（0xD0），随后返回 `&dword_110D8298`；
- 我方 `Descriptor.size` 之前使用 `std::mem::size_of::<Descriptor>()`：
  - i686 下恰为 208，与零售一致；
  - x86_64 host 下因指针 8 字节导致结构体为 240，向 host 报告 240，
    与零售描述符字段值不一致（host 会打印 size=240）。

### 2.94.2 Fix-082

- `lib.rs::descriptor()` 的 `size` 字段固定为 `208`，不再依赖宿主指针宽度；
- `descriptor_matches_retail_about_state` 单测增加 `assert_eq!(d.size, 208)`；
- 64-bit/32-bit host 冒烟现在都输出 `size=208`。

预期：无论测试/宿主平台，`THRASH_about` 返回的描述符 size 字段均为零售常量
208；x86 ABI 结构不变。

### Batch 93 修复记录

#### Fix-082 描述符 size 字段固定 208

见上。

## 2.95 Batch 94：THRASH_setstate 0x38 blend preset 别名（已审，2026-12-17）

### 2.95.1 证据

- 零售 `_THRASH_setstate@8`（0x10020490）行为 case：
  `case 0x38u: case 0x68u:` 共享同一路径，更新 `dword_110967A0` 并触发
  `sub_100346D0` 管线选择；
- `sub_100346D0` 对 `dword_110967A0` 的映射：
  - 1 → blend index 2（SRC_ALPHA / ONE，additive）；
  - 2 → index 4（DST_COLOR / ZERO，modulate）；
  - 3 → index 3（ZERO / ONE_MINUS_SRC_ALPHA，darken）；
  - 其它 → index 1（SRC_ALPHA / ONE_MINUS_SRC_ALPHA，alpha）；
  与我方 `state::ALPHA_BLEND_PRESET` 的映射一致（Fix-035 时已核对）；
- 但我方 `ThrashDriver::set_state` 只匹配 `0x68`，漏掉零售同样接受的
  `0x38` 别名：若游戏某处使用 0x38，blend_mode 不会更新（F34 遗留）。

### 2.95.2 Fix-083

- `nfs4-gfx/src/thrash.rs` state 模块新增
  `pub const ALPHA_BLEND_PRESET_ALT: u32 = 0x38;`；
- `set_state` 匹配臂改为
  `state::ALPHA_BLEND_PRESET | state::ALPHA_BLEND_PRESET_ALT => ...`；
- 单测 `state_ids_match_azhs` 增加 0x68/0x38 常量断言；gfx lib 10 passed。

预期：state 0x38 与 0x68 都按同一 blend preset 映射进入 view key；已核对的
1/2/3/其它 → additive/modulate/darken/alpha 映射不变；F34 关于 0x38 别名的
差异关闭。

### Batch 94 修复记录

#### Fix-083 0x38 alpha blend preset 别名

见上。


## 2.96 Batch 95：状态文档刷新至 Fix-083（2026-12-17）

- 重新生成 `docs/DRIVER_AUDIT_STATUS.md`，修复索引更新到 Fix-083；
- 同步最新验证矩阵（driver 7、x86 driver 9、gfx 10；i686 构建及 32/64-bit host
  冒烟通过；descriptor size=208）；
- 风险清单同步 CPU fallback 纹理解码/tfree/句柄、mode44、clearcolor gamma、
  state 0x38 alias、pending mode 清除等修复。

## 2.97 Batch 96：描述符全字段核对与回归断言（已审，2026-12-17）

### 2.97.1 证据

- 直接读取零售 `vulkana.dll` 0x1008F120 模式表（45×40 字节）、0x10090180
  格式状态表（34×u32）、0x1008F888 未知表（10×u32）并逐字段比对：
  - mode0 全零；mode1=(640,480,32,6,active=1,unk5=3,unk6=2)；
    mode44=(5120,1440,16,4,active=1,unk5=3,unk6=2)；
  - 45 项的 width/height/bits/format 与我方 `SPECS` 逐项一致（diff=0）；
  - THRASH_about 后 mode1..44 dword6=3（我方 `unk=[3,3,0,0,0]` 对应）；
  - 格式状态 32 个 1 + 2 个 0；未知表 10 个 1；
- 之前单测只覆盖 signature/size/version/caps/mode1/mode44 部分字段/
  formats/unknown_count，未断言 min/max texture、align、unknowns、
  name、memory/author/dxv/device_name 等。

### 2.97.2 Fix-084 描述符字段全覆盖断言

- `descriptor_matches_retail_about_state` 增加：
  - min/max texture width/height、multiple_*、clip_align；
  - unknown_count=10 且 unknowns 全 1；
  - max_simultaneous_textures=8、unk7=0；
  - name 前缀 `DX8 `、subtype=0、memory_size=0x40000000、memory_type=0、
    author=0x40000000、dxv=8、device_name 全零；
- 保留 mode0/mode1/mode44 与 34 项 format_states 断言；
- driver 64-bit 7 passed / x86 9 passed。

预期：`THRASH_about` 描述符的每个公开字段都被回归断言覆盖，且与零售静态表/
about 后状态一致。

### Batch 96 修复记录

#### Fix-084 描述符全字段核对与断言

见上。


## 2.98 Batch 97：状态文档刷新至 Fix-084（2026-12-17）

- 重新生成 `docs/DRIVER_AUDIT_STATUS.md`，修复索引更新到 Fix-084；
- 描述符全字段核对记录（45 模式表 diff=0、34 格式状态、10 未知项、size=208）
  纳入导出层状态；
- 验证矩阵保持 driver 7 / x86 driver 9 / gfx 10；i686 构建、32/64-bit host
  冒烟通过；未运行游戏进程。

## 2.99 Batch 98：UncappedFPS 覆盖顺序与 CameraInterpolation section（已审，2026-12-17）

### 2.99.1 证据

- 零售 `0x1001B4A0` 配置读取：
  ```c
  if (lookup("Performance","UncappedFPS")) v12 = atoi(...); else v12 = 0;
  if (lookup("Misc","UncappedFPS"))        v12 = atoi(...);
  byte_11098450 = v12 != 0;
  ```
  即 Misc 存在时**覆盖** Performance（包括 Misc=0 覆盖 Performance=1）；
- CameraInterpolation 只读取 `[Performance] CameraInterpolation`，没有 Misc
  读取；
- 我方 about 之前用 `Performance || Misc`：
  - Misc=0、Performance=1 时我方得到 true，零售得到 false；
  - CameraInterpolation 读 Misc 会在零售不会启用的配置下安装 hook 脚手架。

### 2.99.2 Fix-085

- `lib.rs` 增加 `retail_ini_bool_opt`：返回 None=key 不存在；存在但非数字
  按 retail atoi=0 处理为 false；
- `about` UncappedFPS 改为：
  ```
  let uncapped = bool_opt(Performance).unwrap_or(false);
  let uncapped = bool_opt(Misc).unwrap_or(uncapped);
  ```
  与零售“Misc 后读覆盖”一致；
- `about` CameraInterpolation 仅读取 Performance 节，移除 Misc 分支；
- 保留 FPSLimit 的逐节覆盖逻辑（已用 Option 实现）。

预期：Misc UncappedFPS 显式 0 可关闭 Performance 的 1；缺失时保持
Performance；CameraInterpolation 仅 Performance 生效，与 0x1001B4A0 一致。

### Batch 98 修复记录

#### Fix-085 UncappedFPS 覆盖顺序与 CameraInterpolation section

见上。


## 3.00 Batch 99：状态文档刷新至 Fix-085（2026-12-17）

- 重新生成 `docs/DRIVER_AUDIT_STATUS.md`，修复索引更新到 Fix-085；
- UncappedFPS 覆盖顺序/CameraInterpolation section 修复已纳入索引与风险说明；
- 验证矩阵保持 driver 7 / x86 driver 9 / gfx 10，i686 构建与 32/64-bit host
  冒烟通过；已知高优先级结构差异仍保留在“未关闭/部分关闭”清单，目标保持
  active，不宣称审计目标已完成。

## 3.01 Batch 100：NFS4_GetFrameProbeStats 成功路径验证（已审，2026-12-17）

### 3.01.1 证据

- 零售 `NFS4_GetFrameProbeStats`（0x10012280）：
  - `out != null && size == 80 && byte_110A516C != 0`（环境变量
    `THRASH_FRAME_HASH_LOG`）时返回 1；
  - 写 80 字节：dword0=2；dword1 为 4 个 feature 字节的位图，
    `0x1001B4A0` 末段把 byte_110984B4/byte_110990E6/byte_110A5147/
    byte_11098450 全部覆盖为 UncappedFPS 同一值（本构建四字节恒相同，
    故 flags 只能是 0 或 0xF）；qword@8 为 frame counter 全局，四个 16 字节
    统计块来自 frame-hash 全局（未安装对应 hook 时均为 0）；
- 我方 host 之前只断言失败路径（size=79/无环境变量），未验证成功路径写
  dword0/flags/blocks 的语义。

### 3.01.2 Fix-086 成功路径 host 断言

- `nfs4-thrash-host/src/main.rs` 增加：
  - 设置 `THRASH_FRAME_HASH_LOG=1`；
  - 以 `0xDEADBEEF` 预填 80 字节输出；
  - 调用 `nfs4_get_frame_probe_stats(ptr, 80)` 断言返回 1；
  - 断言 `stats[0] == 2`，`stats[1] == 0 || 0xF`，其余 18 个 dword 全 0；
  - 清理环境变量；
- 64-bit 与 32-bit host 冒烟均通过。

预期：该导出成功路径的返回码、dword0、flags 位图和统计块清零行为可回归
验证；与零售未安装 frame-hash hooks 时的输出一致。

### Batch 100 修复记录

#### Fix-086 NFS4_GetFrameProbeStats 成功路径验证

见上。

## 3.02 Batch 101：FSE 备用 present mode 重试与 borderless 重建（已审，2026-12-17）

### 3.02.1 证据

- 零售 `0x100249E0` FSE acquire 失败分支：
  - 若当前 present mode 为 IMMEDIATE 且 MAILBOX 可用，或当前为 MAILBOX 且
    IMMEDIATE 可用：`vkDestroySwapchainKHR` 后用另一个 present mode 重建
    swapchain 并再次 acquire（日志
    `[WINDOW] exclusive alternate retry present=%s create=%d acquire=%d active=%u`）；
  - 若 alternate 也失败或当前为 FIFO（`v43==2`），跳转 `LABEL_143`：
    销毁 swapchain，调用 `0x10025C10` 按配置的优先顺序（Uncapped 时
    MAILBOX→IMMEDIATE→FIFO，否则 FIFO）重建 borderless swapchain；
  - alternate 重试成功时保留该 present mode 与 FSE active。

### 3.02.2 Fix-087

- `renderer.rs` 新增：
  - `alternate_present_mode(current,modes)`：MAILBOX↔IMMEDIATE 互选；
  - `create_swapchain_with_fse_retry(...) -> CreatedSwapchain`：
    1. 创建初始 swapchain + acquire；
    2. 若失败且存在 alternate：销毁原 swapchain，创建 alternate（带 FSE
       pNext）并 acquire；成功则更新 present_mode/min_image_count/fse_active；
    3. 失败/无 alternate：销毁当前 swapchain，以 preferred present mode 重建
       **不带 FSE pNext**（fse_hwnd=0）的 borderless swapchain，并记录日志；
- `new_inner`、`recreate_swapchain`、`replace_win32_window` 三条创建路径统一
  调用该 helper；删除不再使用的 `acquire_fullscreen_exclusive` 方法；
- 单测增加 alternate mode 选择断言（MAILBOX↔IMMEDIATE、FIFO→None、
  缺少对端模式→None）；gfx lib 10 passed。

预期：FSE 在 MAILBOX/IMMEDIATE 之间自动重试；全部失败时回退 borderless 且
swapchain 不再携带 FSE pNext；窗口重建/尺寸变化/替换 HWND 路径同样执行该
流程，与 0x100249E0/0x10025C10 一致。

### Batch 101 修复记录

#### Fix-087 FSE alternate present mode retry

见上。

## 3.03 Batch 102：8-slot 纹理上传环与同帧可见性（已审，2026-12-17）

### 3.03.1 证据

- 零售 0x1002C830/0x10033AC0：
  - 8 个 2 MiB upload ring slot，每 slot 独立 command buffer + fence；
    `tupdate` 记录 copy/barrier/mip 后立即提交，slot 复用前等待其 fence；
  - 因为提交在后续帧命令之前（同队列顺序 + barrier），纹理在后续绘制中
    立即可见，无需等下一次 begin_frame；
  - 超过 2 MiB 的纹理使用临时 staging + queue/fence wait；
  - 小前端纹理可批量写共享 CB，但本实现选择全部走 ring 以保证同帧顺序，
    避免待处理 batch 与立即提交交错造成旧数据覆盖；
- 我方此前所有 `upload_image` 仅追加 `PendingUpload`，到 `begin_frame` 才把
  copy 录进该帧 CB；因此帧内 tupdate 的新像素要等下一帧才可见，且共享
  staging 跨帧缺少 slot 级 fence。

### 3.03.2 Fix-088

- `renderer.rs`：
  - 新增 `UPLOAD_SLOT_COUNT=8`、`UPLOAD_SLOT_SIZE=2MiB` 和
    `UploadSlot { cb, fence, in_flight }`；把已分配的 16 MiB
    `upload_buffer` 切成 8 段作为 ring slot staging；
  - 在 command pool 中额外分配 8 个 CB + 8 个 fence；
  - `upload_image` 改为：
    - size ≤2 MiB：选下一个 slot，等待其旧 fence，reset CB，拷贝数据到
      `idx*2MiB`，调用共享 `record_upload_commands`，`vkQueueSubmit` 带
      fence，mark `in_flight`/`ready_images`；
    - size >2 MiB：创建临时 staging Buffer，拷贝数据，用 slot CB 记录并
      提交 + wait fence，销毁临时 buffer；
  - 抽取 `record_upload_commands(device, cb, buffer, offset, ...)` 负责
    barrier + copy + mip blit + SHADER_READ_ONLY transition；批处理与 slot
    共用；
  - barrier 的 srcAccess/srcStage 增加 `TRANSFER_WRITE | TRANSFER`（非首次
    使用时同时等待 shader 读与 transfer 写），保证同一 image 连续上传的
    顺序；
  - `record_pending_uploads` 保留（当前为空队列路径），Drop 中等待 idle 后
    销毁 slot fences；`free_texture`/`reset_textures` 仍先 wait idle。
- 现有测试（gfx 10 passed、driver 7/x86 9 passed）与 x86/i686 构建通过。
- 预期：tupdate 提交后在后续帧绘制中可见；slot 复用受 fence 保护，不再跨帧
  覆盖 staging；>2MiB 纹理走安全临时 staging + wait，与零售上传调度一致。

### Batch 102 修复记录

#### Fix-088 8-slot 纹理上传环

见上。

## 3.04 Batch 103：2x2 readrect 兼容缓存/延迟采样（已审，2026-12-17）

### 3.04.1 证据

- 零售 `0x10037AB0`（readrect 入口）：
  - `a3==2 && a4==2` 走 2x2 native-pixel 兼容路径；
  - 先读取 `byte_11095ABE`：若已有缓存（`xmmword_11097118` 四个 BGRA
    像素），按当前 `dword_1008F11C`（32/16bpp）转换写入输出，并**返回 1**；
  - 缓存尚不存在时返回 0；若 WSI 支持 transfer-source，则设置
    `byte_11095B6C=1`、记录请求坐标，等下一次 present 的
    `0x1003D590 -> 0x1002B880` 从 persistent frame image 拷 2x2 到 staging；
    下一帧 fence 完成后 `0x10034F40` 读取 staging 写入 `xmmword_11097118` 并
    `byte_11095ABE=1`；
  - 即首次 2x2 readrect 返回 0，之后返回**上一帧**缓存并排队刷新；
- 我方此前 `gpu::readrect` 对所有尺寸同步回读当前帧；GPU active 下若
  readrect 失败还会落入 CPU shadow 回退，可能返回陈旧数据且首次 2x2 返回1，
  与零售语义不同。

### 3.04.2 Fix-089

- `nfs4-gfx/src/renderer.rs`：
  - 新增 `read_frame_region_bgra(rx,ry,rw,rh)`：从 persistent frame-copy
    image 只拷贝指定子矩形到小 staging，再按 BGRA/ RGBA 格式转换；
  - `read_frame_bgra()` 改为调用区域版本（0,0,full extent）；
- `nfs4-thrash-driver/src/gpu.rs`：
  - `Gpu` 增加 `readrect_2x2_cache: Option<[u8;16]>` 与
    `readrect_2x2_pending: Option<(u32,u32)>`；
  - `readrect(2x2)`：
    - 有 cache：拷贝 16 字节 BGRA 到输出，记录 pending 坐标，返回 true；
    - 无 cache：记录 pending 坐标，返回 false（首次样本未就绪）；
  - `service_readrect_2x2`：在 `pageflip` 的 `present()` 之后，取 pending
    坐标，通过 `read_frame_region_bgra` 读 persistent image 的 2x2 映射区域，
    生成四个 BGRA 像素缓存；mode/treset 清空缓存/pending；
  - `lib.rs::readrect` 在 GPU active 且 GPU 路径返回 false 时直接返回 0，
    不再回落到陈旧 CPU shadow；
- 现有 gfx/driver 单测、i686 构建检查通过。

预期：首次 2x2 readrect 返回 0 且不改输出；下一次 present 采样后缓存有效；
后续 2x2 返回上一帧四个像素（按当前 bpp 转换）并继续排队刷新；不再为 2x2
同步读整帧；GPU active 不回落 CPU shadow。

### Batch 103 修复记录

#### Fix-089 2x2 readrect 缓存与延迟采样

见上。

## 3.05 Batch 104：shader 线性插值/雾坐标/rhw-z 与 depth bias 门控（已审，2026-12-17）

### 3.05.1 证据

- 零售顶点 shader（`re/decompiled/vulkan/shader.vert.wgsl`）：
  - `gl_Position = vec4(ndcX, ndcY, z + depthBias - compatibilityDepthOffset, 1.0)`
    且输出 y 取反；`gl_Position.w == 1`；
  - 输入 color/specul ar 为 float，顶点输出带 `NoPerspective` 或 clip.w=1
    因此**线性插值**；UV 输出：
    - `fragUvRhw = vec3(u*rhw, v*rhw, rhw)`，`NoPerspective`；
    - `fragUvAffine = vec2(u,v)`，`NoPerspective`；
  - frag 用 `interpolatedRhw=fragUvRhw.z`；flags bit2 选透视 UV
    `fragUvRhw.xy/fragUvRhw.z` 或 affine UV；
  - FogVisibility：`fogCoordinate = 1/max(abs(interpolatedRhw),1e-6)`，
    再做 depthRange 归一；
- 零售 CPU `0x10028D50`：
  - `z = fmin(1, fmax(0,z))`；
  - rhw 若非有限或 `<=1e-6` 则替换为 `1.0`，否则保留原值；
  - 输出 `u*rhw`、`v*rhw`；
- 零售 `0x10034C30` push constants：
  - offset20 `depthBiasRaw = (byte_11095B7E /* depth test */ ? dword_1109715C : 0)`；
  - offset24 `compatibilityDepthOffset = 0`；
  - offset56 gamma 来自 `MEMORY[0x7C3D60]` clamp [0.25,4]，非法用 1.0；
- 我方此前：
  - `gpu::scaled` 未 clamp z、未按零售规则把非法/<=1e-6 rhw 置1（负 rhw
    保留到 shader）；
  - shader 输出 color/spec 使用默认 perspective 插值；
  - 雾用 `out.fog_w = w`（perspective 插值后=1/linear_rhw），fragment 再
    `1/max(abs(fog_w),1e-6)` → 实际得到 linear_rhw，与零售
    `1/linear_rhw` 差倒数；
  - depth bias 无论 state 4 是否开启都应用（零售仅深度测试开启时应用）。

### 3.05.2 Fix-090

- `gpu.rs::Gpu::scaled`（游戏驱动路径，不影响 host 直接 Rvx 的负 rhw 裁剪）：
  - z clamp [0,1]（非有限置0）；
  - rhw 非有限或 <=1e-6 时置1.0；
- `shaders/thrash.wgsl`：
  - `VsOut.color`、`VsOut.spec` 标注 `@interpolate(linear)`，匹配零售
    clip.w=1 的线性插值；
  - `VsOut.fog_w` 改为 `@interpolate(linear)` 并输出 `in.rhw`（retail
    `fragUvRhw.z`），fragment 的 `1/max(abs(fog_w),1e-6)` 即零售
    fogCoordinate；
  - 保留 clip.w=1/rhw 以维持项目负 rhw 近平面裁剪约定，同时通过线性
    color/spec 输出与数学等价 UV 路径实现零售结果；
- `nfs4-gfx/src/thrash.rs`：
  - ThrashDriver 新增 `depth_bias` 保存 state 0x18/0x66 转换后的 bias；
  - state 4 ZBUFFER 变化时按 `depth_test ? depth_bias : 0.0` 更新 renderer；
  - state 0x18/0x66 变化时也按当前 depth_test 决定是否应用；
- 现有测试（gfx 10、driver 7/x86 9）与 i686 构建通过。

预期：color/spec 插值、雾距离、rhw/z 下限/钳制与 depth bias 开关与零售
CPU 展开 + SPIR-V shader 一致；负 rhw 的 host 裁剪路径保持可用；F36 的
插值/雾坐标/rhw/z/bias 子项关闭。

### Batch 104 修复记录

#### Fix-090 shader 插值/雾坐标/rhw-z 与 depth bias 门控

见上。

## 3.06 Batch 105：线宽/线带返回地址分支对齐（已审，2026-12-17）

### 3.06.1 证据

- 零售 `0x100381E0`（线绘制入口）宽度条件：
  - 若 `byte_11095ACD`（Widescreen）非零、返回地址为 `0x4545D8`/`0x4549AB`
    且两端颜色低 24 位均为 `0xFF00`，取 `0x10028B40` 字段 +7
    （= logicalHeight/480.0）若 >1.001，则宽度 = scale；
  - **不要求**宽高比 >4:3；
- 零售 `0x10039060`（drawlinestrip）：
  - count<2 或 verts 空直接返回；
  - 若 Widescreen 非零且返回地址为 `0x4DE8DF`/`0x4EC6D7`，
    且 `0x10028B40 +7 > 1.001`，则整条 strip 每个线段的宽度使用
    logicalHeight/480，否则 1.0；
- 我方 Fix-046：
  - drawline 多加了 `3*w > 4*h` 条件，可能漏掉合法 Widescreen 5:4/16:10
    模式；
  - drawlinestrip 未捕获返回地址、未计算宽度，固定 1.0。

### 3.06.2 Fix-091

- `gpu.rs::draw_line_caller`：
  - 移除 `3*mode_w > 4*mode_h` 条件，仅保留 Widescreen + 特殊返回地址 +
    黄色 + scale>1.001；
- `gpu.rs::draw_linestrip_caller(count, verts, caller)`：
  - Widescreen 且 caller 为 `0x4DE8DF`/`0x4EC6D7` 时忽略比例条件、按
    `mode_h/480.0 >1.001` 设置宽度；
  - `draw_linestrip` 为 None 包装；
- `lib.rs`：
  - `_THRASH_drawlinestrip@8` 改为 x86 naked 导出，读取 `[esp]` 返回地址，
    调用 `draw_linestrip_with_caller`，`add esp,12; ret 8`；
  - x64 `THRASH_drawlinestrip` 保持无 caller 路径；
- 现有 driver 7/x86 9/gfx 10 测试与 i686 构建通过。

预期：零售两条黄色线宽特判与线带宽度特判条件/数值与 `0x100381E0`/
`0x10039060` 一致；`0x4545D8`/`0x4549AB` 之外的线仍为 1.0。

### Batch 105 修复记录

#### Fix-091 线宽/线带返回地址分支对齐

见上。

## 3.07 Batch 106：单帧在飞/1 acquire semaphore 模型对齐（已审，2026-12-17）

### 3.07.1 证据

- 零售 `sub_1002E470`（presentation semaphores）日志：
  `[VULKAN] presentation semaphores: acquire=1 present=%u`；
  代码只创建一个 acquire semaphore `qword_11095AE8`，并为每个 swapchain
  image 创建 present semaphore；
- 零售 `0x1002F820`：只分配一个主 command buffer `dword_11095A94` 和一个
  frame fence `dword_11097150`；`0x10034F40` 每帧先等待该 fence 才录制下一帧，
  即**单帧在飞**模型；
- 我方之前 `MAX_FRAMES_IN_FLIGHT=2`：两个 command buffer/fence 与两个
  acquire semaphore（Fix-049 已确认 semaphore 数量差异），与零售
  acquire=1 不符，且 acquire semaphore 复用语义依赖双槽 fence。

### 3.07.2 Fix-092

- `nfs4-gfx/src/renderer.rs`：
  - `MAX_FRAMES_IN_FLIGHT` 从 2 改为 **1**；
  - 沿用每 image present semaphore 与每 image 关联的 render_finished；
  - acquire semaphore 数量现在为 1，与零售日志 acquire=1 一致；
  - 主 command buffer/fence 数量为 1，帧边界等待上一帧 fence 后再
    acquire/录制，符合零售单帧在飞顺序；
- 现有 gfx 10 / driver 7 / x86 9 测试与 i686 构建检查通过。

预期：acquire semaphore=1、present semaphore per-image、单主 CB/fence 的
提交模型与零售 0x1002E470/0x1002F820/0x1003D590 一致；不再出现双 acquire
semaphore 数量差异。

### Batch 106 修复记录

#### Fix-092 单帧在飞/acquire=1 semaphore 模型

见上。

## 3.08 Batch 107：camera projection call-site hooks（已审，2026-12-17）

### 3.08.1 证据

- 零售 `0x1001B4A0` 在 Widescreen 下把 5 个相机投影调用点
  （`0x43A644/0x43A65E/0x4D24A8/0x5449D5/0x544AB7`，均为 `call 0x539F80`）
  重定向到 `0x10019DA0`；
- `0x10019DA0` 反汇编：
  - 入口 EAX=参数指针；`pushf/pusha` 后调用 `0x10006DD0(arg, retaddr)`、
    `0x10007260(arg)`；
  - `popa/popf`，`push eax; call dword_1008F90C`（原 `0x539F80`）；
  - `pushf/pusha` 后调用 `0x10006F40(arg)`、`0x100070A0(...)`、
    `0x100074A0()`、`0x100068D0()`，恢复现场并返回原结果；
- `0x10007260`：若 `0x10004420()`（race widescreen）且
  `byte_110990FC==0`（universal FOV hook 未安装），取逻辑宽高，计算
  `scale=clamp(0.35,1.5, h*4/(w*3))`；忽略接近 1（≤0.99989998 或 ≥1.0001），
  `arg[0]!=1`、`arg[1]<2`，从 `0x661958/0x661950+4*slot` 取相机对象，
  对象类型不为 8 且 lens(+84)∈(0.0001,100000] 时保存原 lens 并乘 scale；
- `0x10006F40`：race widescreen、arg 非空、slot<2、对象存在且
  `|lens|>=0.000099999997` 时，读取投影全局 `0x5B0950/0x5B0954`，
  若 `|H|,|V|∈(1e-4,100000]`，把 H 设置为 `sign(H)*|V|`；
- `0x100074A0`：若 `byte_11098282` 已保存对象/原 lens，则恢复；
- `0x100068D0`：>4:3 时 `v4=(w*3)/(h*4)-1>0`，`v5=(int)(-90/v4)<=0`
  被 clamp 0，`v6=1`、`v7=1`，FOV 全局不变（仅簿记）；`0x10006DD0`/
  `0x100070A0` 为日志/缓存；`0x10019E20`/`0x10006C30`/`0x10006CD0` 也只做
  camera slot 类型/cache 日志；
- 我方此前未安装这 5 个 call-site hook（F82 主项）。

### 3.08.2 Fix-093

- 新增 `nfs4-thrash-driver/src/camera.rs`：
  - `camera_lens_scale(w,h)` 精确 clamp 公式，并加单测；
  - `camera_pre(arg)` 实现 `0x10007260`（`fov::installed()` 时跳过，对应
    byte_110990FC=1；保存原 lens 到 Mutex 供恢复）；
  - `camera_post(arg)` 实现 `0x10006F40` 的投影 H 归一化与 `0x100074A0`
    恢复；`0x100068D0` 在 >4:3 为恒等变换，仅保留注释说明；
  - `install_hook()` 生成共享 trampoline（保存 EFLAGS/寄存器、调用 pre →
    原 `0x539F80` → post、恢复原返回值/寄存器、保持原栈）并校验/改写
    5 个 E8 调用点；签名不匹配的站点跳过并日志；
- `fov.rs` 暴露 `installed()`（仅在 universal FOV hook 实际改写成功后置真），
  `camera_pre` 用它等价零售 `byte_110990FC`；
- `patches.rs` 增加受 `game_loaded()` 保护的 `game_read_u32_addr`/
  `game_write_u32_addr` 供相机对象/投影全局读写；
- `lib.rs` 增加 `mod camera`，about widescreen 分支在 `fov::install_hook()`
  后调用 `camera::install_hook()`；
- 测试：x86 driver lib 10 passed（含 camera lens scale 单测），i686 构建通过。

预期：5 个相机投影调用点先做 lens scale（universal FOV hook 关闭时）再调用
原投影，随后执行投影 H 归一化与 lens 恢复；返回 EAX/寄存器/标志/栈与零售
0x10019DA0 一致；F82 中影响画面的 camera helper 差异关闭，仅剩纯日志
（0x10006DD0/0x100070A0/0x10006CD0）与恒等簿记（0x100068D0）。

### Batch 107 修复记录

#### Fix-093 camera projection call-site hooks

见上。

## 3.09 Batch 108：FPSLimit/mode1 目标相位 pacing 与 spin（已审，2026-12-17）

### 3.09.1 证据

- 零售 `0x10007D00`（FPSLimit pacer）：
  - 周期 = QPC频率 / FPSLimit；
  - 若已有 baseline `qword_110A5150` 且 now-baseline <= 5×period，则
    target = baseline + period；否则 baseline=now（本帧不等待，重同步）；
  - 等待使用 waitable timer/Sleep，随后 `SwitchToThread` + QPC 自旋直到
    target；结束时若 now-target <=5×period 保存 target（维持相位），否则
    保存 now（丢弃相位）；
- 零售 `0x10007A70`（mode1 64Hz pacer）逻辑结构相同（64Hz 周期、
  5×period 窗口、waitable timer/自旋）；
- 我方 Fix-067 已用高精度 waitable timer，但 pacing 基于上一次 present 的
  `Instant` + 单次 sleep，存在：
  - 相位漂移/累积误差（每次从实际唤醒时间重算）；
  - 大间隔后的相位处理与零售不同；
  - 未自旋到 target，唤醒误差直接累积。

### 3.09.2 Fix-094

- `nfs4-gfx/src/renderer.rs`：
  - 字段 `last_present` 替换为 `pace_base: Option<Instant>`；
  - end_frame 限速逻辑改为：
    - period = 1e9/FPSLimit 纳秒；
    - base 存在且 now-base ≤ 5×period：target=base+period；
      先 `sleep_precise(target-now)`，再用 `yield_now` 自旋到 target；
      结束后 now-target ≤5×period 则保存 target，否则保存 now；
    - base 不存在或间隔 >5×period：base=now（本帧不等待）；
    - limit==0 / loading/pending 时清空 base；
  - `restore_reset()` 清空 `pace_base`（与零售 restore 清 pacing 状态一致）；
- 现有 gfx 10 / driver 7 / x86 9 测试与 i686 构建通过。

预期：FPSLimit 与 mode1 64Hz 帧间隔锁定在周期网格上，维持相位；
5×周期大间隔后自动重同步；等待精度由高分辨率 timer + 自旋保证，与
0x10007A70/0x10007D00 行为一致。

### Batch 108 修复记录

#### Fix-094 FPSLimit/mode1 目标相位 pacing 与 spin

见上。

## 3.10 Batch 109：frontend movie canvas 4:3 居中缩放（已审，2026-12-17）

> **注意：本节关于 B34/B17 与 4:3 居中的结论已被 §3.84（Batch 183/Fix-170）纠正——该构建中 B34/B17 恒为 0，相关分支是死代码。**

### 3.10.1 证据

- 零售 `0x10029270` CPU 影片上传前：
  - 在逻辑宽高 `>640x480` 且源为 `640x480` 时，检查
    `byte_11095B34`/`byte_11095B17` 并设置
    `byte_11095B34 = byte_11095B17 = v22`；
  - v22 仅当原 flags 均非零、源 640x480、逻辑宽>640、逻辑高>480；
  - 日志 `[DISPLAY][FRONTEND_MOVIE_CANVAS] source=%ux%u target=%ux%u
    centered=1.`；
- `0x10028D50` 在 `byte_11095B34 !=0` 且逻辑宽高 >640x480 时：
  - `v19 = 0x10028B40 +7 = logicalH/480`；
  - `v18 = (logicalW - logicalH*4/3)/2`（居中偏移）；
  - `ndc_x = (v19*x + v18)/logicalW*2 -1`，
    `ndc_y = v19*y/logicalH*2 -1`；
  - 即 640x480 影片按 logicalH/480 放大成 4:3 矩形并水平居中；
- 我方 `gpu::present_cpu_surface` 之前把影片纹理铺满整个逻辑视口；在 16:9
  模式下会把 4:3 影片横向拉伸。

### 3.10.2 Fix-095

- `nfs4-thrash-driver/src/gpu.rs` 新增 `movie_canvas_rect(src_w,src_h,mode_w,mode_h)`：
  - 640x480 且逻辑 >640x480：`scale=mode_h/480`、`w=640*scale`、
    `h=480*scale`、`x=(mode_w-w)/2`、`y=0`；
  - 其它情况铺满逻辑视口（与零售 flags=0 时的默认映射等价）；
- `present_cpu_surface` 用该逻辑矩形乘物理 viewport 缩放 `sx=vw/mode_w,
  sy=vh/mode_h` 后绘制影片 quad，不再直接铺满；
- 首次触发时记录 `[DISPLAY][FRONTEND_MOVIE_CANVAS]` 日志；
- 单测 `frontend_movie_canvas_matches_sub_10029270`：
  - 1920x1080 → x=240,w=1440,h=1080；
  - 1280x720 → x=160,w=960,h=720；
  - 640x480 → 全屏；
- driver lib 8 passed / x86 lib 11 passed。

预期：16:9/16:10 逻辑模式下 640x480 影片按 4:3 居中播放，不横向拉伸；
其它尺寸/模式仍铺满逻辑视口，与 0x10029270/0x10028D50 的 frontend movie
canvas 行为一致。

### Batch 109 修复记录

#### Fix-095 frontend movie canvas 4:3 居中缩放

见上。


## 3.11 Batch 110：状态文档刷新（Fix-095，2026-12-17）

- 重新生成 `docs/DRIVER_AUDIT_STATUS.md`，修复索引到 Fix-095；
- 记录本阶段修复：FSE alternate/borderless 重建、8-slot 上传环、2x2 readrect
  缓存、shader 线性插值/雾坐标/depth bias 门控、line/linestrip 返回地址宽度、
  单帧在飞/acquire=1、camera projection hooks、目标相位 FPS pacing、frontend
  movie canvas 4:3 居中；
- 风险清单降级/关闭 F35/F36 正常路径、F45/F49/F50/F51/F58/F82/F84/F85；
  保留 F39/F91 overlay 几何/render pass、F56/F89/F93 与 F77/F78 的
  UncappedFPS 可选路径、F59/F61/F64 movie CPU surface 链、F90/F92 及低风险
  资源/遥测策略项；目标保持 active。

## 3.12 Batch 111：顶点/索引存储按需扩容（已审，2026-12-17）

### 3.12.1 证据

- 零售 `0x1002C590` 初始顶点/索引缓冲为 4,000,000 字节，并绑定单个
  command buffer/fence；`0x1002CD50` 在容量不足时按需扩容并日志
  `Vertex storage expanded: ...`；
- 我方 `push_vertices`/`push_indices` 之前固定 32MiB/索引缓冲，超出后直接
  丢弃该次 draw（F40/F87 登记为策略差异）；
- 由于 Fix-092 后为单帧在飞，旧缓冲只需保留到下一次帧 fence 等待完成，
  期间重新绑定新缓冲不会破坏已录制命令对旧缓冲的引用。

### 3.12.2 Fix-096

- `nfs4-gfx/src/renderer.rs`：
  - 新增 `retired_vertex_buffers`/`retired_index_buffers`、
    `vertex_bind_dirty`/`index_bind_dirty`；
  - `push_vertices`/`push_indices` 容量不足时创建更大缓冲（顶点按 4MiB 向上
    对齐、索引按 1MiB 向上对齐，至少旧容量×2），复制当前已写入数据，
    替换当前帧缓冲，把旧缓冲移入 retired 并标记重绑定；
  - `draw_range` 在 dirty 时重新 `cmd_bind_vertex_buffers`/
    `cmd_bind_index_buffer`（不改变已录制命令对旧缓冲的引用）；
  - `begin_frame` 等待上一帧 fence 成功后销毁 retired 缓冲；
    初始化/首帧绑定后清 dirty；Drop 中等待 idle 后销毁所有缓冲；
  - 日志 `THRASH vertex/index storage expanded: old -> new bytes`；
- 现有 gfx 10 / driver 8 / x86 11 测试与 i686 构建通过。

预期：单帧 draw 超过初始顶点/索引容量时按需扩容并继续绘制，不再丢弃批次；
旧缓冲生命周期受 fence 保护，不产生 use-after-free；与零售
0x1002C590/0x1002CD50 的扩容策略对齐。

### Batch 111 修复记录

#### Fix-096 顶点/索引存储按需扩容

见上。

## 3.13 Batch 112：移除遗留 pending 上传路径（已审，2026-12-17）

### 3.13.1 证据

- Fix-088 之后所有纹理上传都走 8-slot 2MiB 上传环并立即提交/入队 fence，
  `pending_uploads` 从未被 push；但 DrawRange 仍保留 pending 守卫、
  begin_frame 仍调用 `record_pending_uploads`（空列表）、destroy/reset 仍有
  pending retain、结构还占用 `upload_cursor` 字段；
- 零售 `0x1002C830/0x1002C590` 的上传环正是 8 slot × 2MiB + 每 slot CB/fence，
  不存在旧的批量 pending 路径。

### 3.13.2 Fix-097

- `renderer.rs`：
  - 删除 `PendingUpload` 结构、`pending_uploads` 和 `upload_cursor` 字段；
  - 删除 `record_pending_uploads` 及 begin_frame 中调用；
  - 删除 destroy_texture/texture-reset/draw_range 中 pending 相关分支；
  - draw_range 的纹理未就绪保护改为仅检查 `ready_images`（立即提交路径下
    未进入 SHADER_READ_ONLY 的 image 不被采样）；
  - `record_upload_commands` 注释更新为仅服务 8-slot 环；
- 现有 gfx 10 / driver 8 / x86 11 测试与 i686 构建通过。

预期：上传路径唯一化为 8-slot 环，消除死代码/误导性状态与空的
record_pending_uploads 调用；F45 的遗留清理项关闭。

### Batch 112 修复记录

#### Fix-097 移除遗留 pending 上传路径

见上。

## 3.14 Batch 113：DInput hook 安装条件下沉/移除额外 Acquire 干预（已审，2026-12-17）

### 3.14.1 证据

- 零售 `0x10005E30`：
  - `v0 = byte_11098281 !=0 && byte_11098331==0 && latch!=0`；
    本零售构建中 `byte_11098281 == byte_11098331`（Widescreen 两标志同源），
    因此 v0 **恒为 0**；
  - `v1 = sub_10004420()`（Widescreen && race latch && logicalW/H 有效且
    `3W>4H`）；
  - 仅当 `v0 || v1` 时才调用 `0x10005D30` 安装 GetDeviceData hook；
  - 仅当 `v0` 才调用 `0x10005860` 安装 mouse callback hook；`0x100065B0`
    SetCursorPos hook 由 `0x1001A8C0/0x1001AA00` 在 v0/legacy 条件下安装；
  - 采样 native cursor 也在 `v1` 分支内；`0x10005E30` **从不主动调用**
    SetCooperativeLevel/Acquire；
- 我方之前：
  - `install_input_hooks` 每次 clearwindow 无条件安装 GetDeviceData；
  - 无条件安装 mouse callback 与 SetCursorPos IAT hook；
  - 额外存在 `if true` 块，读取设备 vtable 并主动调用
    Unacquire → SetCooperativeLevel(5) → Acquire，零售完全没有这一步；
  - `sample_native_cursor` 在非 race 也更新缓存。

### 3.14.2 Fix-098

- `win32.rs`：
  - `install_input_hooks` 现在先检查 `gpu::race_mouse_mapping()`
    （= `sub_10004420`/v1，本构建 v0 不可达），只有 race widescreen 下才
    安装 `GetDeviceData` vtable+40 hook；
  - 删除 mouse callback hook、SetCursorPos IAT hook 及其保存槽；
  - 完全删除主动 Unacquire/SetCooperativeLevel(5)/Acquire 调用及对应
    observation wrapper/statics，恢复“游戏自己管理 DInput”的零售行为；
  - `sample_native_cursor` 开头 gate 到 `race_mouse_mapping()`，前台不再
    更新 native cursor 缓存；
- 现有 driver 8/x86 11 测试与构建检查通过。

预期：输入 hook 只在 retail 的 race widescreen 条件下安装；前台不再有额外
DInput vtable 篡改或主动设备占用；GetDeviceData 在 race 下按 native wide
分支做相对坐标缩放，前台原样透传；SetCursorPos/mouse callback 在 v0 不可达
的本构建保持游戏原始实现，消除 F57 的额外 Acquire workaround。

### Batch 113 修复记录

#### Fix-098 DInput hook 安装条件下沉/移除额外 Acquire 干预

见上。


## 3.15 Batch 114：状态文档刷新（Fix-098，2026-12-17）

- 重新生成 `docs/DRIVER_AUDIT_STATUS.md`，修复索引到 Fix-098；
- 记录 Fix-096 顶点/索引动态扩容、Fix-097 上传 pending 路径清理、
  Fix-098 DInput hook 条件与额外 Acquire 移除；关闭 F40/F87/F45 遗留与 F57；
- 保留 F39/F91 overlay、UncappedFPS 可选项（F56/F89/F93、F77/F78）、
  movie CPU surface 链（F59/F61/F64）及低风险遥测/资源策略项；目标保持 active。

## 3.16 Batch 115：320x240 MAD 影片 frontend canvas 判定修正（已审，2026-12-17）

### 3.16.1 证据

- 历史驱动日志（`build/thrash_driver.log`）记录实际 MAD 帧：
  `mad: frame #0 src=... 320x240 mode=2 fmt=3`；
  解码帧是 320x240，而零售 `0x10029270` 的参数来自驱动 CPU surface 描述符：
  `a2=dword_1008C5D0=640`、`a3=dword_1008C5D4=480`、`a4=1280`、`a5=4`；
- 因此 `v15=640, v9=480` 的 frontend movie canvas 条件
  (`v15==640 && v9==480 && logicalW>640 && logicalH>480`) 对 320x240
  MAD 帧同样成立；`0x10028D50` 按 logicalH/480 放大 640x480 CPU surface
  并水平居中；
- 我方 Fix-095 把条件写成“源帧 width==640 && height==480”，导致实际
  320x240 影片在 16:9 逻辑分辨率（如 1920x1080）下被铺满整个 16:9 视口
  而不是 4:3 居中，属于画面比例错误。

### 3.16.2 Fix-099（其 frontend canvas 前提见 §3.84 修正）

- `gpu.rs::movie_canvas_rect` 条件改为仅依据逻辑分辨率
  `mode_w > 640 && mode_h > 480`（对应零售 CPU surface 恒为 640x480），
  不再检查解码源帧尺寸；
- 320x240 / 640x480 等解码帧均按 logicalH/480 放大到 4:3 居中矩形
  `w=640*scale,h=480*scale,x=(modeW-w)/2`；
- 单测新增 320x240 → 1920x1080 断言（x=240,w=1440,h=1080）；
- 现有 driver 8/x86 11/gfx 10 测试与 i686 构建通过。

预期：320x240 MAD 帧在 16:9 逻辑模式下按 retail frontend movie canvas
规则以 4:3 居中显示，不再横纵双向拉伸；640x480 帧行为不变。

### Batch 115 修复记录

#### Fix-099 320x240 MAD 影片 frontend canvas 判定修正

见上。

## 3.17 Batch 116：setvideomode 重置 pacer 相位基线（已审，2026-12-17）

### 3.17.1 证据

- 零售 `0x10020D20` 入口先执行：
  - `byte_110A517D=1`；
  - `qword_110A5150=0`、`qword_110CF758=0`、`byte_110CF760=0`；
  - 清 `dword_110B3894`、`dword_110990F8` 等 pending 标志；
  - `sub_10017AC0()`、`qword_110B3878=0`、`dword_1008CF64=mode`；
- 其中 `qword_110A5150`/`qword_110CF758` 是 Fix-094 目标相位 pacing 的
  baseline；模式切换后必须丢弃旧相位，否则新模式的 FPSLimit/mode1 pacer
  会按旧周期网格等待或误判大间隔；
- 我方 `setvideomode` 已清 pending flags 并更新 mode index，但 renderer 的
  `pace_base` 未重置。

### 3.17.2 Fix-100

- `nfs4-gfx/src/renderer.rs` 新增 `Renderer::reset_pacing()`，将 `pace_base`
  清为 None；
- `nfs4-thrash-driver/src/gpu.rs::set_videomode` 在更新逻辑模式前调用
  `renderer_mut().reset_pacing()`；
- 现有 gfx 10 / driver 8 / x86 11 测试与 i686 构建通过。

预期：每次 `THRASH_setvideomode` 后 FPSLimit/mode1 目标相位从新模式重新
建立，不再继承上一模式的 QPC baseline；与 0x10020D20 的
qword_110A5150/110CF758 重置一致。

### Batch 116 修复记录

#### Fix-100 setvideomode 重置 pacer 相位基线

见上。

## 3.18 Batch 117：纹理释放复用缓存（已审，2026-12-17）

### 3.18.1 证据

- 零售 `0x100338D0`（tfree 销毁路径）与 `0x10033AC0`（treset 清理路径）
  维护 56 字节纹理 cache（最多 512 项、总像素预算约 8 MiB），同尺寸的
  新纹理可复用旧 image/view/descriptor 资源，避免反复分配/销毁；
- 我方此前 `Renderer::free_texture` 在 `vkDeviceWaitIdle` 后无条件销毁
  image/view/descriptor/memory；`create_texture` 每次新建全部 Vulkan 资源，
  频繁关卡切换会产生额外分配/销毁开销（F46）；
- 我方 `create_texture` 的 descriptor 已固定绑定 default sampler 与
  uniform buffer（动态偏移），因此缓存 texture 的 base descriptor 可直接复用；
  image 上传路径已用 `uploaded_images` 判断 first_use，缓存 image 保留在集合中
  时再次上传会走 SHADER_READ_ONLY → TRANSFER_DST 正确 barrier。

### 3.18.2 Fix-101

- `nfs4-gfx/src/renderer.rs`：
  - 新增常量 `TEXTURE_CACHE_MAX_ENTRIES=512`、
    `TEXTURE_CACHE_MAX_BYTES=8 MiB` 与 `texture_cache: Vec<Texture>` 字段；
  - `free_texture`：等待 GPU idle、释放 point/repeat 额外 descriptor 后，
    若缓存条目数与像素字节预算允许，将 Texture 资源（image/memory/view/
    base descriptor/dimensions）移入缓存，保留 `uploaded_images`/
    `ready_images` 记录；超限时按原逻辑立即销毁并移除集合；
  - `create_texture`：优先查找同尺寸缓存项，取出后立即用新像素调用
    `upload_image`（first_use=false barrier），返回新的 TextureId；上传失败
    则释放该缓存资源并返回错误；
  - `reset_textures`：清空并释放缓存中的 descriptor/image/view/memory；
    Drop 同步销毁缓存资源；
- 现有 gfx 10 / driver 8 / x86 11 测试与 i686 构建通过。

预期：频繁 tfree/talloc 同尺寸纹理时复用 Vulkan image/view/descriptor，
减少显存分配/销毁开销，缓存上限与零售 512 项/8 MiB 策略一致；复用上传
沿用现有 mip 生成与 layout 转换，不改变渲染内容。

### Batch 117 修复记录

#### Fix-101 纹理释放复用缓存

见上。


## 3.19 Batch 118：状态文档刷新（Fix-101，2026-12-17）

- 状态索引更新到 Fix-101；F46 纹理复用缓存标记已修（Fix-101）；
- 本轮验证：driver lib 8 passed、x86 lib 11 passed、gfx lib 10 passed、
  i686 driver 构建通过、64/32-bit host 冒烟通过、函数附录 pending=0；
- 剩余清单保持 F39/F91 overlay、UncappedFPS 可选项（F56/F89/F93、
  F77/F78）、movie CPU surface 链（F59/F61/F64）及低风险遥测/资源策略项；
  目标保持 active。

## 3.20 Batch 119：pre-context 观察 hook 与 pending 标志生命周期对齐（已审，2026-12-17）

### 3.20.1 证据

- 零售 `0x10019CC0`（由 `0x10019D60` pre-context 包装器调用）：
  - 读取 `dword_1008CF64`（当前 mode index）；
  - 仅当 mode==1 且 `MEMORY[0x828FE8]==0` 时清 `dword_110B3894`
    并置 `dword_11098320=1`；
- 零售 `0x1001FFB0`（THRASH_pageflip）：
  - 在 `sub_10007D00`（FPSLimit/mode1 pacer）之前读取 pending 标志；
  - `sub_1003D590`（present）之后才清 `dword_11098320` 与 `dword_110990F8`；
  - pageflip **不**清 `dword_110B3894`（由 clearwindow/setstate/setvideomode/
    pre-context 清）；
- 我方之前：
  - 没有安装 pre-context hook，`precontext_pending()` 直接实时轮询
    `MEMORY[0x828FE8]==0`；若同帧后续 `sub_511120(1)` 将其改回 1，零售的
    latched `dword_11098320` 仍为 1 而实时轮询会误判为 0；
  - `gpu::pageflip` 在 present **之前**调用 `clear_pending_flags()`，把
    PENDING_LOAD/PENDING_MODE 提前清掉，pacer 读到的状态不完整；
  - 未建模 dword_11098320。

### 3.20.2 Fix-102

- `nfs4-thrash-driver/src/precontext.rs`（x86）：
  - 校验 `0x51114B` 为 `call 0x43A6F0` 后生成 trampoline：
    pushfd/pushad → `gpu::pre_context_observe()` → popad/popfd →
    call 原 `0x43A6F0` → ret；
  - 仅在 Widescreen 或 UncappedFPS 启用时安装（对应 0x1001B4A0 条件）；
  - 安装成功后 `gpu::mark_precontext_hook_active()`；
- `gpu.rs`：
  - 新增 `PENDING_PRECONTEXT`（dword_11098320）与
    `PRECONTEXT_HOOK_ACTIVE`；
  - `pre_context_observe()` 实现 `0x10019CC0` 条件：mode==1 且
    game `0x828FE8==0` → 清 PENDING_MODE、置 PENDING_PRECONTEXT；
  - `precontext_pending()` 优先读 latched flag；hook 未安装时保留原实时
    条件作为 fallback；
  - 新增 `clear_pageflip_pending()`：仅清 PENDING_PRECONTEXT 与
    PENDING_LOAD（对应 pageflip 清 dword_11098320/110990F8），不再在
    pageflip 清 PENDING_MODE；
  - `gpu::pageflip` 移除 present 前的 `clear_pending_flags()`，改为在
    `gpu.present()` 之后调用 `clear_pageflip_pending()`；
- `lib.rs` 注册并调用 `precontext::install_hook()`；
- 现有 driver 8/x86 11 测试、i686 构建与 host 冒烟通过。

预期：mode1 前端的 64Hz pacing 按 retail 真实 latched pending 状态跳过
loading/menu 过渡帧；pre-context 阶段的清零/置位时序与
pageflip→present→clear 一致；Widescreen=0 且 UncappedFPS=0 时不安装 hook，
保持原生路径。

### Batch 119 修复记录

#### Fix-102 pre-context 观察 hook 与 pending 标志生命周期对齐

见上。

## 3.21 Batch 120：memory type 失败回退到 index 0（已审，2026-12-17）

### 3.21.1 证据

- 零售 `0x1002ACA0`（memory type 选择）：
  - 调用 `vkGetPhysicalDeviceMemoryProperties`；
  - 遍历 `memoryTypeCount`，要求 `(typeBits & (1<<i))!=0` 且
    `(propertyFlags & wanted)==wanted`；
  - 若无匹配（或 memoryTypeCount==0）直接 `return 0`；调用方仍把该 0
    作为 `memoryTypeIndex` 传给 `vkAllocateMemory`；
- 我方 `allocate_memory` 之前对无匹配情况直接返回
  `Err("no suitable Vulkan memory type")`，在资源创建早期中止（F86）。

### 3.21.2 Fix-103

- `nfs4-gfx/src/renderer.rs::allocate_memory`：
  - 无匹配时记录 warning 并返回 index 0，继续走正常的
    `vkAllocateMemory`（若设备仍拒绝则照常返回错误）；
  - 与零售 0x1002ACA0 的返回语义一致；
- 现有 gfx 10 / driver 8 / x86 11 测试与 i686 构建通过。

预期：在支持标准内存类型的设备上行为不变；在异常/精简设备上不再由我方
提前终止资源创建，而是与零售一样尝试 type 0 并由 Vulkan 返回最终错误。

### Batch 120 修复记录

#### Fix-103 memory type 失败回退到 index 0

见上。

## 3.22 Batch 121：setvideomode/客户端尺寸变化触发 swapchain 重建（已审，2026-12-17）

### 3.22.1 证据

- 零售 `0x10020D20`（THRASH_setvideomode）在更新逻辑模式后查询
  `vkGetPhysicalDeviceSurfaceCapabilitiesKHR`；
  - 若 surface 当前 extent（v23/v24）与已记录物理尺寸
    `dword_1008BB30/34` 相同且 triple-buffer 已应用，则 `[PERF][MODE_REUSE]`
    跳过 idle/swapchain 重建；
  - 否则 `vkDeviceWaitIdle` 后销毁旧 swapchain 并调用 0x100249E0 重建；
- 我方 setvideomode 只更新逻辑模式和 layout；swapchain 仅在 HWND 改变、
  `OUT_OF_DATE` 或 triple-buffer 变化时重建。若模式/窗口切换改变 Win32
  窗口 client 尺寸，而 swapchain 仍按旧 `window_size` 重建/使用，会留下
  旧尺寸 surface（F72）。

### 3.22.2 Fix-104

- `nfs4-thrash-driver/src/gpu.rs::Gpu::ensure_frame`（帧边界、render pass
  尚未开始时）：
  - 读取当前 game HWND 的 client 尺寸 `client_size_of(self.hwnd)`；
  - 与 renderer 当前 swapchain extent 比较；若两者非零且不同，记录日志并调用
    `renderer_mut().request_resize(cw, ch)`；
  - renderer 在 end_frame/共享路径按新窗口尺寸重建 swapchain（沿用现有
    `recreate_swapchain` 的 texture 保留与 resize 布局更新）；
- 现有 driver 8/x86 11/gfx 10 测试与 i686 构建通过。

预期：窗口/模式改变造成 client 尺寸变化后，下一帧前请求 swapchain 重建，
surface extent 跟随新的 client 尺寸；相同尺寸时走现有复用路径不额外重建，
对应零售 setvideomode 的 caps/extent 比较语义。

### Batch 121 修复记录

#### Fix-104 setvideomode/客户端尺寸变化触发 swapchain 重建

见上。

## 3.23 Batch 122：CameraInterpolation 最终覆盖语义对齐（已审，2026-12-17）

### 3.23.1 证据

- 零售 `0x1001B4A0` 最终覆盖段：
  - `byte_110984B4 = byte_11098450`（CameraInterpolation 被 UncappedFPS 覆盖）；
  - `byte_110A517B = 0`（VehicleInterpolation 在本构建强制关闭）；
  - `byte_110990E6 = byte_11098450`（SimulationTiming 被 UncappedFPS 覆盖）；
  - `byte_110A5144 = 0`、`byte_11098287 = 0`、`byte_110A5146 = 0`、
    `byte_110984B5 = 0`、`byte_11098280 = 0` 等相机辅助开关同样强制关闭；
- 我方 `about` 之前仍直接读取 `[Performance] CameraInterpolation` 单键决定
  是否安装相机 pose 采样 scaffold；因而当 UncappedFPS=0 但该键=1 时会错误
  安装（零售会忽略该键并强制关闭），UncappedFPS=1 但键缺省时又不会安装。

### 3.23.2 Fix-105

- `lib.rs::about`：
  - 删除 `retail_ini_bool("Performance","CameraInterpolation",false)` 分支；
  - 改为在最终 `uncapped` 标志为真时安装现有相机 hook scaffold 并启用
    只读 pose 采样（与零售 `byte_110984B4=UncappedFPS` 门控一致）；
  - 配置报告更新：CameraInterpolation/SimulationTiming 标注
    “overridden by UncappedFPS”，VehicleInterpolation 标注
    “forced off in this build”；
- 现有 driver 8/x86 11 测试与 i686 构建通过。

预期：单键 CameraInterpolation 不再单独生效；只在 UncappedFPS=1 时进入
相机采样 scaffold；UncappedFPS=0 时与零售一样保持关闭；F53 的该键覆盖
差异关闭。

### Batch 122 修复记录

#### Fix-105 CameraInterpolation 最终覆盖语义对齐

见上。

## 3.24 Batch 123：FrontEndStretch 运行时状态与 pre-context 清除（已审，2026-12-17）

### 3.24.1 证据

- 零售 `0x10020D20`（setvideomode）计算并写入 `byte_11095A67`：
  `byte_110990E5(FrontEndStretch 配置) && a1==1 && w==640 && h==480 && dword_110CF2F4(race latch)==0`；
- `0x1002A860`（pre-context 调用）若 `byte_11095B26 ||
  byte_11095ACF(sub_10004420) || byte_11095A67` 为真，则清
  `byte_11095A67=0`、`byte_11095B24=0`，并在 renderer active 时重新计算
  WORLD viewport（sub_10029BB0/29DA0）；
- 我方 layout 之前每次直接用静态配置+mode index+640x480+latch 计算
  stretch，没有建模 byte_11095A67 被 pre-context 清除的运行时语义；
  在 mode1/640x480 且 FrontEndStretch=1 的游戏流程中会在 pre-context 后继续
  保持拉伸，而零售会恢复 4:3 WORLD viewport。

### 3.24.2 Fix-106

- `gpu.rs`：
  - 新增 `FRONTEND_STRETCH_ACTIVE`（对应 byte_11095A67）；
  - `set_videomode` 按零售条件更新该 active 标志；
  - `layout` 改为读取 active 标志决定是否铺满窗口；
  - `pre_context_observe` 增加 `0x1002A860` 清除逻辑：当
    `race_mouse_mapping() || FRONTEND_STRETCH_ACTIVE` 为真时清 active；
- 现有 driver 8/x86 11/gfx 10 测试与 i686 构建通过。

预期：FrontEndStretch 只在 setvideomode 后/满足条件时短暂生效；进入 race
pre-context（或 race_mouse_mapping 成立）后被清除，后续 layout 恢复 4:3
适配，与零售 byte_11095A67 的置位/清除生命周期一致。

### Batch 123 修复记录

#### Fix-106 FrontEndStretch 运行时状态与 pre-context 清除

见上。

## 3.25 Batch 124：pre-context 清除 FrontEndStretch 后同帧刷新 viewport（已审，2026-12-17）

### 3.25.1 证据

- 零售 `0x1002A860` 在清除 `byte_11095A67`/`byte_11095B24` 后，若
  renderer active（`byte_11095A9C !=0`）会立即调用
  `sub_10029BB0` 计算 WORLD area 并 `sub_10029DA0` 设置 viewport/scissor；
- Fix-106 中我方 pre_context_observe 仅清除了 `FRONTEND_STRETCH_ACTIVE`，
  layout 要到下一次 `clearwindow`/`update_layout` 才刷新，存在最多一帧的
  viewport 延迟，与零售同帧立即切换 WORLD viewport 不一致。

### 3.25.2 Fix-107

- `gpu.rs`：
  - 新增 `refresh_layout()`：安全地 `try_borrow_mut` GPU 并调用
    `Gpu::update_layout()` 立即重算 logical rect/sx/sy；
  - `pre_context_observe` 在检测到原本 active 的 FrontEndStretch 被清除时
    调用 `refresh_layout()`，与 `0x1002A860` 的 `sub_10029DA0` 同步；
  - 若仅 race_mouse_mapping 且 stretch 本来未激活，不额外刷新；
- 现有 driver 8/x86 11/gfx 10 测试与 i686 构建通过。

预期：pre-context 清除拉伸状态的当帧即恢复 4:3 WORLD viewport，不再在
下一帧前继续使用拉伸布局；与零售 pre-context 的 viewport 更新时机一致。

### Batch 124 修复记录

#### Fix-107 pre-context 清除 FrontEndStretch 后同帧刷新 viewport

见上。

## 3.26 Batch 125：wide 逻辑模式的 surface 适配规则对齐（已审，2026-12-17）

### 3.26.1 证据

- 零售 `0x10029BB0`（WORLD/HUD area 计算，RaceWidescreen=0 本构建路径）：
  - 若 `byte_11095A67`（FrontEndStretch）非0 → 返回整个 physical surface
    `(0,0,surfaceW,surfaceH)`；
  - 否则若 `sub_100299A0()` 为真（logicalW>4:3）→ 同样返回整个 surface；
  - 否则按 4:3 在 surface 内居中适配（`sub_100299E0` 的 4:3 分支 /
    `sub_100298D0`）；
- 我方 `layout` 之前总是用 `fit(logical_mode, surface)` 等比适配；当窗口
  client 的宽高比与 wide 逻辑模式不一致时，会额外加黑边/letterbox，而零售
  对 >4:3 的逻辑模式直接铺满整个 surface（非等比缩放）。

### 3.26.2 Fix-108

- `gpu.rs`：
  - 新增 `layout_rect(mode_w, mode_h, surface_w, surface_h, frontend_stretch)`：
    - `frontend_stretch` 或 `3*mode_w > 4*mode_h` → 返回完整 surface；
    - 否则走原有 `fit`（4:3 居中）；
  - `layout` 改为调用 `layout_rect`，保留 sx/sy 计算；
  - 新增 `layout_tests::wide_logical_mode_uses_full_surface_like_sub_10029bb0`：
    1280x720 on 1024x768 → full surface；640x480 on 1280x720 → 160,0,960,720；
    FrontEndStretch → full surface；
- 现有 driver lib 9 passed / x86 lib 12 passed / gfx lib 10 passed 与 i686 构建通过。

预期：wide 逻辑模式铺满整个 client surface（与零售 0x10029BB0/0x100299A0
一致），4:3 模式仍保持居中 pillarbox/4:3 适配。

### Batch 125 修复记录

#### Fix-108 wide 逻辑模式的 surface 适配规则对齐

见上。

## 3.27 Batch 126：影片 present 视口沿用 0x10029BB0 的 logical area 规则（已审，2026-12-17）

### 3.27.1 证据

- 零售 `0x10029270` 在 CPU surface 上传后，通过普通 THRASH 状态/渲染链
  （`sub_10034F40` → `sub_1003B640` → `sub_1003D590`）绘制影片 quad；
  其 viewport 由 render pass 当前的 logical area 决定，而该 area 使用
  `0x10029BB0` 的规则（wide 逻辑模式/前端 stretch → 整个 physical surface，
  否则 4:3 居中）；
- 我方 Fix-108 已把正常绘制路径的 layout 改为该规则，但
  `gpu::present_cpu_surface` 仍直接调用 `fit_rect(vw_all,vh_all,mode_w,mode_h)`，
  因此窗口宽高比与 wide 逻辑模式不一致时，影片仍被额外 letterbox，与零售
  的 viewport 不一致。

### 3.27.2 Fix-109（其 4:3 居中前提见 §3.84 修正）

- `gpu.rs::present_cpu_surface`：
  - 将影片 logical viewport 计算从 `fit_rect` 改为
    `layout_rect(mode_w, mode_h, vw_all, vh_all, FRONTEND_STRETCH_ACTIVE)`；
  - 后续 `movie_canvas_rect` 的 640x480 frontend canvas 缩放/居中仍在该
    视口内进行，与 Fix-099 的 4:3 居中规则叠加；
- 现有 driver lib 9 passed / x86 lib 12 passed / gfx lib 10 passed 与
  i686 构建通过。

预期：影片绘制使用的 logical viewport 与 world/HUD 路径一致（wide 模式
铺满 physical surface；4:3 模式居中），不再因窗口 aspect 与逻辑模式不同
而在影片上额外加黑边。

### Batch 126 修复记录

#### Fix-109 影片 present 视口沿用 0x10029BB0 的 logical area 规则

见上。

## 3.28 Batch 127：smooth clock source-gap/暂停 hold 状态对齐（已审，2026-12-17）

### 3.28.1 证据

- 零售 `0x1001A150`：
  - 模式变化时调用 `sub_1000A1B0` 重置全部时钟状态；
  - 暂停标志 `MEMORY[0x853B24]!=0` 时进入 hold（保存 QPC/native 边界，
    直接发布 native）；暂停结束后退出 hold 并重置边界后发布 native；
  - 预测接受窗口使用 `v21`：当 native tick 未变化且距上次 source tick
    更新时间超过 `QPC_freq/8` 时，允许 `native-predicted < -8`；
    否则只接受 [-8,+8]；
- 我方旧实现：
  - 没有 mode-change 状态重置；
  - `big_gap = elapsed_since_anchor > freq/8`，与零售“距 native 源 tick 最后
    变化时间”的语义不同；
  - 暂停仅每帧重置 anchor，无 hold 状态转换。

### 3.28.2 Fix-110

- `patches.rs::SmoothState` 新增 `last_mode`、`last_native`、
  `last_native_qpc`、`hold`；
- `smooth_tick_rust`：
  - mode>1 或 mode 变化时重置 anchor/source/hold 状态；
  - pause!=0 进入 hold 并发布 native；pause 清除后退出 hold、重置
    anchor/source 边界并发布 native；
  - 记录 native tick 变化时的 QPC（`last_native_qpc`）；native 未变化且
    超过 freq/8 时置 source_gap，用于 `delta < -8` 的接受条件；
  - resync 时同步更新 source 边界；
- 现有 driver lib 9/x86 lib 12 测试与 i686 构建通过。

预期：UncappedFPS 下暂停/恢复、模式切换与 source 长时间未更新的时钟行为
更接近 0x1001A150；常规 64Hz 预测窗口与 resync 日志保持原行为。

### Batch 127 修复记录

#### Fix-110 smooth clock source-gap/暂停 hold 状态对齐

见上。

## 3.29 Batch 128：DllMain Attach 日志复刻（已审，2026-12-17）

### 3.29.1 证据

- 零售 `0x1004566C`/`0x10021C80`（DLL CRT 入口/DllMain）在 reason==1
  （DLL_PROCESS_ATTACH）时调用 `DisableThreadLibraryCalls`、初始化日志并写：
  `[INFO] THRASH DLL Attached natively.`；
- 我方 Rust cdylib 之前没有该 Attach 标记，日志首行从 init/about 开始，
  属于 DllMain 生命周期/日志差异（状态文档末尾项）。

### 3.29.2 Fix-111

- `lib.rs` 增加 x86 Windows CRT 初始化项：
  - `#[used] #[link_section = ".CRT$XCU"]` 的 `THRASH_DLL_ATTACH_INIT`；
  - `thrash_dll_attach_log()` 先检查进程是否加载了 `nfs4.exe`
    （`GetModuleHandleW("nfs4.exe") != 0`），仅在游戏 DLL 场景输出
    `log_line("THRASH DLL Attached natively.")`；host/测试进程跳过；
- 32-bit host 冒烟与 i686 driver 构建通过，确认 CRT 初始化项执行不影响
  宿主启动。

预期：驱动被 nfs4.exe 加载时在 DLL attach 阶段输出与零售一致的
`[INFO] THRASH DLL Attached natively.` 日志；日志未启用时按现有 LogLevel
规则静默，不改变其他导出行为。

### Batch 128 修复记录

#### Fix-111 DllMain Attach 日志复刻

见上。

## 3.30 Batch 129：UncappedFPS 下 skip-render limiter bypass 补丁（已审，2026-12-17）

### 3.30.1 证据

- 零售 `0x1001B4A0` 在最终 `byte_11098450`（UncappedFPS）非 0 时：
  - `byte_110990FE`（LoopPacingTelemetry）最终被强制清 0，不安装
    trace native/final skip-render gate 补丁；
  - 仍无条件调用 `sub_10001220("bypass skip-render limiter", 0x51C9B4,
    模板 0x10079014, 新字节 0x10078DFC, 8)`：
    - 期望 `3B 35 34 3B 85 00 7D 12`
      (`cmp esi,[0x853B34]; jge 0x51C9CE`)；
    - 补丁 `E9 15 00 00 00 90 90 90` (`jmp 0x51C9CE`)，跳过
      `dword_853B7C=1` 的 skip-render limiter 置位；
- 我方 about 之前只安装了 smooth clock/input gate，没有该补丁（F77/F78
  的 skip-render bypass 缺口）。

### 3.30.2 Fix-112

- `patches.rs` 新增 `apply_skip_render_bypass()`：
  - 通过现有签名校验 `patch()` 对 game VA `0x51C9B4` 写 8 字节
    `E9 15 00 00 00 90 90 90`；
- `lib.rs::about` 在最终 `uncapped` 为真时调用该补丁（与零售
  `byte_11098450!=0` 条件一致）；
- 现有 driver lib 9/x86 lib 12 测试与 i686 构建通过。

预期：UncappedFPS=1 时游戏跳过 skip-render limiter，不再由该分支置
`dword_853B7C=1`；UncappedFPS=0 时保持原字节与原生行为，与零售
0x1001B4A0 的补丁条件/模板一致。

### Batch 129 修复记录

#### Fix-112 UncappedFPS 下 skip-render limiter bypass 补丁

见上。

## 3.31 Batch 130：load-slide 背景卡片沿用 logical area 规则（已审，2026-12-17）

### 3.31.1 证据

- 我方 `Gpu::paint_load_card`（load 阶段将快照卡片重绘为背景）此前仍调用
  `fit_rect(sw, sh, mode_w, mode_h)` 计算 quad 尺寸；Fix-108/109 已把
  world/HUD 与影片路径统一到零售 `0x10029BB0` 的 logical area 规则：
  wide 逻辑模式/前端 stretch 铺满 physical surface，否则 4:3 居中；
- 当 client 宽高比与 wide 模式不一致时，快照背景仍会 letterbox，与
  当前 world viewport 不一致（背景边缘出现黑边）。

### 3.31.2 Fix-113

- `gpu.rs::paint_load_card`：
  - 使用 `layout_rect(mode_w, mode_h, sw, sh, FRONTEND_STRETCH_ACTIVE)`
    取得 viewport 尺寸 (w,h) 后再生成全屏 quad；
  - 与 `layout`/`present_cpu_surface` 使用同一 area 规则；
- 现有 driver lib 9/x86 lib 12/gfx lib 10 测试与 i686 构建通过。

预期：load-slide 背景卡片与当前帧 world/HUD viewport 完全一致，在 wide
模式/任意 client aspect 下不再出现额外黑边；4:3 模式仍按 4:3 居中显示。

### Batch 130 修复记录

#### Fix-113 load-slide 背景卡片沿用 logical area 规则

见上。

## 3.32 Batch 131：clearwindow_keep 快照背景沿用 logical area 规则（已审，2026-12-17）

### 3.32.1 证据

- Fix-113 已把 `paint_load_card` 改为 `layout_rect`，但
  `gpu::clearwindow_keep` 在绘制 freeze 快照作为背景时仍调用
  `fit_rect(sw, sh, mode_w, mode_h)`，存在同样的 viewport 不一致；
- 零售中所有经 THRASH 绘制到当前帧的背景/卡片均使用当前 render pass 的
  logical area（0x10029BB0 规则），不应与 world viewport 分歧。

### 3.32.2 Fix-114

- `gpu.rs::clearwindow_keep` 的 freeze 卡片 quad 尺寸改为
  `layout_rect(gpu.mode_w, gpu.mode_h, sw, sh, FRONTEND_STRETCH_ACTIVE)`；
- 删除已无调用者的 `fit_rect` 包装函数（`fit` 仍供 `layout_rect` 使用）；
- 现有 driver lib 9/x86 lib 12 测试与 i686 构建通过。

预期：load-slide 的两个快照背景绘制路径（paint_load_card 与
clearwindow_keep）与 world/movie 使用同一 logical area；wide 模式任意
client aspect 下不再额外 letterbox。

### Batch 131 修复记录

#### Fix-114 clearwindow_keep 快照背景沿用 logical area 规则

见上。

## 3.33 Batch 132：race-widescreen latch 清除与 FrontEndStretch 计算顺序对齐（已审，2026-12-17）

### 3.33.1 证据

- 零售 `0x10020D20` 的 latch 逻辑：
  - Widescreen 开启且 mode 属于 `{2,4,20}` 或 logicalW>4:3 时
    `dword_110CF2F4=1`；
  - Widescreen 开启、mode==1 且 latch 非 0 时，条件分支走到
    `v9=0; goto LABEL_31`，把 latch 清为 0，再进入 LABEL_32 更新逻辑尺寸；
  - Widescreen 关闭时同样以 `v9=0` 清 latch；
  - `byte_11095A67`（FrontEndStretch）在 latch 更新之后读取
    `latch==0 && config && mode==1 && 640x480` 计算；
- 我方 `gpu::set_mode` 之前只在 wide 条件成立时置 `RACE_WIDESCREEN_LATCH=1`，
  **从未清除**；因此从 wide 模式切回 mode1 后 latch 保持 1，导致
  FrontEndStretch 永远无法再激活，且 race_mouse_mapping 可能误判；
  `set_videomode` 也在 `set_mode` 更新 latch 之前提前计算 stretch active。

### 3.33.2 Fix-115

- `gpu.rs::set_mode`：
  - 按零售规则更新 latch：Widescreen=false → 0；wide_mode/aspect_wide → 1；
    index==1 且当前 latch=1 → 清 0；其余保持；
  - latch 更新后再计算 `FRONTEND_STRETCH_ACTIVE`
    （config && index==1 && 640x480 && !latch）；
  - `update_layout` 紧随其后使用新的 stretch 状态；
- `gpu.rs::set_videomode` 删除提前的 stretch active 计算，统一由 `set_mode`
  完成；
- 现有 driver lib 9/x86 lib 12/gfx lib 10 测试与 i686 构建通过。

预期：从 wide 模式切回 mode1 时 latch 正确清零，FrontEndStretch 可重新生效；
latch 更新与 FrontEndStretch 判定的顺序和零售 0x10020D20 的 LABEL_31→
LABEL_32 路径一致。

### Batch 132 修复记录

#### Fix-115 race-widescreen latch 清除与 FrontEndStretch 计算顺序对齐

见上。

## 3.34 Batch 133：camera FOV post-helper 的 byte_110984B6 门控对齐（已审，2026-12-17）

### 3.34.1 证据

- 零售 `0x10019D50`（pre-context hook）：
  `byte_110984B6 = sub_10004420()`；
- 零售 `0x100068D0`（camera projection post-helper）仅当
  `byte_110984B6 != 0 && sub_10004420()` 时执行 FOV 后处理/日志/计数器；
- 我方 Fix-093 的 camera_post 直接用实时的 `race_mouse_mapping()` 判断，
  没有建模 pre-context 设置的 latched `byte_110984B6`；在 pre-context 尚未
  观察或 race latch 刚变化时可能与零售门控不同。

### 3.34.2 Fix-116

- `gpu.rs`：
  - 新增 `CAMERA_FOV_RACE`（对应 byte_110984B6）与 `camera_fov_race()`；
  - `pre_context_observe` 每次调用时写入 `race_mouse_mapping()`
    （即 0x10019D50 的 `byte_110984B6 = sub_10004420()`）；
- `camera.rs::camera_post` 的 FOV 后处理条件改为
  `camera_fov_race() && race_mouse_mapping()`，对应 0x100068D0；
  lens scale pre-helper（0x10007260）仍只检查 race/FOV hook 状态；
- 现有 driver lib 9/x86 lib 12/gfx lib 10 测试与 i686 构建通过。

预期：camera FOV 后处理只在 pre-context 已观察且 race widescreen 成立时执行，
门控时序与零售 byte_110984B6 + sub_10004420 一致；lens scale 与投影 H 归一化
行为不变。

### Batch 133 修复记录

#### Fix-116 camera FOV post-helper 的 byte_110984B6 门控对齐

见上。

## 3.35 Batch 134：sync(0) load-slide pending 判定改用调用栈扫描（已审，2026-12-17）

### 3.35.1 证据

- 零售 `0x10021320`（THRASH_sync）a1==0 分支：
  - 调用 `sub_1001E0A0()` → `sub_1001DFF0(&retaddr)`；
  - `sub_1001DFF0` 扫描调用栈 `this[0..=0x30]` 的 32-bit 值，若命中
    `0x4E79B0..=0x4E7AC7` 或 `v-0x4F73B0 <= 0x369` 则返回 1；
  - 仅当该扫描为真时 `dword_110B3894 = 1`（我们的 PENDING_MODE）；
  - 另外若 sync 调用返回地址为 `0x4E7BA7`，设置 load-slide 内部标志
    `byte_110CF76F=1`、`byte_110D7DDE=0`、`byte_110D7DDD=1`（render pass
    分层状态；当前渲染器不区分该层）；
- 我方 `sync0_pending_mode()` 之前用 `LOAD_PHASE/PENDING_LOAD/PENDING_MODE`
  启发式代替调用栈扫描，可能在 load-slide 已结束但启发式仍为 true 时错误
  设置 PENDING_MODE，影响 mode1 64Hz pacer 的 pending 判定。

### 3.35.2 Fix-117

- `lib.rs`：
  - x86 `_THRASH_sync@4` 改为 naked 导出，读取 `[esp]` 返回地址与 `esp`
    栈快照并调用 `sync_with_caller(caller, stack, kind)`；`ret 4` 保持
    stdcall 栈平衡；
  - 64-bit host 仍走 `sync(kind)`（无栈快照）；
- `gpu.rs::sync0_pending_mode(caller: Option<(usize, usize)>)`：
  - 有栈快照时实现 `sub_1001DFF0` 的 0..=0x30 dword 扫描及两段地址范围；
    命中才置 PENDING_MODE；
  - 无栈快照（host）保留旧启发式 fallback；
- 现有 driver lib 9/x86 lib 12 测试与 i686 构建通过。

预期：游戏 sync(0) 仅在调用栈确实来自 load-slide 函数时置 PENDING_MODE，
mode1 pacer 的 pending 判定与零售 sub_1001E0A0 一致；host 行为不变。

### Batch 134 修复记录

#### Fix-117 sync(0) load-slide pending 判定改用调用栈扫描

见上。

## 3.36 Batch 135：clearwindow load-slide 检测补齐 sub_1001DFF0 栈扫描（已审，2026-12-17）

### 3.36.1 证据

- 零售 `sub_1001E230`（THRASH_clearwindow）调用两个检测：
  - `sub_1001E110(retaddr, &retaddr)`：直接返回地址
    `0x4E7A53/0x4E7A6F/0x4E7A8B`，或当返回地址为共享窗口 helper
    `0x46CE59` 时扫描 `stack[1..=0x28]` 中的 `0x4E7A4D/0x4E7A69/0x4E7A85`；
  - `sub_1001DFF0(&retaddr)`：扫描 `stack[0..=0x30]`，命中
    `0x4E79B0..=0x4E7AC7` 或 `v - 0x4F73B0 <= 0x369` 也视为 load-slide；
- 我方 clearwindow 之前：
  - 直接地址表混入了旧版本的 `0x4E7A13/2F/4B`；
  - 只实现 sub_1001E110 的 0x46CE59 栈扫描且范围放宽到 0..0x60；
  - 未实现 sub_1001DFF0 的地址范围扫描，可能漏判来自 0x4F73B0 等
    load-slide 调用链的 clearwindow，导致错误清屏/错误 pending flags。

### 3.36.2 Fix-118

- `lib.rs::clearwindow_impl`：
  - `LOAD_SLIDE_DIRECT` 精确为 `0x4E7A53/6F/8B`；
  - `0x46CE59` 栈扫描范围改为 `1..=0x28`，命中
    `0x4E7A4D/69/85`；
  - 增加 `sub_1001DFF0` 等价扫描：`stack[0..=0x30]` 命中
    `0x4E79B0..=0x4E7AC7` 或 `v - 0x4F73B0 <= 0x369`；
- 现有 driver lib 9/x86 lib 12 测试与 i686 构建通过。

预期：load-slide 期间来自直接调用、共享 helper 及其它 load 调用链的
clearwindow 都被正确识别为 load_slide，保持冻结画面且设置正确 pending
标志；普通 clearwindow 仍执行清屏。

### Batch 135 修复记录

#### Fix-118 clearwindow load-slide 检测补齐 sub_1001DFF0 栈扫描

见上。

## 3.37 Batch 136：retail 配置键最终覆盖语义的审计报告对齐（已审，2026-12-17）

### 3.37.1 证据

- 零售 `0x1001B4A0` 末尾最终覆盖（已多次核对）：
  - `byte_11098455`（MailboxPresentation）= `UncappedFPS`；
  - `PresentWait`/`PhasePacedFPS`/`PhasePacedUncapped` 等请求被最终清零；
  - `SmoothMainLoopClock`/`SmoothInputQueueGate`/`CameraInterpolation`/
    `SimulationTiming` 由 `UncappedFPS` 覆盖；
  - `SmoothInputQueueAlignment` 强制 0，`byte_1008C5DC`（MenuFramePacing）
    强制 1，`vKey=0`（FPSCycleHotkey 不触发）；
  - `PresentationTimingTelemetry`/`LoopPacingTelemetry`/`ReplayTimingTelemetry`/
    `FPSTelemetry`/`LegacyFPSLogs` 最终强制关闭；
  - `VehicleInterpolation` 最终强制关闭；
- 我方 `about` 的配置诊断报告仍把部分键标为 "honoured"/"n/a"/"not ported"，
  与零售最终覆盖语义不一致，给排查误导（配置行为本身已按覆盖执行）。

### 3.37.2 Fix-119

- `lib.rs::about` 的配置报告列表更新：
  - SmoothMainLoopClock/MailboxPresentation/CameraInterpolation/SimulationTiming
    标注 "overridden by UncappedFPS"；
  - SmoothInputQueueAlignment/PresentWait/PhasePacedUncapped/PhasePacedFPS/
    CameraTickMultiplier/PresentationTimingTelemetry/LoopPacingTelemetry/
    ReplayTimingTelemetry/FPSTelemetry/LegacyFPSLogs/FPSCycleHotkey 标注
    "forced off in this build"；
  - MenuFramePacing 标注 "forced on in this build"；
  - 补充 Misc/MovieFixes、Display/Widescreen 条目；
- 仅诊断日志文本变化，不改变实际行为；
- 现有 driver lib 9/x86 lib 12 测试与 i686 构建通过。

预期：复制零售 vulkan.ini 时，`config:` 日志明确反映最终覆盖后的真实语义；
F68/F90/F92 中“键被驱动消费/最终覆盖”的审计状态与代码一致。

### Batch 136 修复记录

#### Fix-119 retail 配置键最终覆盖语义的审计报告对齐

见上。

## 3.38 Batch 137：MAD presenter trampoline 返回值/EFLAGS 语义对齐（已审，2026-12-17）

### 3.38.1 证据

- 零售 `0x1001F3F0`（CPU presenter wrapper）：
  ```
  call dword_10078F20   ; 原 0x544FC0，EAX=源帧指针
  pushf
  pusha
  call sub_1001F340     ; CPU surface 上传/呈现
  popa
  popf
  retn
  ```
  原 presenter 的返回值（EAX）与 EFLAGS 在 helper 调用前后被保存/恢复；
- 我方 mad trampoline 之前是：
  `pushad → mov eax,[esp+0x1c] → push eax → call original → call present_movie → popad → ret`；
  - present_movie 之后 popad 恢复的是调用前寄存器，**丢失**原 presenter 返回的
    EAX/寄存器和 EFLAGS；
  - game call site 0x4E8A9D 后续若使用返回寄存器/标志，行为与零售不同。

### 3.38.2 Fix-120

- `mad.rs` trampoline 重写为零售等价顺序：
  - `push eax` 保存源帧指针；
  - `call original 0x544FC0`（EAX=源指针，原调用约定不变）；
  - `pushfd; pushad` 保存原 presenter 返回的 EFLAGS/寄存器；
  - 从 `[esp+0x24]` 取源指针作为 cdecl 参数调用 `present_movie`；
  - `popad; popfd` 恢复原 presenter 返回寄存器/EFLAGS，再丢弃源指针副本并 ret；
- 更新 trampoline 字节偏移/重定位（orig call next ip=6，helper call
  next ip=18）；
- 现有 driver lib 9/x86 lib 12 测试与 i686 构建通过。

预期：CPU presenter 原函数的返回值/EFLAGS 在附加 GPU 上传后原样返回给游戏，
与零售 0x1001F3F0 的 push/original/pushf/pusha/helper/popa/popf 语义一致。

### Batch 137 修复记录

#### Fix-120 MAD presenter trampoline 返回值/EFLAGS 语义对齐

见上。

## 3.39 Batch 138：MAD format3 2x 水平插值/垂直去隔行转换移植（已审，2026-12-17）

### 3.39.1 证据

- 游戏原 presenter `sub_544FC0` 在 `dword_8C1984==2` 时调用
  `sub_555C10(height, format)`，后者 `a6` 即 [`Misc] MovieFixes`/movie
  format（历史日志 `mode=2 fmt=3` 对应 `a6==3`）：
  - `a6==3` 时先对偶数目的行（`for j=0; j<480; j+=2`）调用
    `sub_560982`（水平 2x 插值 YUV422）再 `sub_56070C`（YUV→RGB565）；
  - 若面积 `(destW * destH) > 153600`（640x480 > 320x240=76800 也成立）
    调用 `sub_55B000`；`dword_5C44A4==0` 时返回 1，继续奇数行；
  - 奇数行 `for j=1; j<479; j+=2`（239 行）用
    `sub_5609DE`（相邻两行平均 + 水平 2x 插值）再 `sub_56070C`；
  - 输出 640x480 RGB565 CPU surface（每行 318 dword=636 像素，
    右侧 4 像素/最后一行未写，保留缓冲初值）。
- 游戏函数地址：`sub_560982` 水平插值、`sub_5609DE` 行平均+插值、
  `sub_56070C` YUV→RGB565（已有 call_yuv_row）。
- 我方此前直接对每行 `sub_56070C` 做 320x240→GPU 上传，未实现
  format3 的 2x/去隔行；GPU 采样虽视觉近似，但像素/边缘与零售不同。

### 3.39.2 Fix-121

- `mad.rs` 新增纯 Rust 位运算实现：
  - `movie_hscale_row_982`：逐字节 0x7F 掩码平均/拼接的 `sub_560982`
    等价式，输出 `2*count` 个 YUV422 dword；
  - `movie_hscale_row_avg_9de`：先对两行做 `(a+b)>>1 & 0x7F7F7F7F`，
    再按同一 7-bit 掩码插值，输出 `2*count` 个 YUV422 dword；
- `present_movie` 在 `mode==2 && fmt==3 && width>=4 && height>=2`
  （限制 2048）时：
  - 分配 `out_w=width*2,out_h=height*2` 的 RGB565 缓冲；
  - 偶数行使用 `movie_hscale_row_982 + call_yuv_row(sub_56070C)`；
  - 奇数行 1..477 使用 `movie_hscale_row_avg_9de + call_yuv_row`；
  - 其余格式保持原直接行转换；
  - BGRA 转换与 `present_cpu_surface` 使用放大后的 `out_w/out_h`；
- 新增 x86 单测 `movie_scale_tests::format3_transform_lengths_and_determinism`；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试与 i686 构建通过。

预期：mode=2/format=3 的 MAD 影片按零售 `sub_555C10` 路径进行 2x 水平插值
与 2x 垂直行平均插值，输出 640x480 帧；其它格式/分辨率保持原行为。

### Batch 138 修复记录

#### Fix-121 MAD format3 2x 水平插值/垂直去隔行转换移植

见上。

## 3.40 Batch 139：YUV 行转换 inline asm 的 EFLAGS/寄存器约束修正（已审，2026-12-17）

### 3.40.1 证据

- `mad.rs::call_yuv_row` 通过 inline asm 调用游戏 `sub_56070C`（EAX=src、
  EDX=dst、EBX=count，原函数保存/恢复 ecx/esi/edi/ebp）；
- 旧 asm：
  - 使用 `options(nostack, preserves_flags)`，但 `sub_56070C` 明确会改写
    EFLAGS，`preserves_flags` 声明与事实相反；
  - 目标函数地址使用 `in(reg) f` 并 `call {f}`，同时 asm 内部
    `mov ebx, {count}`；编译器若把 `f` 分配到 ebx/esi/edi/ebp，会在调用前
    被覆盖或被游戏改写，没有约束保证；
  - 栈上 push/pop ebx/ebp/esi/edi 与 `nostack` 声明也不一致。

### 3.40.2 Fix-122

- `call_yuv_row` 改为显式寄存器约束：
  - `inout("eax") src => _`（源指针）
  - `inout("edx") dst => _`（目标指针）
  - `in("ebx") count`（行内 dword 计数）
  - `inout("ecx") f => _`，asm 直接 `call ecx`（目标函数地址）
  - asm 内 push/pop ebx/ebp/esi/edi 保持调用约定；
  - 删除 `options(nostack, preserves_flags)`，让编译器认定 EFLAGS/
    调用者保存寄存器可能被改变；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试与 i686 构建通过。

预期：调用 `sub_56070C` 时目标地址不会被寄存器分配覆盖，调用后的 EFLAGS
按任意值处理，不产生编译器错误优化；format3 影片转换的调用安全性与零售
game 调用约定一致。

### Batch 139 修复记录

#### Fix-122 YUV 行转换 inline asm 的 EFLAGS/寄存器约束修正

见上。

## 3.41 Batch 140：MAD YUV 表初始化按 retail 深度缓存判定（已审，2026-12-17）

### 3.41.1 证据

- 游戏 `sub_555C10` 开头：
  - `if (byte_5C448C != dword_9EA9A8) { sub_5559A0(byte_5C448C); dword_9EA9A8 = depth; }`；
  - byte_5C448C 只接受 0x0F/0x10；原 presenter（Fix-066 起）在 MAD hook
    中先于我方 `present_movie` 执行，正常已初始化表；
- 我方 `ensure_yuv_tables` 之前忽略 `dword_9EA9A8`，无条件再调用一次
  `sub_5559A0(depth)`，与零售“仅在深度变化时重建”不一致（并产生额外一次
  日志/初始化开销）。

### 3.41.2 Fix-123

- `mad.rs::ensure_yuv_tables` 读取 `dword_9EA9A8`（game VA 0x9EA9A8）；
  若其低值与当前 `byte_5C448C` 深度相同，输出 `mad: YUV tables ready
  depth=...` 并直接返回，不再调用 `sub_5559A0`；
- 深度不同时仍按原路径调用 `sub_5559A0` 构建所需表；不写回
  dword_9EA9A8，避免以非法深度(非15/16)污染 game 的缓存判定；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试与 i686 构建通过。

预期：游戏原 presenter 已初始化表时，我方的影片转换直接复用；深度变化或
原路径未初始化时仍补齐所需 YUV 表。

### Batch 140 修复记录

#### Fix-123 MAD YUV 表初始化按 retail 深度缓存判定

见上。

## 3.42 Batch 141：SURFACE_LOST 呈现恢复路径对齐（已审，2026-12-17）

### 3.42.1 证据

- 零售 `0x1003D590`（present）对 `vkQueuePresentKHR` 返回值分类：
  - `0` / `1000001003`（VK_SUBOPTIMAL_KHR）：继续正常路径；
  - `-1000001004`（VK_ERROR_OUT_OF_DATE_KHR）或 `-1000000000`
    （VK_ERROR_SURFACE_LOST_KHR）：走重建/恢复路径（`v24` 标记/`sub_10034DF0`）；
  - `-1000255000`（FSE lost）：尝试重新获取独占全屏；
  - `-4`（DEVICE_LOST）及其它错误：记录失败并返回；
- 我方 `renderer.rs` 之前：
  - acquire/begin_frame 对 `ERROR_SURFACE_LOST_KHR` 直接向上返回错误；
  - present/end_frame 对 `ERROR_SURFACE_LOST_KHR` 也直接返回错误；
  - 没有对应“保留 device、仅重建 surface/swapchain”的恢复路径。

### 3.42.2 Fix-124

- `nfs4-gfx/src/renderer.rs` 新增 `recover_surface()`：
  - Windows 且有有效 HWND/window_size 时调用既有
    `replace_win32_window(hwnd, w, h)` 重建 VkSurface/swapchain-dependent
    资源（保留 device/pipelines/textures）；
  - 否则退回 `recreate_swapchain()`；
- `begin_frame` acquire 匹配 `ERROR_SURFACE_LOST_KHR`：记录 warn、调用
  `recover_surface()` 并返回 `Ok(false)`（跳过本帧）；
- `end_frame` present 匹配 `ERROR_SURFACE_LOST_KHR`：记录 warn、调用
  `recover_surface()` 后继续帧计数逻辑；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 driver 构建与
  host 冒烟通过。

预期：显示模式/桌面切换导致 surface lost 时，不把错误抛给上层中断
pageflip，而是按零售相同级别重建 surface/swapchain 后继续；device lost 等
不可恢复错误仍保持原错误返回语义。

### Batch 141 修复记录

#### Fix-124 SURFACE_LOST 呈现恢复路径对齐

见上。

## 3.43 Batch 142：FSE lost 重获取路径对齐（已审，2026-12-17）

### 3.43.1 证据

- 零售 `0x1003D590` present 分支专门处理
  `vkQueuePresentKHR == -1000255000`（VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT）：
  - 当 FSE 支持/已请求且存在 device/swapchain 时，调用 FSE 扩展重新获取
    独占全屏（dword_110D7DC4 指针 = vkAcquireFullScreenExclusiveModeEXT）；
  - 更新 `byte_110CF70F`（重新获取结果）、记录
    `[WINDOW] exclusive mode lost; reacquire result=%d active=%u.`；
  - 失败/不可获取时清 `byte_11095B35` 并返回；
- 我方 Fix-124 只处理了 `ERROR_SURFACE_LOST_KHR`，`ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT`
  仍落入 `Err(e) => return Err`，与零售不同。

### 3.43.2 Fix-125

- `renderer.rs::end_frame` present 结果新增
  `Err(vk::Result::ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT)` 分支：
  - 记录 warn；
  - Windows 且 `fse_supported` 且 HWND 有效时，复用既有
    `acquire_fse_with_retry(instance, device, swapchain, hwnd)` 重新获取独占
    全屏，并把结果写回 `fse_active`；
  - 不获取/失败时保持原“继续下一帧、由后续 present 状态决定”的路径；
- 既有 `ERROR_SURFACE_LOST_KHR` 恢复与 OUT_OF_DATE 重建路径不变；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 driver 构建与 host
  冒烟通过。

预期：独占全屏被系统/焦点切换打断时，驱动按零售 0x1003D590 重新获取
FSE；若重新获取失败则不再把错误抛给游戏，保持与零售一致的继续语义。

### Batch 142 修复记录

#### Fix-125 FSE lost 重获取路径对齐

见上。

## 3.44 Batch 143：acquire WSI 重建重试语义对齐（已审，2026-12-17）

### 3.44.1 证据

- 零售 `0x10034F40`（acquire）：
  - `vkAcquireNextImageKHR` 返回 `0` 或 `1000001003`（VK_SUBOPTIMAL_KHR）
    时成功，并记录 `byte_11095B35 = (result==VK_SUBOPTIMAL_KHR)`；
  - 返回 `-1000001004`（OUT_OF_DATE_KHR）、`-1000000000`（SURFACE_LOST_KHR）
    时调用 `sub_10034DF0("acquire", surface_lost, ...)` 重建表现链并重试，
    `v9 < 2` 最多两次；
  - 返回 `1`（VK_NOT_READY）时调用 `sub_10034DF0("acquire-not-ready",...,1)`
    重建 WSI 同步并重试；
  - 返回 `-4`（DEVICE_LOST）时记录 `vkAcquireNextImageKHR` 并返回；
  - 重建后仍失败时记录 `[VULKAN] image acquire still failed after presentation
    rebuild: %d`。
- 我方之前对 OUT_OF_DATE/SURFACE_LOST 直接重建后 `return Ok(false)`（丢弃
  本帧），没有像零售那样在同一 `begin_frame` 内重试（最多2次），也没有
  NOT_READY 重建路径和 suboptimal 记录。

### 3.44.2 Fix-126

- `renderer.rs::begin_frame` acquire 改为有界重试循环：
  - 成功时记录 `acquire_suboptimal` 并 warn；
  - OUT_OF_DATE → `recreate_swapchain()` 后重试；
  - SURFACE_LOST → `recover_surface()` 后重试；
  - NOT_READY → warn 后 `recreate_swapchain()` 重建 WSI 同步并重试；
  - 重建超过 2 次 → error 日志并返回 `Ok(false)`（跳过本帧）；
  - DEVICE_LOST 及其他错误 → 保持返回错误；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 driver 构建与 host
  冒烟通过。

预期：窗口尺寸/表面状态瞬时变化时，acquire 会在同一帧内重建并重试，
不丢弃本帧；与零售 retry<=2、NOT_READY 重建及 suboptimal 语义一致。

### Batch 143 修复记录

#### Fix-126 acquire WSI 重建重试语义对齐

见上。

## 3.45 Batch 144：acquire suboptimal 触发的呈现链重建对齐（已审，2026-12-17）

### 3.45.1 证据

- 零售 `0x10034F40` acquire 成功返回 `VK_SUBOPTIMAL_KHR` 时置
  `byte_11095B35=1`；
- `0x1003D590` present 返回 `0`（成功）时：
  - 若 `byte_11095B35 != 0`，调用 `sub_10034DF0("suboptimal-acquire",0,...)`；
  - `sub_10034DF0` 会 await idle、销毁并重建 swapchain（`a2=0` 不重建
    surface），随后清空 `byte_11095B35`；
- 我方 Fix-126 只记录 `acquire suboptimal` warn，没有在 present 成功后重建
  呈现链；长期处于 suboptimal 状态时可能继续使用次优 swapchain 配置。

### 3.45.2 Fix-127

- `renderer.rs`：
  - `Renderer` 新增 `acquire_suboptimal: bool`（构造函数初始 false）；
  - `begin_frame` acquire 的 suboptimal 标志写入该字段；
  - `end_frame` 记录 `presentation_rebuilt`；present 为 `Ok(false)` 且
    `acquire_suboptimal` 为真时（未在 present 分支重建情况下）调用
    `recreate_swapchain()` 并记录日志；
  - 帧结束时清 `acquire_suboptimal=false`；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 driver 构建与 host
  冒烟通过。

预期：acquire 报告 suboptimal 时，本帧呈现完成后重建 swapchain，与零售
`byte_11095B35` 触发的 `sub_10034DF0("suboptimal-acquire")` 语义一致。

### Batch 144 修复记录

#### Fix-127 acquire suboptimal 触发的呈现链重建对齐

见上。

## 3.46 Batch 145：DEVICE_LOST 渲染挂起状态对齐（已审，2026-12-17）

### 3.46.1 证据

- 零售 `0x10028410`（Device lost during ...）：
  - 仅在 `byte_11095A9E==0` 时记录一次
    `[VULKAN] Device lost during %s; rendering is suspended.`；
  - 设置 `byte_11095A9E=1`（渲染挂起），清空
    `byte_11095A9C/byte_11095ABD/byte_11095B35/dword_11095A98/dword_11096780`；
  - 后续 acquire/present/rebuild 等路径在 `byte_11095A9E!=0` 时提前返回；
- 我方 `renderer.rs` 没有 device-lost 挂起状态：
  - fence wait / acquire / present 的 `ERROR_DEVICE_LOST` 要么直接抛错，
    要么每次调用继续提交并重复报错。

### 3.46.2 Fix-128

- `Renderer` 新增 `device_lost: bool`（构造时 false）；
- 新增 `mark_device_lost(op)`：首次记录与零售一致的
  `[VULKAN] Device lost during {op}; rendering is suspended.` error 并置挂起；
- `begin_frame`：
  - 若已 device_lost，直接返回 `Ok(false)`，不再等待/提交；
  - fence wait 的 `ERROR_DEVICE_LOST` → mark + 返回 `Ok(false)`；
  - acquire 的 `ERROR_DEVICE_LOST` → mark + 返回 `Ok(false)`（代替向上抛错）；
- `end_frame` present 的 `ERROR_DEVICE_LOST` → mark + 返回 `Ok(())`；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 driver 构建与 host
  冒烟通过。

预期：设备丢失后渲染器进入与零售相同的 suspended 状态，避免重复错误日志与
无效提交；其他错误与恢复路径不受影响。

### Batch 145 修复记录

#### Fix-128 DEVICE_LOST 渲染挂起状态对齐

见上。

## 3.47 Batch 146：nfs4-gfx 日志桥接驱动日志（已审，2026-12-17）

### 3.47.1 证据

- 零售 Vulkan 关键错误/生命周期日志通过 `sub_10022400`/`sub_10022360`
  写入 `thrash_vulkan.log`（如 `0x10028410` 的
  `[VULKAN] Device lost during %s; rendering is suspended.`、
  `0x1003D590` 的 `[VULKAN] vkQueuePresentKHR failed`、presentation rebuild
  日志等）；
- 我方 `nfs4-gfx` 使用 `log::warn/error/info` facade，但驱动进程没有安装
  任何 `log::Log`，这些记录全部被静默丢弃；Fix-124/125/128 新增的
  surface-lost/FSE-lost/device-lost 日志也无法写入驱动日志文件。

### 3.47.2 Fix-129

- `lib.rs`：
  - 将原 `log_line` 拆为 `log_line()` + `log_emit(msg, error)`，保持现有
    过滤/2MiB cap/重复合并逻辑不变；
  - 新增 `DriverGfxLogger`（实现 `log::Log`）：
    - Error → `log_emit(msg, true)`（始终按 `[ERROR]` 写出，绕过 INFO
      marker 过滤/容量限制，与零售错误日志一致）；
    - Info/Warn → `log_line(msg)`（按零售 marker allowlist 过滤）；
  - `install_gfx_logger()` 使用 `OnceLock` 安装 logger 并设 max level Info；
  - 在 `about()` 与 `init()` 入口调用，保证 renderer 创建前后 gfx 日志均
    进入零售兼容日志文件；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 driver 构建与 host
  冒烟通过。

预期：nfs4-gfx 的 Vulkan 错误（device lost、surface lost、swapchain 重建
失败等）会按零售日志格式写入驱动日志文件；普通 info/warn 仍按零售 marker
规则过滤，不引入额外日志量。

### Batch 146 修复记录

#### Fix-129 nfs4-gfx 日志桥接驱动日志

见上。

## 3.48 Batch 147：YUV 表初始化写回深度缓存与 format3 宽度校验（已审，2026-12-17）

### 3.48.1 证据

- 游戏 `sub_555C10` 在调用 `sub_5559A0(depth)` 后立即
  `dword_9EA9A8 = depth`（仅 depth 通过 15/16 检查时）；
- Fix-123 我方 `ensure_yuv_tables` 在 depth 不同时调用 `sub_5559A0`，但未把
  合法深度写回 `dword_9EA9A8`；若游戏原 presenter 因时序未写回，下一帧会
  重复重建表，且游戏缓存状态与真实表不匹配；
- format3 源行按 `width/2` dword 处理，要求源宽为偶数；零售调用路径的
  宽度来自显示模式通常为偶数，但条件应显式约束，避免奇数宽时截断。

### 3.48.2 Fix-130

- `mad.rs::ensure_yuv_tables`：调用 `sub_5559A0` 且 `depth` 为 15/16 时，
  写回 game `dword_9EA9A8 = depth`（与零售 sub_555C10 一致）；非法深度仍
  不写回，避免污染缓存判定；
- `present_movie` format3 条件增加 `width % 2 == 0`；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 driver 构建与 host
  冒烟通过。

预期：合法深度初始化后游戏缓存立即记录当前表深度，后续调用能按零售规则
复用；format3 仅在偶数源宽下走 2x 插值路径。

### Batch 147 修复记录

#### Fix-130 YUV 表初始化写回深度缓存与 format3 宽度校验

见上。

## 3.49 Batch 148：unlockwindow 全路径无副作用对齐（已审，2026-12-17）

### 3.49.1 证据

- 零售 `_THRASH_unlockwindow@4`（0x10020290）与 `selectdisplay@4` 同址，
  仅返回 1，不提交帧、不触碰 swapchain；
- 我方 Fix-058 只移除了 **GPU active** 时的额外 `present_current()`；
  当 Vulkan renderer 未激活（CPU fallback）时，若 shadow 非零仍会调用
  `present_current()`，与零售 always no-op 不一致，也会在 CPU fallback
  下与 pageflip 的正常呈现重复。

### 3.49.2 Fix-131

- `lib.rs::unlockwindow` 删除 CPU fallback 的 `present_current()` 分支，
  统一为记录日志并返回 1；
- 呈现继续由 `THRASH_pageflip`（GPU 或 CPU fallback）负责；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 driver 构建与 host
  冒烟通过。

预期：unlockwindow 在 GPU/CPU 两条路径均完全无呈现副作用，与零售
0x10020290 一致；CPU fallback 的可见帧只由 pageflip 提交。

### Batch 148 修复记录

#### Fix-131 unlockwindow 全路径无副作用对齐

见上。

## 3.50 Batch 149：lockwindow 描述符 stride/format 随当前视频深度更新（已审，2026-12-17）

### 3.50.1 证据

- 零售 `0x10020D20` 在 mode 设置末尾更新锁窗口描述符：
  - `off_1008F0F0 = &unk_10095A50`；
  - `dword_1008F0F4 = width * (bits >> 3)`（32bpp=width*4，
    16bpp=width*2，8bpp=width*1）；
  - `dword_1008F0F8 = bits==32 ? 6 : ((bits!=15)+3)`
    （32→6、15→3、其它→4）；
  - width/height 来自当前逻辑模式；
- 我方 `State::make_lock` 之前恒 `stride=width*4`、`format=state.format`，
  当游戏切到 16bpp/其它深度时，描述符 stride/format 与零售不一致，可能使
  游戏按错误行距/格式解释锁定的 CPU surface。

### 3.50.2 Fix-132

- `lib.rs::State::make_lock`：
  - `stride = width * (bits >> 3)`（bits<8 时回退 width*4）；
  - `format = bits==32 ? 6 : (bits==15 ? 3 : 4)`；
  - 描述符指针仍复用同一 Box/同一 shadow 数据地址（稳定）；
  - 内部 CPU fallback shadow 仍保持 BGRA8；描述符字段改为与零售一致的当前
    逻辑模式深度表示；
- host 冒烟 mode1(640x480@32) 仍输出 `stride=2560 format=6`；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试与 i686 构建通过。

预期：setvideomode 后 THRASH_lockwindow 返回的 stride/format 与零售
0x10020D20 的当前模式描述符一致；Data 指针稳定；32bpp 下行为不变。

### Batch 149 修复记录

#### Fix-132 lockwindow 描述符 stride/format 随当前视频深度更新

见上。

## 3.51 Batch 150：host 冒烟补 16bpp lockwindow 描述符断言（已审，2026-12-17）

### 3.51.1 证据

- Fix-132 按零售 `0x10020D20` 计算 lockwindow 描述符：
  `stride=width*(bits>>3)`、`format=32?6:(15?3:4)`；
- 原 host 冒烟只检查 mode1（640x480x32）的 descriptor/lockwindow 输出，
  未覆盖 16bpp 模式，无法自动验证 depth 切换时描述符字段更新。

### 3.51.2 Fix-133

- `crates/nfs4-thrash-host/src/main.rs` 在 mode1 lockwindow 检查后：
  - `setvideomode(21,0,1)`（mode21=640x480x16）；
  - 断言 lockwindow 描述符 `(width,height)==(640,480)`、
    `stride==1280`、`format==4`；
  - 再 `setvideomode(1,0,1)` 恢复默认输出模式；
- 64-bit 与 32-bit host 冒烟均通过；既有 driver lib 9/x86 lib 13/gfx lib 10
  测试与 i686 构建通过。

预期：自动化冒烟同时覆盖 32bpp 与 16bpp 的 lockwindow 描述符，防止后续
回归把 stride/format 固定回 width*4。

### Batch 150 修复记录

#### Fix-133 host 冒烟补 16bpp lockwindow 描述符断言

见上。

## 3.52 Batch 151：MAD a6=1/2 影片行缩放路径补齐（已审，2026-12-17）

### 3.52.1 证据

- 游戏 `sub_555C10` 在 `a6`（movie format，来自 `dword_8C1980`）非 0 时
  `v8=2`（2x 输出）：
  - `a6==3`：偶数行 `sub_560982 + sub_56070C`，奇数行
    `sub_5609DE + sub_56070C`（Fix-121 已实现）；
  - `a6==1/2`：偶数行调用 `sub_5607DF`（EAX=源行、EDX=目标行、
    EBX=width/2；每次输出 2 dword=4 个 16bpp 像素，共 640 像素行）；
    `a6==2` 时奇数行 1..2*height-3 调用 `sub_5608A6`
    （EAX=rowA、EDX=rowB、ECX=width/2、EBX=目标行；输出 2 dword/迭代）；
    `a6==1` 奇数行不写（保持持久 surface 原值）；
  - `a6==0` 时 `sub_56070C` 1x 行转换（我方既有 fallback）；
- 我方此前 fmt1/2 错误使用 `sub_56070C` 1x 路径按 width*height 处理，
  输出尺寸和像素格式均与零售不同。

### 3.52.2 Fix-134

- `mad.rs`：
  - 新增常量 `GAME_YUV_ROW_SCALE1=0x5607DF`、
    `GAME_YUV_ROW_SCALE2_AVG=0x5608A6`；
  - `call_yuv_row` 抽出 `call_yuv_fn(va, src, dst, count)`（EAX/EDX/EBX，
    ECX=目标函数地址）；
  - 新增 `call_yuv_pair_avg(va, a, b, dst, count)`（EAX=rowA、EDX=rowB、
    ECX=count、EBX=dst、EDI=目标函数地址），push/pop ebx/ebp/esi/edi；
  - `present_movie` 增加 `format12` 分支（mode==2 && fmt==1/2 偶数宽，
    out_w=width*2,out_h=height*2）：
    - 偶数行调用 `call_yuv_fn(0x5607DF, src_row, dst_even, width/2)`；
    - fmt==2 奇数行 1..477 调用
      `call_yuv_pair_avg(0x5608A6, src_row, src_row+1, dst_odd, width/2)`；
    - fmt==1 奇数行保留持久缓冲原值；
- 输出 BGRA 转换与 present_cpu_surface 使用 2x 尺寸；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：mode=2 的 format1/2 MAD 影片按零售 `sub_555C10` 路径调用
`sub_5607DF`/`sub_5608A6` 做 2x 行缩放/行平均，输出 640x480 16bpp 帧；
format0 与 format3 路径保持不变。

### Batch 151 修复记录

#### Fix-134 MAD a6=1/2 影片行缩放路径补齐

见上。

## 3.53 Batch 152：兼容 stub 日志调用对齐（已审，2026-12-17）

### 3.53.1 证据

- 零售兼容导出：
  - `_THRASH_createwindow@16`（0x1001E590）：若 `dword_11095A50>=1`，
    调用 `sub_100222F0("Called createwindow")`，返回 1；
  - `_THRASH_destroywindow@4`（0x1001E5B0）：调用
    `sub_100222F0("Called destroywindow")`，返回 1；
  - `_THRASH_getwindowtexture@4`（0x1001EE30）：调用
    `sub_100222F0("Called getwindowtexture")`，返回 1；
  - `_THRASH_idle@0`（0x1001EE50）：仅返回 1，无日志；
- 我方这三个兼容导出仅返回 1，没有调用日志；`idle` 已与零售一致。

### 3.53.2 Fix-135

- `lib.rs`：
  - `createwindow` 增加 `log_line("Called createwindow")`；
  - `destroywindow` 增加 `log_line("Called destroywindow")`；
  - `getwindowtexture` 增加 `log_line("Called getwindowtexture")`；
  - 返回值仍为 1；`idle` 保持无日志；
- 这些消息不属于零售 INFO marker allowlist，默认 LogLevel1 仍按现有
  `log_line` 过滤规则处理（与 sub_100222F0 的 marker 过滤一致），仅在开发
  覆盖日志中可见；
- 现有 driver lib 9/x86 lib 13/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：兼容 stub 的调用日志行为与零售导出包装一致，返回值与副作用不变。

### Batch 152 修复记录

#### Fix-135 兼容 stub 日志调用对齐

见上。

## 3.54 Batch 153：format3 插值逐字节 MSB 清零性质测试（已审，2026-12-17）

### 3.54.1 证据

- 游戏 `sub_560982`/`sub_5609DE` 的 7-bit 掩码公式只保留每个字节的低 7 位；
- 我方 `movie_hscale_row_982`/`movie_hscale_row_avg_9de` 已按该公式实现；
  原测试仅验证长度/确定性，未验证所有输出字节的 bit7 均清零这一关键不变量。

### 3.54.2 Fix-136

- `mad.rs` 新增 x86 单测
  `movie_scale_tests::format3_interpolation_clears_each_byte_msb`：
  - 构造覆盖多字节模式的源行；
  - 断言 982 与 9de 输出每个 dword 都满足
    `(v & 0x8080_8080) == 0`；
- 现有 driver lib 9/x86 lib 14/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：后续修改 format3 插值公式时，若破坏 7-bit carry-free 掩码语义会被
单测立即捕获。

### Batch 153 修复记录

#### Fix-136 format3 插值逐字节 MSB 清零性质测试

见上。

## 3.55 Batch 154：setstate 状态 4/7 的 load-slide 判定改用调用栈扫描（已审，2026-12-17）

### 3.55.1 证据

- 零售 `_THRASH_setstate@8`（0x10020490）开头：
  - 当 `(a1==4 || a1==7) && dword_110B3894!=0 && sub_1001E0A0()==0`
    时清除 `dword_110B3894`（我方 PENDING_MODE）；
  - `sub_1001E0A0` → `sub_1001DFF0(&retaddr)` 与 Fix-117/118 相同，
    扫描调用栈 `0..=0x30` dword 中 load-slide 返回地址范围；
- 我方 `gpu::maybe_clear_pending_mode_on_state` 之前仅用
  `!LOAD_PHASE` 启发式判定，可能在 load-slide 结束但启发式仍为 true 时
  错误保留 PENDING_MODE，或在启发式为 false 但调用栈仍来自 load-slide
  时提前清除，影响 mode1 pacer 的 pending 判定。

### 3.55.2 Fix-137

- `gpu.rs`：
  - 抽出 `load_slide_stack(stack)` 实现 `sub_1001DFF0` 的 0..=0x30 dword
    范围扫描；
  - `sync0_pending_mode` 复用该 helper（行为不变）；
  - `maybe_clear_pending_mode_on_state(key, caller: Option<(usize,usize)>)`
    有栈快照时按 `load_slide_stack` 决定是否清除；无栈快照（host）保留
    `LOAD_PHASE` fallback；
- `lib.rs`：
  - setstate 主体抽为 `setstate_impl(key,value,caller)`，`setstate` 保留
    给 host/64-bit；
  - x86 `_THRASH_setstate@8` 改为 naked 导出，按 stdcall 参数布局捕获
    retaddr/esp 并调用 `setstate_with_caller(key,value,caller,stack)`，
    `add esp,16; ret 8` 保持栈平衡；
- host 冒烟中的 `setstate(4,1)/getstate(4)==1` 等断言通过，验证参数传递与
  栈平衡；
- 现有 driver lib 9/x86 lib 14/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：setstate(4/7) 仅在调用栈确实不是 load-slide 时清除 PENDING_MODE，
与零售 `sub_1001E0A0()==0` 的门控及 32-bit 参数传递一致。

### Batch 154 修复记录

#### Fix-137 setstate 状态 4/7 的 load-slide 判定改用调用栈扫描

见上。

## 3.56 Batch 155：restore 对进行中帧的完成/丢弃语义对齐（已审，2026-12-17）

### 3.56.1 证据

- 零售 `0x100370C0`（restore/setvideomode 前 abort helper）：
  - 若 `byte_11095A9C!=0 && byte_11095ABD!=0`（已开始帧且已 acquire image）：
    调用 `sub_1003D590()` 完成/呈现进行中的帧，然后根据 `ABD`/acquire 状态
    处理 abandoned-acquire；
  - 否则（未开始或未 acquire）：
    - 若 `byte_11095ABD!=0`：`sub_10034DF0("orphaned-acquire",0,..,1)`；
    - 否则若 device/cmd 存在：`vkResetCommandBuffer` 丢弃命令缓冲；
  - 我方 `restore_reset` 之前只 `device_wait_idle` + 清 pace_base；若
    `Gpu.frame_active` 为真（render pass 已记录但未 end_frame），会直接丢弃
    该帧且保持 frame_active 状态，与零售“完成已开始帧”语义不同。

### 3.56.2 Fix-138

- `gpu.rs::restore_reset`：
  - 若 `gpu.frame_active` 为真，先记录
    `[VULKAN] Completing in-progress frame for safe transition.` 并调用
    `gpu.present()` 完成/呈现当前帧（end_frame + acquire/present 路径）；
  - 然后调用 renderer 的 `restore_reset()`（device_wait_idle + 清 pace_base）；
  - `frame_active` 为假时保持只 wait idle/reset pace（对应零售 orphaned/discard
    分支的等价安全结果）；
- 现有 driver lib 9/x86 lib 14/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：THRASH_restore 在帧进行中被调用时先完成并呈现该帧再重置 pacing，
不再静默丢弃已记录的渲染命令；帧未开始时行为不变。

### Batch 155 修复记录

#### Fix-138 restore 对进行中帧的完成/丢弃语义对齐

见上。

## 3.57 Batch 156：load-slide 栈范围扫描单测（已审，2026-12-17）

### 3.57.1 证据

- Fix-117/118/137 已将 `sub_1001DFF0` 的栈扫描范围实现为
  `0..=0x30` dword 中 `0x4E79B0..=0x4E7AC7` 或
  `v-0x4F73B0 <= 0x369`；
- 此前没有单独单测覆盖边界值/空栈/null 指针行为，回归风险存在。

### 3.57.2 Fix-139

- `gpu.rs` 新增 `load_slide_tests::substack_scan_matches_retail_ranges`：
  - 断言 null 指针与全零栈返回 false；
  - 断言 `0x4E7A53`（直接 load-slide 返回地址）命中；
  - 断言 `0x4F73B0+0x369`（第二范围上界）命中；
  - 断言 `0x4E79AF`（下界前一值）不命中；
  - 断言索引 `0x30`（扫描末位）的 `0x4E79B0` 命中；
- 现有 driver lib 10/x86 lib 15/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：load-slide 栈扫描的边界与范围语义有自动化验证；sync(0)、
clearwindow、setstate(4/7) 的 pending-mode 判定依赖的 helper 不再回归。

### Batch 156 修复记录

#### Fix-139 load-slide 栈范围扫描单测

见上。

## 3.58 Batch 157：clearwindow load-slide 判定抽函数与边界单测（已审，2026-12-17）

### 3.58.1 证据

- Fix-118 在 `clearwindow_impl` 内联实现了三项 load-slide 检测：
  - 直接返回地址 `0x4E7A53/6F/8B`；
  - `0x46CE59` 经由 `stack[1..=0x28]` 查 `0x4E7A4D/69/85`；
  - `stack[0..=0x30]` 查 `0x4E79B0..=0x4E7AC7` 或
    `v-0x4F73B0 <= 0x369`；
- 原实现用 `*const usize` 读取 32-bit 栈字，在 64-bit host 测试中会按
  8 字节读取并可能未对齐（`addr%8!=0`），虽然 x86 游戏不受影响，但 host
  路径存在 UB；且该判定没有独立单测。

### 3.58.2 Fix-140

- `lib.rs`：
  - 抽出纯函数 `clearwindow_load_slide(caller: Option<(usize,usize)>)`
    供 `clearwindow_impl` 使用；
  - 栈字读取改为 `*const u32 as usize`，与零售 32-bit 栈字语义一致并消除
    64-bit host 未对齐 8 字节读取；
  - 新增 `clearwindow_tests::load_slide_detection_matches_sub_1001e230`：
    验证直接地址、旧地址拒绝、`0x46CE59` helper（命中/未命中）、
    `0x30` 末位扫描与两段范围上下界；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：load-slide 检测可独立回归测试；64-bit host 不再出现未对齐读取 UB，
32-bit 驱动判定语义保持不变。

### Batch 157 修复记录

#### Fix-140 clearwindow load-slide 判定抽函数与边界单测

见上。

## 3.59 Batch 158：场景恢复后的 camera FOV/race 状态清理 hook 补齐（已审，2026-12-17）

### 3.59.1 证据

- 零售 0x1001B4A0 在 pre-context hook 成功安装后调用
  `sub_1001AB00(0x5111A9, template)` 与
  `sub_1001AB00(0x5111CF, template)`：
  - 两处原 CALL 分别指向 `0x510E30`、`0x510E56`；
  - 替换目标为 `sub_10019EC0`；
- `sub_10019EC0`：
  - 调用原场景恢复函数并保留返回值/EFLAGS；
  - 调用 `sub_10014770`（清理相机/场景 pose 历史，我方 pose 层未安装时无状态）、
    `sub_10006B80`（清 `byte_110984B6` 与 FOV override 状态）、
    `sub_10019E40`（Widescreen==0 时调用 `sub_1002A930` 重置 race viewport）；
- 我方之前只安装了 pre-context 观察 hook，没有安装这两个场景恢复 hook，
  导致 `CAMERA_FOV_RACE`（对应 byte_110984B6）在场景恢复后未清零。

### 3.59.2 Fix-141

- `precontext.rs`：
  - 新增 `SCENE_RESTORE_SITES`（0x5111A9→0x510E30、0x5111CF→0x510E56，
    含期望 5 字节）与 `install_scene_restore_hooks(base)`；
  - 每个 site 校验原 CALL 字节后分配 trampoline：
    `call original; pushfd; pushad; call scene_restore_after;
     popad; popfd; ret`，保留原函数返回值/EFLAGS；
  - 仅在 pre-context hook 安装成功后调用（与零售 0x1001B4A0 的嵌套条件一致）；
- `gpu.rs` 新增 `scene_restore_after()`：
  - 清零 `CAMERA_FOV_RACE`（0x10006B80 的 byte_110984B6）；
  - Widescreen 关闭时调用 `hud::reflow(false, ...)` 对应 0x10019E40 的
    `sub_1002A930` 视口/HUD 复位路径；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：游戏场景恢复时清除 camera FOV race 门控并复位非宽屏 HUD/race 状态，
与零售 0x10019EC0 wrapper 的默认路径一致；pose 历史清理因我方未安装
pose 采样层而无需额外状态。

### Batch 158 修复记录

#### Fix-141 场景恢复后的 camera FOV/race 状态清理 hook 补齐

见上。

## 3.60 Batch 159：camera projection normalize 门控修正（已审，2026-12-17）

### 3.60.1 证据

- 零售 camera projection wrapper `0x10019DA0` 原函数返回后依次调用：
  - `0x10006F40(a1)`：投影 H 归一化（H 幅值取 |V|，保留 H 符号）；
  - `0x100070A0(...)`：trace；
  - `0x100074A0()`：恢复 lens；
  - `0x100068D0()`：FOV 后处理/日志/计数器；
- `0x10006F40` 的条件是 `a1 != 0 && sub_10004420()`，**不依赖
  byte_110984B6**；只有 `0x100068D0`（以及 0x10006C30/0x10006CD0 的
  日志/缓存标志）才以 `byte_110984B6 && sub_10004420()` 门控；
- 我方 Fix-116 错把 `0x10006F40` 的 H 归一化一并放进
  `camera_fov_race() && race_mouse_mapping()` 分支，导致 pre-context 尚未
  观察或场景恢复清 `byte_110984B6`（Fix-141）后，即使 race_mouse_mapping
  成立也不执行归一化。

### 3.60.2 Fix-142

- `camera.rs::camera_post`：
  - 将 `0x10006F40` 投影 H 归一化改为仅检查 `race_mouse_mapping()`
    （对应 sub_10004420），不再依赖 `camera_fov_race()`；
  - 保留 0x100068D0 的独立门控语义说明（当前默认 >4:3 路径计算 clamp=1.0，
    无可观察 FOV 全局改写；仅日志/计数器差异）；
- `camera_fov_race`/pre-context observe 状态保留，供 0x100068D0 语义使用；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：race 宽屏下 `0x10006F40` 的投影 H 归一化按零售仅受 sub_10004420
门控，场景恢复清除 byte_110984B6 后仍正确执行；`0x100068D0` 的日志/计数
门控不受影响。

### Batch 159 修复记录

#### Fix-142 camera projection normalize 门控修正

见上。

## 3.61 Batch 160：camera lens 阈值与窗口尺寸 fallback 精确对齐（已审，2026-12-17）

### 3.61.1 证据

- 零售 `0x10007260`（lens pre-scale）：
  - 逻辑尺寸 `dword_1008BB3C/38` 任一为 0 时，用 `GetClientRect(hwnd)`
    的 client 宽高计算 scale；
  - lens 接受范围 `v8 > 0.000099999997 && v8 <= 100000.0`；
- 零售 `0x10006F40`（projection H normalize）：
  - 检查 `lens.abs() >= 0.000099999997` 且投影
    `|H| > 0.000099999997`、`|V| > 0.000099999997`，上限 100000.0；
- 我方：
  - `camera_pre` 仅使用 `mode_size()`，w/h 为 0 时直接 scale=1.0，
    未做 GetClientRect fallback；
  - `camera_pre` 使用 `lens > 0.0001`（阈值略大于零售）；
  - `camera_post` 的 H/V 下限使用 `> 0.0001`（同样略大于零售）。

### 3.61.2 Fix-143

- `camera.rs`：
  - `camera_pre` 在 `mode_size()` 任一为 0 时调用
    `win32::client_size()` 取得 client 宽高再计算 scale（对应 GetClientRect）；
  - lens 下限改为 `>= 0.000099999997`、上限 `<= 100000.0`；
  - `camera_post` H/V 下限改为 `> 0.000099999997`、上限 `<=100000.0`；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：lens 缩放与 H/V 归一化的边界条件与零售浮点阈值一致；逻辑尺寸尚未
设置时也能按游戏窗口 client 尺寸计算 lens scale。

### Batch 160 修复记录

#### Fix-143 camera lens 阈值与窗口尺寸 fallback 精确对齐

见上。

## 3.62 Batch 161：camera post 的 lens 恢复不再受 arg==0 影响（已审，2026-12-17）

### 3.62.1 证据

- 零售 `0x10019DA0` post 序列中：
  - `0x10006F40(a1)` 自身在 a1==0 时直接返回；
  - `0x100070A0` trace 同样检查 a1；
  - `0x100074A0()`（恢复 camera_pre 暂存的 lens）**不接收 a1 参数、始终执行**；
  - `0x100068D0()` 也不依赖 a1；
- 我方 `camera_post` 之前在入口 `if !game_loaded() || arg == 0 { return; }`，
  当 arg==0 时提前返回，跳过 `0x100074A0` 的 lens 恢复，可能把 pre 阶段缩放
  过的 lens 永久留在游戏对象上。

### 3.62.2 Fix-144

- `camera.rs::camera_post`：
  - 入口只检查 `game_loaded()`；
  - `0x10006F40` H 归一化的条件改为 `arg != 0 && race_mouse_mapping()`；
  - `0x100074A0` lens 恢复保持在函数末尾且不受 arg 影响；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：无论 post hook 的 arg 是否为 0，只要 pre 阶段保存过 lens，post 都会
恢复原 lens；H 归一化仍只在 arg 非 0 且 race 映射成立时执行。

### Batch 161 修复记录

#### Fix-144 camera post 的 lens 恢复不再受 arg==0 影响

见上。

## 3.63 Batch 162：场景恢复 wrapper 中 sub_10019E40 的 no-op 语义修正（已审，2026-12-17）

### 3.63.1 证据

- 零售 `0x10019EC0` 场景恢复 wrapper 调用的 `sub_10019E40()`：
  - `if (byte_11098331 == 0) return sub_1002A930(); return result;`
    （byte_11098331 == Widescreen）；
  - 当 Widescreen==0 时 `sub_1002A930` 首条条件为
    `byte_11095B26 !=0 || byte_11095ACF !=0`；
    - `byte_11095B26`（RaceWidescreen）需要 byte_11098281（Widescreen）非 0；
    - `byte_11095ACF` = `sub_10004420()`，同样要求 `byte_11098331`
      （Widescreen）非 0；
  - 因此 Widescreen==0 时 `sub_1002A930` 实际直接返回；Widescreen!=0 时
    `0x10019E40` 也直接返回。`0x10019E40` 在场景恢复 wrapper 中为 no-op；
- Fix-141 的 `scene_restore_after` 额外调用了 `hud::reflow(false, ...)`，
  在 Widescreen==0 场景恢复时做了零售没有的 HUD 常量复位（虽最终会被
  pageflip 再次 reflow，但时机/日志不同）。

### 3.63.2 Fix-145

- `gpu.rs::scene_restore_after` 删除 `hud::reflow(false,...)` 调用；
  仅保留 `CAMERA_FOV_RACE = false`（对应 0x10006B80 的 byte_110984B6 清除）；
  注释说明 0x10006B80 的 FOV override 恢复状态在当前 driver 中恒为未修改，
  0x10019E40 的 sub_1002A930 在两种 Widescreen 取值下均为 no-op；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：场景恢复时只清除 camera FOV race 门控；不再提前/额外执行 HUD reflow，
与零售 0x10019EC0/0x10019E40 组合的实际行为一致。

### Batch 162 修复记录

#### Fix-145 场景恢复 wrapper 中 sub_10019E40 的 no-op 语义修正

见上。

## 3.64 Batch 163：MAD stream guard 补丁操作码改为零售 E9（已审，2026-12-17）

### 3.64.1 证据

- 零售 `0x1001EF50`（Misc/MovieFixes 非 0）安装三个 STREAM guard：
  - `sub_10001220("guard MAD stream EOF transition", 0x52E127, ...,
    v16, 5)`；
  - 其中 `v16[0] = -23 (0xE9)`、`v11[0] = -23 (0xE9)`；
  - 即游戏原 `cmp/jne` 等 5 字节被替换为 **E9 jmp rel32** 到
    `sub_1001FD60/1001FDF0/1001FF10`；
  - guard 内部通过 `jmp ds:dword_...` 跳到游戏 continuation
    （如 0x52E12F/0x52E138/0x52E1F0/0x52E14F/0x52E27C/0x52E268），
    没有 CALL 压入返回地址的约定；
- 我方 `apply_movie_stream_guards` 之前写 `bytes[0]=0xE8`（CALL），会在
  每个被拦节点额外压入返回地址；虽然多数 continuation 通过 `mov esp,ebp`
  收尾可意外丢弃该槽位，但与原指令栈模型不一致，且某些 continuation 若
  在收尾前读取栈或 `ret` 会偏离零售。

### 3.64.2 Fix-146

- patches.rs（二进制安全替换）将 `apply_movie_stream_guards` 写入的
  5 字节补丁首字节改为 `0xE9`（jmp rel32），与零售 0x1001EF50 的
  `v11[0]=-23/v16[0]=-23` 一致；目标地址相对偏移计算不变；
- guard 的 Rust helper/global_asm 无需返回地址，调用结束后 `jmp edx`
  到 continuation；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：MovieFixes 开启时三个 STREAM guard 以 jmp 方式接管原指令，不改变
游戏函数栈布局，continuation 的 EAX/EDX/EBP 语义与零售一致。

### Batch 163 修复记录

#### Fix-146 MAD stream guard 补丁操作码改为零售 E9

见上。

## 3.65 Batch 164：Perspective unlock / auxiliary car LOD 补丁操作码改 E9（已审，2026-12-17）

### 3.65.1 证据

- 零售 `0x1001B3C0` 对 0x4962E1 安装
  `sub_10018180`（Perspective/Lens Flare unlock）：
  - `v1=-23 (0xE9)`，`v2=rel32`，`v3=-112 (0x90 NOP)`；
  - `sub_10018180` 末尾 `cmp [0x8287D4],0; jmp ds:dword_10078E78`
    （0x4962EC），显然为 jmp 进入、无 CALL 返回地址；
- 零售 `0x1001B4A0` 对 0x50D158 安装 aux car detail hook（`sub_1001B150`）：
  - `v86[0]=-23 (0xE9)`，`v87=-28528` 即低16位 0x9090；
  - `sub_1001B150` 末尾 `jmp ds:50CE24h[eax*4]`，同样为 jmp 形式，
    不消耗返回地址；
- 我方两处补丁之前都写 `bytes[0]=0xE8`（CALL），会在游戏原指令位置额外
  压入返回地址；虽然多数后续函数通过 epilogue 清栈，但与零售 jmp 约定
  不一致。

### 3.65.2 Fix-147

- patches.rs（二进制安全替换）：
  - `apply_perspective_unlock` 的 6 字节补丁首字节由 0xE8 改为 0xE9
    （仍保留第 6 字节 0x90，rel32 目标为 `thrash_perspective_unlock_hook`）；
  - `apply_lod_fixes` 的 auxiliary car detail 7 字节补丁首字节由 0xE8 改为
    0xE9（保留 NOP NOP，目标为 `thrash_lod_aux_hook`）；
  - 两处 hook 本身沿用末尾 `push continuation; ret`/`jmp table` 的跳转实现，
    E9 进入时栈上与零售一致；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：Perspective unlock 与 aux car LOD 补丁以 jmp 方式接管原指令，不改变
游戏函数栈布局；其余 E8 call-site hook（LOD 主 hook、camera、fov、hud、
precontext 等）保持 CALL 语义不变。

### Batch 164 修复记录

#### Fix-147 Perspective unlock / auxiliary car LOD 补丁操作码改 E9

见上。

## 3.66 Batch 165：smooth clock hook 返回值/全局写入与 EFLAGS/寄存器契约修正（已审，2026-12-17）

### 3.66.1 证据

- 零售 `0x1001A740`（hook 0x51C7F4 原 `mov eax, ds:853B30`）：
  ```
  pushf
  pusha
  call sub_1001A6E0
  popa
  popf
  mov eax, dword_11097274
  mov ds:853B30, eax
  mov eax, dword_110990E0
  jmp ds:dword_10078E6C
  ```
  - `sub_1001A150` 入口先 `v3=*(0x853B30)` 并
    `_InterlockedExchange(&dword_110990E0, *(0x853B30))`，保存**原生 tick**；
  - 预测/门控结果存入 `dword_11097274`，wrapper 将其写回 **853B30**；
  - wrapper 最后将 `dword_110990E0`（原生 tick）写入 EAX 后跳回 0x51C7F9；
  - 0x51C7F9..0x51C7FF 随后执行 `mov esi, [853B68]` 与
    `mov [853B48], eax`，因此 **853B48 获原生 tick，853B30 获平滑 tick**；
  - pushf/pusha/popa/popf 保证除 EAX 外寄存器与 EFLAGS 恢复；
- 我方旧实现：
  - global_asm 仅保存 ecx/edx，未保存 EFLAGS，Rust helper 会破坏标志位；
  - `smooth_tick_rust` 的 publish 宏返回平滑/门控后的值，导致 continuation
    把平滑值写入 853B48，而不是原生 tick；
  - 全局 853B30 也会被写入，但 EAX 返回值错误。

### 3.66.2 Fix-148

- patches.rs（二进制安全替换）：
  - smooth global_asm 改为 `pushfd; pushad; call smooth_tick_rust;
    mov [esp+28], eax; popad; popfd; jmp [SMOOTH_RET]`；
    - pushad 布局中 [esp+28] 即保存的 EAX 槽，popad 将返回值恢复到 EAX；
    - 其余寄存器与 EFLAGS 按零售完全恢复；
  - `smooth_tick_rust` 的 publish 宏仍写 `853B30=平滑/门控值`，但返回
    `native`（调用入口读取的原生 tick），与 retail dword_110990E0 语义一致；
  - 同步修正 Perspective availability 注释中“unlock hook 未移植”的过期描述
    （现已有 apply_perspective_unlock）；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：SmoothMainLoopClock 启用时，0x853B30 继续保存平滑 tick，0x853B48
保存原生 tick（与零售一致），且 hook 不破坏调用点的 EFLAGS 与其他寄存器。

### Batch 165 修复记录

#### Fix-148 smooth clock hook 返回值/全局写入与 EFLAGS/寄存器契约修正

见上。

## 3.67 Batch 166：LOD track/car hook trampoline 的寄存器/EFLAGS/返回值契约对齐（已审，2026-12-17）

### 3.67.1 证据

- 零售 `0x1001AF80`（track object LOD wrapper，替换 0x50F43B 的 CALL）：
  - 保存原始 EAX/EDX → 调用原函数 → `pushf; pusha`；
  - 从栈上取回原始 EAX/EDX 作为 clamp 参数，连同原函数返回值调用
    `sub_1001AEC0`；
  - 将 clamp 结果写回 `pusha` 保存的 EAX 槽，`popa; popf` 恢复
    **原函数返回后的** EFLAGS 与其他寄存器，仅 EAX 为 clamp 结果；
  - `lea esp,[esp+8]` 丢弃保存的原始 EAX/EDX，再 ret；
- 零售 `0x1001B070`（car object LOD wrapper，替换 0x50FC97 的 CALL）：
  - 仅保存原始 EAX → 调用原函数 → `pushf; pusha`；
  - 传原始 EAX 与原函数返回值给 `sub_1001AFB0`；
  - 同样写回 EAX 槽、`popa/popf` 恢复 post-call 寄存器与 EFLAGS；
  - `lea esp,[esp+4]`；
- 我方旧 trampoline：
  - 保存 EBX/ESI/EDI/EBP + **调用前的 EFLAGS**，调用 Rust clamp；
  - 未恢复 post-call 的 EDX/ECX 与 EFLAGS；
  - car clamp 仍带一个未使用的第三参数。

### 3.67.2 Fix-149

- patches.rs（二进制安全替换）：
  - track trampoline 改为与零售一致：
    `push eax; push edx; call original; pushfd; pushad;
     mov ecx,[esp+40]; mov edx,[esp+36];
     push edx; push ecx; push eax; call lod_adjust_track;
     add esp,12; mov [esp+28],eax; popad; popfd; add esp,8; ret`；
  - car trampoline 改为：
    `push eax; call original; pushfd; pushad;
     mov ecx,[esp+36]; push ecx; push eax; call lod_adjust_car;
     add esp,8; mov [esp+28],eax; popad; popfd; add esp,4; ret`；
  - `lod_adjust_car` 签名改为两参数（result, a1），去掉未使用第三参数；
  - 两处现在均恢复原函数返回后的 EFLAGS 及除 EAX 外的所有寄存器，仅 EAX
    返回 clamp 结果；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：FixedTrackLOD / FixedCarLOD 的 wrapper 对游戏调用者透明地保留
post-call 寄存器/EFLAGS 约定，避免 EDX/ECX/EFLAGS 被 Rust helper 破坏。

### Batch 166 修复记录

#### Fix-149 LOD track/car hook trampoline 的寄存器/EFLAGS/返回值契约对齐

见上。

## 3.68 Batch 167：CameraInterpolation hook trampoline 契约修正（已审，2026-12-17）

### 3.68.1 证据

- 零售 `0x1000F800`（CameraInterpolation hook，替换 0x51CB5A 的 CALL）：
  ```
  call ds:dword_10078E84     ; original sub_441A00
  pushf
  pusha
  call sub_1000F650          ; post-call camera pose sampling
  popa
  popf
  retn
  ```
  即以原函数调用为起点，保存 **post-call** 寄存器与 EFLAGS 后执行采样，
  再恢复并返回；不改变原函数的返回值/寄存器语义；
- 我方旧 `_thrash_camera_hook`：
  ```
  pushfd; pushad
  call original
  mov [esp], eax
  call sample
  popad; popfd; ret
  ```
  - `[esp]` 是 pushad 保存的 **EDI** 槽，不是 EAX 槽（EAX 槽在 +0x1C）；
  - 因此 `mov [esp],eax` 把 EDI 改成原函数返回值，而 EAX 随后被 popad
    恢复为调用前旧值，既丢弃原函数返回值又破坏 EDI；
  - 同时保存的是 pre-call 而非 post-call EFLAGS/寄存器。

### 3.68.2 Fix-150

- patches.rs（二进制安全替换）将 `_thrash_camera_hook` 改为零售序列：
  `call dword ptr [CAMERA_ORIG]; pushfd; pushad;
   call camera_sample_thunk; popad; popfd; ret`；
- 采样 helper 保持无参数 cdecl，post-call 寄存器/EFLAGS 经 pushad/popad
  完整恢复，原函数 EAX/EDX 返回值保持不变；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：UncappedFPS 覆盖 CameraInterpolation 时，0x51CB5A 调用的原函数结果
与寄存器契约正确，采样仅作为原函数返回后的旁路观察，不再篡改 EDI/EAX。

### Batch 167 修复记录

#### Fix-150 CameraInterpolation hook trampoline 契约修正

见上。

## 3.69 Batch 168：pre-context hook trampoline 调用栈形状/flags 对齐（已审，2026-12-17）

### 3.69.1 证据

- 零售 `0x10019D60`（pre-context wrapper）反汇编：
  ```
  pushf; pusha
  call 10019C30/10019CC0/1002A860/10019D50
  popa; popf
  push eax              ; 保存原始 a1 参数
  call original 0x43A6F0
  pushf; pusha
  push [saved a1]
  call sub_10014210     ; 默认构建下无副作用
  add esp,4
  popa; popf
  lea esp,[esp+4]       ; 不改变 EFLAGS
  retn
  ```
  - 原函数调用前有 `push eax`，即进入原函数的 ESP 比我方旧 trampoline 低 4；
  - 原函数后通过 `lea esp,[esp+4]` 丢弃该保存参数，保持 EFLAGS 为原函数
    返回时的值；post helper `0x10014210` 在默认配置下 no-op；
- 我方旧 trampoline 仅 `call original; ret`，虽然返回值/flags 正确，但原函数
  入口的栈形状与零售差 4 字节，若原函数使用更严格的栈对齐可能不同。

### 3.69.2 Fix-151

- precontext.rs trampoline 调整为：
  `... popad; popfd; push eax; call original; lea esp,[esp+4]; ret`；
  - `push eax` 匹配零售保存 a1 的栈槽；
  - `lea esp,[esp+4]`（8D 64 24 04）不修改 EFLAGS，丢弃参数槽；
  - rel32 偏移按新布局重算（observe 调用 next ip=+7，original 调用 next ip=+15）；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：pre-context wrapper 调用原函数时的栈形状、返回值与 EFLAGS 与零售一致，
默认 post helper 的 no-op 不产生可观察差异。

### Batch 168 修复记录

#### Fix-151 pre-context hook trampoline 调用栈形状/flags 对齐

见上。

## 3.70 Batch 169：input alignment hook 尾跳原消费者语义修正（已审，2026-12-17）

### 3.70.1 证据

- 零售 `0x1001B4A0` 在 `byte_110B3987 !=0` 时用 `E8` 补丁把
  `0x51C9FF` 的 `call 0x521520` 替换为 `call sub_1001A840`；
- 零售 `0x1001A840`：
  ```
  pushf; pusha
  push eax
  call sub_1001A760        ; 调整 analog slot
  add esp,4
  mov [esp+24h+var_8], eax ; 写回保存的 EAX 槽
  popa; popf
  jmp ds:dword_10078E9C    ; 0x521520，原 analog consumer
  ```
  即调整 EAX 参数后 **尾跳到原函数 0x521520**，由原函数返回游戏调用点；
- 我方旧 `_thrash_input_align` 计算并写回调整后的 EAX 后直接 `ret`，
  没有调用原函数 `0x521520`，若 hook 被安装会完全替换掉原消费者逻辑；
- 注意当前构建最终强制 `byte_110B3987=0`，`install_input_alignment` 未从
  lib.rs 调用；此修正消除休眠路径中的潜在错误。

### 3.70.2 Fix-152

- patches.rs（二进制安全替换）：
  - 新增 `INPUT_ALIGN_ORIG`（game_base + 0x521520 - IMAGE_BASE），
    在 `install_input_alignment` 写入；
  - `_thrash_input_align` 尾部由 `ret` 改为
    `jmp dword ptr [INPUT_ALIGN_ORIG]`；
  - 保留 pushad/popad 写回 EAX 槽与 flags 恢复，使原函数收到调整后的
    EAX 参数并使用游戏调用点的返回地址；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：若将来启用 SmoothInputQueueAlignment，wrapper 只调整 analog slot，
随后调用原 0x521520 消费者，不丢失原函数行为。

### Batch 169 修复记录

#### Fix-152 input alignment hook 尾跳原消费者语义修正

见上。

## 3.71 Batch 170：MAD presenter trampoline 栈形状/EFLAGS 对齐（已审，2026-12-17）

### 3.71.1 证据

- 零售 `0x1001F3F0`（MAD presenter wrapper，替换 0x4E8A9D 的 CALL）：
  ```
  call ds:dword_10078F20   ; 原 presenter 0x544FC0
  pushf
  pusha
  call sub_1001F340        ; CPU surface 上传
  popa
  popf
  retn
  ```
  - 原 presenter 0x544FC0 入口只有游戏调用点的返回地址，无额外栈参数；
  - 原函数返回后的 EFLAGS 经 pushf/popf 保留，随后直接 ret；
- 我方旧 trampoline：
  ```
  push eax               ; 保存 source 指针
  call 0x544FC0
  pushfd; pushad
  ... call present_movie
  popad; popfd
  add esp,4              ; 丢弃 source 槽（且修改 EFLAGS）
  ret
  ```
  - 原 presenter 入口栈比零售低 4 字节；
  - popfd 之后执行 `add esp,4` 又改变了原函数返回的 EFLAGS。

### 3.71.2 Fix-153

- mad.rs trampoline 改为：
  - 调用原 presenter 前 `mov [MAD_SOURCE], eax` 保存 source 指针（不改变
    EFLAGS/寄存器），**不 push**，原 presenter 栈形状与零售一致；
  - `call 0x544FC0; pushfd; pushad; mov eax,[MAD_SOURCE]; push eax;
     call present_movie; add esp,4; popad; popfd; ret`；
  - 去掉 popfd 后的栈调整，EFLAGS 与返回值按零售保留；
  - moffs32 绝对地址在运行时写入 A3/A1 指令；代码偏移与 rel32 重新计算；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：MAD 影片帧路径调用原 presenter 的栈/EFLAGS 契约与零售一致，
present_movie 仍使用保存的原始 source 指针完成直接 GPU 上传。

### Batch 170 修复记录

#### Fix-153 MAD presenter trampoline 栈形状/EFLAGS 对齐

见上。

## 3.72 Batch 171：MAD CreateFileA 诊断 hook 保留 LastError（已审，2026-12-17）

### 3.72.1 证据

- `mad.rs` 的 `create_file_a_hook` 仅在 `THRASH_MAD_FILES` 诊断环境变量
  开启时安装，用于记录 `.mad` 文件打开；
- 旧实现调用原 `CreateFileA` 后执行路径扫描与 `log_line`（内部可能写日志
  文件并改写 Win32 `LastError`），随后直接返回句柄；若游戏依赖
  `CreateFileA` 失败后的 `GetLastError()`（例如 FILE_NOT_FOUND），诊断日志
  写入会覆盖该错误码。

### 3.72.2 Fix-154

- `mad.rs`：
  - 声明 `GetLastError`/`SetLastError`；
  - 在调用原 `CreateFileA` 后立即保存 `last_error`；
  - 完成 `.mad` 名称扫描/日志后调用 `SetLastError(last_error)` 再返回句柄；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：开启 `THRASH_MAD_FILES` 诊断时，文件打开结果与失败场景的
GetLastError 与未装 hook 时一致；不开启时不安装该 hook。

### Batch 171 修复记录

#### Fix-154 MAD CreateFileA 诊断 hook 保留 LastError

见上。

## 3.73 Batch 172：DirectInput GetDeviceData hook ABI 复核（已审，2026-12-17）

### 3.73.1 证据

- 零售 `0x10005900`（vtable +40 GetDeviceData hook）：
  - 反汇编/反编译显示它从栈上读取 5 个 dword（`this`、`cbObjectData`、
    `data`、`inout`、`flags`），调用原函数时依次 push 这 5 个参数，并以
    `ret 0x14` 返回（栈清理 20 字节）；
  - 其中 IDA 将 `cbObjectData` 与 `data` 合并显示为 64-bit `a2`，检查
    `HIDWORD(a2)==0`（data 为空）与 `(u32)a2 < 0x10`（cbObjectData<16）；
  - 该 ABI 是 5 参数 stdcall，不是 x86 thiscall（this 在 ECX）。
- 我方 `win32.rs::get_device_data_hook` 使用 `extern "system"` 并声明
  `(this, cb_object_data, data, inout, flags)` 五个参数；在
  i686-pc-windows-msvc 上生成 `ret 0x14` 的 5 参数 stdcall，与零售一致；
  hook 内 gate/scale/空指针检查与零售 0x10005900 相同：
  - gate = race_mouse_mapping（本构建 byte_11098281==byte_11098331，
    RaceWidescreen 不可达）；
  - scale = logicalHeight/480，忽略 content rect；
  - cbObjectData<16 / data null / inout null 时原样返回。

### 3.73.2 结论

- 复核后无需行为修改；仅补充注释，明确保持 5 参数 extern "system"，
  避免以后误改为 thiscall 造成栈不平衡。
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

### Batch 172 修复记录

#### 审计确认：DirectInput GetDeviceData hook ABI 与零售一致（无代码行为修改）

见上。

## 3.74 Batch 173：THRASH_setvideomode 完成进行中帧语义对齐（已审，2026-12-17）

### 3.74.1 证据

- 零售 `0x10020D20`（THRASH_setvideomode）在刷新显示模式全局与表项后，
  无论进入 MODE_REUSE 还是重建分支，都会先调用 `sub_100370C0()`：
  - 若已有进行中的帧（已 started + acquired），`sub_1003D590` 完成并呈现
    该帧，再返回/重建；
  - 只有 orphaned/未开始帧才走丢弃/重建路径；
- 我方 `gpu::restore_reset` 已在 Fix-138 对齐了 restore 时的该语义，但
  `gpu::set_videomode` 之前直接重置 pacing/切换布局，若 `Gpu.frame_active`
  为真不会先完成渲染 pass，可能把旧模式下的活动帧留在 recording 状态。

### 3.74.2 Fix-155

- `gpu.rs::set_videomode` 开头增加：
  - 若 `gpu.frame_active` 为真，记录
    `[VULKAN] Completing in-progress frame for safe transition.` 并调用
    `gpu.present()` 完成/呈现在进行中的帧；
  - 之后仍按原逻辑 reset_pacing → 调用 `set_mode` → ensure；
  - 未开始帧（frame_active=false）路径不变；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：游戏在帧进行中调用 THRASH_setvideomode 时，旧帧先完成呈现，再切换
逻辑模式/布局并开始新模式帧；与零售 0x100370C0 的 abort 语义一致。

### Batch 173 修复记录

#### Fix-155 THRASH_setvideomode 完成进行中帧语义对齐

见上。

## 3.75 Batch 174：setvideomode 配置持久化仅在 advertised 模式生效（已审，2026-12-17）

### 3.75.1 证据

- 零售 `0x10020D20` 调用 `sub_1001EE60(a1, v6)`：
  - `v6` 仅在 `(a1-1)<=0x2C` 且模式表项有效（`dword_1008F120[10*a1]!=0`）
    时指向表项，否则为 NULL；
- 零售 `0x1001EE60(a1, a2)`：
  - `if (a2 != nullptr)` 且 `a1-2 <= 0x2A`（即 mode 2..=44）才写入
    `0x7C3D20/24/28` 并在变化时置 `0x741D70=1`；
  - 模式表缺失/回退（v6=NULL）时既不写配置字段也不置变更标志；
- 我方 `setvideomode` 之前只检查 `(2..=44).contains(&mode)`，即使该模式
  不在 advertised 表（走了 640x480 fallback）仍会写 0x7C3D20/24/28 并可能
  置位 0x741D70，与零售不符。

### 3.75.2 Fix-156

- `lib.rs::setvideomode`：
  - 先计算 `advertised`（mode 在 1..=mode_count 且表项 width/height 非 0）；
  - 配置持久化块改为 `if advertised && (2..=44).contains(&mode)`；
- 现有 driver lib 11/x86 lib 16/gfx lib 10 测试、i686 构建与 host 冒烟通过。

预期：只有广告模式表中的有效模式才会持久化配置索引/宽/位深并设置
settings-changed 标志；回退到 640x480 的无效模式不再污染保存配置。

### Batch 174 修复记录

#### Fix-156 setvideomode 配置持久化仅在 advertised 模式生效

见上。

## 4. 最终审计结论（2026-12-17）

- **覆盖范围**：零售 `vulkana.dll` 全部 1525 个函数/入口已归档并分类
  （core_driver 455、driver_support 138、cpp_runtime 48、crt 863、cleanup 21，
  pending=0），48 个导出名与 42 个唯一实现、5 个兼容 alias、描述符/模式表/
  格式状态均与零售静态数据逐项对照；逐函数归档见
  `docs/DRIVER_FUNCTION_APPENDIX.md`，差异台账见
  `docs/DRIVER_AUDIT_LEDGER.md`。
- **已修复与验证**：共完成 Fix-001..Fix-156。所有修复均先核对反编译源码/
  零售数据或调用链证据，再修改并运行完整验证矩阵：
  - `cargo test -p nfs4-thrash-driver --lib`：11 passed
  - `cargo test --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib`：
    16 passed
  - `cargo test -p nfs4-gfx --lib`：10 passed
  - i686 driver 构建通过（PE 导出集合与零售逐名一致）
  - 64-bit / 32-bit host 冒烟通过（含 mode21 16bpp lockwindow 断言）
  - 函数附录生成器：1525 个函数、pending=0
- **残余差异**：`docs/DRIVER_AUDIT_STATUS.md` §4 已逐项列出仍未移植/仅部分
  移植的差异（F39/F91 overlay 几何与 split pass、UncappedFPS pose/simulation
  可选路径、MAD 直接 renderer 架构替代的 CPU surface 复制链、低优先级诊断
  日志等），并给出风险、证据与静态验证边界；在未完成运行时验证前不作无依据
  的参数试错。整个修复过程未运行 nfs4.exe。

## 3.76 Batch 175：日志 allowlist 与 F81/F90 设备诊断日志对齐（已审，2026-12-17）

### 3.76.1 证据

- 零售 `0x10021E00` 使用 `off_10079500.."Unknown exception"` 的 **22 项
  INFO allowlist**；`off_100794C0..off_10079500` 的 16 项是 `0x10021F80`
  的 internal-diagnostic deny 列表，而不是 INFO allowlist。`off_100794C0`
  表包含 `[DIAG]`、`[PERF]`、`[LENS_FLARE]`、`THRASH_` 等；
  `off_10079500` 表包含 `[WINDOW] WindowMode=` .. `[LIFECYCLE] presentation
  rebuild result=` 共 22 项。
- 我方 `RETAIL_LOG_MARKERS` 之前把两表并集，导致 `[DIAG]/[PERF]` 等日志在
  LogLevel=1 时被错误输出；现在改为精确的 22 项 INFO allowlist。
- F81/F90 复核（子代理对 `.text` 全量操作数扫描 + 原始 DLL/EXE 字节扫描）：
  - `0x100281D0/0x10028290/0x10028350` 摘要表 **无任何写入者**，active
    恒 0，且 `[DIAG]` 不在 INFO allowlist；三个摘要日志在零售不可达，
    只需保留“死诊断”记录，不应伪造生产者。
  - `0x100238B0` 的 `[PRESENT_TIMING]`、`[WINDOW] exclusive ...`、
    `[QUALITY] anisotropic filtering=` 日志在最终配置下即使被过滤也应
    按零售格式发出；我方之前缺 capability 查询/日志。
  - `0x100238B0` 只在 `WindowMode==4` 时请求 `VK_KHR_get_surface_capabilities2`
    /`VK_EXT_full_screen_exclusive`；我方旧代码只要 hwnd 非 0 就探测/启用
    FSE 扩展，默认 WindowMode=3 时扩展启用状态与零售不同。
  - `0x1002D390`/`0x1002D080`/`0x1002E470` 的失败/成功日志字符串可补齐；
    depth/MSAA 资源策略本身为架构等价（我方首选中 D32，MSAA 用 swapchain
    format，数量模型已是 1 acquire + per-image present）。

### 3.76.2 Fix-157（日志 allowlist）

- `crates/nfs4-thrash-driver/src/lib.rs`：
  - `RETAIL_LOG_MARKERS` 改为精确 22 项 retail INFO allowlist；
  - 单测新增 `[DIAG]`/`[PERF]` 不属于 allowlist 的断言；
  - 开发用 `NFS4_THRASH_LOG` 全量日志覆盖仍保留（不受 allowlist 限制）。

### 3.76.3 Fix-158（Renderer F81/F90 日志与 FSE gating）

- `crates/nfs4-gfx/src/renderer.rs`：
  - 设备扩展枚举后查询 `VK_GOOGLE_display_timing`/`VK_KHR_present_id`/
    `VK_KHR_present_wait` 扩展存在性及 presentId/presentWait features，
    输出零售格式：
    `[PRESENT_TIMING] requested=0 google=%u presentWaitRequested=0 present_id=%u/%u present_wait=%u/%u`
    （最终配置 requested/presentWaitRequested 恒 0）；
  - swapchain present mode 选择后输出
    `[WINDOW] Presentation mode: %s.`；
  - FSE 实例扩展仅在 `FULLSCREEN_EXCLUSIVE_REQUESTED` 为真时探测/启用，
    并输出 `[WINDOW] exclusive requested=%u instanceReady=%u supported=%u.`；
  - FSE acquire/lost/release/surface query 日志改为零售字符串：
    `[WINDOW] Exclusive fullscreen: active.`、
    `[WINDOW] exclusive mode lost; reacquire result=%d active=%u.`、
    `[WINDOW] exclusive release result=%d.`、
    `[WINDOW] exclusive surface query result=%d supported=%u.`、
    `[WINDOW] exclusive foreground retry result=%d waitedMs=%u.`；
  - depth 创建/分配/view 失败补
    `[VULKAN] Failed to create depth image!` 等三条；
  - MSAA colour 创建/分配/view 失败补
    `[QUALITY] Failed to create MSAA colour image.` 等三条；
  - semaphore 创建后补
    `[VULKAN] presentation semaphores: acquire=1 present=%u.`；
- 现有 gfx lib 10、driver lib 11/16 测试、i686 构建与 host 冒烟通过。

预期：默认 LogLevel=1 下 INFO allowlist 与零售一致；F81/F90 可达的
capability/FSE/资源诊断字符串与零售格式一致；默认 WindowMode=3 下不再
提前探测/启用 FSE 扩展。

### Batch 175 修复记录

#### Fix-157 日志 INFO allowlist 从并集修正为 retail 22 项

见上。

#### Fix-158 Renderer F81/F90 诊断日志与 FSE 请求门控对齐

见上。

## 3.77 Batch 176：场景恢复第二站点目标修正与 map-text 队列 hook（已审，2026-12-17）

### 3.77.1 证据

- 零售 `0x5111A9` 与 `0x5111CF` 两处原字节分别为
  `E8 82 FC FF FF`、`E8 5C FC FF FF`；两者从各自站点地址计算的目标都等于
  `0x510E30`（`0x5111A9+5-894 = 0x510E30`，
  `0x5111CF+5-932 = 0x510E30`）。Fix-141 把第二站点目标误写为
  `0x510E56`（sub_510E30 函数内部），导致第二场景恢复 trampoline 跳入函数
  中段。
- 零售 `0x1001B4A0` 在 Widescreen!=0 时把 `0x52F782`（`call 0x52F420`）替换为
  `0x100013E0`：
  - `0x100013E0` 保存旧队列计数 `ds:[0x89A338]`，以原 3 个 stdcall 参数调用
    `0x52F420`（ret 0xC）；
  - 调用后以 `marker = [EBP+8]`、旧计数、新计数调用 `0x100013B0`；
  - `0x100013B0` 在 `old<0x200 && new==old+1` 时写
    `byte_110984C0[old] = (marker == 0x4DDF74)`；
  - 该标记由 `_THRASH_drawquadmesh` 在 `retaddr==0x55B811` 时读取，用于把
    传出的 a7 设为 `0x4DDF74`。
- 零售 `0x10019D60` pre-context 调用顺序为
  `0x10019C30 → 0x10019CC0 → 0x1002A860 → 0x10019D50`；我方之前的
  `pre_context_observe` 顺序为 `19D50 → 2A860 → 19CC0`。

### 3.77.2 Fix-159（场景恢复目标）

- `precontext.rs::SCENE_RESTORE_SITES` 第二站点目标改为 `0x510E30`；
- 新增测试 `scene_restore_call_targets_match_bytes` 校验两个站点的 rel32
  计算结果与目标一致。

### 3.77.3 Fix-160（map-text 队列 hook / pre-context 顺序）

- 新增 `crates/nfs4-thrash-driver/src/maptext.rs`：
  - 安装 `0x52F782` 的 5 字节 E8 重定向（校验原字节/目标）；
  - trampoline 精确模拟 `0x100013E0`：payload ECX、保存旧 queue count、以 3 个
    stdcall 参数调用原 `0x52F420`、pushfd/pushad 后调用 Rust 回调；
  - 512 项 marker 表，`old<0x200 && new==old+1` 时记录
    `marker==0x4DDF74`，提供 `marker()/clear_marker()` 供后续
    drawquadmesh 几何分支使用；
  - 测试覆盖站点 rel32 目标与队列 marker 边界；
  - lib.rs 在 Widescreen 分支调用 `maptext::install_hook()`；
- `gpu::pre_context_observe` 调整为 `19CC0` pending → `2A860` stretch/viewport
  → `19D50` FOV race 的顺序（`19C30` 在默认 UncappedFPS=0 下无副作用，待
  pose 模块接入时补齐）；
- 现有 driver lib 11/19、gfx lib 10、i686 构建与 host 冒烟通过。

预期：场景恢复两站点均调用原 `0x510E30`；Widescreen 下 map-text 队列生产
者被正确包装，`byte_110984C0` 标记表可供 drawquadmesh 特殊返回地址分支
使用；pre-context 副作用顺序与零售一致。

### Batch 176 修复记录

#### Fix-159 场景恢复第二站点的原目标修正为 0x510E30

见上。

#### Fix-160 map-text 队列 producer hook 与 pre-context 顺序对齐

见上。

## 3.78 Batch 177：F39/F91 overlay 几何模块与调用者返回地址接线（进行中，2026-12-17）

### 3.78.1 证据与模块

- 新增 `crates/nfs4-thrash-driver/src/overlay.rs`（纯逻辑，无游戏/GPU 依赖），
  精确移植：
  - `0x10028B40` WidescreenInfo；
  - `0x1003A500` 完整 10 个 widescreen 特殊返回地址；
  - `0x10039380` / `0x10039D20` / `0x1003B160` / `0x1003A560` /
    `0x1003ABD0` / `0x10038680`；
  - `0x10037F40` / `0x10037F80` / `0x100381E0` / `0x100385C0` /
    `0x10038370` / `0x10038820` / `0x10039060` 线框/线网格辅助。
  - 该模块自带 11 个单测，已接入 lib.rs（host 22 passed / i686 30 passed）。

### 3.78.2 我方接线

- `ThrashDriver`（nfs4-gfx/src/thrash.rs）新增：
  - `blend_preset_raw`（state 0x38/0x68 原始值，对应 dword_110967A0）；
  - `overlay_active`（byte_110CF76E）；
  - 查询方法 `overlay_alpha_blend/alpha_test/depth_test/fog_enabled/state706`；
  - fragment flag bit4 按 `0x10034C30` 条件 `overlay_active && !alpha_blend` 设置。
- `gpu.rs` 新增 `OverlayState`、`overlay_frame`、`hud_request`/`movie_canvas`
  状态、`overlay_ws()`/`overlay_gate()`，并在每次 begin_frame 递增帧计数
  （对应 qword_11096778）；
- x86 导出捕获真实调用者返回地址并传入 GPU：
  - `_THRASH_drawquad@16`（并捕获 EBP 供 map-text 标记栈校验）；
  - `_THRASH_drawquadmesh@12`（EBP 传入 `maptext::lookup_drawquadmesh_marker`，
    绘制后清除 `byte_110984C0[idx]`）；
  - `_THRASH_drawtri@12`、`_THRASH_drawtrifan@8`、`_THRASH_drawtristrip@8`、
    `_THRASH_drawtrimesh@12`、`_THRASH_drawlinemesh@12`；
  - `_THRASH_drawsprite@8`、`_THRASH_drawspritemesh@12`；
  - 原有 drawline/drawlinestrip 捕获保留。
- `gpu.rs` 在 drawquad/quadmesh/sprite/spritemesh 中调用
  `0x1003B640` 等价几何分支：
  - 0x4D155F -> 0x39380 + 0x3B160 裁剪/UV 重映射；
  - 0x55B811 + 0x4DDF74 -> 0x39D20；
  - 0x3A500 返回地址集合 -> 0x3A560；
  - drawtri/trifan/tristrip/trimesh 接入 0x3ABD0（含 0x457ED7 的 count<=5 特判）；
  - drawline/linestrip/linemesh 接入 0x37F40/0x37F80/0x381E0/0x385C0/0x38370/
    0x38820/0x39060 线宽、黄线、bbox 与横竖网格构造。
- 当前仍未完成：`0x5114DE` HUD stage hook、`0x1002A930`/`0x1002A860`/
  `0x1002A3A0` 完整状态机、两层 overlay VkImage/render pass/composite
  pass 与 fragment flag bit4 的 pass 切换接线。换言之，几何分支已生效，
  但 split overlay 的实际独立 layer render pass/composite 尚未落地。

### 3.78.3 验证

- driver lib：host 22 passed，i686 30 passed；
- gfx lib：10 passed；
- i686 driver 构建、双 host 冒烟待本轮末尾复跑确认。

#### Fix-161 F39/F91 overlay 纯几何模块与调用者返回地址/几何分支接线

见上。

## 3.79 Batch 178：HUD stage hook 与 HUD request 状态（进行中，2026-12-17）

- 新增 `precontext::install_hud_stage_hook()`：在 Widescreen 下把游戏
  `0x5114DE`（原 `call 0x511320`，字节 `E8 3D FE FF FF`）替换为 trampoline：
  `pushfd; pushad; call gpu::hud_stage; popad; popfd; call 0x511320; ret`，
  对应零售 `0x10019E60` 在 HUD stage 前调用 `0x1002A930`；
  - 目标/字节校验和 rel32 计算已写测试（`hud_stage_call_target_matches_retail_bytes`）；
  - Widescreen about 分支安装，并保留 pre-context 场景恢复 hook。
- `gpu::hud_stage()`：仅在 race widescreen（`sub_10004420` 等价）成立时置
  `byte_11095B24` 等价状态 `HUD_REQUEST`，并确保当前帧已开始；对应
  `0x1002A930` 的 B24 行为。
- `gpu::pre_context_observe` 在 race widescreen/旧 stretch 分支清除
  `HUD_REQUEST`，对应 `0x1002A860` 清 B24。
- 当前仍待 renderer 层接入：`0x1002A930` 中实际 split overlay 资源检查/
  `vkCmdEndRenderPass`→`0x29E80(2)` 切换，以及 `0x1002A3A0` composite pass；
  现阶段只维护状态，不改变主 pass 绘制顺序。

#### Fix-162 HUD stage hook (0x5114DE) 与 byte_11095B24 状态

见上。

## 3.80 Batch 179：F39/F91 split overlay renderer pass/composite 基础设施接线（2026-12-17）

### 3.80.1 新基础设施

- `crates/nfs4-gfx` 完成两层 overlay 资源与 pass：
  - 每层 swapchain extent 的 color image（COLOR_ATTACHMENT|SAMPLED）、view、
    framebuffer、descriptor set；
  - layer clear pass（CLEAR, UNDEFINED→SHADER_READ_ONLY_OPTIMAL）与 layer load pass
    （LOAD, SHADER_READ_ONLY_OPTIMAL→SHADER_READ_ONLY_OPTIMAL），无 depth/MSAA；
  - composite pass（单个 swapchain color attachment，LOAD/STORE，
    COLOR_ATTACHMENT_OPTIMAL→PRESENT_SRC_KHR）；
  - composite shader `shaders/overlay_composite.wgsl` 生成全屏 6 顶点 quad，
    采样 overlay layer，标准 SRC_ALPHA/ONE_MINUS_SRC_ALPHA 混合；
  - 主 render pass resolve attachment 的 finalLayout 改为
    COLOR_ATTACHMENT_OPTIMAL；帧末统一经 composite pass（overlay 未启用时为空
    composite pass）到 PRESENT_SRC_KHR；
  - overlay 资源随 swapchain recreate/window replace/Drop 销毁与重建；
  - layer 激活时 `draw_range` 使用 depthless overlay pipeline 表，主 pass
    pipeline 行为不变。
- `ThrashDriver` 新 API：`begin_overlay_hud(layer)`、
  `switch_overlay_layer(layer)`、`composite_overlay(layer1_used)`、
  `current_overlay_layer()`、`overlay_layer1_used()`；
  `begin_overlay_hud` 同步 `overlay_active=true` 并刷新 fragment flag bit4，
  `composite_overlay`/`end_frame` 清理镜像状态。

### 3.80.2 我方状态机接线

- `gpu::hud_stage()`：在 race widescreen、logical 宽高有效且 >4:3、renderer
  `overlay_ready()` 时进入 overlay layer2 pass（`CF76E=1`）；
  `gpu::pre_context_observe` 的 `2A860` 等价分支清 `HUD_REQUEST`。
- `gpu.rs` 几何绘制按 `0x3B640` 尾部层选择规则调用
  `0x2A130` 等价 `switch_overlay_layer`：
  - `0x39380`/`0x39D20` 返回 overlay 标志 → layer1；其余 → layer2；
  - 普通 quadmesh/sprite mesh 按层分批评绘制（composite 始终 layer1 在
    layer2 之下，分批评等价于 retail 的跨层切换顺序）；
  - drawtri/trifan/tristrip/trimesh 默认 layer2；
  - drawline/linestrip/linemesh 在 caller `0x4EC6D7` 且 `0x385C0` 大线框时
    layer1，否则 layer2；`0x38820` 生成的横竖网格写 layer1。
- `end_frame` 自动完成未显式调用的 overlay composite，确保 layer1/layer2
  按 retail 顺序合成回主画面。

### 3.80.3 验证与残余

- `cargo test -p nfs4-gfx --lib`：12 passed（新增 clear/load 与 composite 顺序
  状态机测试）。
- driver lib：host 22 passed / i686 31 passed。
- i686 driver 构建、host 冒烟、函数附录 pending=0 均通过。
- 残余（需后续静态核对）：composite 精确 blend 因子尚未从 retail
  `0x1002F820` pipeline 完整解码，当前采用标准 alpha blend；须在最终审计中
  作为已知近似项保留/继续核对，不能宣称合成像素 100% 未经实机验证。
- 默认 Widescreen/RaceWidescreen 下 `0x2A930`/`0x2A130`/`0x2A3A0` 主路径已
  接通；legacy `B26` 分支（race HUD 0x29A90/298D0 等）仍按证据恒不可达。

#### Fix-163 overlay layer/composite render pass 与 HUD 状态机接线

见上。

## 3.81 Batch 180：pose_runtime 接线、blend 表精确对齐与 MAD canvas 标志（2026-12-17）

### 3.81.1 Fix-164（F56/F89/F93/F77/F78 运行时胶水）

- 新增 `crates/nfs4-thrash-driver/src/pose_runtime.rs`，在 `poses.rs`
  纯状态模块之上维护零售驱动全局状态（central pose 表、全局 PoseHistory、
  16 个 module slot、PauseCameraCache、Timeline、CanonicalTickState、
  SimTimestampState、context ready/cache、projection 保存状态、模拟时钟
  边界 QPC）。
- 已接入的运行时行为：
  - `0x10008F30`：每帧重置 central 表并计算
    `gate = tracking_installed && E6 && A5178`；
  - `0x10008FB0`：`0x441086` 完成后记录 pending camera object；
  - `0x10009060`：`0x44166A` 完成后按 type/slot 采样 central pose 表
    （16 项去重/overflow、type9 pending 槽、type16/17 field4、类型集合、
    source pose、NaN/Inf 拒绝、lens/field80 校验）；
  - `0x1000F650/0x1000EB60`：`0x51CB5A` 钩子驱动 pause camera 采样
    （type23/marker=obj+0x120、QPC、8 槽 PoseHistory 插入、source pose/
    extra scalar、cache 复位、instance/cache flush）；
  - `0x1000ADB0`：`0x51BD74` 钩子在每次模拟 tick 执行：
    250ms clock-boundary 日志/复位、`0x1000A880` canonical tick、
    `0x1000A320` 时间戳 rebase（global history/module slots 的主环+V1、
    V2 环）、`qword_110CF710/990E8/CF778` 时间线更新、module slot
    `0x1000CF10` core（`0x10009820` 采样/主环插入/V2 append/全局
    history flush）；
  - `0x10018DA0`/`0x10014210`：pre-context 钩子调用 `on_pre_context`
    （UncappedFPS=0 严格 no-op，UncappedFPS=1 时采样/查询全局 pose 窗口、
    更新 cache 与 ready），`0x10014210` 槽位调用 `on_post_context`
    （post_context 决策、`0x10012030` 96B 写回 context+8、mode0 slot 缓存
    `0x66183C`、V1 `0x10012350` 记录）；
  - `0x10014770`/`0x10006B80`：scene restore 清 ready/applied、flush
    module pending 写回、恢复保存的投影 H/V、清 FOV race（由
    `gpu::scene_restore_after` 调用）。
- 新增 x86 钩子安装 `crates/nfs4-thrash-driver/src/pose_hooks.rs`（原字节
  校验后再写入）：
  - `0x51BD74`：`FF 05 abs32`（inc [0x853B5C]）+ pushf/pushad →
    `pose_runtime::on_sim_tick` → popad/popfd → jmp `0x51BD7A`；
  - `0x51BD38`：pushf/pushad → `on_camera_source_window` → popad/popfd →
    jmp `0x45D680`；
  - `0x441086`：`fstp [eax+0x18]` + pushf/pushad/push eax →
    `on_camera_path_done` → add esp,4/popad/popfd → `mov esp,ebp; pop ebp`
    → jmp `0x44108C`；
  - `0x44166A`：pushf/pushad + push [ebp-0x10]/[ebp-0x14]/[ebp-0x0c] →
    `on_object_update_done` → add esp,0x0c/popad/popfd → `mov esp,ebp;
    pop ebp; ret`。
- `lib.rs` 在 `UncappedFPS` 分支按 retail 顺序安装 simulation timing、
  tracking、pause camera 钩子；`patches::install_camera_hook` 的
  `camera_sample_thunk` 改调 `pose_runtime::on_pause_camera_sample`。
- 验证：driver lib host 54 passed / i686 63 passed；新增 7 个
  pose_runtime 单测（默认 gate、init 标志映射、reset 保留 install 标志、
  无游戏时 hook 不 panic、source-window 重置、scene restore 投影恢复、
  post_context 无 ready 时为 no-op）。
- 残余（诚实记录）：`0x1000DA90` 的 8 项 instance snapshot 环与 transition
  状态、`0x1000C620` 4×2144 快照表、`0x10016BF0`/`0x10016670` 600 项车辆
  历史、`0x10013560` early pose refresh、`0x10011FC0` instance 选择与
  `0x10012D10` lens 投影比例尚未逐行移植；这些在最终配置 UncappedFPS=0
  下均不可达，在 UncappedFPS=1 下属于已记录残余。

### 3.81.2 Fix-165（blend 因子表按反编译精确对齐）

- 反编译 `0x1002F820` 并读取静态常量后确认：
  - 常规/depthless 表（`dword_11095C30`）索引 1..4：
    `SRC_ALPHA/ONE_MINUS_SRC_ALPHA`、`SRC_ALPHA/ONE`（alpha ONE/ONE）、
    `DST_COLOR/ZERO`（alpha DST_ALPHA/ZERO）、`ZERO/ONE_MINUS_SRC_ALPHA`
    （alpha ZERO/ONE_MINUS_SRC_ALPHA）；索引 0 关闭混合。
  - layer 表（`dword_110D80E0`）索引 1..4：
    `SRC_ALPHA/ONE_MINUS_SRC_ALPHA`（alpha ONE/ONE_MINUS）、
    `SRC_ALPHA/ONE`（alpha ZERO/ONE）、同 1、`ZERO/ONE_MINUS_SRC_ALPHA`
    （alpha ONE/ONE_MINUS）；索引 0 关闭混合。
  - composite（`qword_110D8008`）：`blendEnable=1`，
    `xmmword_1007D940={1,7,0,1}` + `HIDWORD(v119[2])=7`：颜色
    `ONE/ONE_MINUS_SRC_ALPHA`，alpha `ONE/ONE_MINUS_SRC_ALPHA`。
- 修正 `crates/nfs4-gfx/src/renderer.rs`：
  - `create_pipelines` 索引 3/4（原先两者互换）；
  - `create_overlay_pipelines` 索引 2/3/4 的 layer 专用因子；
  - composite pipeline 从 `SRC_ALPHA/ONE_MINUS_SRC_ALPHA` 改为
    `ONE/ONE_MINUS_SRC_ALPHA`（layer 目标的预乘合成语义）。
- `thrash.rs` 的 preset→索引映射（0→1、1→2、2→4、3→3）与
  `0x100346D0` 一致，保持不变。

### 3.81.3 Fix-166（MAD canvas 标志与 F59/F61/F64 等价结论；B34/B17 结论已被 §3.84/Fix-170 纠正）

- `gpu::present_cpu_surface` 在绘制前端影片全屏 quad 期间临时置
  `movie_canvas=true`（logicalW>640 && logicalH>480），绘制后恢复，对应
  `0x10029270` 保存/临时设置/恢复 `byte_11095B34`/`byte_11095B17` 的窗口。
- F59/F61/F64 复核结论：
  - 已由先前修复完成：presenter call-site hook、原 `0x544FC0` 调用、
    YUV 表初始化、format 1/2/3 YUV→RGB565 转换的行级算法精确移植、
    MovieFixes stream guard、CreateFileA 诊断、frontend movie canvas
    缩放/居中几何；
  - 我方的直接 renderer 上传路径与零售的“THRASH texture -3840 + 全量
    THRASH 状态保存/恢复 + 0x1003B640/0x1003D590”路径在输出像素与
    canvas 几何上等价；直接上传不触碰 THRASH 状态，因此不会像零售那样
    需要保存/恢复状态（更安全，且不改变游戏后续绘制状态）；
  - `0x10029270` 的 16bpp/32bpp 源格式复制链与我方 BGRA 直传相比属于
    架构替代：源像素由同一组零售 YUV/行缩放函数生成，最终上传为
    1:1 全屏纹理，像素等价；保留的已知残余仅为不复刻 retail 的
    THRASH texture -3840 对象生命周期/状态栈，以及未被 hook 的
    `0x10029270` 独立调用路径（如未来有非 YUV 的 CPU surface 来源需再接入）。

#### Fix-164 pose_runtime 运行时胶水与 simulation timing/tracking/pause-camera hooks

见上。

#### Fix-165 常规/layer/composite pipeline blend 因子按 0x1002F820 常量修正

见上。

#### Fix-166 MAD frontend movie canvas B34/B17 窗口与 F59/F61/F64 等价结论

见上。

## 3.82 Batch 181：F39/F91 overlay 接线复核修正与 F81/F90 日志补齐（2026-12-17）

### 3.82.1 Fix-167（agent-1 overlay 复核后的修正）

只读复核（对照 retail `0x1001E6F0/0x1003B640/0x1002A130/0x1002A930/0x10034F40/
0x100346D0/0x10034C30`）确认 `overlay.rs` 纯几何函数与 blend 常量表一致，并修
正以下接线偏差：

1. **map-text 栈链多解引用一层（P0）**：
   - `maptext::lookup_drawquadmesh_marker` 之前把 `caller_ebp` 当作 wrapper 帧
     EBP 再取 `[ebp]`；而 naked 导出传入的 `EBP` 就是调用者 EBP（等价 retail
     `0x1001E6F0` `push ebp` 后的 `[ebp]`）。现在直接以 `ebp` 作为 `savedregs`
     校验栈范围/`[savedregs+0x14]==0x52F8E7`，再取 `v6=*savedregs` 与
     `*(v6-8)` 索引。修复前 `0x55B811+0x4DDF74` map-text 分支几乎不会命中。
2. **overlay 层状态与缓存**：
   - `OverlayGate.current_layer` 改为 `driver.current_overlay_layer()`（不再
     硬编码 0）；
   - 新增 `Gpu::switch_overlay_layer`：1→2 切换时清空 label cache 与
     overlay center list（retail `0x1002A130`），所有层切换点统一调用；
   - `ensure_frame` 在 `begin_frame` 成功后重置整个 `OverlayState`（retail
     `0x10034F40` 帧初清空 overlay centers/label/bbox/box 缓存），只保留新帧号；
   - `hud_stage` 进入 layer2 前同样按 1→2 清缓存。
3. **每 quad 层选择顺序**：`drawquadmesh`/`drawspritemesh` 改为按 retail 顺序
   逐 quad 处理几何并在层变化时切换/flush（`quad_run_switch`/
   `quad_run_push`），不再先整体收集后按 `[layer1, layer2]` 分组重排。
4. **三角形调用者路径**：`drawtrimesh`/`drawtristrip` 按 retail
   `0x1001EC50/0x1001ED00` 不向 `0x1003CAE0` 传返回地址，移除其
   `overlay_tri_vertices` 与 `0x457ED7 && count<=5` 分支；`drawtri`/`drawtrifan`
   保留 `0x3ABD0` 路径。三角形不再无条件切到 layer2（retail 0x3CAE0 不做层切换）。
5. **线层路由**：`drawline/linestrip/linemesh` 的 layer1 条件补上
   `overlay::is_line_special(caller, widescreen, scale_h)`（等价 `0x10037F40`）
   与 `0x100385C0` 大 bbox 条件。
6. **0x1003B640 fallback**：补上 `0x39380/0x39D20/0x3A560` 均未命中时的大段
   fallback：widescreen && !B24 && !B34 && alphaBlend && preset==1 &&
   (!Z || Zwrite) && 纹理槽 `<=16x32`、四顶点有限、rhw>1e-6 且 max rhw<0.99、
   bbox>0 且 `<=64x64`、`scale_h>1.001` 时绕 bbox 中心乘 `scale_h`。
7. **map offsets**：新增 `win32::map_offsets()`，在 `sample_native_cursor` 中按
   retail `0x10005E30/0x1003B120` 的规则读取 `0x8ADBF4` 索引与 `0x729284` flag，
   查 `0x8ADC04 + 80*index` 表并 clamp 到 `(7,1)`（flag 且 index 8..11 时
   `(16,16)`）；`OverlayGate.map_offset_x/y` 不再恒为 0。普通（非特殊 caller）
   的 quad 只使用 basic gate，避免每 quad 采样光标/表。
8. **HUD request 状态**：移除未清空的 `Gpu.hud_request`，统一用 `HUD_REQUEST`
   原子（`0x1002A860` 已在 `pre_context_observe` 清零）。
9. **map-text marker 早退清理**：`draw_quadmesh_caller` 在入口做栈链 lookup，
   所有早退/结束路径统一 `clear_marker`（对应 `0x1001E6F0` LABEL_42 行为）。
10. `ThrashDriver` 新增 `overlay_depth_write()` 供 fallback 判断
    `byte_1008BB58`；`thrash.rs` preset 注释按 `0x100346D0` 最新常量修正
    （映射代码不变：preset1→2、2→4、3→3、其它→1）。

验证：driver lib host 57 passed / i686 构建通过；新增 3 个
`overlay_fallback_tests` 单测（缩放窗口/失败门禁/rhw 与超大 bbox）。

### 3.82.2 Fix-168（agent-3 F81/F90 日志补齐）

`crates/nfs4-gfx/src/renderer.rs`：
- 补 `[QUALITY] MSAA={}x level={} requested={}x supported=0x{:X}.`
  （0x1002CF10；保存原始 ini level）与
  `[QUALITY] anisotropic filtering={} level={} requested={:.1}x max={:.1}x (device limit {:.1}x).`
  （0x100238B0）；
- 初次/recreate/replace_surface 三处补 `[VULKAN] Creating swapchain: {}x{}`
  （0x100249E0）；
- 扩容日志改为零售字面格式
  `[VULKAN] Vertex storage expanded to {} buffers ({} bytes).`（0x1002CD50）；
- 补齐 F81 semaphore 失败日志（acquire/present）与成功行字面
  `[VULKAN] presentation semaphores: acquire=1 present={}.`；
- FSE：`hmonitor==0` 补 `[WINDOW] exclusive surface query unavailable; using
  borderless fullscreen.`；`exclusive mode lost; reacquire...` 仅在实际 FSE
  启用（`fse_supported && hwnd != 0`）时输出，匹配 `0x1003D590` 门控；
- 新增 `PastPresentationTimingGoogle`（40B `#[repr(C)]`）、
  `PresentTimingWindow`（0x100229E0/0x10022900 统计与格式）、
  `PresentPacingWindow`（0x10025DE0/0x10022840）纯逻辑单测，不接默认 no-op
  运行时。

验证：`cargo test -p nfs4-gfx --lib` 14 passed。

#### Fix-167 F39/F91 overlay 接线复核修正（map-text 栈链、层缓存/顺序、fallback、map offsets）

见上。

#### Fix-168 F81/F90 日志字符串与 present timing/pacing 纯统计结构补齐

见上。

## 3.83 Batch 182：F89/F93/F77/F78 深层子链移植（2026-12-17）

### 3.83.1 Fix-169（pose_runtime 深层子链）

`crates/nfs4-thrash-driver/src/pose_runtime.rs` 在 Fix-164 基础上继续实现：

- **`0x1000CB50` 通用环插入**：`insert_ring_pose` 实现追加/等时间覆盖末项
  （`xmmword_110CEBD8[3*count]` 别名语义）/满 8 左移/乱序清空，覆盖
  poses_a/b/c、b/c/valid、scalar1/2、aux_d/e、timestamps、pose_count；
  `insert_module_pose` 复用该函数。
- **`0x1000DA90` 核心**：`da90_core` 接入 `on_sim_tick`：
  - 清 pause_cache；`0x1000C9E0` active camera + `0x100094D0` central raw pose
    解析（tracking 已安装但无 central 条目时不回退读对象）；
  - `0x1000ACA0` type9 跳变判定（`type9_discontinuity`）；
  - v84/v83/v82/v81/v80/`need_update` 标志；v82+pose_count==1 时更新末
    instance 时间戳；instance ring append（满 8 左移，`v83||v81` 且非 9/19
    时 `ts - tick`，否则 ts；否则清 instance_count）；
  - LABEL_76 全局复位（清 entries/out_flags/cache_valid、写 object/context/
    pose_x/pose_y/pose_current、initialized=1、history_type、
    render_t0=render_t1=ts、transition_stage=1、v80 清 385e）；
  - 非 transition 分支的 pose 缓冲移位、transition_stage 2/3、
    render_t0/render_t1/qword_986c8；
  - 非 tracking 的 `ts - freq/64` 插入与 LABEL_104 source/lens/scalar80 插入；
  - LABEL_131 field4/field8/source_ptr/ready/type9_a/b/valid、aux 元数据；
  - 奇数 sim tick 执行 LABEL_153：`timeline.update_pose_window(ts)` 与
    `update_module_table`（0x661A60/0x661A88 数组、0x10009820 source pose、
    0x10009A20 pair、module +260..+284 aux、0x1000CB50 插入、未命中且无
    pending 的槽清零；大小 >0x10 全清）。
- **`0x1000C620` 快照表**：`SnapshotEntry` 改为 `#[repr(C)]` 2144 字节真实
  布局（history 2112 + pad + tag 0xFFFFFFFF 模板 + timestamp + object）；
  `update_snapshots_with/update_snapshots` 实现 mode 1/2 槽数、primary 类型 19
  整槽跳过、对象不匹配写模板清零、timestamp/object 填充。
- **`0x10011FC0` instance 选择**：`select_instance_ref` 按
  tracking_installed/input type 23/history_type 23/count 规则选择首个
  `query_ts < instance.timestamp` 的 instance，否则 global；新增
  `sample_history_pose`（0x10010150+0x1000FD60）、`sample_11cb0`
  （0x10011CB0 门控/count==1/stamp-dt/type23 3*freq/128/`tick_interval`）与
  `apply_v1_offset`（0x10012530）。
- **pre-context 重写**：UncappedFPS=0 严格无副作用；UncappedFPS=1 按
  `0x10018DA0` 实现 central 分支（cache 命中/未命中、v18 transition 判定、
  0x11FC0(ts-tick)、0x11CB0(ts)、raw fallback、v87/v25 grace、
  ready 字节 0x0101、104 字节 cache 更新），并修正旧的 query 窗口双减法。
- **post-context/投影比例**：`projection_ratio_12d10` 按 0x10012D10 门控
  （initialized/ready、type 非 19/23、count 1..8、lens 范围、末项
  scalar1_valid、a8 时末项 scalar1==camera_lens）、区间 scalar1 插值与
  `pose::lens_ratio_12d10`；`apply_projection_scale` 校验 ratio*H/V 有限且
  |v|>=1e-4,<100000；`on_post_context_inner` 在 direct path 中：
  - 0x10012350 append_v1（context+8 写回前 pose）；
  - 依照 cache effective type 与 `visual_ts - tick` 做 0x11FC0 选择，type23
    dt=3*freq/128，调用 apply_v1_offset；
  - `projection_scale_eligible` 时计算 ratio，首次写前保存
    `saved_projection_h/v`（0x100068D0 语义），写回 0x5B0950/54；
  - `context_writeback_12030` 写 context+8 96B 与 mode0 slot 缓存；
  - 不再在 post 里写 104 字节 cache（修正旧错误）。
- **pause camera / scene restore**：`on_pause_camera_sample` 按 retail 计算
  incremental 并只在 full reset 时清 instance_count/camera_tracking_385e/
  cache_valid 并设 history_type=23；scene restore 增加清 out_flags 低字节/
  context_applied，source 写回改为保留对象 88 字节前缀仅改 pose 字段。
- 新增 9 个 host 单测（布局尺寸、0x1000CB50、0x1000DA90 instance/transition/
  aux、0x1000C620、0x1000ACA0、0x10012D10、0x10011CB0 单 tick 减法、
  scene restore）。

验证：driver lib host 66 passed / i686 75 passed；gfx lib 14 passed；i686
构建与 64/32-bit host 冒烟通过；函数附录 pending=0。

### 3.83.2 残余（诚实登记；均 UncappedFPS=1 深层或遥测）

- `0x1000C000` snapshot restore（unk_1008F920 → global history）；
- `0x10016BF0`（1024×48 + 64×52 车辆历史表）与 `0x10016670`（600×184 表）；
- `0x10003CF0`/`0x100026B0`/`0x10002500` 遥测；
- `0x10013560` early pose refresh（`early_refresh_handled=false`）；
- `0x10012640` 车辆朝向重建；
- `0x10011130`/`0x10010790`/`0x10010E00` 类型专用插值/外推由通用主环插值近似；
- `0x10018760`/`0x10018990` native refresh（最终配置 A5144=0）；
- `0x1000DA90` 的 `0x661A88` module 表未更新 `unk_110A5180` 每槽 3448B 快照；
- `0x1000B910`/`0x1000C5D0` 与 `0x1000B690` 相干时间戳细节为近似。

#### Fix-169 pose_runtime 深层子链（0x1000CB50/0x1000DA90/0x1000C620/0x10011FC0/0x10012D10）

见上。

## 3.84 Batch 183：F59/F61/F64 MAD/CPU surface 复核修正（2026-12-17）

### 3.84.1 agent-4 复核关键结论（纠正旧文档）

- **`byte_11095B34/byte_11095B17`（frontend movie canvas）在本零售构建恒为 0**：
  这两个字节位于 `.data` 零初始化尾部；仅 `0x10020D20` 清 0，`0x10029270` 的
  `v22 = B34 && B17 && width==640 && height==480 && logicalW>640 && logicalH>480`
  因输入恒 0 永远为 0（写入自身仍是 0）。因此 `0x10028D50` 的 B34!=0 4:3 居中
  分支是死代码，`[DISPLAY][FRONTEND_MOVIE_CANVAS]` 在零售永不打印。此前
  Fix-095/099/109/166 及文档中“零售设置 B34/B17 / 4:3 居中”的表述错误，以
  本节为准。
- **`0x10029270` 的参数是静态常量**：`0x1008C5C4..D4` = 源 `0x10095A50`、
  width 640、height 480、pitch 1280、fmt 4；`0x1002935a` 只接受 fmt 3/4/5/6，
  `bpp = 2*(fmt==6)+2`，pitch 1280 == 640×2 时跳过行复制。因此本 exe 中 fmt
  3/5/6 与 pitch/扩容分支不可达；唯一可达路径是 fmt4 直接读 0x10095A50 →
  `0x10031E10` RGB565→RGBA8（alpha=255，VkFormat 37），mip 链重建。
- **调用链**：`0x10029270` 仅被 `0x1001F340`（两处）调用，`0x1001F340` 仅被
  `0x1001F3F0` 调用，`0x1001F3F0` 由我方在 `0x4E8A9D` 安装；`0x544FC0` 在游戏
  中仅 `0x4E8A9D` 一处调用。`0x555C10` 的其它调用者（0x4E8B16 tiled 不可达、
  0x53E3F4 96×96 预览）不经过 CPU presenter。80 个 .mad 中 5 个 320×240 走
  大影片路径、75 个 96×96 走预览；没有其它来源调用 `0x10029270`，无需额外 hook。
- **默认像素链等价**：大影片由 `0x4E94A0` clamp 格式到 1..3，320×240、x=y=0、
  2x 缩放铺满 640×480；YUV 行算法（0x560982/0x5609DE/0x5607DF/0x5608A6 +
  0x56070C，count 159/318、stride 640/1280）已逐项核对；RGB565→RGBA 已穷举
  65536 值 0 mismatch。

### 3.84.2 Fix-170（MAD 绘制隔离、帧完成、几何与最小化门控）

- `crates/nfs4-gfx/src/renderer.rs` 新增 `Renderer::draw_movie`：保存/恢复
  `view_key`/`flags`/`alpha_func`/`use_point`/`use_repeat`，绘制期强制：
  `depth/zwrite=false, cull=0, blend=0`、`flags &= 4`（清 706/alpha test/
  specular/opaque/discard bits，保留 Perspective bit2）、alpha test 关闭、
  clamp 采样（use_repeat=false）、point=false；对应 retail `0x10029270` 在
  绘制前强制 wrap=0/depth off/zwrite off/cull 0/blend off/alpha test off/
  state706 off/specular off，绘制后恢复。
- `gpu.rs::present_cpu_surface`：
  - 若窗口最小化（`win32::window_iconic`，`IsIconic`）直接跳过（retail
    `0x10034F40` 门控）；
  - 若 `gpu.frame_active`，先调用 `gpu.present()` 完成并呈现在帧（retail
    `0x10029270` 的 `0x100370C0` 语义）；
  - 改用 `ThrashDriver::begin_frame/end_frame` 包装（同步 overlay 状态）；
  - 绘制调用 `renderer_mut().draw_movie(...)`；
  - 删除 Fix-166 的临时 `gpu.movie_canvas=true` 置位与 `[DISPLAY][FRONTEND_MOVIE_CANVAS]`
    日志条件（retail B34 恒 0、日志不可达）。
- `movie_canvas_rect` 改为 retail 逻辑映射 `(0,0,min(640,mode_w),min(480,mode_h))`：
  逻辑 (0,0)-(640,480) 画 quad，按普通 `0x1003B640`/`0x10028D50` NDC 映射；
  640×480 逻辑模式下铺满逻辑视口。单测更新为五种逻辑尺寸的映射断言。
- `win32.rs` 新增 `IsIconic` 声明与 `window_iconic(hwnd)`。

### 3.84.3 残余（如实登记）

- 不复刻 THRASH texture handle -3840 的对象生命周期/纹理表、状态保存恢复栈、
  `0x1003B640`/`0x1003D590` 提交链与 `0x100337D0`/`0x100346D0` 重绑；我方
  直接 renderer 上传且 `update_texture` 只更新 level 0（mip 链不重建）。游戏
  从不引用 -3840，默认 1:1/放大只采 LOD0；缩小场景有理论差异。
- `present_cpu_surface` 直接 `renderer_mut()` 路径不经过 `gpu::ensure_frame`
  的 gamma/7C3D58 透视/HWND/客户端尺寸/readrect/load-phase 处理；观测影片路径
  gamma=1、无窗口变化，未观察到差异。
- 我方 `present_movie` 仅对零售现有 320×240 fmt 1..3 数据证明等价；游戏
  `0x555C10` 的 a6=4/5/6 返回 -1，a6=0 的 tiled 分支因 0x4E8117 补丁强制
  `0x81EB44=0` 不可达。若未来出现其它源格式/来源，需按 retail 读取
  `0x5C4490` CPU surface（640×480/pitch 1280/RGB565）与 `byte_5C448C` 深度
  判定，或按 `0x8C1970/74` 偏移与裁剪语义扩展。
- F61 默认路径结论：影片逻辑模式 640×480（前端由 `0x5043F0→0x505090→0x55C4B0→
  0x573DE0` 先 setvideomode 21 640×480×16+lockwindow，再 0x50444B
  setvideomode 640×480×32），B34=0 与 4:3 分支不可达。

#### Fix-170 MAD 绘制状态隔离、在帧完成、逻辑几何与最小化门控

见上。

## 3.85 Batch 184：Fix-167/170 二次复核修正（2026-12-17）

agent-1 对 Fix-167/170 的只读复核确认了 maptext 栈链、层缓存/顺序、
overlay_fallback 条件、map offsets 表等主体一致，并发现以下问题，已修正：

1. **depthless pipeline key 未命中**（P1）：
   - `create_pipelines` 对 `depth=false` 只注册 `zfunc=0`，而 `draw_movie` 和
     `draw_range(ui=true)` 使用 `zfunc=3`，导致查表失败回退到 depth+blend
     pipeline，影片绘制状态隔离实际未生效；
   - `Renderer::draw_range` 现在对 `!depth` 的 `base_key` 归一化 `zfunc=0`，
     `ui=true` 与 `draw_movie` 也用 `zfunc=0`。depthless 渲染真正走无深度/
     无混合（movie 为 blend 0）的 pipeline。
2. **`0x10038820` 网格线层与线宽**（P1，依据 `0x10038b86..0x10038e50` 汇编）：
   - `line_mesh_38820` 的 30% 背景标志（`used_box_8190`）决定层：背景网格写
     box8190 → layer1，否则 layer2（1→2 走清缓存）；
   - 网格线宽使用 `0x10037F80(0x4DE8DF)` = `scale_h` 而不是固定 1.0；
   - `gpu.rs` 网格分支已按此修正。
3. **`movie_canvas_rect` 固定 640×480**（P2）：`0x10029270` 的 quad 是静态 CPU
   surface 尺寸 640×480（0x1008C5D0/D4），不按逻辑模式截断；函数改为固定
   `(0,0,640,480)`，单测同步更新（640×480 逻辑模式下与 `mode` 无关）。
4. **fallback 缩放 f64 精度**（P2）：`overlay_fallback_3b640` 的中心/缩放改用
   f64 后写回 f32，与 `0x1003B640` 的 double 运算一致。
5. **native cursor 有效性**（P2）：新增 `NATIVE_VALID`（对应
   `byte_11095A9D`），仅在坐标落入 `[-64, canvas+64]` 时置位；无效采样返回/
   保留上次有效坐标；`OverlayGate.cursor_valid` 改用该有效标志。
6. **HUD_REQUEST 离开 race 清零**（P2）：`pre_context_observe` 在
   `!race_mouse_mapping() && !had_stretch` 分支也清 `HUD_REQUEST`，对应
   `0x10005E30` 在 race 标志为 0 时清 `byte_11095B24`。
7. **trifan `0x457ED7 && count<=5` 失败回退**（P2）：仅当全量 `0x3ABD0`
   （`overlay_3abd0`）成功时才直接画 fan；失败时回落到逐三角 `0x3ABD0` 路径
   （`overlay_tri_vertices` 改为返回 bool），对应 `0x1003D310` 的失败分支。

验证：`cargo test -p nfs4-gfx --lib` 14 passed；driver host tests 通过。

#### Fix-171 depthless pipeline key、0x38820 网格层/线宽、movie 640x480、fallback f64、cursor validity、HUD clear、trifan 回退

见上。

## 3.86 Batch 185：pose snapshot/early refresh/module 快照与 rebase 精确化（2026-12-17）

### 3.86.1 Fix-172（agent-2 第二轮）

`pose_runtime.rs` 新实现：

- **`0x1000B910`/`0x1000C000` 2144B `unk_1008F920` 快照**：新增 `#[repr(C)]`
  `Snapshot920` 精确布局（history 2112 + module object + timestamp lo/hi +
  history type 模板 -1 + aux value/offset + valid/aux_valid/source_from_field8）。
  `build_snapshot_920`/`refresh_snapshot_920` 按 `sub_1000B880` mode<=1、
  `camera_tracking_385e==0`、tracking_installed、global initialized/ready、
  pose_count 2..8、type 非 19/23、cache 条件构建；key 取 field4/field8/source_ptr，
  校验 module slot object/count/时间戳与 aux offset（类型 8/14/18→obj+200,
  16/17→obj+336）。`try_restore_snapshot_920` 按 0x1000C000 全部匹配条件、
  delta = snapshot T + slot T - saved_ts、`delta>0 && delta<ts &&
  ts-delta<=freq/16`，复制 history、`shift_history_raw(delta)`、清 cache、
  `render_t0=T[count-2]`、`render_t1=qword_986c8=delta`、stage=3、
  instance_count=0、camera_tracking_385e=false、104B cache 模板复位。
  接入点：da90_core 前 try_restore；pause camera full-reset 与 pre-context
  type23 分支 refresh。
- **`0x1000B150`/`B540`/`B690` 相干相机平滑/时间戳**：实现 `B150State`
  双指数平滑（偏差限幅、状态过期复位）、`b540_apply`（E6/98284 门控、
  lane/mode 变化清 24B state、`0x10001540` 16B state 生成）与 `b690`
  （type23 pause cache 匹配时对 filter_state 调 b150_update(rate=4)，
  否则清 cache 走 b540）；on_pre_context 按 byte_110B385F 使用。
- **`0x1000C5D0`** 精确化：清 `word_110CF2EC`（含 high）、`byte_10094488=0`、
  `byte_110B3884=0`；仅当最后一个 instance 的 initialized/ready 为 0 时清
  instance_count。
- **`0x1000C5D0` 相关 + `0x10013560` early refresh**：`early_refresh_13560`
  接入 `on_post_context_inner`；实现门控、slot/primary/secondary、type19 link、
  snapshot 匹配/模板重建（`0x10013080` 调用保留 no-op）、context+8 有限检查
  与 mode==1 基向量取反、插入环、`query_pose_window(visual_ts, tick)`、
  `0x10012030` 96B 写回与 mode0 slot 缓存、104B cache 更新
  （valid/obj/type=19/timestamp/prev_slot/value/count/transition/alpha/pose）。
  成功时通过 `early_refresh_handled=true` 走 `pose::post_context` early 分支
  并返回 true。
- **`0x1000CF10` module 3448B 快照**：Runtime 新增
  `module_snapshots: Vec<[u8;3448]>`（16 项）与 module code 字段；
  `cf10_apply_slot` 处理 obj+1136 code（>0x20 跳过）、code 去重/增大时重置
  snapshot_920 模板、0x10009820 源 pose 校验、清 slot 环、写 pose_x/pose_y、
  0x10009A20 pair 到 +260..+272/+284、`insert_ring_pose`、`append_v2`、
  清零 module snapshot、global field4/field8 命中时清全局 history/instances/
  transition/qword_986c8/render_t0/t1/cache 模板/4 个 SnapshotEntry。
- **`0x1000A320` rebase 精确化**：global+snapshots 按 `ts - freq/64`，
  instances 按全局 delta 平移 T/T1/metadata 与 render_t0/t1/qword_986c8，
  module slots 按 `ts - freq/32` 并平移 T2；64/1024/600 项表残余未平移。
- 新增 5 个 host 单测（b150/b540/b690、Snapshot920、c5d0、cf10 module
  snapshot、a320 rebase）。

验证：driver lib host 71 passed / i686 80 passed；gfx lib 14 passed。

### 3.86.2 残余（本轮之后）

- `0x10013080`（early refresh 后 module 重建）未移植（调用点 no-op）；
- `0x10015C50`/`0x10016290`（3448B module snapshot 生产者与 0x100153A0）未移植，
  目前仅在 CF10 清零；
- `0x10016BF0`/`0x10016670` 车辆历史表及其 0x1000A320 平移（agent-4 正在
  新增 `pose_vehicle.rs` 实现）；
- `0x10003CF0`/`0x100026B0`/`0x10002500` 遥测；
- `0x10012640` 车辆朝向重建、`0x10011130`/`0x10010790`/`0x10010E00`
  类型专用插值/外推（仍由 sample_11cb0 通用主环插值近似）；
- `0x10018760`/`0x10018990` native refresh（最终配置关闭）；
- `0x1000DA90` module 表克隆为基本实现（unk_110A5180 只由 CF10/15C50/16290/09BD0
  引用，本轮 CF10 已接）；
- `0x100648D0` 指数用 f64 exp（同数学函数）。

#### Fix-172 pose Snapshot920/0x1000B910/C000、B150/B540/B690/C5D0、0x10013560、module 3448B 快照、0x1000A320 rebase

见上。

## 3.87 Batch 186：pose_vehicle 模块与车辆插值/朝向接入（2026-12-17）

### 3.87.1 Fix-173（agent-4 新模块 + 集成）

新增 `crates/nfs4-thrash-driver/src/pose_vehicle.rs`（约 1655 行）并接入
`pose_runtime`：

- **车辆表维护**：
  - `0x10016BF0`：1024×48 缓存表与游戏 VA `0x8AE388` 的 64×52 源表
    （52B/项，active +0x28，内容 0..24，比较前 20B）、64×32 mirror
    （内容 24B + stamp）、时间戳维护；
  - `0x10016670`：游戏 VA `0x87F76C` 的 600×128 源表（active +0、pos +12、
    key +124）与 600×184 历史表（object +0/start +8/count +16/stamps +24/
    positions +88，8 槽）；
  - 内部 `Mutex<VehicleTables>`；x86 Windows 经 guarded `GetModuleHandleW`
    读游戏表，host/测试用内部副本；`reset()` 归零，`on_sim_tick(ts,
    vehicle_local_interpolation, frequency)` 更新。byte_110990FF 门折叠进
    `vehicle_local_interpolation`（与 0x1001B4A0 同步置 1）。
- **纯插值函数**：
  - `interpolate_11130`（0x10011130：types 1/2/7/24，module 主环区间映射、
    B 环正交/F 行列式阈值 0.002/0.99..1.01、cofactor 逆变换、type7/24 C 环、
    type24 alpha 取 module 主环 alpha、module `query_pose_window(target+tick,
    tick)`）；
  - `interpolate_10790`（0x10010790：type 4/6，module 主环端点映射 + V2
    位置叠加、freq/32 容差）；
  - `extrapolate_10e00`（0x10010E00：type 3..6，target < history first，sample0
    优先 poses_b[0]/module、sample1 在 target 采样，仅改 position）；
  - `reconstruct_orientation_12640`（0x10012640：type23 用 effective_pos、
    其他用 `target-tick` module 查询；scalar2 角度 `(hi-lo)%1*alpha+lo`，
    `|delta.y|<=0.99` → up=(0,1,0) 否则 pose basis row1；角度常数
    `0x401921FB2C756DAF`；sin/cos 用 f64；仅改 basis）。
- **接入**：
  - `lib.rs` 声明 `pub mod pose_vehicle;`；
  - `pose_runtime::init`/`reset_all`/`reset_state_locked` 调 `reset()`；
  - `on_sim_tick` 在 0x1000CF10/DA90/C620 之后调用
    `pose_vehicle::on_sim_tick(ts, vehicle_local_interpolation, frequency)`；
  - `sample_11cb0` 接入 0x10011130/0x10010790/0x10010E00，按 retail 顺序：
    count==1 先 0x11130 失败则 poses_a[0]+0x10E00 并 alpha=1.0；count>1 先
    11130 再 10790，失败走 generic `locate_interval` + 0xFD60，at_end→末项
    alpha=1.0，at_start→0x10E00；module 由 `history.field4 == module.object`
    查找（0x1000B780 语义）；
  - `on_post_context_inner` 在 apply_v1_offset 后调用
    `reconstruct_orientation_12640`（target_ts = visual_ts，retail 0x14210 的
    qword_110B3878），module 由 selected.field4 查 module_slots。
- 验证：driver lib host 84 passed / i686 93 passed；gfx lib 14 passed；
  i686 构建、64/32 host 冒烟、函数附录 pending=0。

### 3.87.2 残余（更新）

- 1024×48 表写入者 `0x10016D90` 未移植（表初始为空，仅维护时间戳；未暴露额外
  写入 API）；
- `0x1000A320` rebase 尚未平移 64×52/1024×48/600×184 表时间戳；
- `0x1000C000`/早前 fix 的残余中：`0x10013080` module 重建、
  `0x10015C50`/`0x10016290` module 3448B 生产者、遥测
  `0x10003CF0`/`0x100026B0`/`0x10002500`、`0x10018760`/`0x10018990` native
  refresh（配置关闭）；
- `0x10011130/10790/10E00/12640` 中 sin/cos 用 f64（零售 CRT 表极小 ULP 差）；
- module history 选择以 `history.field4 == module.object` 等价 0x1000B780；
  scalar2 数据填充依赖既有 CF10/DA90 路径。
- **车辆局部插值钩子链尚未安装**（UncappedFPS=1 下 retail 0x1001B4A0 在
  byte_110A5147!=0 时安装）：`0x50DFAB→0x10017960`、
  `0x50CC5C→0x100163D0`、`0x50CDC8→0x100163F0`、`0x50EC5E→0x100173D0`、
  `0x521E39→0x10017280`、`0x521ADF→0x100172A0`、`0x4D19EF→0x10016160`；
  以及配套的 `0x10015C50`/`0x10016290`（module 3448B 快照生产者）、
  `0x10016D90`（1024×48 车辆缓存写入者）、`0x10013080`（early refresh 后
  module 重建）。这些函数已由 pose_vehicle 的插值/朝向与 pose_runtime 的
  表状态部分覆盖，但游戏调用点钩子本身尚未安装，是 UncappedFPS=1 的下一批
  主要残余。

#### Fix-173 pose_vehicle：0x10016BF0/0x10016670、0x10011130/10790/10E00/12640 及集成

见上。

### 3.87.3 残余可达性最终核对（遥测/native refresh）

- `0x10003CF0`：入口 `if (a1>0 && (byte_110B3916 != 0 || byte_110990FE != 0) &&
  sub_10003410() != 0)`；最终配置 `byte_110B3916`（FPSTelemetry）与
  `byte_110990FE`（LoopPacingTelemetry）均被强制清 0 → no-op。
- `0x100026B0`：入口 `if (byte_1103916 != 0 && ...)` → no-op。
- `0x10002500` → `0x10001FB0(2,0,a1)`：入口 `if (byte_1109913C != 0 && a3 > 0)`
  ；`byte_1109913C`（ReplayTimingTelemetry）被强制清 0 → no-op。
- `0x10018760`/`0x10018990` native refresh：调用路径受 `byte_110A5144`
  （CameraNativeRefresh，最终 0）门控 → 不可达。
- `0x100648D0` 指数函数：用 Rust `f64::exp`（与 retail CRT 数学函数相同，
  仅可能 ULP 级差异）；`0x10064710`/`0x10065700` sin/cos 用 Rust f64 实现，
  同理。
- 仍待实现的主要残余：车辆局部插值钩子链（0x50DFAB 等 7 站点）及配套
  `0x10015C50`/`0x10016290`/`0x10016D90`/`0x10013080` 等（agent-4 Round 3）。

## 3.88 Batch 187：车辆局部插值钩子链安装（Fix-174，2026-12-17）

### 3.88.1 实现

- 新增 `crates/nfs4-thrash-driver/src/vehicle_hooks.rs`（947 行）：7 个站点
  安装与 x86 naked wrapper（pushfd/pushad 保存、调 Rust 回调、恢复后模拟原
  指令并跳 continuation）：
  | 站点 | 原字节 | 钩子 | wrapper 模拟 / 续接 |
  |---|---|---|---|
  | 0x50DFAB | `8D 9D CE FE FF FF` | 6B `E9 rel32 90` → 0x10017960 | 0x177E0(ebp); `lea ebx,[ebp-0x132]`; jmp 0x50DFB1 |
  | 0x50CC5C | `8B 4D EC 83 C1 38` | 6B → 0x100163D0 | 0x16180(ebp); `mov ecx,[ebp-0x14]; add ecx,0x38`; jmp 0x50CC62 |
  | 0x50CDC2 | `81 C2 3C 09 00 00` | 6B → 0x100163F0 | `add edx,0x93C`; 0x16290(ebp); 非零写 saved EDX; jmp 0x50CDC8 |
  | 0x50EC5E | `E8 7D AF FF FF` | 5B `E8 rel32` → 0x100173D0 | 0x172C0(eax,edx); 写 saved EAX; jmp 0x509BE0（原被调） |
  | 0x521E39 | `8B 45 FC 8B 50 0C` | 6B → 0x10017280 | 0x16D90(ebp); `mov eax,[ebp-4]; mov edx,[eax+0xc]`; jmp 0x521E3F |
  | 0x521ADF | `8B 45 0C 8B 4D 08` | 6B → 0x100172A0 | 0x171D0(ebp); `mov eax,[ebp+0xC]; mov ecx,[ebp+8]`; jmp 0x521AE5 |
  | 0x4D19EF | `8B 45 66 8D 5D F6` | 6B → 0x10016160 | 0x16030(ebp); `mov eax,[ebp+0x66]; lea ebx,[ebp-0xA]`; jmp 0x4D19F5 |
  - 原字节校验、rel32 范围校验、写入后 FlushInstructionCache；写入失败回滚
    已写站点，失败/门关闭时清 vehicle 标志并 `pose_runtime::reset_all()`
    （模拟 0x10009BD0）；
  - `install_hooks()`/`enabled()`；host/非 x86 返回 false。
- 配套 helper（分布在 `vehicle_hooks.rs`、`pose_vehicle.rs`、`pose_runtime.rs`）：
  - `0x10015BE0` 门（vehicle && simulation && central && visual_ts>0 &&
    cache_valid && `cache_transition`(byte_100944AC) && cache_type!=23 &&
    cache_timestamp==visual_ts）；
  - `0x10015C50`（按 object 查 module slot、module 主环
    query_pose_window(visual_ts, tick)、0x10009820 源姿态、0x100153A0 变换、
    c_valid[lo/hi]/poses_c/poses_a、0x1000FB40 正交化、写 module 3448B 快照）；
  - `0x10016180`/`0x10016290`/`0x100172C0`/`0x100177E0`/`0x10016030` 的帧
    偏移读写；
  - `0x10016D90`（1024×48 缓存写入/同 key 清除/环形游标/
    `[ebp+12]==0x539D44` 等校验/复制 64×32 mirror 时间戳）；
  - `0x10016F20`（扫描 1024×48、按 alpha 更新游戏 0x867520 表、闭包注入
    guarded 游戏内存访问）；
  - `0x1000A320` rebase 扩展：`pose_vehicle::on_rebase(timestamp, frequency,
    Some(module_last))` 平移 64×32 mirror、1024×48 A/B、600×184 start/count
    时间戳（在 module rings 移动前捕获旧 last timestamp）。
- `lib.rs` 声明 `pub mod vehicle_hooks;`，在 UncappedFPS 分支 camera tracking
  安装后调用 `vehicle_hooks::install_hooks()`；失败时由 install_hooks 清
  vehicle flag。
- 验证：driver lib host **93 passed** / i686 **102 passed**；gfx **14 passed**；
  i686 构建、64/32 host 冒烟、函数附录 pending=0。

### 3.88.2 残余（更新）

- `0x10017400`/`0x10017620`/`0x100176C0`/`0x10017700` 未移植：这是
  `0x1001B220` 在 UncappedFPS=1 下安装的 headlight render pose 7 字节钩子
  （站点 0x432FE0，经 0x10001220 写 `E9 rel32` + 0x176C0 wrapper；调用链
  `0x100176C0→0x10017620→0x10017400` 使用 module 3448B 快照 3308/3444
  字段与游戏 0x4F02B0 通知 0x10017700）。属剩余的主要 vehicle 链；默认
  UncappedFPS=0 不可达；
- `0x10017700`（`JUMPOUT(0x4F02B0)`）通知未调用；
- `0x10013080`（early refresh 后 module 重建）仍未移植；
- telemetry 计数（`byte_110A516C`/`byte_110B3916` 等）未更新（默认 flag 0；
  仅 `THRASH_FRAME_HASH_LOG` 时零售更新 `NFS4_GetFrameProbeStats` 统计）；
- `0x10016670` 的 `byte_110990FF` 门折叠进 vehicle flag；`module_snapshot_pointer`
  仅在同一 hook 调用内使用（Vec 不扩容，reset 后失效）。

#### Fix-174 车辆局部插值 7 站点钩子链、0x10015C50/10016D90/10016F20 等 helper 与 0x1000A320 表平移

见上。

## 3.89 Batch 188：0x10013080 module 重建与 0x1001B220 headlight 链（2026-12-17）

### 3.89.1 Fix-175（0x10013080，agent-2）

- 按 `10013080_sub_10013080.c` 实现 `rebuild_history_from_instance_13080(dest,
  rt, timestamp)`：
  - 门控 `dest.pose_count==0`、instance_count 1..8、末 instance
    initialized/ready/pose_count 1..8、pose_type 非 19/23、最后时间戳 <
    timestamp 且 timestamp-last <= frequency/32；
  - 只重放最后最多 6 项（`start = count>6 ? count-6 : 0`）；每项
    `dt=tick_interval`、`sample_11cb0(..., T[i]+dt, selected=true)`、
    `apply_v1_offset(T[i])`、`reconstruct_orientation_12640(T[i]+dt2,
    module=find_module_history_by_object(history.field8))`、时间戳合法后
    `insert_ring_pose` 写入目标 history；
  - 在 `0x10013560` snapshot 重置路径替换 no-op 调用（设置 snapshot 字段后、
    LABEL_54 前）。
- 新增 3 个 host 单测；host 96 / i686 105（当轮）。

### 3.89.2 Fix-176（0x1001B220 headlight 链，agent-4）

- `vehicle_hooks.rs` 新增 headlight 链：
  - `0x1001B220`：一次性门（失败清门标志以便重试）、`0x1001B170` FNV-1a
    哈希校验（0x44E620 起 0x7DB 字节、初值 0x811C9DC5、素数 0x01000193、
    目标 0xA70CE258）、校验 0x432FE0 七字节 `57 55 89 E5 83 EC 70`、
    VirtualAlloc(0x10) trampoline（7 原字节 + `E9 rel32` 跳回 0x432FE7）、
    站点写 `E9 rel32 90 90` 到 `0x100176C0`、`dword_110CF304` 存 trampoline；
    失败清门/释放/回滚；
  - `0x100176C0` i686 naked wrapper：pushfd/pushad、fxsave/fninit/fldcw、
    调 `0x10017620(eax,edx)`、fxrstor、恢复寄存器/flags、`jmp
    [HEADLIGHT_TRAMPOLINE]`（retail 同为 jmp）；
  - `0x10017620`（a2>0 && 0x10015BE0 → 0x10017400(a1, MEMORY[0x828FE8],
    MEMORY[0x7C3D4C])）、`0x10017400`（门控、module snapshot 3448B 的
    3308/3444 缓存字段、a1[265]/+0x58 校验、memcpy 到 snapshot+568、module
    pose 字段复制、调游戏 0x44E620、24 float 有限检查、写回缓存并返回
    snapshot+2092）；
  - `0x10017700`/`0x10017710`：snapshot+64/68/72 与当前 3-float 差值有限非零
    时调用游戏 0x4F02B0（guarded，EAX=ECX=delta 指针）；
  - `install_headlight_hooks()`/`headlight_enabled()`；`lib.rs` 在 vehicle
    hooks 安装成功后调用 `install_headlight_hooks()`。
- 新增 6 个 host 单测（FNV、站点/trampoline/rel32、门状态失败回滚/重试、
  17400 门控/缓存、module pose 字段/24 float 检查、notify diff）。
- 验证：driver host **102 passed** / i686 **111 passed**；gfx 14 passed；
  i686 构建、64/32 host 冒烟、函数附录 pending=0。

### 3.89.3 残余（更新）

- **车轮/轮胎喷雾钩子链（tire-spray）尚未实现**：`0x1001B4A0` 在
  byte_110A5147!=0 时还安装 3 个站点（`0x527852` 5B call → 0x10016B80、
  `0x528592` 6B → 0x10016BA0、`0x529699` 6B → 0x10016BC0），对应
  `0x10016450`/`0x100164E0`/`0x100169B0` 与 `byte_110990FF=1`；我方
  `0x10016670` 的 byte_110990FF 门目前折叠进 vehicle flag。该链是剩余的主要
  UncappedFPS=1 车辆项（默认 UncappedFPS=0 不可达）；
- telemetry 计数未更新（默认 flag 0；仅 `THRASH_FRAME_HASH_LOG` 环境变量下
  影响 `NFS4_GetFrameProbeStats` 统计块）；
- `0x10017700`/`0x44E620` 通过本地 3448B/3-float 指针调用游戏函数，若游戏
  长期保存该指针可能失效（未运行验证）；
- `0x1000DA90` module 表基本更新仍为近似；`0x1000B910/C5D0/B690` 细节近似；
- 0x1003B640 CPU 40B 展开等架构替代、native refresh（配置关闭）、遥测
  `0x10003CF0/26B0/2500`（不可达/no-op）与 sin/cos f64 ULP 同前。

#### Fix-175 0x10013080 early refresh module 重建接入

见上。

#### Fix-176 0x1001B220 headlight render pose 链与 0x10017700/0x4F02B0 通知

见上。

## 3.90 Batch 189：tire-spray 3 站点钩子链与 byte_110990FF 独立门（Fix-177，2026-12-17）

### 3.90.1 实现（agent-4）

- `vehicle_hooks.rs`：
  - `install_tire_spray_hooks()`：校验 byte_110A5147 && byte_110990E6 门、3 站点
    原字节（0x527852 `E8 F9 FA FF FF`→0x527350；0x528592 `89 45 FC 8B 7D FC`
    →0x528598；0x529699 `8B 45 32 83 38 00`→0x52969F），写入
    `E8 rel32` / `E9 rel32 90` / `E9 rel32 90`；失败回滚并清 tire 门；成功置
    tire 门与 `pose_runtime::set_tire_spray_enabled(true)`（byte_110990FF=1）；
    失败不清 vehicle flag；`tire_spray_enabled()` 查询；
  - 3 个 i686 naked wrapper：
    - 0x10016B80：调用原 0x527350，pushfd/pushad/push eax/call 0x10016450/
      add 4/popad/popfd/ret；
    - 0x10016BA0：pushfd/pushad/push eax/push ebp/call 0x100164E0/add 8/
      popad/popfd/`mov [ebp-4],eax; mov edi,[ebp-4]`/jmp 0x528598；
    - 0x10016BC0：模拟 `mov eax,[ebp+0x32]; cmp [eax],0`，零分支直接 jmp
      0x52969F（保留 cmp flags），非零分支 pushfd/pushad/push ebp/call
      0x100169B0/add 4/mov [esp+0x1c],eax/popad/popfd/`test eax,eax; mov
      eax,[ebp+0x32]`/jmp 0x52969F；
  - helpers：`0x10016450`（EAX→0x87F76C 范围索引、清 table_600 条目）、
    `0x100164E0`（门/[ebp-0x1c..-0x14]/VA 校验、清 184B 并写首 dword）、
    `0x100169B0`（`**([ebp+0x32])`、tire/vehicle/sim/0x10015BE0 门、table_600
    对象/时间戳区间插值 3 float 写 [ebp-0x12]）。
- `pose_runtime`：新增 `set_tire_spray_enabled`/`tire_spray_enabled` 独立状态
  （byte_110990FF，reset 保留）；`on_sim_tick` 把 tire 门传给 pose_vehicle。
- `pose_vehicle`：`on_sim_tick(timestamp, vehicle_local_interpolation,
  tire_spray_enabled, frequency)`；0x10016670 仅在 vehicle && tire 门时执行
  （0x10016BF0 仍只受 vehicle 门控）；新增 table_600 VA 映射/清除/重置/采样
  helper。
- `lib.rs`：vehicle hooks 成功后依次调用 `install_tire_spray_hooks()`（并
  `set_tire_spray_enabled(tire_ok)`）与 `install_headlight_hooks()`。
- 新增 host 单测覆盖站点字节/rel32/目标、0x100164E0、0x100169B0、
  TireGateState 回滚、table_600 映射、pose_vehicle 门控、pose_runtime
  setter/reset 等。
- 验证：driver host **109 passed** / i686 **118 passed**；gfx 14 passed；
  i686 构建、64/32 host 冒烟、函数附录 pending=0。

### 3.90.2 残余

- 安装失败时清 TIRE_ATTEMPTED 允许重试（retail byte_1009579C 一次性，只置 1
  不清），仅多次调用安装接口时可见；
- `0x10016450/164E0/169B0` 对本地 table_600 与模块快照状态直接操作，若游戏
  长期保存传入指针需实机验证；
- telemetry 计数（byte_110A516C / NFS4_GetFrameProbeStats 统计块）正在 Round 6
  实现（agent-2）；
- 0x1000DA90 module 表基本更新仍为近似；sin/cos、exp 用 f64（数学等价，ULP 级）；
- 遥测 0x10003CF0/26B0/2500、native refresh 仍为最终配置不可达/no-op（见 §3.87.3）；
- CPU 40B 展开、MAD 直传等既有架构替代说明保持不变。

#### Fix-177 tire-spray 3 站点钩子链（0x527852/0x528592/0x529699）与 byte_110990FF 独立门

见上。

## 3.91 Batch 190：THRASH_FRAME_HASH_LOG 帧探针统计（Fix-178，2026-12-17）

### 3.91.1 实现（agent-2 + lead 接线）

- `pose_runtime.rs`：
  - Runtime 新增 `frame_probe_enabled`（byte_110A516C）、`frame_probe_count`
    （qword_11098468）、`w70/w80/w90/wa0: [u64;2]`（xmmword_11098470/80/90/A0）、
    `pose_hash: [u32;23]`（xmmword_110B3918 前 92 字节）、`pose_hash_valid`
    （byte_11098330）；
  - 按 `0x10009BD0` 核对：这些全局不被该 reset 清除；`Runtime::default` 初始
    零态，init/reset_all/reset_state_locked 保留已启用状态与计数；
  - 计数更新点（全部仅在 `frame_probe_enabled()` 时递增）：
    - `0x1000DA90`：active camera/central pose 解析成功 → `frame_probe_count+=1`；
    - `0x10018DA0`：central 分支入口 `w70[0]+=1`；cache 命中/0x11CB0 成功
      (LABEL_67) `w70[1]+=1`，alpha∈(0.0001,0.9999) 时 `w80[0]+=1`；LABEL_95
      fallback/cache-AD 时 `w80[1]+=1`；顺带修正 cache AC=0/AD=1 仍置 ready 与
      LABEL_94 不置 ready 的行为；
    - `0x10013560`/`0x10014210`：写回 96B 后 mode!=0 → `w90[1]+=1`；mode==0 →
      `w90[0]+=1`，比较前 23 个 f32（92 字节）变化则 `wa0[0]+=1`，随后保存前
      23 f32 并置 valid；
    - `0x100177E0`（vehicle_hooks hook_177e0 成功）→ `wa0[1]+=1`；
  - 公共 API：`set_frame_probe_enabled`、`frame_probe_enabled`、
    `frame_probe_snapshot() -> FrameProbeSnapshot`（enabled/count/w70/w80/w90/wa0）、
    内部 `frame_probe_note_177e0()`。
- `lib.rs`：
  - `about()` 按 retail `0x1001B4A0` line 579 读取 `THRASH_FRAME_HASH_LOG` 并设置
    `frame_probe_enabled`（每次 about 调用，不受 CONFIGURED 一次性限制）；
  - `NFS4_GetFrameProbeStats` 改为使用 `frame_probe_snapshot()`：enabled 为假
    返回 0；否则写 80B：u32[0]=2、u32[1]=flags（最终配置下 4 位全等
    UncappedFPS → 0 或 0xF）、qword@8=count、+0x10/+0x20/+0x30/+0x40 =
    w70/w80/w90/wa0 四对 u64；
  - host 冒烟测试在设置环境变量后调用 about() 再查询导出（模拟零售启动时
    读取 env）。
- 新增 4 个 host 单测（pre-context 计数、da90 计数、写回哈希/模式/177E0、
  reset 保留）；验证：driver host **113 passed** / i686 **122 passed**；gfx
  **14 passed**；i686 构建、64/32 host 冒烟、函数附录 pending=0。

### 3.91.2 最终残余登记（非默认/等价/ULP 级）

1. **未运行游戏导致的验证边界**：Vulkan overlay/composite 实际呈现、HUD stage
   时序、map-text marker 命中率、map offsets 实际值、frame-probe 计数实机值、
   影片状态隔离后的观感、vehicle/headlight/tire-spray 钩子在实际帧中的寄存器
   语义等，仅做了静态/汇编/单测验证。本任务按约束未运行 nfs4.exe。
2. **架构等价项**（有证据）：
   - 0x1003B640 CPU 40B 展开 vs 我方 GPU 着色器展开（F35/F36 已对齐语义）；
   - MAD 直接 renderer 上传 vs 零售 THRASH texture -3840/状态栈（像素、
     canvas 几何等价，见 §3.84）；
   - 0x10029270 fmt 3/5/6 与 pitch 分支在零售静态描述符下不可达；
   - `update_texture` 仅更新 LOD0（mip 不重建；默认 1:1/放大只采 LOD0）。
3. **最终配置不可达/no-op**：
   - F81 三张 40B 摘要表（无生产者，[DIAG] 不在 allowlist）；
   - F90 present timing/pacing（requested/presentWaitRequested=0）；
   - F92/遥测 `0x10003CF0/0x100026B0/0x10002500/0x10001FB0`（flag 0）；
   - native refresh `0x10018760/0x10018990`（byte_110A5144=0）；
   - 0x1001A880 skip-render gate 统计（byte_110990FE=0，0x51C9B4 bypass 已实现）；
   - 0x100013B0/0x100013E0 已作为默认 Widescreen 可达功能在 maptext/drawquadmesh
     实现，不再列为不可达。
4. **数学等价（ULP 级）**：`0x100648D0` exp、`0x10064710/0x10065700` sin/cos 用
   Rust f64 实现（与零售 CRT 数学函数同函数，可能有 ULP 级差异）。
5. **内部小近似/风险**（非默认或仅多次调用/实机可见）：
   - `0x1000DA90` 的 0x661A88 module 表克隆实现较简（`update_module_table`）；
   - tire-spray 安装失败清 TIRE_ATTEMPTED 允许重试（retail byte_1009579C 一次性）；
   - `0x10017400`/`0x100177E0` 向游戏 0x44E620/0x4F02B0 传入本地栈/表指针，
     若游戏长期保存指针可能失效（未运行验证）；
   - 0x1000B910/C5D0/B690 的若干分支为保守近似；
   - frame-probe `pose_hash` 只保存 92 字节（比较仅前 92 字节，最后 4 字节不参与）。

#### Fix-178 THRASH_FRAME_HASH_LOG 帧探针统计计数器与 NFS4_GetFrameProbeStats 写回

见上。

## 3.92 Batch 191：蓝屏后驱动全量复核（Fix-179，2026-12-17 晚）

### 3.92.1 事故与证据

- 最新构建在默认配置（UncappedFPS=0、Widescreen=1、3840x2160、MSAA 8x、
  WindowMode=3）运行到前端主菜单后系统蓝屏/异常重启：`Kernel-Power 41`
  时间 12:30:57，无 `BugCheck 1001`、无 minidump（`C:\Windows\Minidump`
  为空），无停止码；用户确认蓝屏。
- 12:30:21 抓图（`build/game_test/captures/runA2_0007_123021.png`）显示
  “game setup” 菜单：3D 车体出现蓝白条纹、菜单列表文字缺失；启动影片
  （runA2_0003/0004）正常。日志（`logs/runA2.log`）在菜单渲染后截断，
  记录约 105000 次 draw quad/quadmesh/trifan、多个 `treset`、首个 draw 前
  `setstate 706 1`（state 706 = colour key）；`tupdaterect` 未出现（当前
  `THRASH_tupdaterect` 是返回 1 的兼容桩）。
- 14 月 17 日上午的首次用户模式崩溃（`abortmsg.txt`：Eip=0x7374656E，
  读 @0x00A3B000）经调试器复现与栈符号化定位到 `gpu::draw_trifan_caller`
  的 `memcpy`：`_THRASH_drawtrifan@8/drawtristrip@8/drawsprite@8` 三个
  2 参数裸包装器误用了 3 参数的 `[esp+0xC]` 偏移，导致 count/verts 互换；
  该问题在 Batch 190 之后已修复为 `[esp+8]`×2。修复后游戏能进入主菜单，
  但出现上述渲染异常与蓝屏。

### 3.92.2 Fix-179：复核发现并修复的问题

**P0 / 直接相关：**

1. **colour-key 着色器逻辑 AND 写成 OR**（`crates/nfs4-gfx/shaders/thrash.wgsl`）：
   零售 SPIR-V（`re/decompiled/vulkan/shader.frag.spvasm:203-242`）是
   `r<=eps && g<=eps && b<=eps` 才视为纯黑再与 `alpha<=0.001` OR；我方为
   三通道 OR，导致任何单通道接近 0 的像素被 discard。state 706 在默认
   菜单被游戏置 1（日志 1802 行），故车体纹理大量缺像素（蓝白条纹）、
   字体纹理（RGB 低、靠 alpha 调色）被整体丢弃（菜单文字缺失）。已改为
   `&&` 并重建 SPIR-V。此条足以解释菜单视觉异常。
2. **纹理 mip 上传布局回归**（`renderer.rs::record_upload_commands`）：
   `cmd_copy_buffer_to_image` 后缺少 mip0 的
   `TRANSFER_DST_OPTIMAL -> TRANSFER_SRC_OPTIMAL` 转换（旧实现有，refactor
   丢失）；mip≥1 在纹理复用时仍以 `UNDEFINED` 作为 oldLayout（旧内容是
   `SHADER_READ_ONLY`）；最终 all-levels barrier 声明 mip0 为 TRANSFER_SRC。
   导致每张 >64 纹理（车体、字体）采样到错误 layout/未定义 mip 内容，同时
   构成非法 Vulkan image layout 使用（可诱发驱动 device-lost/异常）。已补：
   copy 后 mip0 DST→SRC 转换；mip≥1 按 first_use 选择 `UNDEFINED` 或
   `SHADER_READ_ONLY`（含匹配的 src stage/access）；最终 all-levels 转换前
   所有层都在 TRANSFER_SRC。
3. **overlay 逐帧状态重置放在 `update_texture_rect` 而非 `begin_frame`**：
   该函数把 `render_pass_phase` 置 Closed 并 reset overlay_state；若游戏在
   主 render pass 打开期间调用 THRASH_tupdaterect，会留下未闭合 render pass
   就继续提交（非法 command buffer，足以造成 GPU hang/BSOD/校验错误），且
   每帧 overlay 层不再用 Clear 而变成 Load 上一帧。已从 update_texture_rect
   删除并移入 `begin_frame`（在开启 command buffer/render pass 之前）。
   （当前 `tupdaterect` 是桩，未在本轮日志触发，但属高危险代码。）
4. **纹理 free/reset 未结束正在录制的帧**：`Renderer::free_texture/
   reset_textures` 的 `device_wait_idle()` 只等待已提交队列，不处理当前正在
   录制的 main command buffer；若 `treset/tfree` 在帧中调用，销毁的图像/
   view/descriptor 仍被当前 cb 引用，提交即 UAF。已在 `gpu::treset/tfree`
   中若 `frame_active` 先 `gpu.present()` 完成并提交，再做资源释放。

**P1 / 稳健性与渲染：**

5. **freeze 快照纹理不在 ready_images**：`create_target_texture` 后
   `draw_range` 会因 `!ready_images.contains` 丢弃 load-card 背景；已在
   freeze blit 成功后 `ready_images.insert(dst)`。
6. **uniform `fog_depth` 偏移错位**：WGSL `Push` 中 `flags`(80) 后
   `fog_depth: vec2<f32>` 按 8 字节对齐位于 88/92；Rust 之前写 84/88，
   导致 near/far 错位、fog remap 失效。已改为 88/92（保留 84..88 零填充）。
7. **freeze/capture/readback 未检查 swapchain TRANSFER_SRC usage**：若
   surface 不支持 TRANSFER_SRC，仍把 swapchain image 转成 TRANSFER_SRC 并
   copy，属非法使用。已加 `swapchain_transfer_src` 门控（不支持时跳过）。
8. **update_texture_rect 屏障/边界**：SHADER_READ→TRANSFER_DST 改用
   FRAGMENT_SHADER/SHADER_READ → TRANSFER/TRANSFER_WRITE barrier；返回
   SHADER_READ 用 TRANSFER/TRANSFER_WRITE → FRAGMENT_SHADER/SHADER_READ；
   进入前 `device_wait_idle()` 防与在途采样竞争；`x+width`/`y+height`
   改 checked_add。
9. **depthless 管线 key 的 `ui=true` 分支硬编码 cull=0/blend=1**：
   `draw_range` 统一使用 `view_key`（保留 cull/blend，仅在 `!depth` 时
   zfunc=0），对应零售 0x100346D0 depthless 表仍按 cull/blend 选择。
   `draw()` 入口新增 index 越界校验（越界直接丢弃并限频告警），防止 GPU
   越界取顶点。
10. **gpu.rs 输入指针/数量防御**：
    - `read_vertices/read_indices` 增加 `VirtualQuery` 可读页校验、对齐、
      `MAX_VERTEX_READ/MAX_INDEX_READ` 上限、checked_mul；`indices_for_indexed`
      校验 `idx` 最大索引与实际读到的顶点数一致；
    - 所有 draw 入口增加 `MAX_DRAW_COUNT` 上限、checked_mul/checked_add，
      校验 raw/v 长度；sprite 对象增加 `readable_range(obj,32)`；
    - `tupdate` 按格式/调色板校验源数据与调色板可读范围；`talloc` 拒绝
      >8192 或 >16M 像素的畸形尺寸；
    - `scaled` 对 x/y/u/v 的 NaN/Inf 清零；`draw_line_vertices` 拒绝非有限
      端点/宽度；
    - `load_slide_stack` 用 TEB fs:[4]/fs:[8] 校验栈范围后再扫描。
11. **默认路径不必要读取与写入保护**：`on_post_context_inner` 在
    `!central_sampling_enabled && !context_ready` 时按零售提前返回，不再
    读 context/camera 指针；HUD `font_reflow` 的 FONT_X/FONT_Y/FONT_TABLE
    写入改用 VirtualProtect 包装；DInput 事件循环 `*inout` clamp 到 0x100。
12. **LOD 钩子 EFLAGS**（agent-1 复核）：`_thrash_lod_track_hook`/
    `_thrash_lod_car_hook` 的 `popfd; add esp,N` 会覆写刚恢复的 EFLAGS；
    已改为 `lea esp,[esp+N]`（与零售 0x1001AFA1/0x1001B08B 一致）。
13. **包装器健壮性**：`_THRASH_clearwindow@0` 改 naked `jmp`，保证 `[esp]`
    始终是游戏返回地址（debug 构建不再依赖 tail-call）；`_THRASH_drawlinestrip@12`
    兼容导出改为转发 count/verts 到 draw_linestrip 实现（原为返回 1 桩；
    nfs4.exe 只引用 @8，属兼容性修复）。

**未修复/残余（如实登记）：**

- `try_borrow_mut` 全量替换未做：若干 `GPU.with` 闭包仍用 `borrow_mut()`，
  在 `ensure_frame`/Win32 调用发生重入时可能 panic/死锁（本轮未观察到）；
- 缺零售 race UI viewport hook 0x5111DE→0x10019E50（F91 功能缺口，菜单
  不触发，race HUD 视口可能不同）；
- `THRASH_tupdaterect@36` 当前仍是返回 1 的桩（gpu 侧 update_texture_rect
  已存在但未接线；本轮日志未调用）；
- `tupdaterect` 修复后仍无法通过零售反编译证实 barrier/裁剪细节（未被使用）；
- 本地指针生命周期、0x1000DA90 module 表保守近似、sin/cos/exp f64 ULP、
  `0x100173...` 等前轮残余仍在；
- **蓝屏的内核级根因无法仅凭现有数据（无 dump/停止码）证明**：已确认的
  mip 非法 layout 用法是最可疑的 GPU 驱动触发点，但 3D 菜单异常的直接
  原因是 colour-key OR 逻辑（已修）。在用户明确同意前未再启动游戏，因此
  以上修复仅完成编译/单测层面的验证，尚未实机确认。

### 3.92.3 验证矩阵（本轮，未启动游戏）

- `cargo test -p nfs4-thrash-driver --lib`：**113 passed**
- `cargo test --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib`：**122 passed**
  （修复了 pose_runtime/pose_vehicle 测试共享全局状态竞态：共享 test mutex）
- `cargo test -p nfs4-gfx --lib`：**14 passed**
- `cargo build --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib`：通过
- i686 release DLL 重新构建（1,111,552 字节，22:40）并仅部署到
  `build/game_test/drivers/vulkan/vulkana.dll`，**未启动**；
- 64/32-bit host 冒烟通过；函数附录 `pending=0`（1525 函数）。
- 未运行 nfs4.exe/零售游戏进程；未生成新的实机截图/日志。

#### Fix-179 蓝屏后复核：colour-key AND、mip 布局、overlay 重置位置、纹理 UAF/输入边界/EFLAGS 等

见上。
