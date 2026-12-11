# 主循环与渲染入口（反编译定位）

上游：[FRAME_LOOP.md](FRAME_LOOP.md)（呈现序列）、[THRASH_DISPATCH.md](THRASH_DISPATCH.md)。

## 结论

`0x5113E0` 是**每帧入口**（由 `0x511370` 外层调用）。它把一帧拆成：
更新 → 场景/渲染准备 → 刷新/翻转 → 清理。

```c
// 0x5113E0 (简化)
if (!dword_8287DC) finit;
sub_469530();                       // no-op
sub_469430();                       // THRASH 状态块：4/0x6A/0x15/0x68 ...
if (dword_7C4BEC == 1) {            // 模式分支（回放/正常）
    sub_511370(...); sub_51A360(...); sub_519BC0(); sub_511120(...);
} else {
    sub_511370(...); sub_51A360(...); sub_519BC0(); sub_511120(...);
    if (!sub_510DF0()) goto LABEL_8;
}
sub_511120(...);                    // 参数切换后再次提交
sub_5113B0();
if (a1) {                           // 需要呈现
    ...
    sub_46CF60();                   // 前置：sync/清理
    sub_4693E0();                   // 状态归零（state 4/0xD/0x15/0x68/2）
    if (!dword_853B70) sub_4933C0();// 音频/计时?
    sub_46CF80();                   // flush + pageflip + setstate(46)
    sub_469430();
}
...
sub_469550();                       // no-op
```

## 关键函数

| 地址 | 角色 | 证据 |
|---|---|---|
| `0x5113E0` | 每帧入口 | 调用 46CE10/46CF80，分支 `dword_7C4BEC` |
| `0x511370` | 前置/窗口准备 | 被 5113E0 首先调用 |
| `0x51A360` | 渲染参数提交 | `sub_51A120(a1[4],a1[5],a1[7],a1[6])` |
| `0x519BC0` | 画面绘制（清屏/天空/quad） | 直接调 `dword_9E7FD0`，并用 `sub_469170(1/4, ...)` 设状态 |
| `0x511120` | 状态/参数切换 | `sub_43A6F0`、`sub_46C940` |
| `0x469170` | **setstate 包装**（按 state id 分派 0..0xE） | 内部写 `dword_5B2BA0` 缓存 |
| `0x469430` | 每帧状态块：4 / 0x6A=106 / 0x15=21 / 0x68=104 | 与 `docs/THRASH_API.md` 状态 ID 对照 |
| `0x4693E0` | 状态归零：4 / 0xD=13 / 0x15=21 / 0x68=104 / 2 | 同上 |
| `0x46CE10` | 呈现：window(2)\[flush]→readrect→\[flip]→window(2)\[clear] | FRAME_LOOP.md |
| `0x46CF80` | flush + pageflip + setstate(46 = gamma, float bits) | FRAME_LOOP.md + AZHS 对照 |

## 与我们 Rust 结构的映射

- `0x5113E0` ≈ `Engine::update + Engine::render`；需要拆出 `frame_begin/frame_end`；
- `0x469170` ≈ `ThrashDriver::set_state`（我们已有），但原版按 id 有本地缓存
  （`dword_5B2BA0` 等），移植时应加"脏值跳过"；
- `0x469430/0x4693E0` 给出**每帧固定状态块**：4/21/104/106/13/2，
  对应我们 `state` 模块的 depth/fog/zwrite/guard 等，需逐项核对语义；
- `0x519BC0` 是场景绘制入口的第一层，但真正的赛道/车辆绘制仍在其下游待追。

## 待办

1. `0x511370` / `0x519BC0` 的完整调用树（到 `dword_9E7Fxx` 绘制调用）→ 赛道绘制链；
2. 用 IDA 数据段精确解析 `0x9E7FA0..0x9E8020` 的 33 个指针（当前 24 个来自线性赋值，
   其余经临时变量），修正 `THRASH_DISPATCH.md`；
3. 把状态块（4/21/104/106/13/2）与 `vulkana.dll`/AZHS 对照，明确每个 state 的参数。
