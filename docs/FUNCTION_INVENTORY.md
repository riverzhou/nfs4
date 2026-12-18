# 全量逆向函数清单（6369 个函数）— 2026-12-18 新建

> 回答用户的问题「逆向出来的代码所有算法函数建立清单列表了吗？」：
> 之前没有全量表；现在有了一份**地址级全量清单**（`docs/data/function_inventory.json`，6369 条），
> 但**语义分类/逐函数对齐还远没做完**：4946 条 category=unknown（其中 4240 条非 lib/thunk），
> status=verified 只有 16 条（来自 FUNCTION_ALIGNMENT.md 台账）。
> 同样，内存 dump 也**没有彻底解析完**（见 §Dump 覆盖）。

## 生成

```bash
python tools/analysis/function_inventory.py   # -> docs/data/function_inventory.json (~1.2 MB)
```

输入是本地 gitignored 的逆向导出：`re/ida/out/functions.json`（6369 条：ea/size/name/
is_lib/is_thunk）、`callgraph.json`（14160 条边）、`function_strings.json`（699 个函数有
字符串，只记数量不存字符串）、`re/decompiled/INDEX.md`（旧粗分类）、`manifest.json`
（6369 个反编译 ok）、`docs/FUNCTION_ALIGNMENT.md`（verified 名单）。

每条记录字段：`ea,name,size,is_lib,is_thunk,category,decompiled_ok,callers,callees,strings,status`。

## 当前数字（全量）

| 指标 | 值 |
|---|---:|
| 函数总数 | **6369** |
| 反编译成功 (ok) | 6369 |
| library (FLIRT) / thunk | 514 / 243 |
| 调用边 | 14160 |
| 有字符串引用的函数 | 699 |
| 旧分类 `unknown` | **4946**（非 lib/thunk 仍 **4240**） |
| 旧分类 renderer / audio / car / engine / track / files / ui | 680 / 298 / 274 / 105 / 33 / 22 / 11 |
| status verified（台账已对齐） | **16** |
| status untouched | 6353 |

## 意义与下一步

- 这份清单是**索引**：所有 6369 个地址、名字、调用数、有没有反编译、粗分类、
  是否已进对齐台账，一查即得。它还**不是**“算法清单”：`unknown` 的 4240 条没有语义。
- 下一步（阶段 2）：用调用图 + 字符串 + import 交叉引用把 `unknown` 分类到子系统
  （renderer/audio/car/AI/physics/menu/save/timing/…），再逐函数对齐 + dump 字段验证，
  把 status 从 verified 往上加；每条必须带证据（FUNCTION_ALIGNMENT.md 规则）。
- 也可能有不是函数的库代码/CRT，先按 `is_lib` 排除优先处理游戏函数。

## Dump 覆盖（诚实）

- 已解析：41 scalars、8 Racer × 23 字段、CameraPose、4 pointer arrays、
  NFS4MEMJ 的 220 纹理 PNG / draw stream（7404 draw、25,404 verts）/ events /
  baseline（19 states + VisualBaseline）、dump overview（1064 ranges、114 modules）。
- **没解析完**：AI 决策、驾驶输入缓冲（DirectInput 轴/键）、TLS RNG、GPU-only 纹理、
  raw dump 中未归类的 heap/驱动字节；`flags` 只验证了 bit0 等。覆盖表见
  MEMORY_MAP §6 UNKNOWN；下一轮起补每项。
- 回放 oracle 保持 3 个 NFS4MEMJ journal 全 0 差（scripts/check_memory_replay.sh）。


## 手工 unknown 启发式 hint（round 15）

`function_inventory.py` 对 `category=unknown` 且非 lib/thunk 的 4240 个函数加了两列
**hint / hint_source**（不覆盖原 category；只是启发式，不是 verified）：

| hint_source | 数量 | 规则 |
|---|---:|---|
| `strings` | 45 | 函数字符串引用含子系统关键词（car/audio/renderer/track/files/save/menu/input/physics/ai/timing/net） |
| `callee_majority` | 1267 | 它的被调用者中多数已有 category/hint |
| `caller_majority` | 1029 | 没有上面两条时，用调用它的函数的多数 hint/category |
| `None` | **1899** | 仍无提示 |

hint 分布（nonlib unknown 4240）：renderer 1037、audio 486、car 365、engine 260、
track 113、files 33、ui 19、net 10、menu 9、save 5、ai 3、physics 1、none 1899。

→ 有 hint 的 2341 条只是**下一步人工/反编译对账的优先队列**；要升 verified 必须逐条
读函数、对 dump 字段、在 FUNCTION_ALIGNMENT.md 写证据。还剩 1899 条无提示的
unknown 需要按调用图聚类、import/数据引用进一步分。


## round 16：标签传播（propagation）

在上一轮 2341 条有 hint 的基础上，对剩下 1899 条无 hint 的 nonlib unknown 做迭代
标签传播（callers+callees 的 hint/category 投票，**≥2 票且 ≥60% 多数**，最多 6 轮）：

| hint_source | 数量 |
|---|---:|
| strings | 45 |
| callee_majority | 1267 |
| caller_majority | 1029 |
| **propagation** | **+345** |
| None | **1554** |

hint 分布：renderer 1230、audio 577、car 407、engine 269、track 119、files 36、
ui 19、menu 10、net 10、save 5、ai 3、physics 1。
→ 4240 nonlib unknown 中 **2686 条有 hint**、仍有 **1554 条无 hint**。
仍只是启发式优先队列，不代表验证。


## round 95 修正：inventory 的 verified 计数 16 → 15（去掉误标的 rand_）

旧脚本把整篇 ledger 里出现的任意 `sub_XXXX` / 任意 0x4/0x5 地址都当 verified，
`rand_` (0x54CFEC，仍 UNKNOWN) 被误标。现在只统计**包含 "verified" 的行**里的
`sub_XXXX` → 15 个：sub_402210,403430,41C850,432230,43A990,453F10,49EA40,4C70A0,
4CE720,4CF010,4D0760,4D5100,51B890,51BBE0,52B400。
