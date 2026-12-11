# AGENTS.md — 给 AI / 人类协作者的工程约束

本文件是仓库的“硬约束 + 工作流 + 当前交接”。**开始任何工作前先读本文件、README 与
`docs/ASSET_FORMATS_STATUS.md`**；涉及图形先读 `docs/THRASH_API.md`。

## 0. 任务边界

目标：用 Rust 从原版 `nfs4.exe`（Need for Speed 4: High Stakes，PC 4.50 系）
重建可玩的跨平台游戏，复用玩家自有资源，图形统一 Vulkan（THRASH ABI），输入 SDL3。
平台：Windows 10/11 x64、macOS 26+ Apple Silicon（KosmicKrisp ICD）、Ubuntu 26.04+ x64。

**不是目标**：分发游戏数据；把原版 exe 静态重编译后整包提交；用 wgpu/vulkano 替换
手写 Vulkan；为“跑起来”而伪造资源格式。

## 1. 环境事实

| 项 | 值 |
|---|---|
| 原版游戏 | `E:\NFS4`（**只读**，禁止修改/删除/重命名） |
| IDA Pro | `C:\Program Files\IDA Professional 9.4\idat.exe`（9.4，licence 已装） |
| Rust | 1.98+，已装 targets：`x86_64-pc-windows-msvc`、`aarch64-apple-darwin`、`x86_64-unknown-linux-gnu` |
| 构建依赖 | CMake ≥3.20、MSVC/Clang、Ninja；SDL3 由 crate 源码静态构建 |
| 网络 | 需要时 `http://192.168.3.251:8888`；cargo 使用 rsproxy |
| 当前验证机 | Windows 11 + RTX 4090（Vulkan 1.4 驱动） |

## 2. 仓库地图与所有权

```
crates/nfs4-vfs     容器层：BIGF/VIV、QFS、大小写不敏感路径
crates/nfs4-assets  格式层：FSH、FRD、FCE、BNK/ASF、track 高层组装
crates/nfs4-gfx     图形层：Vulkan 后端 + THRASH 兼容 API（禁止引入场景图；
                    架构目标名 nfs4-render，改名在 P5 之后执行）
crates/nfs4-audio   音频层：确定性混音器、采样级事件队列、BNK 适配、SDL3 设备
crates/nfs4-engine  玩法层：相机、场景、CPU 变换、加载、循环
crates/nfs4-tools   资源 CLI（dump/extract/inspect）
crates/nfs4         应用入口（SDL3 窗口/输入/命令行）
re/ida/             IDA 数据库与导出物（可复现，不含 exe/dll）
tools/ida/          无头 IDA 脚本
tools/research/     Python 研究原型与证据（不参与 release 构建）
docs/               文档；docs/research/ 为逐仓库调研
```

并行协作时按目录划分所有权；**不要**在别人的 crate 里做格式化重构。
所有提交前跑 `cargo fmt`、`cargo clippy --workspace`（至少 `cargo build` + `cargo test`）。

## 3. 铁律（违反即回滚）

1. **绝不提交游戏数据**：`nfs4.exe`、`eacsnd.dll`、`vulkana.dll`、`DATA/**`、任何
   `.VIV/.QFS/.FSH/.FRD/.FCE/.BNK/.ASF/.TGA/.MAD` 原版文件。`.gitignore` 已覆盖；
   发现漏网立即加规则。
2. `E:\NFS4` 只读。需要实验时复制到 `target/tmp/` 或 `tools/research/work/`。
3. **Vulkan 必须是裸 API，目标 1.3**：`ash` 0.38（headers 1.3.281）+ 显式对象，
   实例 `apiVersion=1.3.0`；不引入 wgpu/vulkano/render graph。
   着色器离线编译为 SPIR-V（`naga` 在 build.rs），运行时不带编译器。
4. **THRASH ABI 是契约**：`Rvx` 必须是 32 字节 `x,y,z,rhw,color,specular,u,v`；
   屏幕空间、y 向下、`rhw=1/w`。改布局必须同时改单测、`docs/THRASH_API.md`、
   着色器 location 与 `nfs4-gfx/src/renderer.rs` 的顶点属性表。
5. **格式结论必须可证伪**：新增解析器要能“读到精确 EOF/条目边界”，并在
   `docs/ASSET_FORMATS_STATUS.md` 标注 VERIFIED / INFERRED / UNKNOWN 及证据。
6. 不复制参考项目代码。HighStakesRE 是 GPL-3.0；OpenNFS/NFS3 等亦有许可约束，
   只借鉴格式与算法，引用到 `docs/REFERENCES.md`。
7. 状态文档必须诚实：`README.md` 的状态矩阵是验收口径，不许把“能编译”写成“已完成”。
8. **INI 弃用，配置一律 YAML**：本项目自己的配置只用 `nfs4.yaml` / `--config`。
   原版 `TR.INI`/`TRN.INI` 只允许在首次导入时解析一次并写成
   `cache/env/<TRACK>.yaml`，运行时只读 YAML；`nfs4.ini` 属于原版 exe/驱动，本项目不读。
   新增配置一律 YAML，PR 里出现新的 INI 配置即拒绝。
   **例外（必须遵守）**：`SAVEDATA/` 是原版玩家数据（config.dat、DB/*.CDB、
   RECORDS.DAT、ghost.gst、replay.rp4、CARS、CARSPECS），按原版二进制格式读写，
   不得迁移到 YAML；详见 `docs/SAVEDATA.md`。
9. **反编译优先**：游戏逻辑以 `re/decompiled/` 的 Hex-Rays 参考源码为准（该目录与
   `re/ida/bin/drivers/` 均为零售/第三方二进制衍生内容，已 gitignore，不提交）；Rust 移植遵守 `docs/PORTING.md`，
   地道、标准、可测试，禁止伪代码直译。原函数地址写进注释/文档。
10. **体验不缩水**：目标是 1:1 原版体验，可增强不可删减。原版真机截图基准在
   `docs/images/reference/`，渲染/玩法改动必须与其对照。

## 4. 常用命令

```bash
# 构建 / 运行
cargo build --release
cargo run --release -- --game E:/NFS4 --track UK
cargo run --release -- --frames 60 --screenshot build/frame.png

# 质量门
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings   # 逐步收紧
cargo test --workspace

# 资源探针（研究原型，需 Python 3）
python tools/research/viv.py verify
python tools/research/frd.py DATA/TRACKS/UK/TR.FRD
python tools/research/fsh.py --png out/ DATA/TRACKS/UK/TR0.QFS

# IDA 无头（自动分析 + 导出；约 60–120 s）
"/c/Program Files/IDA Professional 9.4/idat.exe" -A \
  -S"D:\GitHub\nfs4\tools\ida\export_re.py" \
  -L"D:\GitHub\nfs4\re\ida\out\ida.log" \
  "D:\GitHub\nfs4\re\ida\bin\nfs4.exe"
```

## 5. IDA 无头工作流（必须遵守）

- 数据库：`re/ida/bin/nfs4.exe.i64`（已生成）。**不要重复自动分析**；新脚本直接
  `idat -A -Sscript.py existing.i64` 打开旧库，节省 2–3 分钟。
- 脚本契约：`ida_auto.auto_wait()` → 做事 → `idc.qexit(0)`；每段用 `try/except`
  包裹，失败不能拖垮整批；输出 JSON 到 `re/ida/out/`，不要打印大段文本。
- Hex-Rays 只在必要时用（80 个种子已导出到 `re/ida/out/pseudocode/`）；
  批量反编译先按字符串/xref 筛函数，再 `ida_hexrays.decompile(ea)`。
- 已知关键地址（4.50，imagebase `0x400000`）：
  - `0x0055A580`：THRASH 驱动加载器（33 次 `GetProcAddress`）；
  - `0x005AA4C0..0x005AA770`：33 个 `_THRASH_*@N` 名字字符串；
  - `0x0059A770` `ThrashDriver`、`0x0059A790` `\thrash.ini`、`0x0059A79C` `THRASH`；
  - 玩家物理相关地址见 `docs/research/repo-survey-nfs4.md`（OpenNFS 交叉引用）。
- 下一步优先反编译：赛道绘制路径（UV 生成）、eacsnd 混音契约、`TEXT/CDB` 生涯表。
- IDA MCP 插件不能在 `idat -A -S` 下工作（主线程被脚本占用）；批量用纯脚本，
  需要交互再开 GUI `ida.exe -S ...`。

## 6. 图形层不变量（踩过的坑）

1. **描述符**：采样图与采样器是两个 binding（`SAMPLED_IMAGE` + `SAMPLER`），
   UBO 是第三个 binding 且为 `UNIFORM_BUFFER_DYNAMIC`。绑定时必须给 dynamic offset，
   否则 NVIDIA 驱动直接段错误（已发生并修复）。
2. **坐标**：`glam::camera::rh::proj::vulkan::perspective` 输出 y 向下 NDC；
   `Rvx::from_clip` 用 `(0.5 + ndc.y*0.5)*height`。改任一符号都会上下颠倒。
3. **RHW**：着色器 `w = 1/rhw`（保留负号，用于近平面裁剪），
   `gl_Position = (ndc.x*w, ndc.y*w, z*w, w)`。
4. **顶点环**：每帧 `push_vertices` 一次，多个批次只 push indices + `draw_range`；
   uniform ring 每帧 4096 draw，超限会丢 draw 并告警。
5. **截图**：`--screenshot` 在同一条 command buffer 里把 swapchain image
   转到 `TRANSFER_SRC` 回读，再转回 `PRESENT_SRC`；PNG 通道序按 swapchain 格式翻转。
6. 纹理上传时自动生成 mip 链（linear blit，最多到 1x1），sampler 使用
   mipmap linear / max_lod 12；FSH 源数据仍是单 mip，远景质量由此改善。
   `tupdate`/`tupdaterect` 只更新 level 0，mip 链会暂时过期（HUD/贴图更新场景可接受）。

## 7. 资源层不变量

- VIV：`BIGF` 大端；条目 `offset,size,name\0` **无对齐**；`dataStart == align4(dir_end)`。
- QFS：`10 FB` + u24 大端长度；命令字 <0x80 / <0xC0 / <0xE0 / 0xFC 四段；
  offset 是“距离输出末尾 +1”；允许重叠拷贝。
- FSH：`SHPI`, `numEntries`, 条目 8 字节；entry header 16 字节；
  `code>>8` 是到下一个附件的**相对偏移**；调色板是附件（0x2D ARGB1555）；
  无 DXT、无 mip。
- FRD：`nBlocks = u32@0x1C + 1`，`((numVRoad+7)/8)==nBlocks`；块头 1512 字节；
  多边形 13 字节，`texture & 0x7FF` 是 FSH 索引；chunk 6 是**地面/道具细节层**
  （UK 1 323 个多边形：路面色块 + 树/围栏 billboard，低 bits 指向 HZ/MSC2 1×1
  色块），不是地平线；默认已渲染（HZ 批次带 depth bias），天空由 TR.INI 渐变承担；
  `XObjHeader.nPolygons` 在 **+44**（不是 +40）；对象类型 3/6 有额外前缀。
- FCE：头 8248 字节；三角形 56 字节；顶点索引是部件内局部索引；
  部件表只有前 `nParts` 项有效（B911 的 20–23 是脏数据）。
- 所有解析器必须拒绝越界计数（见各文件中的 sanity limits），不得 panic。

## 8. 当前交接（按优先级）

1. `nfs4-tools` 已落地 `viv-list/viv-extract/fsh-png/track-info/car-info/
   track-obj/car-obj/bnk-info/bnk-wav/asf-wav/text-dump/verify`；`verify` 在 1,279 个原版文件上
   全量跑通（1.6 s，含 18,904 条本地化字符串）。后续补 `--verify` 的更细粒度报告。
2. THRASH：`clip`/`readrect`/`writerect`/`tupdate`/`tupdaterect`/`treset`/
   `lockwindow/unlockwindow` 已实现；`--selftest` 验证 writerect→readrect 与
   lockwindow→unlockwindow 回读。`setstate/getstate` 已按原版 ID（texture=1/cull=2/
   depth=4/filter=7/alpha=10/fog=21/alphaTest=36/zwrite=57/guard=63）+ stage 高 16 位
   记录；剩完整状态语义（光照/逐顶点雾/纹理 stage）对照 `vulkana.dll` 48 导出。
3. 赛道表现：TR.INI 天空渐变 + 太阳 + 距离雾已接；`SKY.QFS` 云层已加载但合成
   语义待还原。下一步道具动画/LOD，以及从 IDA 恢复精确 UV（绘制路径反编译）。
4. 车辆：FCE + TGA 已渲染车身；下一步轮/内饰/损伤/LOD、`carp.txt` 参数、OpenNFS 物理移植。
5. 音频：BNK/ASF + EA ADPCM 已在 Rust 解码（与参考逐字节一致）；下一步 MicroTalk(codec 9)、SDL3 音频回调、3D/引擎声混音。
6. 平台：macOS 26 + KosmicKrisp 实机、Ubuntu 26.04 + lavapipe CI 截图回归。

## 9. 完成定义（Definition of Done）

一个改动只有同时满足以下条件才算完成：

- `cargo build --workspace` 与 `cargo test --workspace` 通过；
- 涉及渲染的改动附一张 `--screenshot` 产出的 PNG（提交到 `docs/images/` 或 PR）；
- 涉及格式的改动更新 `docs/ASSET_FORMATS*.md` 的置信度与证据；
- 涉及 ABI/平台的改动更新对应文档与 `README.md` 状态矩阵；
- 不新增对游戏数据的依赖，不引入未声明的第三方二进制。
