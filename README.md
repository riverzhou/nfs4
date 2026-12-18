# NFS4 — Need for Speed: High Stakes 的 Rust 跨平台重建

用 **Rust** 重建 *Need for Speed 4: High Stakes*（1999，EA/Watcom，`nfs4.exe` 4.50 系列），
直接复用玩家自有的原版资源：VIV/QFS/FSH/FRD/FCE/BNK/ASF。
图形统一走 **Vulkan**，图形接口实现为 **NFS4 Vulkan Thrash Driver**（与原版 `d3da.dll`
同一套 `_THRASH_*@N` ABI），输入用 **SDL3**。
目标平台：Windows 10/11 x64、macOS 26+ Apple Silicon（KosmicKrisp）、Ubuntu 26.04+ x64。

> **想快速了解现状？** 先读 [docs/STATUS.md](docs/STATUS.md) —— 一页纸说明四个参考视角的
> 当前数值、三个子目标的达成情况、剩余六项残差的根因，以及"区域均值看不到内容"这个判断盲区。

> **许可证：GNU GPL v3.0 或更新版本**（见 [LICENSE](LICENSE)）。

> **本项目不附带任何 EA 游戏数据。** 需要你自己合法持有的 NFS4 安装目录（含 `DATA/`）。
> 仓库里的 `re/ida/bin/nfs4.exe`、`eacsnd.dll` 等仅是本机分析用的临时副本，已被 `.gitignore` 排除。

![UK 赛道 + B911：原版 TR.FRD/TR0.QFS + CAR.VIV 实时加载，Vulkan THRASH 渲染](docs/images/uk_car.png)

*上图不是截图重制：赛道 52,795 个三角形 / 169 张 FSH 纹理来自 `E:\NFS4\DATA\TRACKS\UK`，
B911 车身的 1,818 个三角形与 `car00.tga` 车漆来自 `DATA\CARS\B911\CAR.VIV`，
HUD 来自 `FEART/HUD.QFS` + `GAMEART/HUD1.POS`；天空渐变、太阳与雾来自同目录的 `TR.INI`（`[strip] hrzSkyTopColor/hrzEarthBotColor`、
`[fog] fogColor/fogDensity`）；全部由本项目 Rust 解析器解码后经自写 Vulkan 管线绘制
（1080p，未后期处理）。*

---

## 现在能跑什么

```bat
:: Windows（需要已安装 Rust + MSVC + CMake；首次构建会从源码编译 SDL3）
cargo run --release -- --game E:\NFS4 --track UK --car B911
```

`--car <NAME>` 选择 `DATA/CARS/<NAME>` 的车辆（默认 `B911`），`--no-car` 关闭。

```bash
# Linux / macOS
cargo run --release -- --game /path/to/NFS4 --track UK
```

窗口内：

| 输入 | 作用 |
|---|---|
| `W A S D` | 前后左右移动（自由相机） |
| 鼠标 | 转向 |
| `Space` / `Shift` | 上升 / 下降（`Shift` 同时加速） |
| `F11` | 全屏切换 |
| `Esc` | 退出 |
| `--frames N --screenshot out.png` | 渲染 N 帧后把最后一帧写成 PNG（CI/验收入口） |
| `--car B911` / `--no-car` | 在起点生成原版车辆 / 关闭车辆 |
| `--selftest` | 运行 `writerect → readrect` 回读自测并退出 |

资源验收 CLI（`cargo run -p nfs4-tools -- ...`）：

```bash
nfs4-tools viv-list E:/NFS4/DATA/CARS/B911/CAR.VIV
nfs4-tools viv-extract E:/NFS4/DATA/CARS/B911/CAR.VIV build/b911
nfs4-tools fsh-png E:/NFS4/DATA/TRACKS/UK/TR0.QFS build/uk_tex
nfs4-tools track-info E:/NFS4 UK
nfs4-tools car-info E:/NFS4 B911
nfs4-tools track-obj E:/NFS4 UK build/uk_obj   # OBJ + MTL + 169 张 PNG
nfs4-tools car-obj E:/NFS4 B911 build/b911_obj # 车身 OBJ + 车漆 PNG
nfs4-tools bnk-info E:/NFS4/DATA/AUDIO/SFX/ENGINE.BNK
nfs4-tools bnk-wav  E:/NFS4/DATA/AUDIO/SFX/GEN.BNK 5 build/gen.wav
nfs4-tools asf-wav  E:/NFS4/DATA/AUDIO/MUSIC/GAME1.ASF build/game1.wav
nfs4-tools text-dump E:/NFS4 ENG --out build/text_eng.txt
nfs4-tools verify   E:/NFS4   # 全量资源校验（1,279 个文件，约 1.6 s）
```

不带 `--track` 时进入内置的棋盘格调试场景；带 `--track` 但没有找到游戏目录时只打印警告并回退。

---

## 完成度（真实状态）

这是长达数年的工程量，本仓库给出的是**可验证的地基**：逆向流水线、资源格式、图形驱动、
平台层与一条真实赛道的端到端渲染。下面按子系统标注 **已实现 / 部分 / 未开始**，不夸大。

| 子系统 | 状态 | 证据 / 说明 |
|---|---|---|
| IDA Pro 9.4 无头分析 | ✅ 已实现 | `tools/ida/export_re.py`：6,369 函数、5,932 字符串、14,160 调用边、80 个 Hex-Rays 种子函数 → `re/ida/out/` |
| THRASH ABI 还原 | ✅ 已实现 | 48 个导出（含 `@N` 参数）、33 个零售 `nfs4.exe` 实际解析、`thrash.ini` 加载链、状态机、`RVX`/`RendererTexture` 布局 → [docs/THRASH_API.md](docs/THRASH_API.md) |
| vulkana.dll 全量逆向 | ✅ 已实现 | 1,525 函数反编译（17 asm 兜底）、1,666 字符串、THRASH 全套导出；SPIR-V 反汇编出雾/alpha/gamma/depth bias/仿射 UV → [docs/VULKANA_RE.md](docs/VULKANA_RE.md)、[docs/VULKANA_SHADERS.md](docs/VULKANA_SHADERS.md) |
| eacsnd.dll 全量逆向 | ✅ 已实现 | 296 函数（0 失败）、19 导出；serve/混音线程/延迟/8 回调契约 → [docs/EACSND_RE.md](docs/EACSND_RE.md)、[docs/AUDIO_CALLSITE.md](docs/AUDIO_CALLSITE.md) |
| BIGF/VIV 容器 | ✅ 已实现 | `nfs4-vfs`；92/92 容器、2,827 条目精确解析 |
| QFS 解压 | ✅ 已实现 | 317/331 个 `.QFS`（其余是占位/非 QFS），LZ77 变体 |
| FSH 纹理 | ✅ 已实现 | `SHPI`，5 种像素格式 + ARGB1555 调色板；UK 169/169 张解码并上传 |
| TR.FRD 赛道几何 | ✅ 已实现 | 29/29 文件解析到精确 EOF；UK 27,093 多边形 → 52,795 三角形、124 个纹理批次 |
| 赛道调试 | ✅ | `debug.start_s` 可把车/相机放到 VRoad 任意弧长位置，便于逐段核对（`NFS4_TRACK_CHUNKS` 可过滤 chunk） |
| 赛道对象 | 🟡 部分 | 对象类型 2/3/4/6 全部参与渲染（3/6 按静态处理，动画未播）；起点 +310 三角形、+26 批次 |
| 赛道 chunk 语义 | 🟡 部分 | 11 个 chunk 已统计；6=地面细节/树（1×1 色块+depth bias，已默认渲染）、7=植被/围栏、5=树、4=道路/地形；`NFS4_TRACK_CHUNKS` 可调试过滤 |
| 实机取证 | ✅ | RenderDoc 抓帧（569 draw/16,956 顶点、全管线 `cull=NONE`、RGBA8+mip、4K 目标）+ 只读内存 dump（车模型与磁盘一致、132 B 运行时三角形布局）+ 窗口抓图；详见 `docs/LIVE_CAPTURE.md` |
| 抓帧重建（专项） | ✅ 第一版 | 用 `ready1.bin` 的第二块顶点环 + 抓帧 initial contents 的纹理 + **自写 WGSL（naga 离线编译）**，headless Vulkan 1.3 重放 **576 draw / 16,926 顶点**；与 `thumb1.png` 全图 **MAE 2.554 / SSIM 0.993**，天空 1.98、路面 1.92、车 2.49，HUD 边框 ≤1 px；剩余 HUD 高频 4.42。见 [docs/FRAME_RECONSTRUCTION.md](docs/FRAME_RECONSTRUCTION.md) 与 `docs/images/frame_recon_2048.png` |
| 内存回放器（专项） | ✅ 同帧 RenderDoc Vulkan 4K 与 live 4K 均逐字节一致 | `vulkan_capture.py` 一次完成：历史键盘序列 → F12 RenderDoc Vulkan 绘制抓帧 → **877 MB 完整进程内存 dump**（含 NFS4MEMJ）→ `memory_replay` 只读 raw dump 重建 **3840×2160 / 7,404 draw / 25,404 顶点**。两个修复：① MSAA 设置必须在 Renderer 创建前（否则 live 8x vs replay 默认 4x，曾差 1.6658% 边缘）；② RenderDoc 首个 trigger 的 snapshot 差 1 帧（曾表现成天空 1 LSB）；`.done` 后再 trigger 一次（默认 `--advance-frames 1`），snapshot frame **1455 == RenderDoc frame1455**。最终与同帧 RenderDoc 4K present：**MAE 0、max 0、diff 0、rgb_exact=true**（8,294,400/8,294,400 像素相同）；同配置 live readback 也 0 差。**旧 `ready1.bin` 仍只覆盖 0x400000..0x10028000、驱动基址 `0x6B7C0000` 不在 dump、478/575 draw token、仅 3 张原始贴图+7062 FSH 可还原，所以 ready1 本体未达成**；不得把 capture-driven `frame_replay` 的 MAE 当成内存回放结果。见 [docs/MEMORY_REPLAY.md](docs/MEMORY_REPLAY.md) |
| 语义内存字典（P0） | 🟢 已开始 | `docs/memory_symbols.yaml` + `nfs4-memory`：28 个 scalar、Racer（stride 0xAD4，15 字段）、CameraPose、4 张指针表；`nfs4-tools dump_state` 从 877 MB 完整 dump 纯 Rust 提取 numbers-only JSON（ASLR 用模块基址 + RVA，0 missing），`docs/data/pairfinal_state.json` 是 oracle；证据/置信度/UNKNOWN 清单见 [docs/MEMORY_MAP.md](docs/MEMORY_MAP.md)。不是逐 tick oracle（full dump 在 frame 1455 帧日志之后才抓）；另有帧级 `NFS4GST1` sidecar（`<snapshot>.mfs.gstate`，`dump_state --gstate`），live 实测 `.done frame` == blob frame（1435）、full dump 晚 16 tick（452→468）、0 missing |
| 状态桥（P1） | 🟢 已开始 | `nfs4-memory::bridge::RetailRaceView` + `nfs4_engine::HudRaceView` + `nfs4 --state-json` + `nfs4-tools state_bridge`：对 `pairfinal` 起跑格严格比较 `LAP 1/2`、`POSITION 8/8`、8 racer、`laps=2` 四项全 PASS；time/best/speed/countdown 无 dump 对等字段只报 INFO。bridge 抓到并修掉一个真实发车格 bug（对手原来默认在玩家身后 → position 1/8；改为前方 7 槽×13.85 m，对应 pairfinal `road_node` 1065→1086）。详见 [docs/MEMORY_MAP.md](docs/MEMORY_MAP.md) §8 |
| 参考图验收 | 🟡 部分 | 三机位原生 2730×1536 逐像素（0–255 平均绝对差）：**S1 20.833、S2 18.518、HUD 19.113**（均值 19.71；含 35 棵手工放置的树、远景全景背板与逐配置校准）；另有抓帧同帧一致性 `configs/capture.yaml` **18.831**；回归守门 `scripts/check_reference_metrics.sh`（容差 0.05，三张全绿）；机位用**坐标下降**扫过 (前后/横向/高度/俯角/FOV) 五维，并逐项对齐 HUD 面板的边框线宽（`w/640`）、透明度和表盘美术；残差已归因：`uk_road` 的最大逐格差来自**机位看不到的那片山坡**（FRD 完整解析、`trailing=0`，是机位取舍而非丢数据；机位在 0.005 rad 内即最优）；地平线带的树木已由全景背板补足一部分、`uk_tunnel` 已修正到真正的隧道机位（弧长 2390），洞壁已按贴图族 `GLB` 提亮（墙面 47→70，视角 19.250→18.518），但离参考的 147 仍差一半、缺零售的暖灰灯光渐变、`uk_hud` 镜内与远景缺树/城堡、三图的 HUD 文字受 FFN 字形限制；参考的天空**有**柔和阴云，而 `SKY.QFS` 的云卡是**硬边矩形**，两种云方案实测都更差，故不画（见 `docs/VISUAL_GAPS.md` R540/R541）。差异图见 `docs/images/triptych_*.png`，逐项状态见 `docs/HUD_ALIGNMENT.md` 与 `docs/VISUAL_GAPS.md` |
| 菜单（P4 预览） | 🟡 部分 | `.MNU` 已解析（`mnu-info`）并能按数据坐标渲染页面（slider/button/cascade，`--menu`）；文本 id（kEnum→TEXT 索引）已还原，菜单页显示真实本地化字符串； `--menu`：FFN 字体居中标题/提示/赛道车辆，Enter 进入；HUD 自动隐藏。原版 `MNU`/`FEART` 菜单资源尚未接入 |
| 质量门 | ✅ | `cargo fmt --check`、`cargo clippy --workspace --all-targets`（0 warning）、76 tests、selftest、verify、`verify_platform.sh` 全绿 |
| 全量资源校验 | ✅ 已实现 | `nfs4-tools verify`：1,279 文件 → 92 VIV / 2,827 成员 / 317 QFS / 7,267 FSH / 4,020 FRD 块 / 1,033,516 多边形 / 7,175 BNK 槽 / 23 ASF / 19 赛道 / 23 车 / 18,904 条本地化字符串，全部通过 |
| 批量导出（转换工具） | ✅ 已实现 | `viv-extract`、`fsh-png`、`track-obj`、`car-obj`：UK → 52,795 面 OBJ + 169 PNG，B911 → 1,818 面 OBJ + 车漆 |
| FCE 车辆网格 | 🟡 部分 | B911 完整车身/车轮/涂装正确渲染（UV 修复，1,818 三角形）；损伤/LOD/多涂装/内饰细节待接 |
| HUD / 动态值 | 🟡 部分 | `RaceState` 驱动圈数/圈速/名次/速度/档位，FFN 文本绘制；time/lap/position/racers 由倒计时、圈回绕与对手进度实时计算（`state_bridge` 起跑格四项（lap/position/racers/laps）与零售快照对账 PASS，见 [docs/MEMORY_MAP.md](docs/MEMORY_MAP.md) §8）；`debug.race_time_s/best_lap_s/demo_speed_kmh/demo_rpm` 仅作静态参考图种子；固定 64Hz tick 与逐 tick 对账未做 |
| HUD / 布局 | 🟡 部分 | `HUD.QFS` 24 精灵 + `GAMEART/*.POS` 已解析并绘制（HUD1：大表盘右下、Lap/Map/Time/后视镜/损坏面板），4:3 letterbox；**八个子系统与参考的逐项差值见 `docs/REFERENCE_ACCEPTANCE.md`（14.82–42.53，均未达 100%）**；FFN 文本 + 指针（速度/转速，键控 `debug.demo_speed_kmh`）+ 档位占位；圈速/名次等动态数值待物理接入 |
| 引擎元数据 | 🟡 部分 | `.ltb/.ctb`（CRDl v2）：8 块重定位表 + 稀疏 BNK slot 分组（2/36-40/69-72/117-120）+ 曲线采样工具（`curve-dump`） |
| 音频模块 | 🟢 已开始 | `nfs4-audio`：确定性混音器（增益/声像/速率/循环/线性插值）+ 采样级事件队列，BNK 适配（重采样/循环点）+ **SDL3 播放设备**（回调驱动混音、demo 音循环、`latency_ms`）；引擎声（15 slot 交叉淡化）+ 滑移/撞击 + 3D 距离/声像；采样级事件调度；22 项音频测试 |
| 渲染状态 | 🟢 已开始 | `StateValue::{U32,F32,Ptr}`（gamma/雾密度按 float 位模式）、`ViewStateKey`（vulkana d/z/c/b 管线键）；**depth bias（state 24）已进 UBO/着色器**，ZR 标线批次按 vulkana 语义偏移；；雾三模式（linear/exp/exp2）已**迁入 shader**（vulkana 公式，`render.gpu_fog`，可回退 CPU）；alpha test/gamma 已实现；**管线缓存（vulkana d/z/c/b，16 条管线）已接入** |
| 纹理质量 | 🟡 部分 | mip 链（linear blit）+ **各向异性 8×（设备支持时）**；远景锐度改善，摩尔纹降低 |
| UV/纹理密度 | 🟡 部分 | 世界平面投影 + 2.5m 重复；建筑细节改善，但仍非原版逐多边形 UV |
| 光照 | 🟡 部分 | 方向光 + 环境光（TrackEnv `sunAngle/sunColor`，`render.lighting`，CPU 逐顶点）；车辆已用 FCE 法线参与光照 + Blinn 高光（指数 8，强度 0.8）；环境反射/阴影未接 |
| 赛道/车辆渲染 | 🟡 部分 | 赛道 + B911 车身 + TR.INI 天空渐变/太阳/距离雾；`SKY.QFS` 云层已合成（CH* 平铺），车道多边形纹理未明（跳过），道具动画/LOD 未接 |
| 对手 AI | 🟡 部分 | 7 台对手沿 VRoad 样条行驶（橡皮筋配速、车道偏移、4 种车色）；无碰撞/超车逻辑，HUD 名次列表未接 |
| 比赛规则 | 🟡 部分 | 圈数/最佳圈速/终点覆盖层（FINISH + POSITION + BEST LAP）已接（回绕判定，1 单测；`NFS4_FINISH_TEST=1` 可预览）；名次结算/对手完赛未做 |
| 车辆物理 / AI | 🟡 部分 | P2 预览升级：`carp.txt` 动力总成（质量/齿比/扭矩曲线/终传/极速）+ 自动换挡；自行车转向 + 平面速度 + 横向抓地；VRoad 边界夹紧/碰撞减速（`wall_hits`）；`debug.start_s/steer_bias/lateral_offset` 调试；**交互启动默认进入驾驶模式**（`--drive` 可显式开启；`--frames/--screenshot` 与 `static_cam` 的自动化运行自动保持静态）、`debug.autodrive`（中心线前视转向控制器）。轮胎侧偏角模型（alpha=atan(v_lat/v_fwd)，侧向力线性+饱和 → 推头/甩尾）、VRoad 边界碰撞；悬挂/AI 待接 | 参考 OpenNFS 的 NFS4 物理移植（188 个原版地址、64 Hz tick）已调研并写入路线图 |
| 音频 | 🟡 部分 | BNK/EA ADPCM/MicroTalk/ASF 解码 + 混音器 + **SDL3 输出** + 引擎/滑移/撞击 + 3D 声像 + 采样级事件；ASF 音乐循环；**真实设备 A/V 漂移 12–17 ms**（阈值 100 ms，WASAPI 实测）；**MicroTalk(codec 9) 已解码**（RELP/multipulse LPC，全部 5,424 条语音/音效流）；流式/混响未接 |
| 菜单 / 生涯 / 网络 / 电影 | 🟡 菜单可用 | `.MNU`/`FEART` 标题与 gnbg 底图、胶囊按钮、真实选项值、Audio/Graphics/Cameras/HUD 子页、音量滑块写回 `config.dat`、暂停菜单（继续/重开/退出）；生涯/CDB、网络、MAD 未接 |
| Vulkan THRASH 驱动 | 🟡 部分 | 实例/设备/交换链/管线/深度/混合/纹理/截图；`clip`、`readrect`、`writerect`、`tupdate`、`tupdaterect`、`treset`、`lockwindow/unlockwindow`（CPU 影子缓冲）已实现；`--selftest` 覆盖 writerect/readrect + lockwindow 回读 + 状态寄存器；`setstate/getstate` 按低 16 位状态 + 高 16 位 stage 记录（含 guard band 63），完整状态语义仍待补 |
| macOS / Linux | 🟡 待实机验证 | `scripts/verify_platform.sh` 一键验收（Windows 全绿）；macOS 26/KosmicKrisp、Ubuntu 26.04/lavapipe 未实机，见 [PLATFORM_VERIFICATION.md](docs/PLATFORM_VERIFICATION.md) |
| 原版 exe + vulkana 启动 | ✅ 已复现 | 启动到设备/交换链创建（Vulkan 1.4，MAILBOX）；未进入 gameplay（需原版菜单流程） |

---

## 原汁原味原则（硬要求）

目标体验必须与原版一致，**不删减、不缩水**；允许增强（高分辨率、宽屏、无帧率上限、
更高分辨率纹理等），但不能以“简化”为借口砍功能。必须逐项对齐：

- 赛道：道路/路面/护栏/树木/路灯/远景/天空/云/雾/LOD/对象动画，正确的 UV 与纹理混合；
- 车辆：全部部件、车轮/悬挂视觉、损伤、车漆、内饰、发动机/轮胎音；
- HUD：圈速、名次、转速/速度表、后视镜、小地图、损坏面板、提示与字幕；
- 流程：菜单、生涯、警车追捕、多人、回放、设置、存档；
- 音频：引擎/轮胎/碰撞/环境/音乐/语音，EA ADPCM 与 MicroTalk 全解码；
- 物理与 AI：OpenNFS 的 NFS4 移植仅作为**算法参考**，其引擎不采用。

差距清单与顺序见 [AGENTS.md](AGENTS.md) §8。

---

## 仓库结构

```
crates/
  nfs4-vfs      BIGF/VIV 容器、QFS 解压、大小写不敏感的游戏目录定位
  nfs4-assets   FSH 纹理、TR.FRD 赛道、FCE 车辆、BNK 音频容器、track 高层加载
  nfs4-gfx      Vulkan 1.3 后端（ash，裸 API，headers 1.3.281） + THRASH 兼容层（RVX/TL 顶点、状态、纹理）
  nfs4-engine   相机、场景、CPU 顶点变换、游戏循环、真实赛道加载
  nfs4-tools    资源检查/导出 CLI（开发中）
  nfs4          可执行程序（窗口、输入、命令行）
re/ida/         IDA 数据库与分析产出（JSON/伪代码），可复现
tools/ida/      无头 IDA 脚本（export_re.py 等）
tools/research/ 一次性研究原型（Python）+ 证据输出（不参与发布构建）
docs/           逆向/格式/平台/架构/参考项目文档
docs/research/  8 个参考项目的逐仓库调研报告
```

架构与数据流见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)；
IDA 无头工作流见 [docs/IDA_WORKFLOW.md](docs/IDA_WORKFLOW.md)；
资源格式（含逐字段验证）见 [docs/ASSET_FORMATS.md](docs/ASSET_FORMATS.md)；
平台构建见 [docs/PLATFORMS.md](docs/PLATFORMS.md)；
参考项目逐条借鉴见 [docs/REFERENCES.md](docs/REFERENCES.md)。

---

## 技术要点

### 1. 图形接口就是原版的 THRASH

原版游戏在 CPU 上把顶点变换到屏幕空间，再交给渲染 DLL；`RVX` 是 32 字节的
`D3DTLVERTEX`（`x,y,z,rhw,color,specular,u,v`）。本项目**没有**套用现代场景图，
而是忠实复刻这条路径：

```
世界坐标 → glam 投影 → NDC → 屏幕像素 + RHW → Rvx → Vulkan 管线（1/w 重建裁剪坐标）
```

`nfs4-gfx::thrash::Rvx` 有布局单元测试（32 字节、字段偏移），
`ThrashDriver` 暴露 `talloc/tupdate/settexture/setstate/drawtrimesh/...` 语义。
这既是“游戏图形接口用 NFS4 Vulkan Thrash Driver”的落地，也让未来用原版
`nfs4.exe` 做逐帧对照成为可能。

### 2. 最底层的 Vulkan，而不是封装

- Vulkan **1.3**（ash 0.38，headers 1.3.281；实例 `apiVersion=1.3.0`）；
- `ash`（`loaded` 特性）：运行时 `vkGetInstanceProcAddr`，不链接 `vulkan-1.lib`；
- 显式 `VkInstance`、物理/逻辑设备、队列、`VK_KHR_swapchain`、render pass、
  graphics pipeline、command buffer、fence/semaphore，全部手写；
- 描述符：采样图 + 采样器 + 动态 UBO（WGSL 没有 push constant 地址空间），
  每 draw 256 字节对齐的 uniform ring；
- 着色器：WGSL 离线用 `naga` 编成 SPIR-V，运行时 `vkCreateShaderModule` 直接吃字节；
- `--screenshot` 通过 `vkCmdCopyImageToBuffer` 回读，PNG 由 `png` 写出（用于 CI 验收）。

### 3. 资源复用是硬指标

- VIV 目录、QFS 命令语法、FSH 头/调色板附件链、FRD 块/多边形/道具、FCE 部件表，
  全部由 **原版零售数据** 反推并做“读到精确 EOF”的校验；
- `docs/ASSET_FORMATS_STATUS.md` 给出每个格式的置信度与验证方法；
- 赛道 UV 在原版里不存在，引擎按主轴向平面投影生成（可调 `UV_WORLD_SCALE`），
  精确映射待从 `nfs4.exe` 的 D3D 绘制路径恢复。

---

## 原版参考画面（真机截图）

以下三张是用户提供的原版 NFS4（UK 赛道）实机截图，保存在
[`docs/images/reference/`](docs/images/reference/)，作为渲染/玩法对齐的基准：

| 隧道 | HUD / 比赛 | 公路 |
|---|---|---|
| ![隧道](docs/images/reference/uk_tunnel.jpg) | ![HUD](docs/images/reference/uk_hud.jpg) | ![公路](docs/images/reference/uk_road.jpg) |

**当前差距（诚实说明）**：本项目的 UK 画面目前只有赛道几何、FSH 纹理、B911 车身与
TR.INI 天空/太阳/雾；**缺少**准确的道路 UV、车道/路面标线、HUD（圈速/名次/转速表/
后视镜/小地图）、树木/护栏/路灯等道具的完整表现、云层、以及车辆物理驱动。要达到参考
截图的观感，需要继续反编译 `nfs4.exe` 的绘制路径与 HUD 逻辑，见路线图。

## 配置（YAML）

项目自身的运行配置使用 **YAML**（`nfs4.yaml`），不使用 INI。原版 `nfs4.ini`/`TR.INI`
仍会被读取，但仅作为**游戏数据**（原版引擎的产物），本项目不写入/不要求它们。

```yaml
# nfs4.yaml（放在可执行文件旁或工作目录；--config 可指定）
game: "E:/NFS4"     # null = 自动探测 E:/C:/D: 下的 NFS4
track: UK
car: B911

window:
  width: 1920
  height: 1080
  fullscreen: false

render:
  sky: true
  fog: true
  hud: true

debug:
  frames: null
  screenshot: null
  selftest: false
```

YAML 支持两种等价写法：**块式**（一行一条，推荐，见上）和**流式**
（`window: { width: 1280, height: 720 }`，一行写完一个 map）。本项目模板用块式，
便于审阅和 diff。

CLI 覆盖 YAML；`--config <file>` 指定配置文件。仓库根目录的 `nfs4.yaml` 是带注释的模板。

**INI 已弃用**：本项目自身的配置只用 YAML。原版 `TR.INI`/`TRN.INI` 只在首次加载赛道时
**导入一次**，写成 `cache/env/<TRACK>.yaml`（`NFS4_CACHE` 可改缓存目录），之后运行时
只读 YAML；原版 `nfs4.ini` 仅原版 `nfs4.exe`/`vulkana.dll` 需要，本项目不读取。

## 构建

前置：Rust 1.85+、CMake 3.20+、C/C++ 工具链。SDL3 由 `sdl3-sys` 从源码静态编译，
Vulkan 只需系统 loader 与驱动。

```bash
# Windows 11 (MSVC)
cargo build --release
target\release\nfs4.exe --game E:\NFS4 --track UK

# Linux (Ubuntu 26.04+)
sudo apt install build-essential cmake ninja-build pkg-config   libvulkan-dev mesa-vulkan-drivers   libx11-dev libxext-dev libxrandr-dev libxi-dev libxcursor-dev libxfixes-dev   libwayland-dev libxkbcommon-dev libasound2-dev
cargo build --release
./target/release/nfs4 --game ~/games/NFS4 --track UK

# macOS 26+ (Apple Silicon)
brew install cmake ninja
rustup target add aarch64-apple-darwin
MACOSX_DEPLOYMENT_TARGET=26.0 cargo build --release --target aarch64-apple-darwin
```

macOS 上 Vulkan 由 ICD 提供：默认使用 **KosmicKrisp**（Mesa 26+，Vulkan 1.4
conformant，Apple Silicon + macOS 26 的 Metal 4），可显式指定：

```bash
export VK_DRIVER_FILES="$VULKAN_SDK/share/vulkan/icd.d/libkosmickrisp_icd.json"
# 或 Homebrew 安装的路径（视版本而定）
# export VK_DRIVER_FILES="$(brew --prefix)/share/vulkan/icd.d/libkosmickrisp_icd.json"
```

`.app` 分发时把 `libvulkan.1.dylib` 放进 `Contents/Frameworks/`、ICD 清单放进
`Contents/Resources/vulkan/icd.d/`，程序会优先按 bundle 相对路径加载；
MoltenVK 仅作旧系统回退。详见 [docs/PLATFORMS.md](docs/PLATFORMS.md)。

---

## 文档

| 文档 | 内容 |
|---|---|
| [docs/ASSET_FORMATS.md](docs/ASSET_FORMATS.md) | VIV/QFS/FSH/FRD/FCE/BNK/ASF 等逐字段布局与验证证据 |
| [docs/ASSET_FORMATS_STATUS.md](docs/ASSET_FORMATS_STATUS.md) | 每个格式的置信度矩阵 |
| [docs/THRASH_API.md](docs/THRASH_API.md) | THRASH ABI、48 个导出、状态机、结构体布局 |
| [docs/THRASH_EXISTING_DRIVER.md](docs/THRASH_EXISTING_DRIVER.md) | 现成 `vulkana.dll` 的来源、实现与风险 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | crate 架构、渲染路径、后续物理/音频设计 |
| [docs/IDA_WORKFLOW.md](docs/IDA_WORKFLOW.md) | IDA 9.4 无头流水线、关键地址、复现命令 |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | Windows/macOS/Linux 构建与 Vulkan ICD |
| [docs/PLAN.md](docs/PLAN.md) | 系统性重建计划（P1 保真渲染 → P6 增强） |
| [docs/ENGINE_MAP.md](docs/ENGINE_MAP.md) | 从反编译源码整理的关键函数地址与结构 |
| [docs/INI_GLOBALS.md](docs/INI_GLOBALS.md) | 原版 TR.INI → 全局结构字段表（53 项） |
| [docs/THRASH_DISPATCH.md](docs/THRASH_DISPATCH.md) | THRASH 导出 → 全局函数指针表 + 调用点统计 |
| [docs/FRAME_LOOP.md](docs/FRAME_LOOP.md) | 原版呈现/同步/读回序列与 Rust 映射 |
| [docs/AUDIO_SYNC.md](docs/AUDIO_SYNC.md) | 音画同步要求、原版证据与 AudioClock/FramePacer 设计 |
| [docs/MAIN_LOOP.md](docs/MAIN_LOOP.md) | 每帧入口 0x5113E0、状态块与渲染入口 |
| [docs/FUNCTION_ALIGNMENT.md](docs/FUNCTION_ALIGNMENT.md) | 阶段2 函数对齐台账：反编译地址 → Rust 实现 → dump 数值证据（14 个 verified 条目） |
| [docs/MEMORY_MAP.md](docs/MEMORY_MAP.md) | 语义内存字典：dump 寻址、28 个 scalar、Racer/CameraPose 字段与证据、UNKNOWN 清单、`dump_state` 用法 |
| [docs/MEMORY_REPLAY.md](docs/MEMORY_REPLAY.md) | 内存回放器：地址空间审计、双顶点环、内存 draw/push 记录、纹理源缺口与新快照设计 |
| [docs/KEYBOARD_AUTOMATION.md](docs/KEYBOARD_AUTOMATION.md) | 自动进 HILLS 比赛的可用键盘序列（历史 keybd_event 路径）、时间表、脚本用法与易错点 |
| [docs/HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md](docs/HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md) | **新会话交接**：驱动兼容 + 内存数据重建两专项全部经验、内存数据知识、下一步 Rust 重写路线与“是否只需对齐内存”的判断 |
| [docs/DRAW_CHAIN.md](docs/DRAW_CHAIN.md) | 绘制调用链、THRASH 入口使用者与 0x4549C0 顶点语义 |
| [docs/THRASH_DRIVERS.md](docs/THRASH_DRIVERS.md) | 8 驱动槽位表与 22 个函数指针恢复映射 |
| [docs/THRASH_STATES.md](docs/THRASH_STATES.md) | THRASH 状态 ID 0..86 全表（AZHS 对照） |
| [docs/AZHS_CROSSCHECK.md](docs/AZHS_CROSSCHECK.md) | 反编译源码与 AZHS 的逐项校对与偏差 |
| [docs/RENDERER_VALUES.md](docs/RENDERER_VALUES.md) | 顶点格式/像素格式/状态取值对照（RTLVX、雾密度、gamma、混合） |
| [docs/VULKANA_RE.md](docs/VULKANA_RE.md) | 游戏自带 Vulkan 驱动 vulkana.dll 的逆向结论与地址 |
| [docs/VULKANA_SHADERS.md](docs/VULKANA_SHADERS.md) | vulkana 的 SPIR-V 着色器接口（雾/alpha test/gamma/仿射 UV/depth bias）与差距 |
| [docs/EACSND_RE.md](docs/EACSND_RE.md) | 音频驱动 eacsnd.dll 的导出/混音泵/延迟与音画同步契约 |
| [docs/AUDIO_CALLSITE.md](docs/AUDIO_CALLSITE.md) | 游戏侧音频调用点：独立音频线程、8 回调、dispatch 表 |
| [docs/FCE_STRUCTS.md](docs/FCE_STRUCTS.md) | FCE 文件/源三角形/运行时三角形布局（修正 132B 误判） |
| [docs/FCE_LOADER.md](docs/FCE_LOADER.md) | FCE 加载器与默认头证据 |
| [docs/REVERSE_ENGINEERING.md](docs/REVERSE_ENGINEERING.md) | 全量反编译流水线与读法 |
| [docs/RE_SOURCE_PACKAGE.md](docs/RE_SOURCE_PACKAGE.md) | 反编译源码包的产物、规模、模块图谱与边界 |
| [docs/PORTING.md](docs/PORTING.md) | C 参考源码 → 地道 Rust 的移植规范 |
| [docs/REBUILD_ARCHITECTURE.md](docs/REBUILD_ARCHITECTURE.md) | 重建架构设计（线程/时钟/模块/渲染/音频/测试/路线） |
| [docs/AZHS_CROSSCHECK_FULL.md](docs/AZHS_CROSSCHECK_FULL.md) | AZHS 全面校对（渲染/音频/输入/数据） |
| [docs/HANDOVER.md](docs/HANDOVER.md) | 阶段交接：已完成/未完成/下一轮起点 |
| [docs/FINAL_REPORT.md](docs/FINAL_REPORT.md) | 100 轮最终报告：可验证交付、未达成项、下一阶段入口 |
| [docs/STAGE_SUMMARY.md](docs/STAGE_SUMMARY.md) | 60 轮阶段总结：交付、证据、未完成项、下一阶段入口 |
| **[docs/RETAIL_ASSETS.md](docs/RETAIL_ASSETS.md)** | **零售取证资产清单（抓帧 + 178 MB 内存镜像 + 已提取数值），判断"与原版一致"的第一依据** |
| **[docs/ALIGNMENT_SOURCES.md](docs/ALIGNMENT_SOURCES.md)** | **对齐基准与取证方法（核心）：内存 dump / Vulkan 抓帧 > 反编译 > JPEG；任何"和原版一致"的判断以此为准** |
| [docs/REFERENCE_ACCEPTANCE.md](docs/REFERENCE_ACCEPTANCE.md) | 三张原版参考截图的逐项验收标准（最低门槛） |
| [docs/SAVEDATA.md](docs/SAVEDATA.md) | 原版 SAVEDATA 结构（config.dat/DB/RECORDS/replay），保持原生格式 |
| [docs/ROAD_MARKINGS.md](docs/ROAD_MARKINGS.md) | ZR 路面/标线纹理亮度分析（ZR21/ZR40 为标线候选） |
| [docs/REFERENCES.md](docs/REFERENCES.md) | 8 个参考项目的调研结论与采纳清单 |
| [docs/research/](docs/research/) | 逐仓库深度调研报告（含 file:line 证据） |
| [AGENTS.md](AGENTS.md) | 给后续 AI/人类协作者的硬约束与工作流 |

---

## 路线图（按依赖顺序）

1. **Vulkan THRASH 完整面**：`clip`、`lockwindow/unlockwindow`、`readrect/writerect`、
   `tupdate/tupdaterect`、`treset`、guard band、`RTLVX2`、逐顶点雾与镜面。
2. **赛道表现**：TR.INI 天空渐变 + 距离雾已接；还剩云/太阳、对象动画、LOD，以及从 IDA 恢复精确 UV（D3D 绘制路径）。
3. **车辆**：FCE 装载 + 车轮悬挂点 + `carp.txt` 性能参数；OpenNFS 的 NFS4 物理移植（64 Hz）。
4. **音频**：EA ADPCM → MicroTalk，BNK/ASF 混音，SDL3 音频设备。
5. **游戏流程**：`.MNU` 菜单、`TEXT.*` 本地化、生涯/警车/多人、`MAD` 电影。
6. **三平台实机与 CI**：macOS 26 + KosmicKrisp、Ubuntu 26.04 + lavapipe/RADV、Windows 10。

---

## 验收记录（Windows 11 + RTX 4090，2026-12-13）

```text
cargo build --workspace --locked                 OK
cargo test --workspace                           76 tests passed
nfs4 --selftest --frames 14                      PASS (writerect/readrect + lockwindow/unlockwindow)
nfs4 --track HILLS --frames 20 --screenshot ...  114k verts / 57k tris / 828 batches / 156 textures
nfs4-tools verify E:/NFS4                        1,279 files, all parsers OK
  VIV 92 / members 2,827 / QFS 317 / FSH 7,267 / FRD 4,020 blocks (1,033,516 polys)
  BNK 7,175 slots / ASF 23 / TEXT 18,904 strings / tracks 19 / cars 23
re/ida/out                                       7 JSON exports, 6,369 functions, 80 Hex-Rays seeds
```

### 原生 4K（不做缩放）

渲染分辨率就是交换链分辨率：`--width 3840 --height 2160` 时整条链路（几何、MSAA、HUD 布局、
后视镜、表盘）都按 4K 原生绘制，HUD 以画面比例定位，因此 1080p/1440p/4K 布局一致。

```bash
cargo run --release -- --config configs/4k_road.yaml --width 3840 --height 2160     --frames 2 --screenshot build/4k.png
```

参考机位在 4K 下的实测：S1 **36.2**（1080p 为 36.5）、S2 36.7，说明分辨率越高越接近参考
（MSAA 4× + 原生像素密度）。可用的 4K 配置：`configs/4k_road.yaml`、`configs/4k.yaml`。

### 静态渲染专项（HILLS = Celtic Ruins）

固定机位：`configs/s1_road.yaml`（公路）、`configs/s2_tunnel.yaml`（隧道，弧长 2390）。
对照图与指标见 `docs/REFERENCE_ACCEPTANCE.md`、`docs/VISUAL_GAPS.md`。

区域均值（天空/中景/路面）的逐项对照见 `docs/VISUAL_GAPS.md`，
那里每次测量都记录了**取样框坐标**，可以复现；README 不再重复一份无法核对的摘要。

| 机位 | 960×540 | 原生 2730×1536 |
|---|---|---|
| S1 `configs/s1_road.yaml` | 21.33 | **20.83** |
| S2 `configs/s2_tunnel.yaml` | 18.58 | **18.67** |
| HUD `configs/hud_start.yaml` | 20.09 | **19.62** |
| 抓帧 `configs/capture.yaml` | — | **18.93**（2048×1152）|

已对齐：画幅/机位、天空色带（**不画云** —— 参考的阴云是柔和过渡，`SKY.QFS` 的云卡是硬边矩形，两种方案实测都更差）、中景/路面色调、两侧黄实线 + 中央白虚线、
尾灯自发光 + 光晕、车底阴影、动态车牌（玩家名）、HUD 全面板 4:3 锚定布局、
程序化双单位表盘、名次列表配色、后视镜位置比例、4× MSAA、全几何层 + 20 km 剔除。

仍未复现，且已查明原因（证据见 `docs/VISUAL_GAPS.md`）：

- **`uk_road` 的最大残差是机位看不到的那片山坡**（带树列、白栅栏、石墙、城堡门楼）。
  FRD 完整解析到精确 EOF（`trailing=0`，27 093 个多边形、444 个对象），
  所以**不是丢数据，是机位取舍**：机位在 0.005 rad（0.29°）内即最优，
  任何方向的移动都会显著变差。山上的木栏因此也补不了（下方没有地面）。
- **两张参考朝向相反，单侧黄线只能取其一。**
- 参考的柔和阴云无法复现：`SKY.QFS` 的云卡是硬边矩形。

本机为 Windows；macOS 26 + KosmicKrisp 与 Ubuntu 26.04 + lavapipe 的 CI 配置已就绪，
但尚未在真实机器/CI 上跑过，状态矩阵中仍标为“待实机验证”。玩法层（物理、AI、菜单、
生涯、网络、电影）仍是路线图工作，不在本次交付的“资源复用 + 图形接口 + 可验证工具链”范围内。

## 法律与许可

- 本项目代码：**GNU General Public License v3.0 或更新版本（GPL-3.0-or-later）**，
  全文见 [LICENSE](LICENSE)。分发本项目或其衍生作品时须遵守 GPLv3 的条款（提供对应源码、
  保留版权与许可声明、同样以 GPLv3 授权衍生作品）。
- 游戏资源、商标、`nfs4.exe`、`eacsnd.dll`、`vulkana.dll` 等归 EA 及其权利人所有；
  仓库**不包含**任何游戏数据，构建产物也不得分发游戏数据。
- 参考项目各自许可不同（HighStakesRE 为 GPL-3.0，OpenNFS 等亦为 GPL 系），
  本项目只借鉴其**公开的格式知识与算法思想**，未复制其代码；详见
  [docs/REFERENCES.md](docs/REFERENCES.md) 的许可章节。


> **2026-12-18 备注（回归；round 4 更正）**：`75248b0` 把 shader gamma 改成
> 零售的逆指数 `pow(rgb, 1/max(gamma,0.25))` 后，这些为旧 shader 方向标定的
> 参考配置未重标定（第一层原因：在 75248b0-era gfx 上 gamma 取倒数能回到
> 20.81）。用 `cargo clean -p nfs4-gfx` 从 main 真正重建后，`2d5a305` 对 gfx
> renderer/thrash 的改动又改变了静态画面（第二层）：当前实测 s1 53.327 /
> s2 46.716 / hud 36.130（脚本期望 21.16/19.15/19.82）；gamma 0.68→1.35 单调
> 变差，只回退 thrash.wgsl 仍 69.076。这两个 commit 都在 `state.cull: u8` 的
> 编译中断期间（Dec 16 13:34 起）提交，没有经过 nfs4 静态参考验证，与本次
> P0/P1 改动无关。注意：worktree 共用 `target/` 会复用旧 nfs4-gfx 产物，切换
> commit 后必须 `cargo clean -p nfs4-gfx` 再测。详见
> [docs/MEMORY_MAP.md](docs/MEMORY_MAP.md) §8。**不要把这些旧数字当作当前通过值。**

> **2026-12-18 纠偏（以内存 DUMP 为准）**：`scripts/check_memory_replay.sh` 重放
> `pairfinal.full.bin` 的 NFS4MEMJ（frame 1455）与同帧 RenderDoc 4K present 在
> HEAD 上 **MAE 0.0 / rgb_exact=true**；把 shader 回退 / UI key override / gamma
> bits 的“参考图修复”叠上去反而 MAE 5.19、33.6% 像素不同 → 已回滚。
> 2d5a305 的 shader 是内存 oracle 验证过的正确方向；下面是按旧 shader 标定的
> JPEG 参考数字，需要重新标定。详见 [docs/MEMORY_MAP.md](docs/MEMORY_MAP.md) §10。

## 静态渲染验收现状（R560）

| 参考 | 平均绝对差（0–255）| 说明 |
|---|---|---|
| `uk_road` | **20.833** | 天空/路面/草地已对齐；最大逐格差来自**机位看不到的那片山坡**（FRD 完整解析，是取舍不是丢数据）|
| `uk_tunnel` | **18.518** | 车可见；洞壁已按 `GLB` 贴图族提亮（47→70），但仍差参考的 147 一半 |
| `uk_hud` | **19.113** | 面板边框 0–2 px；表盘刻线、后视镜内街景仍未对齐 |
| 抓帧 | **18.831** | `configs/capture.yaml`，同为 2048×1152 |

未达标项与逐项证据见 `docs/REFERENCE_ACCEPTANCE.md`、`docs/VISUAL_GAPS.md`、
`docs/HUD_ALIGNMENT.md`、`docs/ALIGNMENT_SOURCES.md`。

可复用的对照工具：`crates/nfs4-tools/src/bin/dump_scan.rs`（Rust 内存扫描）、
`tools/research/track_sweep.py`（赛道机位扫描）、
`NFS4_SPLINE_BOUNDS=1`（导出世界坐标中心线）。
