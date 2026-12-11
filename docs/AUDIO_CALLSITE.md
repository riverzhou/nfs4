# 游戏 ↔ eacsnd 音频契约（调用点证据）

证据：`nfs4.exe` 反编译 `0x548E2C`（音频加载器）、`0x549118`（初始化）、
全 exe 对 `dword_9E6D7x/8x` 全局的引用统计；`eacsnd.dll` 反编译与导入表。

## 加载与胶水（0x548E2C）

```c
hModule = LoadLibraryA("eacsnd.dll");
if (GetProcAddress(hModule, "_iSNDdllversion@0")() != 1179653 /*0x120005*/) return -11;
// 8 个回调交给驱动：
setfunctions(sub_548C04, sub_548BE0, 0, 0, sub_548C50,
             sub_548C14 /*printf 日志*/, sub_548BEC /*3D 源*/, sub_548C58 /*3D 目标/listener*/);
dword_9E6D78 = caps;   dword_9E6D7C = start;  dword_9E6D80 = stop;
dword_9E6D84 = mixlatency; dword_9E6D88..90 = record*;
dword_9E6D94 = fxinit; dword_9E6D98 = serve;
dword_9E6D9C = create3dbuf; dword_9E6DA0 = removebuf; dword_9E6DA4 = play3d;
dword_9E6DA8 = pos3d; dword_9E6DAC = vol; dword_9E6DB0 = fxlevel;
dword_9E6DB4 = rate;  dword_9E6DB8 = stopbuf;
```

## 关键发现：音频是**独立线程**，不是每帧 serve

全 exe 引用统计（排除加载器本身）：

| 全局 | 游戏侧引用 |
|---|---|
| `serve` (0x9E6D98) | **0 处**（仅加载器赋值） |
| `mixlatency` (0x9E6D84) | **0 处** |
| start/stop | 0x549118（初始化/关闭） |
| create3dbuf/play3d/pos3d/vol/rate/fxlevel/fxinit/stopbuf | 声音创建/更新处各 1 处 |

`eacsnd.dll` 导入 `CreateThread`（`KERNEL32!CreateThread`），并在
`iSNDdirectstart` 中建立混音线程；`iSNDdirectserve` 由该线程循环调用。
所以原版是 **音频线程自由运行 + 视频独立呈现**，游戏只在需要时创建/更新 3D 声音。

这也修正了一个容易误解的点：`0x4933C0` 每帧推进的是**音乐/语音事件调度**
（写入 `dword_729430`），不是混音器本身；混音器在自己的线程里。

## 对我们的同步设计的意义

- 我们的 `AudioClock`（设备已消费采样帧）+ SDL3 回调线程 = 原版混音线程，
  架构一致；
- 事件（引擎/轮胎/碰撞/音乐）应按**采样时间戳**排队，由音频线程消费；
- 视频侧记录 present 时间戳，与 `AudioClock` 比较，>10 ms 时等待/跳步
  （`timing.rs` 已实现）；
- 不再把“每帧 serve”写进设计：`AUDIO_SYNC.md` 已相应修正。

## 待研究

1. `iSNDdirectstart` 创建的线程周期/事件（`CreateEventA` + `WaitForSingleObject`）；
2. 8 个回调的具体签名与调用频率（混音格式、3D listener 更新）；
3. `iSNDdirectfxinit/fxlevel` 的 EAX 参数范围（已有错误字符串提示）。
