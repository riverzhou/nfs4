# 内存 dump 覆盖表（阶段 1 完成度审计，round 17）

> 回答「内存 dump 彻底解析完整透彻了吗？」：**没有**。这是台账式审计：哪些已进
> YAML/JSON/BIN，哪些没有。只有来自反编译/数值证据的才写 verified。

## 一条命令全量导出（round 1 of 2026-12-18 重设目标）

```bash
bash scripts/extract_memory_dump.sh build/rdc/pairfinal.full.bin \
     build/recon/extracted/pairfinal_phase1
```

实际跑通结果：**226 个产物、2,711,730 B**（不含 877 MB 输入 dump），
`extract_manifest.json` 记录输入 sha256、每个产物 sha256/字节数以及关键计数：
1064 ranges、114 modules、44 scalars、8 racers、8684 events、7404 draws、
25,404 verts、29,700 indices、220 张纹理 PNG、stream.bin 1,109,456 B。
`dump_state --check` 与 `docs/data/pairfinal_state.json` 逐字段相等；
新导出的 `stream.bin/events.json/baseline.json` sha256 与旧
`build/recon/extracted/pairfinal/` 完全一致（可复现）。

导出物结构：

| 文件 | 内容 |
|---|---|
| `overview.json` | dump 字节数、module_table、ranges、内嵌 NFS4MEMJ（offset 0x1D557020）/ NFS4GST1 |
| `state.json` | 44 scalars + 4 pointer arrays + 8 Racer + CameraPose（numbers only） |
| `journal/manifest.json` | frame 1455、事件种类计数、220 纹理清单 |
| `journal/events.json` | 8684 条有序 THRASH 事件（payload 大小） |
| `journal/baseline.json` | 19 条 THRASH state + VisualBaseline（gamma/flags/view_key） |
| `journal/stream.bin` | NFS4JSTR v1：7404 draw、25,404 顶点（32 B）、29,700 索引 |
| `journal/textures/` | 220 张 CPU shadow RGBA PNG |
| `extract_manifest.json` | 上述全部产物的 sha256 + 完整性不变量断言 |

`scripts/extract_memory_dump.sh` 末尾断言 frame/draw/顶点/纹理/标量数，避免
静默解析到别的帧或空产物。未解析域的边界仍见下表；GPU-only 纹理属于输入性
缺口（零售驱动在 tupdate 后释放 CPU staging，见 MEMORY_REPLAY §10.1）。

## 已解析（语义符号表，docs/memory_symbols.yaml）

| 组 | 数量 | confidence |
|---|---:|---|
| scalars | 44（+3 arrays） | verified 40 / inferred 4；arrays 见下 |
| pointer_arrays | 4 | racer_table / racer_by_slot / camera_slots / camera_targets |
| layout Racer | 23 fields | verified 18 / inferred 5 |
| layout CameraPose | 8 fields | verified 7 / inferred 1 |
| instance racers | 8 × 23 | 0 missing |
| instance camera_pose | 1 × 8 | 0 missing |

两份 numbers-only oracle：`docs/data/pairfinal_state.json`（raw full dump，frame 1455 后）、
`docs/data/gstate_frame1435_state.json`（NFS4GST1 帧级）；`dump_state --check` 逐字段相等。
scalar 覆盖：ambient/display/fog/hud scales/light/projection/render.gamma/race ticks/
total_laps/track.node_count/racers.count/input（cursor、mouse、dinput ptr、map、菜单键盘
9 项）。Racer 覆盖：position、right/up/forward、road_node、grid_slot、info_ptr、flags、
rank、state、laps_completed、finish_time_ticks、agent_ptr、speed_signed/speed_mps、
progress_nodes、last_node_tick、prev_road_node、lap_index、lap_start_tick、
gap_to_leader_ticks、lap_times、alt_progress_nodes。CameraPose：kind/target0/target1/
position/right/up/forward/lens。

## 已解析（NFS4MEMJ journal，`journal_extract`）

| 数据 | pairfinal 数量 |
|---|---:|
| events | 8684 |
| DrawMesh | 7404 draw / 25,404 verts / 29,700 indices (9900 tris) |
| 纹理 shadow | **220 PNG**（GPU texture slots 的 CPU shadow） |
| baseline states | 19 条 key/kind/bits |
| baseline visual | thrash_state 9 字段 + fog/clear/alpha/view_key/gamma/flags 等 |
| stream.bin | NFS4JSTR v1，字节数与 verts 一致 |
| 全 dump 概览 | 877,256,704 B / 1064 ranges / 114 modules / NFS4MEMJ @0x1D557020 |
| 天空/灯光数组 | `sky.palette`(17 hex32)、`sky.ring`(16 hex32)、`sky.band_scale`(16 f32)：来自 `sub_4C9C30` 写出的 0x7C84C8/7C84D0/7C8B20；两份 oracle 已重生并通过 `--check` |

## 尚未解析（UNKNOWN，见 MEMORY_MAP §6）

| 缺失域 | 现状 |
|---|---|
| AI 决策（racer+1460 agent 链） | 无字段级证据 |
| 驾驶输入（DirectInput 轴/按键缓冲） | 只解析了光标/mouse/map/menu 键盘 state；驾驶轴未定位 |
| TLS RNG state（rand_ 0x54CFEC 等） | flat dump 没有 FS/TEB；需录制器导出 |
| GPU-only 纹理 | 只有 CPU shadow 的 220 张；driver 内部分配/上传不在 dump 可读语义里 |
| 其余 Racer 未命名字段（+508/+512/+516…） | 仅值，无可靠语义 |
| flags 多数 bit | 只验证 bit0（+504 bit0）等 |
| 其余 raw dump 字节 | heap/栈/模块代码等 877MB 里大部分没有结构语义 |

## 下一轮怎么补

新增一个字段：在 `memory_symbols.yaml` 写 va/offset + type + confidence + evidence
（反编译函数名/行 + dump 值）→ `dump_state` 重生 golden → `dump_state --check` →
`FUNCTION_ALIGNMENT.md` 记一行。没有证据的仍留 UNKNOWN，不瞎填。
