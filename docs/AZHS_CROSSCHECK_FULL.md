# AZHS × 反编译：全面校对（渲染 / 音频 / 输入 / 数据）

对象：`D:/GitHub/AZHS`（MIT）与 `re/decompiled/`（nfs4.exe、vulkana.dll、eacsnd.dll）。
方法：全局地址/签名/结构逐项对照；AZHS 是**干净 C++ 重实现**，用于理解**驱动侧**语义；
**游戏侧**语义以反编译源码为准。

## 1. 模块容器地址（1:1 吻合）

AZHS 头文件里标注的全局地址，与我们从 nfs4.exe 反编译得到的完全一致：

| 模块 | AZHS 证据 | 反编译证据 |
|---|---|---|
| Renderer | `RendererModuleContainer`：`_Handle` 0x005c3d18，`_DrawQuad` 0x009e7fec，`_DrawTriangle` 0x009e8014 … | `0x55A580` 加载器写同一批 `0x9E7Fxx`；`0x573950` 槽位表恢复 |
| Sound | `SoundModuleContainer`：`_Handle` 0x009e6fc0，`_Start` 0x009e6d7c，`_MixLatency` 0x009e6d84，`_Serve` 0x009e6d98 … | `0x548E2C` 写同一批 `0x9E6Dxx`，版本校验 0x120005 |

结论：AZHS 的“游戏 ↔ 驱动”接口布局可信，可直接用于我们 Rust 侧 ABI 设计。

## 2. 渲染（RendererModule）

| 项 | 结论 |
|---|---|
| 导出名/签名 | AZHS `RendererModule.Import.hxx` 与 `docs/THRASH_API.md` 逐项一致（readrect@20、window@4、setstate@8 void*、talloc@20、tupdate@12…） |
| 状态 ID | AZHS 0..86 全表（`RENDERER_MODULE_STATE_*`），与我们 `THRASH_STATES.md` 一致；**46=gamma（float bits）**、60=fliprate、57=zwrite、63=guard bands |
| 顶点格式 | AZHS `RTLVX` = 32B（XYZ/RHW/Color/Specular/UV），与 `Rvx` 一致；`RTLVX2` 40B 双 UV |
| 像素格式 | AZHS `RENDERER_PIXEL_FORMAT_*` 是驱动抽象（P8/A8R8G8B8/DXT…）；FSH 源格式仍需我们转换 |
| 呈现 | AZHS `ToggleGameWindow` = EndScene + Present；与 `0x46CE10` 的 window→flush→pageflip 一致 |
| 着色器 | AZHS 无 SPIR-V 源码；vulkana 的 SPIR-V 才是权威（见 VULKANA_SHADERS.md） |

**偏差/教训**
- AZHS 的 `SelectState` 用 `void* value`，我们 `set_state(u32,u32)` 会丢指针/float 语义；
- AZHS 把 D3D 状态逐项翻译，我们的 Vulkan 后端需要等价映射（尤其 alpha test/gamma/fog/depth bias）。

## 3. 音频（SoundModule）

| 项 | 结论 |
|---|---|
| 导出/签名 | AZHS `SoundModule.Import.hxx` 给出全部 19 个 `_iSNDdirect*` 与参数；与 `EACSND_RE.md` 完全一致 |
| 8 个回调 | AZHS 命名：`acquire / stop / log / p4 / p5 / p6 / position / convert`；对应 nfs4.exe `0x548E2C` 传入的 8 个函数 |
| 混音线程 | AZHS 只保存 `_Serve` 指针（0x009e6d98），从不调用；eacsnd 自己 `CreateThread`——**与我们的调用点统计一致** |
| 3D/EAX | `Sound.Basic.hxx` 的 `SOUND_EFFECT_TYPE_*`（0..120）对应 eacsnd `fxinit/fxlevel` 的 EAX 预设 |

**结论**：原版音频是“驱动线程自由运行 + 游戏事件驱动”，我们应使用 SDL3 音频回调线程等价实现，
而不是每帧 serve；事件按采样时间戳排队。

## 4. 输入 / 窗口

- AZHS `AppWindow` 直接调用 Win32；我们改用 SDL3（用户要求），语义映射：
  - 窗口/焦点/鼠标捕获 → SDL3 window + relative mouse；
  - 键盘扫描码 → SDL3 scancode（保持原版按键行为）；
  - 手柄 → SDL3 gamepad（原版 DirectInput 的可选增强）。
- 反编译侧输入入口仍在整理（`DirectInput` 字符串命中较少），但不影响架构：输入层是
  “采样 → InputState → 固定步长 sim”的单向流。

## 5. 数据/文件层

- AZHS 有自己的 VIV/QFS 读取实现；我们的 `nfs4-vfs`/`nfs4-assets` 已通过
  `verify` 全量校验（1,279 文件），**保留**，不回退到 AZHS 实现；
- AZHS 对 `TEXT/FEART` 等的命名可作参考，但格式结论以 `ASSET_FORMATS_STATUS` 为准。

## 6. 总结：AZHS 能给什么、不能给什么

**能给**：驱动 ABI 的精确签名、状态/格式枚举、模块容器布局、行为基准（MIT 可参考）。
**不能给**：游戏侧逻辑（赛道/车辆/物理/菜单/生涯）、原版数据语义、vulkana 的 Vulkan 细节。
**冲突处理**：游戏侧以反编译为准；驱动侧以 vulkana/eacsnd 反编译为准；AZHS 用于交叉验证。
