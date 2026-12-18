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
