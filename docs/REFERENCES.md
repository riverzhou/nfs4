# 参考项目调研结论与采纳清单

用户要求逐一细看以下 8 个项目。每个项目都做了源码级调研，报告在
`docs/research/`（含 `file:line` 证据），本文件是汇总与“我们到底采纳了什么”。

| 项目 | 定位 | 许可 | 对我们的价值 |
|---|---|---|---|
| `D:\GitHub\ReNFS5` | NFS5 的 ARM64 Linux 移植（Open-Unleashed 引擎 + 手持层） | MIT（launcher/scripts）+ GPL 引擎 | 启动器导入/校验、自包含打包、无游戏数据策略 |
| `D:\GitHub\nfs-porsche-macos-arm64` | NFS5 的 Apple Silicon 原生移植（Metal/CoreAudio） | 见仓库 | “替换 API 边界而非重写引擎”的架构验证；macOS 打包/签名 |
| `D:\GitHub\NFS3` | NFS3 静态重编译原生移植（Win/PS3/Vita） | 见仓库 | 真正的 x86→C 静态重编译器；对 NFS4 的可行性实测；确定性框架 |
| `D:\GitHub\nfs-recompiled` | NFS2SE/NFS3HP 静态重编译（C++） | 见仓库 | 反例：逐指令 C++ 的问题；少量可取模式 |
| `D:\GitHub\AZHS` | NFS4 4.50 的 THRASH 渲染器/eacsnd 重实现 | MIT | **THRASH ABI 与状态机的权威参考** |
| `D:\GitHub\OpenNFS` | NFS1-5 资源加载 + 现代引擎 | GPL-2.0 | NFS4 车辆物理移植（188 个地址）、EA ADPCM 解码器 |
| `D:\GitHub\HighStakesRE` | NFS4 的 Godot 重制 + Blender 导入 | GPL-3.0 | 资产导出 schema（glTF extras）、赛道中心线/车道元数据设计 |
| `D:\GitHub\InitialD` | PS3→PC 静态重编译工程 | 见仓库 | IDA 无头流水线、诊断/文档/补丁纪律 |

> 许可提醒：本项目自身以 **GPL-3.0-or-later** 发布（见 `LICENSE`）；
> 下列 GPL 项目只用于**阅读格式与算法**，未复制代码。我们的实现全部重写，
> 且不链接这些项目的任何二进制或源码。

---

## 1. AZHS —— THRASH 的直接教科书

**关键事实**（`docs/research/repo-survey-nfs4.md`）：

- AZHS **不是**游戏逻辑重写：139 文件 / 41,612 行，核心是 7 个 THRASH 渲染 DLL
  重实现（DX6/7/8/软件）+ `eacsnd.dll` 替代 + 极少量 `nfs4.exe` 地址桩。
- `Source/AZX/RendererModule.Import.hxx` 给出全部 48 个 `_THRASH_*@N` 的函数类型；
  `Renderer.Basic.hxx` 给出 `RTLVX`（32 B）与 `RTLVX2`（40 B）；
  `RendererTexture` 的字段布局在 DX7 `Renderer.hxx`。
- 状态机常量在 `RendererModule.Basic.hxx`（核心 0..108、304/305、400..451、701..706，
  另有 `stage<<16` 形式）；初始状态表在 `Renderer.cxx::InitializeRendererModuleState`。
- `RVX` 在 AZHS 里只有前置声明（从未定义），实际布局即 `RTLVX`：
  `xyz, rhw, color, specular, uv`，共 32 字节 —— 与本项目 `nfs4_gfx::thrash::Rvx` 一致。
- `readrect/writerect` 是行循环，`lockwindow` 结构
  `{Data, Stride, Format, Width, Height, RECT}`；guard band 通过状态 63 查询。

**采纳（原版逆向的首要参考）**：

- AZHS 是原版渲染器/音频模块逆向的主要依据；后续状态语义（雾写 specular、平面着色、
  混合模式、纹理 stage）优先对照 AZHS 源码与 `vulkana.dll` 反编译，而不是自创。
- `docs/THRASH_API.md` 的 48 导出签名、状态枚举、纹理模型；
- `Rvx` 32 字节布局与 CPU 变换 + RHW 渲染路径；
- 下一阶段补齐 `clip/lockwindow/readrect/writerect/tupdate` 的语义。

## 2. OpenNFS —— NFS4 物理与音频的参考实现

**关键事实**：

- 本地 `OpenNFS/lib/LibOpenNFS` 是空 submodule，**没有**可用的 VIV/QFS/FSH 解析源码；
  资源解析必须自研（我们已完成）。
- `src/Physics/NFS4/` 是真正的宝藏：64 Hz 世界 tick、32 Hz 操控、48 Hz 车轮探测、
  188 个原版代码地址、x87 语义（`OriginalFloat.h` 的 FMA tie-break）、
  Watcom LCG（`NFS4Random.h`）、32 项路面抓地表、1.41 辅助抓地等常量。
- `src/Audio/MusicLoader` 有自包含 EA ADPCM 解码器（NFS4 音乐/音效）。
- `NFS4CarpAdapter.h` / `NFS4TrackAdapter.h` 暴露了它期望的数据形状。

**采纳（仅算法/格式，不用其引擎）**：

- OpenNFS 的游戏引擎被评估为不可用于本项目；只取 NFS4 物理/AI 的算法与常量作为参考。
- 物理与 AI 的移植蓝本（`docs/ARCHITECTURE.md` 的 `nfs4-sim` 计划）；
- EA ADPCM 解码算法（研究原型已验证 1,462 个槽位）；
- 通过 `docs/research/repo-survey-nfs4.md` 的地址交叉引用，确认本机
  `nfs4.exe`（SHA-256 `17a0f96c…b762980`）与 OpenNFS 研究的是同一二进制。

## 3. NFS3 —— 静态重编译路线（我们的“备选 oracle”）

**关键事实**：

- `tools/lifter` 约 3.1 kLOC Python：`analysis.py`（PE 重定位驱动的函数发现）、
  `emit.py`（每函数一个 C 文件，`void nfs3_<addr>(Cpu*)`）、`preserve.py`
  （寄存器保持 + `ret N` 证明）。
- 作者用它**实测了我们的 `nfs4.exe`**：无种子 7,347 函数、覆盖 96.8% `.code`、
  244 个跳转表、全部成功发射；不支持指令只有 `fsincos`(13) 与 `verr`(6)。
- 边界极窄：只有 THRASH 34 个入口、eacsnd 16 个入口、Win32 import 需要手写 HLE。
- 确定性框架：`NFS3_DET=1` 对 guest 内存、渲染命令流、音频流逐帧哈希，
  6,000 帧回归；1 ms run-token 调度器。

**采纳**：

- 作为**未来 oracle**：把原版 exe 重编译成可跑的参照，用同一份 Vulkan 驱动
  对比帧输出（不是当前主线；当前主线是资源复用 + 原生重写）。
- 若启动重编译路线，直接复用其“重定位驱动发现 + 活跃性分析 + 寄存器保持”思想，
  用 Rust 重写 lifter，并以 `re/ida/out/functions.json` 作为种子。
- **不采纳**：把生成的 C 代码或原版 exe 提交进仓库。

## 4. nfs-recompiled —— 反例与少量模式

**关键事实**：逐指令 C++、全局 `x86::CPU`、`memcpy` 式内存访问、`unordered_map`
派发、全局互斥 + 人工 yield 点；把 PE 段编进二进制、提交零售 exe 与 124 MB 生成码。

**采纳**：仅思想层面的 `stdcall` 参数包装、guest 内存中的 COM vtable 布局、
`switch(cpu.ip)` 处理计算跳转、`PROT_NONE` 守卫块。**不采纳**其代码与仓库卫生。

## 5. HighStakesRE —— 资产 schema（不是解析器）

**关键事实**：

- 仓库内**没有** NFS4 二进制解析代码；VIV/QFS/FSH/TRD 处理在外部 Blender 插件
  `speedtools` + `spt-pipeline`（`scripts/make_bundle.sh` 下载）。
- 它真正定义的是 **glTF `extras` 契约**：`SPT_track`、`SPT_object`、`SPT_uv_scroll`、
  `SPT_animation_images`、`hrz_*`/`cloud_*`；赛道中心线 + 车道元数据
  （`position`、朝向基、`forward_offset`、车道宽度/数量）；碰撞按 layer 分组。
- 车漆是**调色板重着色**（albedo alpha 段选颜色通道），不是自定义 shader。
- GPL-3.0：只读。

**采纳**：数据模型与导出 schema 思路（中心线/车道/对象层），用于未来的
`nfs4-tools` 导出器与 `nfs4-sim` 的 AI 数据；不复制代码。

## 6. ReNFS5 —— 启动器与打包模板

**关键事实**（`docs/research/repo-survey-tools.md`）：

- `launcher/install.c`：用 SHA-256 固定版本校验 + `NFS5_STRICT_VERSION` 容忍模式；
  `.nfs5-importing` fsync 标记防崩溃；fork worker + 原子状态文件 + worker 日志；
  `--verify/--import/--selftest/--screenshot/--autotest` 无头模式。
- 自研 ZIP/ISO9660/Joliet 解包（miniz + 2048/2352 扇区 + cue/mds），拒绝路径穿越。
- `package_engine.sh`：aarch64 ELF + `DT_NEEDED` 白名单、确定性 ZIP + SHA-256 +
  `BUILD.json`/`ENGINE-SOURCE.txt`；打包器校验禁止文件类型、manifest 大小。
- 引擎 submodule 为空，GLES/LAN 细节只能作文献参考。

**采纳**：未来 `nfs4-tools` 的导入/校验/无头自检设计；发布包的可复现构建与
“绝不打包游戏数据”的机械校验。

## 7. nfs-porsche-macos-arm64 —— macOS 架构验证

**关键事实**：

- 它**没有**静态重编译原版；而是在 API 边界替换：`GetProcAddress` 返回合成 thunk
  （`runtime/thrash.c`），在 guest 内存伪造驱动描述符；文件系统/图形/音频/输入
  全部原生（Metal + CoreAudio）。
- 启动器/Builder 负责导入用户游戏、打补丁、生成 `.app`、签名/公证；HiDPI 下
  以游戏分辨率渲染再合成放大；`runtime_fail` 打印寄存器/栈并退出。
- 文档记录了 macOS 版本、控制器、全屏、存档分离等细节。

**采纳**：

- 验证“拦在文件/API 边界、上层原生重写”的路线（与我们的 VFS/资产层一致）；
- macOS 打包/签名/ICD 选择的注意事项（与 `docs/PLATFORMS.md` 合并）；
- 诊断输出规范（失败要打印上下文而不是静默 segfault）。

## 8. InitialD —— IDA 无头与工程纪律

**关键事实**：

- 10 阶段流水线（ISO 解包 → EBOOT 解密 → PPU/SPU lift → 构建 → 补丁 → 运行），
  每阶段一个脚本 + 文档；大量 `patches/NNNN-*.patch`，每份必须写
  “现象 / 根因 / 证据 / 验证”。
- IDA 用法：`tools/ida_batch.py`、`ida_xrefs.py`、`ida_scan_imm.py` 都是
  “`idc.ARGV` 取参 → `auto_wait` → 做事 → `qexit`”；`ida_query.py` 复用
  idalib 会话批量查询（自动分析 2–3 分钟，不能每查询起一个进程）。
- **IDA MCP 插件在 `idat -A -S` 下不可用**（主线程被脚本占用），交互要用 GUI。
- `docs/DIAGNOSTICS.md` 由脚本从代码生成（554 个 env 开关/86 组），防止文档漂移。
- `AGENTS.md` 的结构：目标表、运行时基线、硬约束、工作流、完成定义。

**采纳**：

- `tools/ida/export_re.py` 的脚本契约与“复用 `.i64`、批量查询”策略；
- `AGENTS.md` 的结构与“完成定义”；
- 文档拆分：结论进 `docs/`，逐轮发现进 `docs/research/`，避免单文件膨胀；
- 补丁/决策记录：本仓库用 `docs/*.md` + git 历史，后续如改原版行为再引入编号补丁。

---

## 我们明确没有采纳的

- 把原版 exe、生成的反编译 C 代码或游戏数据提交到仓库（法律与体积双重问题）。
- 用 wgpu/vulkano 替换手写 Vulkan（与“最底层最直接”的要求冲突）。
- 在未验证格式语义时“先渲染再说”（所有格式结论都要有 EOF/全量校验证据）。
- 直接复制 GPL 代码到 MIT/Apache 工程。

## 调研报告索引

- [repo-survey-recomp.md](research/repo-survey-recomp.md) — NFS3 + nfs-recompiled
- [repo-survey-nfs4.md](research/repo-survey-nfs4.md) — AZHS + OpenNFS
- [repo-survey-tools.md](research/repo-survey-tools.md) — HighStakesRE + ReNFS5
- [repo-survey-platform.md](research/repo-survey-platform.md) — nfs-porsche-macos-arm64 + InitialD

## Open-Unleashed（NFS5/Porsche Unleashed 同引擎族，GPL-3.0）

`D:\GitHub\Open-Unleashed`（亦 clone 于 `build/open-unleashed`）。**只借鉴不抄代码**：

- `crates/nfs-formats/src/fedata.rs` — DialSpec（start_deg/deg_per_unit 每车表盘
  角度表）：支持我们"指针角度按车配置"的思路（demo_gear/角度表同源）。
- `crates/open-unleashed/src/hud/geometry.rs` — 4:3 锚定 HUD 矩形规则，与我们
  `hud_rect` 同思路（参考机位常量的对照实现）。
- `crates/open-unleashed/src/hud/race.rs` — 表盘脸 + 环叠加 + 指针角度表的绘制
  顺序（face→ring→needle→badge），与我们 R602 的层级一致。
- `car_model` 光照 pass 结构：方向光 + 环境 + 车专属 tint 的分层，与我们
  scene_lighting + car_fill + car_tint 同构。
