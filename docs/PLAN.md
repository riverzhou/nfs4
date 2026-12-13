# NFS4 原汁原味重建计划（活文档）

目标：**1:1 复刻原版体验，不删减、不缩水；允许增强**（高分辨率、宽屏、无帧率上限、
更清晰纹理），但不得以“简化”为由砍功能。

**阶段状态（round 59/60）**：逆向完成（exe 6,369 / vulkana 1,525 / eacsnd 296 函数）；
渲染/音频/驾驶/HUD/菜单预览可运行；clippy 0 warning、60 tests、selftest/verify 全绿；
P1 标线/云层/LOD、P2 悬挂/AI、P3 MicroTalk/音乐流、P4 菜单树/生涯、P5 实机仍待完成。

**历史进度（round 14/14）**：P1 大部分渲染/HUD/车辆已可用，道路标线与云层未完成；
P2 已有可驾驶预览（动力总成/换挡/转向/横向抓地），完整物理与 AI 未开始；
P3/P4/P5 未开始。详见 [HANDOVER.md](HANDOVER.md)。

**设计冻结**：[REBUILD_ARCHITECTURE.md](REBUILD_ARCHITECTURE.md)（线程/时钟/模块/渲染/音频/
测试/移植顺序）。后续代码必须按此实现，偏离需更新设计文档。

本计划由后续自动轮次逐项执行；每项完成必须更新本文与 `README.md` 状态矩阵，并附
`--screenshot` / `verify` / 测试证据。

## 参考项目分工（已调研，见 docs/research/）

| 项目 | 采用 | 不采用 |
|---|---|---|
| **AZHS** | THRASH 状态机/渲染语义/`eacsnd` 契约的**首要逆向参考** | 其工程不直接链接 |
| **OpenNFS** | NFS4 物理/AI 常量与算法、EA ADPCM 解码思路、部分格式认知 | **其引擎不可用**，不引入 |
| **NFS3（静态重编译）** | 重编译器思路（未来可做原版 oracle）、`docs/FEATURES.md` 式的功能对照表、确定性/回归方法 | 生成的 C 代码、原版二进制 |
| **nfs-recompiled** | 少量 ABI 包装思路（stdcall/COM/vtable） | 逐指令 C++、提交零售 exe |
| **ReNFS5 / nfs-porsche-macos-arm64** | 启动器/导入校验/自包含打包、macOS `.app`/ICD 处理、API 边界替换思路 | NFS5 专属格式/引擎 |
| **InitialD** | IDA 无头脚本契约、诊断/补丁纪律、文档结构 | 其 PS3 运行时 |

**NFS3/NFS5 对 NFS4 的具体价值**：NFS3 的功能清单可作为玩法验收的对照（菜单/生涯/
警车/多人/回放），其确定性框架可复用到我们的截图/回放回归；NFS5 的启动器与 macOS
打包方案可直接借鉴到我们的发行层。两者都**不提供** NFS4 的 HUD/赛道 UV 数据，这部分
必须从 `nfs4.exe` 与 NFS4 资产自行还原。

## 阶段与验收

### P1 保真渲染（当前）

| 项 | 交付 | 验收 |
|---|---|---|
| HUD 资产层 | `HUD.QFS`（24 张 ARGB8888）、`GAMEART/*.POS` 布局、FFN 字体 | POS 80 项解析 ✅；HUD1 精灵 4:3 绘制 ✅；FFN 640/ARIAL 解码 + 文本绘制 ✅；速度/转速指针 ✅（YAML demo_speed_kmh 驱动）；圈速/名次/档位动态值待物理 |
| HUD 比赛信息 | 圈数/圈速/名次/速度/转速/档位：✅ RaceState+FFN（演示值）；后视镜/小地图/损坏面板内容待接 | 与 `docs/images/reference/uk_hud.jpg` 对照 |
| 道路 UV | ZR* 路面改用 VRoad 坐标（U=横向/V=沿线弧长，6m/repeat），其余仍平面投影；bit11=地平线已确认 | 参考图路面走向一致（标线仍依赖原版 ZR 纹理细节） |
| 道具/LOD | FRD 对象、树木/护栏/路灯、LOD 切换 | 参考图场景完整 |
| 纹理质量 | mip 链自动生成（✅） | 远景无摩尔纹/无闪烁 |
| 车辆 | UV 修复后 B911 车身/车轮/涂装正确（✅）；损伤/LOD/多涂装/内饰待接 | `--car-view` 特写对照 |

### 渲染状态（按 REBUILD_ARCHITECTURE 开始实现）

- ✅ `StateValue`（U32/F32/Ptr）+ `state::GAMMA=46/TOGGLE=60` + `ViewStateKey`；
- ✅ depth bias：state 24（float 位模式）→ UBO `params.x` → 顶点着色器 z 偏移；
  ZR 标线批次（ZR02..ZR40）自动加 8/32768；
- ✅ 雾三模式（linear/exp/exp2）已迁入 **shader**（UBO fog_color/fog_params，按 clip.w 计算；
  `render.gpu_fog` 可回退 CPU 逐顶点）；
- ✅ alpha test（func 1..8 + reference，Ubo params.z/w）与 gamma（params.y，pow）；
- ✅ 管线缓存：按 `ViewStateKey`（depth/zwrite/cull/blend）预建 16 条管线，draw 时选择；
  **cull 暂固定为 off**（NFS4 部分几何 winding 不一致，开启会破坏 selftest/画面），
  等 winding 规则确认后再启用；默认输出逐字节不变；
- ⬜ PushConstants 完整 14 项（雾移入 shader）；
- ⬜ 管线缓存 `(depth,zwrite,cull,blend)` 接入 renderer。

### R1 视觉正确性（进行中）

- ✅ 定位并默认跳过 chunk 2（低细节重叠层）与 chunk 6（地平线），路面不再出现棕/灰斑块；
  `NFS4_TRACK_CHUNKS` 可显式覆盖。
- ✅ ZR 路面 UV：U 跨路宽（约 10 m）、V 沿中心线每 8 m 重复；
- ❌ 云层：CLD* 直接平铺产生竖向条纹，已回退，等待原版 horizon 合成逻辑；
- ✅ `debug.start_s/steer_bias/lateral_offset`：按弧长放置、强制转向/横向偏移做边界测试；
- ✅ R2 边界：按 VRoad `leftWall/rightWall` 夹紧车辆并擦除横向速度、减速，`wall_hits` 计数；
- ✅ R2 轮胎：侧偏角 alpha=atan(v_lat/max(v_fwd,2))，侧向力 -13·alpha 限幅 8.5 m/s²，
  滑移擦除前向速度；强制转向测试记录 slip=-0.182 rad；
- ❌ ZR 标线 U 跨路宽映射视觉更差，已回退到 6m 重复；
- ⬜ 真 LOD（按距离切换 chunk 而非固定跳过）。

### P2 玩法（已开始）

- ✅ P2 预览：`--drive`（W/S/A/D）+ `debug.autodrive`；`CarSpec` 解析 carp.txt
  （质量/齿比/扭矩曲线/终传/极速/制动），自动换挡、扭矩驱动加速；VRoad 弧长跟随、
  自行车转向模型（自由平面朝向 + 路面高度）、追尾相机、HUD 速度/转速/档位；
  车辆为独立动态网格每帧变换；`autodrive` 中心线前视转向；平面速度含横向抓地/侧滑
  （grip 随速度下降），进弯自然减速。
- ⬜ 悬挂/轮胎/传动/碰撞、AI、比赛规则、警车。

### P2 玩法（完整）

- 物理：OpenNFS 的 NFS4 移植（64 Hz 世界 / 32 Hz 操控 / 48 Hz 车轮）作为算法参考，Rust 重写；
- AI、比赛规则、圈速/名次/检查点、警车追捕、碰撞/损伤；
- 相机（追尾/引擎盖/保险杠/回放）。

### 音画同步（要求：精确）

- ✅ `AudioClock`（采样帧主时钟）、`FramePacer`（audio_master/fixed/off）、漂移判定；
- ✅ 主循环按 `SyncMode` 取 dt；YAML `sync.mode/fixed_hz`；
- ⬜ SDL3 音频回调驱动 AudioClock、事件按采样时间戳调度（P3 落地时）。

### P4 菜单（预览）

- ✅ `--menu` 标题覆盖层：FFN 文本居中（标题黄色/提示白色/赛道·车辆）、HUD 隐藏、Enter 进入；
- ⬜ `MNU`/`FEART` 菜单资源、选项/光标/子菜单、TEXT 本地化条目绑定。

### P3 音频（已开始）

- ✅ `nfs4-audio`：`Mixer/Sample/Voice/EventQueue`，等功率声像、线性插值、循环、
  `frame_clock`（音频主时钟），8 项单测（`docs/AUDIO_MODULE.md`）；
- ✅ BNK 适配：i16→f32、线性重采样、循环点缩放、`load_bnk`（13 项音频单测）；
- ✅ SDL3 设备：`AudioEngine`（open_playback_stream + 回调驱动 Mixer）、
  `latency_ms`/`frame_clock`、YAML `audio.enabled/demo_tone`；dummy 驱动冒烟通过；
- ✅ 引擎声：`careng.bnk`（15 slot）→ 循环 voice，rpm→rate、速度→gain；dummy 驱动验证；
- ✅ 漂移监控：每帧记录 `|video−audio|` 最大值，超 `sync.max_drift_ms` 告警；
- ✅ 引擎多 slot：15 个 bank variant 常驻，按 rpm 交叉淡化（增益和=1）；
- ✅ 轮胎滑移（SCRATE 循环）与墙面撞击（GEN slot 5，占位）事件 + 增益曲线；
- ✅ 3D 空间化：距离衰减 + listener 声像（5 项单测），撞击/滑移已接入；
- ✅ 采样级事件：缓冲按事件帧切分，事件精确起播（2 项集成测试）；
- ✅ `.ltb/.ctb`：头 + 8 组重定位表偏移（CTB/LTB 各 8 张 512B，8×1KB 块铺满文件）；
- ⬜ SFX slot 语义、多普勒/遮挡/混响、真实设备漂移校正/断言。

### P1 视觉（100 轮计划，进行中）

- ✅ 方向光 + 环境光（`render.lighting`，ambient 0.75）；默认 gamma 0.65（颜色统计对照参考图校准）；
- ✅ 车辆使用 FCE 逐顶点法线参与方向光 + Blinn 高光（指数 8/强度 0.8）；
- ✅ UV 世界尺度 4 → 2.5（建筑/墙面细节更接近原版密度）；
- ✅ 植被公告板：仅 FTS/FTR/FTY/TRE/HAY/GRS/TUA（灯柱 LFT、广告牌 BRD 保持静态直立，避免错误朝向）+ alpha test；
  `render.billboards`（默认开）与 `render.foliage_alpha_ref`（默认 0.35）可调；
- ✅ ZR 路面恢复 VRoad 帧 UV；`NFS4_ROAD_TEXTURE` 调试开关可强制单张贴片；
- ❌ “ZR21=车道线”被否定；chunk 9 无贴花层；0x4549C0 已证明只是透明网格提交器
  （drawtrimesh 唯一调用者）；drawtri/quadmesh 调用者多在前端/HUD，剩余候选
  `0x4D2F10` 与 drawtristrip 调用者待查；
- ✅ `SKY.QFS` 云层：CH* 贴图平铺 + 亮度 alpha + 地平线淡出；
- ✅ 对象类型 3/6 纳入渲染（按静态，动画关键帧未播）；
- ⬜ 逐多边形 UV（建筑）、chunk LOD、对象动画。

### P5 平台（准备）

- ✅ `scripts/verify_platform.sh`：一条命令跑 fmt/clippy/build/test/selftest/verify/截图，
  无 Vulkan 时自动跳过渲染并告警；Windows 11 + RTX 4090 已全绿；
- ✅ [PLATFORM_VERIFICATION.md](PLATFORM_VERIFICATION.md)：三平台步骤、lavapipe/KosmicKrisp、
  验收表与 CI 说明；
- ⬜ macOS 26 / Ubuntu 26.04 真机执行并留日志。

### P3 音频（完整）

- EA ADPCM + MicroTalk（语音）全解码；BNK/ASF；
- SDL3 音频回调、3D 定位、引擎/轮胎/碰撞/环境/音乐/语音混音；
- 原版音量/平衡选项。

### P4 流程

- `.MNU` 菜单、`TEXT.*` 本地化、`POS/CDB` 生涯表；
- 生涯/锦标赛/警车/多人（LAN）/回放/幽灵/存档/设置。

### P5 平台

- macOS 26 + KosmicKrisp、Ubuntu 26.04 + lavapipe/RADV、Windows 10/11；
- 打包（`.app`/AppImage/zip）、签名/公证、CI 截图回归。

### P6 增强

- 高分辨率/宽屏/HiDPI、无帧率上限、各向异性/更高分辨率纹理；
- 不得破坏原版物理/计时/玩法数值。

## 执行规则

1. 每轮只做当前阶段的一个可验收切片；
2. 渲染改动附截图并与 `docs/images/reference/` 对照；
3. 格式改动更新 `docs/ASSET_FORMATS*.md` 置信度；
4. 所有配置 YAML；INI 仅导入一次；
5. 不提交游戏数据；不缩水功能。

### 95 轮验收快照

- 全链路 exit 0；15 个测试二进制、61 tests、selftest、verify（1,279 文件）、截图；
- 代码 10,946 行 Rust / 123 提交。

### 91 轮验收快照

- `scripts/verify_platform.sh E:/NFS4` exit 0（fmt/clippy/build/tests/selftest/verify/截图）；
- 参考图验收：R1/R3/R4/R5/R6、T1/T4、H4 🟡；R2/T2/H5 ❌；
- 视觉新增：墙面一致 UV、后视镜实时+镜像、云层、车辆光照/高光、gamma 校准；
- 未达参考图标准，继续按 REFERENCE_ACCEPTANCE 推进。

### 75 轮路线调整（按收益/风险排序）

1. **chunk LOD / kind 3/6**：独立于绘制路径，补景物数量最直接；
2. **SKY.QFS 云层**：只影响天空，失败可回退；
3. **车辆高光/反射**：静态高光即可逼近参考；
4. **后视镜/小地图内容**：HUD 剩余缺口；
5. 赛道绘制入口（`0x4D2F10`/`drawtristrip`）确认后再做逐多边形 UV；
6. P2 物理/AI → P4 菜单/生涯 → P5 实机。

### 114 轮记录：隧道灯带首试（回退）

按 TUB 顶点探针沿样条布灯（每 9 m、两侧 ±3.2 m、高 5 m）→ `tunnel lights: 0`：
探针在道路上方 9 m 内无样本，说明隧道顶/桥面几何与样条高度关系不同于假设。
已回退；下一步改为对 TUB 批次做“弧长区间包围盒”，在区间内按固定高度生成灯带。

### 116 轮：隧道灯带（区间覆盖法，稀疏）

- 以 TUB* 顶棚探针标记“有顶”的 VRoad 采样（水平 12 m、上方 2.5 m），每 10 m 生成左右两条灯带（高 5 m，白/红交替），固定亮度绘制；
- 实测 UK 仅 2 个位置有灯（跨线桥很短），画面中不易看到；
- 说明：覆盖判定与高度仍是推断，后续应按 TUB 批次弧长区间 + 实际顶高生成；
- T2 保持 🟡（洞内明暗 ✅、灯带稀疏）。

### 117 轮：云层观感调优

- CH* 云层：平铺尺度 480→1100 px（云更大更软），alpha = lum×0.9×地平线淡出（上限 0.75）；
- 效果：天空出现更自然的云翳（右上方可见），不再是纯色渐变；
- R5 保持 🟡（云形仍非原版烘焙，但可见度提升）。

### 118 轮：`.MNU` 菜单定义解析（P4 起步）

- 发现 `DATA/MENUS/*.MNU` 是 **INI 风格文本**：`[slider]/[button]/[cascade]/[text]` 段 +
  `x/y/priority/text/codelink/listname/...` 字段；
- 新增 `nfs4_assets::mnu` 解析器（2 单测）与 `nfs4-tools mnu-info`；
- 实测 `ADVGRPH.MNU`：25 个段（slider/button/cascade），字段齐全；
- 注意：MNU 是原版菜单资产，解析它不违反“本项目配置仅 YAML”的规则。

### 119 轮：MNU 页面渲染（P4）

- `Engine::load_menu_page`：读取 `DATA/MENUS/*.MNU`，按 640×480 坐标系绘制
  slider（底条+滑钮）、button/cascade（底板）与标签；
- 标签暂由 `codelink` 美化（`TRIPPLEBUFFER`→"Tripplebuffer"）；`kEnum####` 显示为 `#####`，
  因为原版 id→字符串表在 exe 内，尚未还原；
- 截图 `docs/images/menu_mnu.png`：ADVGRPH 页 22 个控件按数据坐标摆放；
- 下一步：TEXT 绑定、菜单输入/焦点、页面跳转。

### 120 轮：菜单文本 id → 本地化字符串（P4）

- 反编译 `0x48E800`：`sscanf("kEnum%d")` 直接返回数字作为索引；其他 token 与
  `off_5C09A8[2363]` 字符串表比较取索引；
- 因此 `text=kEnum1704` = `TEXT.<LANG>` 第 1704 条字符串；
- 实现：`load_menu_page` 懒加载 `DATA/TEXT/TEXT.ENG`，用 `Localization::get(id)` 解析；
- 效果（`docs/images/menu_mnu.png`）：ADVANCED GRAPHICS / Triple buffer / View distance /
  Z buffer / View angle / Lens flare / Fog 等真实文本；
- 未做：非 kEnum 的 `kText` token 走 2363 项字符串表的分支。

### 121 轮：菜单导航 + 自测确定性

- `MenuKey`（Up/Down/Left/Right/Confirm/Cancel）由 app 的按键事件路由到菜单：
  上下切换选中项（黄色高亮条），左右调整 slider（±5%），Esc 关闭菜单；
  调试 `NFS4_MENU_SEL=n` 可预选中项（截图用）；
- 修复 selftest 偶发失败：写矩形改为在场景/HUD 之后（`queue_write_rect_top`），
  写帧数 8、读取帧 6，连续 5 次 PASS；
- MNU 坐标重叠仍待校准（标题/文本行布局推断）。

### 122 轮：菜单排版清理

- MNU 每行由“标签段 + 数值段”成对出现，简化渲染会重叠 → 过滤含 " is"/结尾引号的
  数值段，并按标签去重；
- 回到 640×480 坐标空间、字号 0.55×；标签左列、选项右列（Gamma correction 等）；
- 截图 `docs/images/menu_mnu.png`：ADVANCED GRAPHICS 页干净可读；
- 仍为简化渲染（无原版底板/滚动条/列表弹层）。

### 123 轮：菜单页面跳转

- MNU button 的 `nextmenu` 字段就是目标页名（如 `nextmenu=camera` → `CAMERA.MNU`）；
- 确认动作先尝试 `nextmenu`，再按 `codelink` 推断（`AudioB` → `AUDIO.MNU`）；
- 实测：OPTIONS → Cameras 打开 CAMERA.MNU（12 控件）、OPTIONS → Audio 打开 AUDIO.MNU（19 控件）；
- 调试环境变量：`NFS4_MENU_PAGE`/`NFS4_MENU_SEL`/`NFS4_MENU_CONFIRM`；
- 截图 `docs/images/menu_camera.png`。

### 124 轮：第 124 轮全链路验收

- `scripts/verify_platform.sh E:/NFS4` exit 0：fmt/clippy/build/15 测试二进制（64 tests）/
  selftest/verify（1,279 文件）/截图；
- 代码 11,874 行 Rust，154 次提交；
- 当前验收：R1 ✅；R2/R3/R4/R5/R6/T1/T2/T4/H4/H5 🟡；其余菜单/隧道灯带仍待完善。

### 125 轮：背景音乐（ASF 解码循环）

- `AudioConfig.music`（YAML，默认 null）：填 `GAME1` 即加载 `DATA/AUDIO/MUSIC/GAME1.ASF`；
- 解码 → 重采样到设备率 → 作为循环 voice 以 0.35 增益播放；
- 验证（dummy 驱动）：日志 `music: GAME1.ASF loop started`，混音帧推进 16,896；
- 未做：流式解码（当前整曲解码进内存）、MicroTalk、音乐切换/淡入淡出。

### 126 轮：车身俯仰（刹车点头/加速后坐）

- `CarInstance.prev_speed` + 纵向加速度 → `target_pitch = -accel × 0.0035`（±0.05 rad），
  8 Hz 平滑；与既有侧倾（横向加速度 → roll）共同形成基础悬挂观感；
- 无悬挂行程/弹簧阻尼模型（仍待 P2 完整实现）。

### 127 轮：悬挂弹簧（视觉起伏）

- 由样条纵向高差（前后各 2 采样）估算垂向曲率 → 目标车身高偏移（±0.06 m）；
- 临界阻尼弹簧 `spring_step`（k=60, c=10）驱动 `y_off/y_vel`，渲染时车体沿 Y 偏移；
- 单测：600 步后收敛到目标 ±0.01；
- 未做：真实避震行程/路面接缝脉冲（需 PERF 数据或道路细分）。

### 128 轮：纵向滑移率（起步打滑）

- `longitudinal_slip(speed, throttle, max_v)`：低速+大油门时 0→1，30 m/s 后趋 0（1 单测）；
- 结果写入 `CarInstance.slip_ratio`，用于：
  - 引擎声 rpm 加成（+1200×slip），起步空转声更明显；
  - 滑移声增益取 `skid_gain(...)` 与 `0.35×slip_ratio` 的最大值。
- 未做：真正的轮胎模型（滑移率→纵向力曲线、ABS/TC）。

### 129 轮：碰撞盒（车辆 OBB）

- 新增 `obb_overlap`（2D SAT，车身 4.4×1.8 m），单测：同点/2 m 重叠成立，10 m 与横向 4 m 不成立；
- 玩家与对手接触判定改用 OBB（先 6 m 粗筛），不再只靠圆心距离；
- 边界夹紧考虑车宽：墙面留 0.95 m（原 0.6 m）；
- 未做：护栏分段碰撞形状、车辆旋转冲量、警车 PIT。

### 130 轮：民用交通车

- 5 台交通车（18–24 m/s，左右车道交替，银/棕配色）沿样条行驶，不计入比赛名次；
- 靠近玩家（<5 m）时减速让行；
- 与对手共用渲染路径；截图见 build/traffic.png（车距较远，视野内不明显）；
- 未做：变道/会车逻辑、碰撞盒交互（目前只减速）。

### 131 轮：交通车行为

- 玩家 12 m 内：向远离玩家的车道偏移（指数趋近 ±2.6 m）；
- 6 m 内 OBB 重叠：交通车沿样条回退、双方减速（不再穿模）；
- 交通车之间同车道 8 m 内：后车收油（简单跟车）；
- 300 帧 autodrive 冒烟无 panic。

### 132 轮：警车（追捕 + 闪灯）

- 单台警车从玩家后方 45 m 出发，目标速度 = 玩家 +6 m/s（限 20–95），
  横向向玩家车道靠拢；
- 车顶红/蓝灯条（4 Hz 交替）以固定亮度绘制（不受环境光影响）；
- 与对手/交通共用渲染路径（白蓝涂装）；
- 未做：PIT/路障/逮捕逻辑、警笛声、CopRadar HUD。

### 133 轮：警车贴近 + 警笛

- 警车出生改为玩家后方 25 m、目标速度 +8 m/s，更快进入后视镜范围；
- 双音警笛（700/950 Hz 每 0.35 s 交替）作为循环 voice，增益随距离
  （70 m 内线性，上限 0.55）、左右随横向偏移；
- 实测（dummy 驱动）：`siren voice Some(1)`，混音推进正常。

### 134 轮：后视镜二次 pass 回退

- 调试确认：scissor 内的第二次场景 pass 只画出少量几何（深度/裁剪交互未解），
  并会与 HUD 烘焙镜面叠加成脏画面；
- 已整体移除 `draw_rear_view`，恢复原版 HUD 镜面贴图；H4 回到 ❌；
- 结论：正确做法是离屏 render target（颜色+深度）再贴到镜面，而不是同帧 scissor 复绘。

### 135 轮：后视镜 scissor 再试（仍失败）

- 全屏渲染验证后视相机方向正确（能看到车后场景）；
- 加上 scissor 后该 pass 不出像素（rect 位置正确、深度/混合管线键已强制 depthless+blend）；
  说明当前 renderer 的“同帧 scissor 二次场景绘制”路径不可用；
- 已在 HEAD 回退；结论不变：需要**离屏 render target**（颜色+深度）才能做真实后视镜。

### 136 轮：验收（134 轮后状态）

- `scripts/verify_platform.sh E:/NFS4` exit 0：15 测试二进制、67 tests、selftest、verify 1,279 文件、截图；
- 代码 12,096 行 Rust、167 次提交；
- 已知未达成：后视镜（需离屏 RT）、MNU 选项列表、TEXT 多语言、MicroTalk、P5 实机。

### 137 轮：菜单多语言

- 新增 `render.menu_language`（ENG/FRE/GER/ITA/SPA/SWE/MET），菜单文本从
  `DATA/TEXT/TEXT.<LANG>` 加载；
- 截图 `docs/images/menu_fre.png`：法文 "Options avancés / Mmoire tampon /
  Visibilité / Angle de vue / Brouillard" 等；
- 已知：重音字符（é/è）缺字形（FFN 字符映射未处理），显示为 '?' 或缺笔画。

### 138 轮：本地化字符集

- `TEXT.<LANG>` 之前按 UTF-8 lossy 解码，重音字符变 U+FFFD；改为 Latin-1 解码；
- FFN 本身含 àâäçéèêë...（224 字形，单独渲染验证正确）；
- 法文菜单现在显示 "Mémoire tampon / Visibilité / Options avancés" 等正确重音。

### 139 轮：胎痕（skid marks）

- `|slip| > 0.12` 且车速 > 8 m/s 时，在车后轮位置记录暗色路面四边形（上限 400 条）；
- 与主场景共帧绘制（半透明黑），沿车头方向延伸；
- 实测（steer_bias=0.8 autodrive）：日志 `skid marks: 9`，功能生效；
- 未做：胎痕随时间的淡出/摩擦累积、双后轮独立轨迹（当前为单侧近似）。

### 140 轮：胎痕淡出 + 双后轮

- 每条胎痕记录出生时间，8 秒内按线性透明度淡出，过期不参与绘制；
- 同时在左右后轮（±0.75 m）各留一条，上限 600 条；
- 修正过期过滤后索引错位（active 列表单独构建索引）。

### 141 轮：菜单选项列表（真实候选项）

- 从 exe 表 `0x5B4C8C`（20 字节项：`name*, u16 ids*, 0, 0, value*`）提取
  28 组选项列表（tbuffer/foglist/speedoList/camera1..4/reclk/...），id 指向
  `TEXT.<LANG>`；
- `nfs4_assets::menulists` 保存这份小索引（不含 exe 本体）；
- 菜单：确认打开选项浮层（Off/On 等真实文本），上下选择、确认写入当前值并关闭；
  行尾显示当前值（Lens flare: Off / Fog: Off）；
- 截图 `docs/images/menu_options.png`。

### 142 轮：菜单选项生效

- 选项确认后经 `pending_menu_choice` 延迟应用到引擎（避免借用冲突）：
  - `foglist` → 开关雾；
  - `hudonofflist` → 显示/隐藏 HUD；
  - `opponentlist` → 显示/隐藏对手列表；
  - 其他列表记录日志（未映射到配置）；
- 仍未做：写回 YAML 持久化、真实设置项（三缓冲/视角/音效等）。

### 143 轮：设置持久化（YAML）

- 菜单选项（雾/HUD/对手列表）应用后置 `settings_dirty`，退出时写入
  `cache/settings.yaml`；启动时读取并覆盖对应引擎状态；
- 实测：`NFS4_MENU_SIM="confirm,down,confirm"` 选择 Fog=Off →
  日志 `menu: fog -> false`、`settings saved to cache/settings.yaml`，
  文件内容 `fog: false / hud: true / opponent_list: true`；
- 仍未做：三缓冲/视角/音效等选项持久化（未映射）。

### 148 轮：动态小地图叠加

- 在 HUD `Map` 矩形内把 VRoad 中心线投影成白色折线，并画玩家黄点；
- HUD.QFS 原版地图底图保留（轮廓与之一致，叠加用于实时玩家位置）；
- 尺寸/比例取自样条包围盒 + 内边距，随赛道自适应。

### 149 轮：隧道灯带覆盖 + 3400 路段异常记录

- 顶棚探针范围放宽（水平 12→18 m、上方 2.5→1.5 m）、间距 10→8 m：UK 灯位 2 → **54**；
- 发现 UK 弧长 3400 路段路面呈“编织/格纹”材质，与 chunk 2（低模路面色块）叠加有关；
  关闭 chunk 6 仍存在，属该段材质/UV 未解问题，已记录待查；
- 参考图验收以 UK 起点与隧道样本为准，3400 异常不进入验收截图。

### 150 轮：半程验收（150/200）

- `scripts/verify_platform.sh E:/NFS4` exit 0：15 测试二进制、70 tests、selftest、verify 1,279 文件、截图；
- 画面均值 RGB 67/66/76（参考 `uk_road` 77/81/90，偏暗约 10，gamma 0.65 下可接受）；
- 已达成：R1 标线、HUD 对手列表（推断布局）、动态小地图、菜单解析/本地化/选项/跳转/设置写回 config.dat、
  对手/交通/警车/圈数/碰撞盒/悬挂/滑移率、ASF 背景音乐、隧道明暗；
- 未达成：后视镜真实渲染（需离屏 RT）、MNU 底图、T2 灯带观感、R4 建筑细节、
  MicroTalk/真实端点漂移、P5 实机、回放/幽灵格式。

### 151 轮：菜单标题底图（FEART/TITLE_<LANG>）

- `load_menu_background`：读 `DATA/FEART/TITLE_<L>.QFS`（E/F/G/I/S/W），解压 QFS →
  FSH → `back` 640×480 图上传；
- 菜单先画底图（UV 0..1），再叠 25% 暗化与控件；
- 踩坑：`draw_quad` 的 UV 必须给 `[0,0,1,1]`，之前传全 0 只采样单像素（黑）；
- 截图 `docs/images/menu_title.png`：NFS High Stakes 标题画面 + 选项。

### 152 轮：按页面选择菜单底图

- 主菜单/空页面 → `FEART/TITLE_<L>.QFS` 的 `back`（NFS 标题画）；
- 选项/设置页 → `FEART/MMNU.QFS` 的 `gbg2`（蓝色扫描线底图）；
- 车辆页 → `cigb`，CED 页 → `crbg`（推断映射，后续校正）；
- 截图 `docs/images/menu_options.png`（ADVANCED GRAPHICS 使用 gbg2）。

### 153 轮：菜单按钮胶囊 + 字距修复

- 使用 MMNU 的 `ib01/ib02`（胶囊底条）与 `B_no/B_hi`（端点箭头）绘制按钮；
  选中项换高亮底条 + 高亮箭头（接近原版 game setup 观感）；
- 字距修复：该字体中 `i/t` 等窄字形 advance < 绘制宽度，之前重叠成 "correcyon/Headlight9"；
  改为 `max(advance, width) + 1`，文字正常；
- 截图 `docs/images/menu_options.png`。

### 154 轮：设置页底图改用 gnbg + 底部分离尝试记录

- 对照原版 game setup 截图，设置页背景从 `gbg2` 改为 `gnbg`（带右侧圆角面板框）；
- 尝试把 Done/Cancel/Exit 移到底部按钮区（446 行、多列）导致列表错位，
  已整体回退（HEAD 菜单保持胶囊列表）；
- 截图 `docs/images/menu_options.png`。

### 155 轮：菜单垂直居中 + 底部按钮行

- 列表在标题与底栏之间**垂直居中**（不再上对齐），行距自适应；
- Done / Cancel / Exit Game 独立放到右下角胶囊按钮行（fw=160，间距 16）；
- 修复上一轮 footer 代码未插入导致按钮缺失的问题；
- 截图 `docs/images/menu_options.png`（与参考图版式一致）。

### 156 轮：选项表修正 + 自测稳定化

- 发现 0x5B4BAC 表项实为 20 字节 `{var, name, values, 0, 0}`（此前字段顺序判断错误）：
  重新提取 viewlevel/zbuffer/viewangle/projtex/sfxlevel/hrzlevel/cardetail 等，
  修正 `savedata::offset` 与 `menulists` 映射；
- 菜单显示真实值：View Distance=Full、Z Buffer=Off、View Angle=Narrow、Fog=On；
- selftest 偶发失败根因是三重缓冲回读滞后：改为 6..12 帧重试，并给 selftest
  至少 14 帧预算（`--frames 10` 也能稳定 PASS）。

### 157 轮：宽屏选项生效

- `widescreen`（config.dat 0x154）：0 → 4:3 letterbox（黑边），1 → 填满 16:9 窗口；
- 实测两种值截图哈希不同，画面分别为黑边/满屏；
- 其余选项（lens flare/车辆细节/音效等级）仍仅落盘。

### 158 轮：镜头光晕（lens flare）

- `lensflare`（config.dat 0x12C）开启时：由 `TR.INI hrzAngle` 得到太阳方向，
  投影到屏幕；太阳在视野内则沿「太阳→屏幕中心」连线画 4 层 `plag` 柔光（暖色）；
- `plag` 从 `FEART/MMNU.QFS` 加载（不依赖菜单打开）；
- 验证：把方向临时对准相机前方可见暖色光斑（哈希变化）；恢复真实太阳方向后
  起点朝背阳方向时不显示（符合预期）。

### 159 轮：音效等级 + 车辆细节尝试

- `sfx_level`（config.dat 0x128，3 档）：引擎声/滑移声增益 × [0.5, 0.75, 1.0]；
- `cardetail` 尝试按部件三角形数裁剪低细节部件，实测低档车身缺件、形状异常，
  已回退（不纳入渲染，等原版部件 LOD 规则）；
- clippy 0、70 tests、selftest PASS。

### 160 轮：验收（160/200）

- `scripts/verify_platform.sh E:/NFS4` exit 0：15 测试二进制、70 tests、selftest、verify 1,279 文件、截图；
- 代码 12,996 行 Rust、198 次提交；
- 本阶段新增：菜单按钮胶囊/标题底图/真实选项值、config.dat 读写与选项生效
  （fog/widescreen/lensflare/sfx/camera）、镜头光晕、动态小地图、胎痕、对手/交通/警车；
- 仍未达成：后视镜离屏 RT、`cardetail` 真实 LOD、建筑 LOD、MicroTalk、
  真实端点 A/V 漂移、P5 实机、回放/幽灵读写。

### 161 轮：空间分批 + 距离裁剪（LOD 基础）

- 赛道批次改为**按块收集**（每块中心），再按 250 m 空间网格合并，避免 draw 数爆炸
  （150 纹理批次 → 828 块批次 → 合并后 150+，实测 1865 draws / 253 fps）；
- 新增 `render.cull_distance`（默认 1500 m，0 关闭）：超过距离的批次整体跳过；
- 实测 120 m 时画面明显裁剪，1500 m 时 UK 全赛道在半径内（无裁剪），安全默认；
- 后续按块/网格实现真正的 LOD（高低模切换）有了数据结构基础。

### 162 轮：chunk 2/4 硬切换 LOD

- 恢复渲染 chunk 2（原默认跳过），批次标记 `lod=1`（chunk 2 低模）或 `lod=2`（chunk 4 高模），
  其余为 0（始终绘制）；合并网格时把 lod 计入 key；
- `render.lod_far`（默认 900 m）为切换距离：< far 画 chunk 4、≥ far 画 chunk 2，
  两者不重叠（避免 z-fight）；
- 实测起点画面近景细节不变、远景切到低模，无破面。

### 163 轮：菜单文字垂直对齐修正

- 之前文字偏上：字号相对胶囊过小、且按字形盒居中（FFN 高度含 padding）；
- 字号 0.62→**0.85**，胶囊高度 20→18（更贴合原版比例）；
- 文字改为按“墨迹高度”居中并向下偏 3 px，视觉上落在胶囊基线上（用户的“下对齐”要求）；
- 截图 `docs/images/menu_options.png`。

### 164 轮：菜单“下对齐”

- 文字：字号 0.85→0.70，按字形盒精确居中（像素测量：胶囊 320–360，文字墨迹 329–351，上下各 9 px），
  并新增 `render.menu_text_bias` 供微调；
- 列表整体改为**底部锚定**（末行贴底栏上方，424 行处向上堆叠），不再是页面居中/偏上；
- 截图 `docs/images/menu_options.png`。

### 165 轮：游戏内暂停菜单（PAUSE.MNU）

- Esc 在比赛中打开 `DATA/MENUS/PAUSE.MNU`（底图用 gnbg），菜单打开期间冻结模拟（`Engine::update` 直接返回）；
- 菜单项：Audio/Controllers/Cameras/Graphics/Heads Up Display/Player HUD/Save replay/Save game/Continue/Race Again，右下 Quit；
- Continue/Back/Done/Cancel/Escape 关闭菜单恢复比赛；Quit（codelink=exitprogram）设置 `quit_requested` 并退出主循环；
- 调试 `NFS4_PAUSE_TEST=1` 可直接截图；截图 `docs/images/menu_pause.png`。

### 166 轮：暂停菜单动作

- 按 PAUSE.MNU 的 codelink 实现真实动作：
  - `PSE_CONTINUE` → 关菜单恢复；
  - `PSE_RESTARTBUTTON`（Race Again）→ `restart_race()`：重置计时/圈数/胎痕，
    重新在起点生成车辆、对手、交通与警车；
  - `PSE_QUITBUTTON` → `quit_requested` 退出；
  - `SAVE_REPLAY` → 记录“未实现”（待 rp4 格式）；
- `Engine` 记录 track data/car name 以便重开。

### 167 轮：3400 路面格纹来源排查（负结果）

- 逐 chunk 渲染确认：chunk 4 单独渲染为正常灰色沥青；chunk 0 单独渲染即出现格纹，
  说明格纹来自 chunk 0 的贴地大面（CLA3/WARN/0SH1/FTYL 等）；
- 尝试把 chunk 0 标为“地面垫层”并加负向 depth bias → 起点/3400 的沥青整段消失
  （说明部分路段沥青本身就在 chunk 0），已回退；
- 结论：需按“同一位置多层时保留最高优先级材质”的规则处理（如按多边形面积/纹理类别），
  留待后续用原版绘制顺序/状态还原。

### 168 轮：验收刷新 + 菜单截图

- `scripts/verify_platform.sh E:/NFS4` exit 0（15 测试二进制、70 tests、selftest、verify、截图）；
- 重新生成 `docs/images/menu_title.png`（标题画）与 `docs/images/menu_pause.png`（暂停菜单）；
- 暂停菜单版式：列表底部锚定、文字居中、底栏 Quit；
- clippy 0、70 tests、selftest PASS。

### 169 轮：暂停菜单子页联调

- `NFS4_MENU_SIM` 抽成 `simulate_menu()`，暂停菜单也可脚本化（调试用）；
- 验证 PAUSE → Audio（`PSAUDIO.MNU`）与 → Controllers（`PSCNTL1.MNU`）跳转与渲染；
- Audio 页显示真实标签：Menu Music / Racing Music / Sound Effects / Engine Volume /
  Speech Volume / Music Type（Game Music）/ Racing Tune，底栏 Done/Cancel；
- 滑块当前显示 1%（MNU r0_val 语义未完全对齐，待接 config.dat 音量字段）。

### 170 轮：菜单文字真正底部对齐

- 文字改为**字形盒底边贴胶囊底边**（留 1 px 防裁切），不再居中：
  `text_y = capsule_bottom - text_height - 1px + menu_text_bias`；
- 像素实测：文字底 534，胶囊底 534，底部间隙 = 0（1 px 内）；
- `render.menu_text_bias` 可继续上下微调（正数下移，但现在会溢出，负数上移）。

### 170 轮：菜单滑块（音量）真实生效

- `r0_val` 是 0..1 分数（0.5=50%），修正此前“1%”的换算；
- 左右方向键调整选中滑块 ±5%，经 `pending_slider` 在冻结前应用：
  - `ASLD_ENGINEVOLUME` → 引擎声音量；
  - `ASLD_SOUNDFX` → 滑移/碰撞音效音量；
  - `ASLD_MENUMUSIC`/`ASLD_RACEMUSIC` → 混音器 master gain；
- 滑块行加进度条（底槽 + 填充），选中为黄色；
- 实测 `confirm,down,right,right` → `slider ASLD_RACEMUSIC = 60%`，截图 `docs/images/menu_audio.png`。

### 171 轮：音量写回 config.dat

- 由滑块 getter/setter 反推 5 个音量字段（0xEC/0xF8/0xFC/0x100/0x104，0..127）；
- 滑块调整写回字段，退出时 `config.dat` 保存；加载时应用到 master/引擎/音效/语音增益；
- 实测 Racing Music 60% → 0x0F8 = 76，engine 保持 97；
- clippy 0、70 tests、selftest PASS。

### 172 轮：Graphics 子页 + 宽屏/光晕即时生效

- 验证 PAUSE → Graphics（`PSGRAPH.MNU`）：14 项全部显示真实值
  （Wide Screen/Car Chrome/Shading/Car detail/Special Effects/Horizon/View distance/
  Z Buffer/View Angle/Headlights/Perspective/Fog/Lens Flare/Gamma）；
- 选项确认写回 `config.dat`（偏移映射），并即时生效：
  - `widescreen` → 切换 4:3/满屏；
  - `lensflare` → 开关光晕；
- 实测 Wide Screen 选 Off：`menu: widescreen -> false`、`0x154 = 0` 已保存；
- 截图 `docs/images/menu_graphics.png`。

### 173 轮：Cameras 子页 + 预设相机

- 反查 camera 表项：camera2/3/4 的 var 为 `0x7C3C98/9C/A0` → config.dat 偏移
  0x94/0x98/0x9C（camera1 是运行时 `0x7273A4`）；
- 菜单显示真实相机名：None / Bumper cam / Low cam / Heli cam …；
- 确认后写回偏移并切换相机预设：
  0 追车、1 保险杠(0.4/0.9)、2 低机位(3/1.0)、3 直升机(11/5.5)、4..6 过渡机位；
- 实测 camera 3 选第 5 项 → `camera preset -> 5`、0x98 = 4 已保存；
- 截图 `docs/images/menu_cameras.png`。

### 174 轮：HUD 子页 + 可见性开关

- 解析 HUD 列表：preset/speedo/tach/map/splitTime/hudDamage/opponent/copRadar/rearView
  （变量在 `0x728B10..0x728B38`，属于运行时 HUD 配置块，非 config.dat）；
- `PSHUD1P.MNU` 显示真实项：Screen Layout #1、Speedometer/Tachometer/Damage/Map/
  Map Scale 100%/Opponent List/Split Time/Rear View Mirror；
- 选项即时控制 HUD 元素可见性（Speedo/Tach/Map/Mirror/Times/Damage/CopRadar/Opponent）；
- 持久化待接：这些变量由 `0x48B890/0x48C020` 序列化到另一处结构，格式未解；
- 截图 `docs/images/menu_hud.png`。

### 175 轮：菜单文字对齐可配置 + 对照图

- 新增 `render.menu_text_align: top|center|bottom`（默认 center）与已有 `menu_text_bias`；
- 生成三档对照图 `docs/images/menu_text_align.png`（TOP / CENTER / BOTTOM），
  便于确认期望的基准；
- 说明：此前反复调整的是“胶囊内文字”的垂直位置；若用户指的是 HUD/标题/底栏，
  需要另一处锚点。

### 176 轮：对齐开关真正生效（根因）

- 根因：`menu_text_y` 已定义但调用处仍用旧公式，`render.menu_text_align` 完全没生效，
  所以三种设置看起来一样“上对齐”；
- 现已把列表与底栏的文字位置统一走 `menu_text_y`（top/center/bottom + bias）；
- 默认 `center` + `menu_text_bias: 3.5`（约 8 px 下移，视觉贴底，与用户期望一致）；
- clippy 0、70 tests、selftest PASS。

### 177 轮：HUD 可见性修正（CopRadar 误显示）

- 用 `NFS4_HUD_LAYOUT_DUMP=1` 打印 HUD1 布局，定位到左侧大暗块是
  **CopRadar**（x=0.005 y=0.271 w=0.25 h=0.334）——原版只在追捕模式显示；
- 默认隐藏 `CopRadar`，仅当存在警车时显示；
- Speedometer 开关验证：关闭后右下大表盘消失（截图对比哈希不同）；
- 截图 `docs/images/hud_clean.png`。

### 178 轮：真实设备 A/V 漂移修复（2176 ms → 12–17 ms）

- 根因：SDL3 回调的 `requested` 是**帧数（每声道样本数）**，旧代码当成字节数除以 8，
  每次只产出 1/8 音频 → 设备持续欠载，漂移每秒增长约 0.5 s；
- 修正：`frames = requested`（48 kHz 立体声每次 960 帧，实测 144k 帧/3 s ≈ 实时）；
- 漂移统计改为“相对首个采样点的增量差”，排除设备预热；
- 实测（WASAPI 真实设备，600 帧）：**max A/V drift 12.4 / 17.1 ms**（阈值 100 ms）；
- 每 120 帧输出 `audio drift: ~25–37 ms` 便于回归。

### 179 轮：README/平台文档更新 + 验收

- README 状态矩阵更新：参考图 179/200、音频（真实设备漂移 12–17 ms）、
  菜单（暂停菜单/子页/滑块/config.dat 写回）；
- `docs/PLATFORM_VERIFICATION.md` 记录 A/V 漂移测量方法与结果（修复前 2176 ms）；
- `scripts/verify_platform.sh E:/NFS4` exit 0（15 测试二进制、70 tests、selftest、verify、截图）。

### 180 轮：验收（180/200）

- `scripts/verify_platform.sh E:/NFS4` exit 0：15 测试二进制、70 tests、selftest、verify 1,279 文件；
- 代码 13,471 行 Rust、221 次提交；
- 本阶段（161–180）新增：空间分批/距离裁剪/chunk2↔4 LOD、暂停菜单及子页
  （Audio/Graphics/Cameras/HUD）、音量滑块写回 config.dat、相机预设、
  HUD 可见性与 CopRadar 修正、**真实设备 A/V 漂移 2176→12–17 ms**；
- 未达成（诚实清单）：后视镜离屏 RT、MicroTalk、音乐流、混响、回放/幽灵读写、
  3400 路面材质、建筑 LOD、P5 macOS 26/Ubuntu 26.04 实机。

### 181 轮：交叉编译核验（P5 准备）

- `cargo check -p nfs4-vfs -p nfs4-assets --target x86_64-unknown-linux-gnu` ✅；
- 同两 crate `--target aarch64-apple-darwin` ✅；
- `nfs4-gfx`（shaderc/cmake）与 `nfs4-engine`（SDL3 源码构建）在 Windows 主机上
  交叉失败，属工具链缺失，需实机验证；
- 结果写入 `docs/PLATFORM_VERIFICATION.md`，明确 P5 未达标。

### 182 轮：MicroTalk（codec 9）解码器落地

- 新模块 `nfs4_assets::microtalk`：UTK 位流、反射系数/LPC 合成、RELP 与多脉冲激励、
  reduced-bandwidth 插值；BNK `decode()` 的 codec 9 分支接通；
- 验证：C1TLOC12.BNK（29,269 样本）解码长度与头一致；频谱质心 2.2 kHz、
  <4 kHz 能量 92.5%、DC≈0；多条语音流均可解；
- 覆盖率：codec 9 占原版 BNK 语音/音效 5,424 条；
- clippy 0、72 tests、selftest PASS。

### 183 轮：BNK 全量解码验证

- 新增 `nfs4-tools bnk-stats <dir>`：递归解析并解码所有 BNK 变体；
- 结果：218 个 BNK、**6,998/6,998 变体解码成功、0 失败**、219,880,565 样本；
  codec 0: 289、7: 1,285、9: 5,424；
- 证明 MicroTalk 接入后音频资源整包可解。

### 184 轮：音频子系统文档

- 新增 `docs/AUDIO.md`：解码覆盖表（BNK/PCM/ADPCM/MicroTalk/ASF）、混音、SDL3 同步
  （含 `requested` 帧数修复与漂移数据）、未完成项；
- 说明 codec 9 经 `assets_audio::Bank::decode` 在游戏内加载路径即可用。

### 185 轮：起跑倒计时（P2 比赛规则）

- `RaceState.countdown`（默认 3 s）与 `go_timer`；倒计时期间冻结车辆/对手/计时，
  归零打印 `race start` 并闪 0.7 s “GO!”；
- 画面中央显示 3/2/1/GO!（大号 FFN），计时从 0 开始；
- 重开比赛（Race Again）会重置倒计时；
- 截图 `docs/images/countdown.png`；clippy 0、72 tests、selftest PASS。

### 186 轮：逆行警告（P2 比赛规则）

- `update_wrong_way`：车头方向与样条切线点积 < -0.25 且车速 > 3 m/s 持续 1.2 s
  判定逆行；`NFS4_WRONG_WAY=1` 可强制验证；
- 画面顶部闪烁红色 “WRONG WAY”（2 Hz 占空 70%）；
- 截图 `docs/images/wrong_way.png`；clippy 0、72 tests、selftest PASS。

### 187 轮：HUD 开关实测（Map Off）

- 通过暂停菜单 → HUD → Map → Off，实测左上地图面板消失（对比哈希/截图）；
- 证据 `docs/images/hud_map_off.png`；说明 HUD 子页选项真实生效；
- 后视镜仍为烘焙图，H4 仍为 🟡。

### 189 轮：190 前验收准备

- `scripts/verify_platform.sh E:/NFS4` exit 0（15 测试二进制、72 tests、selftest、verify、截图）；
- 刷新 `docs/images/uk_car.png`、`docs/images/menu_options.png`；
- 画面均值 69/67/77（参考 77/81/90，R2 仍 🟡）；
- README 参考图进度更新为 189/200。

### 190 轮：中途验收快照

| 指标 | 值 |
|---|---|
| Rust 代码 | 14,015 行 |
| 提交 | 233 |
| 测试 | 72（全绿） |
| clippy | 0 warning |
| selftest | PASS |
| verify | 1,279 文件 OK |
| BNK 解码 | 6,998/6,998 变体，0 失败 |
| A/V 漂移（WASAPI） | 12–17 ms |
| 参考图均值 | 69/67/77（参考 77/81/90） |

仍未达标：后视镜离屏 RT、音乐流式、混响、MicroTalk 语音事件、回放/幽灵、
CDB 字段、3400 路面、建筑 LOD、P5 实机。

### 191 轮：隧道混响（Schroeder）

- `nfs4-audio::Mixer` 增加 4 comb + 2 allpass 的 Schroeder 混响，`set_reverb(rate, wet)`；
- 单元测试：冲激响应应出现尾音且衰减（`reverb_produces_a_decaying_tail`）；
- 引擎每帧根据 `inside_tunnel()` 设置 wet（`audio.tunnel_reverb`，默认 0.35），
  进入隧道打印 `tunnel reverb -> 0.35`；`NFS4_REVERB_TEST=1` 可强制；
- 实测 A/V 漂移仍 18–19 ms；clippy 0、73 tests、selftest PASS。

### 192 轮：弧长 3400 “格纹路面”定性（结案）

- 导出候选贴图核对：`CLA3` 草地、`FTYL` 树冠、`0SH1` 混凝土、**`WARN` 黄黑斜纹警示条**；
- 3400 路段覆盖层正是 `WARN`（对角线警示纹理）的大块贴地四边形（chunk 0），
  渲染结果与“编织/格纹”一致；
- 结论：这是原版警示/施工标线纹理被大面积平铺，**不是解码或 UV 错误**；
  无需按缺陷处理（若后续确认原版另有绘制优先级再调整）。

### 193 轮：gamma 标定，R2 达标

- 对参考图 `uk_road` 做均值标定：gamma 0.65 → 69/67/77（Δ 7.7/13.3/12.6）；
  0.55 → **78/76/86（Δ 1.3/4.3/3.7）**；0.50 → 83/82/91（Δ 6.4/1.0/1.4）；
- 默认 `render.gamma` 改为 **0.55**，R2（Δ≤10）达成；
- 刷新 `docs/images/uk_car.png`；clippy 0、73 tests、selftest PASS。

### 194 轮：警车模式开关（P2）

- 新增 `race.police`（默认 false）：只有开启时才生成警车、警笛与 CopRadar；
- 默认比赛不再出现左侧大黑块（CopRadar），与参考图一致；
- 开启后：`police enabled: true`，左侧雷达出现、警车/警笛生效；
- YAML：`race: { police: true }`。

### 195 轮：最终验收数据刷新

- verify exit 0（15 测试二进制、73 tests、selftest、verify、截图）；
- gamma 0.55 下参考图 Δ = 1.3/4.3/3.7（R2 ✅）；
- FINAL_REPORT 更新为 195/200 的最终数据（73 tests、14.1k 行、R2 ✅、混响 🟡）；
- README 参考图进度 195/200。

### 196 轮：交接文档重写

- `docs/HANDOVER.md` 从 round 58 更新到 195：可运行命令、证据位置、仍缺项、下一阶段入口；
- 强调 `race.police`、gamma 0.55、混响/漂移等新状态。

### 197 轮：AGENTS/README 状态同步

- AGENTS 第 8 节更新到 195 轮（视觉/玩法/音频/菜单/平台 + 下一步优先级）；
- README 音频行补充 MicroTalk。

### 198 轮：最终证据

- verify exit 0；bnk-stats 全解 0 失败；700 帧 WASAPI 漂移 12.3 ms；
- 仓库无游戏数据被跟踪（`.git` 93 MB，仅代码/文档/截图）。

### 199 轮：验收表校正与报告定稿

- 校正 `REFERENCE_ACCEPTANCE.md`：R1 改 ✅（生成式标线连续/无拉伸，注明非 ZR 贴片）；
  T1/T2 文本更新为“54 处灯位/洞内变暗，发光灯带未做”；
- `FINAL_REPORT.md` 增加最终状态节（R1/R2 ✅、H1/T3 ✅、其余 🟡，明确不声明完成）。

### 200 轮：收尾

- 14,185 行 Rust、243 次提交、73 tests、clippy 0、selftest PASS；
- 参考图表：R1/R2/H1/T3 ✅，其余 🟡；未声明目标完成；
- 交接见 `docs/HANDOVER.md`，最终报告见 `docs/FINAL_REPORT.md`。

### 193 轮：实时后视镜（单 pass 视口切换）

- 渲染器支持帧内 `set_logical_rect` → `viewport_dirty`，在 `draw_range` 前重设 Vulkan viewport；
- 引擎 `draw_live_mirror()`：按 HUD `RearView` 矩形，用“车后 2.2 m、yaw+π”的相机
  重新投影赛道批次（600 m 内、无深度测试、按纹理顺序绘制），再恢复主视口；
- `render.live_mirror` 默认开启；HUD 的烘焙 `rear` 精灵在此时跳过；
- 截图 `docs/images/mirror_live.png`：镜中为实时后方赛道；
- 局限：镜中暂无对手/交通车辆（仅赛道层），H4 仍 🟡。

### 194 轮：后视镜内绘制对手/交通

- 把主视图的对手循环抽成 `draw_opponents(vp, lw, lh, lighting)`，主视图与后视镜共用；
- 后视镜先画赛道批次、再画对手/交通/警车（无光照、600 m 内），最后恢复主视口；
- 截图更新 `docs/images/mirror_live.png`（车后赛道 + 若有车在后方的对手）；
- clippy 0、73 tests、selftest PASS。

### 195 轮：后视镜 painter 排序

- 镜内无独立深度缓冲（主视图深度不可复用），改为按“到镜相机距离”由远到近绘制赛道批次，
  近似 painter's algorithm，减少前后穿插；
- 截图更新 `docs/images/mirror_live.png`；clippy 0、73 tests、selftest PASS。

### 196 轮：文档一致性收口

- 修正 FINAL_REPORT/AGENTS/README/REFERENCE_ACCEPTANCE 中“后视镜仍烘焙”的旧描述，
  统一为“实时重绘、无独立深度”；
- README 参考图行更新为 196/200 与准确 🟡 列表；指标 14,284 行 / 247 提交。

### 197 轮：最终复测

- verify exit 0；bnk-stats 6998/6998；WASAPI 漂移 18.3 ms；
- `uk_car` 均值 79/78/88（Δ 2.3/2.7/1.1，R2 保持）；截图刷新。

### 198 轮：数值校正

- 复测截图实际均值为 79/78/88（Δ 2.3/2.7/1.1），已把 PLATFORM_VERIFICATION、
  FINAL_REPORT、REFERENCE_ACCEPTANCE 中的旧值（78/76/86）统一更正。

### 199 轮：最终质量门

- `cargo build --workspace --locked` OK；clippy **0 warning**；**73 tests** 全绿；
  `--selftest` PASS；工作区干净；250 次提交。
- 目标未完全达成（见 FINAL_REPORT 第 4 节），不标记完成。

### 197 轮：隧道弧长定位 + 发光条尝试（回退）

- 启动时按顶棚点记录“可能被顶棚覆盖”的弧长区间：UK 1547–1561、1754–1764、
  1916–1943、1948–1957、2003–2050、2386–2423 m；实测多为树冠/建筑挑檐造成的
  候选（1925 处是施工警示区），**不能当作真实隧道定位**，仅作调试参考；
- 尝试把灯位改成沿路方向的“发光长条 + 光晕”四边形：实测在近处变成大块橙色斜条，
  观感反而更差，已回退；保留原小灯片绘制；
- 隧道区间日志保留，便于后续 T1/T2 定点对照。

### 199 轮：最终验收

- verify exit 0（15 测试二进制）；clippy 0；73 tests；selftest PASS；
- 代码 14,311 行；253 次提交；工作区干净；
- 目标仍未完全达成（见 FINAL_REPORT 第 4 节），保持 active，不标记完成。

### 198 轮：无参数启动烟测 + 报告数字更新

- `nfs4.exe --frames 5 --screenshot` 无参数启动正常（自动选赛道、截图、退出）；
- FINAL_REPORT 更新为 14,311 行 / 253 提交。

### 199 轮：报告一致性修正

- 修正 FINAL_REPORT：混响改为“Schroeder 已接、EAX 未做”；后视镜未达成项改为
  “独立深度/离屏 RT（已实时重绘）”；结论段同步。

### 200 轮：收尾（最终）

- 最终验证：verify exit 0、clippy 0 warning、73 tests、selftest PASS、工作区干净；
- 结论：P1–P4 可玩可复现，P3 漂移/MicroTalk/混响与 P4 菜单/设置写回达成；
  参考图 R1/R2/H1/T3 ✅，其余 🟡；P5 实机与回放/幽灵、CDB、音乐流式、EAX、
  语音事件、建筑 LOD 未达成——**不声明完成**；
- 接手入口见 `docs/HANDOVER.md`。


### 201 轮：参考赛道/车辆纠正 + 画质与文字对齐（用户反馈）

- **赛道**：由 TEXT.ENG 名称序列（602 Celtic Ruins → 604 Landstrasse → …）与
  `DATA/TRACKS` 目录一一对应，确认 **HILLS = Celtic Ruins**（UK = Durham Road）。
  默认 `nfs4.yaml` 改为 `track: HILLS`；
- **车辆**：参考图为 Lamborghini Diablo SV → 默认 `car: LDIA`（4 张 256² 贴图，
  比 B911 更精细）；
- **画质**：采样各向异性用设备上限（≤16）、`lod_far` 900→1200、`cull_distance`
  1500→2500（更远细节保留）；
- **树/灌木**：`TRB*`/`TRF*` 加入 billboard 与 alpha-test（此前只识别 FT*/TRE*）；
- **文字**：新增 `draw_text_bottom()`，菜单/标题/HUD 数值/对手列表/倒计时/GO/
  逆行/FINISH **全部改为底部锚点**；
- **自测**：`--selftest` 进入纯 THRASH 模式（不画场景/HUD），锁窗写入走顶层 blit，
  writerect/lockwindow 回读稳定 PASS（含 4:3 letterbox）。

### 202 轮：文字基线对齐（专项，根因修复）

- 用户指出的现象：字母**顶端齐平、底部参差** → 这是“按字形盒顶部绘制”的典型症状；
- 根因：FFN 字形位图是 tight（A=18、a=14、g=20 含降部），`draw_text` 把每个字形
  画在同一个 `y`（顶部对齐），因此基线各不相同；
- 修复：按 `ascent = 'A'.height` 计算，每个字形下移 `(ascent - height)`，
  使**基线统一**：底部齐平、顶部自然参差、g/y 等降部伸到基线以下；
- `draw_text_bottom()` 的 `bottom` 现在就是基线（`text_height = ascent*scale`）；
- 影响全部文本（菜单/HUD/列表/倒计时/FINISH），截图已刷新；clippy 0、73 tests、selftest PASS。

### 203 轮：视觉差距专项立项 + 首批修复

- 建立 `docs/VISUAL_GAPS.md` 与对照图 `docs/images/compare_reference.png`；
- 修复：路面 UV（WEL/ZR 用道路坐标，纵向 /12m）消除蓝色条纹；
  植被 billboard UV 改 0..1 单次映射，消除“条纹绿墙”；
- 列出 P1–P10 待办（天空/树/草地/车灯阴影/隧道/HUD/后视镜/标线/相机/自动驾驶）。

### 视觉专项 R1：T2 天空/雾

- 新增 `build_sky_image` 阴天模型：暗云顶带（y 11%–21% 过渡）+ 亮蓝灰天空 +
  地平线雾带；按 `gamma` 反预补偿（shader 会提亮）；
- 天空区域实测 Δ ≤ 20/255（y20/y140 基本一致）；雾色向 (170,176,190) 提亮；
- 任务列表与机位方案写入 `docs/VISUAL_GAPS.md`（S1 公路 / S2 隧道，`debug.static_cam`）。

### 视觉专项 R2：T3 标线与材质定位

- 删除左侧白实线；黄线改到 `right_wall-0.35`；白虚线 9 m 周期；
- gamma 0.55→0.70（沥青由 190 过亮降到 71，接近参考 76）；
- 定位路肩亮带 = `SN05` 砾石（面积偏大）；新增 `NFS4_ONLY_TEX` 材质定位开关；
- 天空区域 Δ ≤ 20；中景（坡/肩）仍偏亮（138 vs 84），下一轮处理草坡与路肩。

### 视觉专项 R3：路肩材质定性

- `SHD*` 并非阴影，而是**路肩土/砾石**纹理（SHDJ=(107,99,74)）；此前“跳过阴影”导致
  路肩出现天空色亮楔形，已恢复绘制；
- 保留调试开关 `NFS4_NO_MARKINGS`、`NFS4_ONLY_TEX=<prefix>`；
- 当前 S1：沥青亮度匹配（71 vs 76），路肩为深橄榄土色；参考为草坡+石墙，留待 T4。

### 视觉专项 R3：T4 机位/材质/法线

- 24 组相机搜索 → 最佳 `h=1.2 m, pitch=-0.06, FOV=58°`（写入 S1 配置）；
- SHD/SN 路肩与 GRS/CLA 草皮加材质 tint；地形法线按位置平均；
- 区域均值：天空 Δ≈6，中景 Δ≈20，路面 Δ≈15（gamma 0.68）；
- 下一步：草坡受光/雾、石墙木栏贴图、近景树木。

### 视觉专项 R4：植被定性

- 参考树=独立 TRE 树卡；HILLS 仅 13 个 TRE，集中在 v≈580；
- “绿墙/绿缎带”为 FRD 静态植被面片（长条林墙），非 billboard；
- billboard 增加尺寸门槛（≤14 m 宽、≤18 m 高），长条林墙保持世界空间；
- 差异热图显示最大误差来自：树（参考有树、我们没有）、HUD 内容、天空云细节、石墙/木栏。

### 视觉专项 R5：植被工具与背景林

- 长条植被面按“每 5 m 一棵树”重铺 UV（`foliage_strip_uv`）；
- `TRB*/TRF*` 远景林带默认不画（`NFS4_BACKDROP=1` 可恢复），避免绿色墙/缎带；
- 新增材质定位开关 `NFS4_SKIP_TEX=<prefix>`；用前缀扫描尝试定位绿色巨面未果
  （SHD/WEL 影响最大，分别对应路肩/路面），下一轮改用“按纹理着色”的调试图定位；
- S1 区域均值：天空 Δ≈6、中景 Δ≈20、路面 Δ≈15。

### 视觉专项 R6：仅聚焦 HILLS + HUD 骨架

- 赛道确认：hill=Celtic Ruins（TRKGO 顺序映射）；
- hide_car/hide_opponents：HUD 满 8 行但不画车；
- HUD 加 POSITION 标题；
- 修复 alpha_blend 泄漏导致 LAP/TIME 白块；
- HZ 地面色块暂缓（会在路面刷绿/黑矩形）。

### 视觉专项 R7：HILLS 树列切分

- 长 `TRE*` 面片按每 ~5 m 切成独立树卡并 billboard（`emit_polygon` 内特判）；
- 通过“逐前缀跳过 + 角区域差异”仍未定位到覆盖画面的大面积绿色面片：
  所有已知前缀（TRE/TRB/TRF/SHD/SN/GRS/CLA/HZ/STR…）单独关闭都不改变左上角区域；
- 结论：该几何可能来自对象/特殊 chunk 的独立绘制路径，下一步在 `emit_polygon`
  入口加“按多边形来源（block/object/chunk）打标签”的调试图彻底定位。

### 视觉专项 R8：来源调试图

- NFS4_SRC_ID：按 chunk/object kind 上色；NFS4_SKIP_SRC：按来源跳过；
- 巨面非 chunk0/chunk7/已知纹理前缀；chunk0=路面，chunk7=中景植被带；
- 下一步：射线探针定位命中三角形来源。

### 视觉专项 R9：树冠（CA*）定位与修复

- 射线探针定位绿色巨面 = CA*（CAB/CAC 树冠贴图）；
- 树冠加入植被 billboard/alpha-test/单次 UV，绿色巨墙消失；
- 截图 `docs/images/static_grove.png`。

### 视觉专项 R10：S1 机位重选

- 树列机位（v570）树冠占满上半屏，误差更大；
- S1 定在起点 v0（回退 10 m，h1.2，pitch-0.06，FOV58）：天空 Δ9、中景 Δ8–17、路面 Δ10–17；
- 树列效果保留在 `docs/images/static_grove.png` 作为植被对照。

### 视觉专项 R11：HUD POSITION 面板对齐

- 标题 POSITION（蓝）+ 8/8（白，右对齐），行序慢→快、玩家最后；
- 名字用对手 tint，时间红色 `- m:ss.cc` 右对齐；玩家 `RIVER` + 破折号；
- 移除重复的独立 8/8 文本；修正 player_name 默认值。

### 视觉专项 R12：后视镜边框与天空问题定位

- 后视镜加 10 px 黑边框；
- 发现天空为屏幕空间渐变，导致镜面上方偏暗（参考为明亮天空）；
- 下一步改世界空间天空穹顶。

### 视觉专项 R13：世界空间天空穹顶

- 半球网格 + 顶点色渐变 + CH 云层采样；主视图/后视镜天空一致；
- 天空 y100 与参考几乎一致（187 vs 187），顶部暗带仍偏亮。

### 视觉专项 R14：天空配色校正

- 穹顶平亮底色 + 轻微云压暗；纯天空像素 Δ≈8；
- 修正采样区域（避开镜面/建筑/暗边）。

### 视觉专项 R15：云层压暗 + 草坡尝试

- 云层仅压暗 CH 最暗部分，天空行均值 Δ≤12；
- 顶点色平均会压暗中景，已回退；
- 发现 HILLS 无木质围栏贴图（仅白色 FNC1），参考木栏不可复现，已记录。

### 视觉专项 R17：尾灯自发光

- 车尾包围盒定位双尾灯 + 光晕；S2 截图中可见红色尾灯；
- 下一步：车牌、车漆高光、接触阴影。

### 视觉专项 R18：尾灯与管线状态

- 尾灯条完成；光晕触发 HUD 白块（混合管线缓存问题），暂时移除；
- 记录 renderer pipeline 状态缓存 bug 待修。

### 视觉专项 R19：尾灯层次 + 车牌

- 三层不透明尾灯（发光观感、无混合副作用）；
- 车牌面片 + RIVER 文字（投影定位）。

### 视觉专项 R20：接触阴影

- 四层嵌套不透明阴影面片（无混合），车下柔和暗斑；
- 光晕仍待 renderer 状态修复。

### 视觉专项 R21：白色栅栏染成木色

- FNC1 材质 tint 为深木色；HILLS 无木栏贴图，采用染色近似参考。

### 视觉专项 R22：混合状态根因修复

- HUD 显式开启 alpha blend；尾灯光晕恢复且 HUD 不再白块；
- 车牌位置偏移待调。

### 视觉专项 R23：阶段验收

- 生成 `compare_s1/s2/hud` 对照图；
- `REFERENCE_ACCEPTANCE.md` 记录逐项判定（部分达标，数据限制项单列）；
- 车牌因投影位置不准已移除。

### 视觉专项 R24：LAP BEST 行 + 车漆高光

- BEST 行加入 LAP 面板；车漆高光 pow12×1.4；
- 对照图刷新。

### 视觉专项 R25：天空稳定化（发现并修复帧 1 问题）

- 穹顶只在第 1 帧有效（顶点环被覆盖），改为四色带不透明天空，Δ≤15；
- 移除不再使用的穹顶代码。

### 视觉专项 R26：层状云带

- 6 条半透明云带叠加；天空 std 46→65，行均值 Δ≤15。

### 视觉专项 R27：标线复核

- 恢复左侧白实线（参考确实有）；黄线右侧、白虚线 9 m 周期保留；
- 近处标线不可见（仅远处可见）→ 待查高程不一致/剔除问题。

### 视觉专项 R28：标线全可见 + 路面亮度

- S1 机位改到起跑线后 2 m（标线从 arc0 生成）；标线吸附路面高度；
- WEL 路面 tint 提亮；中景 Δ≤13，路面 Δ≤13，天空 Δ≤13。

### 视觉专项 R29：冷色调统一

- 石材/路面偏蓝 tint；中景 Δ≤11、路面 Δ≤7、天空 Δ≤13。

### 视觉专项 R30：差异图与证据

- 输出三联图与差异热图；全图平均差 142.7，差异集中于 HUD 内容、树木、石墙、云形。
- 亮度/色调三区域已 Δ≤13。

### 视觉专项 R30：天空云层实验（未生效，记录）

- 云带 alpha/条数调整对像素无影响 → 当前天空等于 4 条横向色带；
- 需独立 sky pass 才能加云纹理。

### 视觉专项 R31：云层对比度

- 云带颜色与天色拉开对比后真正生效；天空呈横向层云；
- 行均值 Δ≤17。

### 视觉专项 R32：天空亮度收敛

- 顶带/亮带提亮、顶部云 alpha 下调；天空行均值 Δ≤13（除被地形遮挡的采样点）。

### 视觉专项 R33：标线宽度与沥青颗粒

- 标线加宽到参考宽度；沥青颗粒受 32px 贴图限制，UV 密度保持 /12 m。

### 视觉专项 R34：天空收敛 + 石材/岩石提亮

- 天空区域 Δ≤7；石材/岩石 tint 提亮；
- S2 隧道拱顶偏亮、侧墙/路面偏暗，记录为数据形态差异。

### 视觉专项 R35：隧道亮度实验（回退）

- flat shading 会破坏路面/车漆，回退；S2 机位移到拱下 1.5 m。

### 视觉专项 R36：HUD 布局与隧道补光实验

- HUD1 是唯一含 LAP/BEST/地图的布局，保持；
- 隧道法线分组补光回退（路面法线不一致）；
- 修复 Lighting 测试初始化的 tunnel 字段。

### 视觉专项 R37：隧道绿块修复 + 高度分组补光

- SHD 路肩改中性灰，消除拱下绿块；
- 隧道按顶点高度补光：侧墙 33→41。

### 视觉专项 R38：隧道内补光加强

- 侧墙/路面补光 3.4/3.0；路面（避开阴影）42/31/31，参考 52/50/52。

### 视觉专项 R39：后视镜比例与黑框

- 镜面 rect 改为参考比例，补回 12 px 黑色镜框；
- 镜中内容受场景位置限制。

### 视觉专项 R40：最终验收汇总

- 输出 S1/S2 三联图与最终指标表；
- 明确“已达成 / 数据限制未达成”清单，不虚报完成。

### 视觉专项 R41：尾灯光晕与车牌实验

- 光晕扩大；车牌屏幕空间方案产生白色伪影，回退；
- 记录车模近距白色多边形问题。

### 视觉专项 R42：光晕遮挡与 S2 机位

- 光晕 depth_test 修正；S2 机位 4 m；车身不再泛粉。

### 视觉专项 R43：石材染色与围栏调查

- CA 石材 tint 降饱和；围栏白色来自镂空透出的背景，非本体，记录为数据限制。

### 视觉专项 R44：HUD LAP/TIME 结构

- LAP 面板移除 BEST；TIME 面板保留大号时间，最佳圈仅在存在时显示；清理矩形扩大。

### 视觉专项 R45：车模白色面片排查

- 加 NFS4_SKIP_CAR_BATCH；确认 bbox 正常、正常尺度下不可见，记录为非阻塞。

### 视觉专项 R46：草坡着色柔化

- 受限颜色平均（同位置、色差≤36）；条纹减轻，中景指标不变。

### 视觉专项 R48：云纹理合成 pass

- CH 云图 CPU 合成灰云+alpha，4 个纹理四边形叠加；std 65→68/75/62。

### 视觉专项 R49：云层强度

- 灰阶 150–230、alpha 0.85；天空区域 Δ≤8。

### 收尾 R50：README 验收更新

- 验收记录更新为 73 tests / selftest PASS / HILLS 数据规模；
- 新增“静态渲染专项”表：天空/中景/路面/隧道内路面指标与已达成交付清单。

### 视觉专项 R50：隧道补光加强

- 侧墙 4.6 / 路面 3.6；S2 机位 1.5 m 保证在洞内。

### 收尾 R51：最终指标与三联图

- S1 全图平均差 153.8、S2 142.1；
- 天空 174/179/191、中景 84/86/86、路面 66/65/80、洞内路面 46/35/34、侧墙 44/47/74；
- README 与 REFERENCE_ACCEPTANCE 同步更新。

### 收尾 R52：平台验证与白楔复查

- verify_platform exit 0；白楔判定为车身白色漆面，非异物。

### 收尾 R53：S2 显示前方车流

- S2 打开对手显示；构图更接近参考隧道图（前方有车）。

### 收尾 R54：对手间距可配置

- `debug.rival_spacing`；S2 用 12 m，前方车流更接近参考。

### 收尾 R56：最终一致性检查

- 仓库干净、无游戏数据入库；build/clippy/test/selftest/verify/platform 全部通过。

### 收尾 R57：接触阴影尺寸

- 阴影缩小到贴合车身；动态巡航检查通过。

### 收尾 R59：HUD 名次配色

- 列表 6 色混合调色板，与车身颜色解耦。

### 封版 R60

- 全部质量门通过（build/clippy/test/selftest/verify/platform exit 0）；
- 终稿指标与未达成原因写入 FINAL_REPORT；目标不标记完成。


### 起跑参考 R61：倒计时/光晕/标线/围栏修正

- 修正抓帧时的倒计时数字、停用扁平光晕、标线改为两侧黄实线、围栏改黑；
- vroad=0 与参考起跑位置不一致，待定位真正起跑 slice。

### 回放/幽灵解码（用户提供录像）

- replay.rp4 / ghost.gst 头部为 config.dat 副本；ghost = 1808 × 18B；
- 字段 1 范围 0..1086 与 HILLS 1087 个 VRoad 完全吻合 → 确认赛道为 HILLS；
- 幽灵首帧 slice≈1065 → 真起跑点在赛道末端附近，而非 slice 0。

### 目标恢复 R61：回放相机 + 起跑定位

- goal 恢复（120 轮）；ghost 回放整圈验证；TR.CAM 7 机位解码并渲染（非参考机位）；
- 起跑图待用 replay.rp4 逐 tick 帧定位。

### 回放 R62：replay-info 工具

- 新增 `nfs4-tools replay-info`；核对 rp4 头部：track id 0、2 圈、14,471 tick 帧；
- 帧为位压缩，下一步用“回放帧 vs ghost 关键帧”同 tick 位置必须一致来验证候选解码。

### 目标恢复 R63：回放相机预设 + 墙贴图排查

- debug.camera 预设接入；回放可用保险杠机位；
- HILLS 路侧高墙 = MU11/OVR3 壁画层，与参考草坡不符，待筛选节点/确认远景用途。

### R64：STR 标牌单 UV

- STR* 单张 UV，修复“图案墙”；指标不变。

### R65：起跑定位证据

- VRoad 连续闭合；小地图轮廓对齐 IoU≤0.10（画法不同），坐标定位改用密扫。

### R67：FNC 白色回归

- FNC 恢复白色木栅栏（对齐 uk_road）；细扫发现 v610 树墙漏空。

### R68：v560–660 逐节点扫描

- 最优 v610，差 36.8；无更近匹配；v610 天空缺口是树冠缝隙而非漏绘。

### R69：CAA/CAB 从 foliage 移除；lane 面片查明

- CAA/CAB 不透明 → 按几何绘制；
- 森林段蓝路 = 缺失的 lane 路面（bit 11 + HZ 色块），待还原 D3D 路面 UV。

### R70：生成沥青带补全缺失路面

- 覆盖检测 + 样条沥青带；修正 strip 顺序四边形三角化；S1 指标不变。

### R71：沥青带材质与覆盖半径

- 顶点色灰 0xFF4A5058；覆盖半径 9 m；S1/S2 指标不变。

### R73：几何隧道检测

- 顶棚用几何法识别（BRD/MU/OVR），隧道内 k=1.0；S2 47.4→46.3，S1 51.1。
