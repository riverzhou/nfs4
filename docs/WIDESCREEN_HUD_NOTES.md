# 宽屏 HUD / 起步灯 / LOD：与零售对齐的核对笔记（2026-12-18）

本轮把几个"看起来像 bug"的现象逐条对回零售 `vulkana.dll` 的反编译和抓帧。
记录结论与踩过的坑，避免以后再走回头路。

## 1. HUD 宽屏（比赛主 HUD）

- 正确路径是**游戏侧 HUD reflow**：零售 `0x10004F30` 在宽屏（`byte_11098331`）下
  把 tach / speedometer / event text / 字体度量 / 5 个字体单位常量按
  `scale = h*4/(w*3)`（16:9 → 0.75）重排。
- 调用时机：game 在 `sub_4CE720 → sub_4D0310` 重新加载 `hud%d.pos` 之后，由
  `0x4CE7AB` 处钩子调 `sub_10004F30(1)`（`a1!=0` 即 force）。
- 我方曾经漏掉的两点（现在都是对的）：
  1. `hud::reflow(force=true)` 时 `font_reflow/event_reflow` 不能因为
     `font_w/h` 缓存命中而跳过（布局重载刚把字体表/FONT_X/Y 重置）；
  2. 零售同一函数还缩放 5 个 **FONT_UNITS**（`0x7CB068..78`）。
- **不能把这些常量重复缩放**：`sub_4CE720` 只重置 FONT_X/Y 与字形表；FONT_UNITS
  由 `sub_4CE5E0` 初始化，布局重载不会重置。pageflip 的非 force reflow 已经把
  它们 ×0.75 之后再被 force reflow ×0.75 → 0.5625。现在在第一次读到时存
  `font_units_orig`，以后始终写 `orig*scale`（幂等）。
  （症状：HUD 文字/起步灯宽度又被缩了一次；修完宽度正常。）
- 曾试过、**已全部撤销**的 hack：RACE_HUD_VERTEX 式的 NDC `x*0.75` 居中压缩、
  按半屏锚点压缩（左 `x*0.75` / 右 `w-0.75(w-x)`）、`hud_fit` 顶点挤压。
  零售抓帧 `build/rdc/ready1.rdc` 显示零售 HUD 顶点本身就是贴边、宽 0.75；
  这些中心压缩都会把 HUD 收进中间的 4:3 区，和零售不一致。
- `0x10028D50` 的 RACE_HUD_VERTEX 分支（`ndc_x *= hud_scale`，要求 rhw≈1 且在屏内）
  是零售代码里真实存在的，但它只在该帧的 HUD_REQUEST==0 的顶点上生效；实际
  比赛主 HUD 的“收窄”来自 reflow 常量，不是这条分支。不要再用它做 HUD 压缩。

## 2. state706 / `byte_11095B27`（colour-key 一次性标志）

- 它是**一个批次的标志**：`setstate(0x2C2, v)` → `byte_11095B27 = v!=0`；
  `sub_100362A0`（flush）在 `vkCmdDraw` 之后立刻 `byte_11095B27=0`，并推进
  `dword_11096780`（下一批起点）。
- 我方 `state706_live`：set_state(0x2C2) 置值，其它任何 set_state /
  set_texture / flushwindow 清 0（等价于 flush 后清）。
- 若把它当“持久 state”（一直读 `states[0x2C2]`），比赛里的 colour-key 会一直
  开着 → 黑色像素被 discard → 车体部件看起来“丢了”。这就是“车丢组件”的根因。
- 菜单那条黑线**不是**它引起的（改回去黑线仍在）——零售的下拉菜单也有黑线，
  属于原版行为，不用修。

## 3. View Distance = FULL 与 LOD 跳变

- `dword_7C3D3C` = 游戏 Graphics 的 View Distance 档位（0..3），**0 = FULL**。
- 零售 `0x1001AEC0`（FixedTrackLOD 的 track 包装器）里的条件
  `sub_1001AC00() != 0 → return 2`，`sub_1001AC00()` 读的就是 `7C3D3C`：
  **只有 vd==0（FULL）才 override LOD 结果**。否则走 `sub_50EF80` 的屏幕
  投影面积阈值（`v60 >= v65` → 2 高细节 / 1 低细节）→ 接近时一次性从远的一套
  切到近的一套（不是闪，是不再变回）。
- `sub_438250` 在 vd==0 时把距离阈值数组 `655A78/88/8C` 等**全部设成同一个值**
  → 没有远近分档的跳变。
- **实际验证**：diag 里 `vd=1` → 测试存档是 FAR，而零售存档是 FULL。把游戏内
  View Distance 改成 FULL 后跳变消失。→ 这不是驱动 bug，是两边的游戏设置不同。
- 诊断价值：`overlaydraws ... vd=N` 这行 diag 直接读 `7C3D3C`；以后对比
  “零售 vs 我方”前先看设置一致。

## 4. 起步红绿灯（HUD stage / layer 2）居中

- 零售 `0x1002A930`（HUD stage，`byte_11095B24=1`）：
  `0x10029A90` 算“居中 4:3 HUD 区” → 3840×2160 时 `(480,0,2880,2160)`；
  没走 split overlay 时 `0x10029DA0` 直接
  `vkCmdSetViewport(480,0,2880,2160)` + `vkCmdSetScissor(同)`。
- **关键**：此刻 shader 的 “screenSize” 也用 **该 viewport 的尺寸**（2880×2160），
  而不是 3840。这样 NDC = x/2880*2−1 → 屏幕 = 480 + x（**纯 +480 平移**，不缩放）。
- 如果只照抄 viewport（我们试过 set_hud_fit_area）而 screenSize 仍 3840：
  `480 + x*0.75` → 又缩 0.75（“被左右压扁”）。
- 最终实现（与零售同构）：
  - `hud_stage()` 里 `renderer.set_hud_fit_area(area)`；
  - renderer 在 `render_pass_phase == Overlay(2)` 时用 `hud_fit_rect.extent`
    作为 UBO `data[0..8]`（screenSize）；其它层用 logical extent；
  - 原来短暂的 `x += mode_w/8` 补丁已删除（它虽然视觉对，但不是零售逻辑）。
  - `begin_frame` 每帧把 `hud_fit_rect` 清 None，层状态不会漏。

## 5. 抓帧 / 取证教训

- RenderDoc 的 **in-app API TriggerCapture 不生效**（即使有 renderdoc.dll）；
  `SetActiveWindow(device,vkinstance hwnd)` 会把 RenderDoc overlay 挂上并让游戏
  卡在第 1 帧。有效的是 **真的 F12**（SendInput，不是 PostMessage）——它抓
  .rdc；RenderDoc 1.1.0 的 `TriggerMultiFrameCapture` 也因同样原因没生效。
- 自研逐帧 dump（已移除）：驱动里 TCP 54321 收 `start N` → 接下来 N 个 pageflip
  每个 draw 一行（kind/caller/nverts/tex/尺寸/flags/statebits/首顶点/uv/rhw/v20）
  → `f_000000.log`。600 帧约 40MB。事后可以统计到：
  - 没有 tupdate（比赛期 0 次）；lodt=0（track LOD wrapper 没被调用）；
  - `Counter` 的 `-` 会丢负值，算 diff 必须用 `cur.copy(); d.subtract(prev)`
    （我曾因此误报“只增不减”）；
  - 曾看到一次“纹理 4126（8×8）quad↔trifan 逐帧交替”（runF2 579–592）：
    根因是 `sub_46AFA0` 的 `jnz` 判 `OR([vertex+0x14])` → 非 0 走
    `sub_454E60（逐顶点 alpha）→sub_456C00→THRASH_drawtrifan`，==0 走
    `THRASH_drawquad`（caller 0x46b319）。这条是**辅助发现**，与最终
    “View Distance FULL” 的结论无关；固定 track LOD（sub_1001AEC0）也不是它。
  - 判“LOD 跳变”的 dump 分析（900 帧）没找到明确的替换事件；最后靠
    “改 View Distance=FULL 跳变消失”实锤。

## 6. 没解决 / 搁置

- “撞后黄色对手车透明”：后面几次没复现，搁置。
- 抓帧 `build/rdc/ready1.rdc` + `ready1.bin`（内存 dump）为最早的零售抓帧，
  保留作最终依据；其余抓帧/dump 已清理。
