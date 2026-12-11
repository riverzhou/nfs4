# eacsnd.dll（游戏音频驱动）逆向

对象：`E:/NFS4/eacsnd.dll`（47,616 B，PE32）。副本与反编译产物在本机
`re/ida/bin/drivers/audio/`、`re/decompiled/eacsnd/`（gitignored，不随仓库分发）。

## 规模

| 项 | 值 |
|---|---|
| 函数 | **296** |
| Hex-Rays 成功 | 296（0 失败） |
| 字符串 | 60（含 DirectSound/EAX 错误路径） |
| 导出 | 19 个 `_iSNDdirect*` |

## 导出与职责（证据）

| 导出 | 作用 |
|---|---|
| `iSNDdirectstart@8` | 创建 DirectSound、主缓冲、设置协作级与格式；失败路径字符串齐全 |
| `iSNDdirectstop@0` | 停止/释放 |
| **`iSNDdirectserve@0`** | 每帧混音泵：`GetStatus`(+36) → 丢失则 `Restore`(+80)+`Play`(+48)；`GetCurrentPosition`(+16) 取播放/写游标，按 16 字节对齐（`& 0xFFFFF0`），处理环形回绕（`dword_40A934` = 缓冲字节数） |
| **`iSNDdirectmixlatency@0`** | 返回**毫秒级延迟**：`1000 * (playCursor 差值) / dword_40A93C`（`dword_40A93C` = 每秒字节数） |
| `iSNDdirectsetfunctions@32` | 保存 **8 个回调**（音乐/语音/混音提供者），供 serve 调用 |
| `iSNDdirectcreate3dbuf@28` | 创建 3D 次缓冲 |
| `iSNDdirectplay3d@32` / `stopbuf@4` / `removebuf@4` | 3D 播放控制 |
| `iSNDdirectpos3d@12` / `vol@8` / `rate@8` | 位置/音量/频率 |
| `iSNDdirectfxinit@12` / `fxlevel@8` | EAX 效果初始化与湿/干电平（字符串：`param1/2 OUT OF RANGE FOR EAX`） |
| `iSNDdirectrecordstart/packet/stop@16/4/0` | 录音（回放/语音） |
| `iSNDdirectcaps@4` | 能力查询 |
| `iSNDdllversion@0` | 版本 |

全局：`dword_40A8E8` = `IDirectSound8*`（vtable 调用 +16 `GetCurrentPosition`、
+36 `GetStatus`、+48 `Play`、+80 `Restore`）；`dword_40A934` = 缓冲字节数；
`dword_40A93C` = 每秒字节数；`dword_40A900/904` = 写/播放游标。

## 音画同步结论（对应 AUDIO_SYNC.md）

1. 原版每帧在 **pageflip 之前**调用 `iSNDdirectserve`（混音泵），与我们
   `audio_tick → sim → draw → present` 的顺序一致；
2. `iSNDdirectmixlatency` 提供**毫秒延迟**，游戏可直接用它把呈现对齐到音频游标；
3. 混音由 **8 个游戏侧回调**驱动，事件（引擎声/轮胎/碰撞）在回调里按时间戳取样本；
4. 我们的 Rust 实现应等价建模：
   - SDL3 音频流回调 = `serve`；
   - 已排队采样帧 / 采样率 = `mixlatency`；
   - `AudioClock` 以“设备已消费帧数”为主时钟，present 时记录视频时间戳，
     漂移 >10 ms 时等待/跳步（已在 `timing.rs` 实现判定）。

## 待办（P3）

1. 反编译 `iSNDdirectstart`/`create3dbuf` 的格式/3D 参数结构，整理成 Rust 结构体；
2. 解码 8 个回调的调用时机与数据布局（音乐流/语音/引擎循环）；
3. SDL3 实现：环形缓冲 + 回调混音；`mixlatency` 用队列深度计算；
4. 端到端验收：引擎声循环与画面同步（≤10 ms 漂移断言）。

## 法律

eacsnd.dll 及其反编译产物是第三方二进制/衍生内容：仅本机 `re/` 保存，不入库、不再分发。
