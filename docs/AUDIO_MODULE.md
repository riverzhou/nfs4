# nfs4-audio：离线混音器与采样级事件队列

按 [REBUILD_ARCHITECTURE.md](REBUILD_ARCHITECTURE.md) §7 实现的第一个音频模块：
**确定性、无设备依赖**，可在 CI 里用单测验证；SDL3 设备只是它的输出端。

## API

```rust
let mut mixer = Mixer::new();          // 48 kHz stereo f32
let sample = Arc::new(Sample::from_mono(&pcm)?); // 或 Sample::new(interleaved)
let mut voice = Voice::new(sample);    // rate/gain/pan/looping
mixer.add(voice);
let mut out = vec![0.0f32; 960 * 2];   // 20 ms
mixer.render(&mut out);                // 推进 frame_clock（音频主时钟）
```

- **`Sample`**：交错立体声 `f32`，可选循环区间（`with_loop`），带边界校验；
- **`Voice`**：`position`（分数帧）、`rate`（pitch）、`gain`、`pan`、`looping`；
- **`pan_gains`**：等功率声像（-1 左 / 0 中 / +1 右）；
- **`Mixer::render`**：线性插值、饱和钳制、`frame_clock` 推进；
- **`EventQueue`**：`AudioEvent { at_frame, AudioCommand }`，`pop_due(frame)` 只在到点时取出。

## 与原版契约的对应

| 原版（eacsnd） | 本模块 |
|---|---|
| 混音线程（`CreateThread`）+`serve` | `Mixer::render` 由 SDL3 回调驱动 |
| `iSNDdirectmixlatency` | 排队帧数 / sample_rate（后续在设备层实现） |
| 8 个游戏回调 | 后续 `AudioBank` + `EventQueue` 的 `Play/StopAll` 命令 |
| 3D 位置/音量/频率 | `Voice::{pan,gain,rate}`，3D 衰减在事件生成侧计算 |

## 测试（8 项，`cargo test -p nfs4-audio`）

静音推进时钟、增益/硬左声像、等功率中置、循环保活、非循环结束、
双倍速率时长、事件按帧到期、循环区间校验。

## 待接

1. SDL3 音频流设备（`sdl3` audio stream 回调）→ 驱动 `Mixer::render`；
2. `AudioBank`：BNK/EA ADPCM/MicroTalk/ASF → `Sample`（含循环点）；
3. 3D 声源与 `mix_latency_ms()`；
4. `--selftest` 增加音频/视频漂移断言（≤10 ms）。

## BNK 适配（本轮新增）

- `nfs4_audio::bank::pcm_to_sample(pcm, channels, rate, target_rate, loop_start, loop_end)`：
  i16 → `f32` 立体声，线性重采样到设备率，循环点按比例缩放；
- `nfs4_audio::bank::load_bnk(bytes, target_rate)`：解析 BNK（复用 `nfs4-assets`），
  每个 slot/variant 转成 `Sample`；
- 5 项单测：mono 复制、立体声顺序、重采样长度/循环点、零采样率、空数据。

## SDL3 设备（本轮新增）

```yaml
audio:
  enabled: true
  sample_rate: 48000
  demo_tone: true    # 220 Hz 循环，用于设备冒烟
```

- `device::AudioEngine::start(&sdl, rate)`：`open_playback_stream` + `resume`，
  回调里锁 `AudioState` → 应用到期事件 → `Mixer::render` → `put_data_f32`；
- `AudioEngine::{add_clip, push, latency_ms, frame_clock}`；
- `latency_ms` = 流中排队字节 / (rate×8)（设备缓冲未计，dummy 驱动下为 0）；
- 事件**采样级生效**：`AudioState::process` 在事件帧处切分缓冲区，
  `EventQueue::pop_due` 返回 `(at_frame, command)`；两项集成测试验证
  “事件帧之前静音、之后精确起播”和“边界前后混音”；
- 冒烟证据（`SDL_AUDIODRIVER=dummy`）：`audio: SDL3 stream started`、
  `13056 frames mixed`，说明回调与混音链路真实运行。

## 引擎声（本轮新增）

- `Mixer::add_tracked` / `voice_mut` / `stop_voice`：可连续控制同一 voice；
- `AudioState::play_looping(name, gain, pan) -> Option<u64>`、`set_voice(id, rate, gain)`；
- 引擎在 `spawn_car_at_start` 读取 `DATA/CARS/<CAR>/CAR.VIV` 内的 `careng.bnk`，
  用 `bank::load_bnk` 转成 48 kHz 样本，播放第一个 slot 的循环；
- `update_drive` 每 tick 用 `engine_slot_mix(rpm, slots)` 在 15 个 slot 间
  **交叉淡化**（相邻两路增益和恒为 1），`rate = rpm/4000`（0.55..2.4），
  按速度叠加负载增益；其余 voice 增益置 0（常驻、无重新分配）；
- `engine_slot_mix` 有 4 项单测（空 bank、单 slot、交叉和、红线钳制）；
- B911 实测：**15 bank slots → 15 voices**，dummy 驱动下行驶 240 帧混音 **5,632 帧**。

## 轮胎/撞击音效（本轮新增）

- `DATA/AUDIO/SFX/SCRATE.BNK`（4 个 slot）→ 常驻 skid 循环 voice；
  `skid_gain(slip, speed)`：|slip|>0.12、speed>4 m/s 才发声，随滑移与速度增大；
- `DATA/AUDIO/SFX/GEN.BNK` slot 5 → impact 单次音；墙面碰撞（`wall_hits` 增加）
  触发 `play_once`，0.25 s 冷却，`impact_gain(speed)` 随速度；
- 纯函数单测 2 项（skid/impact 阈值与缩放）；
- **诚实说明**：slot 语义（哪一声是撞击/哪种滑移）尚未从 eacsnd/GEN.BNK 元数据确认，
  当前 slot 选择是占位，后续按反编译的 SFX 索引表修正。
- dummy 证据：`impact sfx: speed 0.0 m/s`（出生点强制压墙触发一次）。

## 引擎元数据（LTB/CTB）

见 [ENGINE_METADATA.md](ENGINE_METADATA.md)：`CRDl` v2 头、6 个参数、8520 B 数据区；
`params16` 中的 15 与 15 个引擎 slot 一致，slot 前缀为升序索引。当前 rpm→slot
仍是近似映射；LTB/CTB 的 8 块×（CTB 512B + LTB 512B）表布局与重定位规则已解出
（见 ENGINE_METADATA.md），下一步按表查 slot。

## 3D 空间化

- `nfs4_audio::spatial::{Listener, distance_gain, spatial_gain_pan}`：
  - 距离衰减 `(1-t)^2`，`near` 内为 1、`far` 外为 0；
  - 声像 = 声源方向与 listener `right` 的点积（±1）；
- listener 由相机 `position/forward/right` 构造；
- 撞击音用 `spatial_gain_pan(car.pos)` 计算距离与声像；滑移音按滑移方向声像；
- 5 项单测（正前/右侧/远距/超距/后方）；
- **未做**：多普勒、遮挡、混响区（EAX 环境）——后续按反编译的 `fxinit/fxlevel` 参数补。
