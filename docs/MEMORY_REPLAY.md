# 内存回放器（Memory Replay）——阶段审计与架构

> 目标：**只读取进程内存快照**重建并重放游戏场景，不把
> `ready1.rdc` 的 initial contents、`ready1.xml` 的命令流或 frame_recon 的
> manifest 当作输入；输出需与同时刻的抓帧在几何、纹理、状态上同构，
> 最终以 4K 图对照验收。
>
> 本文记录“彻底吃透”现有 `ready1.bin` 的可复现结果，以及当前缺口。
> 不把“工具能构建”写成“回放已完成”。

> **2026-12-18 清理记录**：旧的不完整产物 `build/rdc/ready1.*`、`thumb*.png`、
> `framecapture.bin`、`build/frame/`、旧 `menu/race/raceauto/raceold/rawrace`
> 快照，以及 `full_menu`/`full_race`/`full_retail_race`/`livecheck`/旧 `vulkancap*`
> 实验都已删除。现在只保留最终配对一套：
> `build/rdc/pairfinal.full.bin`、`pairfinal.rdc`、`pairfinal.xml` 和
> `build/recon/journals/pairfinal.*`。
> 下文 §1–§10 的 `ready1` 数字是清理前审计的历史证据。

## 0. 已落地工具

| 工具 | 作用 |
|---|---|
| `tools/memory_recon/full_dump.py` | 只读遍历**完整用户态地址空间**的 Windows 进程 dump；输出 `.bin` + `.bin.ranges.json` + `.modules.json` + `.meta.json` |
| `tools/memory_recon/analyze_ready1.py` | 对 dump 做内存取证：推断驱动基址、验证双顶点环、扫描内存中的 draw/push 记录、检验内存 FSH 与贴图来源；输出 `build/recon/ready1_memory_audit.json` |
| `crates/nfs4-tools/src/bin/memory_replay.rs` | 只读 `NFS4MEMJ` 帧快照，在隐藏 Win32 窗口的 `ThrashDriver` 上重放并写 4K PNG |
| `tools/memory_recon/auto_race.py` | 用历史可用的 `keybd_event` 序列自动进入 HILLS 起跑格，等待加载后触发快照 |
| `tools/memory_recon/live_capture.py` | 一条命令完成 live 驱动进比赛→触发→完整进程 dump→memory_replay→对比（非 RenderDoc） |
| `tools/memory_recon/vulkan_capture.py` | 一条命令完成历史键盘进比赛→**同帧 RenderDoc Vulkan 绘制抓帧**→完整进程 dump→只读内存重放→与 Vulkan present 4K 对比 |
| `tools/memory_recon/compare_replay.py` | 比较同帧 live PNG 与 memory_replay PNG；输出 MAE/max/差异像素数并可设阈值 |
| `tools/memory_recon/scan_draw_tokens.py` | 扫描 dump 中零售驱动的 draw token，报告最长的连续主 pass 帧流 |
| `tools/research/retail_snap.py` | 旧的 `snap` 路径已改为完整地址空间 dump（不再止步于 `base+256MB`） |

复现：

```bash
python tools/memory_recon/analyze_ready1.py
# -> build/recon/ready1_memory_audit.json
```

## 1. 现有 `ready1.bin` 的地址空间：它不是整机内存

`build/rdc/ready1.bin` 实测：

| 项 | 值 |
|---|---|
| 文件大小 | 178,159,616 B |
| 可读区间 | 170 段，连续拼成一个文件（无空洞） |
| VA 跨度 | `0x00400000 .. 0x10028000` |
| 覆盖范围 | 仅 NFS4 模块低地址 + 低 256 MiB 堆 |

**驱动 DLL 根本不在 dump 里。** 从游戏 `dword_9E801C`（`_THRASH_about@0`
的导入缓存，0x00400000 基址）读到指针 `0x6B7DDDB0`。按 `vulkana.dll` 的
IDA 基址 `0x10000000` 换算出其实际加载基址：

```
0x6B7DDDB0 - 0x1DDB0 = 0x6B7C0000
```

`0x6B7C0000` 不在任何 dumped range 内。由此，零售 Vulkan 驱动的 `.text`、
`.data`、`.bss` 全部缺失；例如：

| 零售地址 | 实际运行地址 | 含义 | 在 dump？ |
|---|---|---|---|
| `0x11095A98` | `0x6C855A98` | 当前帧顶点写指针 / 计数 | 否 |
| `0x11095AF8` | `0x6C855AF8` | 顶点环基址 | 否 |
| `0x11095A94` | `0x6C855A94` | Vulkan command buffer | 否 |
| `0x11097278` | `0x6C857278` | THRASH state cache | 否 |

这不是“某个纹理没找到”，而是**所有驱动全局状态都不可达**。旧
`retail_snap.py` 的 `limit = base + 0x10000000` 就是根因；新
`full_dump.py` 从 0 遍历完整用户态，并把模块表单独落盘，后续可核对
`vulkana.dll` 的加载基址与覆盖范围。

新工具已在一次真实进程上冒烟：2026-12-18 让测试副本进主菜单（项目自己的
32 位 `vulkana.dll` 驱动），`full_dump.py 24040` 在 2.1 s 内取得
**511,741,952 B / 835 ranges / 105 modules**，其中包含位于
`0x734D0000` 的 32 位 `vulkana.dll`（那次 dump 也覆盖完整地址空间）。
旧的 `ready1.bin` 则只有 170 ranges、178 MB。

对**零售** `vulkana.dll` 驱动（backup `vulkana_20261216.dll`，本次加载基址
`0x71E50000`）也验证了完整 dump：`build/rdc/full_retail_race.bin` 为
524,357,632 B / 842 ranges / 104 modules，覆盖到 `0x7FFF0000`；此前不可见的
`0x72EE5A98`、`0x72EE5AF8` 等驱动全局可直接读出（`0x72EE5AF8 = 0x08C4D000`
是本帧顶点环指针）。该次用系统 `ImageGrab` 截图失败（黑图），所以不把这次
dump 当作帧验收样本；它证明了覆盖缺口可用新 `full_dump.py` 修复。

## 2. 顶点环：完整、可独立恢复

两个 4,000,000 B 的顶点环在内存里都存在，已逐字节验证：

| 环 | VA | 格式 | 尾部 overlay 四边形 |
|---|---|---|---|
| #0 | `0x09A45000` | 100000 × 40 B | 索引 99994..99999 为 `(-1,-1)-(1,1)` 白 NDC 四边形 |
| #1 | `0x0B735000` | 100000 × 40 B | 同上 |

40 字节布局（`frame_replay` / retail 实测）：

```
+0x00  f32 x, y, z, rhw     screen-space / clip space
+0x10  u32 diffuse (BGRA)   vertex colour
+0x14  u32 specular
+0x18  f32 u, v             perspective UV
(另有 affine UV/顶点 flags；实际 40 B 记录逐字节保存)
```

`analyze_ready1.py` 的验证结果：

- 两个环 `tail_overlay_quad=true`；
- 各环前 24 个顶点非零；
- 前 16920 个顶点（主 pass 的顶点范围）中，**16,459 / 16,920 个顶点**不同，
  共 217,624 字节不同。

两环是相邻帧。`ready1` 抓帧用的是 #1（文档旧结论：HUD 时间与 `thumb1`
一致），但“哪一环是当前帧”依赖驱动全局的 ring pointer 或游戏态（HUD
时间/帧序号），这些指针在缺失的 `.bss` 里。必须从新的完整 dump 中读取
`0x6C855AF8` / `0x6C855A98` / 帧计数来**自动选出**当前帧，不能再硬编码
`vertices_1.bin`。

## 3. 状态、draw 顺序：内存里有一部分编码记录，但不完整

新发现：进程堆（不是 `.bss`）中有零售 Vulkan 运行时保留的**命令编码流**。
已用可证伪的字节模式识别出两类记录：

### 3.1 60 B push-constant 记录

39/39 条有效 push-constant 的 60 B 负载（来自参考抓帧）都能在 dump 中按
**逐字节**找到；同一条 60 B 记录在 0xB60……、0xD7A…… 等多处出现，说明
命令数据/常量缓冲被保留在堆里，而不是只存在驱动 `.bss`。

这只能恢复“候选状态块”，还不能单独建立“第 i 条 draw 用第 j 个 push”的
顺序约束。

### 3.2 draw 记录

堆里的 draw 记录为：

```
9c 00 02 20  <u32 firstVertex> <u32 vertexCount>
```

全 dump 单遍扫描：

- 参考抓帧 575 个 main-pass draw 范围中，**478 个**能在 dump 的编码记录里
  找到精确的 `(firstVertex, vertexCount)` 对；
- 缺 97 个（连续索引 **409..505**），不是随机分布。

在 `0xB609480` 找到一条线性帧流（0x40000 字节窗口共 600 个 draw token）：

- 前 573 个 token 的顶点计数和为 **16920**，与主 pass 顶点数吻合；
- 与参考抓帧 draw 列表有 **409 个前缀逐一相等**；
- 第 409 个起计数变为 `39`（参考是 `18`），后续分区不同；最后 27 个 token
  是重复位置 0 的 HUD 类小批，尾部包含 15 个 `(99994, 6)` 覆盖 draw；
- 另一条 `0xB5FD480` 开头的流与参考只有 1 个前缀相同，顶点和 32697，
  显然属于别的帧。

**结论**：dump 里确实有可用的内存命令流，但它是相邻帧（或未完成帧）的
命令缓冲，和 478 个参考 draw 的匹配不足以宣称“恢复 ready1 原命令流”；
缺少的 97 个 draw、每个 draw 的 descriptor/pipeline/边界语义都还不能
从现有数据唯一恢复。必须把这类内存编码器语义解出来，或者在新完整快照
中统一记录帧号 + 命令日志 + 顶点环。

## 4. 纹理：大部分源像素不在这个 dump 里

参考抓帧有 76 张内容贴图。现有 dump 中：

| 来源 | 结果 |
|---|---|
| 原始 RGBA mip0 字节命中 | 1579、7049；6034 是 1×1 全透明（平凡命中） |
| 有效内存 FSH 档案 | 1 个：`0x902A838`，1,312,960 B、40 entries（`fileSize/numEntries/dir` 完整通过校验） |
| 由该 FSH 精确还原的抓帧贴图 | **7062**：entry `4444`（256×256 ARGB8888）经 `(c & 0xF0) \| (c >> 4)` 的 A4R4G4B4 量化后逐字节相同 |
| 旧“近似找到” | 1131（MAE 0.2，非逐字节）；1579/7049 逐字节 |

另外三个 `SHPI` 字符串命中（`0x91A63D6`、`0x922C486`）是 QFS 压缩流里的
字面量，不是合法 FSH（目录/文件大小校验失败），分析器已拒绝。

为了判断缺多少源数据，另用磁盘档案做过一次**只用于标注的 oracle 匹配**
（不是回放输入）：

- 51 张与 `TRACKS/HILLS/TR0.QFS` 解码结果一致；
- 10 张与 `TRACKS/HILLS/SKY.QFS` 一致；
- 这些 QFS/解压 FSH 的起始字节在 `ready1.bin` 里搜不到；HILLS `TR0.QFS`
  原始压缩流起始 16 字节在 dump 中 0 次命中。

因此现有 dump 不可能凭“只读内存”还原 76 张纹理：GPU image 像素在显存，
CPU staging 已释放，游戏侧也没留下这 51 张 TR0 源贴图的线性/索引副本。
这是数据边界，不是解析器缺口。

## 5. 验收结论（当前，诚实）

| 项 | 现状 |
|---|---|
| 地址空间/模块/驱动基址 | ✅ 已能由 dump 推断并量化缺口 |
| 两个顶点环 | ✅ 可读取、校验、导出 100000×40 B |
| 只读内存导出完整 76 张贴图 | ❌ 现有 `ready1.bin` 仅 3 张原始字节 + 1 张 FSH 可还原 |
| 只读内存恢复 575 draw 顺序/状态 | ❌ 仅 478 个 draw 范围命中；帧流是相邻帧且缺 97 个；无 descriptor→image 映射 |
| 只读内存输出与 `ready1` 4K 一致 | ❌ 未达成；现有保证依赖 `.rdc` + `.xml` |
| 完整进程 dump 工具 | ✅ `full_dump.py` |
| 新快照格式/回放器 | ⏳ 下一步（见 §6） |

## 6. 下一步：新快照必须同时满足的“内存”条件

不把 RenderDoc 的任何数据作为输入。为新采集的帧提供一个**内存内帧日志**：

1. 由项目自己的 32 位 THRASH 驱动在进程堆里维护 CPU shadow：
   - `talloc/tupdate/treset` 的 RGBA 像素（每 handle 一份，tupdate 时更新）；
   - 每一帧的 draw journal（规范化后的三角形/索引、当前纹理 handle、THRASH
     state 快照、tint、frame id、pass/layer id）；
   - 帧边界在 `pageflip` 之后把上一完整帧置为 stable，并分配/翻转 journal。
2. `NFS4_MEMORY_SNAPSHOT=<path>` 在下一个 `pageflip` 边界触发 `full_dump`
   等价遍历，把**整个虚拟地址空间 + 模块表**写出；journal 自己就在 dump 的
   堆内存里，带 magic、长度和校验和，供回放器扫描定位。不写 XML，不调用
   RenderDoc，不把纹理从单独文件带入。
3. `memory-replay`（Rust，`nfs4-tools` 新 bin）：
   - 读 `.bin/.ranges/.modules`（或合并的 `.nfsm`）；
   - 扫描 journal magic → 验证 frame id 与顶点环一致；
   - 将 frame journal 转成现有 `frame_replay` 的 pipeline/push/set 模型（或
     等价的自有 headless Vulkan 管线），重建 3840×2160 帧。
4. 与同时刻 RenderDoc 抓帧做 oracle 对比只用于验收；输入侧不得出现抓帧
   文件。验收口径仍用 `compare.py` 的 MAE/SSIM/HUD 几何。

在完成 1–3 前，`memory-replay` 不能声称“已完成”；现有 `frame_replay` 的
4K 逐字节结果仅证明渲染语义模型正确，不证明只从内存可重建。

## 7. 复现命令

```bash
# 完整进程 dump（游戏运行中；按镜像名或 PID）
python tools/memory_recon/full_dump.py nfs4.exe --out build/rdc/full

# 对已有 ready1 证据做内存审计
python tools/memory_recon/analyze_ready1.py

# 旧抓帧语义回放（还是 capture-driven，不是内存回放）
cargo run -p nfs4-tools --bin frame_replay -- \
  --manifest build/frame/ready1/manifest.json \
  --out build/recon/frame_576.png
```

## 8. 关键可证伪数字

| 数字 | 证据 |
|---|---|
| 170 ranges / 178,159,616 B / 最高 VA `0x10028000` | `ready1_memory_audit.json` |
| 驱动基址 `0x6B7C0000` 不在 dump | IAT `0x9E801C` → `0x6B7DDDB0` − RVA `0x1DDB0` |
| 2×4,000,000 B 环；16,459/16,920 顶点不同 | ring SHA-256 与逐顶点比对 |
| 478/575 draw 范围命中；缺 409..505 | 全 dump 单遍 draw token 扫描 |
| 39/39 个 60 B push 负载出现 | 逐字节搜索 |
| 600 token 内存帧流：首 573 个和 16920，前缀 409 | `0xB609480` 窗口 |
| 有效 FSH 1 个 / 40 entries；7062 精确还原 | SHPI 全校验 + RGBA4444 量化 |
| 仅 3 张 mip0 原始字节命中（6034 平凡） | 76 张逐一搜索 |

---

## 9. R2：内存帧日志与 `memory_replay` 已跑通（本轮新增）

### 9.1 新采集方式的定义

不再把 RenderDoc 的 XML/RDC 作为输入。32 位 THRASH 驱动在进程内存中维护：

- 帧边界上的逻辑状态 baseline（THRASH state map、clear/fog/alpha/depth、renderer
  view key/flags/logical rect/hud-fit/scissor、MSAA/anisotropy、全部 live texture
  的 CPU shadow）；
- 上一帧基线到本帧 `EndFrame` 之间的有序 THRASH 级事件（setstate、settexture、
  talloc/tupdate、draw mesh、overlay 切换、hud-fit/gamma/perspective 等）。

`NFS4_MEMORY_SNAPSHOT=<path>` 打开记录器。外部创建 `<path>.trigger` 后，驱动在
下一个 `present` 边界：

1. 先给当前这一帧请求 `capture_frame(<path>.live.png)`（仅用于对拍，不进重放输入）；
2. 结束该帧；
3. 把 baseline + 事件写入 `<path>`（magic `NFS4MEMJ`，v1），并写 `.done`。

重放器 `crates/nfs4-tools/src/bin/memory_replay.rs` 只读 `<path>`：

- `load_snapshot` → 在隐藏 Win32 窗口上创建真实 `ThrashDriver`（`new_win32`）；
- 重新创建 baseline 的 texture slots、状态与 renderer 状态；
- 按顺序调用同一个 `ThrashDriver` 方法执行所有 recorded events；
- 通过 `capture_frame` 把**本帧** 3840×2160 PNG 写出。

因此 4K 纹理、全部 draw 顶点/索引、状态和顺序都来自内存快照，不需要
`ready1.xml`/`ready1.rdc`/`frame.json`/`manifest.json`。

### 9.2 实测结果（历史；MSAA 初始化顺序修复前）

> **后记（2026-12-18）**：下表是 §11.2 修复之前的结果。当时 `memory_replay`
> 在创建 Renderer 之后才设置 MSAA，实际以默认 4x 重放而 live 是 8x；修复后
> 同帧 live-vs-replay 为 **0 差**。本表保留为历史记录，不是当前验收值。

在 `build/game_test` 测试副本、项目自己的 32 位 `vulkana.dll` 下实测：

| 快照 | 内容 | draw | 顶点 | 4K 内存重放 vs 同帧 live PNG |
|---|---|---|---|---|
| `menu.mfs` | 主菜单 | 346 | 1,785 | MAE **0.000392**，max 17，非零差 4,808 px（0.0580%） |
| `raceold.mfs` | HILLS 起跑格，历史录制键序列进入 | 7,448 | 25,536 | MAE **0.013847**，max 128，非零差 48,128 px（0.580%） |
| `raceauto.mfs` | 修正后的自动脚本再次进入 HILLS 起跑格 | 7,760 | 26,471 | MAE **0.013584**，max 128，非零差 47,580 px（0.574%） |

所有输出都是 **3840×2160 RGBA**。99.4% 以上像素逐字节相同（菜单 99.942%）。
差异只落在部分多边形/纹理边缘与小地图轮廓上，整图 MAE 小于 0.02/255；尚不是
逐字节 0，原因未完全钉死（优先怀疑 baseline 未覆盖的 renderer 持久字段或
readback/抗锯齿细节），必须继续收敛，不能称为 ready1 的最终验收。

![HILLS 起跑格：左为同帧 live 4K，右为只读 NFS4MEMJ 的内存重放](images/memory_replay_race_compare.jpg)

### 9.3 自动进入比赛：使用历史中真正常用的键序列

第一版自动脚本用 SendInput scan code + 自拼时间表，只走到 Opponent Car 的
普通菜单页。回溯此前工作记录后找到旧 `replay.py` 的实际序列：

```
Down, Left x4, Enter x2, Down x10, Enter
```

（18 个键，使用 Win32 `keybd_event` 虚拟键；相对时间 0.00/0.44/0.62/0.80/
1.37/2.48/3.59/5.76/5.95/6.12/6.29/6.47/6.64/6.81/6.98/7.16/7.59/8.94 s。）
新 `tools/memory_recon/auto_race.py` 已改为这条历史可用路径，并在新启动的进程中
验证：进入 HILLS (Celtic Ruins) 起跑格，成功触发 `raceauto.mfs` + 同帧 PNG。
完整序列、时间表、历史出处与易错点单独记在
[KEYBOARD_AUTOMATION.md](KEYBOARD_AUTOMATION.md)，避免再次回退到已失效的
SendInput scancode 版本。

### 9.4 本轮改动文件

- `crates/nfs4-gfx/src/memjournal.rs`（新增）：baseline/event 类型、序列化、
  recorder 生命周期与触发文件逻辑；
- `crates/nfs4-gfx/src/thrash.rs`：texture shadow、baseline make/apply、事件记录；
- `crates/nfs4-gfx/src/renderer.rs`：renderer 可视状态 baseline 与 MSAA/aniso 读取；
- `crates/nfs4-thrash-driver/src/gpu.rs`：记录器初始化、帧结束提交、HUD-fit/gamma/
  perspective 的直接 renderer 变更记录；
- `crates/nfs4-tools/src/bin/memory_replay.rs`（新增）：只读 `NFS4MEMJ` 的 headless
  4K Vulkan 重放；
- `tools/memory_recon/auto_race.py`（新增）：历史可用键盘序列的自动进入比赛脚本；
- `crates/nfs4-tools/Cargo.toml`：依赖 `nfs4-gfx`（关闭 sdl，直接用 Win32 headless
  窗口）。

### 9.5 当前验收口径更新

| 项 | 现状 |
|---|---|
| 只读 `NFS4MEMJ` → 3840×2160 PNG | ✅ 已跑通（3 个快照） |
| 内存重放 vs 同帧 live 4K | 🟡 MAE 0.0004–0.0138；非零像素 0.06–0.58%；非零误差 |
| 历史可用键盘脚本进入 HILLS 比赛 | ✅ 已复原并验证 |
| 读取 `ready1.rdc`/`ready1.xml`/`manifest` 的任何字段 | ❌ 重放器代码无此逻辑 |
| ready1 本体（旧内存 dump，零售驱动帧）逐字节一致 | ❌ 仍未达成：旧 dump 缺零售驱动 `.bss`、部分纹理、部分 command 记录（§1–§5） |

下一步优先级：

1. 把 0.57% 边缘像素差压到 0（检查 baseline 缺失的持久 renderer 字段 / 采样与
   MSAA state，或直接比较两进程的 draw 输出 hash 定位第一个不同 draw）；
2. 让触发器处理“当前帧”的完整边界，在 snapshot 内保存 `.live.png` 的 sha256
   和重放输入摘要；
3. 在完整内存 dump 上验证“只读 dump（非专用 .mfs）”的同一路径，并把 NFS4MEMJ
   区域做成可扫描的 dump embedded block；
4. 对 ready1 补充一个完整 dump / 合成帧采集，或者诚实保留 `ready1` 的覆盖缺口为
   blocked-by-input 而不伪造结果。

### 9.6 R2 追加：直接从完整进程内存 dump 读取

驱动在写完便利文件 `.mfs` 后，把同一份 `NFS4MEMJ` 字节保留在进程堆
（`LAST_SNAPSHOT`）。用 [full_dump.py](../tools/memory_recon/full_dump.py)
在同一次比赛快照之后抓取完整进程内存：

| 项 | 值 |
|---|---|
| 原始 dump | `build/rdc/full_race.bin`，**719,847,424 B**，887 ranges，105 modules，1.4 s |
| `NFS4MEMJ` | dump 内 offset `0xEF85020`，命中 1 次 |
| dump 内重放 | 帧 1435，7,576 draw，25,920 顶点，3840×2160 |
| 与 live 4K 对比 | **MAE 0.01378**，48,250 个非零差像素（0.582%），max 128 |

命令（`memory_replay` 自动识别独立 `.mfs` 或大内存 dump，并在 dump 中扫描
`NFS4MEMJ`）：

```bash
target/release/memory_replay.exe build/rdc/full_race.bin \
    --out build/recon/journals/rawrace.replay.png
```

这一次输入只有**完整进程内存 dump**；`rawrace.mfs.live.png` 仅作为同帧验收 oracle
参与 `compare_replay.py`，没有参与重放。其余残余边缘误差与 §9.2 一致（0.58%）。

### 9.7 一条命令复现（live → full dump → memory-only replay → 对比）

新增 `tools/memory_recon/live_capture.py`，把启动、历史键盘序列、触发快照、完整
进程 dump、停止游戏、raw-dump 重放和对比串成一条命令：

```bash
python tools/memory_recon/live_capture.py --name livecheck
```

2026-12-18 实测（`livecheck`）：

- raw dump：`build/rdc/livecheck.full.bin`，**719,486,976 B / 873 ranges / 105 modules**；
- dump 内 offset `0xEE4E020` 找到 `NFS4MEMJ`；
- 只读 raw dump 重放：帧 1434，7,599 draw，25,988 顶点，3840×2160；
- 同帧 live 4K 对比：**MAE 0.013391**，47,863 个非零像素（0.5771%），max 128；
- 脚本退出码 0（`--max-mae` 默认 0.05；`metrics.json` 仍如实记录非零差与 `rgb_exact=false`）。

## 10. R5：完整 dump 里的零售帧流（下一阶段入口）

在 `full_retail_race.bin`（加载原版 `vulkana.dll`）中，`scan_draw_tokens.py` 找到
**889 个 draw token**，其中最长连续主 pass 帧流：

- **538 draw**，`first/count` 严格首尾相接，顶点和 **30282**，从 0 到 30282；
- 后面紧跟固定的 `(99994, 6)` overlay token，再接 4 个 HUD 小 draw；
- 下一个帧流从 token 584 开始（305 draw 后中断，说明是未完成/下一帧）；
- 此帧流在内存中的 token 起点 VA `0xA0D9480`（首个 token 集群的较早下游）。

驱动全局 `0x72EE5AF8 = 0x08C4D000` 指向本帧的 4,000,000 B 顶点环；该环前
30282 个顶点有 966,696 个非零字节，索引 99994..99999 仍是合法 overlay 四边形。
这证明**完整 dump 不只是有顶点环，还保留了 retail 的整帧 draw 顺序编码**；
`ready1.bin` 中被截断的部分（§1、§3）正是从这里丢的。

仍未完成的是把该 token/状态编码翻译成带 pipeline/descriptor/push 语义的
可执行重放列表，以及取得该帧的全部纹理像素（GPU image 仍不在 CPU 内存）。
因此下一步不是再“猜 ready1 重放”，而是解码这份完整 retail dump 的内存帧流。

### 10.1 完整 retail dump 的纹理上限

用同一份完整 `full_retail_race.bin` 再搜 `ready1` 的 76 张内容贴图 mip0 原始
字节，只命中 **1579、6034、7062** 三张（16.1 s 全内存扫描）；高地址段的
driver/heap 并未补出其余 73 张。也就是说，即使原始进程 dump 的地址截断被
修复，零售驱动在 `tupdate` 后释放 CPU staging、保留的 GPU image 不在 CPU
可读堆里——**只读零售内存 dump 仍无法让 76 张纹理全回来**。

因此当前目标的剩余阻塞是输入性的：

1. 现有 `ready1.bin`（178 MB 子集）缺零售驱动 `.bss`、97 个 draw command 记录
   和 73 张纹理像素；
2. 事后抓一份完整 `ready1` 同帧的进程 dump 已不可能（进程/帧早已不存在）；
3. 新采集的完整 retail dump 仍缺 73 张 GPU-only 纹理，除非在抓帧前就用 hook
   增加 CPU shadow（那就不是对旧 `ready1` 的事后重建）。

要继续达成“ready1 4K 逐像素一致”，需要操作者提供以下之一：

- 允许把 `ready1.rdc` 的纹理像素/命令/状态作为输入（当前约束明确禁止）；
- 或提供一张**采集时就启用 CPU shadow 的完整同帧 dump**（不是事后抓）；
- 或接受当前已完成的替代验收：项目驱动在内存里保留 baseline + texture
  shadow + 事件，`memory_replay` 只读 raw dump 重建 3840×2160，MAE 0.0134–0.0138。

## 11. R6：同帧完整内存 dump + RenderDoc Vulkan 绘制抓帧（最终配对）

用户要求“完整抓内存的完整版，同帧抓 vulkan 绘制”。已用新增的
`tools/memory_recon/vulkan_capture.py` 一条命令完成（`--name pairfinal`）：

1. 通过 `renderdoccmd capture` 启动测试副本，进程级设置 RenderDoc Vulkan layer
   （`ENABLE_VULKAN_RENDERDOC_CAPTURE=1` + `VK_LAYER_PATH`，不改系统注册表）；
2. 用历史按键序列进入 HILLS 起跑格，发送 F12；等 RenderDoc 日志出现
   `Starting capture` 后写第一次 NFS4MEMJ trigger。第一次 fast-trigger 的
   snapshot 会落在 RenderDoc 捕获帧的前一帧；等 `.mfs.done` 后立即再写一次
   trigger，第二次 snapshot 才与 RenderDoc 捕获帧对齐（脚本默认
   `--advance-frames 1`；最终实测 snapshot `frame=1455` == `.rdc` 文件名
   `frame1455`）。这一步是必须的，见 §11.1；
3. 等 `.mfs.done` 与 `Written to disk` 的 `.rdc`，抓取完整进程内存；
4. 从 capture XML 的 `vkQueuePresentKHR` 取得 **event 30308 / PresentedImage
   15521**，在 qrenderdoc 的 RenderDoc Python 中保存该呈现 image 的 3840×2160
   PNG（`pairfinal.rdc_4k.png`）；
5. 只把 `pairfinal.full.bin` 交给 `memory_replay`（它扫描到 offset
   `0x1D557020` 的 NFS4MEMJ）；最后用 `compare_replay.py` 与 Vulkan present
   PNG 对比。

最终保留的一套产物：

| 产物 | 内容 |
|---|---|
| `build/rdc/pairfinal.full.bin` + sidecars | 完整进程内存：**877,256,704 B / 1064 ranges / 114 modules** |
| `build/rdc/pairfinal.rdc` + `pairfinal.xml` | RenderDoc Vulkan 抓帧，present event 30308，PresentedImage 15521，frame 1455 |
| `build/recon/journals/pairfinal.mfs` | NFS4MEMJ 快照（MSAA=8、anisotropy=16；frame 1455） |
| `build/recon/journals/pairfinal.rdc_4k.png` | Vulkan 抓帧的 present 4K PNG |
| `build/recon/journals/pairfinal.replay.png` | 只读 raw dump 的 memory_replay 4K PNG |
| `build/recon/journals/pairfinal.metrics.json`、`pairfinal.pair.json` | 对比和配对坐标 |

实测（`memory_replay` 只读 `pairfinal.full.bin`，找到 NFS4MEMJ offset
`0x1D557020`）：

| 指标 | 值 |
|---|---|
| 分辨率 | 3840×2160 |
| 事件重放 | 7,404 draw / 25,404 顶点 |
| MAE（8-bit 全通道） | **0.0** |
| 最大通道差 | **0** |
| 非零差像素 | **0 / 8,294,400**（rgb_exact=true） |
| 非零差中幅度 | 无；3840×2160 全部像素逐字节相同 |

这是**完整 4K 同帧 Vulkan 绘制抓帧 + 完整进程内存 dump 的配对验收**；不再依赖
旧 `ready1` 的截断子集。最终只读 `pairfinal.full.bin` 的 memory_replay 与
同帧 RenderDoc Vulkan present **逐字节 100% 一致**（MAE 0，最大差 0）。

最终 A/B 图（上排为 4K 全帧缩略，下排为相同坐标的 4K 裁切放大）：
[docs/images/memory_replay_ab_final.png](images/memory_replay_ab_final.png)

![A Vulkan 抓帧 vs B 只读内存重放](images/memory_replay_ab_final.png)

分图原图：`memory_replay_ab_A_vulkan_4k.png`（A）、
`memory_replay_ab_B_memory_replay_4k.png`（B）、
`memory_replay_ab_D_difference_heatmap.png`（D，差异热图）。
三合一总图（上排 A/B，下排 D + 统计色阶）：

![A/B/D 合成总图](images/memory_replay_ab_combined.png)

最终 D 图为零差异（全黑；底部带说明文字）。纯黑底二值掩码同样为全黑
（0 个差异像素）：
[images/memory_replay_ab_D_difference_mask.png](images/memory_replay_ab_D_difference_mask.png)

### 11.1 为什么曾经不是 100%：两个真实 bug（一个 MSAA，一个帧错位）

**最后 100% 一致不是一开始就有。** 两次小差分别来自两个非渲染算法 bug，
都已在代码里修掉；没有“RenderDoc 舍入”这回事。

#### bug 1：MSAA 设置晚于 Renderer 创建（1.6658% 几何/HUD 边缘差）

`memory_replay` 旧代码在 `ThrashDriver::new_win32(...)`（内部创建 Renderer、
冻结 pipeline 的 sample count）之后，才在 `apply_baseline` 里调用
`set_msaa_config(8)`。因此 live 用 **MSAA 8x**，重放却用默认 **MSAA 4x**；
所有几何/HUD 边缘的覆盖差异都来自这里。修复是把
`set_msaa_config(baseline.msaa_config)` 和 `set_anisotropy_config(...)`
移到 `new_win32` **之前**，先于 Renderer 创建。修复后与 in-process
live readback 做了一个独立实跑（`live_capture.py`，MSAA8/aniso16）：
**MAE 0.0，max 0，不同像素 0，rgb_exact=true**。

#### bug 2：内存快照与 RenderDoc 抓帧差一帧（天空 1 LSB）

修完 MSAA 后，与 RenderDoc present 的 4K 对比仍剩 **90,845 像素（1.0953%）**，
全在天空 (y=333..762)、全部差 **1 级**，MAE 0.0042478。当时误猜是 RenderDoc
舍入；进一步做了两个判别实验，证明它是**抓帧帧号错一位**：

- **连续两帧内存快照**（frame 1417 → 1418，同 baseline 重放）：仅天空不同，
  99,024 像素（1.194%），max 2，MAE 0.01194 → 天空的云/渐变每帧本身在变
  1–2 个 LSB；
- **比赛中（32 s）抓配对**：旧同步得到 RenderDoc HUD `TIME 0:16.43`，内存
  replay `0:16.42`；snapshot 写的是 `frame=2350`，而 RenderDoc 文件名
  `frame2351.rdc`（差 1）；全图差 10.13%。把 trigger 延后 20 ms 后，
  snapshot `frame=2296` == RenderDoc `frame2296.rdc`，对比 **MAE 0 / diff 0**。

原因：F12 → `Starting capture` 后立刻写 trigger，`NFS4MEMJ` 的 `.done`
握手确认的是捕获帧的前一帧。正确同步是：**第一次 `.done` 后立即再写一次
trigger，取紧接着的下一帧 snapshot**（`.mfs` 同路径覆盖；默认
`--advance-frames 1`）。最终 countdown 重跑：

```
snapshot events=8684 frame=1454   # 第一次（未用）
snapshot events=8684 frame=1455   # 第二次，与 RenderDoc frame1455 对齐
memory replay: frame=1455 size=3840x2160 draws=7404 verts=25404
MAE 0.0 / max_abs 0 / different_pixels 0 / rgb_exact=true
```

所以最终同帧同一对图的差为 **0 / 8,294,400**；A/B 像素完全一样，D 全黑。
之前文档中“RenderDoc 舍入”的判断是错的，已更正。

### 11.2 32 位 RenderDoc 抓帧的 LAA 注意点

在 MSAA 8x / 16x anisotropy 下抓帧会触发 32 位进程 2 GB 地址空间耗尽
（RenderDoc 日志 `Allocation failed for 7077888 bytes`）；`vulkan_capture.py`
会自动给测试副本 `nfs4.exe` 设置 `IMAGE_FILE_LARGE_ADDRESS_AWARE`（备份
`build/tmp/nfs4_before_laa.exe`）。没有 LAA 时把 MSAA/aniso 改成 0 可以抓，
但画面质量降低且 replay 与抓帧差更大（MAE 0.116 / 8.0% 非零）。有 LAA 后
MSAA8/Aniso16 的全质量 4K Vulkan capture 正常完成（当前 `pairfinal.rdc` 153 MB）。
