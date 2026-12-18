# 函数对齐台账（阶段 2）

> 阶段 2 的“一个函数一个函数过”：每个反编译函数 → 项目 Rust 函数（file:line），
> 以及用内存 dump 验证它的证据。状态：**verified** = 有 dump/测试的数值对账；
> **partial** = 字段/公式已按源码移植，但还没有 dump 数值闭环；**unknown** = 未对齐。
> 对应 [MEMORY_MAP.md](MEMORY_MAP.md) 的语义符号；反编译源码在 `re/decompiled/`
> （gitignored）。新增条目必须带证据，不允许“看起来一样”。

## 已对齐（有 dump 数值证据）

| 反编译函数 (4.50) | 语义 | Rust 实现 | dump / 测试证据 | 状态 |
|---|---|---|---|---|
| `sub_4D5100` | tick → `m:ss.cc` 字符串（a2/64 秒，100*(a2%64)/64 百分秒） | **`nfs4-engine/src/lib.rs` `format_time_ticks/format_time`（HUD 生产路径已改用它）** + timing 测试 | 5964 tick → 1:33.18（HUD `BEST`）；`gstate` 的 `lap_times` 同一 tick 单位；2 个新单测 | verified |
| `sub_51B890` | 赛事建立：sim_tick=0，start_tick=512（replay 320） | `timing.rs` `RETAIL_START_TICK/_REPLAY` + `Engine::restart_race` 清零 sim_clock | gstate frame1435 sim_tick=452/start=512；`sub_51B890` 写 512 | verified（首次进赛事清零仍 partial） |
| `sub_51BBE0` | 每 sim tick 调用 + 倒计时灯阈值（−192/−128/−64） | `timing.rs` `retail_countdown_light()` + 2 tests | gstate 452 → 灯1；pairfinal 559 → 灯0 | verified |
| `sub_52B400` | 每 racer 的 progress/lap/圈时更新 | `memory_symbols.yaml` Racer 8 字段 + **`RaceState.lap_start_tick` / `lap_times_ticks`**（GO 时置 lap_start_tick，圈回绕 push `sim_tick-lap_start_tick`） | Racer 8 个对象；progress −22..−1；lap_start_tick=512；`dword_65A9D0=1087`；`7C4CEC=2` | verified（字段级） |
| `sub_49EA40` | 菜单键盘输入：主/副按键码 + repeat 计时器 | `memory_symbols.yaml` `input.menu.*` 9 scalars | pairfinal primary=28 secondary=13 vkey=13 tick_ms=4066；gstate 3944 | verified（字段级） |
| `sub_4D0760` | 时间差计算（progress/speed/finished tick） | `bridge.rs` 的 `gap_to_leader_ticks`/`finish_time_ticks` 字段 | sub_4D0760 读 +505/+540/+544/+2040 | verified（字段级） |
| `sub_403430` | racer road_node = `*(a1+1908)>>16`，speed_signed/abs | `bridge.rs` `speed_mps`、`road_node` | gstate/pairfinal racer road_node 1065..1086、speed 0.158..5.69 | verified |
| `sub_43A990` | 相机 pose 从目标 racer 拷贝：pos +8..16 / basis +52 0x24B | `bridge.rs` `RetailCameraView`（CameraPose: kind/target0/pos/forward/up/right/lens） | pairfinal camera kind=2, target0=racer0, pos(-79.748,8.629,64.197) | verified |
| `sub_4CF010` | 排位表 / rank 从 `*(v+676)` 排序 | `dispatch`/`state_bridge` 的 `position` check | HUD POSITION 8/8 == racer0 rank 8；ranks 8..1 | verified |
| `sub_402210` | 完圈：++laps_completed，finish_time = now − start_tick | `state_bridge` `laps` check；Racer `laps_completed`/`finish_time_ticks` | HUD LAP 1/2；`race.total_laps=2`；racer0 laps_completed=0 | verified |
| `sub_402A70` | racer flags/state 判定（flags bit0 与 state 联用） | `memory_symbols.yaml` Racer `flags`/`state` 字段 | pairfinal 玩家 flags 0x5、对手 0xB；state 0；`flags&1` 与 state 联用见 sub_402A70 | verified（字段级） |
| `sub_4CE720` | HUD 缩放常数（w/640, h/480, h/80, w/106.67, h/30） | `memory_symbols.yaml` `hud.scale_*` | pairfinal 4.5/4.5/27/27/72；4:3 逻辑宽 2880 | verified |
| `sub_453F10` | 投影 h/v（fov/tan） | `memory_symbols` `projection.h/v`；**`camera.rs projection_dump_tests`**（fov=2·atan(1080/v) → glam vulkan 投影回读） | pairfinal ±1446.8259；测试断言 x_axis.x·1920=+1446.83、y_axis.y·1080=−1446.83、fov 73.47985° | verified |
| `sub_4C70A0` | TR.INI → fog/light 全局 | `fog.color/density/horizon/regions`、`light.theta/rho` | pairfinal 0x009696C8, 30, 0.75, 4, 0.77, 0.15 | verified |
| `sub_432230` | ambient 逐通道缩放 | `scene::ambient_scale_argb` + `ambient_scale_dump_tests` | pairfinal ambient.r/g/b=100,100,100 → identity；50%→乘半，200%→全255 | verified |
| `sub_41C850` | 时间限制：limit_tick = start_tick + N | `race.limit_tick` scalar | pairfinal limit=0（起跑格）; 7C4CEC 进公式 | verified（字段） |
| `sub_4C9C30`（天空部分） | 17 色天空渐变表 `dword_7C84C8`：`palette[0]=hrzSkyTopColor`，`palette[1+i]=palette[16-i]=floor_lerp(hrzSunColor, hrzOppositeSunColor, i/8)`；`dword_7C84D0` 16 色 draw ring | `scene::retail_sky_palette` + `sky_palette_dump_tests` | dump `sky.palette`（17）逐元素相等；`sky.ring` = palette[2..]+[palette[-1]]；`sky.band_scale` 前 16 项全 1.0（第 17 项是未初始化栈值，不入表） | palette verified；函数其余( fog/particles remain partial) |

## 算法/引擎侧（用 dump 数值对齐）

| 引擎函数 | 对齐对象 | 证据 |
|---|---|---|
| `spawn_car_at_start`（`lib.rs:6908`） | gstate racer0 位置/朝向 | start_s 4908.15 → spawn (-80.764,8.279,65.013) vs dump (-80.789,8.288,64.951) Δ0.068 m |
| rival spawn lanes（`lib.rs` 6740 附近） | gstate racer1..7 lateral | ±2.5 交替，最后一个 +2.75；player −2.5 |
| `Engine::update` 的 race.time/countdown（`lib.rs:1755`） | `FixedTick64` + `sim_tick` | countdown 2.921875=187/64；HudRaceView.sim_tick |
| `state_bridge` `laps` 检查 | `race.total_laps` | engine.laps=2 == 7C4CEC=2 |

## 还没对齐（下一步，按收益排序）

1. `sub_52B400` 的完整状态机（每圈边界、AI 影响、+508/+512 等未命名字段）
2. 初赛 tick 清零路径（首次进赛事）与 3.0s → 512 tick 的 countdown 模型
3. AI 决策函数（racer+1460 agent ptr 链）与输入（DirectInput/键盘状态缓冲）
4. RNG：`rand_`(0x54CFEC) 的 TLS state（flat dump 没有 FS/TEB → 需录制器导出）
5. 音频/音序游标、camera 插值、碰撞响应等

> 添加规则：先读反编译源码 → 在 `memory_symbols.yaml` 加字段（带 evidence/confidence）→
> `dump_state --check` 对 golden → 写这里一行；只有数值对上才写 verified。


## round 15 追加

- `sub_4D5100` 的 tick 时间格式已接进 HUD 生产路径：`format_time(t)` 现在先
  `round(t*64)` 再 `format_time_ticks()`（百分秒 = `100*(ticks%64)/64` 截断），
  之前是浮点 `{s:05.2}`。新增 `time_format_tests` 2 项（5964→1:33.18、59.984s→0:59.98）。


- round 16：引擎圈时也改成 tick 语义：GO 时 `race.lap_start_tick = sim_clock.ticks()`；
  圈回绕时 `lap_ticks = now_tick - lap_start_tick` 存入 `race.lap_times_ticks: Vec<u32>`，
  `best` 由 `lap_ticks / 64` 计算。对应 sub_52B400 的 `racer+560`（lap_start_tick）
  与 `racer+568`（lap_times u32 数组）。


- round 17：`sub_52B400` 的每 racer 圈数/圈时更新也接到对手：`Rival` 新增
  `lap_start_tick` / `lap_times_ticks`；GO 时把全部 rivals 的 `lap_start_tick`
  设为 GO tick；`update_rivals` 用 `lap_wrapped(prev_s,new_s)` 检测回绕 → 
  `laps += 1`、push `sim_tick−lap_start_tick` 到 `lap_times_ticks`、`laps>=race.laps`
  置 `finished`。之前 rivals 的 `laps` 从不增加（progress 一圈后回绕成 0）。


- round 18：`RaceState.gap_to_leader_ticks: i32` ← `racer+564`。玩家过线时取
  `lap_idx = lap_times_ticks.len()-1`，在所有 rivals 中找 progress
  (`laps*total+s`) 最大者作为 leader，用它的同圈 `lap_times_ticks[lap_idx]`，
  gap = 自己的 lap_ticks − leader 的。对应 sub_52B400 的 `*(v+564) = lap − v23`
  与 sub_4CF010 的 rank1 查找。


- round 23：round 22 的基行序纠错加了回归保护 —— `RetailRaceView::validate()` 现在
  检查右手性 `(up × forward)·right == +1`（orthogonality 检查抓不到 forward/right
  互换），并新增 `validate_catches_swapped_forward_right_names` 测试。


- round 24：`sub_453F10` 的投影再进一步闭环：从 dump 的 `projection.v=-1446.8259`
  反推 `fov_y=2·atan(1080/1446.8259)=73.47985°`，引擎 `Camera::projection(16/9)`
  回读 `x_axis.x·1920=+1446.83`、`y_axis.y·1080=−1446.83`（Vulkan y-down）。
  测试 `projection_scale_matches_the_dumped_hills_frame` 通过。


- round 25：倒计时相机 fov 也按 dump 设：`projection.v=-1446.8259 @2160p` →
  `fov_y=73.47985°`；`spawn_car_at_start` 现在 `camera.fov_y = DUMP_COUNTDOWN_FOV_Y_DEG`
  （之前 default 60°）。**但实测**：把常量改 30° 重编，960p/4K 截图与 73.48° **逐像素
  相同**（MAE 0）→ 当前 render 路径对 camera.fov_y 不敏感（scene.transform_into 用了 vp；
  可疑，下一轮查）。stage3 MAE 仍是 68.051。


- round 26（承接 round 25 的 fov 不敏感）：日志确认 fov 30° / 73.48° 时
  `projection.x=2.099/0.7536`、`vp.x=1.204/0.4323`、`vp.y=-3.732/-1.3397` 确实不同，
  但截图仍逐像素相同；在 `s1_road` 的 static_cam 把 fov 52→30 也一样（MAE 0）。
  查看截图：**引擎当前帧几乎只有 HUD、屏幕空间 sky/backdrop 横条**，真正的 3D 场景
  基本不可见（s1 只剩一条绿色地形带+白横条）→ 说明 stage3 的 MAE 68 不是“场景没调
  参数”，而是引擎自己的场景渲染路径在 memory-verified gfx 下几乎是坏的。
  下一步应优先修“引擎 3D 场景为什么不出现在帧里”，而不是继续调 fov。


- round 81：`sub_4CE720` 的 HUD scale 公式落成 `hud_scales(lw,lh)`（[x=w/640, y=h/480,
  text=h/80, 106=w/(320/3), 30=h/30]）+ `hud_scale_dump_tests`：2880×2160 → 4.5/4.5/27/27/72
  与 pairfinal scalars (`hud.scale_x/y/text_scale/scale_106/scale_30`) 一致。


- round 91：`sub_432230` 的 ambient 按通道缩放 → `scene::ambient_scale_argb(color,r,g,b)`
  （<100 乘 / >100 向 255 插值，整数除 100，与反编译逐句一致）。测试：
  dump ambient 100,100,100 → identity（pairfinal scalar）；50% → 乘半；200% → 全 255。


- round 93：`sub_41C850` 时间限制 → `timing::retail_time_limit_ticks(start_tick, mode)`：
  mode 1 → start+7680（2 分钟）；pairfinal mode 0 → 0 与 dump 的 `race.limit_tick=0`
  （start_tick=512）一致。mode 2（依赖 track length/racers）尚未移植。测试
  `time_limit_dump_tests`。


- round 128：`sub_4C70A0` 的 fog 字段 clamp → `scene::retail_clamp_fog_fields(density, regions)`
  （density 0..100，regions 0..31，来自反编译 `dword_7C85F0`/`dword_7C85F4` 分支）；
  pairfinal dump (30, 4) in-range identity；测试 `fog_clamp_dump_tests`。


- round 129：同一 `sub_4C70A0` 的 fog.horizon clamp 0..1 → `retail_clamp_fog_horizon`；
  `FogColor=[r,g,b]` → `retail_fog_color(r,g,b)` → dump fog.color 0x009696C8=(150,150,200)
  identity 验证；加入 `fog_clamp_dump_tests`。


- round 130：`sub_4C70A0` ambient 0..200 clamp → `scene::retail_clamp_ambient`，dump ambient=100
  identity；加入 `fog_clamp_dump_tests`。light rho 的 x87 clamp（0..flt_5994C3，常数未读）
  暂时 unported。


- round 131：从 dump 读 `flt_5994C3` = **0.5** → `scene::retail_clamp_light_rho` 0..0.5；
  pairfinal light.rho 0.15 → identity；加入测试。`sub_4C70A0` 的 clamp 部分至此完整。


- round 138：`sub_4C9C30`（读 light.theta/rho，用 sub_546CB0/547270 的 sin/cos+矩阵算太阳方向，
  写 unk_5BA2FC..304）→ dump `light.sun_x/y/z` = (-0.58315, 0.809017, 0.073669)
  已进 memory_symbols（44 scalars）。**engine scene_lighting.sun 的 θ/ρ 公式与 dump 不符**，
  待替换（公式未逆完）。
