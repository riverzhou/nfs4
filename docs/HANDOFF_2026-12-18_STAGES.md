# 交接：4 阶段重建路线（2026-12-18 第 14 轮结束）

> 新会话先读：AGENTS.md → MEMORY_MAP.md（§10 内存 oracle、§11–17）→
> FUNCTION_ALIGNMENT.md → STAGE3_COUNTDOWN.md → 本页。
> 这是用户 2026-12-18 定的 4 阶段目标（阶段1 解析、阶段2 逐函数对齐、
> 阶段3 倒计时场景 vs dump Vulkan 帧、阶段4 最后才看参考图）时的状态。

## 不变的验收口径

- 最高 oracle：`scripts/check_memory_replay.sh` → **3 个 NFS4MEMJ journal 全 0-diff**
  （pairfinal 1455 / gstatecheck 1433 / gstatecheck2 1435；MAE 0 / rgb_exact）。
  动 nfs4-gfx 前后必须跑。**不要为迁就 JPEG 参考图回退 shader**（2d5a305 已被
  内存 oracle 证明正确：HEAD memory_replay 0 差；反向补丁会把它变成 MAE 5.19）。
- `cargo test --workspace`（当前 **233 passed**）、新代码 clippy `--no-deps -D warnings`。
- workspace 全量 clippy 仍有既有 nfs4-gfx/thrash-driver lint（见 MEMORY_MAP §8）。
- 重要坑：多个 git worktree 共用 `target/` 会复用别的 commit 的 nfs4-gfx 产物；
  切换/回退 gfx commit 后必须 `cargo clean -p nfs4-gfx` 再测。

## 阶段 1：dump → JSON + BIN（基本完成）

| 工具 / 产物 | 内容 |
|---|---|
| `nfs4-tools dump_state` + docs/memory_symbols.yaml | **41 scalars**、4 pointer arrays、8 Racer × 23 字段、CameraPose；输出 docs/data/pairfinal_state.json 与 gstate_frame1435_state.json（`--check` 逐字段相等，`--gstate` 读 NFS4GST1） |
| `nfs4-tools journal_extract <mfs\|raw dump> --out-dir` | manifest.json；**220 张纹理 PNG**（textures/slot_*.png + fnv1a）；stream.bin（NFS4JSTR v1：7404 draw / 25,404 verts / 29,700 idx）；events.json；**baseline.json**（19 个 THRASH states + thrash_state + VisualBaseline；gamma 0.9828767、flags 36、view_key zfunc 3） |
| `nfs4-tools dump_overview <dump>` | 877 MB / 1064 ranges / 114 modules；NFS4MEMJ @ 0x1D557020 frame 1455；NFS4GST1 扫描（pairfinal 0，gstate 在 .mfs.gstate） |
| 产物位置 | build/recon/extracted/{pairfinal,gstatecheck2}/（纹理像素等 gitignored） |

语义结构要点：Racer 圈时字段 progress_nodes/lap_index/lap_start_tick/lap_times/
gap_to_leader_ticks 等（sub_52B400, sub_4D0760）；菜单键盘输入中间状态
input.menu.*（9 scalars, sub_49EA40）；`input.map_index/flag`；
`track.node_count=1087`、`race.total_laps=2`。
**基向量行序已纠错**：row0=right(+0x34)、row1=up(+0x40)、row2=forward(+0x4C)
（CameraPose +0x2C/+0x38/+0x44）；bridge validate 有右手性检查 `(up×forward)·right=+1`。

尚未解析（UNKNOWN，不瞎填）：AI 决策字段、驾驶 DirectInput 轴/按键缓冲、
TLS RNG state、GPU-only 纹理、raw dump 里其余无类型 heap/驱动字节。

## 阶段 2：逐函数对齐（进行中）

台账：[FUNCTION_ALIGNMENT.md](FUNCTION_ALIGNMENT.md)（verified 行 = 有 dump 数值证据）。
本轮接进引擎/工具的算法：

- `sub_4D5100` → `format_time_ticks`（HUD 生产路径，5964 tick→1:33.18）
- `sub_51B890/51BBE0` → `RETAIL_START_TICK 512/320`、`retail_countdown_light`、
  countdown 8 s、前 5 s 静默、最后 3 s 显示 3/2/1、`restart_race` 清 sim_clock
- `sub_52B400` → RaceState.lap_start_tick / lap_times_ticks / gap_to_leader_ticks；
  Rival 也计圈（之前 rivals.laps 永不增长）+ lap_times_ticks
- gstate → 发车格：`start_s=4908.15`（spawn 与 dump racer0 Δ0.068 m）、
  lane 玩家 −2.5 / 对手交替 ±2.5；倒计时相机 = racer + forward*1.2325 + up*0.4999（Δ0.07 m）
- `FixedTick64`（64 Hz 累加器）：race.time/countdown/go_timer/ghost 走整 tick 的 sim_dt
- `state_bridge`：4 项 strict PASS —— lap / position / racers / laps (=dword_7C4CEC 2)

## 阶段 3：倒计时场景 vs dump Vulkan 帧（已开工）

- 第一门槛已过：`scripts/check_memory_replay.sh` 3 journal 0-diff。
- 引擎路径基线：`bash scripts/stage3_countdown_compare.sh` →
  engine（configs/state_bridge_grid.yaml, 3840×2160, --frames 2）vs
  pairfinal.rdc_4k.png = **MAE 67.97**（相机对齐后 68.05；不是 gate）。
  基线图 docs/images/stage3_countdown_engine_baseline.png；文档 STAGE3_COUNTDOWN.md。
- 负结果：直接把 baseline gamma 0.9829 贴进引擎 → 87.5 更差；单纯换 gstate 相机
  也不变 → 差距来自相机/车模/光照/HUD 的整体场景路径，需继续阶段 2 逐函数对齐。

## 阶段 4：参考图（未开始）

docs/REFERENCE_ACCEPTANCE.md 顶部已标「过期」：三张 JPEG 的配置按旧 shader 标定。
`check_reference_metrics.sh` 当前红（s1 53.3 / s2 46.7 / hud 36.1）。按用户指示
阶段 4 才处理；届时按 memory-verified shader 重标定，**不得改 shader 迁就旧数字**。

## 常用命令

```bash
bash scripts/check_memory_replay.sh
bash scripts/stage3_countdown_compare.sh
cargo run -p nfs4-tools --bin dump_state -- build/rdc/pairfinal.full.bin --check docs/data/pairfinal_state.json
cargo run -p nfs4-tools --bin journal_extract -- build/rdc/pairfinal.full.bin --out-dir build/recon/extracted/pairfinal
cargo test --workspace
```


## 2026-12-18 后续（200 轮会话，到 round 37 为止）

- 恢复 goal 并把 maxGoalRounds 调到 200（原 goal 在 14 轮 round-limit 被 blocked）。
- 阶段2 全量函数清单：`docs/data/function_inventory.json`（6369 函数）、
  `tools/analysis/function_inventory.py`、`docs/FUNCTION_INVENTORY.md`。
  unknown 4946 → hint 2686/4240（strings/callee/caller/propagation），1554 仍 None。
- 阶段1 覆盖审计：`docs/DUMP_COVERAGE.md`（41 scalars、Racer 23、CameraPose 8、
  220 纹理 PNG、stream.bin、baseline.json、overview）。UNKNOWN：AI/驾驶输入/RNG/GPU-only。
- 基向量行序纠错：row0=right(+0x34), row2=forward(+0x4C)（bridge 加右手性检查）。
  countdown 相机 = racer + forward*1.2325 + up*0.4999（gstate frame1435）。
- 阶段3 修复链（4K MAE vs pairfinal.rdc_4k.png）：
  - 67.97 基线（旧坏帧）
  - 68.05 相机对齐后
  - **48.48** 修复 view-key 同步（thrash.draw_indices/draw_mesh 用 `view_state_key()` 推给 renderer）
    + sky 后 `clear_depth_rect`（sky 用 depth=false+zwrite=true 在 z=0 写深度，挡住 3D 场景）
  - **43.12** countdown 时不画玩家自己的车（dump 相机在车体内；journal cull state=0）
  - **34.28** config gamma = 0.9828767（NFS4MEMJ baseline，旧默认 0.68 是坏帧调的）
  - 余下最大差异：y300–600 天空带（engine 62.5 vs dump 135.7），其次 y600–1000
    （96 vs 65.7）→ sky 几何/渐变范围。
- 关键教训：改 `thrash.state.*` 后 renderer 的 view_key **不会自动更新**（2d5a305 起），
  draw 时 sync 已修；不要用全局 cull=1/2（会剔路面）。
- 当前状态：234 tests passed；memory oracle 3 journal 0-diff；工作树干净。


## 200 轮会话续到 round 80 的状态（最新）

- 阶段3：MAE 33.99（mean 55.2 vs target 57.5）。到 34.28 之后的改动：fog_density=1/255 进
  config（34.28→33.99）。
- 深挖天空带 (y300–600, MAE~82)：
  - 元凶 = **MU11 (=tr:77) 与 OVR2** 两个 lod3 detail batch（`ONLY_TEX` sweep；
    MU11 6 个 in-band 顶点，world y 12–13（相机上方 4–5m）、ndc.z 1.02–1.036 被 vs_main
    clamp 到 1）。skip 两者：中心变亮 sky2 (136,144,165)，但 MAE 33.99→39.82（更差）
  - 不是 overlay（overlay=false, lod3）、alpha 无效（分支没走到）、不是云/streak、
    not backdrop, not LOD 过滤（lod3 永不裁）、不是 max_detail。
  - `NFS4_NO_SCENE=1` 能剥掉 scene → 中心变 sky2；y200–300 仍有非 batch 的暗形状（待查）
  - 新 debug knobs（永久）：NFS4_SKIP_TEX(可逗号) / NFS4_ONLY_TEX / NFS4_BATCH_BBOX /
    NFS4_BATCH_COVER / NFS4_BATCH_VERT / NFS4_NO_SCENE / NFS4_BATCH_VERT
  - 注意：point-in-triangle 探针对退化三角形 (den≈0) 会 false positive（MU01 等），要看 den
- 倒计时相位：pairfinal frame1455 ≈ sim 462 → 灯态 1（3红+最右绿；retail draw 94/95 是
  灯罩面板 tex197/198，HUD 末尾 7401/7402 (tex219) 白/绿 quad，7395–7400 是红 quad）。
  新增 debug.countdown_s（main 调 set_countdown_remaining）→ 0.9 对齐 light1，但引擎只
  画文字 "1" → MAE 34.25 (略差)；画实心方块 →35.49 更差（retail 是圆灯 art，
  HUD98.QFS 40 张里没有 slot219 exact match）→ 已回滚。
- 最新 HEAD 09ab922，工作树干净，oracle 3/3 0-diff，234 tests。


## Round 100 里程碑（200 轮会话中段）

- 阶段3 最佳 4K：**MAE 33.947 / mean ~55.2**（target 57.5）；99 轮恢复 chunk2/6 默认过滤后
  33.99→33.947。全部 MAE 轨迹 67.97→68.05→48.48→43.12→34.28→33.99→33.947。
- 阶段2 新增（在原有 15 个 verified 基础上）：sub_432230 ambient → scene::ambient_scale_argb
  +tests；sub_41C850 time limit → timing::retail_time_limit_ticks +test；sub_4CE720 HUD
  scale → hud_scales() +test；sub_402A70 加台账表行 → verified 16。
- inventory 修正：verified 只统计含 "verified" 的行 → 15→(加 402A70)16；去掉误标 rand_。
- 阶段3 新结论：chunk7 = 中景植被带；MU11(=tr:77)/OVR2（chunk7，lod3）盖住天空带；
  NFS4_PROBE=1920,400 射线探针命中 MU11 t=10.02；z>1 clamp 假说已排除；剔除 chunk7
  → 中心变 sky2 但 MAE 39.8。恢复默认 chunk2/6 skip（33.947）。
- 台账：docs/FUNCTION_ALIGNMENT.md（~16 verified）；docs/STAGE3_COUNTDOWN.md 到 round 99；
  docs/FUNCTION_INVENTORY.md（hint 2686/4240；verified 16）。
- 调试 knob：NFS4_SKIP_TEX(逗号)/ONLY_TEX/BATCH_BBOX/BATCH_COVER/BATCH_VERT/NO_SCENE；
  debug.countdown_s；NFS4_CULL_ZGT1 已回滚。
- 测试：237 passed→（无新 test 之后）237; 未动 nfs4-gfx 内存 oracle 3 journal 0-diff。


## Round 101–113 追加

- 阶段3 最佳仍 **33.947**（chunk2/6 默认过滤恢复后）；chunk7 植被带（MU11/OVR2）假说链
  已排除：全局/近距 cull、texflags(mirror)、z-clamp、alpha/tint、cloud/streak、backdrop、
  LOD/max_detail。`NFS4_PROBE=1920,400` 命中 MU11 t=10.02 确认三角形。
- 新 debug knob: NFS4_NEAR_DIST/NFS4_NEAR_TEX（近距 skip）。
- 阶段2 新增 helpers/tests：hud_scales、ambient_scale_argb、retail_time_limit_ticks；
  inventory verified=16（修正后）。——
- **重要**：如果后续没有新的证据/思路，不要再盲试 env 参数；读 `docs/STAGE3_COUNTDOWN.md`
  round 59–112 已列完所有排除项。


## Round 128–142 追加

- 阶段2：`sub_4C70A0` TR.INI clamp 全对齐（scene::retail_clamp_fog_fields / fog_horizon
  / fog_color / clamp_ambient / clamp_light_rho；flt_5994C3=0.5 从 dump 读）。
- **dump 读出太阳方向**：`light.sun_x/y/z` = (-0.5831505,0.8090170,0.07366879)
  （sub_4C9C30 → unk_5BA2FC..304）；scalars 41→**44**。engine `scene_lighting.sun`
  原 θ/ρ 公式错了 → 改用 dump 向量（NFS4_SUN_DIR 覆盖），MAE 33.947→33.963。
- ambient=100 映射探针：100/255→37.75、1.0→35.23、默认0.75→33.96 最好 → 不改。
- θ/ρ→sun 的公式没逆出（旋转组合数值搜索最佳 err 0.074，不干净）。
- 当前：239 tests passed，HEAD 37dee53，oracle 3/3 0-diff，stage3 33.963/55.2。
