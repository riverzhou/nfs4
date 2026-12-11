# 反编译源码包（彻底版）

目标：把 `nfs4.exe` 变成**可导航、可检索、可引用**的参考源码包，作为 Rust 移植的
唯一权威依据。产物在 `re/decompiled/`（gitignored，衍生自零售二进制）。

## 产物

| 文件 | 内容 | 规模 |
|---|---|---|
| `all/<EA>_<name>.c` | 每个函数一个 Hex-Rays C 文件 | 6,359 个 |
| `all/<EA>_<name>.asm` | Hex-Rays 失败的 10 个函数，反汇编兜底 | 10 个 |
| `manifest.json` | ea/name/file/ok/kind | 6,369 条 |
| `index.json` | 每函数：模块、字符串、调用者/被调用者数、文件 | 6,369 条 |
| `INDEX.md` | 按地址排序的扁平索引 | 6,369 行 |
| `modules.json` | 种子驱动的模块标签 | 7 个模块 |
| `types.h` | IDA 本地类型（尽力恢复） | 35 KB |
| `globals.csv` | 数据符号 + 大小 + 段 | 8k+ 行 |
| `imports.md` | 导入模块与函数 | 7 个 DLL |
| `exports.md` | 入口点 | — |

## 附加：驱动 DLL

`vulkana.dll`（Vulkan THRASH 驱动）与 `eacsnd.dll`（音频驱动）已单独全量反编译：
`re/decompiled/eacsnd/`（296 函数、19 导出、0 失败，见 [EACSND_RE.md](EACSND_RE.md)）。

`vulkana.dll`（游戏自带 Vulkan THRASH 驱动）已单独全量反编译：
`re/decompiled/vulkana/`（1,525 函数、1,666 字符串、17 asm 兜底、types/globals/imports/exports）。
分析见 [VULKANA_RE.md](VULKANA_RE.md)。

## 模块图谱（种子驱动，非关键词）

种子 = 已知入口（THRASH 加载器/帧循环/赛道 INI/车辆/音频/文件/前端），
沿调用图双向传播 2 跳；任何引用 `dword_9E7Fxx` 的函数强制归 renderer。

| 模块 | 函数数 |
|---|---|
| renderer | 680 |
| audio | 298 |
| car | 274 |
| engine | 105 |
| track | 33 |
| files | 22 |
| ui | 11 |
| unknown（Watcom 运行时/数学/库） | 4,946 |

结果写入 [MODULE_MAP.md](MODULE_MAP.md)。

## 用法

1. 找函数：`grep -n "<name or address>" re/decompiled/INDEX.md`；
2. 看代码：`re/decompiled/all/00XXXXXX_name.c`；
3. 查调用者/被调用者/字符串：`re/ida/out/{callgraph,function_strings}.json`；
4. 查结构：`re/decompiled/types.h` / `globals.csv`；
5. 复现：见 [REVERSE_ENGINEERING.md](REVERSE_ENGINEERING.md)。

## 已知边界（不掩盖）

- **类型不完整**：Hex-Rays 对 Watcom 调用约定/结构体只恢复了一部分；`types.h` 是
  尽力结果，仍需人工按访问模式补 `#[repr(C)]`。
- **10 个函数只有汇编**（0x5254A0 等 asm 密集 + `wsprintfA`）。
- **模块标签是传播推断**，不是编译器元数据；unknown 里仍有业务函数。
- **全局变量语义**未命名（`dword_7C84A0` 之类），需结合 [INI_GLOBALS.md](INI_GLOBALS.md)、
  [ENGINE_MAP.md](ENGINE_MAP.md) 使用。
