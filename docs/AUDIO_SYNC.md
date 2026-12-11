# 画面/声音精确同步

**需求**：画面与声音必须精确同步；不允许“音频按帧播放、画面按墙钟走”的松散实现。

## 原版证据（反编译）

| 地址 | 行为 |
|---|---|
| `0x5113E0` | 每帧入口：更新 → 渲染准备 → `0x4933C0`（音频/音乐推进）→ `flush`/`pageflip` |
| `0x4933C0` | 每帧推进音乐/语音调度，返回值存入 `dword_729430`（音频侧时间） |
| `0x491390` | 扫描活跃声道（`dword_68DB34`，70 dword/声道），取最新时间戳 |
| `0x491AA0` | 按事件回调推进声音，回调返回 1/2 时触发一次播放 |
| `0x46CF80` | flush → pageflip → `setstate(46, v)`（呈现侧节流） |

结论：原版**先推进音频时间，再呈现**；时间基准是音频流/声道时间戳，不是单纯墙钟。

补充（见 [AUDIO_CALLSITE.md](AUDIO_CALLSITE.md)）：实际的 DirectSound 混音在
**eacsnd 自己的线程**里（导入 `CreateThread`），`serve`/`mixlatency` 游戏侧从不直接调用；
游戏只做音乐/语音事件调度与 3D 声音创建。因此我们的“SDL3 音频回调线程 + AudioClock”
与原版架构一致，而不是“每帧调 serve”。

## 设计（本仓库）

- **主时钟 = 音频**：SDL3 音频回调每交出 N 帧，`AudioClock::advance(N)`；
  `elapsed_seconds()` 是唯一权威时间。
- **帧时间**：`FramePacer` 由 `SyncMode` 决定：
  - `audio_master`（默认）：墙钟 dt 仅用于收敛，带 100 ms 上限与指数平滑；
  - `fixed`：固定 60 Hz（原版行为，便于逐帧复现）；
  - `off`：调试用，不节流。
- **漂移校正**：`FramePacer::needs_correction(video, audio, 0.010)`；
  视频超前 >10 ms 时等待一帧，音频超前 >10 ms 时跳过一次模拟步。
- **事件调度**：引擎声/轮胎/碰撞/音乐全部以**采样时间戳**排队，
  在音频回调里按 `AudioClock` 消费，不在渲染帧里直接播放。
- **顺序固定**：`audio_tick → sim → draw → present`（对应 0x5113E0 的顺序）。

## 配置（YAML）

```yaml
sync:
  mode: audio_master   # audio_master | fixed | off
  fixed_hz: 60
```

## 漂移监控（本轮新增）

- 主循环每帧计算 `audio_s = frame_clock / rate` 与 `video_s = 启动至今`；
- 记录最大 `|video − audio|`，退出时输出；超过 `sync.max_drift_ms`（默认 100）告警；
- **dummy 驱动不适合验证漂移**（回调不按实时推进，实测 126–215 ms 属预期），
  真实设备/CI 上用 `SDL_AUDIODRIVER` 默认后端再验证；
- 自动校正（视频等待/跳步）暂未启用；
- **round 82 尝试**：改用 `SDL_OpenAudioDeviceStream(..., callback=None)` + 自带喂数线程
  的方案在真实设备上**段错误（exit 139）**，已回退；回调模式仍保留。后续需先查
  SDL3 原始 stream 的线程/生命周期约束（或改用 `SDL_PutAudioStreamData` 的官方回调
  模式继续喂数），再解决供数不足；
- **round 83 诊断**：用 `SDL_GetAudioStreamFormat` 确认流为 **48000 Hz / 2ch / F32**
  （33056 = SDL_AUDIO_F32LE），回调请求 960 B = 120 帧；而 WASAPI 端点实际只以
  约 1/2.8 实时速度消耗（300 帧内混音 9720 帧 ≈ 0.2 s，墙钟 0.58 s）。
  说明**本机音频端点本身欠消费**（疑似虚拟/未接扬声器端点），不是帧数换算错误；
  回调帧数学已按 F32 立体声（8 B/帧）修正。漂移断言需在真实扬声器端点上重测。
- **round 81 真实设备实测**（Windows WASAPI）：300 帧内 `frame_clock` 仅前进约
  0.78 s（37320 帧），而墙钟约 2.8 s → 音频回调明显落后于实时。尝试“视频等待音频”
  反而把漂移放大到 2 s，已回退。结论：先修 SDL3 流的持续供数/队列（当前回调只在
  underrun 时触发），再谈漂移校正；否则“音频主时钟”会被饿死。

## 已实现

- `nfs4-engine::timing::{AudioClock, FramePacer, SyncMode}`；
- 应用主循环改用 `FramePacer`（不再直接 `min(0.1)`）；
- 单测：采样时钟、固定步长、卡顿钳制、漂移判定（4 项）。

## 待接（音频落地时）

1. SDL3 音频流回调里驱动 `AudioClock`（`sdl3` 的 `AudioStream` 回调）；
2. 引擎声循环、轮胎/碰撞事件按采样时间戳调度；
3. 音乐 ASF/EA ADPCM 解码线程与主混音器的重采样/缓冲策略；
4. 在 `--selftest`/CI 中加入 A/V 漂移断言（音频时钟 vs 呈现时间戳 ≤10 ms）。
