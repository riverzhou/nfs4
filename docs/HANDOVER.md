# 交接（195/200 轮）

权威状态：README 状态矩阵、`FINAL_REPORT.md`、`REFERENCE_ACCEPTANCE.md`、`PLAN.md`。
本文件只写“现在能跑什么、证据在哪、下一步做什么”。

## 1. 现在能跑

```bash
cargo build --workspace --locked
cargo test --workspace                 # 73 tests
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
