# 交接与状态（截至 goal round 14/14）

本文件是自动推进阶段的交接：**哪些已经可用、哪些仍然是缺口、下一步按什么顺序做**。
状态矩阵以 [README.md](../README.md) 与 [docs/ASSET_FORMATS_STATUS.md](ASSET_FORMATS_STATUS.md)
为准；这里只写结论与路线。

## 已交付且可复现

| 能力 | 证据 |
|---|---|
| IDA 9.4 无头逆向 | `re/ida/out`：6,369 函数、5,932 字符串、14,160 调用边、80 个 Hex-Rays 种子；`tools/ida/export_re.py`、`query.py`、`search_imm.py` |
| 资源解析 | `nfs4-tools verify E:/NFS4`：92 VIV / 2,827 成员 / 317 QFS / 7,267 FSH / 4,020 FRD 块 / 1,033,516 多边形 / 7,175 BNK 槽 / 23 ASF / 18,904 字符串 / 80 POS / 895 FFN 字形，全部通过 |
| 批量工具 | `viv-list/extract`、`fsh-png`、`track-info`、`car-info`、`track-obj`、`car-obj`、`bnk-info/wav`、`asf-wav`、`text-dump`、`ffn-text`、`pos-dump` |
| Vulkan 1.3 THRASH 驱动 | 裸 ash：交换链/管线/深度/混合/纹理 mip/回读截图；`clip/readrect/writerect/tupdate/tupdaterect/treset/lockwindow`；`--selftest` PASS |
| 赛道渲染 | UK：52,795 三角形、169 纹理、4:3 letterbox、TR.INI 天空/太阳/雾、VRoad 路面 UV |
| 车辆 | B911 完整车身/车轮/涂装（FCE UV 修正）；动态网格 + 模型矩阵 |
| HUD | HUD.QFS 24 精灵 + POS 布局 + FNTF 字体（640/ARIAL）+ 圈数/圈速/名次/速度/转速/档位；HUD1 布局 |
| 驾驶（P2 预览） | `carp.txt` 质量/齿比/扭矩曲线/终传/极速 + 自动换挡；自行车转向、横向抓地/侧滑、追尾相机；`--drive` + `debug.autodrive` |
| 配置 | 仅 YAML（`nfs4.yaml` / `--config`）；原版 TR.INI 导入 `cache/env/<TRACK>.yaml` |
| 平台 | `scripts/build.sh/run.sh`、CI（Windows/Ubuntu 26.04/macOS 26 + lavapipe selftest）；**macOS/Linux 未实机验证** |

## 仍未完成（按优先级）

1. **P1 道路视觉**：ZR 路面/标线的精确 UV 组合（IDA 尚未定位绘制路径；当前 ZR 用 VRoad 坐标、其它平面投影）；`SKY.QFS` 云层合成；道具动画/LOD；后视镜/小地图/损坏面板的真实内容。
2. **P2 物理/AI**：悬挂/车身姿态、轮胎模型（侧偏角/滑移率）、碰撞、驱动形式、ABS/TCS；赛道路面高度/边界；AI 走线、比赛规则、圈速/名次、警车。
3. **P3 音频**：MicroTalk（codec 9）解码、SDL3 音频回调、3D 定位与引擎/轮胎/碰撞/环境/音乐/语音混音。
4. **P4 流程**：`.MNU` 菜单、`TEXT.*` 本地化接入、`CDB` 生涯表、多人/回放/存档/设置。
5. **P5 平台**：macOS 26 + KosmicKrisp 实机、Ubuntu 26.04 + lavapipe 截图回归、打包/签名。
6. **P6 增强**：高分辨率/HiDPI/宽屏、无帧率上限保持原版数值。

## 下一轮建议起点

- 优先做 **P2 真实轮胎模型 + 赛道边界/碰撞**（驾驶体验是“原汁原味”的核心），
  参考 OpenNFS 的 NFS4 常量（仅算法），用 `carp.txt` 已有数据；
- 并行推进 **P1 云层与 ZR 标线**（视觉差距最大）；
- 音频先做 SDL3 输出 + EA ADPCM 播放（已解码），再攻 MicroTalk；
- 每次改动遵守 `AGENTS.md` 的 DoD：build/test/selftest/截图/verify + 文档矩阵。

## 已知限制/坑

- `HUD.QFS` 的 `laps`/`time` 精灵带烘焙样例值，动态文本需先清空数字区；
- `SKY.QFS` 的 `CLD*` 是可平铺云层而非 billboard，直接贴图会变成矩形补丁；
- FRD chunk 6 是地平线条带（bit11 + HZ/MSC2 色块），不是道路车道；
- `tupdate` 只更新纹理 level 0，mip 链会暂时过期；
- 320.FFN 头部偏移与 640 不同，已兼容解析但字形映射仍需核对。
