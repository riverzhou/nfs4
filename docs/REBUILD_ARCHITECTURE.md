# NFS4 Rust 重建：架构设计（先想清楚，再写代码）

本文件是**设计冻结稿**：所有后续 Rust 实现按此执行；偏离必须在 PR 里给出理由并更新本文件。
依据：[REVERSE_ENGINEERING.md](REVERSE_ENGINEERING.md)、[PORTING.md](PORTING.md)、
[AZHS_CROSSCHECK_FULL.md](AZHS_CROSSCHECK_FULL.md)、[FRAME_LOOP.md](FRAME_LOOP.md)、
[AUDIO_SYNC.md](AUDIO_SYNC.md)、[VULKANA_SHADERS.md](VULKANA_SHADERS.md)。

## 1. 目标与非目标

**目标**：Windows 10/11、macOS 26+（KosmicKrisp）、Ubuntu 26.04+；Vulkan 1.3 裸 API；
SDL3 输入/音频；1:1 原版体验（可增强不可删减）；玩家自有资源。

**非目标**：分发游戏数据；整包静态重编译；用 wgpu/vulkano；伪造格式；引入场景图/ECS 大框架。

## 2. 设计原则

1. **原版优先**：行为以反编译源码为准，地址写进注释；AZHS 只作驱动侧对照。
2. **THRASH 契约不破**：`Rvx` 32B、状态 ID、窗口/纹理语义与 [THRASH_API.md](THRASH_API.md) 一致。
3. **地道 Rust**：类型化、`Result`、无 `unwrap`（库层）、`unsafe` 仅 FFI 并写 SAFETY。
4. **热路径无锁**：跨线程只走无锁队列/双缓冲；音频回调不分配内存、不加锁。
5. **时间单一来源**：音频采样帧是主时钟；sim 固定步长；渲染插值；present 记录时间戳。
6. **可验证**：每个模块有单测 + 真实数据校验 + 截图/漂移断言。

## 3. 运行时模型

### 3.1 线程

| 线程 | 职责 | 阻塞/节奏 |
|---|---|---|
| **main** | SDL3 事件、输入采样、sim tick、场景构建、Vulkan 提交、present | 受 present/帧率约束 |
| **audio** | SDL3 音频回调：消费事件队列、混音、推进 `AudioClock` | 设备采样率（48 kHz） |
| **io/worker**（可选） | 资源解码（VFS/FSH/FCE/BNK/ASF/MicroTalk） | 任务队列，结果回主线程上传 |

规则：
- 主线程**不**直接读盘解码大于 1 MB 的资源（走 worker，占位图/静音期间加载完成）；
- 音频线程**不**分配、不锁、不等待；只读 `Arc<AudioBank>` + 无锁事件队列；
- 跨线程对象：`Arc` 只用于不可变资源；可变状态归单一线程（actor 风格）。

### 3.2 主循环阶段（对应原版 0x5113E0）

```
poll_events() -> InputState
accumulator += frame_dt; while accumulator >= SIM_DT { sim.tick(SIM_DT, &input); accumulator -= SIM_DT }
render(interpolation_alpha = accumulator / SIM_DT)
present()  // 记录音频/视频时间戳，做漂移校正
```

- `SIM_DT` 固定（`sync.fixed_hz`，默认 60；原版可配 30 用于逐帧复现）；
- 渲染插值避免固定步长抖动；
- 漂移校正：`FramePacer::needs_correction(video_ts, audio_ts, 0.010)` → 视频超前等待、音频超前跳一步。

### 3.3 时间与同步

- `AudioClock`：设备已消费采样帧 → `elapsed_seconds()`；**唯一权威时间**；
- 视频侧：每次 present 记录 `present_ts`（`Instant` + audio 时间对照）；
- 事件调度：所有定时音效/音乐以**采样时间戳**入队，音频线程按 `AudioClock` 消费；
- 验收：`--selftest` 内断言连续 60 帧 `|video-audio| ≤ 10 ms`。

## 4. Crate / 模块布局（目标）

```
crates/
  nfs4-vfs      VIV/BIGF、QFS、大小写不敏感路径（保留）
  nfs4-assets   FSH/FRD/FCE/BNK/ASF/TGA/POS/FFN/文本（保留 + 132B 运行时视图）
  nfs4-render   THRASH 兼容 API + Vulkan 后端（现 nfs4-gfx 重命名）
  nfs4-audio    解码线程 + 混音器 + SDL3 设备 + 事件队列
  nfs4-sim      车辆物理、AI、比赛规则（固定步长、无渲染依赖）
  nfs4-game     场景/赛道/相机/HUD/菜单/状态机（组合层）
  nfs4-app      SDL3 窗口/输入/主循环/命令行
  nfs4-tools    资源 CLI（保留）
```

依赖方向：`app → game → sim/render/audio → assets → vfs`；**禁止反向依赖**；
`render` 与 `audio` 互不依赖，通过 `game` 编排。

## 5. 渲染设计（nfs4-render）

- **API**：`ThrashDevice` 提供 `clip/window/flush/present/clear/read_rect/write_rect/talloc/tupdate/set_texture/set_state/draw_*`；
  - `set_state(StateId, StateValue)`，`StateValue::{U32, F32, Ptr}`（修正指针/float 状态）；
- **顶点**：`Rvx`（32B，`#[repr(C)]`）唯一提交格式；`unsafe` POD，GPU 直传；
- **管线缓存键**：`(depth, zwrite, cull, blend)` 四元组（vulkana 同款），另加 `alpha_test`/`fog_mode`；
- **着色器**：`thrash.wgsl` 扩展为 vulkana 语义：
  - PushConstants 14 项（`screenSize, flags, alphaTestFunc/Ref, depthBiasRaw, compatibilityDepthOffset, fogMode/Density/Near/Far/Color/DepthNear/DepthFar, gamma`）；
  - 顶点：CPU 转 clip + 透视 UV + 仿射 UV 两套；
  - 片元：alpha test、仿射/透视二选一、雾三模式、gamma、depth bias；
- **深度**：`depthBiasRaw`（0..16，/32768）+ 兼容偏移，用于路面标线/贴花；
- **纹理**：`TextureId(u32)` 句柄；上传自动 mip 链；`tupdate` 只更新 level 0（文档化）；
- **错误**：`ThrashError`（thiserror），panic 仅用于不变量断言。

## 6. 资源管线

- `GameData`（VFS）→ `assets::*` 解码为 CPU 结构 → 主线程上传 GPU；
- 资源缓存键：`(archive, name)`，LRU（纹理/网格）；音频 bank 常驻；
- 大文件（ASF/MicroTalk/赛道）走 worker，主线程只接收 `Arc<Decoded>`；
- 流式：音乐/语音按块解码，环形缓冲；不一次性解压整轨；
- 约束：只读玩家安装目录；不写游戏数据；缓存写 `cache/`（YAML/二进制索引）。

## 7. 音频设计（nfs4-audio）

- **设备**：SDL3 audio stream，48 kHz / f32 stereo（可配 YAML）；
- **混音线程**（= eacsnd serve 线程等价物）：
  - 读事件队列（无锁 SPSC）→ 分配 voice → 混音 → 写设备；
  - 每个 voice：样本源（BNK/ADPCM/MicroTalk/ASF PCM）、循环点、音量、3D 位置、滤波；
  - 3D：距离衰减 + 左右声像 + 多普勒（可选）；EAX 环境仅做混响预设；
- **事件时间戳**：`AudioEvent { at_frame: u64, kind, params }`，混音线程按 `AudioClock` 消费；
- **延迟查询**：`mix_latency_ms()` = 排队帧/采样率（对应 `iSNDdirectmixlatency`）；
- **与画面同步**：见 §3.3；音乐事件由游戏侧按 sim tick 排队，不直接播放；
- **验收**：引擎声循环、轮胎/碰撞事件、音乐切换在 10 ms 内对齐。

## 8. 输入设计

- SDL3 事件 → `InputState { steering, throttle, brake, gear_up/down, camera, menu... }`；
- 键盘扫描码映射保持原版布局（WASD/方向键/手柄）；
- 时间戳随帧进入 sim；菜单输入与驾驶输入分离。

## 9. 玩法/状态机（nfs4-game）

- `AppState`: `Boot → Frontend(Menu) → Race → Results → Replay`；
- Race：`RaceState { lap, laps, position, racers, time, best }`（已有）+ 检查点/圈计时；
- 相机：追尾/保险杠/回放，插值跟随；
- HUD：POS 布局 + FFN 文本 + 指针/小地图（后视镜后续）；
- 菜单：按反编译 `TEXT/FEART/MNU` 逐步实现（P4）。

## 10. 物理/AI（nfs4-sim）

- 固定步长 60 Hz；`Vehicle { mass, gears, torque, wheelbase, slip, ... }` 从 `carp.txt`；
- 轮胎：侧偏角 + 抓地极限（已有原型）；悬挂/碰撞按反编译公式补齐；
- AI：VRoad 走线 + 速度曲线 + 橡皮筋（P2 后期）；
- 赛道边界：VRoad `leftWall/rightWall`；碰撞/出界惩罚；
- 可测试：无渲染依赖，纯 `step(dt)`。

## 11. 错误/日志/配置

- 库层 `thiserror` 具体错误；应用层 `anyhow` 上下文；
- `tracing`/`log` 结构化日志，关键路径带地址注释（原版函数）；
- 配置仅 YAML（`nfs4.yaml`），schema 版本化；原版 INI 只经导入器转 YAML。

## 12. 测试与验收

| 层 | 手段 |
|---|---|
| 解析器 | 单测 + `verify` 全量 1,279 文件 |
| 渲染 | 单测（变换/裁剪/状态）+ 截图回归（`--screenshot`，与 reference 对比） |
| 同步 | `--selftest` 断言 `|video-audio| ≤ 10ms`，CI 跑 120 帧 |
| 物理 | 数值回归（给定输入序列 → 期望位姿/速度） |
| 音频 | 混音单测（正弦/静音/削波）、事件时间戳断言 |
| 平台 | Windows 本地；Ubuntu 26.04 + lavapipe；macOS 26 + KosmicKrisp |

## 13. 移植顺序（每步可验收）

1. `nfs4-render`：状态值类型 + 管线缓存 + 雾/alpha/gamma/depth bias（对齐 vulkana）；
2. `nfs4-audio`：SDL3 设备 + 事件队列 + BNK/ADPCM 播放 + 延迟查询；
3. `nfs4-game`：主循环阶段化（sim/render 分离、插值、present 时间戳）；
4. `nfs4-sim`：轮胎/边界/碰撞完善，AI 走线；
5. 菜单/本地化/CDB；6. 平台实机。

原版地址映射见 [ENGINE_MAP.md](ENGINE_MAP.md)、[MAIN_LOOP.md](MAIN_LOOP.md)、
[VULKANA_RE.md](VULKANA_RE.md)、[EACSND_RE.md](EACSND_RE.md)。

## 14. 风险与决策记录

| 风险 | 缓解 |
|---|---|
| vulkana 的 Vulkan 细节庞大（1,525 函数） | 只移植行为：状态→管线/采样器映射，不复制代码 |
| 音频线程与主线程竞争 | 无锁队列 + `Arc` 不可变 bank；音频回调零分配 |
| 固定步长与原版帧率不一致 | `sync.fixed_hz` 可配；用漂移断言回归 |
| 反编译类型不完整 | `#[repr(C)]` 结构 + 访问模式验证 + verify 全量数据 |
| 平台差异（MoltenVK/KosmicKrisp） | 只使用 Vulkan 1.3 核心 + 可选扩展，CI 三平台 |

**已定决策**：
- 不用 ECS/场景图（原版是显式状态机 + 批提交）；
- 不用 wgpu（用户要求裸 Vulkan，且要复刻 THRASH 状态语义）；
- 保留 `Rvx` 32B 提交格式（ABI 契约）；
- 音频主时钟（而非墙钟）。
