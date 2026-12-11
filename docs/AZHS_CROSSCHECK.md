# 反编译源码 × AZHS 全面校对

对象：`D:/GitHub/AZHS`（MIT）与 `re/decompiled/` 的 Hex-Rays 源码、我们的
`docs/THRASH_*.md` / `FRAME_LOOP.md` / `MAIN_LOOP.md`。

## 1. 导出名与签名（一致）

AZHS `Source/AZX/RendererModule.Import.hxx` 与 `docs/THRASH_API.md` 逐项一致：

| 导出 | 签名 | 结论 |
|---|---|---|
| `_THRASH_readrect@20` | `(x,y,w,h,u32* pixels)` | ✅ 与我们实现一致 |
| `_THRASH_writerect@20` | 同上（反向） | ✅ |
| `_THRASH_clip@16` | `(s32 x0,y0,x1,y1)` | ✅ |
| `_THRASH_window@4` | `(u32 index)` | ✅ |
| `_THRASH_setstate@8` | `(u32 state, void* value)` | ⚠️ 我们只存 u32，见 §3 |
| `_THRASH_talloc@20` | `(w,h,format,BOOL palette,u32 state)` | ✅ |
| `_THRASH_tupdate@12` | `(tex*, u32* pixels, u32* palette)` | ✅ |
| `_THRASH_pageflip@0` | `()` | ✅（= EndScene + Present） |

## 2. 状态 ID（补全 + 纠正）

AZHS `RendererModule.Basic.hxx` 定义了完整 0..86 状态；已生成
[THRASH_STATES.md](THRASH_STATES.md)。关键结论：

- **46 = `SELECT_GAMMA_CONTROL_STATE`**：value 是 float 位模式，内部 clamp 0..4，
  用于亮度/gamma（也用于淡入淡出）。此前我们把主循环的 `setstate(46, v)` 猜成
  “同步/帧率”，**已纠正**（见 FRAME_LOOP/MAIN_LOOP）。
- **57 = depth buffer write（zwrite）**、**63 = guard bands（指针）**、**60 = fliprate**；
  与我们 `state` 模块的 57/63 一致。
- 状态高位是 texture stage（`MAKETEXTURESTAGEVALUE`），与我们的 `stage << 16` 一致。

## 3. `setstate` 的 value 语义（我们的偏差）

AZHS 的 `SelectState(state, void* value)`：

- 多数状态把 `value` 直接当 u32；
- **1（texture）、19（lambdas）、44（palette）、63（guard bands）等是指针**；
- **46 是 float 位模式**。

我们的 `ThrashDriver::set_state(u32, u32)` 只保存 u32，指针状态会失真。
→ 待办：引入 `enum StateValue { U32(u32), F32(f32), Ptr(*mut c_void) }`（或
`set_state_f32`/`set_state_ptr`），至少把 46 与 stage 指针状态区分开。

## 4. 呈现语义（一致）

AZHS `ToggleGameWindow` = `EndRendererScene()` + 检查 lock + `ToggleRenderer()`（Present）。
与反编译 `0x46CE10` 的 `window(2) → flush → pageflip` 一致；我们的 `end_frame`
等价于 EndScene+Present，`flushwindow` 需独立队列（已在 FRAME_LOOP 记录）。

## 5. 驱动槽位（互补）

- AZHS 用 `RendererModule.Load/Unload` 管理单个渲染器 DLL（选择 device 后加载）；
- 原版 `0x573950` 的 **8 槽指针表**（见 THRASH_DRIVERS.md）是游戏侧为多驱动缓存
  函数指针的机制，AZHS 的“重新加载模块再取导出”是等价功能的另一种实现。
- 结论：我们的单槽 `ThrashDriver` 可以覆盖原版行为；若要支持多后端切换，
  再引入槽位表。

## 6. 其他校对点

- `lockwindow` 返回 `RendererModuleWindowLock { Data, Stride, Format, ... }`，
  `readrect` 按每像素字节数逐行拷贝 —— 与我们的 `read_rect` 实现一致；
- 纹理/调色板是**指针**，我们 API 用不透明 `TextureId(u32)` 是刻意的适配，
  已在 THRASH_API 记录；
- AZHS 的 D3D6/7/3DS 三个模块实现同一 ABI，印证“THRASH 是纯驱动接口”的判断。

## 7. 取值细节

逐状态取值（alpha blend/fog density/vertex type 等）见
[RENDERER_VALUES.md](RENDERER_VALUES.md)；其中：
- `state 14` 雾密度、`state 46` gamma 都是 **float 位模式**；
- `state 10` 只接受 0/2（1/3 失败），混合因子在 `state 56`；
- `RTLVX`（32 B）与我们的 `Rvx` 完全一致，`RTLVX2`（40 B）为双 UV 变体。

## 8. 行动项

1. `set_state` 引入值类型（u32/f32/ptr），修正 46 的 gamma 语义（P2/P3 淡入淡出会用到）；
2. 把 `THRASH_STATES.md` 接进 `docs/THRASH_API.md` 的状态表；
3. 移植 renderer 时以 AZHS `Module.cxx` 的 SelectState 分支为行为基准（MIT，注意署名）；
4. 每个渲染改动对照 `docs/images/reference/` 截图。
