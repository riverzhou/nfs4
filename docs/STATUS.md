# 当前状态（R461）

一页纸说明这个项目现在到哪了、差在哪、为什么差。

## 数字

| 口径 | 参考 | 现在 |
|---|---|---|
| `uk_road` | `docs/images/reference/uk_road.jpg` | **20.897** |
| `uk_tunnel` | `docs/images/reference/uk_tunnel.jpg` | **19.250** |
| `uk_hud` | `docs/images/reference/uk_hud.jpg` | **19.832** |
| 抓帧 | `build/rdc/thumb1.png` | **19.102** |

（2048×1152 / 2730×1536 逐像素平均绝对差；`bash scripts/check_reference_metrics.sh`）

## 三个子目标

| 子目标 | 状态 |
|---|---|
| HUD 每个子系统 100% 像素级一致 | **未达成**（14.82–42.53）|
| 渲染与参考数据完全一致 | **未达成** |
| 先静态后动态 | **达成** |

## 差在哪（每一项都有证据，见 `docs/HUD_ALIGNMENT.md` / `docs/VISUAL_GAPS.md`）

| 残差 | 根因 | 为什么做不了 |
|---|---|---|
| `uk_road` 最大残差 | 地形轮廓：参考有山坡处**探针 no hit** | FRD 数据里没有那段地形；`cull_distance` 放宽 10 倍无变化 |
| `uk_road` 天空顶部亮带 | **在镜内**，不在主天空（R457 更正） | 镜内是另一段路景（资产）|
| `uk_tunnel` 洞壁暗 | 参考是暖灰有灯光渐变 | 隧道判定不覆盖该几何；强制开启过曝（45.66）|
| `uk_hud` 后视镜 42.53 | 镜内缺整条街（树线/墙/桥）| 864 次补树 + 12 方向扫描全部无效 |
| 表盘 20–28 | 官方只有**一张** `LSPD 128×64` | 提亮/染色/缩放/换贴图全部更差 |
| HUD 文字 | 用的就是零售 `640.FFN` | 字号/过滤已封死；差在位图放大边缘 |

## 已经做对的（可核对）

- 四视角机位：全赛道扫描验证，`uk_tunnel` 已修正到**真正的隧道**（弧长 2390）
- HUD 布局：`HUD1`（另三套全部更差）
- 字体：`640.FFN`（另两个变体更差）
- 全景背板：`HDC2`（16 张全部试过）
- 表盘几何：位置/半径/刻度/角度全部收敛（起止角 128° / 258°）

## 判断标准（重要）

**区域均值有盲区**：它衡量亮度/梯度分布，不衡量"画面里是不是那个东西"。
R399 的实证：**三个像素指标一致认为"树林比隧道更接近隧道参考"** ——
所以 `uk_tunnel` 从 17.53 换成真隧道而退到 19.25 是**主动接受的回退**。

采纳改动的判据是**三视角同向改善 + 画面无退化**（`tools/research/vsweep.py`）。
本轮前后**拒绝了 6 次"指标更好"的改动**，合计约 0.15。

## 怎么跑

```bash
cargo build
./target/debug/nfs4.exe --config configs/s1_road.yaml --width 2730 --height 1536 --frames 2 --screenshot out.png
bash scripts/check_reference_metrics.sh
python tools/research/tri.py <参考> <渲染>      # mad / ssim / edge 三指标
```

调试开关见 `docs/DEBUG_TOOLS.md`。

## 可复现性

四个数值在 **debug 与 release 构建下相同**（R386、R466 两次核对，四位小数）：

| 口径 | debug | release |
|---|---|---|
| `uk_road` | 20.8972 | **20.8972** |
| `uk_tunnel` | 19.2499 | **19.2499** |
| `uk_hud` | 19.8320 | **19.8316** |
| 抓帧 | 19.1016 | **19.1016** |

`cargo test --workspace --release` 同样 76 通过。
**验收数字与构建配置无关** —— 没有未定义行为、未初始化读取或 debug 专属路径。

另：三条无关赛道（`AQUATICA` / `COUNTRY` / `EMPIRE`）正常出图，
本阶段新增的选项（`panorama` / `ambient` / `rival_arcs` / `NFS4_CAM_ARC`）
在未配置时不改变它们的行为。
