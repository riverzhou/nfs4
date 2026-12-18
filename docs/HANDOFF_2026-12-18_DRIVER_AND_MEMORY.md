# 交接总览：THRASH 驱动兼容 + 内存数据场景重建

> 日期：2026-12-18。给下一次会话/新同事。
>
> **先读：** [AGENTS.md](../AGENTS.md) → [README.md](../README.md) →
> 本文 → [MEMORY_REPLAY.md](MEMORY_REPLAY.md) →
> [KEYBOARD_AUTOMATION.md](KEYBOARD_AUTOMATION.md)。涉及驱动细节再看
> [DRIVER_AUDIT_STATUS.md](DRIVER_AUDIT_STATUS.md)、
> [VULKANA_SOURCE_REPORT.md](VULKANA_SOURCE_REPORT.md)、
> [THRASH_API.md](THRASH_API.md)。抓帧重放旧线看
> [FRAME_RECONSTRUCTION.md](FRAME_RECONSTRUCTION.md)。

## 0. 一句话结论

1. **显示驱动**：项目自己的 32/64 位 THRASH/Vulkan 实现已经不是草图。
   32 位 `vulkana.dll` 能加载原版 `nfs4.exe`，文件/导出 ABI、状态机、
   纹理上传、整帧呈现、overlay/HUD、widescreen 与一批游戏侧 hook 都已有
   证据与回归。**但“驱动对齐了”不能扩张为“所有 THRASH 状态/所有场景
   都 100% 对齐、可以不再验”。** 残余项见 §2.7。
2. **内存数据重建**：已经做到同帧的
   **完整进程内存 dump + RenderDoc Vulkan 绘制 4K 抓帧 → 仅读 raw dump
   重放 → 4K 对比**。
   最终配对是 `pairfinal`：3840×2160、7,404 draw / 25,404 顶点、
   **MAE 0.0 / max 0 / 0 个不同像素 / rgb_exact=true**（8,294,400 像素完全一致）。
   最终 snapshot frame **1455 == RenderDoc frame1455**；同配置独立实跑的
   **live 4K readback vs replay 也为 MAE 0 / diff 0**。
   对比对象是 RenderDoc 从同帧 present image 保存出来的 4K PNG，
   不是缩放缩略图。原始产物在 `build/rdc/pairfinal.*` 与
   `build/recon/journals/pairfinal.*`（这些目录被 gitignore，不提交游戏数据）。
3. **旧 `ready1.bin` 不是可用的完整内存**：它是 178,159,616 B、
   仅 `0x00400000..0x10028000` 的截断子集，零售驱动基址
   `0x6B7C0000` 不在 dump 内。旧产物已按用户要求删除；旧文档中的
   `ready1` 数字是审计历史，不再是验收输入。不要再拿“ready1 的
   capture-driven replay”冒充内存回放。
4. **“下面只要对齐内存数据，结构化应该好对齐”不成立**（详细回答 §5）。
   内存数据是结构化的，但不是一份已带类型、已完整、跨平台、可执行的
   schema。它是带 ASLR 的指针图、运行时临时缓冲、驱动内部状态、
   已释放/GPU-only 内容，而且一帧快照不等于游戏逻辑。

## 1. 目前保留的最终工件（不要误删）

| 工件 | 位置 / 大小 | 作用 |
|---|---|---|
| 完整进程内存 dump | `build/rdc/pairfinal.full.bin`，877,256,704 B，1064 ranges，114 modules | **唯一最终内存输入**；内嵌 NFS4MEMJ 位于 offset `0x1D557020` |
| 同帧 Vulkan 抓帧 | `build/rdc/pairfinal.rdc`，153 MB (159,640,599 B) | RenderDoc Vulkan 抓帧，frame 1455 |
| 抓帧 XML | `build/rdc/pairfinal.xml`，24 MB | present event `30308` / PresentedImage `15521` |
| 4K Vulkan 画面 | `build/recon/journals/pairfinal.rdc_4k.png` | 同帧 present image 的 4K PNG |
| 内存快照 | `build/recon/journals/pairfinal.mfs`，6.0 MB | 仅内存派生的 `NFS4MEMJ` baseline+events（frame 1455） |
| 内存重建画面 | `build/recon/journals/pairfinal.replay.png` | 只读 raw dump 重建的 4K PNG |
| 对比与配对 | `pairfinal.metrics.json`、`pairfinal.pair.json` | MAE、像素差、event/image 映射 |
| 配对图 | [docs/images/memory_replay_ab_final.png](images/memory_replay_ab_final.png) | A=RenderDoc Vulkan；B=只读内存重放 |

复现入口（Windows，测试副本在 `build/game_test`）：

```bash
python tools/memory_recon/vulkan_capture.py --name pairfinal
```

该脚本会重新做一次配对（并清掉同名旧 pairfinal 文件）；它会给测试副本
`nfs4.exe` 写 LAA 标志。详见 §3.6。旧的 `livecheck`、`vulkancap*`、`rdpair*`、
`ready1.*`、`full_menu/full_race/full_retail_race` 都已清理，不要到处恢复。

最近相关提交：

```
2c46962 memory replay: add final A/B capture-vs-replay comparison image
5721950 memory replay: same-frame Vulkan capture plus full memory dump pair
5fab517 memory replay: prune old artifacts, retain latest livecheck set
4e430cb memory replay: document full retail dump texture limit and input blocker
dc37e9f memory replay: scan retail full-dump draw streams
bed1513 memory replay: cover embedded journal scan and retail full-dump coverage
55f7b3c memory replay: one-command live capture, raw-dump replay and comparison
12d3105 memory replay: consume NFS4MEMJ directly from full process dump
735f8b8 memory replay: NFS4MEMJ snapshots, headless replayer, and keyboard automation
```

---

## 2. 专项一：原版 THRASH/Vulkan 显示驱动兼容

### 2.1 目标与范围

- 用 Rust 写一套 THRASH core：
  - 32 位 `vulkana.dll` 替换原版 `vulkana.dll`，由原版 `nfs4.exe` 加载；
  - 64 位同一 core，供项目自己引擎/测试使用；
  - 不是重编译整个游戏，也不是用 wgpu/vulkano 包一层。
- 原始契约主要来自 `re/decompiled/vulkana/`（1525 个函数）和
  `docs/VULKANA_SOURCE_REPORT.md`、`docs/THRASH_API.md`。
- 本题两项专项的分界：
  - **驱动**负责把游戏交给 THRASH 的 draw/state/texture 变成 Vulkan；
  - **游戏逻辑**（camera、AI、物理、碰撞、HUD 内容、存档、菜单流程）
    不因为驱动对齐而自动完成。

### 2.2 已验证的 ABI / 导出 / 帧路径

- 零售 `vulkana.dll` 与我方 32 位 DLL 的 PE 导出都 **48** 个名字：
  47 个 `_THRASH_*@N` + `NFS4_GetFrameProbeStats`；原版 `nfs4.exe` 实际
  `GetProcAddress` **33** 个。
- 游戏驱动加载器 `0x0055A580` 把函数指针放进 `0x9E7Fxx` 一组全局；
  `0x9E801C` 存 `_THRASH_about@0` 指针。这是从内存反推驱动基址的关键。
- `_THRASH_about` 返回 **208 字节**描述符；模式表、格式常量、
  状态表、字段（窗口、模式、纹理格式）必须与零售一致。64 位 host
  描述符另算，不要混用 32 位大小。
- 画图入口：`drawtri/drawquad/drawtrimesh/drawquadmesh/...` 最终走
  `sub_1003CAE0`（图元展开）与 `sub_1003B640`（顶点展开/提交）；
  主要顶点环是 **100000 × 40 B = 4,000,000 B** 的双缓冲。
- 帧不是每个 draw 立即 `vkCmdDraw`：驱动累积顶点，由 `sub_100362A0`
  在状态/纹理/flush 边界把累计段提交为一个 `vkCmdDraw(firstVertex,count)`。
  所以 capture 里 576 个 `vkCmdDraw` 是 **batch**，不是游戏 576 个
  逻辑 draw 调用。
- 我们的渲染器保留了 retail `vkCmd` 语义（cull NONE、顺时针正面、
  depth compare、blend 表、60 B push 参数、affine/perspective UV 双路、
  sampler 等）；`frame_replay` 是 capture-driven 的语义参考实现，
  在旧 ready1 数据上曾与 4K 原图逐字节相同（数据依赖 `.rdc`/`.xml`，
  **不能**当内存回放结果）。

### 2.3 THRASH 状态机关键知识（容易踩坑）

完整表在 [THRASH_API.md](THRASH_API.md)、[THRASH_STATES.md](THRASH_STATES.md)、
[RENDERER_VALUES.md](RENDERER_VALUES.md)。实践中最容易出错的：

- 状态号 = 低 16 位，stage = 高 16 位；`getstate` 只按低 16 位回读。
- 管线键由 **depth / zwrite / cull / blend**（外加 zfunc）决定，不是
  “同一个 pipeline 随手换 blend”。视图状态键缓存成有限管线集合。
- `cull` 必须在原版语义下解析，未知值>2 视为不裁剪；零售 capture
  实测全 `VK_CULL_MODE_NONE`。
- `alpha test`（state 36 开/关，state 64 func，alpha ref）和 **colour key**
  是不同东西；colour key 的 `0x2C2` 标志是一批次有效，
  `sub_100362A0` 的 flush 后清掉（`state706_live`），不能持久保留；
  搞反会导致车零件/菜单第二行/按钮黑线。
- 雾：状态 21 = 开关（值 0/1）且**保留**之前的 fog type；值 2/4/8
  切换 type 但不改开关。不要用一个 `fog_mode` 把两件事挤在一起。
  雾密度 14 对小整数是“倒数”，否则按 f32 bits；雾色 15 是 RGB888。
- gamma 取游戏全局 `0x7C3D60`，每帧 clamp 到 [0.25,4.0] 后进 shader；
  clear color gamma 是 `pow(c, 1/max(gamma,0.25))`。
- depth bias（状态 24 / 0x66）原始整数 clamp 16，换算 1/32768；
  只有在 depth test 开启时有效。它进 shader/UBO，不是
  `vkCmdSetDepthBias` 的持久状态。
- state 7（纹理过滤）在零售是真 cache-only，不要写成直接改 sampler；
  state 13 才是 texture address repeat/clamp。HUD 的 point sampling
  走我们的 sampler 选择。
- `state 0x2C2`、`view_key`、`fog`、`clear` 等被我们放进
  `ThrashDriver` 与 `Renderer` 两层；快照/状态还原必须同时恢复两层，
  只改 map 会得到看起来像、但差边的画面。

### 2.4 纹理、overlay/HUD 与窗口

- `talloc` 游戏 handle 从 **4097** 开始（`treset` 把基底重置为 4096，
  next = 4097）；`tupdate(handle, pixels, palette)` 是主上传路径，
  `tupdaterect@36` 在零售是直接返回 1 的空桩。`tfree`/`treset` 有帧内
  UAF 风险，必须按帧同步释放（我们的实现已修）。
- FSH 支持 P8/ARGB8888/ARGB1555/RGB565 等；调色板附件用链式
  `code>>8` 偏移，不能当文件大小。`SHPI` 头/目录/entry 完整语义在
  ASSET_FORMATS*.md。
- 原版 Vulkan 驱动的图片是 `VK_IMAGE_TILING_OPTIMAL` 的设备内存，
  CPU 读不到；`tupdate` 的临时 staging 上传完会被释放。
  **这是内存回放里纹理缺口的根因，不是解析器漏读。**
- overlay：main render pass 结束后可进入 layer 1/2（HUD 通常是 layer 2）；
  layer 1 首次进入 CLEAR、再次进入 LOAD；layer 2 的 viewport 是居中
  4:3 区（3840 时为 x=480,y=0,w=2880,h=2160），shader 的 screenSize
  也要取这个区的尺寸（不是物理分辨率）。entry/exit 必须按 retail
  状态机；只画在 main pass 会缺起步灯/部分 HUD。
- HUD 宽屏的 `0x10004F30` reflow 是**游戏侧**的 force 路径 + 字体单位
  缩放；`HudFit` 只是测试钩子，默认关。HUD stage / state706 / LOD
  的细节见 `DRIVER_AUDIT_STATUS.md` §7、`WIDESCREEN_HUD_NOTES.md`。
- 窗口模式、非客户区、DPI、输入映射、前台/DirectInput、电影/载入卡
  等 hooks 已经在 `crates/nfs4-thrash-driver` 里；调试用 YAML
  `vulkan.yaml`，原版 `.ini` 只作兼容回退，**不新增 INI**。

### 2.5 真实的实机状态（到 2026-12-18）

- `build/game_test` 测试副本（`NoMovies=1`）用项目自己的 32 位
  `drivers/vulkan/vulkana.dll` 能启动、菜单、自动进 HILLS 起跑格并
  长时间渲染；`NFS4_THRASH_LOG` 可拿到详细日志。
- 历史审计文档 `DRIVER_AUDIT_STATUS.md` 写于 2026-12-17，里面“未运行
  nfs4.exe / 零售游戏进程”的句子是当时状态；现在已有多轮实跑（见 §2.5）。
  其 Fix-001..Fix-179 台账和残余项仍然有效。
- 最近的实跑固定使用 `build/game_test/drivers/vulkan/vulkan.yaml`：
  `WindowMode:3`、`AntiAliasing:8`、`AnisotropicFiltering:16`、
  `Widescreen:1`。跑 RenderDoc 前还需要给测试副本
  `nfs4.exe` 打 LAA（脚本自动做，见 §3.6）。

### 2.6 关键源文件

- `crates/nfs4-thrash-driver/src/lib.rs`：THRASH 导出与游戏调用。
- `crates/nfs4-thrash-driver/src/gpu.rs`：GPU 后端、纹理表、帧、
  overlay 状态；**`ensure_frame` 是每帧状态汇合点**。
- `crates/nfs4-gfx/src/thrash.rs`：ThrashDriver（游戏对象/状态）与
  Renderer 之间的契约；`view_state_key`、`set_state`、`draw_mesh`。
- `crates/nfs4-gfx/src/renderer.rs`：真实 Vulkan swapchain/pipeline/
  render pass/descriptor/uniform ring；`draw_range` 是最终 UBO 写入点。
- `crates/nfs4-thrash-driver/src/win32.rs`、`patches.rs`、`overlay.rs`、
  `hud.rs`、`pose_*.rs`、`mad.rs`：游戏侧 hook/输入/宽屏/姿势/MAD。

### 2.7 驱动专项的残余与警告

- 来自 `DRIVER_AUDIT_STATUS.md` §4 的残余：个别 race UI viewport hook、
  `tupdaterect` 空桩、部分 `try_borrow_mut` 重入风险、若干实机语义
  仍需测试；mip/layout 曾导致蓝屏，已做多轮静态/回归修复但内核级根因
  没有 minidump 证死。
- “put pixels in Vulkan”已实测出 4K 和 HUD；但**并未证明所有模式、
  所有菜单、所有轨道、所有车辆、所有状态组合与零售逐字节相同**。
  已知视觉/行为差异见 `VISUAL_GAPS.md`、`HUD_ALIGNMENT.md`。
- 原版 32 位进程地址空间只有 2 GB（非 LAA）；4K MSAA8 + RenderDoc
  会耗尽地址空间（见 §3.6）。这是测试工具约束，不是游戏驱动 bug。

---

## 3. 专项二：内存 dump 数据模型（核心知识）

### 3.1 旧 `ready1.bin` 的教训

`ready1.bin`（已删除，以下为审计历史）：

- 178,159,616 B、170 个可读段，VA 仅 `0x00400000..0x10028000`；
- 通过 `0x9E801C` 的 `_THRASH_about@0` 指针 `0x6B7DDDB0`，减去
  retail RVA `0x1DDB0`，得驱动实际加载基址 `0x6B7C0000`；不在任何
  dumped range；
- 因而 `vulkana.dll` 的 `.text/.data/.bss` 全丢，零售驱动全局
  （如 IDA VA `0x11095A98` → runtime `0x6C855A98`）不可达；
- 这份 dump 里还能读到双顶点环、478/575 个 draw token、39/39 个
  60 B push payload、少量纹理；但 **97 个 draw、73 张内容贴图、
  驱动状态不可恢复**。

原因：旧 `tools/research/retail_snap.py` 的 `limit = nfs4_base +
0x10000000` 只走 256 MB 窗口；修复后的 `tools/memory_recon/full_dump.py`
从 0 遍历完整用户态（`VirtualQueryEx`）。

**教训：**

1. “dump 文件 170 MB / 有官方名字”不等于“完整进程内存”。先核对
   模块表、地址跨度、最大 VA、是否覆盖驱动 .bss/高位堆。
2. 任何全局地址必须用**模块基址 + RVA**解析。ASLR 使各次运行
   `vulkana.dll` 基址不同（见过 `0x6B7C0000`、`0x71E50000`、
   `0x734D0000`）；不要硬编码 VA。
3. retail 导出 RVA `_THRASH_about@0 = 0x1DDB0` 只适用于原版
   `vulkana.dll`。项目自己的 Rust `vulkana.dll` 导出 RVA 不同（一次
   实测 `0x70EA0`），不能用 retail 公式从我们驱动的 IAT 反推。
4. 旧 dump 的 `dword_11095A98` 写指针在 pageflip/呈现后可能回到 0；
   不能把“全局计数=0”当“没有帧”。要用顶点环内容、双环差异、
   draw token、状态快照和 GPU 画面交叉验证。

### 3.2 `full_dump.py` 产物的确切语义

`tools/memory_recon/full_dump.py <pid|name> --out prefix` 产出：

- `prefix.bin`：所有 `MEM_COMMIT`、可读、无 `PAGE_NOACCESS/PAGE_GUARD`
  区域按 VA 升序拼接；
- `prefix.bin.ranges.json`：`{start,end,offset,protect,kind}`；
- `prefix.modules.json`：名称/路径/base/size（ToolHelp32）；
- `prefix.meta.json`：pid、wow64、limit、时间、bytes、ranges、modules。

它是**只读、非暂停**的普通用户态可读内存 dump：**不是** Windows
minidump，没有 CPU 寄存器/线程上下文/句柄表，也不含 GPU 显存、
驱动私有不可读区、磁盘上的已释放内容。

已知实例：

| 场合 | 大小 / ranges / modules |
|---|---|
| 旧 ready1（截断） | 178,159,616 B / 170 / — |
| 新驱动主菜单冒烟 | 511,741,952 B / 835 / 105 |
| 测试副本零售 `vulkana.dll` 全量 dump | 524,357,632 B / 842 / 104 |
| 最终 pairfinal（RenderDoc 抓帧同时，frame 1455） | 877,256,704 B / 1064 / 114 |

**读地址空间的方法：** 先按 ranges 把 VA 映射到 file offset；
不是所有 VA 连续，也不保证页可读；跨 range 的读要按实际数据切分。

### 3.3 游戏/驱动内存里的关键结构

#### (a) THRASH 函数表与驱动基址

- `nfs4.exe` IAT/加载器把 THRASH 函数放进 `0x9E7Fxx` 全局；
  `0x9E801C` = `_THRASH_about@0`。
- 零售 `vulkana.dll`：`about_ptr - 0x1DDB0` = 运行基址。
  例如 `0x6B7DDDB0 -> 0x6B7C0000`。
- 其他驱动常量（IDA VA，实际 = base + VA-0x10000000）：
  - `0x11095A98` 写指针 / 当前顶点数；
  - `0x11095AF8` 顶点环基址；
  - `0x11095A94` 当前 Vulkan command buffer；
  - `0x11096780` flush 起点；
  - `0x11097278` THRASH state cache；`0x11095B27` 单批 colour-key 标志；
  - `0x110D808C` 附近是当前 push-constant JSON 镜像。
  这些是 IDA 命名地址，**在零售驱动 RVA 下**才成立。

#### (b) 双顶点环 / 40 B 顶点

- 环大小 **4,000,000 B**（100000 × 40 B），双缓冲。
  旧 ready1 实例：`0x09A45000` 和 `0x0B735000`；
  新实例：环指针由 `*(base+0x1095AF8)` 给出（见过 `0x08C4D000`）。
- 索引 **99994..99999** 是固定 overlay 四边形：
  NDC `(-1,-1)..(1,1)`、`rhw=1`、白色。它是最好的环定位签名之一。
- 40 B 顶点（Vulkan 侧）：`x,y,z,rhw`；`u32` diffuse（BGRA）；
  `u32` specular；`u32`/2 f32 perspective UV；最后 affine UV 对。
  游戏侧 `Rvx` 是 32 B（x,y,z,rhw,color,specular,u,v）；`sub_1003B640`
  的展开/额外 UV 在 Vulkan 顶点布局里体现为 40 B。不要把 32 和 40
  当同一个结构。
- 两环是相邻帧：旧 ready1 前 16920 顶点中 **16459/16920** 不同
  （217,624 B 差）。不能假设“环 0 或环 1 永远是当前帧”；
  要读驱动 ring pointer / 当前页 flip 状态，或对比最新画面。

#### (c) 零售驱动的 heap command token（未完成但很有希望）

在旧和新的零售 dump 堆里都发现同一种编码：

```
9c 00 02 20 <u32 firstVertex> <u32 vertexCount>
```

（在 `tools/memory_recon/scan_draw_tokens.py` 里 `MARKER = 9c 00 02 20`。）
同时可逐字节找到 60 B push-constant 记录。

- 旧 ready1 dump：575 个 manifest draw 中 **478** 个范围的 token
  精确命中；缺连续 **409..505**。`0xB609480` 开始的 0x40000 窗口有
  600 个 token，前 573 个主 pass 顶点和=16920，前 409 个 draw 与
  manifest 前缀一致，之后分区改变；它是一个相邻/未完成帧的命令流。
- 完整零售 dump（曾经采到的 `full_retail_race.bin`，后来清理）：
  889 个 draw token；最长连续主 pass **538 draw、30,282 顶点**，
  首尾连续，随后是 `(99994,6)` overlay token 和 4 个 HUD 小 draw；
  下一个帧流从 token 584 开始（不完整）。整个集群落在
  VA `0xA0CA354..0xA0F8EE8`，顶点环指针 `0x08C4D000`。
  该帧流的前 30,282 个顶点有 966,696 个非零字节。
- 说明 heap 里不仅是顶点，还有**整帧 draw 顺序编码**；但 token
  opcode 的完整语义（pipeline/descriptor/push 绑定）**尚未解出**。
  下一步应把 `ready1` manifest 当标注数据，对齐 token 语法并用
  完整 dump 解码；不要声称已经“完全理解命令流”。

#### (d) FCE 运行时结构（来自早期内存取证）

运行时 FCE（如旧 `0x32feb60`）的每条三角形 **132 B**：

```
+0   u32 链接指针
+4   u16 顶点数=3
+6   u16 纹理页
+7   u8  flags（低4位映射自 polygonFlags 的位 4/8/1/2）
+8/12/16 u32 三个顶点指针
+24  u32 材质/纹理索引（0x10d1）
+32..52 f32×6 (U0,U1,U2,V0,V1,V2)
+64..76 u32×3 每顶点 BGRA（已烘焙光照）
```

运行时顶点 **32 B screen-space RVX**：`x,y(像素),z,rhw,color,specular,u,v`。
FCE 装载 `sub_4EF280`、转换 `sub_4EEE40`；磁盘 `car.fce` 与内存
1649 tris / 1244 verts 一致。`polygonFlags` 是混合位域，直接全画会
重叠出“皱褶”，必须按零售低 4 位映射过滤/分类。

#### (e) 其它已确认的全局/常量

- 环境光 `0x5BA2F0/F4/F8` = 100/100/100（HILLS 快照）；
- 雾色 `0x7C85EC` = `0x009696C8`，雾密度 `0x7C85F0`=30，
  fog horizon `0x7C85E8`=0.75，区域 `0x7C85F4`=4；
- 屏幕宽高 `0x853A98/9C` → HUD 缩放 `0x7CB088/8C` 等（sub_4CE720）；
- 相机/姿态临时量（如 `0x7C8A78` 附近）只证明过某类候选，**不等于**
  当前相机或可用的世界状态；不要重复以前“任意三个 float 落在中心线”
  的误报路线。
- `docs/dump_extract.py` 有一份 A 级常量的可复现清单，适合当
  “内存语义字典”的起点。

### 3.4 纹理：内存重建的硬边界

- 旧 ready1 76 张内容贴图：完整 mip0 原始字节只命中 **1579、7049、
  6034（1×1 平凡）**；另 **7062** 可由内存 FSH 的 `4444` 条目
  （256×256 ARGB8888）按 A4R4G4B4 nibble 量化 `(c & 0xF0)|(c>>4)`
  逐字节还原。
- 有效内存 FSH 例：旧 `0x902A838`，1,312,960 B、40 entries（SHPI
  文件大小/目录全通过）；`0x91A63D6`、`0x922C486` 是 QFS 压缩流
  里的 SHPI 字面量，解析校验失败。不要只看 `SHPI` 字符串。
- 新采的完整进程 dump 对同一 76 张图搜原始 mip0 字节，仍只命中
  **1579、6034、7062**。高地址 heap/driver 没补回另外 73 张。
- 根因：原版 `vulkana.dll` `sub_10031E10` `tupdate` 临时 staging
  上传后释放；GPU image 是 optimal-tiling 的设备内存，**不在 CPU
  可读 dump**。除非抓帧前在游戏/驱动里留 CPU shadow（我们的
  `NFS4MEMJ` 就是干这个的），否则事后 dump 不可能恢复这些像素。
- `full_retail_race.bin` 上的全量纹理搜索也是**明确的可证伪证据**：
  不应再把“再抓一份完整 dump 就能拿回原版纹理”当假设。

### 3.5 只读内存重建通道：`NFS4MEMJ`（我们的方案）

不要混淆两件事：

- **原版零售 dump**：只有原始 byte/global，没有语义 schema，没有
  纹理 shadow，没有逐帧基线的显式记录（token 还是半解码）。
- **项目 32 位驱动的 NFS4MEMJ**：驱动自己在进程堆中保留的
  “baseline + 帧事件 + 纹理 shadow”，可以让独立 64 位 replayer
  通过同一套 `ThrashDriver` 调用序列重放。

实现：

- `crates/nfs4-gfx/src/memjournal.rs`：`NFS4MEMJ` v1 格式、
  `DriverBaseline`、`Event`、`TextureShadow`、录制状态机、二进制
  编解码、`LAST_SNAPSHOT`、`find_snapshot_in_dump`。
- `ThrashDriver`（`thrash.rs`）：`journal_make_baseline`、
  `journal_apply_baseline`、在 setstate/settexture/tupdate/draw/
  overlay/clear/begin/end 等调用处 record event；
  `texture_shadow` 保留每 slot 的 RGBA CPU 拷贝（只在 env 开启时）。
- `Renderer`（`renderer.rs`）：`VisualBaseline` 的取出/恢复
  （view_key、depth_bias、gamma、alpha、fog、flags、use_point、
  use_repeat、logical、hud_fit、scissor、clear_color、freeze_auto），
  MSAA/aniso raw config 读取；不可漏 `viewport_dirty` 等状态。
- `Gpu::ensure_frame` / `Gpu::present`（`gpu.rs`）：初始化/env、
  在 present 前检查 `.trigger`，给当前帧 request `capture_frame`，
  end_frame 后 `finish_frame(next_baseline)` 保存并装填下一帧 baseline。
- 触发协议：`NFS4_MEMORY_SNAPSHOT=<path>` + 外写
  `<path>.trigger` → 写 `<path>`（及 `.done`），并保留 heap
  `LAST_SNAPSHOT`，使同一帧的完整 raw dump 也含该 block。
- `memory_replay`（`crates/nfs4-tools/src/bin/memory_replay.rs`）：
  接 `.mfs` 或 raw `.bin`（扫描 magic，取最后一个有效 block）；
  隐藏 Win32 窗口 + `ThrashDriver::new_win32`，重建 baseline，
  顺序执行事件，`capture_frame` 写出 4K PNG；**无 capture 路径**。
  需要 DPI aware + WS_POPUP 窗口，否则会得到 1924×1061
  （200% DPI 的虚拟化）而不是 3840×2160。

反序列化格式要点：magic `NFS4MEMJ` + version + width/height +
frame_index + baseline length + baseline bytes + event count + events。
baseline 包含 states、ThrashState、clear/fog/alpha/depth 字段、
current_texture、texture slots（含 hole）与 VisualBaseline。
event 顺序就是 driver 调用顺序，不能用 hash map 重排。

验证数字：

| 样本 | 结果 |
|---|---|
| 最终 pairfinal vs 同帧 RenderDoc Vulkan present（**修复后**） | **MAE 0.0；max 0；不同像素 0；rgb_exact=true**（snapshot frame 1455 == rdc frame1455） |
| 独立 `live_capture` 同配置对照（修复后，name=`msaa8check`） | **MAE 0.0；diff 0；rgb_exact=true**（3840×2160） |
| 比赛 32 s 对齐测试（name=`racetest2`，snapshot frame 2296 == rdc frame2296） | **MAE 0.0；diff 0**；证明对齐手段本身不是 countdown 偶然 |

**后记（为什么曾经不是 100%，两个真实 bug）：** 第一次 `pairfinal` 得到
MAE 0.0176095 / 1.6658% / max 128，差集中在几何和 HUD 边缘。根因是
`memory_replay` 的代码顺序：`ThrashDriver::new_win32` 创建 Renderer 时
**已经冻结 pipeline 的 sample count**，而 `apply_baseline()` 里才调用
`set_msaa_config(8)`；重放实际用了默认 **MSAA 4x**，live 是 **8x**。
把 `set_msaa_config(baseline.msaa_config)` 和
`set_anisotropy_config(...)` 移到 `new_win32` 之前后，边缘差全部消失。

修完 MSAA 后还剩 **90,845 像素（1.0953%）全在天空 (y=333..762)、恰好差 1 级**
（MAE 0.0042478，max 1）。后来用两个实验证明它是**快照与 RenderDoc 差一帧**，
不是 RenderDoc 舍入：

- 连续两帧内存快照（frame 1417→1418）重放：仅天空不同，99,024 像素
  (1.194%)，max 2，MAE 0.01194 → 天空云/渐变本身每帧变 1–2 LSB；
- 比赛 32 s 的旧同步配对：RenderDoc `TIME 0:16.43` vs replay `0:16.42`；
  snapshot frame2350、RDC frame2351（差1），全图差 10.13%；trigger 延后
  20 ms 后 snapshot frame2296 == RDC frame2296，**MAE 0 / diff 0**。

正确同步：F12 → 等 `Starting capture` → 写第一次 trigger（得到 RDC 前一帧）
→ 等 `.mfs.done` 后**立即再写一次 trigger**（默认 `--advance-frames 1`）取下一帧
快照覆盖同路径 mfs；等 `.mfs.done` 后抓 full dump。最终 snapshot frame1455
与 RDC frame1455 相同，所有像素 0 差。之前文档里“RenderDoc 舍入”的推测是
错的，已删除。不要用早期 MSAA=0 实验（MAE 0.1027 / 5.4%）的差来判断最终全质量。

### 3.6 最终同帧 Vulkan 抓帧链路（`vulkan_capture.py`）

`tools/memory_recon/vulkan_capture.py --name pairfinal` 的步骤：

1. 保证测试副本 `nfs4.exe` 有 `IMAGE_FILE_LARGE_ADDRESS_AWARE`；
2. 用 `renderdoccmd capture -d build/game_test ... nfs4.exe` 启动；
   进程级环境只在本进程生效：
   `ENABLE_VULKAN_RENDERDOC_CAPTURE=1`，
   `VK_LAYER_PATH=...\RenderDoc_1.47_64;...\RenderDoc_1.47_64\x86`
   （不依赖系统注册表；本机系统注册的是旧 1.46，日志会出现加载
   32-bit RenderDoc DLL）；
3. 找到新 `nfs4.exe` PID，等菜单 → 聚焦 → 历史键盘序列进 HILLS；
4. 发 F12；读最新 `RenderDoc_app_*.log`，等出现
   `Starting capture` 后写第一次 NFS4MEMJ `.trigger`；等 `.mfs.done` 后
   **立即再写一次 `.trigger`**（默认 `--advance-frames 1`），等第二次
   `.done`。第一次会得 RDC 前一帧，第二次才是同帧；必须核对
   `done.frame == RDC file/frameNumber`（本轮 1455==1455）；
5. 等 `Written to disk`；在该 dump 仍含 `LAST_SNAPSHOT` 时运行
   `full_dump.py <pid> --out build/rdc/<name>.full`；
6. 杀 game/renderdoccmd，复制 `.rdc` 到 `build/rdc/<name>.rdc`；
   `renderdoccmd convert -c xml` 找最后一个 `vkQueuePresentKHR` 的
   `chunkIndex` 与 `PresentedImage ResourceId`；
7. 用 `qrenderdoc.exe --ui-python tools/frame_recon/rdc_save_4k.py`
   （环境变量 `RDC_CAPTURE/RDC_OUT/RDC_EVENT/RDC_RESOURCE/RDC_LOG`）
   从指定 event 的纹理保存 3840×2160 PNG。脚本 poll 输出文件，
   qrenderdoc 可能在保存后 UI 仍不退出，记得杀进程；
8. `target/release/memory_replay.exe build/rdc/<name>.full.bin --out ...`
   → `compare_replay.py` → `<name>.metrics.json`、`<name>.pair.json`。

**LAA 为什么必须：**

- 未打 LAA 的 32 位进程只有 2 GB user VA。MSAA8 + 4K + RenderDoc
  在“Finished capture, Frame …”之后会报
  `Allocation failed for 7077888 bytes`，生成不了 .rdc。
- 把 `nfs4.exe` PE characteristics 的 bit 0x20 置位
  （实测 `0x182 -> 0x1A2`，备份 `build/tmp/nfs4_before_laa.exe`）后，
  MSAA8/Aniso16 全质量 4K 抓帧成功（当前 `pairfinal.rdc` 153 MB）。
- 若把 `vulkan.yaml` 的 MSAA 改成 0，也能抓但会改变画质、且
  live-vs-replay 差更大；**当前测试副本已经恢复 MSAA8/Aniso16**。

### 3.7 自动进入比赛（知识/脚本）

- 历史能用的是 **`keybd_event` 虚拟键**，不是 SendInput scancode；
  也不要靠会崩的 `NFS4_AUTORACE=1`。
- 用 `AttachThreadInput` 把游戏窗口置前；18 键模板
  `Down, Left×4, Enter×2, Down×10, Enter`，时间点见
  [KEYBOARD_AUTOMATION.md](KEYBOARD_AUTOMATION.md)。
  `tools/memory_recon/auto_race.py` 已固化；`live_capture.py` /
  `vulkan_capture.py` 复用它。
- 该序列以“全新启动、默认存档/焦点”为前提。若菜单状态变了，
  翻 `build/keylog.txt`（已 gitignored，存在的话）或重新录。
- 自动脚本会自动写 `.trigger` 并等 `.done`；它假定环境
  `NFS4_MEMORY_SNAPSHOT` 已设（`vulkan_capture.py` 会设）。

### 3.8 读内存 dump 的常见坑

1. **别把已释放的 heap 当稳定数据**：staging 上传后释放，旧指针
   可能还被使用/覆盖；要 CPU shadow 或 hook 在释放前保存。
2. **别把数组当“有值就是有效”**：大量 float 三元组天然靠近赛道
   中心线/零值；“在范围内”不等于相机/对象。必须有反编译字段
   偏移与交叉验证。
3. **别把一次快照当规律**：pageflip 后写指针清零、double buffer
   交替、帧内状态会被还原；每个字段要记录“在哪个阶段读”。
4. **结构体布局不是函数签名**：JS/反编译伪类型可能不完整；
   32 位指针 4 B、对齐 4 B；写 `#[repr(C)]` 前用访问模式与
   多份 dump 验证大小。
5. **ASLR/RVA**：按模块 base 算，不用绝对 VA。
6. **线程**：dump 非暂停；并发线程写内存可能撕裂；需要时
   hook `NtSuspendProcess` 或复制页，但别影响游戏。目前只做
   “读可读页”，没有完整同步停世界。
7. **无类型来源**：NFS4MEMJ 是**我们定义**的结构化内存日志，
   不是“直接从零售内存自动解析出场景”的通用格式。原版 token
   解码仍未完成。

---

## 4. 看这些文件就知道细节（文档地图）

| 主题 | 首选文档 |
|---|---|
| 工程硬约束/提交规范 | [AGENTS.md](../AGENTS.md) |
| 全局真实进度 | [README.md](../README.md) |
| 内存审计/回放设计/最终 pair 结果 | [MEMORY_REPLAY.md](MEMORY_REPLAY.md) |
| 自动进比赛键盘序列、易错点 | [KEYBOARD_AUTOMATION.md](KEYBOARD_AUTOMATION.md) |
| THRASH ABI/导出/状态 ID/加载链 | [THRASH_API.md](THRASH_API.md)、[THRASH_STATES.md](THRASH_STATES.md) |
| 原版 Vulkan 驱动逆向 | [VULKANA_SOURCE_REPORT.md](VULKANA_SOURCE_REPORT.md)、[VULKANA_SHADERS.md](VULKANA_SHADERS.md) |
| 驱动逐函数审计/残余项 | [DRIVER_AUDIT_STATUS.md](DRIVER_AUDIT_STATUS.md)、[DRIVER_AUDIT_LEDGER.md](DRIVER_AUDIT_LEDGER.md) |
| capture-driven 旧重放（历史） | [FRAME_RECONSTRUCTION.md](FRAME_RECONSTRUCTION.md) |
| 实机取证/FCE 运行时结构 | [LIVE_CAPTURE.md](LIVE_CAPTURE.md) |
| 宽屏/HUD reflow/起步灯 | [WIDESCREEN_HUD_NOTES.md](WIDESCREEN_HUD_NOTES.md)、[HUD_ALIGNMENT.md](HUD_ALIGNMENT.md) |
| 视觉残余/参考图 | [VISUAL_GAPS.md](VISUAL_GAPS.md)、[REFERENCE_ACCEPTANCE.md](REFERENCE_ACCEPTANCE.md) |
| 资源格式/置信度 | [ASSET_FORMATS_STATUS.md](ASSET_FORMATS_STATUS.md)、[ASSET_FORMATS.md](ASSET_FORMATS.md) |
| 存档原版二进制格式 | [SAVEDATA.md](SAVEDATA.md) |

关键工具（均已入库）：

- `tools/memory_recon/full_dump.py`：完整进程 dump；`--out`.
- `tools/memory_recon/analyze_ready1.py`：旧 dump 审计（需历史文件，
  现在文件已删，仅作分析器/历史）。
- `tools/memory_recon/vulkan_capture.py`：**最终一条命令配对入口**。
- `tools/memory_recon/live_capture.py`：不用 RenderDoc 的 live PNG 配对入口。
- `tools/memory_recon/auto_race.py` / `docs/KEYBOARD_AUTOMATION.md`。
- `tools/memory_recon/compare_replay.py`：MAE/差异像素/阈值；
  `--json` 可写 metrics。
- `tools/memory_recon/scan_draw_tokens.py`：扫描 retail 内存 draw token。
- `crates/nfs4-tools/src/bin/memory_replay.rs`：内存重放器。

质量门（动手前先跑/看当前结果；数字会随代码变化，不要背旧数）：

```bash
cargo fmt --all -- --check
cargo test -p nfs4-gfx --lib           # 至少 17 个（含 memjournal 单测）
cargo test -p nfs4-thrash-driver --lib # last seen 114
cargo build -p nfs4-tools --bin memory_replay --release
```

`cargo test --workspace` / `cargo clippy --workspace --all-targets -D warnings`
按 AGENTS.md 在提交前应跑；本次交接前只跑了上述 targeted 门，
新会话/提交前请补跑全量并如实修/记。

---

## 5. “现在是不是只要对齐内存数据就行？结构化应该比较好对齐吧？”

**结论：不是。** 显示驱动对齐只是把“渲染语义”这一层钉住了；
从它到“可玩的 Rust 游戏”还隔着状态模型、游戏逻辑、时序和验证。
内存数据“结构化”是真的，但这一优势远没有到“拿 dump 直接对齐即可”。

### 5.1 为什么内存数据不等于容易对齐

1. **结构化的只有一部分，且没有自描述 schema。** 数值/数组是
   binary，但指针、vtable、双缓冲切换、UB、临时分配、allocator 元
   数据都没类型。NFS4MEMJ 是我们重新定义的带显式类型的快照，不是
   原版 `ready1.bin` 自带这种 schema。
2. **指针 + ASLR + 32 位 ABI。** 任何结构里都有绝对地址/函数指针。
   先按模块基址把 VA→RVA/符号化（我们已有 IAT about 的实例），
   否则换一次启动就失效。跨平台 Rust 不能直接复用这些 32 位布局。
3. **很多状态不是结构，而是“正在运行”的副作用。** 栈上的局部量、
   正在构建的顶点环、刚被释放的 staging、GPU image、Vulkan command
   buffer 才是帧的真相。我们拿到的纹理瓶颈就是反例：76 张图里有
   73 张只在 GPU image 里，retroactive dump 永远拿不到。
4. **一帧快照 ≠ 游戏逻辑。** 它没有未来。AI 意图、物理速度/悬挂、
   碰撞判定、输入历史、倒计时、RNG 状态、音序/混音游标、比赛规则、
   存档/菜单流程必须由可执行代码按 tick 推进，且和原版顺序、
   float 运算、定时器一致。静态内存字段对不上不一定画面错，画面
   对也不说明玩法对。
5. **次序与瞬态语义。** 比如 state706 是“一批次有效”的 flag；
   `setstate` 顺序、`flushwindow` 时点、settexture 的堆栈/绑定、
   多线程的输入/加载线程，都会影响结果。内存最终值相同，
   过程不同仍会错。
6. **验证是多 Oracle 的。** 画面只验证“渲染语义”。还需：同输入
   的帧/状态 hash、内存字段 diff、音频事件/波形、存档 roundtrip、
   AI/物理数值、时间一致性。没有这些，Rust 重写只是“看着像”。

### 5.2 现在真正已经对齐到了哪里

- **渲染命令语义**：THRASH 状态→Vulkan 管线、present、overlay/HUD
  的典型路径；两条：既有 capture-driven 帧重放，也有本项目驱动的
  baseline+event 重放。
- **单帧内存→画面**：NFS4MEMJ baseline/事件可以 4K 只读内存重放，
  `pairfinal` 与同帧 RenderDoc 4K present MAE 0.0176、98.33% 像素
  逐字节同。这证明“驱动 + 快照机制 + 重放器”的架构成立，并不
  证明 32 位游戏的所有游戏逻辑已理解。
- **资源解码层**：VIV/QFS/FSH/FRD/FCE/FFN/BNK 等已有解析/测试；
  但运行时 LOD/对象动画/AI/碰撞/规则等仍是部分或未接。
- **尚未对齐**：`GameState` 级 simulation 字段（玩家/对手 transforms、
  速度、轮速、圈数、计时、碰撞、AI 决策、RNG、输入信号、音频
  游标/混音、存档写入自动化等）、全量状态语义、所有赛道的所有特效。

### 5.3 建议的下阶段路线（按依赖/收益排序）

#### P0：先把“可验证的语义内存字典”补出来（1–2 轮）

不是继续零散读地址，而是维护一份 **`docs/MEMORY_MAP.md` /
machine-readable `memory_symbols.yaml`**：

- 每项：IDA VA / RVA（对 4.50）、模块（nfs4 或 vulkana）、
  Rust 类型/字段偏移、大小、读时阶段（begin/present/menu/race）、
  证据（sub_xxx / 地址 / 快照值）、置信度（VERIFIED/INFERRED/UNKNOWN）。
- 在运行时用 `module_base + RVA` 解析；模块基址从
  `full_dump.modules.json`/IAT 取；不要硬编码 VA。
- 优先字段：玩家车/相机/赛道/比赛状态/输入/AI 表/计时/RNG。
  用 `dump_read.py`/`dump_extract.py` 风格可复现读取；
  每项附“本帧值/反例”和简短单测（parser 范围、对齐、端序、越界）。
- 对旧 `ready1` 只是历史；对当前可以脚本从 `pairfinal.full.bin`
  提取本帧快照，生成可提交的 **numbers-only** JSON。

验收：给一张 dump，纯 Rust tool 能输出该状态 JSON 且与已知手读值
逐字段一致；所有未知项明确标 UNKNOWN，不猜。

#### P1：把“状态→重放”的桥做成 Rust 测试工具，不要游戏运行期依赖 dump

- `NFS4MEMJ` 只作验证/回放 harness。正式 Rust 引擎用 typed state。
- 写 `state_bridge`（或 `nfs4-memory` crate 的读者）：
  snapshot bytes → semantic structs；或从原版进程抓一组
  “灵魂状态”后与 Rust 对应 ECS 状态做 **field-level diff**。
- 先把当前 `nfs4-engine` 的场景/相机/赛道/车辆/圈数/RaceState
  对齐。现在 `RaceState` 的 HUD 数值还是 demo 数据（README 明确），
  这必须从逻辑层驱动，不可再做假数值。

验收：按同一 `input timeline` 从相同初始状态跑 1 圈，最终
圈数/时间/名次/碰撞事件/车辆位姿可与原版逐 tick 或在容差内对；
不允许只比最后画面。

#### P2：固定步长、确定性、输入/时序对齐

- 把游戏循环（原版 `0x5113E0` 附近）拆成 clear 帧项：
  input → fixed simulation tick（历史上 64 Hz）→ 渲染状态→present。
- 固定 `dt`、原始 RNG、浮点顺序（f32，不随意合并/重排运算）。
- 输入记录用 event 序列 + 时间戳（键盘/鼠标/DirectInput 映射），
  不靠窗口消息层；保留 `auto_race.py` 的键盘序列作测试夹具（仅
  Windows 实机测试用）。
- 用内存状态 hash（语义化，不 hash 指针）作为确定性测试 oracle。

#### P3：逐赛事子系统对齐（优先赛道 + 玩家车 + 对手）

1. Track/VRoad/FRD/对象 LOD/动态对象（已有静态解析基础）。
2. 玩家车物理：carp、悬挂、轮胎、碰撞、档位/引擎/速度。
3. 对手 AI、发车排位、橡皮筋、交通；比赛规则/圈数/计时。
4. HUD 动态数据（替换 demo），后视镜、HUD reflow。
5. 音频（BNK/ASF/MicroTalk 已解，但事件触发/混音要与逻辑对齐）、
   菜单/存档/生涯/网络/电影逐步接。

每个子系统都要有“原版抓帧/快照 vs Rust 同 tick 状态”自动对比；
不要让画面指标掩盖逻辑不一致，也不要用逻辑对掩盖渲染差。

#### P4：清理驱动/工具的残余，把可重复验收固化

- 把 `vulkan_capture.py` 的 LAA、RenderDoc per-process layer、
  pair artifact 保留规则写入运行手册；跑前检查 `vulkan.yaml`
  MSAA8/Aniso16；不要把 `build/` 的残缺 dump 再提交。
- 修复/评估 `DRIVER_AUDIT_STATUS` 的残余：`tupdaterect`（若实际
  不需要可注为 no-op 规格）、race UI viewport、重入 borrow、
  mip/UAF 等；在 33 exports 的不同路径补集成测试。
- 把过时文档数字标注历史（README 完成度里 “76 tests” 等已随
  新增测试漂移）；每次改完跑全量 `cargo test --workspace` /
  clippy，以实际结果更新。
- 最终验收已 0 差；后续每次 capture 都验证 `mfs.done` 的 `frame=` 与
  RenderDoc `.rdc` 文件名里的 frame 号相等（本轮 1455==1455）。不等就重抓，
  不要又用旧的手动 sleep 或旧 `--advance-frames 0` 解释成“舍入差”。

### 5.4 不要这样走

- 不要把 `pairfinal.full.bin` 里抽出来的 32 位结构体原样 `#[repr(C)]`
  搬进跨平台引擎——它只是原版 ABI/测试 oracle。
- 不要把 `NFS4MEMJ` 当“零售内存格式”；它是我们 32 位驱动的
  in-memory journal snapshot；原版零售内存 token 流尚未解完。
- 不要因为“最终同帧 MAE 0.00425”就说“所有场景/所有游戏状态都 100% 一致”。
- 不要在旧的 `ready1.rdc`/`ready1.bin` 上继续挖（文件已删，
  旧结论已记录；完整含驱动状态的 dump 另抓了，但 GPU-only 纹理
  仍不在 CPU）。
- 不要用 `SendInput` scancode 的“看起来相同”键盘脚本替代
  `keybd_event` 版本；也不要用 `NFS4_AUTORACE`（崩溃）。

---

## 6. 新会话建议开场（可直接复制）

```
先读 AGENTS.md / README.md / docs/HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md，
再读 docs/MEMORY_REPLAY.md 与 docs/KEYBOARD_AUTOMATION.md。
当前最终配对是 build/rdc/pairfinal.full.bin + pairfinal.rdc + pairfinal.xml；
Replay 输入只有 pairfinal.full.bin，与同帧 RenderDoc 4K present 对比
**MAE 0.0、0 个不同像素、rgb_exact=true**（snapshot frame1455 == RDC frame1455）。
MSAA 初始化顺序与一帧 trigger 错位两个 bug 都已修；独立 live readback vs replay 也 0 差。
不要把旧 ready1 数字或 capture-driven frame_replay 当内存回放。
接下来的 P0：先建 memory_symbols/MEMORY_MAP（RVA、类型、字段、
读时阶段、证据、置信度），然后用 Rust/tool 验证一份可复现的
状态提取；目标是把 simulation 状态对齐推进到玩家车/赛道/圈数/AI，
不要再追已解决的像素差。全量 cargo test/clippy 必须实跑。
```

---

## 7. 开放问题 / 下一步最值得查的

1. 零售 heap command token 的完整 opcode 语义（用 ready1 manifest
   的 478 个标注样本推导，再验证完整 retail dump 的 538-draw 帧流）。
2. 32 位 game 状态里最核心的 `GameState` 结构字段级定义（车/相机/
   对手/输入/计时/RNG/AI 表），目前许多只有局部/间接证据。
3. 帧对齐规则已确认：`mfs.done` 的 `frame=` 必须等于 RenderDoc `.rdc`
   文件名/frameNumber；默认 `--advance-frames 1` 是当前可靠的两次 `.done`
   握手。后续换机器/换 fps 仍要检查这一点（两次都可能落同一帧吗？若
   首次 trigger 已同帧，第二次会晚一帧，需按 frame 号重抓）。
4. 最终 pixel 差为 0；不要回到“天空 1 LSB 是 RenderDoc 舍入”的旧错误。
5. `race_state`/`HUD` 的动态数值仍是 demo；玩法对齐从玩家车物理与
   VRoad 边界开始，不能只做静态画面。

---

## 8. 数据保留 / 安全底线

- `build/`、`build/rdc/`、`build/recon/journals/` 和其中任何
  `.bin/.rdc/.xml/.mfs/.png` 都是**本地取证产物**，含有原版数据/
  衍生内容，**不要提交**；当前只剩最终 `pairfinal` 一套。
- 原版 `E:\NFS4` 只读；任何测试用 `build/game_test` 副本。LAA patch
  只改测试副本 `nfs4.exe`；备份 `build/tmp/nfs4_before_laa.exe`。
- 不新增 INI 配置；只用 YAML/`--config`（AGENTS.md 硬约束）。
- 新格式结论必须在 `docs/ASSET_FORMATS_STATUS.md` 标置信度/证据；
  新逻辑移植在注释里写反编译地址；不得引入参考项目 GPL 代码。

> 以上数字/路径以本会话最终 `pairfinal` 产物与 git HEAD 为准。
> 旧 `ready1` 审计内容（§3.1 等）已随旧文件清理变为历史证据；
> 新会话不要擅自恢复旧 artifact 覆盖当前 `pairfinal`。
