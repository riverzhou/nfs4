# 四阶段目标（2026-12-18 重新设定）

> 用户重新设定的执行顺序。**只有前一阶段完成验收才进入下一阶段**；未完成项
> 如实标 `partial` / `blocked-by-input`。自动推进，不再询问用户。
> 本页是 2026-12-18 之后的路线入口；历史 `GOALS.md`（32 位驱动兼容 / 内存回放）
> 保留为已归档的实现记录。

## 阶段 1 —— 内存 dump 彻底解析成 JSON + BIN

输入：`build/rdc/pairfinal.full.bin`（877,256,704 B / 1064 ranges / 114 modules，
frame 1455，HILLS 发车格，`NFS4MEMJ @0x1D557020`）与同帧 `pairfinal.mfs`。

- [x] 完整地址空间 + 模块 + range 表：`nfs4-tools dump_overview`
- [x] 语义状态 JSON：44 scalars、4 pointer arrays、8 Racer × 23 字段、CameraPose；
      `docs/data/pairfinal_state.json`、`docs/data/gstate_frame1435_state.json`
- [x] `NFS4MEMJ` → `journal_extract`：220 纹理 PNG、`stream.bin`（NFS4JSTR）、
      `events.json`、`manifest.json`、`baseline.json`
- [x] 覆盖审计：`docs/DUMP_COVERAGE.md`（未知域：AI、驾驶轴、TLS RNG、无类型
      heap/驱动字节、GPU-only 纹理）
- [x] 统一“全量导出 + 校验清单”入口：`scripts/extract_memory_dump.sh`
      （226 产物 / 2.71 MB，sha256 manifest，`dump_state --check` 通过；
      新导出 stream/events/baseline 与旧 golden sha256 相同）
- [x] 把 `sub_4C9C30` 计算出的天空渐变数组纳入 dump JSON：`sky.palette` 17、
      `sky.ring` 16、`sky.band_scale` 16（two goldens regenerated, `--check` OK）
- [ ] 对所有 UNKNOWN 域给出「能解析 / 输入已不在 dump」的边界结论

## 阶段 2 —— 源码与逆向逐函数对齐（算法 + dump 数值）

- 台账：`docs/FUNCTION_ALIGNMENT.md`；清单：`docs/FUNCTION_INVENTORY.md`
  （6,369 个函数，`docs/data/function_inventory.json`）
- 现状：约 18 行 verified（时间格式、倒计时阈值、圈时、相机/投影、雾/光 clamp、
  太阳方向、HUD scale、ambient 缩放等）；`cargo test --workspace` 239 通过。
- [ ] 按收益排序：渲染光照 / 天空 → 发车格对手与灯 → AI/输入 → 碰撞/音频
- [ ] 每个新对齐函数：反编译地址 → Rust 函数（file:line）→ dump 字段证据 → 单测
- [ ] 未闭环项不得写 verified

本轮新增：`sub_4C9C30` 天空调色板 → `scene::retail_sky_palette`，与 dump
`sky.palette` 逐元素相等（`sky_palette_dump_tests`）；并确认 `sky.ring` 是
palette[2..]+[palette[-1]]、`sky.band_scale[16]` 是未初始化栈值不入表。

## 阶段 3 —— 实际发车倒计时场景 vs dump 时 Vulkan 帧

- 最高 oracle：`scripts/check_memory_replay.sh`（3 个 journal 0-diff）。
- 引擎路径：`scripts/stage3_countdown_compare.sh`，对照
  `build/recon/journals/pairfinal.rdc_4k.png`；当前 **MAE 33.963**（3840×2160）。
- 已知大差异：天空带/植被遮挡（MU11/OVR2）、发车灯、对手车位、HUD 局部。
- [ ] 用 journal 的逐 draw 数据做引擎路径的 draw 级对账，定位第一批偏离
- [ ] 把逐函数对齐的结果接进引擎，重测 4K MAE
- [ ] 目标：几何 / 光照 / HUD 逐项可量化收敛；不以调参掩盖算法差异

draw 级对账已落地：`NFS4_RVX_DUMP` + `tools/memory_recon/journal_cover.py`。
`(1920,400)` 实测 retail 只有 2 个 sky 三角形覆盖，engine 有 8 个（GRB1 ×6、
MU11、OVR2）。关键新事实：retail NFS4JSTR 的 25,404 个顶点全部在屏幕内且
z∈[0,1)，engine 的 159,888 个顶点有 58,284 个 x 越界、z∈[−0.915,1.717]——
**retail 的 Rvx 是 CPU 裁剪后的顶点，engine 直接把未裁剪 clip-space 交给
THRASH**。下一步：实现引擎的 clip-space 三角形裁剪（shader 的 z clamp 不能
代替）。

## 阶段 4 —— 最后核对参考图

- 入口：`docs/REFERENCE_ACCEPTANCE.md`、`scripts/check_reference_metrics.sh`
- 现状：参考图按旧 shader 标定，当前脚本为红；**阶段 4 才处理**。
- [ ] 按 memory-verified shader 重新标定参考图指标并留 A/B 证据
- [ ] 不得为迁就旧 JPEG 数字回退 shader（2d5a305 已由内存 oracle 证明）

## 每轮固定门

1. `cargo test --workspace`
2. `bash scripts/check_memory_replay.sh`（动 gfx 时必跑）
3. `python scripts/check_doc_links.py`
4. 文档 / 代码改动提交，工作树保持干净（游戏数据 gitignored）
