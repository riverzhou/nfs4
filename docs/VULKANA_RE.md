# vulkana.dll（游戏自带 Vulkan THRASH 驱动）逆向

对象：`E:/NFS4/drivers/vulkan/vulkana.dll`（632,320 B，PE32），旁边有
`shader.vert.spv`、`shader.frag.spv`、`thrash.ini`、`vulkan.ini`。
副本与反编译产物在本机 `re/ida/bin/drivers/vulkan/`、`re/decompiled/vulkana/`
（均 gitignored，不随仓库分发）。

## 规模

| 项 | 值 |
|---|---|
| 函数 | **1,525** |
| Hex-Rays 成功 | 1,508（17 个 asm 兜底） |
| 字符串 | 1,666 |
| 导出 | THRASH 全套 + `NFS4_GetFrameProbeStats`、`createwindow/destroywindow/getwindowtexture/getstate/idle`、`drawsprite/drawspritemesh`，且 `drawtristrip`/`drawtrifan` 同时导出 `@8` 与 `@12` |

> 与 `docs/THRASH_API.md` 的 48 导出对照：vulkana 多出 `NFS4_GetFrameProbeStats`
> 与窗口/sprite 扩展；`@8/@12` 双版本说明它对参数个数做了兼容分发。

## 从字符串还原的架构（高置信）

- **加载/设备**：`vulkan-1.dll`、`VK_KHR_swapchain`、实例/GPU 枚举、`[VULKAN] Vulkan device ready.`；
- **交换链**：三缓冲（`[GRAPHICS][TRIPLE_BUFFER]`）、`present_id/present_wait` 的
  **PRESENT_PACING**（FIFO 队列深度受限）、acquire/present 信号量与 fence；
- **管线**：`[VULKAN] graphics pipelines created: normal=360 depthless=15`，
  失败日志 `pipeline d=%d z=%d c=%d b=%d` → **管线按 depth/z/cull/blend 组合缓存**；
- **着色器**：运行时读 `shader.vert.spv` / `shader.frag.spv`（不是内嵌）；
- **读回**：`[READRECT] swapchain transfer-source support=...`，截图走 transfer；
- **呈现/计时**：`[PERF][NFS4_CADENCE_BOUNDARY] pageflip interval=...`、
  `[PERF][NFS4_CLOCK_BOUNDARY] simulation callback gap=...`、
  `NFS4_GetFrameProbeStats` —— 驱动自己统计帧间隔/呈现节奏；
- **附加功能**（现代增强）：widescreen/race overlay、LOD 固定、UncappedFPS、
  movie MAD CPU 呈现、lens flare probe、map-name 缩放等，由 `vulkan.ini` 控制。

## 对我们项目的直接价值

1. **呈现/同步**：vulkana 用 `present_id + present_wait` 做节奏控制，并统计
   pageflip interval / simulation gap —— 与 [AUDIO_SYNC.md](AUDIO_SYNC.md) 的
   “音频主时钟 + 漂移校正”可互补：我们可记录 present timestamp 作为视频侧时间；
2. **管线缓存键**：`d/z/c/b`（depth/zwrite/cull/blend）四元组，可作为我们
   `renderer.rs` 管线缓存的参考；
3. **状态翻译**：`_THRASH_setstate` 在 vulkana 内被翻译为管线/采样器/混合状态，
   与 [THRASH_STATES.md](THRASH_STATES.md)、[RENDERER_VALUES.md](RENDERER_VALUES.md) 对照；
4. **着色器**：原驱动外置 SPIR-V；我们可以反汇编这两个 SPIR-V 与我们的 WGSL 对照
   （顶点布局/UV 约定/雾/纹理采样），修正渲染差异；
5. **读回/截图**：与我们 `readrect` 实现路径一致，可对照其格式转换。

## 下一步（按价值）

1. 反汇编 `shader.vert.spv`/`shader.frag.spv`（SPIR-V 反汇编器）并与我们的
   `thrash.wgsl` 对照（布局/采样/雾）；
2. 精读 `vulkana` 的 `_THRASH_pageflip@0`（0x1001FFB0）、`_THRASH_init@0`（0x1001EF50）、
   `_THRASH_sync`、`_THRASH_readrect`、`drawtrimesh`（0x1001EC50）与
   `NFS4_GetFrameProbeStats`（0x10012280），把状态/管线映射整理成表；
3. 之后继续 `eacsnd.dll`（音频驱动）逆向，补齐音频链路。

## 法律

vulkana.dll 与其反编译产物属于第三方二进制/衍生内容：只在 `re/` 本机保存，
**不入库、不再分发**；仓库只保留本分析与地址索引。
