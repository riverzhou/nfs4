# 零售取证资产清单（重要数据资产，勿删）

> 这些是从**零售游戏运行时**抓下来的 A 级证据。二进制本体不进 git（`build/` 已忽略，
> 且属于游戏衍生数据），**但从中提取的数值必须留在仓库里**：
> 见 [`docs/data/retail_snapshot.json`](data/retail_snapshot.json)。

## 资产位置与指纹（本地 `build/rdc/`）

| 文件 | 大小 | sha256 前 16 位（前 4 MiB） | 内容 |
|---|---|---|---|
| `ready1.rdc` | 2 760 370 | `2bdbe0712598c26b` | RenderDoc 抓帧（4K 帧，F12 触发）|
| `ready1.xml` | 2 084 192 | `52cbe10134b14b60` | 该帧 1889 个 chunk：576 draw / 576 描述符绑定 / 39 push constants |
| `ready1.bin` | 178 159 616 | `2bb0cfced3e926b3` | `nfs4.exe` 可读内存镜像（170 个区间）|
| `ready1.bin.ranges.json` | 9 699 | — | 区间表：`start/end/offset`，供读取器定位 |
| `thumb.png`（上一帧）| 2 223 765 | — | 2048×1152 无损呈现结果（HUD 全可见）|

> **丢失后的重抓**：`python tools/research/retail_snap.py launch` →
> 停到参考位置 → `python tools/research/retail_snap.py snap NAME`。

## 已经提取并入库的数值

[`docs/data/retail_snapshot.json`](data/retail_snapshot.json)（由
`python tools/research/dump_extract.py build/rdc/ready1.bin -o docs/data/retail_snapshot.json` 生成）：

```json
ambient_red/green/blue : 100 / 100 / 100      ← 零售不做环境光压暗
fog_color_argb         : 0x009696C8           ← (150,150,200)
fog_density            : 30
fog_horizon            : 0.75
fog_regions            : 4
screen                 : 3840 x 2160
hud_scale_x / hud_scale_y : 4.5 / 4.5         ← 双轴同一比例 = h/480
hud_text_scale         : 27.0                 ← h/80
hud_scale_106 / _30    : 27.0 / 72.0
light_theta / light_rho: 0.77 / 0.15
```

### 这些数值直接回答的问题

| 问题 | 结论 |
|---|---|
| 环境光是不是 0.75？ | **不是**，零售是 100（不缩放）。我们的 0.75 属补偿 |
| 雾色/密度/地平线是否与 INI 一致？ | **完全一致**（150,150,200 / 30 / 0.75 / 4 段）|
| HUD 是单轴还是双轴缩放？ | **双轴同一比例** `h/480`（4.5 @2160），640×480 画布按高度等比缩放 |
| 文字比例 | `h/80` = 27 @2160 ✓ 与我们一致 |

## 用法（每次都先用它，而不是先看截图）

```bash
# 1) 从新抓的内存里提取常量（生成可提交的 JSON）
python tools/research/dump_extract.py build/rdc/ready1.bin -o docs/data/retail_snapshot.json

# 2) 读任意地址（排查具体结构体时）
python tools/research/dump_read.py build/rdc/ready1.bin 0x7C3DD8:u32 0x81154C:hex32

# 3) 从抓帧里读绘制结构
#    - 每次 draw 的 vertexCount / 描述符绑定 / push constants
#    - 见 docs/ALIGNMENT_SOURCES.md 第 2b 节
```

**规则**：判断"是否和原版一致"时，先查这些结构化数值；截图只用于最终确认构图。
