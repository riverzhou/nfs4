# 实机取证记录（内存 / Vulkan 抓帧 / 窗口抓图）

> 本文件记录 2026-12 这轮“实机对拍”的全部原始数据与结论，避免丢失。
> 所有抓取物都在 `build/` 下（gitignore，**不提交游戏数据**）；
> 只有对拍用的截图副本被收进 `docs/images/reference/`。

## 1. 实机渲染路径

`E:\NFS4\nfs4.ini`：

```ini
ThrashDriver=vulkan
```

- 驱动目录 `E:\NFS4\drivers\vulkan\`：
  - `vulkana.dll`（32 位，用 **Vulkan 1.4** 实现 THRASH 的驱动）；
  - `shader.vert.spv` / `shader.frag.spv`（驱动自带着色器，暴露
    `FogColor`、`FogVisibility`、`alphaTestFunc/Reference`、`depthBias`、`screenSize`、`flags`）；
  - `vulkan.ini`：`AnisotropicFiltering=16`、`AntiAliasing=8`、`Widescreen=1`、
    `FixedCarLOD=1`、`FixedTrackLOD=1`、`UncappedFPS=1`、`WindowMode=3`。
- 因为跑在 Vulkan 上，**RenderDoc 可以直接抓帧**。

## 2. 抓帧流程（可复现）

```bash
# 1) 在游戏目录下用 RenderDoc 启动（会注入 Vulkan 层）
build/tools/RenderDoc_1.47_64/renderdoccmd.exe capture \
    -d "E:\NFS4" -c "D:/GitHub/nfs4/build/rdc/cap" "E:\NFS4\nfs4.exe"

# 2) 进比赛后触发抓帧（默认 F12）
python tools/research/sendkey.py <pid> f12

# 3) 导出帧图（缩略图 = 抓帧当时画面）
build/tools/RenderDoc_1.47_64/renderdoccmd.exe thumb \
    --out=build/rdc/thumb.png --format=png build/rdc/race.rdc

# 4) 导出完整调用流（XML，无需 GUI）
build/tools/RenderDoc_1.47_64/renderdoccmd.exe convert \
    -f build/rdc/race.rdc -o build/rdc/race.xml -c xml
```

产物（`build/rdc/`）：

| 文件 | 说明 |
|---|---|
| `race.rdc` | 2,723,188 B 抓帧容器（内嵌 275,934 B JPEG 缩略图） |
| `race.xml` | 2,074,625 B，1,875 个 chunk 的可读调用流 |
| `thumb.png` | 2048×1152 帧图 |

对拍基准（已收进仓库）：

- `docs/images/reference/uk_chase.jpg` —— 用户实机截图（2730×1536，白色 Diablo）；
- `docs/images/reference/uk_tunnel_live.png` —— RenderDoc 抓帧画面（隧道出口望向城堡）。

## 3. 抓帧结论（`race.xml`）

| 项 | 值 |
|---|---|
| Vulkan 版本 / App | 1.4.0（`ThrashVulkan`） |
| chunk 总数 | 1,875 |
| `vkCmdDraw` | **569**（无索引绘制） |
| 顶点总量 | **16,956**（≈5.6k 三角形） |
| 单批最大 | 1,206 顶点；最常见 6 顶点（285 次）、12 顶点（123 次） |
| `vkCmdBindPipeline` | 53；`vkCreateGraphicsPipelines` 8 |
| viewport/scissor 变更 | 5 / 5 |
| render pass | 3（主画面 / 后视镜 / HUD） |
| `vkCmdPushConstants` | 39（60 B，`screenSize`+`flags`+`alphaTestFunc`+`alphaTestReference`+`depthBiasRaw`） |
| `vkCreateImage` | 79 |
| 渲染目标 | **3840×2160**（游戏以 4K 渲染再缩到窗口） |

纹理规格（`vkCreateImage`）：

| 尺寸 | 格式 | mip |
|---|---|---|
| 1×1 / 8×8 / 16×16 / 32×32 / 64×64 | `R8G8B8A8_UNORM`(37) | 1 |
| 128×128 | 同上 | 8 |
| 256×256 | 同上 | 9 |
| 3840×2160 | 44 / 126 | 1（颜色/深度附件） |

管线状态（8 条，全部一致的关键项）：

| 状态 | 值 | 含义 |
|---|---|---|
| `cullMode` | **0** | `VK_CULL_MODE_NONE` —— 零售**从不剔除背面** |
| `topology` | 3 | `TRIANGLE_LIST` |
| `frontFace` | 1 | `CLOCKWISE` |
| `depthCompareOp` | 3 / 7 | `LESS_OR_EQUAL`（场景）/ `ALWAYS`（HUD 类） |
| 混合因子 | src=6, dst=7 | 常规 alpha 混合 |

> 我们已经据此把场景与车辆都改成双面绘制（提交 `699346a`）。

## 4. 内存取证（`tools/research/memdump.py`）

只读附加（`PROCESS_VM_READ`），按标记（FCE 魔数 `0x00101014`、TGA 头、`car.fce`/`RIVER`/`HILLS`）落盘。

| dump | PID | 区域数 | 含标记 | 资产堆 |
|---|---|---|---|---|
| `build/memdump_game` | 9712 | 748 | 308 | `0x2a10000`，67,112,960 B |
| `build/memdump_game2` | 9712 | 641 | 306 | 同上（内容一致） |
| `build/memdump_race` | 8248 | 753 | 317 | `0x2a30000`，67,112,960 B |

结论：

- 资产堆里有 **16 个 FCE**，其中玩家车 `car.fce` 为 **1649 三角形 / 1244 顶点**，
  与磁盘完全一致 —— **模型没有被简化**；
- `car.fce` 的全部 1649 个三角形 `texture_page` 都是 **0**（只用 `car00.tga`），
  `car-info` 列出的 100/200/300 只是 VIV 里存在的页；
- 源文件 `polygonFlags` 是混合位域（46 种取值，1/4/5/9/16/17/2048/…），
  其中低位 1/2 是**受损变体**，全画会互相重叠（车身“皱褶”的来源）。

### 运行时结构（从 `memdump_race` 解出）

运行时 FCE 结构（如 `0x32feb60`）：`a1[1]` = 运行时三角形数组基址（`0x3346a00`），
每条 **132 字节**：

```
+0   u32  链接指针
+4   u16  顶点数 = 3
+6   u16  纹理页
+7   u8   flags（例如 0x85 = 0x80 | 0x05；转换规则见下）
+8/12/16  u32 × 3  三个顶点指针（指向 32 字节运行时顶点）
+24  u32  0x10d1（纹理/材质索引）
+32..52   f32 × 6  UV（U0,U1,U2,V0,V1,V2）
+64..76   u32 × 3  每顶点 BGRA 颜色（已含光照）
```

运行时顶点是 **32 字节屏幕空间 RVX**（与 THRASH ABI 相同）：
`x, y (像素), z, rhw, color, specular, u, v`。
例：`pos=(1602.4,1304.2,0.714) rhw=0x3eb7065b color=0xff9b9dbe uv=(0.666,0.947)`。

> 说明零售的车辆着色是**逐顶点烘焙颜色**（我们目前用光照近似）。

### IDA 侧证据（`re/ida/out/pseudocode/fce/`）

- `sub_4EF280`：FCE 装载，校验魔数 `0x101014`，按 `132*nTris + 4*nVerts` 分配；
- `sub_4EEE40`：FCE → 运行时三角形转换：
  - 顶点指针 = `runtimeVerts + 32*局部索引`（part 内局部索引 + `partFirstVertIndices`）；
  - UV 映射 `(32,44) (36,48) (40,52)` —— 与我们解析一致；
  - `polygonFlags` 低 4 位映射到运行时 4 个布尔位：`4→bit0, 8→bit1, 1→bit2, 2→bit3`。

## 5. 窗口抓图（对照组）

`tools/research/wincap.py <pid> out.png`（`PrintWindow` + `PW_RENDERFULLCONTENT`，
失败自动回退 BitBlt）——用于快速取任意时刻的实机画面作对照。

## 6. 待办（数据已备好，尚未完成）

1. **RDC 容器解析**：头部已确认（`RDOC` + u32 + 版本 258 + u32 缩略图长度 + JPEG + 命名分节），
   分节负载是“自定义块头 + zstd”，解析后可导出**每张绑定纹理的像素**与 push constants，
   与我们的 FSH 解码/alpha 阈值逐位对照；
2. 用抓帧的 569 个 draw 还原零售的批次构成（HUD / 车 / 场景各多少批），
   与我们 `NFS4_RENDER_STATS` 的输出逐项对比；
3. 修复“隧道=混凝土廊道”问题（零售在该处画的是岩土涵洞）。

## 7. HUD 精灵真相（重要）

`DATA/GAMEART/HUD0.QFS`（或 HUD1）里的 HUD 元素是**极小的精灵**，零售把它们**点采样放大**后绘制：

| 精灵 | 尺寸 | 内容 |
|---|---|---|
| `mpfs` | 44×62 | LAP 条 + 绿色网格小地图（含一个**示例赛道轮廓**） |
| `laps` | 44×11 | “LAP 1/2” 文字条 |
| `posi` | 56×11 | “POSITION 8/8” 文字条 |
| `damb` | 61×38 | Engine/Steering/Body/Suspension + 蓝条 |
| `tikr` | 61×12 | TICKETS 0/0 |
| `oppl` | 56×56 | 名次列表示例（8 行） |
| `oppc` | 113×24 | 名次列表另一种样式 |

结论：

1. 参考图里的“块状像素感”就是**点采样放大**造成的 —— 已在 `nfs4-gfx` 增加 nearest sampler
   （提交 `552c7a5`），HUD 绘制期间启用，引擎面板原生分辨率差从 52.7 降到 50.2；
2. **不要直接画 `mpfs`**：它自带的赛道轮廓是“示例路线”，与 HILLS 真实轮廓叠在一起会明显更差
   （实测 HUD 45.2 → 47.5）；正确做法是保留自绘网格 + 动态轮廓（当前方案）；
3. 名次列表/圈数条也可继续用精灵，但需要先确认零售在 16:9 下的缩放倍率。

### TIME 面板精灵（`time` / `timc`）

- `time` 与 `timc` 都是 **41×38**，含 "TIME" 标题、边框、渐变底，**并且烘焙了示例数字**
  （`0:25.51` / `1:00.00`）；
- 直接把它们当背景画、再把真实数字盖上去会“露馅”（示例数字没被盖住），
  实测 TIME 面板区域差 54.9 → **77.0**，已回退；
- 另外这两个精灵的底色是**浅蓝灰**，而参考图（HUD1 布局）的 TIME 面板是**深海军蓝**，
  说明它们来自另一套 HUD 布局资源；
- 结论：TIME 面板继续用自绘（深蓝渐变 + 青框 + 自绘文字）。

## 8. HUD 缩放常量（来自反编译 `sub_4CE720`）

`sub_4CE720`（0x4CE720）用屏幕宽高乘上一组常量得到 HUD 缩放因子，
常量已在 exe 的 `.data` 里读出（VA 0x599693…0x5996AF）：

| 全局 | 值 | 含义 |
|---|---|---|
| `dbl_599693` | 0.0333333 = 1/30 | 行高（480 高画布 → 16 px） |
| `dbl_59969B` | 0.0125 = 1/80 | 纵向细分 |
| `dbl_5996A3` | 0.009375 = 3/320 | 横向因子（640 画布） |
| `flt_5996AB` | 0.0015625 = 1/640 | x 缩放因子 |
| `flt_5996AF` | 0.0020833 = 1/480 | y 缩放因子 |

即零售 HUD 的参照画布是 **640×480**，x 按 `w/640`、y 按 `h/480` 缩放。

**但**我们的 `HUD*.POS` 数值是归一化坐标（`(0.841,0.812) - (0.996,0.995)` 形式），
直接按 `w/640` 缩放会让 S1 明显变差（36.5 → 37.5），实测仍以“4:3 画布宽 `h*4/3`”
最贴合三张参考图；该结论连同常量已记录，供后续换成“像素坐标解析”时使用。

## 9. 用抓帧反查机位（R157）

把抓帧帧图当作目标，对全赛道做扫描（每 8 节点 × 正反两向、FOV 70、480×270、
遮住 HUD 区域）后打分：

| 采样 | 遮罩内差 |
|---|---|
| 1072_r | 34.5 |
| 536_r | 36.5 |
| 616_r | 37.2 |
| 608_r | 37.3 |

但把 1072_r / 536_r / 616_r 按 2048×1152 复渲染后，画面都不含抓帧里的
**山坡城堡 + 树林**（1072 是桥洞与厂房，616 是石墙弯道），说明：

- 抓帧所在位置要么不在我们扫描的节点上（相机高度/朝向不同），
- 要么该处的**城堡/山体几何我们没画出来**（被 600 m 裁剪或本就缺失）。

这也是 S2 出口区域（差 58.8）一直上不去的根因：参考里的“出口城堡”在我们场景里没有。

## 3. 抓帧分析（第 385 轮）

`build/rdc/race.rdc` + `race.xml`（2 MB，已导出 XML）在本轮被重新读取。

**缩略图确认**：`thumb.png` 就是参考所用的同一位置——短隧道出口、左侧城堡群、两侧树木、
左侧木栏、黄线在左白线在右、HUD 完整（LAP 1/2、TIME 0:36.82、1:53.84、POSITION 8/8）。
即：**参考 = Celtic Ruins = HILLS** 再次得到独立确认。

**抓帧统计**（新增 `tools/research/rdc_draws.py`）：

| 项 | 值 |
|---|---|
| Draw call | **569** |
| `vkCmdBindDescriptorSets` | 569（每次 draw 前绑定自己的 set）|
| 创建的 image | **79**：64×64 ×42、32×32 ×21、128×128 ×6、256×256 ×3、16×16 ×2、8×8 ×1、1×1 ×1，外加 3 个 3840×2160 帧缓冲 |
| `vkCmdPushConstants` | 39（60 字节，含变换）|

**结论**：零售是**逐张贴图**（不是图集），且在内存里只驻留约 72 张——与我们的模型一致。

**卡点**：XML 导出**不含 `vkUpdateDescriptorSets`**（0 个），也没有内联 buffer 数据，
因此"descriptor set → 贴图"的映射无法从现有导出里恢复，也就没法直接指认"画树的那次 draw 用了哪张贴图"。

**下一步（二选一）**：
1. 用 RenderDoc GUI 打开 `race.rdc`，在 Mesh Viewer 里数一下隧道出口那片树对应哪个 draw，
   记下它的纹理名/尺寸；
2. 重新导出一次，带上 buffer 数据（`renderdoccmd convert -f race.rdc -o race.xml -c xml` 的更多选项），
   我把 push constant 里的 view-projection 解出来，直接对拍机位。

### 386：用抓帧定位机位 + 发现隧道"长度"不一致

用 `build/rdc/thumb.png`（零售实帧，Celtic Ruins）做全赛道扫描（`scan_retail_frame.py`，步长 6、双向）：

| 机位 | 对零售抓帧 | 对 `uk_tunnel` 参考 |
|---|---|---|
| **node 624 反向** | **25.8** | 23.7 |
| node 606 / 612 / 534 反向 | 30.3 / 30.0 / 29.1 | 22.9 / 22.4 / 22.3 |
| **node 576 正向（当前 S2）** | 27.7 | **18.5** |

即：**官方参考 `uk_tunnel` → node 576；用户抓帧 → node 624**，两者是这条赛道上**不同的两处隧道**。

但把两者画面对照后发现一个更根本的问题：

- 零售（624 附近）：**短明洞**，洞口占画面约 1/3，外面是明亮草地、城堡、树木；
- 我们（624 反向）：**长而暗的隧道**，洞口只是远处一小块。

也就是说，**我们对这段"隧道"的几何/长度处理与零售不符**——不是差在树，而是差在
"洞有多长、洞口在哪"。这解释了为什么"树"总也找不到：零售那个位置根本没有长隧道，
我们却把整段都当成洞内渲染（暗、雾重、看不到外侧景物）。

下一步：查 `tunnel_roof_points` 的判定（是否把桥面板当成超长洞顶），
并对照 FRD 中该段的实际几何。这条比"找树"更可能有实质进展。

### 388：抓帧缓冲提取的进展与限制

1. `renderdoccmd convert -c zip.xml` 能导出**带 buffer 数据的 zip**（213 个 blob）。
2. 从抓帧里查到关键事实：零售 Vulkan 驱动使用的**顶点 stride 是 40 字节**（不是 32 字节的 `Rvx`）——
   说明 `vulkana.dll` 在 THRASH 顶点上又加了 8 字节（可能是额外的 UV/法线/标志）。
3. 但 zip 里的 blob 与 `vkCreateBuffer` 的 ResourceId **无法一一对应**（XML 导出里没有 create 调用，
   抓帧是中途开始的），33 MB 的那个 blob 全为 0，不是顶点数据。

**结论**：不借助 RenderDoc GUI，无法确定哪段缓冲是顶点数据、也就无法直接读出零售的树几何。

**需要的 GUI 操作（两个数就对拍上了）**：
- 打开 `build/rdc/race.rdc`，在 **Mesh Viewer** 里选一个含树/洞顶的 draw；
- 记下 **EventID** 与它的 **Index Count / Vertex Offset**。
