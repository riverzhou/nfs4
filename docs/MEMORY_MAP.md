# 语义内存地图（MEMORY_MAP）— 原版 4.50 运行态

> P0 产物。本文是 `docs/memory_symbols.yaml` 的可读版本；YAML 是机器唯一
> 事实源，`crates/nfs4-memory` 只按它读取内存，`nfs4-tools dump_state`
> 生成 numbers-only 快照。**没有任何一项是从猜测写进提取器的**：证据不足的
> 候选留在本文 §8 的 UNKNOWN/被否证清单里。
>
> 当前 oracle：`docs/data/pairfinal_state.json`（`build/rdc/pairfinal.full.bin`，
> 877,256,704 B，1064 ranges，114 modules，HILLS 起跑格）。
> 上游：[HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md](HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md) §5.3 P0/P1。

## 0. 怎么用（一条命令）

```bash
# 1) 从完整 dump 重建语义状态（跳 ASLR、只输出数字，不输出游戏字节）
cargo run -p nfs4-tools --bin dump_state -- \
  build/rdc/pairfinal.full.bin --out docs/data/pairfinal_state.json

# 2) 回归：与已入库的 oracle 逐字段对账（完全相等才退出 0）
cargo run -p nfs4-tools --bin dump_state -- \
  build/rdc/pairfinal.full.bin --check docs/data/pairfinal_state.json
```

当前结果：**28 个 scalar、4 个 pointer array、2 个实例组（8 个 Racer + 1 个
CameraPose）、0 missing、0 warnings**。`module_base = 0x400000`。

## 1. dump 输入格式与寻址

`tools/memory_recon/full_dump.py --out prefix` 写出：

| 文件 | 内容 |
|---|---|
| `prefix.bin` | 所有可读已提交区按 VA 升序拼接的扁平字节 |
| `prefix.bin.ranges.json` | `[{start,end,offset}]`：VA 区间 → 文件 offset |
| `prefix.modules.json` | `[{name,base,size}]`：ToolHelp32 模块表（含 ASLR 基址） |

**注意 sidecar 命名不是同一个 pattern**：ranges 是 `<dump>.ranges.json`，
modules 是 `<dump 去 .bin>.modules.json`。`nfs4-memory::FullDump::open`
两种都接受。

寻址规则（`FullDump::read_relocated` / `extract_state`）：

```
runtime_va = module_base(nfs4.exe) + (ida_va - 0x00400000)
```

- `ida_va` 是 IDA 数据库地址（6300+ 函数的反编译与 `va` 列一致）；
- `module_base` 取 `*.modules.json` 里名字不区分大小写匹配的**最小** base
  （本 dump 的模块表里 `nfs4.exe` 出现两次，base 同为 `0x400000`）；
- 读不到（hole/越界/链为 0）→ 该项输出 `null` 并进 `missing`；
  `dump_state` 遇到 `missing` 退出码 2，绝不把空洞当 0。

安全/健壮性：加载时校验区间非空、不倒挂、不重叠、`offset+len ≤ 文件长度`；
所有乘法/加法用 checked；指针数组的数量由符号表的 `max_count` 封顶（超出
记 warning 并截断）；count 本身读自 dump（`count_va`）。

## 2. 置信度

与 [ASSET_FORMATS_STATUS.md](ASSET_FORMATS_STATUS.md) 同词表：

| confidence | 含义 |
|---|---|
| `verified` | 地址/类型/语义有反编译代码支撑，且 pairfinal 的取值与代码自洽（或与 HUD/抓帧互证） |
| `inferred` | 地址/类型有代码支撑，字段**名字**是对用途的最佳解读；数值真实，名字只是提示 |
| `unknown` | 只有候选，没有足够证据——**不写入 YAML，提取器不读**（见 §8） |

本次 pairfinal 的交叉验证（`pairfinal.rdc_4k.png`，frame 1455）：
HUD `LAP 1/2` ↔ `racers[0].laps_completed = 0`；`POSITION 8/8` ↔
`racers.count = 8`、玩家 `rank = 8`；`0 mph / 0 km/h` ↔ 玩家
`speed_mps = 0.158`（0.57 km/h，四舍五入到显示单位是 0）；
`TIME 0:00.00` 是**圈时**（尚未过起跑线），与 `race.sim_tick - race.start_tick
= 47 ticks (0.734 s)` 的赛事时钟不是同一个量，不能互相对账。

**时间关系（重要）**：`pairfinal.mfs` 是 frame 1455 的 **NFS4MEMJ 帧日志**；
`pairfinal.full.bin` 是在 RenderDoc 把 150 MB `.rdc` 写完、并且第二次
`.mfs.done` 之后才抓的**完整进程 dump**。所以 dump 里的活体游戏状态比帧
日志晚（本次 `race.sim_tick = 559`，`start_tick = 512`，即 GO 后 ~0.73 s，
玩家仍在起跑格、名次仍是 8、圈数仍是 0）。它**不是** frame 1455 的逐
tick oracle；但上面这些数值与 frame 1455 的 HUD 一致，可作为布局/语义
证据。要做逐 tick 对账必须让 `.mfs` 里带游戏状态字段（后续工作）。

## 3. Scalar 符号（28 项，全部 `verified`）

`va` = IDA 地址；`rva = va - 0x400000`；pairfinal 列是本次 dump 的读数。
完整证据串（含函数名与公式）在 YAML 的 `evidence`。

| symbol | VA | RVA | type | pairfinal | evidence (short) |
|---|---|---|---|---|---|
| `display.screen_width` | `0x853A98` | `0x453A98` | u32 | 3840 | sub_4CE720 reads it as the HUD scale input |
| `display.screen_height` | `0x853A9C` | `0x453A9C` | u32 | 2160 | sub_4CE720 reads it as the HUD scale input |
| `hud.scale_x` | `0x7CB088` | `0x3CB088` | f32 | 4.5 | sub_4CE720: `flt_7CB088 = screen_width * 0.0015625` (w/640) |
| `hud.scale_y` | `0x7CB08C` | `0x3CB08C` | f32 | 4.5 | sub_4CE720: `flt_7CB08C = screen_height * 0.0020833334` (h/480) |
| `hud.text_scale` | `0x7CB080` | `0x3CB080` | f32 | 27.0 | sub_4CE720: `flt_7CB080 = screen_height * 0.0125` (h/80) |
| `hud.scale_106` | `0x7CB084` | `0x3CB084` | f32 | 27.0 | sub_4CE720: `flt_7CB084 = screen_width * 0.009375` |
| `hud.scale_30` | `0x7CB07C` | `0x3CB07C` | f32 | 72.0 | sub_4CE720: `flt_7CB07C = screen_height * 0.03333333` (h/30) |
| `ambient.r` | `0x5BA2F0` | `0x1BA2F0` | u32 | 100 | sub_432230 ambient multiply |
| `ambient.g` | `0x5BA2F4` | `0x1BA2F4` | u32 | 100 | sub_432230 |
| `ambient.b` | `0x5BA2F8` | `0x1BA2F8` | u32 | 100 | sub_432230 |
| `fog.color` | `0x7C85EC` | `0x3C85EC` | hex32 | `0x009696C8` | sub_4C70A0 `[fog] fogColor` (150,150,200) |
| `fog.density` | `0x7C85F0` | `0x3C85F0` | u32 | 30 | sub_4C70A0 `[fog] fogDensity` 0..100 |
| `fog.horizon` | `0x7C85E8` | `0x3C85E8` | f32 | 0.75 | sub_4C70A0 `[fog] fogHorizon` |
| `fog.regions` | `0x7C85F4` | `0x3C85F4` | u32 | 4 | sub_4C70A0 `[fog] fogNumRegions` |
| `light.theta` | `0x7C8AAC` | `0x3C8AAC` | f32 | 0.77 | sub_4C70A0 `[light] lightTheta` |
| `light.rho` | `0x7C8AB0` | `0x3C8AB0` | f32 | 0.15 | sub_4C70A0 `[light] lightRho` |
| `render.gamma` | `0x7C3D60` | `0x3C3D60` | f32 | 0.9828767 | 零售驱动每帧读的游戏 gamma 全局 |
| `projection.h` | `0x5B0950` | `0x1B0950` | f32 | +1446.8259 | sub_453F10/sub_539F80 投影 H 比例 |
| `projection.v` | `0x5B0954` | `0x1B0954` | f32 | -1446.8259 | 投影 V 比例（y-down NDC） |
| `race.sim_tick` | `0x853B5C` | `0x453B5C` | u32 | 559 | sub_41C850/sub_4CF750；1 tick = 1/64 s |
| `race.start_tick` | `0x853B64` | `0x453B64` | u32 | 512 | sub_41C850 以它 + N 算 limit；sub_402210 以它算完赛用时 |
| `race.limit_tick` | `0x853B60` | `0x453B60` | u32 | 0 | sub_41C850 的时限 deadline；0 = 未设（起跑格） |
| `racers.count` | `0x661A64` | `0x261A64` | u32 | 8 | sub_4CF010/sub_4D24C0 的 `dword_661AC8[]` 循环上界 |
| `input.native_cursor_x` | `0x689510` | `0x289510` | i32 | 365 | win32.rs `GAME_NATIVE_X`；sub_46D730 读 |
| `input.native_cursor_y` | `0x689514` | `0x289514` | i32 | 460 | win32.rs `GAME_NATIVE_Y` |
| `input.mouse_x` | `0x9EDAD4` | `0x5EDAD4` | i32 | 640 | win32.rs `GAME_MOUSE_X` |
| `input.mouse_y` | `0x9EDAD0` | `0x5EDAD0` | i32 | 480 | win32.rs `GAME_MOUSE_Y` |
| `input.dinput_device` | `0x689440` | `0x289440` | ptr32 | `0x0DD8A6BC` | IDirectInputDevice8 指针（vtable+40 GetDeviceData 被 hook） |

### 3.1 两个容易误读的值

- `hud.scale_x = 4.5` 但物理宽是 3840（3840/640 = 6）：`sub_4CE720` 上次
  被调用时游戏看到的是**居中的 2880 宽 4:3 逻辑视口**（2880/640 = 4.5）。
  `hud.scale_106 = 27` 同理（2880×0.009375 = 27），而不是 3840×0.009375=36。
  这正好解释了 HUD 是 4:3 居中而不是铺满宽屏。
- `input.mouse_x/y = 640/480` 是中间坐标（4:3 逻辑空间的中心），与
  `native_cursor = 365/460` 是两套坐标系；不要合并。

## 4. Racer 结构（stride `0xAD4` = 2772 B，8 个）

`racers.count = 8`，`racer_table (0x661AC8)` 指向
`0x661D98, 0x66286C, …, 0x666964`（连续 8 个对象，步长 0xAD4）。

| field | offset | type | racer0 (pairfinal) | confidence | evidence |
|---|---|---|---|---|---|
| `position` | `0x08` | f32x3 | (-80.789, 8.288, 64.951) | verified | sub_43A990 拷 racer+8..16 → camera+20..28；在 HILLS 起跑格上 |
| `right` | `0x34` | f32x3 | (-0.5862, 0, -0.8100) | verified | 基 row0 = forward×up，垂直于 HILLS 路面切向（2026-12-18 名称更正，之前误标 forward）；sub_43A990 从 racer+52 拷 0x24 B 到 camera+44 |
| `up` | `0x40` | f32x3 | (0.1022, 0.9920, -0.0739) | verified | row1；\|up\|≈1，dot(up,forward)=0 |
| `forward` | `0x4C` | f32x3 | (0.8036, -0.1262, -0.5816) | verified | row2；与 HILLS VRoad node1065 的切向 (0.804,-0.122,-0.584) 一致（之前误标 right） |
| `road_node` | `0xF8` | u32 | 1065（每个一格 +3） | verified | sub_403430 `*(a1+248)=*(a1+1908)>>16`；传入 sub_41C9C0 / sub_402A70 |
| `grid_slot` | `0x1E8` | u32 | 0 | inferred | sub_4CF010 用 `dword_81A590[*(v+488)]`；0..7 == 表序号 |
| `info_ptr` | `0x218` | ptr32 | `0x7C4D64` | inferred | sub_4CF010 把 `*(v+536)` 传给 sub_4CEF70；别处以 +20/+108 解引用 |
| `flags` | `0x1F8` | u32 | 玩家 `0x5`，对手 `0xB` | verified | sub_402A70 测 `(*(BYTE*)(v+504)&1)` 与 state 联用 |
| `rank` | `0x2A4` | u32 | 8（对手 7..1） | verified | sub_4CF010 按 `*(v+676)==1..count` 排榜单；HUD `POSITION 8/8` |
| `state` | `0x2AC` | u32 | 0（发车格） | verified | sub_402210 完赛置 4；sub_4CF010 判 ==3/4 |
| `laps_completed` | `0x2B0` | u32 | 0 | verified | sub_402210 完圈 `++*(v+688)` 再和 `dword_7C4CAC` 比；HUD `LAP 1/2` |
| `finish_time_ticks` | `0x2BC` | u32 | 0 | verified | sub_402210 `*(v+700) = v8[3] - dword_853B64`（完赛 tick − 起跑 tick） |
| `agent_ptr` | `0x5B4` | ptr32 | `0x5CB588` | inferred | sub_402210/sub_402A70 用 `*(racer+1460)` 当子对象；提取器不跟进去 |
| `speed_signed` | `0x820` | f32 | +0.1581 | inferred | sub_403430 `*(a1+2080)=*(a1+804)`；相邻 +2084 是它的 fabs |
| `speed_mps` | `0x824` | f32 | 0.1581（对手 3.6–5.7） | verified | sub_403430 取 fabs；sub_405A00 的 3.0/13.41/26.82/37.99/44.70 m/s 是速度门限 |

补充：`flags` 低位的具体位义只验证了 bit0（sub_402A70）；
`laps_completed` 是**已完成圈数**（0 基），HUD 的 `LAP` 显示为 +1；
`state` 目前见到的值只有 0/3/4，3 = "完赛并计圈时"（sub_52B400 置 3，见下）。

### 4.1 圈时/进度字段（round 6，sub_52B400 + sub_4D0760 验证，已进 YAML）

gstate frame 1435 的 8 个 Racer 值 + sub_52B400 的写路径给出结构化的
进度/圈时模型（`dword_65A9D0 = 1087` = 一圈的 road node 数，恰好等于
`build/spline_world.json` 的点数；`dword_7C4CEC = 2` = `race.total_laps`，与
HUD `LAP 1/2` 一致 —— 两个都已加入 YAML scalars）：

| field | offset | type | gstate racer0.. | 语义（sub_52B400 / sub_4D0760） |
|---|---|---|---|---|
| `progress_nodes` | `0x21C` | i32 | -22..-1（格位） | 累计进度（road node 单位）；完赛 = 1087×laps；格子 = road_node − 1087 |
| `last_node_tick` | `0x220` | u32 | 0 | road_node 变化时写 dword_853B5C；完赛时 = finish tick |
| `prev_road_node` | `0x224` | u32 | 1065 | 上次处理的 road node（与 +248 比较） |
| `lap_index` | `0x22C` | u32 | 0 | 当前圈号 0 基；用来索引圈时数组 |
| `lap_start_tick` | `0x230` | u32 | 512 = start_tick | 本圈起始 tick；圈边界写入 sim tick |
| `gap_to_leader_ticks` | `0x234` | i32 | 0 | 本圈用时 − 第 1 名圈时 |
| `lap_times` | `0x238` | u32 | 0 | 每圈 tick 数组首项：`*(v+4*[lap_index]+568)=sim_tick−*(v+560)` |
| `alt_progress_nodes` | `0x7F8` | u32 | 0 | +505 bit2 置位时用 +2040 代替 progress_nodes（sub_4D0760） |

⇒ HUD 的 TIME / 圈时差有精确的 1/64 s tick 来源，不需要靠秒表或参考图猜。

## 5. CameraPose（`camera_slots[0]`，pairfinal `0x65B030`）

`camera_slots` / `camera_targets` 各 2 项：`0x661950[0] = 0x65B030`、
`slot1 = 0`；`0x661D08[0] = 0x661D98`（racer_table[0]），`target1 = 0`。
`camera_by_slot`（0x661A88，8 项）在 pairfinal 与 `racer_table` 逐项相等。

| field | offset | type | value | evidence |
|---|---|---|---|---|
| `kind` | `0x00` | u32 | 2 | sub_43A990 读首字并 switch（type 17 另一条路径） |
| `target0` | `0x04` | ptr32 | `0x661D98` = racers[0] | sub_43A990 把目标 racer 抄进 pose |
| `target1` | `0x08` | ptr32 | `0x661D98` | sub_43A990 拿它与 `racer_by_slot[a2]` 比 |
| `position` | `0x14` | f32x3 | (-79.748, 8.629, 64.197) | sub_43A990 从 racer+8..16 抄 |
| `right` | `0x2C` | f32x3 | (-0.5862, 0, -0.8100) | 基 row0 = right（2026-12-18 名称更正）；sub_43A990 从 racer+52 抄 0x24 B |
| `up` | `0x38` | f32x3 | (0.1022, 0.9920, -0.0739) | 同上 |
| `forward` | `0x44` | f32x3 | (0.8036, -0.1262, -0.5816) | 基 row2 = 真实前向（与路面切向一致）；之前误标 right |
| `lens` | `0x54` | f32 | 0.0 | `camera.rs LENS_OFFSET=84`；0 → 该帧 camera_pre 跳过。 |

**玩家识别**：`camera_pose.target0` 与 `racer_table[i]` 相等的那个 i。pairfinal
里是 racer 0；它的 rank=8、flags=0x5，与 HUD `POSITION 8/8` 吻合。

## 6. 被否证 / UNKNOWN（不要写进提取器）

| 候选 | 证据 | 结论 |
|---|---|---|
| `dword_7C4CAC` = "最大圈数" | 代码语义来自 sub_402210/sub_4BD440/sub_4C5A30 | pairfinal 读 **0** 而 HUD 显示 `LAP 1/2`，说明此刻还没初始化/另有来源；**不收录**，等发车后的快照再验证 |
| `dword_7C4CA0 / 7C4CA8 / 7C4CE0` 等赛事配置 | 只在 sub_4C5A30 的代码里见到写/读 | pairfinal 全为 0（起跑格未初始化）；**不收录** |
| RNG 状态 | `rand_`(0x54CFEC): `1103515245*state+12345`, `(v>>16)&0x7FFF`；`srand_`(0x54D010)；`initrandnext_`(0x54CFE0) 返回 `off_5C5F4C()+12` | 状态在 **per-thread data（TLS）**，扁平 full dump 没有 FS/TEB 线程上下文 → **UNKNOWN，不可从当前 dump 提取**。要在录制器里导出 seed/counter |
| 键盘驾驶输入（steer/throttle/brake） | 目前只验证了光标 (`0x689510/14`, `0x9EDAD0/D4`) 与 DirectInput 设备指针 (`0x689440`)；键盘输入结构未定位 | **UNKNOWN**；下一步从 DirectInput 回调/`control.qfs` 映射追 |
| AI 决策表 / 对手策略 | `agent_ptr (racer+1460)` 只是指针；`racer_by_slot` 的 rank 是结果不是决策 | **UNKNOWN**；提取器不跟踪堆指针到二级结构 |
| 单圈计时 / 最佳圈 | `sub_4D5100` 的输入是 1/64 s tick；HUD BEST 1:33.18 在 racer 结构里找不到 5963 tick（93.18×64）→ 很可能来自存档记录而非 racer | **UNKNOWN**（`race.*_tick` 只有赛事时钟） |
| `hud.scale_106` 的公式 | 见 §3.1 | 值是真的，公式要用调用时的 2880 宽解释；不要直接按 3840 重算 |

## 7. 可复现的验证记录（pairfinal，本次）

```
module_base = 0x400000
screen 3840x2160      fog 30 / 0.75 / 4 / 0x009696C8      ambient 100/100/100
race clock: tick 559, start 512, limit 0 (elapsed 47 ticks = 0.734 s)
racers = 8            ranks = 8,7,6,5,4,3,2,1              player = racer 0
player: rank 8, laps 0, state 0, speed 0.158 m/s, pos (-80.789, 8.288, 64.951)
camera: kind 2, target racer0, pos (-79.748, 8.629, 64.197), lens 0.0
```

- `cargo test -p nfs4-memory`：15 个单测（dump 边界、跨区读、ASLR、类型解码、
  count 截断、missing、符号表校验）。
- `dump_state --check docs/data/pairfinal_state.json`：逐字段相等。

## 7.5 NFS4GST1：帧级游戏状态 sidecar（解决 full dump 晚于帧日志）

**问题**：`pairfinal.full.bin` 是在 RenderDoc 写完 150 MB `.rdc` 之后才抓的，
里面的活体游戏状态比 `NFS4MEMJ` 帧日志（frame 1455）晚。实测新采的 live 快照
（name=`gstatecheck2`，`.done frame=1435`）里：帧级 gstate 的
`race.sim_tick = 452`，而随后 full dump 的 `race.sim_tick = 468` —— 晚 **16
ticks = 0.25 s**。所以 full dump 只能证明布局/语义，不能做逐帧对账。

**方案**：32 位 THRASH 驱动在 `present()` 里 `end_frame()` 之后、stamp
`finish_frame` 保存 NFS4MEMJ 的**同一个 present 边界**，把 nfs4.exe 的
`.data/.bss` 连续段 `0x5B0000..0x9EDAE0`（`0x43DAE0` = 4,446,976 B）原样写进
`<snapshot>.mfs.gstate`（magic `NFS4GST1`）：

```text
+0x00  8  "NFS4GST1"
+0x08  u32 module_base    nfs4.exe 运行基址（ASLR）
+0x0c  u32 region_va      段的运行 VA（pairfinal 系为 0x5B0000）
+0x10  u32 region_len     0x43DAE0
+0x14  u64 frame_index    与 *.mfs.done 的 frame= 相等
+0x1c  u32 reserved = 0
+0x20  ... region bytes
```

代码：`crates/nfs4-thrash-driver/src/gpu.rs` `write_gstate()`
（`frame_index` 是 `end_frame()` 自增后的值，写盘用 `frame_index - 1` = 快照帧号，
与 `.mfs.done` 一致）；读取：`nfs4-memory::gstate::GameStateBlob`
（校验 magic/header/长度/保留字/溢出）→ 构造成单 region 的 `FullDump` → 同一套
`extract_state` 语义。CLI：

```bash
# 读帧级 blob（输出与 full-dump 同 schema 的 numbers-only state）
cargo run -p nfs4-tools --bin dump_state --   --gstate build/recon/journals/<name>.mfs.gstate --out build/tmp/<name>.state.json
```

`gstate` 段包含 YAML 的**全部** 28 个 scalar、4 张指针表、8 个 Racer 对象
（0x661D98..）与 CameraPose（0x65B030），实测提取 `0 missing / 0 warnings`。

**live 验证（2026-12-18，live_capture.py）**：

| run | .mfs.done frame | 修复前 blob frame | 修复后 blob frame | gstate sim_tick | full dump sim_tick | replay MAE |
|---|---:|---:|---:|---:|---:|---:|
| gstatecheck | 1433 | 1434（错一位） | — | 451 | 466 | 0.000000 |
| gstatecheck2 | 1435 | — | **1435** | 452 | 468 | 0.000000 |

两次 full dump 都比帧快照晚 15–16 tick；gstate 的 8 个 racer / 玩家 rank=8 /
laps_completed=0 / state=0 / speed=0 与同帧 HUD（`LAP 1/2`、`POSITION 8/8`、
`TIME 0:00.00`、`0 mph`）一致；同帧 live vs 仅读 `.mfs` 的 replay 仍 0 差。
**注意**：gstate 是旁路 sidecar，不改 `NFS4MEMJ` 格式（v1 的 baseline/事件
不变）；`memory_replay` 不读它。当前 pairfinal 没有 gstate（那次采集早于
本功能）；要逐帧对账需重采一套带 `.gstate` 的快照。

> **round 4 纠偏（以内存 oracle 为准）**：§8 以下关于「2d5a305 弄坏渲染 / 回退 shader」
> 的方向是从 JPEG 参考配置推出来的，**已被内存 oracle 否证**。HEAD 的 memory_replay
> 对 pairfinal 是 0 差；把那些“修复”加上去反而 MAE 5.19。详见 §10。

## 8. P1：state_bridge（零售快照 ↔ 引擎 HUD）

已经落地：

- `nfs4-memory::bridge::RetailRaceView`：typed 视图，玩家 = `camera_pose.target0`
  在 `racer_table` 里的下标；`validate()` 检查 racer 数、rank 1..=N 排列、
  正交基（|v|=1，dot≈0）、玩家可识别。`from_state` 缺字段直接报错，不猜。
- `nfs4_engine::HudRaceView` + `nfs4 --state-json <path>`：退出时把 HUD 真正
  用到的数字（lap/laps/position/racers/time_s/best_s/finished/countdown_s/
  speed_kmh）写成 JSON。
- `nfs4-tools --bin state_bridge`：零售 oracle ↔ 引擎 JSON 的 field-level diff。
  只有 dump 有对等字段的四项做严格比较：`lap = laps_completed + 1`、
  `position = player.rank`、`racers = racers.count`、`laps = race.total_laps`
  (dword_7C4CEC，sub_52B400 的完赛条件)。time/best/speed/countdown
  只报 INFO（§6 已说明零售 HUD TIME 是圈时、BEST 来自存档记录、速度源未验证）。

```bash
cargo run -p nfs4-tools --bin state_bridge --   docs/data/pairfinal_state.json --engine docs/data/engine_grid_state.json
# PASS lap / PASS position / PASS racers；其余 INFO
cargo run -p nfs4 -- --config configs/state_bridge_grid.yaml   --width 960 --height 540 --frames 2   --state-json docs/data/engine_grid_state.json   # 重拍引擎端样本
```

**bridge 第一次跑就抓到一个真实玩法 bug**：引擎起跑格原来 `position = 1/8`，
因为对手默认摆在玩家**身后**（`arc0 - 30*(i+1)`）；pairfinal 里玩家 rank=8，
对手的 `road_node` 是 1068,1071,…,1086（玩家 1065），每个槽约 13.85 m
（`build/spline_world.json` 的欧氏距离：1065→1068 = 13.85 m，…，1083→1086 =
14.57 m）。修复：默认 `rival_spacing = 13.85` 且改成 `arc0 + spacing*(i+1)`
（7 台对手在玩家前方，玩家第 8）；`rival_arcs` 的显式绝对位置覆盖保持原样。
修复后 `state_bridge` 四项全 PASS（lap/position/racers/laps）。对应的起跑格引擎截图（960×540，
`configs/state_bridge_grid.yaml --frames 2`，画面显示 `LAP 1/2`、`POSITION 8/8`、
倒计时 3）见下；它的颜色受 §8「参考门」的既有 gamma 回归影响，**只作状态证据，
不作视觉验收**：

![state bridge grid](images/state_bridge_grid.png)

注意：`hud_start/capture/s1_road` 这些参考配置本来就用 `list_rows` 覆盖榜单，
`s2_tunnel` 显式给 `rival_arcs`，`s3_start` 给 `rival_spacing`；改默认值后仍要
跑 `scripts/check_reference_metrics.sh` 守门（见本次提交的验收记录）。

### 本轮验收实跑（2026-12-18）

- `cargo test --workspace`：**223 passed / 0 failed**（含 `nfs4-memory` 18 个新单测、
  `state_bridge` 3 个、`dump_state` 无）。
- `cargo clippy -p nfs4-memory -p nfs4-tools -p nfs4-engine -p nfs4 --all-targets --no-deps -- -D warnings`：
  **通过**（新代码 0 warning）。
- `cargo clippy --workspace --all-targets -- -D warnings`：**失败**——29 条既有的
  `nfs4-gfx` lint（`renderer.rs`/`memjournal.rs`：map_err→inspect_err、
  field_reassign_with_default、too_many_arguments 等），非本次引入，已在
  `docs/HANDOFF` 的“逐步收紧”范围内如实记录，未用 allow 压掉。
- `dump_state --check docs/data/pairfinal_state.json`：OK（28 scalars / 4 arrays /
  2 instance groups，0 missing）。
- `state_bridge`：4 项 strict PASS（lap/position/racers/laps，见 §8）。
- `scripts/check_reference_metrics.sh`：**当前失败**。s1_road 53.327（期望 21.16）、
  s2_tunnel 46.716（19.15）、hud_start 36.130（19.82）。**不是本轮改动造成的**：
  把对手发车位置改回旧写法后 s1 仍是 53.332。在临时 worktree 里给旧提交补上
  `state.cull: u8` 的编译修复后做二分，首个坏提交是 **75248b0**
  (“match retail's fragment shader - inverse gamma exponent and linear fog
  direction”)：参考配置的 `render.gamma` 是为旧 shader 方向标定的，新 shader 是
  零售的 `pow(rgb, 1/max(gamma,0.25))`。当时把 gamma 取倒数得到的
  20.81/18.84/20.47 是在 **75248b0-era gfx** 上成立的探针——**round 4 已更正：
  在真正从 main 清掉 gfx 重建之后不成立，见下节**。

### 参考门重标定：round 2–3 探针 + round 4 更正（重要）

**更正**：round 2 的 gamma 扫描（s1 20.80 / s2 18.84 / hud 20.50）是在一个
**混入旧版 nfs4-gfx 产物**的 target 上测的。bisect 在多个 worktree 共用
`target/`，之后只 `cargo clean -p nfs4-engine -p nfs4`；`nfs4-gfx`（shader 由
build.rs 编入）的产物还是 75248b0-era 的。`cargo clean -p nfs4-gfx` 后从
main 重新构建的真实基线：

| 视角 | 当前 main MAE | gamma 扫描（main） |
|---|---:|---|
| s1_road | **53.327** | 0.68→1.35 单调 53.3→66.3，不再有 1.47 的最优 |
| s2_tunnel | **46.716** | — |
| hud_start | **36.130** | gamma 1.47 → 108.5（暴亮），0.68 最好 |

- 只把 `thrash.wgsl` 换回 75248b0 版本（其余 main gfx 保留）、gamma 设 1.47：
  s1 仍是 **69.076** → **2d5a305 对 gfx（renderer/thrash）的改动也改变了静态
  画面**，不只是 shader。
- 仍成立的部分：在 75248b0-era gfx（那个 commit 的 fresh build）上，s1 从
  61cb582 的 20.476 掉到 48.895，gamma 取倒数（1.47）能回到 20.81；fresh
  worktree 构建 61cb582（补 cull 修复）时 `hud_start`（旧 shader）=19.538。
  所以 "75248b0 gamma 语义" 是**第一层**原因（它自己又能被 gamma 倒数修回）。
- 在 main 上 gamma 已不能单独修回：2d5a305 的 gfx 改动（线性插值/affine UV/
  colour key/fog depth remap/overlay 等）是**第二层**。它和 engine 的 434 行
  改动一样，是在 `state.cull: u8` 编译中断期间提交的（Dec 16 13:34 之后
  `cargo build -p nfs4` 一直失败），**没有经过 nfs4 静态参考的验证**。

**关键操作教训**：在多个 git worktree 间共用 `target/` 会复用别的 commit 的
`nfs4-gfx`（shader 是 build.rs 编进 out 的）；切换/回退 commit 后必须
`cargo clean -p nfs4-gfx` 再测，否则会测到虚假的"修复"。

**round 5 追加（第二层定位）**：

- 临时 worktree 构建 `5078634`（revert 到 3edd41c 的"最后确认可用"驱动状态，
  补 cull 编译修复）后 s1 gamma1.47 = **21.776**（mean 75.7，正常画面）；
  main = 69.152（mean 139.7）→ 第二层确实在 **`2d5a305` 的 nfs4-gfx diff**
  （renderer.rs 6323 行、thrash.rs 469 行、shader），不是 engine。
- main 上试了真实存在的配置开关：`render.widescreen=false` → 66.151（改善但仍坏）；
  `hud_43=false` → 70.788；`hud_16x9=false` → 69.152。（早先写的
  sky/hud/fog=false 探针在 s1_road.yaml 里没有对应键，替换根本没生效，已撤回。）
- **18 个 commit 的扫描（gamma1.47）**：`f1284f2 → 5078634` 每个 gfx commit 的
  fresh worktree 构建 s1 全是 **21.698–21.776**，只有 **`2d5a305` 跳到 69.16**
  → 第二层就是这个 commit 的 nfs4-gfx diff。另：main engine + 5078634 gfx
  gamma1.47 = 22.105，说明 2d5a305 的 engine 改动对 s1 只值 +0.33。
- 只回退 `thrash.wgsl`（到 75248b0）→ 仍 69.076；只回退 `thrash.rs`（到 5078634）
  → 编译失败（renderer/memjournal 已用 zfunc 等新字段）。对 5078634 截图与 main
  截图做相关：Pearson **0.512** → 不是单纯 gamma/亮度，是真实的几何/状态差异。
- **已试并排除的假设（round 6）**（都在 main + gamma1.47，基线 69.152）：
  - 新 `retail_mip_levels`（≤64 只 1 级）→ 改回旧 `32-leading_zeros` 链：69.145，不变。
  - shader 的 perspective-UV flag 选择恢复 `uv=in.uv`：69.152，不变；z clamp 去掉：69.152，不变。
  - `ThrashDriver::set_alpha_test` 便利路径没同步 `state.alpha_test`（shader flag bit1
    由它来）→ 同步后 69.775（微差），再把 `apply_flags` 固定成旧默认 2 也是 69.775
    → **alpha flag 不是根因**（这个 state 同步可能仍是独立 bug，根因修后再评估）。
  - `render.widescreen=false` 66.151、`hud_43=false` 70.788 都是小改。
- 下一步：把 `2d5a305` 的 nfs4-gfx diff 拆成可编译的子集（先 renderer 的
  view_key/zfunc/pipeline 与 sampler/mip 部分，后 overlay/widescreen/upload ring），
  逐块切回 5078634 版本定位；目前 `check_reference_metrics.sh` 仍红。
**下一步（未完成）**：对 2d5a305 的 gfx diff 做逐 hunk 审核（先看 shader 之外的
renderer/thrash 状态与采样路径），或者让 64 位 host 的静态路径保留旧 shader
行为、32 位 retail 驱动用新行为，再重标定参考配置。`check_reference_metrics.sh`
**仍是红的，不能声称通过**。

## 9. 下一步

1. 把 `race.sim_tick/start_tick` 接进引擎的固定 64 Hz tick 时钟（现在是
   `dt` 累积）——需要先让 `.mfs` 记录游戏状态字段才能逐 tick 对。
2. RNG：给 32 位驱动录制器加 TLS seed/counter 导出（`rand_` 状态）。
3. 单圈计时：在发车后的快照里找 HUD 的 `TIME` 来源并与 `race.time` 对账；
   `best_lap` 需要接存档记录。
4. 键盘驾驶输入、AI 决策字段：见 §6 的 UNKNOWN 清单。
5. 用 `.mfs.gstate` 的帧级状态做逐 tick 对账（把 `HudRaceView` 的 lap/position/
   racers 与 gstate 比；再加 time 的圈时来源）。


## 10. 以内存 DUMP 为 oracle（对 round 2–6 参考门调查的纠偏）

用户问：能不能和内存 DUMP 对齐，而不是和参考图对齐？——能，而且应当。

`memory_replay` 只读 `build/rdc/pairfinal.full.bin` 里的 NFS4MEMJ（frame 1455，
7404 draw / 25,404 verts / 3840×2160），经**当前** nfs4-gfx renderer 重放，再和
同帧 RenderDoc present（`pairfinal.rdc_4k.png`）比：

| 代码状态 | MAE | diff% | rgb_exact |
|---|---:|---:|---|
| HEAD（2d5a305 之后，不带 round-2..6 的“修复”） | **0.0** | **0.0** | **true** |
| HEAD + 三个“参考图修复”（ui key override + host gamma bits + 回退 75248b0 shader） | 5.195 | 33.61 | false |

→ **2d5a305 的 shader/gfx 改动在真实零售帧上是对的**（它让 memory_replay 保持
0 差）。round 2–6 的「2d5a305 弄坏渲染 / 该回退 shader」是把按旧 shader 标定的
JPEG 配置当 oracle 得出的错误方向；那三个补丁已全部回滚
（`git checkout HEAD -- crates/nfs4-gfx`），没有提交任何回退。

新门：`scripts/check_memory_replay.sh`（有 gitignored 取证产物时运行；缺产物打印
SKIP）。它跑 `memory_replay` → `compare_replay.py --max-mae 0` → 断言 rgb_exact。
2026-12-18 实跑 **PASS：MAE 0.0 / max 0 / different 0.0% / rgb_exact=true**。

**扩展（2026-12-18）：本地三个 NFS4MEMJ oracle 全部 0 差**

`scripts/check_memory_replay.sh` 现在不只看 pairfinal，而是重放
`build/recon/journals/*.mfs` 中每个有同帧 `.mfs.live.png` 的日志，并核对
replay 的 `frame=` 与 `*.mfs.done` 的 `frame=` 一致：

| oracle | frame | draw | verts | 结果 |
|---|---:|---:|---:|---|
| `pairfinal.full.bin`（NFS4MEMJ embedded vs RenderDoc 4K present） | 1455 | 7404 | 25,404 | MAE 0 / max 0 / rgb_exact |
| `gstatecheck.mfs` vs `.mfs.live.png` | 1433 | 7390 | 25,362 | MAE 0 / max 0 / rgb_exact |
| `gstatecheck2.mfs` vs `.mfs.live.png` | 1435 | 7573 | 25,910 | MAE 0 / max 0 / rgb_exact |

`memory oracle summary: pass=3 fail=0 skip=0`（2026-12-18 实跑）。
这是较 JPEG 参考图更高的验收口径：它测的是真实零售帧在**当前 renderer** 下
能否逐字节重现，不依赖任何人工调过的显示参数。

**JPEG 参考门怎么办**：`check_reference_metrics.sh` 的三个配置（s1/s2/hud 的
gamma 0.68/0.695、fog 等）是按 2d5a305 之前的旧 shader 行为手调的。2d5a305 已由
内存 oracle 验证；这三套配置需要按新 shader 重新标定（或把参考门降级为视觉趋势）。
不要反过来改 shader 去迁就旧配置。仍待解释的只有 hud_start 的残差（旧文档基线
19.113 对比现在约 20.5；61cb582 时 19.538）——优先怀疑 2d5a305 的 engine/config
改动。下一步先以内存 oracle 为验收，再重标定参考配置。


## 11. 用内存 dump 的数据结构对齐引擎发车格（gstate 例）

按用户要求「先吃透内存 dump 的结构，再让算法直接对 dump 对齐」做的一个实例：

1. **读结构**：NFS4GST1 frame 1435 的 Racer 对象给出
   `racers[0].position = (-80.789, 8.288, 64.951)`，`road_node = 1065`；
   `racers[1..=7].road_node = 1068,1071,…,1086`（每槽 +3）。
2. **几何换算**：`build/spline_world.json`（1087 个世界点）累加弧长得总长
   5017.7 m；arc(1065)=4915.4 m，相邻槽 arc 差 13.85 m（= 3×4.62 m 的样条点距）。
3. **引擎 start_s**：`spawn_car_at_start` 会在样条采样点再向前 7.5 m。
   所以 `debug.start_s = 4915.4 − 7.5 = 4908.15`。改后引擎实际 spawn
   `(-80.7641, 8.2785, 65.0131)` vs dump `(-80.789, 8.288, 64.951)` →
   **Δ = 0.068 m**（改前 start_s=0 在 (6.14,0.58,−1.21)，差了约 100 m，因为
   引擎的 arc 0 是起跑线，而零售发车格在起跑线后 7 槽）。
4. **横向偏移**：把 dump 位置投影到样条切线，signed lateral 为
   racer0 **−2.5 m**；racer1..7 = **+2.5, −2.5, +2.5, −2.5, +2.5, −2.5, +2.75**。
   引擎默认 player lane −1.75 → **−2.5**；7 个对手 lane 从
   `[-1.75, 1.75, 0.0][i % 3]` → **交替 ±2.5（i 偶 +2.5）**。
5. `configs/state_bridge_grid.yaml` 写 `start_s: 4908.15`（使用默认 −2.5 lane），
   重跑 `state_bridge` 仍 PASS（lap 1/2、position 8/8、racers 8）。

这些数字全部来自 gstate 读数 + spline 几何，没有任何参考图参与。`scripts/
check_memory_replay.sh` 的三个内存 oracle 在这一改动前后都是 0 差（引擎默认
不改动 NFS4MEMJ 帧时间线）。


## 12. P2 起步：固定 64 Hz tick（round 7）

- `nfs4_engine::timing::RETAIL_SIM_HZ = 64` 与 `FixedTick64`：把帧的 `dt`
  累加并返回整 tick 数 + 保留余数（不随显示帧率漂移）。单测 5 项：精确 64Hz
  64 tick/s、60/144/30/100Hz 长时间不漂、负/NaN/Inf 忽略且余数结转、10s=640
  tick、`sub_4D5100` 的 5964 tick → 1:33.18 格式化。
- `Engine` 增加 `sim_clock: FixedTick64`，`update()` 开头 advance（`sim_tick()`
  可取），`HudRaceView.sim_tick`（serde default）现在写进
  `docs/data/engine_grid_state.json`（2 帧的起跑格 run = 5）。
- **round 8**：`update()` 用本次 `advance(dt)` 返回的整 tick 数 `ticks` 得到
  `sim_dt = ticks/64`，**`race.time`、`race.countdown`、`race.go_timer`、ghost
  的 `ghost_t` 都改成按 `sim_dt` 推进**（帧里可以是 0、1 或多个 tick，余数
  留在 `FixedTick64`）。2 帧起跑格样例的 countdown 从 2.9114528 变成
  2.921875（= 187/64），`state_bridge` 仍 PASS；produces deterministic
  1/64 steps for race clock → 与 `lap_times` 的 tick 单位一致。
- **边界**：`sim_tick` 仍从 Engine 创建起累计（还没和零售 `dword_853B5C`
  的起点/清零/`start_tick` 语义对齐）；`update_drive` 的物理/移动仍吃原始
  `dt`（整帧不是多次固定 tick 子步）。这些是下一步。


## 13. 零售 tick 起点与倒计时灯模型（round 9，sub_51B890 / sub_51BBE0）

反编译里 sim_tick 的语义比 gstate 数字更明确：

- `sub_51B890`（赛事建立）：`dword_853B5C = 0`，`dword_853B64 = 512`
  （replay 模式 3 时为 320）→ **start_tick 是相对重置的 8 s**，不是绝对时间。
- `sub_51BBE0` 每 sim tick 调用一次，末尾 `++dword_853B5C`；它用
  `start_tick - 192/-128/-64` 三个阈值推进倒计时灯：
  `[start-192,start-128)` 灯 3、`[start-128,start-64)` 灯 2、
  `[start-64,start)` 灯 1、`>=start` 灯 0（GO）。其余时间为 0。
- 已加入 `timing.rs`：`RETAIL_START_TICK = 512`、
  `RETAIL_START_TICK_REPLAY = 320`、`retail_countdown_light(sim,start)`（2 个新单测）。
  gstate frame 1435（sim 452/start 512）= 灯 1（GO 前 60 tick=0.9375 s）；
  pairfinal 的 full dump（559>=512）= 0（GO 后）。
- **round 10**：`Engine::restart_race()` 现在会 `sim_clock = FixedTick64::new()`
  （与 sub_51B890 的 `dword_853B5C=0` 对齐；restart_race 是菜单 Race Again 的路径）。
- **round 14（已接线）**：`RaceState::default().countdown = RETAIL_START_SECONDS = 8.0`
  （512 tick）；`update` 用 `sim_dt` 递减到 0 → GO（`go_timer=0.7`）；HUD 倒计时
  文字改用 `retail_countdown_light(elapsed,512)`：前 5 s 静默，最后 3 s 显示
  **3/2/1**（之前是 3.0 s 全程数字倒计时）。2 帧起跑格样例 `countdown_s=7.921875`
  (=507/64) 且截图不再一开始就显示 "3"；`state_bridge` 仍 PASS。
- **仍需**：首次进赛事（不是 restart）没有显式清零 `sim_clock`（当前靠 Engine
  创建后的计数）；零售的 start lights 是精灵/灯，不是文字 3/2/1。


## 14. dump 语义快照（round 10）：pairfinal + frame-1435 gstate

回放确认（先做）：`scripts/check_memory_replay.sh` 三个 NFS4MEMJ oracle 全部
**MAE 0.0 / max 0 / 0 不同像素 / rgb_exact=true**（pairfinal 1455、gstatecheck 1433、
gstatecheck2 1435；replay frame == .done frame）。

`dump_state` 把一块 dump 语义一次性产出 numbers-only JSON：
**32 scalars + 4 pointer arrays + 8 个 Racer（每 racer 23 字段：位置/朝向/rank/state/
laps/speed/road_node/进度/lap_times…）+ CameraPose**（`--check` 保证逐字段相等）。

本轮新增：
- `input.map_index = 1`（`0x8ADBF4`）、`input.map_flag = 1`（`0x729284`）——
  win32.rs `GAME_MAP_INDEX/FLAG`；`update_map_offsets`（sub_1003B120）用它查
  map/UI pan offset 表（flag=1 → index 1 → (14,11)）。
- `docs/data/gstate_frame1435_state.json`：NFS4GST1 frame 1435 的帧级语义快照
  （sim_tick 452 / start_tick 512 → 灯 1；meanwhile pairfinal full dump 559 → GO）。
  用它跑 `state_bridge` 同样 4 项 strict PASS。
- `docs/data/pairfinal_state.json`：raw full dump 的语义快照（32 scalars）。

仍未解析（§6 UNKNOWN）：AI 决策字段、键盘驾驶按键缓冲、TLS RNG state、
GPU-only 纹理（dump 里只有 CPU 可读 shadow）。这些不是 dump 格式的遗漏，而是
尚无字段级证据，不能瞎填。


## 15. 阶段 1：NFS4MEMJ → JSON + BIN（round 11）

新工具 `nfs4-tools --bin journal_extract <snapshot|raw dump> --out-dir DIR`：

- `manifest.json`：frame / 尺寸 / 各事件类型计数 / draw 合计 / 纹理表
  （slot、w、h、png 路径、RGBA 字节数、FNV-1a 校验）。
- `textures/slot_NNNN_WxH.png`：**最终纹理 shadow**（从 baseline.textures 起，
  按事件顺序应用 Alloc/Update/Free/Reset）。pairfinal：**220 张 PNG**（219 张非黑）；
  gstatecheck2：220 张（同一套纹理）。
- `stream.bin`：`NFS4JSTR` v1 — header(magic/u32 ver/u64 frame/w/h/u32 draw_count)
  + 每个 DrawMesh：u32 vcount、u32 icount、tint[4]f、vcount×32B Rvx
  (x,y,z,rhw,color,specular,u,v)、icount×u32 indices。
  pairfinal: **7404 draw / 25,404 verts / 29,700 indices (=9900 tris)**，与
  memory_replay 的 7404/25404 一致；`stream.bin` 3.2 MB 级别。
- `events.json`：每个事件 i/kind/尺寸（DrawMesh 的 vertex/index 数、texture 的
  slot/w/h/bytes、SetState 的 key/kind/bits），不含大 payload。

实跑结果：pairfinal frame1455 事件的 `Texture updates=0`（纹理全部在 baseline
shadow 里）；stream 计数与 `memory_replay` 输出完全一致。输出在
`build/recon/extracted/{pairfinal,gstatecheck2}/`（含纹理像素 → gitignore）。


### 15.1 baseline.json（阶段 1c，round 12）

`journal_extract` 现在还写 `baseline.json`（完整 DriverBaseline + VisualBaseline，
不是摘要）：

- `states`：19 个稀疏 THRASH state（key/kind/bits）
- `thrash_state`（depth_test/depth_write/alpha_blend/cull/fog/
  texture_filter_linear/alpha_test/blend_mode/zfunc）
- clear_color `0xFFA0A0C8`、clear_gamma=0.9828767、alpha_func/alpha_ref、depth_bias
- fog_mode=2、fog_enabled、fog_type=4、fog_density=0.00392157、fog_near/far/
  fog_depth_near/far、fog_color
- current_texture、texture_slots_nonempty=220、blend_preset_raw、state706_live、
  overlay_active
- visual：view_key（depth/zwrite/cull/blend/zfunc=3）、gamma=0.9828767、flags=36、
  use_point/use_repeat、logical/hud_fit/scissor、clear_color、freeze_auto

pairfinal frame 1455 的 baseline 值（gamma 0.9828767、flags 36、view_key
depth/zwrite/blend=1/zfunc=3）与 `memory_symbols` 的 `render.gamma`、
`projection.*`、`fog.*` 读数一致 → 说明 semantic dump 与 journal baseline 是同一
状态的两个视角。`baseline.json` 3.2 KB，位于
`build/recon/extracted/{pairfinal,gstatecheck2}/baseline.json`。


### 14.1 菜单输入中间状态（round 13，sub_49EA40；已进 YAML）

`sub_49EA40` 把本帧的主/副按键码与 repeat 计时器写进一组全局，pairfinal 与
gstate 1435 都有合理读数（→ 证明它们是"按键输入中间状态"）：

| scalar | VA | pairfinal | gstate1435 | 语义 |
|---|---|---:|---:|---|
| `input.menu.primary` | 0x72B5AC | 28 (Down) | 28 | 本帧主键码 v5 |
| `input.menu.secondary` | 0x72B5B0 | 13 (Enter) | 13 | 本帧副键码 v6 |
| `input.menu.last_key` | 0x72B5B4 | 13 | 13 | 最后一个非零键 |
| `input.menu.vkey` | 0x72B5CC | 13 | 13 | 重复按键测试用的 vKey |
| `input.menu.flag` | 0x72B5B8 | 0 | 0 | sub_49EA40 的临时/状态标志 |
| `input.menu.tick_ms` | 0x9E6D54 | 4066 | 3944 | GetTickCount 风格 ms 时钟 |
| `input.menu.timer_a` | 0x72B5C4 | 1898 | 1874 | tick+40 repeat 门 |
| `input.menu.timer_b` | 0x72B5C8 | 1929 | 1911 | tick+60 / key+15 门 |
| `input.menu.timer_c` | 0x72B5D0 | 1914 | 1896 | tick+45 延迟 |

scalars 共 41 个。注意这是**菜单/键盘**路径的 state；驾驶时的 DirectInput 轴/按键
缓冲（不是光标坐标）还没定位 → 仍是 UNKNOWN。


## 16. 阶段 1e：全 dump 概览扫描 `dump_overview`（round 19）

`nfs4-tools --bin dump_overview <raw dump> --out overview.json`：
- 读 ranges/modules sidecar（`FullDump::data()` 暴露 flat 字节给扫描工具）
- 统计 bytes / ranges / modules，并输出 module 表（name/base/size，去重排序）
- 找 **NFS4MEMJ** 块并解码：offset / frame / width / height / events /
  baseline_textures
- 找 **NFS4GST1** 块并校验 header（offset/frame/module_base/region_va/region_len）

pairfinal 实跑（2.35 s）：

```
bytes 877,256,704 | ranges 1064 | modules 114
nfs4_base 0x400000 | vulkana_base 0x71220000
NFS4MEMJ: 1 block @ file offset 0x1D557020, frame 1455, 3840x2160, events 8684,
           baseline_textures 220
NFS4GST1: 0 blocks (pairfinal 采集早于该 sidecar；它在 *.mfs.gstate 文件里)
```

输出在 `build/recon/extracted/pairfinal/overview.json`（数字+模块名，无游戏字节）。


## 17. 更正：Racer/CameraPose 的 3x3 基行序（round 22）

之前把 `racer+52`（row0）叫 forward、`+76`（row2）叫 right。用 dump 几何一验就错了：

- row0 `(-0.586,0,-0.810)` 与 HILLS VRoad 在 node1065 的切向垂直；
- row2 `(0.804,-0.126,-0.582)` 与 spline 1065→1066 的方向 `(0.804,-0.122,-0.584)` 一致；
- row0 = forward × up；up `(0.102,0.992,-0.074)`。

所以正确命名是 **row0=right(+0x34)、row1=up(+0x40)、row2=forward(+0x4C)**（CameraPose 对应
+0x2C/+0x38/+0x44）。`memory_symbols.yaml`、两份 state JSON、bridge 读取均按新名
重新生成/校验，`dump_state --check` 通过。

**倒计时相机**（same dump）：camera − racer0 = `forward*1.2325 + up*0.4999`，
pitch≈0（camera forward == racer forward）。`spawn_car_at_start` 开场相机因此从旧的
`-forward*6 + Y*1.9, pitch −0.05` 改成 dump 的 `forward*1.2325 + up*0.4999, pitch 0`
（结果相机 ≈ (-79.723, 8.619, 64.259) vs dump (-79.748, 8.629, 64.197) → Δ≈0.07 m）。
注意 start 之后 `update_drive` 仍会切回驾驶 chase 相机；这个修正只对齐发车格/倒计时。
