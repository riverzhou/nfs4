# 内存 dump 覆盖表（阶段 1 完成度审计，round 17）

> 回答「内存 dump 彻底解析完整透彻了吗？」：**没有**。这是台账式审计：哪些已进
> YAML/JSON/BIN，哪些没有。只有来自反编译/数值证据的才写 verified。

## 已解析（语义符号表，docs/memory_symbols.yaml）

| 组 | 数量 | confidence |
|---|---:|---|
| scalars | 41 | verified 37 / inferred 4 |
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
