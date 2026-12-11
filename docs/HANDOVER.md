# 阶段交接（round 58/60）

本文件在自动推进阶段末更新：**哪些可用、证据在哪、还缺什么、下一阶段从哪进入**。
权威状态仍以 [README.md](../README.md) 状态矩阵与
[ASSET_FORMATS_STATUS.md](ASSET_FORMATS_STATUS.md) 为准。

## 1. 逆向资产（全部本机 `re/`，gitignore，不入库）

| 二进制 | 规模 | 产物 |
|---|---|---|
| `nfs4.exe` | 6,369 函数 | 6,359 Hex-Rays C + 10 asm、`types.h`、`globals.csv`(7,681)、`imports/exports`、`index.json`、模块图谱 |
| `vulkana.dll` | 1,525 函数 | 1,508 C + 17 asm、`types/globals/imports/exports`、SPIR-V 反汇编（顶点/片元） |
| `eacsnd.dll` | 296 函数 | 全部 C、19 导出、混音/延迟/回调契约 |

流水线：`tools/ida/{decompile_all,decompile_driver,export_types_globals,export_failed_asm}.py`、
`tools/analysis/{source_index,ini_globals,thrash_dispatch}.py`、`tools/analysis/spv_dump.py`。
方法论文档：[REVERSE_ENGINEERING.md](REVERSE_ENGINEERING.md)、[PORTING.md](PORTING.md)。

## 2. 已实现且可复跑

**渲染**：Vulkan 1.3 裸 ash；THRASH ABI（48 导出子集、状态机、纹理/回读）；
`StateValue::{U32,F32,Ptr}`；`ViewStateKey` 16 条管线缓存（cull 暂关）；
depth bias(state 24)、alpha test(36/64)、gamma(46)；**GPU 雾三模式**（linear/exp/exp2，
`render.gpu_fog`，CPU 回退）；mipmap；4:3 letterbox；HUD.QFS 24 精灵 + POS + FFN 文本 + 指针。

**玩法**：`carp.txt` 动力总成、自动换挡、自行车转向、横向抓地、VRoad 边界碰撞；
`--drive` / `debug.autodrive`；`--menu` 标题覆盖层。

**音频**：`nfs4-audio` 确定性混音器（增益/等功率声像/变调/循环/采样级事件）、
BNK 适配（重采样/循环点）、SDL3 输出、15 slot 引擎声交叉淡化、滑移/撞击、3D 距离/声像、
A/V 漂移监控（`sync.max_drift_ms`）。

**工具**：`verify`（1,279 文件）、所有资源导出、`ltb-info`/`curve-dump`、`spv-dump`。

**质量门**：`scripts/verify_platform.sh <game>` 一条命令跑
fmt/clippy(-D warnings)/build/test/selftest/verify/截图；Windows 11 实测全绿。

## 3. 最近一次验收（本机，Windows 11 + RTX 4090）

```
fmt OK · clippy 0 warnings · build OK · 60 tests
--selftest PASS（writerect/readrect + lockwindow 回读）
verify OK（1,279 文件：92 VIV / 2,827 成员 / 317 QFS / 7,267 FSH /
            4,020 FRD 块 / 1,033,516 多边形 / 7,175 BNK 槽 / 18,904 字符串）
UK 截图 target/platform.png
```

## 4. 未完成（按优先级）

1. **P1 渲染**：ZR 路面精确 UV/标线（当前 VRoad 近似 + depth bias）、`SKY.QFS` 云层合成、
   真 LOD（按距离选 chunk）、道具动画、后视镜/小地图/损伤面板内容；
2. **P2 物理/AI**：悬挂/车身姿态、轮胎滑移率、碰撞盒、驱动形式、AI 走线与比赛规则、警车；
3. **P3 音频**：MicroTalk(codec 9)、ASF 音乐流式、EAX 混响/遮挡、真实设备漂移校正；
4. **P4 流程**：`MNU`/`FEART` 菜单树、`TEXT.*` 本地化绑定、生涯/CDB、多人/回放/存档；
5. **P5 平台**：macOS 26 + KosmicKrisp、Ubuntu 26.04 + lavapipe 实机日志/截图。

## 5. 下一阶段入口（反编译依据）

| 任务 | 地址 / 文档 |
|---|---|
| 赛道绘制/UV | `DRAW_CHAIN.md`（drawtrimesh 调用者、0x4549C0 顶点语义） |
| 帧循环/呈现 | `MAIN_LOOP.md`(0x5113E0)、`FRAME_LOOP.md`(0x46CE10) |
| 引擎曲线 | `ENGINE_METADATA.md`（LTB/CTB、0x42F350 消费公式、16.16 参数待定） |
| 音效索引 | `AUDIO_CALLSITE.md`、`EACSND_RE.md`（serve/线程/延迟） |
| 渲染状态 | `THRASH_STATES.md`、`RENDERER_VALUES.md`、`VULKANA_SHADERS.md` |
| 菜单/本地化 | `ENGINE_MAP.md`（FEART/TEXT 线索）、`ASSET_FORMATS_STATUS.md` |

## 6. 61–71 轮补充（视觉保真）

- 新增 `docs/REFERENCE_ACCEPTANCE.md`（三张原版图逐项验收：R1–R6 / T1–T4 / H1–H5）；
- 方向光 + 环境光（`render.lighting`）、UV 尺度 2.5m、植被公告板（`render.billboards`）、
  ZR 路面 VRoad UV 恢复、alpha test；
- 负结果已记录：ZR21 不是车道线；chunk 9 无贴花层；0x4549C0 只是透明网格提交器；
- 当前状态：R1/R3/R4/R6 🟡，其余 ❌；赛道绘制入口仍在 0x4D2F10/drawtristrip 候选中。

## 7. 61–93 轮视觉进展（验收驱动）

- 三张参考图验收表 `REFERENCE_ACCEPTANCE.md`：R1–R6 / T1–T4 / H1–H5；
- 光照：方向光 + 环境光、gamma 0.65 校准（平均 RGB 42→65，参考 77）；
- 车辆：FCE 顶点法线光照 + Blinn 高光；
- 植被：相机朝向公告板（仅 FTS/FTR/FTY/TRE/HAY/GRS/TUA）+ alpha test（可调）；
- 墙面：法线切向/上向一致 UV（窗口竖排、无轴跳变）；路面 ZR 用 VRoad 墙宽归一化；
- 天空：CH* 云层平铺；纹理：8× 各向异性；
- 后视镜：反向相机 + scissor 第二场景 + NDC X 镜像翻转（真实反射）；
- 负结果：ZR21/TRK*/chunk 9/0x4549C0 均被排除或定位，记录在各文档；
- 当前：🟡 R1/R3/R4/R5/R6/T1/T4/H4；❌ R2/T2/H5；**未达参考图标准**；
- 最终数字：10,946 行 Rust、15 测试二进制 / 61 tests、clippy 0、verify 1,279 文件。

## 8. 工程约束（不变）

- 不提交游戏数据/反编译产物；`re/decompiled/`、`re/ida/bin/drivers/` 均 gitignore；
- 只改 YAML 配置；INi 仅导入；
- 每轮改动：`scripts/verify_platform.sh` + 截图 + 文档矩阵；
- 移植遵守 `PORTING.md`：类型化、`Result`、无 `unwrap`（库层）、`unsafe` 仅 FFI。
