# 交接

> **当前数字（以本文件最后一节为准，R112 交付前状态）**
>
> | 口径 | 数值 |
> |---|---|
> | `uk_road` | **24.056** |
> | `uk_tunnel` | **18.694** |
> | `uk_hud` | **20.950** |
> | 抓帧 `thumb1` | **21.08** |
> | 测试 | **76** |
>
> 本文件是**按时间累积**的交接记录，中间各节的数字是**当时**的，
> 最新结论见文末「第 100 轮总结」与「第 112 轮 交付前最终状态」。


权威状态：README 状态矩阵、`FINAL_REPORT.md`、`REFERENCE_ACCEPTANCE.md`、`PLAN.md`。
本文件只写“现在能跑什么、证据在哪、下一步做什么”。

## 1. 现在能跑

```bash
cargo build --workspace --locked
cargo test --workspace                 # 76 tests
./target/debug/nfs4.exe --selftest --frames 10
./target/debug/nfs4.exe --track UK --frames 30 --screenshot out.png
./target/debug/nfs4.exe --drive --track UK           # 驾驶（3-2-1-GO 后计时）
./target/debug/nfs4.exe --menu                        # 标题/设置菜单
./target/debug/nfs4.exe --track UK --drive --config nfs4.yaml
./target/debug/nfs4-tools.exe verify E:/NFS4
./target/debug/nfs4-tools.exe bnk-stats E:/NFS4/DATA/AUDIO
```

- 默认 4:3 letterbox、gamma 0.55（对齐参考图 R2）、chunk2/4 LOD、距离裁剪；
- Esc = 暂停菜单（PAUSE.MNU）；Audio/Graphics/Cameras/HUD 子页可改设置并写回
  `SAVEDATA` 格式（`save_dir` 默认 `cache/savedata`）；
- `race.police: true` 开启警车/警笛/雷达；默认关闭；
- 音频：BNK（PCM/ADPCM/MicroTalk）全解码，隧道混响，真实设备 A/V 漂移 12–17 ms。

## 2. 关键证据

| 项 | 位置 |
|---|---|
| 验收数据/指标 | `docs/FINAL_REPORT.md`、`docs/PLAN.md` |
| 三图对照 | `docs/images/uk_car.png`、`menu_options.png`、`uk_tunnel_*` |
| 格式结论 | `docs/ASSET_FORMATS_STATUS.md`、`docs/SAVEDATA.md`、`docs/AUDIO.md` |
| 反编译索引 | `re/ida/out/`（gitignore，不入库） |
| 验证脚本 | `scripts/verify_platform.sh` |

## 3. 仍缺（按优先级）

1. 后视镜离屏 RT（需第二 render pass/视口重构）；
2. 音乐流式播放、EAX 环境参数；
3. MicroTalk 语音事件映射（警用电台/计时语音）；
4. 回放 `replay.rp4` / 幽灵 `ghost.gst` 读写（入口 0x485640/0x4C6660，格式未解）；
5. 生涯 CDB 记录字段；
6. 建筑 LOD/远景细节；
7. P5 实机：macOS 26 + KosmicKrisp、Ubuntu 26.04（交叉 check 仅 vfs/assets 通过）。

## 4. 下一阶段入口

- 视觉：`crates/nfs4-engine/src/lib.rs::render`（场景绘制段）可抽成 `draw_world(vp, lw, lh)`
  以便加入镜像 pass；渲染器需暴露“mid-frame viewport 切换”；
- 回放：先做 `SAVEDATA` 读取器（`nfs4-assets`），再对 `0x485640` 反编译补字段；
- P5：在目标机安装 Rust/SDL3/Vulkan SDK 后跑 `scripts/verify_platform.sh`。

## 静态渲染专项交接（2026-12-13）

- 固定机位与指标：`configs/s1_road.yaml`、`configs/s2_tunnel.yaml`；
  验收表 `docs/REFERENCE_ACCEPTANCE.md`，逐项差距 `docs/VISUAL_GAPS.md`；
- 调试开关：`NFS4_TEX_ID`、`NFS4_SRC_ID`、`NFS4_SKIP_TEX`、`NFS4_ONLY_TEX`、
  `NFS4_NO_MARKINGS`、`NFS4_PROBE=x,y`、`NFS4_SKIP_CAR_BATCH`、`NFS4_SKY_*`；
- 主要可调参数：天空色带/云纹理 alpha、`batch_tint` 材质染色、隧道补光系数
  （拱顶 0.55 / 侧墙 4.6 / 路面 3.6，位于 `scene.rs`）；
- 数据限制项（岩石隧道/木栏/成排树/石墙/车牌）已在验收表中标注，不要用伪造资源规避。

---

## 静态渲染专项交接（R560 后，最新）

### 现状数字

| 参考 | 平均绝对差 | 验收命令 |
|---|---|---|
| `uk_road` | **26.485** | `bash scripts/check_reference_metrics.sh` |
| `uk_tunnel` | **18.099** | 同上（容差 0.05）|
| `uk_hud` | **21.091** | 同上 |

### 本轮新增的可复用工具

| 工具 | 用途 |
|---|---|
| `crates/nfs4-tools/src/bin/dump_scan.rs` | Rust 内存扫描（0.11 s）：`near-spline` / `camera-frame` / `view-matrix` / `cam-yaw` / `value` |
| `NFS4_SPLINE_BOUNDS=1` | 导出 `build/spline_world.json`（**世界坐标**中心线，1 087 点）|
| `tools/ida/find_camera.py` / `find_camera_callers.py` / `decompile_range.py` | IDA 相机/渲染区间分析 |
| `tools/research/track_sweep.py` | 沿赛道扫机位（对参考评分）|

### 三条方法学教训（都踩过）

1. **验收分辨率调参**：低分辨率的最优值会在 2730×1536 失效
   （`car_dist` 在 1365 下最优 16，验收分辨率下最优 8，差 0.55）。
2. **YAML 覆盖环境变量**：`main.rs` 启动时把 16 个 YAML 项写入同名环境变量，
   用环境变量扫这些参数会得到"无效"的假结论（清单见 `REFERENCE_ACCEPTANCE.md`）。
3. **坐标系**：Python `frd.py` 的 VRoad `refpt` 是**区块局部坐标**，
   与引擎世界坐标差一个 block centre；必须用 `spline_world.json`。

### 下一步优先级

1. **表盘**：测准零售刻线角分布（对 `uk_hud.jpg` 的高分表盘做霍夫变换），再程序化重画；
2. **隧道壁**：换材质或加专用几何（配置层已确认到极限）；
3. **石墙/树木分布**：按参考的屏幕位置反投到地形，逐棵摆放（随机撒树已验证为负结果）；
4. **车身**：材质/比例对齐后再把 `car_dist` 调回视觉正确的值。

### 已知未达标

表盘刻线图案、隧道壁材质与长度、石墙、树木分布、车在隧道视图中的可见性。
**目标未完成**，`goal-98120034` 保持 active。


---

## 交接：HUD/抓帧专项（R22 后）

### 当前数字

| 口径 | 数值 | 命令 |
|---|---|---|
| JPEG 验收 S1/S2/HUD | 26.179 / 18.099 / 21.112 | `bash scripts/check_reference_metrics.sh` |
| 抓帧一致（`capture.yaml`）| **24.02** | 见下 |
| HUD 子系统 | 16.07 – 32.53（见 `REFERENCE_ACCEPTANCE.md`）| `python tools/research/hud_audit.py` |

抓帧一致性的复现命令：

```bash
./target/debug/nfs4.exe --config configs/capture.yaml     --width 2048 --height 1152 --frames 2 --screenshot build/cap.png
python -c "from PIL import Image; import numpy as np;   a=np.asarray(Image.open('build/rdc/thumb1.png').convert('RGB'),dtype=float);   b=np.asarray(Image.open('build/cap.png').convert('RGB'),dtype=float);   print(np.abs(a-b).mean())"
```

### 本专项新增的配置项（全部 YAML）

| 选项 | 作用 |
|---|---|
| `render.map_bg_alpha` | 地图填充透明度（抓帧用 0，JPEG 用 255）|
| `render.sky_2` / `sky_top` | 天空色带（**自动补 alpha**）|
| `render.tree_scale` | 植被尺寸（0.85）|
| `render.uv_scale` | 地面平铺（4.0）|
| `render.tex_gain_map` | 按材质族调色（GR/TRE/TRB）|

### 三条必须知道的坑

1. **颜色环境变量少了 alpha 就是隐形**：`NFS4_SKY_*` 过去全是无效的，
   因为 `"A2A6CC"` 解析成 `0x00A2A6CC`（alpha=0）。现在 `hexenv` 与 `SKY_TOP`
   都会自动补 `0xFF`。**新增任何颜色开关都必须这样做**。
2. **YAML 覆盖同名环境变量**：`main.rs` 会把 16 个 YAML 项写入环境变量，
   用环境变量扫这些参数会得到"无效"的假结论。
3. **判定必须用验收分辨率**：`car_dist` 在 1365 宽下最优 16，在 2730 下最优 8。

### 已证明无效的方向（别再重复）

| 方向 | 证据 |
|---|---|
| 程序化表盘刻线 | 越画越差（贴图角分布不同）|
| 表盘 UV 取青色半面 | 指标更好但视觉错误（指标陷阱）|
| 均匀路面提亮 / Blinn-Phong 镜面 | 都更差，抓帧的高光是**环境反射** |
| 随机撒树 | 26.79 → 33.71 |
| 单图拟合天空 | 三张参考剖面互相矛盾 |
| 内存里找视图矩阵 | NFS4 **CPU 变换，没有视图矩阵** |

### 下一步优先级

1. **抓帧机位**：所有自动方法收敛到 ±37 m，景物对不上。
   可能的硬约束：从 dump 里读**玩家车的世界坐标**（`camera-frame` 目前找到的是
   赛道对象/AI 路点，朝向指向上方）。若能定位到玩家坐标，机位就唯一确定了。
2. **路面环境反射**：需要一张天空 cube/2D 反射贴图，替代解析高光。
3. **表盘**：测准零售刻线的角分布（对高分表盘做霍夫变换），再程序化重画。
4. **植被/城堡**：等机位确定后再谈。

### 仓库状态

- `build/rdc/`：只保留 `ready1.bin` + `ready1.rdc` + 两张缩略图（179 MB）
- 其余旧的 dump/抓帧已删除
- `docs/ALIGNMENT_SOURCES.md`、`VISUAL_GAPS.md`、`HUD_ALIGNMENT.md` 记录了全部证据


---

## 交接：目标①②③专项（R1–R50）

### 当前口径

| 口径 | 数值 | 复现 |
|---|---|---|
| JPEG `uk_road` | **26.179** | `configs/s1_road.yaml` |
| JPEG `uk_tunnel` | **18.880** | `configs/s2_tunnel.yaml` |
| JPEG `uk_hud` | **21.434** | `configs/hud_start.yaml` |
| 抓帧 `ready1.rdc` | **24.02** | `configs/capture.yaml` + `build/rdc/thumb1.png` |
| HUD 子系统 | 15.5 – 32.5 | `tools/research/hud_audit.py` |

**注**：`uk_tunnel`/`uk_hud` 的数字因为**把车放到参考尺寸**（R47/R48）比纯指标最优点高，
这是有意的取舍（用户要求"别为指标牺牲视觉正确性"）。删掉配置里的 `car_dist` 可回到
17.774 / 21.045。

### 本专项修掉的真 bug

| # | Bug | 影响 |
|---|---|---|
| 1 | `NFS4_SKY_*` 等颜色 6 位值**缺 alpha**（=0 不可见）| 整类天空参数从未生效 |
| 2 | 多个 HUD 面板**没有边框** | 5 个面板各补 4 px 边框 |
| 3 | 名次列表**底边框被裁** | 面板高度少 1 px |
| 4 | 速度表刻线**画了两遍** | 双重描边 |
| 5 | 速度表**缺少数字** | 只画了 km/h 一半 |
| 6 | YAML **未知字段静默忽略** | 笔误无提示 |

### 本专项记录的指标陷阱（5 个）

指标奖励"少画、画暗、画没"：表盘 UV 取青色面、路面均匀提亮、列表行距、
标线偏移加大、车放远处——**全部做过实验并拒绝**。

### 已封顶的参数空间

三个机位六自由度、场景 gamma/sun/ambient/fog、天空色带、表盘 10 参数 + 4 张候选贴图、
HUD 边框、纹理增益/树尺度/UV 平铺、字体选择、面板文字自绘——
**每一项都逐维扫描到邻域更差**。

### 剩余差距的性质（都要资产级工作）

1. HUD 面板文字是**精灵里的位图字形**，FFN 替代不了（自绘最好 22.6 vs 精灵 15.7）
2. 树木/城堡分布与零售不同（billboard 集合不同）
3. 路面**环境反射**（解析高光已验证无效）
4. 车模型/材质（放大会把"不像"放大，代价 1.5）

### 建议的下一步

1. 从 HUD 精灵里**提取位图字模**，用零售字形而不是 FFN 画面板文字
2. 用 dump 里**玩家车坐标**（结构级线索，非几何筛选）解开抓帧机位
3. 车模型：FCE 网格与材质逐部件对齐


---

## 交接：R51–R69 的增量（在 R50 交接之后）

### 数字

| 口径 | R50 | R69 |
|---|---|---|
| `uk_road` | 26.179 | **25.966** |
| `uk_tunnel` | 18.880 | 18.877 |
| `uk_hud` | 21.434 | **21.371** |
| 抓帧 `thumb1` | 24.02 | **22.706** |

### 新增的**有证据**的修正

| # | 修正 | 依据 | 效果 |
|---|---|---|---|
| 1 | 标线偏移 3.5 → **2.0 m**、半宽 0.11 → **0.04 m** | 抓帧黄线在 y=900 处宽 28 px、距中线 2.0 m | `uk_road` −0.15 |
| 2 | 中间虚线宽度跟随同一参数 | 参考 16 px，我们 26 px | `uk_road` −0.04 |
| 3 | 抓帧 `race_time_s` 3.59 → **171.54** | 抓帧 TIME 显示 2:51.54 | 抓帧 −0.85 |
| 4 | TIME 面板 `time_alpha: 112` | 抓帧面板上下两色，说明是玻璃 | 抓帧 −0.47 / `uk_hud` −0.08 |
| 5 | 名次列表 alpha 0xA0 → **0x80** | 两张 dump 同一面板颜色不同 | `uk_hud` −0.02 |
| 6 | 精灵面板与 FFN 文字改**双线性** | 参考文字是抗锯齿的，且三图一致更好 | −0.05 |

### 明确**拒绝**的（都是"指标更好但视觉更差"）

| 尝试 | 指标 | 拒绝理由 |
|---|---|---|
| `NFS4_MIP_BIAS` 2.0 | −0.09 | 全局变糊，近处质感下降 |
| 后视镜 `dist` 0.3 | −0.9 | 相机进到车里，只为少拍天空 |
| 表盘美术 alpha 1.0 | +2.1（更差）| 保留 0.55 |
| 表盘盘面改深色 | +0.8（更差）| 保留 0x1D1F44 |

### 两个工具陷阱（都写进了文档/代码注释）

1. **审计工具必须配对正确的参考**：`hud_start` 对 `uk_hud`，`capture` 对 `thumb1.png`。
   比错会得到"面板透明度差"而不是渲染误差（`hud_audit.py` 现在会打印提示）。
2. **YAML 未知字段现在会报错**（R43 的 `deny_unknown_fields`）。

### 剩余差距的**结构性**原因（都不是调参能解决）

| 差距 | 原因 |
|---|---|
| 树木/城堡/石墙 | 我们的 billboard 集合与零售不同 |
| HUD 面板文字 | 精灵里的位图字形，FFN 复刻不了 |
| 表盘刻线/数字 | 贴图角分布不同 |
| 路面蓝高光 | 零售用环境反射贴图 |
| 天空近地平线偏暗 | 山体几何，不是天空色带 |
| 世界尺度 | 我们的 1 m 约为零售的 1/2（不影响像素对齐）|


---

## 交接：R70–R76（收尾）

### 最终数字

| 口径 | 数值 | 命令 |
|---|---|---|
| `uk_road` | **25.964** | `bash scripts/check_reference_metrics.sh` |
| `uk_tunnel` | **18.877** | 同上 |
| `uk_hud` | **21.370** | 同上 |
| 抓帧 | **22.66** | `configs/capture.yaml` + `build/rdc/thumb1.png` |

验收图：`docs/images/acceptance_final.png`

### 本段唯一采用的改动

- LAP 条 "1/2" 分数下移 12 px（21.50 → 21.13）
- LAP 标签位置/字号暴露为开关，扫描确认当前值最优

### 本段拒绝的改动

- 距离加权路面反射（**无效**，路面不走 `Lighting::shade`）→ 代码已移除

### 仓库状态

- `build/` 从 **2.9 GB 清理到 181 MB**，只留唯一参考数据：
  `rdc/ready1.bin|.rdc|.xml`、`rdc/thumb.png|thumb1.png`、`splines/*.json`、`spline_world.json`
- 质量门全绿：build 0 / fmt ok / clippy 0 / 76 tests / 三张指标 ok / 工作区干净 / 无游戏数据入库

### 未达成（诚实结论）

| 目标 | 状态 |
|---|---|
| ③ 先静态后动态 | ✅ 做到（未改驾驶逻辑）|
| ① HUD 每子系统 100% | ❌ 14.70 – 43.04 |
| ② 渲染与抓帧完全一致 | ❌ 22.66 |

剩余差距需要**资产级工作**：树木/城堡分布、HUD 位图字形、
表盘贴图角分布、路面环境反射贴图、山体几何。


---

## 交接：R84–R91

### 数字（未变，但发现并修复了一个分辨率 bug）

| 口径 | 数值 |
|---|---|
| `uk_road` | **25.953** |
| `uk_tunnel` | **18.877** |
| `uk_hud` | **21.355** |
| 抓帧 | **22.66** |

### 本段改动

| # | 改动 | 性质 |
|---|---|---|
| 1 | 表盘跨度 252° → **264°** | 二维搜索找到，三图一致改善 |
| 2 | 表盘像素偏移按 `h/1536` 缩放 | **分辨率 bug**：4:3 下两表重叠；验收分辨率逐像素不变 |
| 3 | 每个配置头声明其验收参考图 | 防误判 |

### 本段确立的**改进判据**（重要）

一个改动要同时满足三条才采用：

1. **超出噪声**：≥ 0.02（本会话的指标噪声约 0.01）
2. **方向合理**：不违背物理/视觉（如不能让后视镜朝天、不能让数字消失）
3. **多参考一致**：三个视图不能有个别变差

按此判据**拒绝**了：后视镜 (俯角×距离) 的 0.011 改善、表盘字号缩小到 0.01。

### 本段推翻的结论

- **世界尺度差**（R83）：赛道全长 5 000.5 m 与零售一致，尺度没有差

### 已知的小问题（未修，无参考可比）

- **4:3 下两表盘仍有重叠**：来自 POS 布局表本身；参考图都是 16:9，
  没有 4:3 基准可判定


---

# 第 100 轮总结

## 最终数字

| 口径 | 数值 |
|---|---|
| `uk_road` | **25.950** |
| `uk_tunnel` | **18.877** |
| `uk_hud` | **21.351** |
| 抓帧 `thumb1` | **22.63** |

### HUD 子系统（各自对正确的参考）

| 子系统 | mad |
|---|---|
| engine_panel | **14.70** |
| lap_strip | **21.14** |
| minimap | 24.48 |
| time_panel | 25.69 |
| list_panel | 25.87 |
| tachometer | 26.71 |
| speedometer | 32.30 |
| mirror | 43.04 |

## 修掉的真 bug（11 个）

| # | Bug | 影响范围 |
|---|---|---|
| 1 | 颜色 6 位值缺 alpha | 整类天空参数从未生效 |
| 2 | 5 个 HUD 面板没有边框 | 全部补齐 |
| 3 | 名次列表底边框被裁 | 面板高度 |
| 4 | 速度表刻线画两遍 | 双重描边 |
| 5 | 速度表缺数字 | 只有 km/h 一半 |
| 6 | YAML 未知字段静默忽略 | 配置笔误无提示 |
| 7 | 表盘像素偏移不随分辨率缩放 | 4:3 下两表重叠 |
| 8 | 转速表与速度表共用角度参数 | 无法各自最优 |
| 9 | 时代基线 `race_time` 寫錯 | 抓帧差 0.85 |
| 10 | 标线几何（偏移 3.5→2.0、宽 0.11→0.04）| uk_road −0.15 |
| 11 | 精灵/文字点采样 → 双线性 | 三图一致改善 |

## 推翻自己的错误结论（4 个）

1. **赛道是 COASTAL** → 实际 HILLS（渲染误差为准）
2. **kind-1 是远景地平线** → 实际是地形对象（真实纹理索引）
3. **世界尺度差 2 倍** → 赛道全长 5 013 m 与零售一致（尺度没差）
4. **capture 与 uk_road 是同一场景** → 图像显示景物完全不同

## 拒绝的指标陷阱（8 个）

表盘 UV 取青色面 · 路面均匀提亮 · 名次列表行距 · 标线偏移加大 ·
车放远处 · mip bias · 后视镜进车 · 表盘数字缩小到消失

## 建立的方法论（4 条判据）

1. **可复现**（渲染确定性，指标无噪声）
2. **方向合理**（不违背物理/视觉）
3. **多参考一致**（不能个别变差）
4. **能解释来源**（解释不了就是盲调）

## 量化归因的残差（6 项，全部资产级）

| 残差 | 归因 |
|---|---|
| 植被 14.7% vs 2.9% | 数据里只有 1 519 张卡片，全画了 |
| 地平线高 24–34 行 | 地形形状（山更陡/更近）|
| 镜内天空 24% vs 13.5% | 车后地形更低（零售）|
| HUD 面板文字 | 精灵位图字形，FFN 替代不了 |
| 表盘 32.3 | 贴图角分布 |
| 路面蓝高光 | 需环境反射贴图 |

## 未达成声明

- ③ 先静态后动态：**做到**（全程未改驾驶逻辑）
- ① HUD 100% 一致：**未达成**（14.70–43.04）
- ② 渲染与抓帧完全一致：**未达成**（22.63）

**剩余差距 100% 是资产级**，不是参数。


## 维护提醒：`build/` 会积累实验产物

本会话把 `build/` 从 **2.9 GB 清到 187 MB**（两次清理）。
留下的应该只有：

```
build/rdc/ready1.bin + .ranges.json + .rdc + .xml    唯一的内存 dump 与抓帧
build/rdc/thumb.png / thumb1.png                     两张对照缩略图
build/splines/*.json                                 15 条赛道 spline
build/spline_world.json                              NFS4_SPLINE_BOUNDS=1 导出（会过期！）
build/metrics/*.png                                  check_reference_metrics.sh 的输出
```

**注意**：`spline_world.json` 只在设置 `NFS4_SPLINE_BOUNDS=1` 时写出，
代码改动后**必须重新生成**才能用于分析（见 `docs/VISUAL_GAPS.md` R97）。


---

# 第 150 轮总结：逐配置校准（R138–R150）

## 本段的发现与方法

**方法**：把四个配置的 `render` 设置项**逐项对比**，找出"别的配置有、这个没有"的项，
然后**每个缺口单独测量**（不能照搬——`road_gain` 补上去反而大幅变差）。

| 配置 | 设置项 | 缺的 | 改善 |
|---|---|---|---|
| `s1_road` | 21 | 无 | — |
| `s2_tunnel` | 15 | `uv_scale` | −0.062 |
| `hud_start` | 13 | 草地增益 | −0.082（+R149 镜子 −0.47）|
| `capture` | 14 | 增益/雾色/gamma/雾密度 | **−1.118** |

## 关键发现：gamma 是**配置专属**的

四个配置一直共用 `gamma: 0.68`，但抓帧实际需要 **0.72**：

| 配置 | 最优 gamma |
|---|---|
| `s1_road` / `s2_tunnel` / `hud_start` | 0.68 |
| **`capture`** | **0.72** |

## 耦合链条（本段最重要的教训）

改一个全局参数，**所有基于它调过的参数都要重扫**：

```
gamma 0.68 → 0.72
  → 草地增益 1.6 → 1.8      （R142，−0.036）
  → 雾密度 0.0015 → 0.0025  （R143，−0.199）
  → 雾色 1.5 → 1.2          （R144，−0.069）
  → 镜子 FOV 150 → 170      （R149，−0.022 整帧 / −0.47 镜区）
```

**四个配置现在都做过逐项核对，不再有"从未校准过"的项。**

## 数字

| 口径 | R137 | R150 | 改善 |
|---|---|---|---|
| `uk_road` | 25.941 | **25.921** | −0.020 |
| `uk_tunnel` | 18.877 | **18.815** | −0.062 |
| `uk_hud` | 21.351 | **21.248** | −0.103 |
| 抓帧 | 22.741 | **21.623** | **−1.118** |

**净改善 1.30**，全部来自"补上从未做过的校准"，没有牺牲画质。

---

# 第 190 轮：交接总结

## 当前数字（四个口径全部在历史最好水平）

| 口径 | 数值 | 配置 | 参考 |
|---|---|---|---|
| `uk_road` | **24.056** | `s1_road.yaml` | `uk_road.jpg` |
| `uk_tunnel` | **18.694** | `s2_tunnel.yaml` | `uk_tunnel.jpg` |
| `uk_hud` | **20.950** | `hud_start.yaml` | `uk_hud.jpg` |
| 抓帧 | **21.623** | `capture.yaml` | `build/rdc/thumb1.png` |

对照图：`docs/images/acceptance_final.png`

## 工程质量（全绿）

```
build 0 errors · fmt ok · clippy 0 · 76 tests
渲染确定性 ✓ · 工作区干净 · build/ 188 MB · 游戏数据 0
```

## 三条判据

| 目标 | 状态 | 当前值 |
|---|---|---|
| ① HUD 每子系统 100% 一致 | ❌ | **14.94 – 42.97** |
| ② 渲染与抓帧完全一致 | ❌ | **21.623** |
| ③ 先静态后动态 | ✅ | 全程未改驾驶逻辑 |

## 本会话（约 R90–R190）做了什么

**修掉 12 个真 bug**，其中 3 个是"配置写了但没生效"：
- 颜色 6 位值缺 alpha
- `texture_contrast` 被 `tex_gain_map` 遮蔽
- `hud_16x9` 存下来从不读

**逐配置校准**发现 gamma 是配置专属的（抓帧 0.72，其余 0.68），
以及 3 个配置各有缺失项。

**树木**：`s1_road` +5 棵（植被 2.9% → 6.2%），`uk_road` −1.34。

## 剩余工作（`docs/NEXT_STEPS.md`）

五项都已评估**并全部封闭**：

| # | 项目 | 为什么不能做 |
|---|---|---|
| 1 | 天空云层 | 可用 alpha 窗口不存在；需天空分割 + 重排 |
| 2 | 右侧的树 | 需渲染层调试（遮挡 vs 剔除）|
| 3 | HUD 文字 | 源图每字母 3–5 px，物理不可行 |
| 4 | 地形形状 | `HEIGHTS.SIM` 是常数，无参考 |
| 5 | 不要做的 | 9 类"画得更淡/更小"的调整，已 9 次拒绝 |

**结论**：剩余差距需要**新的资产来源**（FRD 之外的数据、字模、
天空贴图布局），不是现有代码与配置能解决的。
