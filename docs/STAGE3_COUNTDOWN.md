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
