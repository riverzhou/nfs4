# 专项：从内存 dump 重建 ready1 Vulkan 抓帧

> 目标不是“再渲染一张像参考图的画面”，而是**把零售进程在那一帧真正提交的
> 576 个 draw、16926 个顶点、79 张纹理和全部状态从内存里取出来，按原顺序重放**，
> 得到与 `build/rdc/thumb1.png` 同构的 3840×2160 画面。
>
> 本文是这项工作的唯一进度口径。每轮追加“本轮结论 / 证据 / 下一步”。

## 0. 验收

| 项 | 口径 |
|---|---|
| draw 数 | 576（第一 pass 575 + overlay pass 1），全部执行，不丢批 |
| 顶点数 | 16926，逐字节来自 `ready1.bin`，不允许用磁盘 FSH/FRD 重新生成几何 |
| 纹理 | 79 张 `vkCreateImage` 全部确认；76 张纹理 + 4513 的像素取自抓帧的 `Internal::Initial Contents`（GPU 图像内存不在进程 dump 的可读地址里），尺寸/mip 与 XML 一致；4476/4480 是运行期 MSAA 目标，4513 的 initial contents 全透明（overlay） |
| 状态 | 6 render pass、8 pipeline、39 次 push constants、5 次 viewport/scissor/depth-bias，按 XML 原序 |
| 输出 | headless Vulkan 1.3，3840×2160 PNG，可重复（同一输入 → 同一输出） |
| 对齐 | 与 `thumb1.png` 同尺寸比对：HUD 面板几何 ≤2 px；主要区域 MAE ≤5/255；全图 SSIM 作为辅证 |
| 依赖 | 只读本项目由 dump/抓帧派生的文件；着色器是仓库内的自写 WGSL，由 `build.rs` + `naga` 离线编译，**不读取零售驱动着色器，不调用 RenderDoc replay** |

## 1. 已确认的事实（本轮取证）

### 1.1 顶点环

`ready1.xml` 里只有一个 `vkCreateBuffer`：`size=4000000`、`usage=VERTEX_BUFFER`、stride 40，
即 **100000 个顶点**。最后一个 draw 的 `firstVertex=99994`、`vertexCount=6` 正好是尾部 6 个顶点。

40 字节布局（`vkCreateGraphicsPipelines.pVertexInputState`，8 条 pipeline 全部相同）：

| offset | format | 语义 |
|---|---|---|
| 0 | `R32G32B32A32_SFLOAT` | `x, y, z, rhw`（x/y 为裁剪空间 NDC，z 为深度） |
| 16 | `B8G8R8A8_UNORM` | diffuse（顶点色） |
| 20 | `B8G8R8A8_UNORM` | specular |
| 24 | `R32G32_SFLOAT` | 透视 UV |
| 32 | `R32G32_SFLOAT` | 仿射 UV |

内存中的两块环（double buffer）已用尾部固定覆盖四边形
`(-1,-1,0,1)` 的特征字节定位：

```
buffer #0  VA 0x09A45000  (物理 4,000,000 B)
buffer #1  VA 0x0B735000  (物理 4,000,000 B)
```

尾部四边形 = `sub_1002A3A0`（RACE_OVERLAY）在 `dword_11095AF8 + 3999760` 写入的 6 个顶点，
`firstVertex=99994` 的 draw 就是它。

### 1.2 纹理（修正：dump 里只有最后一张上传的 staging 数据）

79 张 `vkCreateImage` 全部 `R8G8B8A8_UNORM`，内存类型 1。dump 的 `0x09E40000`（4 MB 顶点环
之后 64 KB 对齐）是一段**线性行主序的 texture staging 缓冲**，里面能完整读出**最后上传的
256×256 赛车贴图页**（方向盘/座椅/轮胎/车身），可用 `numpy.reshape(h,w,4)` 直接查看。
但其余纹理并不在这个地址，也不在 178 MB 进程 dump 的可读区间里：Vulkan 设备图像不是
CPU 可见的普通堆，游戏在启动时就把 FSH 解码、上传、释放了 staging。

**纹理确实在内存里，但不是每张都以“线性 RGBA”形式躺在 dump 的可读区。** 零售
`vulkana.dll` 的上传函数 `sub_10031E10`（`re/decompiled/vulkana/all/10031E10_sub_10031E10.c`）
每次 `tupdate` 都：

1. `vkCreateBuffer` 建一个**临时的 texture staging buffer**（:438）；
2. `vkAllocateMemory` + `vkMapMemory` 映射它（:454）；
3. 把游戏解码好的像素逐行写入 staging（按 `Stride`）；
4. `vkCmdCopyBufferToImage` 拷进 `VK_IMAGE_TILING_OPTIMAL` 的 VkImage（:920）；
5. 提交后释放 staging。

所以某个瞬间的进程 dump 里可能同时有：
- **VkImage 的显存**（tiling 排布，不是行主序；按行搜索会失败）；
- **最后一块尚未释放的 staging**（`0x09E40000` 的 256×256 车贴图页）；
- **游戏 CPU 侧仍缓存的少量线性 RGBA**（我们在 `0x0A216000/0x0A616000/0x0A816000`
  找到 1131（MAE 0.2）、7049、1579 三张）；
- 其余纹理的 FSH 源/更早的 staging 已被释放或覆盖。

这不等于“内存中没有纹理”，而是“**没有全部纹理的线性 RGBA 副本**”。因此几何/HUD/状态
仍从 dump 取；纹理像素的完整、精确副本从同一抓帧的 `Internal::Initial Contents` 取
（RenderDoc 在抓帧开始时序列化每张 image 的线性 mip 链，`ContentsSize` 与 `w*h*4` 对得上），
`rdc_extract.py` 自己解析 RDOC + LZ4 + 64 字节头，不调用 RenderDoc replay。

> 驱动路径不需要 dump 里的纹理副本：零售运行时通过 `_THRASH_tupdate` 把像素直接交给
> 我们的 DLL；`THRASH_DLL` 专项正是这条路径。

> 这是本专项唯一的“非 dump 像素”来源；几何、HUD 数值、draw 顺序、状态全部来自 dump/XML。
> 在“完全用进程内存”这个约束下，GPU image 内容物理上无法从 `ready1.bin` 取出，故如实记录。

### 1.3 命令流

`ready1.xml` 是完整的：从 `vkCreateInstance` 到 `vkQueuePresentKHR`，1890 个 chunk。

| 项 | 值 |
|---|---|
| render pass | 6 个创建，3 个使用：fb 4494/rp 4484（575 draw, 16920 v）、fb 4517/rp 4489（0 draw）、fb 4506/rp 4491（1 draw, 6 v） |
| pipeline | 8 条，全部 `cullMode=NONE`、`frontFace=CLOCKWISE`、stride 40 |
| descriptor set | 85 个分配，576 次绑定（84 个唯一 set 出现在主 pass） |
| push constants | 39 次，60 字节；顶点/片元共用 |
| viewport/scissor/depth bias | 各 5 次 |
| 缺项 | XML 没有 `vkUpdateDescriptorSets`、`vkCmdCopy*`、`vkCmdPipelineBarrier`：纹理上传和描述符写入发生在被抓帧之前，因此 **set → image 的映射必须另找证据** |

## 2. 数据流

```
ready1.xml ──parse──▶ frame.json（有序命令流 + 资源表 + pipeline 状态 + push constants）
ready1.bin ──scan───▶ vertices.bin（100000×40，尾部特征校验）
           └─walk───▶ textures/<imageId>.bin（RGBA8 + mip 链）
                    └─binding 证据──▶ set → (image, sampler)
                                   │
                     own WGSL → build.rs/naga → SPIR-V
                                   ▼
                     headless Vulkan 1.3 replay ──▶ frame.png（3840×2160）
                                   ▼
                     compare.py vs thumb1.png（缩放/分区/几何剖面）
```

## 3. 阶段与轮次

| 阶段 | 轮次 | 交付 | 验收 |
|---|---|---|---|
| **P0 取证冻结** | 1–6 | `tools/frame_recon/`：XML 解析器、顶点环定位与导出、纹理导出、清单校验 | 576 draw / 16926 v / 79 tex；尾部四边形与非零顶点率自检 |
| **P1 绑定表** | 7–14 | set→image 映射；push constants 状态机；pipeline/render pass 表 | 每个唯一 set 都有 image；用 2–3 个可辨认纹理（HUD 面板/路面）与抓帧区域互证 |
| **P2 重放器** | 15–26 | `crates/nfs4-tools/src/bin/frame_replay.rs`（headless ash）；HUD-only 先出图 | 输出 PNG；HUD 区域几何与 `thumb1` 对齐 ≤2 px |
| **P3 全帧** | 27–38 | 场景 pass + 深度/混合/alpha test/雾/gamma/仿射 UV；overlay pass | 576 draw 全执行；全图 MAE 首次 <20 |
| **P4 收紧** | 39–46 | 与 `thumb1.png` 的逐分区差异、纹理内容/采样器/缩放校正 | 主要区域 MAE ≤5；HUD ≤2 px；无整块缺失 |
| **P5 收尾** | 47–50 | 文档、CLI、测试、`--screenshot` 复现说明 | `cargo test` 通过；脚本一条命令复现 |

## 4. 关键实现决定

1. **不在重放器里做场景重建**：不加载 FRD/FCE/FSH，不推导相机。顶点、UV、颜色、
   深度全部来自 dump 的 40 字节记录；纹理像素来自抓帧的 initial contents（§1.2）。
2. **状态用 XML，几何用 dump，GPU 图像用抓帧快照**。XML 是同一帧的 API 记录，提供
   draw 顺序和状态；它不含顶点/纹理内容，由 dump/initial contents 补齐。
3. **着色器是自己的 WGSL**：按零售 SPIR-V 的反汇编语义重写（透视/仿射 UV、黑键、
   alpha test、specular、fog 2/4/8、gamma），由 `build.rs` 的 naga 离线编译成 SPIR-V；
   运行期不读取 `E:\NFS4\drivers\vulkan\shader.*.spv`。反汇编只用于核对语义。
4. **渲染 pass 原样重放**。`vkCmdBeginRenderPass` 的 loadOp/clearColor/attachment 格式从
   XML 读取；不自行发明 clear 或合成。
5. **Set→image 是唯一需要外部证据的环节**。优先级：
   a) 内存 dump 里的描述符池/Set（若能在 driver 分配区定位）；
   b) `.rdc` 的 replay API（RenderDoc 1.47 Python）作为 oracle，只取“哪个 set 绑哪张 image”，
      像素仍从 dump 取，并逐张比对 dump 纹理；
   c) 若两者都不可行，按 set 首用顺序 + 尺寸/UV/画面区域搜索。

## 5. 风险与诚实边界

- **不同时刻**：`ready1.bin` 与 `ready1.rdc` 虽同一秒抓取，dump 可能已进入下一帧。两块顶点环
  都保留，逐块与 576 个 draw 的 firstVertex 连续性校验后择一；HUD 数字可能不同，几何应一致。
- **纹理上传发生在抓帧之前**，XML 无 `vkUpdateDescriptorSets`；若 `.rdc` 也不能提供映射，
  退化为“按 set 首用 + 候选纹理搜索”，会多花轮次，但每条映射都要有像素证据。
- **`thumb1.png` 是 2048×1152 缩略图**，不是 4K 原始呈现。最终 4K 图与缩略图的比较需要先用
  RenderDoc 同款缩放；在未确认缩放算法前，以区域统计和几何剖面为主，整图 MAE 只作趋势。
- 零售 shader 的浮点顺序与驱动可能带来 ±1 LSB 差异；验收允许，但不允许结构性差异。

## 6. 本轮结论

- 确认 dump 中**顶点与纹理都在**，并定位到具体 VA；这使“完全重建”从设想变成可执行工程。
- 确认命令流完整；唯一缺口是 descriptor set → image 映射，已列出三级取证路径。
- 下一步（第 1 轮）：写 `tools/frame_recon/extract_frame.py`，产出 `frame.json`、`vertices.bin`、
  `textures/`，并做“尾部四边形 + 16926 顶点 + 79 纹理”三项自检。

## 7. R1 结果：重建成功

### 7.1 交付物

| 文件 | 内容 |
|---|---|
| `tools/frame_recon/extract_frame.py` | XML → 命令流/资源表；从 dump 定位两块 4 MB 顶点环并导出 |
| `tools/frame_recon/rdc_extract.py` | 原生解析 RDOC + LZ4 + initial contents；导出 76 张纹理 + 4513、顶点缓冲、descriptor set |
| `tools/frame_recon/build_manifest.py` | 合并 dump/XML/capture 为 `manifest.json`（576 draw、7 pipeline、39 push） |
| `crates/nfs4-tools/src/bin/frame_replay.rs` | headless Vulkan 1.3 重放器（8× MSAA + resolve + 自写 WGSL/SPIR-V） |
| `tools/frame_recon/compare.py` | 与 `thumb1.png` 的分区 MAE、SSIM、HUD 边框几何 |
| `docs/images/frame_recon_2048.png` | 重建帧（4K 重放缩到 2048×1152） |

一条命令复现：

```bash
python tools/frame_recon/reproduce.py
```

（或分步：`extract_frame.py` → `rdc_extract.py` → `build_manifest.py` →
`cargo run -p nfs4-tools --bin frame_replay -- --manifest build/frame/ready1/manifest.json` →
`compare.py`。）

### 7.2 判据

`frame_replay` 在 RTX 4090 上 2.9 s 输出 3840×2160：

| 项 | 值 |
|---|---|
| draw | **576**（575 主 pass + 1 overlay；overlay 采样全透明 4513，逐像素验证无影响） |
| 顶点 | 16,926，全部取自 `ready1.bin` 的第二块环 `0x0B735000`（与参考 HUD 的 `2:51.54` 完全一致；第一块环是下一帧 `2:52.56`） |
| pipeline | 7 条（主 pass 6 + overlay 1），全部自写 WGSL（naga 离线编译）+ stride 40 |
| push constants | 39 条（37 主 + 2 overlay），按 XML 顺序逐 draw 生效 |
| 纹理 | 76 张纹理 + 4513（全透明 overlay）；4476/4480 为 MSAA 目标 |

与 `thumb1.png`（2048×1152，Lanczos 缩放）：

| 区域 | MAE |
|---|---|
| 全图 | **2.554** |
| 场景 | 2.268 |
| 天空 | 1.977 |
| 路面 | 1.924 |
| 车 | 2.491 |
| HUD 左 | 4.418 |
| HUD 右 | 3.388 |
| 表盘 | 4.761 |
| SSIM | **0.99313** |

HUD 边框几何（青色边框 bbox，参考 → 重建）：LAP 右 1 px、TIME 右/下 1 px、
POSITION 下 1 px、ENGINE 0 px。全部 ≤2 px。

### 7.3 本轮的根因发现：push constant 的 44 选 39

抓帧流里有 44 个“以 `screenSize` 开头”的 60 字节记录，但 XML 只有 39 次
`vkCmdPushConstants`。其中 5 个是 clear/viewport 等其它 60 字节结构，特征是
`alphaTestFunc` 位置是 `0x3F800000`（float 1.0）且 `gamma=0`；真正的 push constant
有 `alphaTestFunc=8`（ALWAYS）、`gamma≈0.9829`。

按“有效记录顺序 = XML push 顺序”映射后，远山/雾一层从**纯黑**恢复为参考的灰紫雾，
全图 MAE 从 12.03 降到 2.55、天空从 18.55 降到 1.98。这是本轮最大的单点修正。

### 7.4 剩余差异（诚实清单）

- **HUD 左 4.42（Lanczos）/ 4.31（bilinear）**：主要是 4K→2048 缩略图重采样的高频差
  （薄字体/网格线），几何已 ≤1 px；不是缺 draw。缩略图滤波器实测：nearest 4.60、
  box 4.58、bilinear **4.31**、bicubic 4.35、lanczos 4.42，全图对应 2.67/2.63/2.49/2.52/2.55。
  采样器实测：全 linear 时 HUD 左 4.42；全 nearest 反而升到 5.42，说明零售 HUD **不是**
  点采样，当前 linear 是对的；各向异性 1 vs 16 无差别（HUD 是放大，不走各向异性）。
  若要继续压，需要 4K 原图或 RenderDoc 同款缩放器。
- **overlay pass**：已按零售结构实现为**单独的 1-sample pass**（loadOp=LOAD，采样一张
  3840×2160 全透明 4513，最终布局 TRANSFER_SRC）；576 draw 全执行，输出与 575-draw
  主 pass 逐字节相同。
- **纹理来源**：见 1.2；GPU image 内容无法从进程 dump 读取，是数据边界而非实现缺口。
- **`thumb1` 是缩略图**：整图 MAE 受缩放器影响，建议以分区 MAE + 几何为准。

### 7.5 R2 增量：overlay 精确化 + 自校验

- overlay 从“8× MSAA 主 pass 末尾的 no-op”改为零售同构的**单独 1-sample pass**：
  `loadOp=LOAD`、1 个 B8G8R8A8 attachment、独立 framebuffer、pipeline 563（samples=1）、
  set 569、最后一条 push；先清一张 3840×2160 全透明 4513，再画 6 个顶点。
  与旧 575-draw 主 pass 输出**逐字节相同**（MAE 0，max 0），576 draw 全在各自 pass 执行。
- `frame_replay` 现在在创建 Vulkan 设备前自校验 manifest：576 draw / 16,926 顶点 /
  77 image / 85 set / 7 pipeline / 39 push / 顶点环 4,000,000 B；不匹配直接失败。
  这防止以后改工具时静默丢 draw 或换错缓冲。
- `compare.py` 新增 `--filter {nearest,box,bilinear,bicubic,lanczos}`；默认 Lanczos，
  bilinear 时全图 2.494 / HUD 左 4.308 / SSIM 0.99359（仍是 PASS）。
- dump staging 页与帧纹理的逐像素比对是**负结果**（§1.2）：它证明格式，不证明某张帧纹理。

### 7.6 R3：去掉最后一个零售驱动依赖（着色器换成自己的）

**问题**：前两版虽然用的是自己的 instance/device/render pass/pipeline/命令缓冲，但顶点/片元
着色器直接加载了 `E:\NFS4\drivers\vulkan\shader.{vert,frag}.spv`。这仍是零售 `vulkana.dll`
的产物，不是“自己的 Vulkan 实现”。

**做法**：
- 用 `spirv-dis` 把零售 SPIR-V 反汇编成可读语义（只作核对，不入库、不运行）。
- 在 `crates/nfs4-tools/shaders/frame.wgsl` 重写自己的 WGSL：
  - 顶点：`clip=(x, y, z + min(depthBiasRaw,16)/32768 - compatibilityDepthOffset, 1)`；
    输出 color / uv_rhw.xy+rhw / flags / alphaFunc / alphaRef / uvAffine / specular。
  - 片元：`flags & 4` 且 `|rhw|>1e-6` 时用透视 UV，否则仿射；`flags & 1` 黑键/透明丢弃；
    `flags & 2` D3D alpha test；`flags & 8` 加 specular 并 min 1；`flags & 16` 强制 alpha=1；
    `flags & 32` 丢弃 alpha==0；fog mode 2/4/8；`mix(fogColor, color, visibility)`；
    gamma = `pow(clamp(rgb), 1/max(gamma,0.25))`。
- `crates/nfs4-tools/build.rs` 用 naga 把 WGSL 编成 SPIR-V（`wgsl-in`+`spv-out`），
  `frame_replay` 用 `include_bytes!(OUT_DIR/frame.spv)`；两个入口 `vs_main`/`fs_main`。
- 零售 ABI 的 60 字节 push constants 改成 **dynamic UBO**（Naga 的 WGSL 没有
  push-constant 地址空间）：每个 draw 一个 60 B 状态块，stride 取
  `max(256, minUniformBufferOffsetAlignment)`；值与原 push constant 完全一致。
- descriptor set 从 combined image sampler 改为 `SAMPLED_IMAGE` + `SAMPLER` + dynamic UBO。

**验证**：
- `frame_replay` 输出与“零售 SPIR-V 版”逐字节相同（3840×2160，MAE 0，max 0）。
- 与 `thumb1.png` 的指标不变：全图 2.554、SSIM 0.99313、HUD 边框 ≤1 px。
- `reproduce.py` 不再检查/读取 `E:\NFS4` 的着色器；`cargo build` 只依赖仓库内 WGSL。
