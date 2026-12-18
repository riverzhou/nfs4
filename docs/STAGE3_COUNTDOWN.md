# 阶段 3：引擎发车倒计时场景 vs 内存 dump 同帧 Vulkan 帧

## 当前门槛（已通过）

**内存重放 oracle = 0 差**：`scripts/check_memory_replay.sh` 重放
`pairfinal.full.bin` 的 NFS4MEMJ（frame 1455，即发售倒计时起跑格）→ 与同帧
RenderDoc Vulkan present 4K（`pairfinal.rdc_4k.png`）**MAE 0 / max 0 / 0 diff /
rgb_exact**（以及 gstatecheck 1433、gstatecheck2 1435 两套 live 对照）。这是阶段 3
的“第一门槛”，已过。

## 引擎路径基线（round 20，首次测量）

命令：`bash scripts/stage3_countdown_compare.sh`

- 引擎：`configs/state_bridge_grid.yaml`（`start_s=4908.15` 对齐 gstate 发车格），
  `--width 3840 --height 2160 --frames 2 --screenshot`
- 对照：`build/recon/journals/pairfinal.rdc_4k.png`（同尺寸）
- **MAE = 67.97**（8-bit 全通道；基线，不是通过值）

差距原因（已知、预期内）：

1. 引擎静态场景的 `render.gamma`/fog 等是按 2d5a305 之前的旧 shader 标定的
   （见 MEMORY_MAP §8「已更正」；shader 已由 memory oracle 验证，配置需重标定）。
2. 零售的 start lights 是灯/精灵画面；引擎还只画文字 3/2/1（前 5 s 静默）。
3. 相机/车模/对手模型与零售的差异；引擎是独立场景路径，不是 journal replay。

## “0 差第一门槛”与“引擎对拍”的关系

- memory_replay 0 差证明 **THRASH 驱动 + 公共 renderer 对零售帧是逐字节正确的**；
- 引擎对拍要在这之上对齐 **游戏逻辑/场景/相机/HUD**；当前 67.97 是起点。
- 复现：`bash scripts/stage3_countdown_compare.sh`（缺 gold 会 SKIP）。


## round 21 探针：直接把 baseline 的 gamma 搬进引擎（负结果）

用 `state_bridge_grid.yaml` 加 `render.gamma` 逐值跑 4K 引擎截图、对照
`pairfinal.rdc_4k.png`：

| render.gamma | MAE |
|---:|---:|
| (config 缺省，沿用引擎默认 0.68) | **67.97** |
| 0.9828767（NFS4MEMJ baseline 的实测 gamma） | 87.50 |
| 1.0 | 88.49 |
| 1.47 | 110.07 |

→ **直接把 dump baseline 的 gamma 搬进引擎反而更差**。说明引擎倒计时场景的
67.97 差距不是只看 gamma 能解决的：相机、车模、tex 调色/光照、HUD 面板都还没
对齐（引擎是独立场景路径，不是 journal replay）。在 stage 3 里不能“把 baseline
参数一贴就完事”；下一步应该按函数对齐（stage 2）先把相机/车/光照/HUD 的
数值逐字段对上，再回来测 MAE。

（未改任何配置；探针只写临时 `build/tmp/stage3_try.yaml`。）


## round 26：fov 测试的意外发现 —— 引擎 3D 场景当前几乎不可见

- countdown 配置：fov_y 30° vs 73.48° 的投影矩阵确实不同（vp.y −3.732 vs −1.3397），
  但成图**逐像素相同**（MAE 0）。
- `s1_road` static_cam fov 52°→30° 也 MAE 0。
- 看 960×540 成图：画面主要是 **HUD + 屏幕空间 sky/backdrop 横条**，3D 道路/车几乎
  不见（一条绿色带 + 白横条）→ **引擎当前场景几何没有被正常画出**（与 memory-verified
  nfs4-gfx 的基线状态不一致）。所以 stage3 的 68.05 不是靠 fov/相机调出来的差距；
  下一优先级是修引擎场景渲染路径（从 2d5a305 之后 shader 期望的 state/顶点语义查）。
