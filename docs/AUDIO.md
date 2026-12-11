# 音频子系统（解码 / 混音 / 同步）

## 解码

| 容器/编码 | 状态 | 实现 | 证据 |
|---|---|---|---|
| BNK (PT headers) | ✅ | `nfs4-assets/src/audio.rs` | 218 个文件、6,998 变体全解 |
| PCM 8/16-bit | ✅ | 同上 | codec 0：289 变体 |
| EA ADPCM (codec 7) | ✅ | 同上 | 1,285 变体，与参考逐字节一致 |
| **EA MicroTalk (codec 9)** | ✅ | `nfs4-assets/src/microtalk.rs` | 5,424 变体；C1TLOC12 频谱验证 |
| ASF 音乐 | ✅（整段加载） | `audio::parse_asf` | GAME1 循环播放 |
| 流式音乐 | ❌ | — | 仍一次性读入内存 |
| 混响 / EAX | ❌ | — | 未接 |

`nfs4-audio/src/bank.rs` 通过 `assets_audio::Bank::decode` 取 PCM，因此 codec 9
在游戏内加载路径（引擎声、音效、语音 bank）中立即可用。

## 混音

- 确定性混音器：增益/声像（常数功率）/速率/循环/线性插值；
- 采样级事件队列（`frame_clock + N` 精确触发）；
- 引擎声 15 slot 交叉淡化、滑移、撞击、3D 距离/声像、警笛；
- 混音器 master gain 与 5 个音量字段（`config.dat` 0xEC/0xF8/0xFC/0x100/0x104）联动。

## SDL3 设备与同步

- 回调驱动的 `SDL_AudioStream`（48 kHz/2ch/f32）；
- **回调 `requested` 是帧数（每声道样本数），不是字节数**（182 轮修复，之前只产出 1/8
  音频，漂移最高 2176 ms）；
- 真实设备（WASAPI）实测 **max A/V drift 12–17 ms**（阈值 100 ms）；
- 每 120 帧输出 `audio drift` 日志，退出时汇总 `max A/V drift`。

## 未完成

- MicroTalk 语音事件映射（警用电台/计时提示）尚未接原版触发逻辑；
- 音乐流式解码与混响；
- 多声道（>2）与 EAX 环境参数。
