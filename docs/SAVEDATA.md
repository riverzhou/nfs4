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
