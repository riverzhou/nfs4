# 原版存档目录（SAVEDATA）——保持原生格式，不迁移 YAML

`E:\NFS4\SAVEDATA` 是原版游戏的玩家数据目录，**复刻直接读写这些原生文件**；
YAML 只用于我们自己的运行时配置（渲染/音频/同步/调试）与 `TR.INI/TRN.INI`
的一次性导入，不再把游戏设置/进度搬进 YAML。

## 目录内容（本机实测）

| 文件/目录 | 大小 | 头部/说明 |
|---|---|---|
| `config.dat` | 6,308 B | `A4 18 00 00 04 00 32 00 00 00` 公共存档头；原版**设置/键位/玩家档案** |
| `RECORDS.DAT` | 468,620 B | `25 00 00 00 76 17 00 00`，后随 `River\0…Lamborghi…` 记录/车辆名 |
| `ghost.gst` | 11,766 B | 与 config.dat 同头（幽灵车） |
| `replay.rp4` | 167,596 B | 与 config.dat 同头（回放） |
| `DB/Car.CDB` | 168 B | `08 00 00 00 01 00 00 00 A8…`（{count,1,size}） |
| `DB/Players.CDB` | 80 B | `01 00 08 00 02 00 00 00 28…` |
| `DB/Tiers.CDB` | 8,880 B | `07 00 00 00 01 00 … B0 22` |
| `DB/Trophy.CDB` | 172 B | `05 00 00 00 01 00 … AC` |
| `DB/Unlocked.CDB` | 24 B | `01 00.. 01 00.. 0C 00.. 01 00 00 00 F4 FB 19 00` |
| `CARS/<car>/` | — | 每辆已购车/改装数据 |
| `CARSPECS/player1.spc` | 1,800 B | 车辆调校（player1/player2） |
| `PRH/` | 空 | 预留 |
| `SAVES/` | 空 | 预留 |

## 结论与计划

1. **不做迁移**：`config.dat`、`DB/*.CDB`、`RECORDS.DAT`、`ghost.gst`、`replay.rp4`、
   `CARS/*`、`CARSPECS/*.spc` 都按原版二进制格式读写；
2. 菜单选项最终应写回 `config.dat`（当前仅在内存生效，未持久化）；
3. YAML 仅保留：`nfs4.yaml`（渲染/音频/同步/调试）、`cache/env/<TRACK>.yaml`
   （TR.INI 首次导入）；
4. 待 RE：`config.dat` 字段表（设置项偏移/类型）、CDB 记录结构、`rp4` 回放格式。

## 状态

- 目录结构/大小/公共头：**VERIFIED**（本机字节比对）；
- 字段布局：**UNKNOWN**（下一步 `config.dat` 逐字段对照菜单项）。

## config.dat 结构（VERIFIED，144 轮）

- `0x4C1EA0`：读档时把文件整块拷进 `0x7C3C04` 的 **6,308 字节结构**；存档时把该结构拷出，
  并把偏移 4,064 的 dword 清零后写盘；
- 菜单选项表 `0x5B4C8C` 每项的 `var` 指针都落在这个结构内 → 偏移 = `var - 0x7C3C04`：

| 选项 | 偏移 | 本机值 |
|---|---|---|
| fog | 0x12C | 1 |
| triple_buffer | 0x150 | 1 |
| perspective | 0x154 | 1 |
| widescreen | 0x158 | 1 |
| lens_flare | 0x160 | 1 |
| engine_sound | 0x0DC | 1 |
| music_type | 0x0E0 | 0 |
| audio_mode | 0x108 | 0 |
| camera_1..4 | 0x094..0x0A0 | 1 … 2 |

已实现 `nfs4_assets::savedata::ConfigDat`（get/set/规范化，2 单测）与
`nfs4-tools config-dat`；`E:\NFS4` 只读，写回走可配置 save-dir（下一步）。

## 读写接入（145 轮）

- 启动读取 `SAVEDATA/config.dat` → `Engine::set_config_dat`（菜单选项初始值取自该结构，
  雾开关按字段非零生效）；
- 菜单确认把选项序号写回对应字段；退出时把规范化后的 6,308 字节写到
  `save_dir/config.dat`（默认 `cache/savedata/config.dat`，可用 `save_dir` 覆盖），
  不修改只读的 `E:\NFS4`；
- 实测：选择 Fog 后写盘，`config-dat` 工具读回 `fog +0x12C = 2`，其余字段不变。

## 选项生效（146 轮）

- `engine_sound`（0x0DC）：为 0 时引擎声增益归零；
- `camera1..4`（0x094..0x0A0）：值 1..4 映射追车相机距离/高度（实测不同值截图哈希不同）；
- 加载顺序：先读 `save_dir/config.dat`（玩家写入），否则读游戏目录 `SAVEDATA/config.dat`；
- 其余选项（三缓冲/宽屏/透视/镜头光晕/音乐类型/音频模式）暂只落盘，未映射到渲染。

## DB/*.CDB 头部观察（147 轮，UNKNOWN）

`nfs4-tools cdb-info` 输出（前 8 个 dword）：

| 文件 | 大小 | 头 |
|---|---|---|
| Car.CDB | 168 | `08 01 A8 00 …` |
| Players.CDB | 80 | `80001 02 28 …`（首 dword 疑为 {u16 1, u16 8}） |
| Tiers.CDB | 8,880 | `07 01 B0 22 …` |
| Trophy.CDB | 172 | `05 01 AC 00 …` |
| Unlocked.CDB | 24 | `01 01 0C 01 01 19FBF4` |

初步推断：`{count/version, 1, size}` 头 + 记录区；Unlocked 的第三 dword=12 与文件 24 不符，
说明它可能是不同结构（12 字节头 + 12 字节负载）。字段语义仍待反编译确认。

## 修正：选项表完整布局（156 轮）

`0x5B4BAC` 起的表项是 **20 字节 {var, name, values, 0, 0}**（此前误判字段顺序，偏移全部修正）：

| 选项 | 偏移 | 候选 TEXT id |
|---|---|---|
| lensflare | 0x12C | 793/792 |
| cardetail | 0x130 | 753/752/751 |
| carlight | 0x134 | 793/792 |
| zbuffer | 0x138 | 793/792 |
| viewlevel | 0x13C | 750/749/748/747 |
| hrzlevel | 0x140 | 753/751/793 |
| viewangle | 0x144 | 836/837 |
| tbuffer | 0x148 | 793/792 |
| projtex | 0x14C | 835/834 |
| carchrome | 0x150 | 793/792 |
| widescreen | 0x154 | 793/792 |
| foglist | 0x158 | 793/792/444 |
| hudPlayerList | 0x160 | 965/966 |

菜单现在显示真实值：View Distance=Full、Z Buffer=Off、View Angle=Narrow、Fog=On。

## 音量字段（171 轮）

音频滑块 getter/setter（`0x470430/0x4702d0` 等）使用 0..127 的整数，缩放 `1/127`：

| 滑块 | codelink | 偏移 |
|---|---|---|
| Menu music | ASLD_MENUMUSIC | 0x0EC |
| Racing music | ASLD_RACEMUSIC | 0x0F8 |
| Sound effects | ASLD_SOUNDFX | 0x0FC |
| Engine volume | ASLD_ENGINEVOLUME | 0x100 |
| Speech volume | ASLD_SPEECHVOLUME | 0x104 |

菜单左右键调整后写入这些字段，退出时随 `config.dat` 保存；启动时读回并应用到
混音器 master gain / 引擎声 / 音效增益。实测 Racing music 60% → 0x0F8 = 76。

## 回放/幽灵实测（2026-12-13，用户跑 2 圈后）

文件（13:19 写入）：

| 文件 | 大小 | 结构（本次实测） |
|---|---|---|
| `replay.rp4` | 167,596 | `config.dat` 完整副本（6,308 B，仅 +0xFE0 与磁盘版差 1 字节） + `u32 0` + `u32 14471` + 编码帧 |
| `ghost.gst` | 38,856 | 同一份 `config.dat` 副本 + `u32 1808` + 1808 × **18 B** 记录 |
| `SAVES/River.rp4` | — | 同 replay |

幽灵记录（9 × i16，实测取值范围）：

| 字段 | 范围 | 推断 |
|---|---|---|
| 0 | 0…2185 | 时间（tick） |
| 1 | 0…1086 | **slice 索引**（HILLS 的 VRoad 数 1087，max=1086 完全吻合） |
| 6/8 | ±16478 | 角度（i16 全量程） |
| 2/4/5 | ±4000 | 位置/速度类，编码未定（尝试 /64、累加差分均未与赛道拟合） |

结论（强证据）：
1. **赛道是 HILLS（Celtic Ruins）**：幽灵 slice 上限 1086 与 HILLS VRoad 数 1087 精确一致；
   且 13:15:36（比赛开始前）只有 HILLS 的 TR.INI/SKY.QFS/TR0.QFS 被游戏访问；
2. **真起跑线不在 slice 0**：幽灵首帧 slice≈1065，说明起跑/计圈点靠近赛道末端
   （片内索引 1065），而当前引擎按样条 0 起跑 → 起跑画面位置错。

## 回放解码（IDA，2026-12-13）

反编译函数（`re/ida/out/pseudocode/{replay,eas,xrefs}/`，已 gitignore）：

| 函数 | 作用 |
|---|---|
| `sub_484E10` | 打开 `replay.rp4`、校验头部 `u32 6308` |
| `sub_485640` / `sub_4858B0` | ghost / replay 保存 |
| `sub_4C6380` | 关键帧解码：`out[c] = (delta16 << 8) + (int)(node[idx].c * 65536)` |
| `sub_4C65E0` | 取第 `tick/8` 个 18 字节关键帧（数组 `unk_784780`，计数 `dword_78477C`） |
| `sub_4C6A70` | 每 8 tick 取两帧做插值，`(next-cur) * 8.0` |
| `sub_4C6D80` / `sub_4C6E30` | 校验 6308 头并解析车手/名字索引 |

常量（从 exe 读出）：`0x598DF5 = 65536.0`、`0x598E0D = 1/65536`、`0x598E11 = 8.0`。

由此得到 `ghost.gst`：6,308 B `config.dat` 副本 + `u32 count` + `count × 18 B` 关键帧；
每帧 `i16[1]` = 赛道节点（slice）索引，`i16[2..5]` = xyz 偏移（1/256 m）。
本机这局：1808 帧 × 8 tick = 14,464 tick ≈ 2 圈。

`replay.rp4`：`config.dat` 副本 + `u32 0` + `u32 14471` + **2,099 B 块** + **14,471 × 11 B 帧**
（每 tick 一帧，帧为位压缩，格式待解）。

已实现：`nfs4 --replay <ghost.gst>` 用 ghost 关键帧驱动相机与车辆（不走驾驶输入），
`--frames/--screenshot` 自动化运行会**隐藏窗口且不抓鼠标**。

## 回放校准（ghost 本地坐标）

- 关键帧偏移是**节点本地坐标**（right / up / forward），不是世界轴：
  `pos = node.pos + right*dx + up*dy + forward*dz`（dx,dy,dz = i16/256）；
- 验证：世界轴解释下车距路中心平均 3.75 m，本地坐标解释 2.49 m（车道宽内）；
- `--replay ghost.gst` 现在能把车放在车道上、朝向正确，可作为**免驾驶渲染回归**相机；
- 仍未解决：ghost 起点 slice≈1065 处，我们的场景是“桥洞/过街楼”，而参考起跑图是
  “城堡门楼+双坡草坡”。FRD 原始 84 字节节点数组与我们解析的 VRoad 完全一致
  （文件偏移 0x24 起的首节点 -0.902,-0.05,1.905 = vroad[0]），所以不是节点顺序问题；
  怀疑参考图来自比赛开始时的**飞行动画相机**（图中没有玩家车），TR.CAM 里正好有 7 个
  电影机位（首个在 (183,12.9,-117)，朝 +z 看起跑直道）。

## 起跑/相机补充（2026-12-13）

- `TR.CAM` = 7 个电影机位（`u32 7` + 每 68 B：pos3、dir3、up3、right3、fov，+4 pad）；
  首个机位 `(182.9, 12.9, -117.0)` 朝 `(0.38,0.06,0.92)`，fov≈1.0 rad；
- 逐个渲染后均不对应参考起跑图（cam0 俯视桥/栏杆，cam2 城堡横幅墙），
  因此参考起跑图**不是 TR.CAM 机位**；
- `--replay ghost.gst` 已验证整圈可用（15/30/45/60 s 截图均沿赛道行驶），
  可作为“免驾驶”渲染回归相机；
- 起跑画面仍未定位：ghost 起点 slice≈1065 处我们是“石拱门/过街楼”，
  与参考的“门楼在远处、两侧草坡”不符 → 需要解 `replay.rp4` 的**逐 tick 帧**
  （同一场比赛 0 帧即起跑画面），才能不靠猜测定位。

## replay.rp4 头部字段（sub_484E10 交叉验证）

| 偏移 | 值（本机这场） | 含义 |
|---|---|---|
| +4080 | 0 | 比赛类型（0..4，对应 780..783/481 文案 id） |
| +4320 | **0** | 赛道索引（≤18）→ 赛道列表第 1 项 = Celtic Ruins |
| +4328 | **2** | 圈数 |
| +4384 | 0 | 玩家索引 |
| +4464+112·i | 16/1/14… | 车手记录（车/名字/时间等） |

所以 `replay.rp4` 自带的赛道 id 也是 0（Celtic Ruins / HILLS），与 ghost 的 1087 节点数、
文件访问时间三方一致——**赛道身份已确认无误**。

## replay.rp4 结构核对（tools replay-info）

`nfs4-tools replay-info <file>` 输出：

```text
config header 6308 · race type 0 · track id 0 · laps 2 · player 0
payload head: 0 14471 (frames)
bytes after header: 161280 (11.145 per frame; 11 B/frame => 159181)
```

即 14,471 tick 帧 × 11 B = 159,181 B，另有 2,099 B 余量（可能是前置索引或尾部保留块）；
帧数据为高位压缩/打包格式，尚未解出（社区资料只有 "replay checker / ghost 定制" 讨论，
没有公开的 rp4 帧格式）。
