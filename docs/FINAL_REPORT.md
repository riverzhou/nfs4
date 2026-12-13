# NFS4 "原版观感" 重建 — 最终报告（199/200 轮）

> 目标：以 Rust + 裸 Vulkan（THRASH ABI）+ SDL3 重建 Need for Speed: High Stakes 4.50，
> 复用玩家自有资源，覆盖 Windows 10/11、macOS 26（Kosmickrisp）、Ubuntu 26.04。
> 本报告只写有证据的结论；未达标项明确列出。

## 1. 可复现验收

```bash
cargo build --workspace --locked
cargo test --workspace            # 73 tests
./target/debug/nfs4.exe --selftest --frames 10
./target/debug/nfs4-tools.exe verify E:/NFS4          # 1,279 files
./target/debug/nfs4-tools.exe bnk-stats E:/NFS4/DATA/AUDIO  # 6,998/6,998
bash scripts/verify_platform.sh E:/NFS4               # exit 0
```

- 代码：**14,311 行 Rust**；**253 次提交**；
- 质量门：`cargo clippy --workspace --all-targets` **0 warning**；73 测试全绿；
- 自测：`writerect/readrect` + `lockwindow/unlockwindow` 回读 PASS。

## 2. 已完成（有证据）

### 视觉 / 渲染
- 裸 Vulkan 1.3（`ash`），THRASH 兼容 API：`Rvx` 32B、16 条管线、UBO 动态偏移、
  depth bias、alpha test、GPU 雾、gamma、各向异性、mip 链；
- 赛道：FRD 全量解析、chunk 2/4 硬切换 LOD（`render.lod_far`）、按块分批 +
  250 m 网格合并 + 距离裁剪（实测 1,865 draws / 253 fps）；
- 车道标线（黄实线/白虚线/边线，R1 ✅）、胎痕（8 s 淡出）、隧道灯光带（54 处）、
  隧道内环境光衰减、动态小地图、太阳光晕（`lensflare` 开关）。

### 物理 / AI / 比赛
- 悬挂弹簧 + 俯仰/侧倾、轮胎滑移率、OBB 碰撞、圈数/最佳圈/终点；
- 7 对手 + 5 交通 + 警车（闪灯/警笛），对手列表与位置计算；
- 3-2-1-GO 倒计时（计时从 0 开始，Race Again 可重置）；
- 逆行检测与红色 WRONG WAY 闪烁。

### 音频（P3 关键项达标）
- BNK/PT、PCM、EA ADPCM、**EA MicroTalk（codec 9）** 全解码：
  `bnk-stats` 218 文件、**6,998/6,998 变体、0 失败**、219.9M 样本；
- 混音器（增益/声像/循环/线性插值）+ 采样级事件队列；引擎声 15 slot、滑移、撞击、
  3D 声像、ASF 音乐循环；
- SDL3 回调设备：**A/V 漂移 2176 ms → 12–17 ms**（阈值 100 ms，WASAPI 实测）。

### 菜单 / 设置（P4）
- `.MNU` 解析 + `TEXT.<LANG>` 本地化 + kEnum 映射 + FEART 标题画/gnbg 底图；
- 胶囊按钮、真实选项值、Audio/Graphics/Cameras/HUD 子页；音量滑块写回
  `config.dat`（0xEC/0xF8/0xFC/0x100/0x104）；
- 暂停菜单（Esc）：Continue / Race Again / Quit；
- `SAVEDATA` 保持原生格式：`config.dat` 读写（设置、音量）、CDB 头部勘察；
- YAML 仅用于本项目运行时配置（渲染/音频/同步/调试）与 TR.INI 一次性导入。

## 3. 参考图验收状态（docs/REFERENCE_ACCEPTANCE.md）

| 项 | 状态 |
|---|---|
| R1 车道标线 | ✅ |
| R2 路面色调（Δ≤10） | ✅ 79/78/88 vs 77/81/90 → Δ 2.3/2.7/1.1（gamma 0.55） |
| R3 护栏/路缘 | 🟡 |
| R4 建筑 UV/细节 | 🟡（重复纹理、远景 LOD 简化） |
| R5 天空/雾 | 🟡 |
| R6 植被 | 🟡 |
| T1/T4 隧道明暗/光效 | 🟡（灯带 54 处，观感仍简化） |
| T2 隧道灯带 | 🟡 |
| H1–H3 HUD 面板 | 🟡（原版 HUD.QFS） |
| H4 小地图/后视镜 | 🟡 小地图动态；后视镜已实时重绘（车后相机+对手），无独立深度缓冲 |
| H5 菜单 | 🟡 版式接近原版，缺地球图标/照片拼贴 |

## 4. 未达成（明确）

| 项 | 原因 / 现状 |
|---|---|
| 后视镜独立深度 | 🟡 已实时重绘（车后相机+对手，单 pass 视口切换）；离屏 RT/独立深度未做，用距离排序近似 |
| 音乐流式播放 | 仍整段加载 |
| 混响 / EAX | 🟡 Schroeder 混响已接（隧道 wet 0.35）；EAX 未实现 |
| MicroTalk 语音事件映射 | 解码已通，警用电台/计时语音触发逻辑未接 |
| 回放 `replay.rp4` / 幽灵 `ghost.gst` | 仅定位读写入口（0x485640/0x4C6660），格式未解 |
| 生涯 CDB 记录字段 | 仅头部勘察，未解字段语义 |
| 3400 弧长路面格纹 | 已定性：`WARN` 黄黑警示纹理的大块贴地四边形（原版标线），非解码错误 |
| 建筑 LOD / 远景细节 | 只有 chunk2/4 切换 |
| P5 实机（macOS 26 / Ubuntu 26.04） | 仅交叉 `cargo check`（vfs/assets 通过）；图形/引擎需实机工具链 |

## 5. 关键踩坑记录

- SDL3 `requested` 是**帧数**不是字节数（导致 2176 ms 漂移）；
- `draw_quad` 的 UV 必须 `[0,0,1,1]`（否则单像素采样 = 黑块）；
- 字体 glyph 的 advance 可能小于绘制宽度（字距需 `max(advance,width)+1`）；
- FFN/Option 表项是 **20 字节 `{var,name,values,0,0}`**（字段顺序曾误判，偏移全错）；
- 菜单对齐开关必须真正接到绘制调用（否则三档设置看起来一样）。

## 6. 结论

P1–P4 的核心链路已可玩、可复现、可验收；P3 的 A/V 漂移与 MicroTalk、
P4 的菜单/设置写回已达成。仍未达到“三张参考图完全一致”与 P5 实机要求，
因此**不声明目标完成**，剩余项见第 4 节。

## 7. 最终状态（199 轮）

- 参考图：R1 ✅、R2 ✅；R3–R6/T1/T2/T4/H2–H5 🟡；H1/T3 ✅；
- 可复现验收：verify exit 0、73 tests、selftest PASS、bnk-stats 0 失败、
  WASAPI 漂移 12.3 ms；
- **不声明目标完成**：后视镜独立深度/离屏 RT、音乐流式、EAX、MicroTalk 语音事件、
  回放/幽灵、CDB 字段、建筑 LOD、P5 实机仍未达成。

## 8. 静态渲染专项（HILLS = Celtic Ruins，2026-12-13）

固定机位：`configs/s1_road.yaml`（起跑线后 2 m）、`configs/s2_tunnel.yaml`（拱下 1.5 m）；
对照图：`docs/images/triptych_s1.png`、`triptych_s2.png`、`compare_*.png`。

| 区域（960×540） | 参考 | 当前 | 判定 |
|---|---|---|---|
| S1 天空 | 171/171/186 | 174/179/191 | ✅ |
| S1 中景 | 84/89/97 | 84/86/86 | ✅ |
| S1 路面 | 70/72/86 | 66/65/80 | ✅ |
| S2 洞内路面 | 52/50/52 | 46/35/34 | 🟡 |
| S2 侧墙 | 71/75/86 | 44/47/74 | 🟡 |

全图平均绝对差：S1 153.8、S2 142.1。

本专项完成：天空四色带 + 原版 CH 云纹理、三条标线（左白/中虚/右黄）、
尾灯三层嵌套 + 深度光晕、车底四层阴影、HUD POSITION/LAP/TIME 对齐、
后视镜 3:1 + 黑框、隧道内高度分组补光、石材/路面冷色调；
数据限制未复现：岩石明洞（HILLS 为混凝土拱桥）、木栏（仅白色 `FNC1` 且镂空）、
成排树、石墙材质、车牌（已移除）。

**不声明“完全复刻”**：几何与贴图层面的差异来自 HILLS 原始数据与参考场景不同。

## 9. 封版状态（goal 60/60，2026-12-13）

最终验收（全部通过）：

```text
cargo build --workspace --locked      OK
cargo clippy --workspace --all-targets 0 warnings
cargo test --workspace                73 tests passed
nfs4 --selftest --frames 14           PASS
nfs4-tools verify E:/NFS4             all parsers OK
scripts/verify_platform.sh E:/NFS4    exit 0
```

静态渲染终稿：S1 全图平均差 154.0、S2 142.2；区域均值 S1 天空 174/179/191（参考 171/171/186）、
中景 84/86/86（84/89/97）、路面 66/65/80（70/72/86）；S2 洞内路面 46/35/34（52/50/52）、
侧墙 44/47/74（71/75/86）。

**目标未达成，不标记完成**：参考图中的岩石明洞、木质围栏、成排树木、石砌边坡、
车牌在 HILLS 原始数据中不存在（或已移除），几何与贴图层无法在不伪造资源的前提下复刻。
可复现项（画幅/机位、天空与云、中景/路面色调、三条标线、尾灯与光晕、车底阴影、
HUD POSITION/LAP/TIME、后视镜、隧道内补光、前方车流、HUD 混合配色）已对齐并在
`docs/REFERENCE_ACCEPTANCE.md`、`docs/VISUAL_GAPS.md` 中逐项记录。

## 静态参考复刻进度（R113，native 2730×1536）

| 参考 | 平均差 | 说明 |
|---|---|---|
| `uk_road.jpg`（S1） | **39.1** | 机位/构图已对齐 4:3 HUD 与反向取景；场景地点与参考不同 |
| `uk_tunnel.jpg`（S2） | **38.2** | 拱门机位、SHD 阴影色、隧道补光已调 |
| `uk_hud.jpg`（HUD） | **50.7** | 布局/面板尺寸/配色/描边/表盘/名次列表/车牌已按参考重做 |

本轮新增：动态车牌（玩家名）、HUD 统一 4:3 锚定、程序化表盘默认、TIME 排版、
名次列表固定配色、全几何层 + 20 km 剔除 + 4×MSAA 的最高画质默认。

**仍未达标（硬差距）**：参考图的赛道地点（树列 + 白栅栏 + 石墙 + 城堡）在 HILLS 数据中
按现有解析/渲染找不到对应位置——全赛道 544 个采样（正反双向、多 FOV）最佳仍是起点门架区域；
因此三张参考图无法逐像素复刻。此项已在 `docs/VISUAL_GAPS.md` 记录为数据/定位限制。
