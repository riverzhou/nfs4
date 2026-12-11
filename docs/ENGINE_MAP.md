# 引擎源码地图（基于反编译证据）

地址来自 `re/ida/out/function_strings.json`（函数→字符串引用）与
`re/decompiled/all/` 反编译源码；Rust 移植时按此定位。

## 已确认的关键函数

| 地址 | 角色 | 证据 |
|---|---|---|
| `0x0055A580` | THRASH 驱动加载器（33 次 GetProcAddress） | `_THRASH_*@N` 字符串 |
| `0x00504BDC` | 读取 `\thrash.ini` 配置 | `\thrash.ini` 字符串 |
| `0x004C70A0` | 赛道 `Tr.ini/TrN.ini/TrW.ini/TrNW.ini` 解析（53 个键） | 见 [INI_GLOBALS.md](INI_GLOBALS.md) |
| `0x00475900` | `carp.txt` 车辆性能解析 | `carp.txt` |
| `0x00460F40` / `0x004EDD70` | `car.fce` 车身网格加载（两条路径） | `car.fce` |
| `0x0042AA20` | `careng.bnk`/`scareng.bnk`/`ocareng.bnk` 引擎声库 | BNK 字符串 |
| `0x00412A00` | `IPspch*.viv` 语音包加载 | `%s%s.viv` / `IPspch.bnk` |
| `0x0041FFA0` / `0x004200A0` | `game*.asf` / `menu*.asf` 音乐流 | ASF 路径 |
| `0x004556?` / `0x004456E0` | 交通/警车 VIV 加载 | `traffic\...\*.viv` |
| `0x00479600` | `control.qfs` 控制配置 | `control.qfs` |

## THRASH 调用表

`0x55A580` 把 33 个导出解析到 `0x9E7FA0..` 的全局函数指针；调用点统计与地址映射见
[THRASH_DISPATCH.md](THRASH_DISPATCH.md)（自动提取；部分导出经临时变量赋值，表中
收录 24 项，其余以 `docs/THRASH_API.md` 的 48 导出为准）。

## TR.INI 全局结构

`0x7C84A0..0x7C85E0` 是原版 `TrackEnv` 类结构（Strip/Clouds/Fog/Light），字段表
见 [INI_GLOBALS.md](INI_GLOBALS.md)。这比我们 Rust 侧现有的 9 字段 `TrackEnv`
完整得多，后续按需补齐（天空条带/云/雾/光照都要用）。

## 下一步（源码优先）

1. 用同样方法提取 `carp.txt`、`car.fce`、`BNK` 的全局结构（`tools/analysis/*`）；
2. 把 renderer 调用链（THRASH 全局函数指针表）整理成 `ThrashDispatch` 结构；
3. 再开始按 `docs/PORTING.md` 逐模块写 Rust。
