# 呈现/帧循环（从反编译源码整理）

证据：`re/decompiled/all/0046CE10_sub_46CE10.c`、`0046CF80`、`004E74B0`、
`0046CA20`（本机 gitignored）。THRASH 全局指针见
[THRASH_DISPATCH.md](THRASH_DISPATCH.md)。

## 原版呈现序列（0x46CE10）

```c
dword_9E7FDC(2);          // _THRASH_window(2)
if (a2) dword_9E7FF0();   // _THRASH_flushwindow()
sub_46CA20();             // 截图/读回处理（readrect/readpixels），不是场景渲染
if (a1) dword_9E7FE0();   // _THRASH_pageflip()
dword_9E7FDC(2);          // window(2)
if (!(dword_8287C0 & 1)) dword_9E8010(); // _THRASH_clearwindow()
```

结论：**游戏用两个参数控制“是否需要 flush / 是否 pageflip”**；`window(2)` 在前后各调一次。
`sub_46CA20` 使用 `dword_9E7FC0`（readrect）做读回，是截图/抗锯齿路径，不是赛道绘制。

## 同步 / 帧率（0x46CF80）

```c
dword_9E7FF0();  // flush
dword_9E7FE0();  // pageflip
if (dword_7274F4) { dword_9E800C(46, dword_7274F4); dword_7274F4=0; } // setstate(46, ...)
```

`setstate(46, value)` 在呈现后设置 **gamma 修正**（AZHS：`SELECT_GAMMA_CONTROL_STATE`，
value 是 float 位模式，内部 `Clamp(*(f32*)&value, 0, 4)`），不是帧率/同步；
帧率/翻转对应 **state 60**（`SELECT_TOGGLE_STATE`/fliprate）。
Rust 侧目前把它记录进 `u32_states`，语义需按 gamma 处理（见 AUDIO_SYNC/FRAME_LOOP 待办）。

## 叠加层 / 调试（0x4E74B0）

- 调用 `sub_519FA0` 取时间/帧统计，拼 `" ... %s"` 字符串；
- 末尾 `flushwindow + pageflip`，并写 `dword_5C09A0 = -5000269` 等全局；
- 判断 `dword_7C4BEC`/`dword_7C4BE4` 选择显示内容——像是帧率/调试 OSD。

## 对 Rust 的映射

| 原始调用 | 现有 Rust | 差异/待办 |
|---|---|---|
| `_THRASH_window(2)` | 单窗口模型 | 加 `select_window(idx)` 语义（目前 no-op） |
| `_THRASH_flushwindow()` | `ThrashDriver::flush_pending` 仅处理 lock blit | 需要独立的 flush 队列与时机 |
| `_THRASH_pageflip()` | `Renderer::end_frame` | 已等价；补充 frame 序号/延迟统计 |
| `_THRASH_clearwindow()` | `clear_window` | 已等价 |
| `_THRASH_setstate(46, v)` | `set_state/get_state` | 已记录；语义（同步/纹理 stage）待确认 |
| `sub_46CA20`（readrect 截图） | `read_rect` | 已实现；抗锯齿/缩放逻辑未移植 |

## 未解决

- **真正的赛道绘制入口**还没定位：0x46CE10 只负责呈现，`sub_46CA20` 是读回。
  下一步从主循环调用者（`0x46CE10` 的 caller）向上追，找到“准备场景 → draw”的函数链，
  再对照 `docs/THRASH_API.md` 的 draw 状态。
