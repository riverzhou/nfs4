# 两大目标与执行顺序（归档）

> **2026-12-18 已重新设定目标**：当前路线见 [PHASE_GOALS.md](PHASE_GOALS.md)
> （阶段 1 dump → JSON/BIN；阶段 2 逐函数对齐；阶段 3 倒计时场景对照；
> 阶段 4 最后核对参考图）。本页保留为前一阶段的实现记录。

状态：active。自动推进，不再询问用户。

## 目标 1（优先）：32 位零售驱动 100% 兼容

一套 THRASH/Vulkan core，产出：
- 32 位 `vulkana.dll` 替代品：`THRASH_DRIVERNAME` 启动原版 `nfs4.exe`；
- 64 位库/驱动：同一 core，供自用引擎。

验收（按顺序）：
1. `_THRASH_init/about` + Win32 surface/swapchain + 全部 33 导出；
2. MAD 片头：去花屏，4:3 正常；
3. 菜单：背景、文字、预览、鼠标光标正常；
4. 选车/赛道加载；全部 draw/state/texture/depth/fog/alpha；
5. 可完整跑圈；输入、HUD、后视镜、时序正常；
6. 关键帧与零售 4K 原图逐字节/极小误差一致；
7. 32/64 位同一 core，两个 PE 都通过。

## 目标 2（随后）：内存回放器

先彻底吃透进程 dump（`ready1.bin` + 逆向源码）：
- 地址空间/堆布局/游戏对象；
- 顶点、索引、纹理源数据、调色板、状态、draw 顺序；
- 只从内存重建，不依赖抓帧纹理/命令/manifest；
- 效果与抓帧 4K 一致。

## 当前断点

- 32 位 DLL 已能加载、建交换链、出菜单文字；
- MAD patch 已移植，片头帧到达驱动（`mad frame` 日志），但目的 surface 的
  pitch/format 未定，仍有竖条花屏；
- 系统光标已强制显示；
- 菜单背景是 3D 场景，CPU 光栅器还缺深度/状态，背景黑/预览拼接；
- 赛道未验证。

## 下一步（自动）

1. 用 IDA 钉死 `sub_555C10` 目的 surface 的 pitch/format，修 MAD 花屏；
2. 菜单 3D 背景/深度/纹理，鼠标软件光标；
3. 进赛道，补齐 3D 状态；
4. 达到可跑圈后，开始内存回放器的 dump 全量建模。

## Round 1 进度（自动）

- MAD patch 已移植并验证触发（`mad frame` 日志）；目的 surface 仍按错格式读，
  出现竖条花屏，因此默认 **关闭 MAD overlay**（`NFS4_MAD_OVERLAY` 可打开调试），
  先把菜单/赛道路径恢复。
- 菜单鼠标：posix 系统光标 + 软件箭头已实现；在 MAD overlay 测试里箭头可见。
- 下一步：钉死 CPU primary surface 的格式/pitch；修菜单 3D 背景；进赛道。

## Round 2 发现（MAD surface）

- 目的 surface 指针在表 `0x81EB58 + i*8`，i=1，额外 dword = 0x42；
- 目的像素是 **16-bit RGB565**：第一帧 `0x4040` 解出来正好是暗红色，和截图一致；
- 因此 320x240/stride 640 的读法本身是对的；后续帧的“竖条”更可能是
  **菜单过渡/其他 surface**，不是简单格式错。overlay 仍默认关闭，先用
  `NFS4_MAD_DEBUG` 查表、`NFS4_MAD_OVERLAY` 看帧。
- 下一步用零售同帧参照确认“竖条”是否是过渡特效，再决定是否打开 overlay。

## Round 3 进度（自动）

- CPU 光栅器加入 **z-buffer**（clearwindow 清 1.0，三角插值 z，LESS_EQUAL），
  菜单文字/预览仍正常。
- 用键盘实际导航到 **one player - single race** 菜单：
  Player Car = Lamborghini Diablo SV (AA)，Location = Celtic Ruins (2 Laps)。
- 软件鼠标箭头可见；菜单 4:3 正常。
- 仍黑的是菜单 3D 背景；预览图仍有拼接/过渡纹理问题；尚未按到 Start Race。
- 下一步：确认 Start Race 的触发键/滚动，进赛道；再修菜单 3D 背景。

## Round 4 发现（输入/进赛道）

- 已到 `one player - single race` 菜单；软件光标、4:3、菜单文字正常。
- 但 `keybd_event` 与 SendInput scancode 都不稳定：游戏用 DirectInput，
  且 Windows Start 菜单/焦点会截获注入键，导致有时跳到 Credits/Exit。
- 所以“自动按键进赛道”不可靠；需要要么：
  1. 用 IDA 找到菜单的 Start Race 触发函数，直接调用/打补丁；
  2. 或用真实前台窗口 + 硬件输入做人工验证。
- 渲染侧仍待修：菜单 3D 背景黑、右侧预览拼接、MAD 片头格式。

## Round 5 关键修复：零售 mode table

从 `vulkana.dll` 的 data（VA 0x1008F548）逐项抄出 **44 个模式**：

- mode 0 = 640x480 32-bit
- **mode 1 = 800x600 32-bit**（游戏 `setvideomode 1` 实际选它）
- 后续 1024x768、1280x720、…、7680x4320；后 20 项为 16-bit。

之前我们的 descriptor 把 mode 1 写成 640x480，游戏实际在 800x600 渲染，被我们
裁到 640x480，所以菜单只显示 3 项、Start/更多选项/预览都被截掉。替换成精确
表后：

- `videomode 800x600`；
- 菜单完整显示 Career/Single/Split/Connect/Load/…；
- 右侧预览更大，软件光标正常。

仍待：菜单 3D 背景黑、预览纹理拼接、MAD 片头格式、Start Race 触发（自动注入
输入不稳定，需真实前台输入或 IDA 触发）。

## Round 6 进度（800x600 后）

- 精确零售 44-mode 表已生效：`setvideomode 1` = 800x600；菜单从“只显示 3 项”
  变成完整 Career/Single/Split/Connect/Load/...。
- 用 **按住 0.5s** 的 keybd_event 成功从 game setup 的 Career 按 Down 到
  **one player - single race** 标题页；说明之前多数失败是按键太短 + 焦点。
- 单场比赛菜单这一帧选项区仍是黑/未出现（可能还在过渡，或 depth/状态），
  未看到 Start Race。
- 新增 `tools/research/sendscan.py`（scancode + 0.35s 按住）用于可复现的
  前台按键测试。
- 下一步：用 IDA 找 Start Race 触发；或先修单场比赛菜单选项的绘制/深度。

## Round 7：菜单全屏 + 单场比赛入口

- 按用户要求，前菜单也改成 **全窗口拉伸**（不再 4:3 pillarbox）；800x600 内容
  填满 1920x1080，不再有左右黑边。
- 仍然走 **Single Player Arcade**，不走 Career（避免买车流程）。
- 输入仍是最大障碍：keybd_event 按住 0.5s 能进 game setup/跳过片头，但在
  800x600 菜单里 Up/Down 会偶发落到 Credits/Career；需要 IDA 找 Start Race
  触发，或真实前台键盘。
- 下一步：直接调用/补丁 Start Race，进 Single Race 赛道。

## Round 8：显示策略按用户修正

- 菜单/片头：**保持 4:3 长宽比**，缩放到**满高度**，左右留黑（pillarbox）；
- 比赛：16:9 全宽；
- 游戏窗口本身是 1920x1080 无边框（GetClientRect 1920x1080），黑边来自 pillarbox 而不是窗口；
- 当前代码按 mode 宽高比自动选择：800x600/640x480 → pillarbox；1280x720/1920x1080
  等 → 全宽。

## Round 9：显示策略（不拉伸）与 4K 模式

- `present` 改为**永远保持源宽高比**：
  - 4:3 前菜单 → 满高度 + 左右黑（pillarbox）；
  - 16:9 比赛 mode → 满窗口；不再做任何非等比拉伸。
- 描述符 mode 表增加 4K 4:3 扩展：`2880x2160 32/16`（46 项），保留零售
  3840x2160 16:9；切换分辨率时 presenter 会重建 swapchain/shadow。
- 注意：游戏 Graphics 的 Screen Size 列表目前只列 4:3 模式；要真正 16:9
  比赛，需要让游戏选到 1920x1080/3840x2160（config 或 Wide Screen 逻辑），
  否则 4:3 模式只能 pillarbox，不能“无拉伸全屏”。

## Round 10：16-bit 模式不能直接删（实测会 abort）

按用户要求尝试去掉 16-bit 显示模式，三种方案都实测：

1. 只保留 23 个 32-bit 模式 → 游戏 abort；
2. 保留 44 槽但把 16-bit `is_active=0` → 游戏 abort；
3. 44 槽全部换成 32-bit（无 16-bit）→ 游戏 abort。

恢复**零售精确 44 模式表（含 16-bit）**后游戏稳定、pageflip 正常。结论：
当前 nfs4.exe 的模式索引/选择逻辑依赖 16-bit 槽位，驱动不能单方面移除；
要“UI 不显示 16-bit”必须改游戏侧逻辑或做菜单补丁，不能只改 descriptor。

另外：进程级 `SetProcessDpiAwarenessContext` 也会让游戏 abort，已回退；4K 物理
像素需要更早的 DPI 设置或线程级方案，后续再做。

## Round 11：菜单/比赛入口测试

- 建立了可写测试副本（DATA junction，SAVEDATA 可写，`NoMovies=1`），
  游戏能稳定跳过 MAD、进入 800x600 菜单。
- 尝试用本地 MENUS 覆盖 + 修改 SETUP.MNU 直接进 Single：
  - 全量 MENUS 副本可加载；
  - 把第一个按钮 `nextmenu` 改成 main 或用最小 SETUP 菜单，游戏仍停在按钮页，
    Enter 不触发（menu 状态/默认焦点不完整），暂不采用。
- 结论：进赛道仍受输入/DirectInput/menu 状态阻塞；测试副本已恢复为
  DATA junction + 原 MENUS，避免破坏。
- 下一步：用 IDA 找 SETUP/Main menu 的激活逻辑，或直接调用 racenow。

## Round 12：autorace / 直接触发 racenow

- 用 IDA 找到菜单动作：
  - `sub_47EE80(menu, "racenow")` 返回 Race Now 按钮；
  - `sub_4ACA70(button, 13, 13)` 是菜单 Enter 处理，racenow 分支会设置
    `dword_7C4D3C` 或调用 `sub_516730`。
- 在 DLL 里加了测试用 `NFS4_AUTORACE=1` 线程，用内联汇编按 usercall
  寄存器调用这两个函数，轮询当前菜单。
- 实测线程能启动，但没有找到 `racenow` 按钮；尝试直接写 `dword_661A0C`
  切换到 `dword_7C4B94` 菜单状态也没有可见效果（说明菜单对象/状态不是简单
  换指针）。
- 没有改动默认行为（只有 NFS4_AUTORACE 时启用）。

## Round 13：菜单状态机

- 找到菜单切换核心：
  - `dword_661A08` = 当前菜单 id（1/2/3 = 单人/双人/网络，4 = 前端）；
  - `sub_443FE0` 根据 id 设置 `dword_661A0C = &dword_7C4B40` 或 `&dword_7C4B94`，
    并调用 `sub_443E20` 配置 `racenow`/Car Select 按钮；
  - `sub_444190(a1)` 是入口：`a1` 是菜单对象，内部调用 `sub_443FE0`。
- 但 `sub_443FE0` **只配置按钮**，不加载 MNU 文件；要真正切到 single race 菜单，
  还需菜单加载器把 MAIN.MNU 的按钮加载进全局表。
- 直接写 `dword_661A0C`/`dword_661A08` 不够；需要找到 nextmenu 的 MNU 加载路径
  （`sub_4ACA70` 返回码 → 引擎加载 nextmenu）。
- 比赛仍未进入。

## Round 14：MNU 加载器与 autorace

- 找到 MNU 加载器 `sub_48F190`：读取 `%s.mnu`，把按钮填进
  `dword_68DB34` 全局表，并处理 `nextmenu`。
- autorace 增加测试路径：`sub_48F190("main", reload=1, buffer, 1)` →
  设置 `dword_661A08/661A04=1` → `sub_443FE0(&dword_7C4B40)` →
  再找 `racenow`。
- 实测 autorace 第一次轮询读到 `dword_661A0C = 0`，之后没有加载日志；
  说明当前菜单指针不是这个全局，或菜单还没写入它。autorace 仍只在
  `NFS4_AUTORACE=1` 时启用，默认无影响。
- 比赛仍未进入。

## Round 15：前端菜单不是 661A0C 层

- 鼠标 `WM_MOUSEMOVE`/`WM_LBUTTONDOWN` PostMessage 能改变右侧预览（hover 被处理），
  但不能激活按钮；游戏按钮的点击/键盘状态走 DirectInput，注入键/鼠标不触发。
- autorace 轮询的 `dword_661A0C` 在游戏 setup 阶段是 0，说明这组
  `sub_443FE0/sub_4ACA70/racenow` 是**比赛内/pause 菜单**层，不是前端 SETUP 层。
- 前端 SETUP 菜单使用另一套状态/输入处理；下一步应从 `kMenuSETUPGameSetu` /
  `SETUP.MNU` 的 text/codelink xref 找到前端按钮处理函数，而不是继续改 661A0C。

## Round 16：前端按钮回调表

- 前端 codelink 回调表在 `0x5B8680`，每项 16 字节 `{codelink, 0, callback, 0}`：
  - `SETUP_CIRCUITRACING` → `0x4A17D0`（Career 设置）；
  - `SETUP_CONNECTPLAYERS` → `0x4A1380`；
  - `SETUP_LOADBUTTON` → `0x4A06B0`；
  - `sub_4A17D0` 调用 `sub_4A1670`。
- `B01`/`B02`（Single/Split）在表里没有专用回调，是**纯 nextmenu 按钮**
  （`nextmenu=main`/`mainsplt`），所以必须走前端 nextmenu 加载路径。
- 这解释了为什么直接调用 `racenow`/`dword_661A0C` 没有用：那是比赛内菜单层；
  前端 Single 需要先加载 MAIN.MNU 并切换前端菜单状态。
- 下一步：从 `0x5B8680` 表/`B01` 按钮找到前端 nextmenu 加载函数，
  再调用 `sub_48F190("main", ...)` + 前端状态切换。

## Round 17：全局按钮表里有 racenow，但直接调用会 abort

- 不依赖 `dword_661A0C`，直接扫描全局按钮表
  `dword_68DB34 + i*280`、codelink 在 `dword_68DB4C + i*280`：
  - 找到 `racenow`，button=`0x68ea84`，kind=6；
- 调用 `sub_4ACA70(button, 13, 13)`：
  - 玩家数 <2 时返回 **6**；
  - 手动把 `dword_7C4BEC=2` 后返回 **0**；
  - 但无论 6 还是 0，直接调用后游戏都会 **Abort**。
- 结论：`sub_4ACA70` 必须在菜单引擎的调用栈里执行，返回值要交给引擎处理；
  从 DLL 线程裸调用会破坏菜单状态。autorace 仍只在 NFS4_AUTORACE 时启用，
  默认不影响游戏。
- 下一步：找调用按钮 +72 回调的菜单引擎函数，让它处理返回码，而不是裸调用。

## Round 18：前端菜单引擎

- 找到前端菜单状态机：
  - `dword_72939C` = 当前前端菜单对象；
  - `sub_4927B0` / `sub_492FF0` 是前端主循环，处理返回码 3/4/5/6/10/11；
  - `sub_490D60(menu,key)` 调按钮 `+72` 回调并返回码；
  - `sub_492FF0` 的 `case 5` 才是 nextmenu 加载：读按钮 `+96` 的菜单名，
    查 `dword_68C884`，把 `dword_72939C` 切到 `unk_68C870 + 48*i` 并初始化。
- 直接 `sub_48F190("main")` + 把 `dword_72939C` 设为 `0x68c870` + `sub_4920F0`
  会 abort：菜单对象/引擎上下文不能从外部线程裸切换。
- 全局按钮表里有 racenow，但裸调 `sub_4ACA70` 也会 abort。
- 结论：必须让前端引擎自己处理 nextmenu/racenow 返回码；外部直接调用不安全。

## Round 19：自动输入不可行，需人工按一次

- DirectInput 忽略注入键/鼠标；`PostMessage` 只改变 hover 预览，不激活按钮；
- 直接调用前端菜单引擎（`sub_4920F0`、`sub_4ACA70`）会 abort；
- 因此“自动从菜单进 Single Race”在当前约束下不可实现，需要真人用键盘/鼠标操作一次。

人工验证步骤（测试副本，不改原版）：
1. `set THRASH_DRIVERNAME=D:\GitHub\nfs4\target\i686-pc-windows-msvc\release\nfs4_thrash_driver.dll`
2. 运行 `build\game_test\nfs4.exe`（NoMovies=1，直接进菜单）；
3. 真键盘：Down 到 **Single Player Arcade**，Enter；选车/赛道后按 Race Now/Enter；
4. 如果崩溃/黑屏，把 `build/thrash_driver.log` 最后 50 行发给驱动侧。

驱动侧已完成的：33 导出、Win32 swapchain、800x600/4K mode 表、4:3 宽高比、
MAD patch、软件光标、z-buffer、CPU 光栅器、测试副本。

## Round 20：逆向零售 vulkana.dll，修复 mode 表与 4K 列表

`vulkana.dll.i64`（base 0x10000000）确认的事实，与之前的假设不同：

### 1. 模式表（0x1008F120，stride 40）
- `THRASH_about` 构造 descriptor：mode_count=44，modes=&0x1008F120，
  caps=289，texture_formats=34，unknown=10，max_simultaneous=8。
- 44 项真实布局：
  - mode 0 全零；
  - mode 1=640x480 32，mode 2=800x600 32，…，mode 18=3840x2160 32，
    mode 20=7680x4320 32；
  - mode 21..40 是同一尺寸的 16-bit；
  - mode 41=3840x1080 32，42=5120x1440 32，43=3840x1080 16。
- `THRASH_about` 还会强制 mode1=640x480，并把所有模式 entry 的
  dword6 从 2 改成 3。
- **含 16-bit 项与“游戏只显示 32-bit”不矛盾**：零售 descriptor 里确实有
  16-bit 槽位，游戏的 Screen Size UI 自己滤掉 16-bit、只列 32-bit。
- 之前 `cd9409f` 提交把表整体右移了一格（mode0=640、mode1=800、4K 在 17），
  这就是“4K 消失、菜单从 640 4:3 变成 800”的根因。现已恢复零售真实表，
  mode1=640x480（菜单 4:3），3840x2160 回到 mode18。

### 2. 零售驱动会改 nfs4.exe（sub_1001D960）
`vulkan.ini [Display] Widescreen=1` 时零售驱动改三条指令：
- 0x51A4AF：菜单下拉 4:3 检查，`0F 84 ...` → `E9 ... 90`（总是 jmp）；
- 0x51A677：模式查找 4:3 检查，同样改 jmp；
- 0x51A4DA：VRAM 分辨率上限，`0F 8F ...` → 6 个 NOP。
这就是 16:9/4K 进入 Screen Size 列表的入口；我们的驱动之前没移植。
现已移植到 `patches.rs`，启动日志可见 3 条 retail-patch applied。
- 零售还清 Z-buffer/Headlights 的 disabled 位，并给配置分辨率查找装
  tie-breaker（`sub_10001510` 包装 `sub_51A530`），尚未移植。

### 3. 显示策略（sub_100042B0 / THRASH_setvideomode）
- 读 `vulkan.ini [Display] Widescreen=1、FrontEndStretch=0`；
- 默认主菜单 4:3，race 用原生宽屏（不是拉伸）；
- `THRASH_setvideomode` 用 mode 表 index，并对 `a1==2/4/20` 或
  width*3 > height*4 走 native wide，`FrontEndStretch` 仅在 mode1=640x480
  时启用；我们的 present 目前只是按源宽高比 fit，需要后续按这套状态对齐。
- `THRASH_init` 的 `sub_10021E40` 实际是日志初始化，不是 DPI 设置；
  DPI/4K 物理窗口还需继续找。

### 4. 键盘时间
- keylog 有秒级时间戳与前台 PID/窗口标题；游戏 focused 按键记录到
  PID 11368/17224（如 273.605 Left、274.795 Down、276.483 Enter 等）。
- 之前看的是聊天的 PID 14704，误以为没录到；后续按 PID 过滤，
  并在驱动日志加时间戳，按“等菜单就绪再发键”的方式复现。

## Round 21：鼠标（对照零售驱动）

- 零售 vulkana.dll **没有** ShowCursor / SetCursor / LoadCursor，也不在画面里画软件箭头；
  菜单使用 Windows 原生光标。
- 零售只 hook 了 nfs4.exe IAT 的 `SetCursorPos`（0x58F7EC -> sub_100065B0）：
  仅在 legacy race widescreen 时把游戏坐标映射到 HUD 区域再做 `ClientToScreen`；
  主菜单/普通模式直接透传。
- 我们之前同时 `ShowCursor(1)+SetCursor` 并在 shadow 里再画一个软件箭头，会导致
  双光标/位置错位；现已移除两者，只保留系统光标。
- 后续：需要时可移植 SetCursorPos IAT 的 race cursor warp（原生 16:9 不需要，
  legacy 4:3 widescreen 才需要）。

## Round 22：Alt+Tab 与单光标

- 零售 sub_10024890（THRASH_window 调用）会：
  - 清 exstyle 的 WS_EX_TOPMOST 位并加 WS_EX_APPWINDOW（`ex & 0xFFFBFF77 | 0x40000`）；
  - `SetWindowPos(HWND_NOTOPMOST, SWP_NOSIZE|NOMOVE|NOACTIVATE|FRAMECHANGED)`；
  - 日志 "Enabled Alt+Tab/Desktop access"。
- 我们之前用 Python `SetWindowPos(HWND_TOPMOST)` 把窗口置顶；已移除。驱动现在在
  present_shadow 里按零售方式清 topmost/appwindow。实测 exstyle=0x40000、无 topmost。
- 鼠标：游戏运行时 `GetCursorInfo.flags=0`，说明**游戏自己隐藏了 Windows 光标**，
  retail 驱动不 ShowCursor，而是由游戏/后端绘制光标。之前同时 ShowCursor + 软件箭头
  是双光标；后来完全删除后变成没有光标。现在恢复**单个软件光标**：
  - 不调用 ShowCursor/SetCursor，系统光标保持隐藏；
  - 软件箭头按 present 的同一 aspect-fit 映射到内容区（4:3 pillarbox / 16:9 / 4K）；
  - 屏幕尺寸约 32px，随 engine canvas 缩放。

## Round 23：全面逆向报告（先读再做）

- 已基于 `re/decompiled/vulkana/all/`（1525 个函数）和游戏侧反编译源码完成系统性
  阅读，报告见 `docs/VULKANA_SOURCE_REPORT.md`。
- 结论摘要：
  - 零售是「Vulkan GPU 渲染器 + nfs4.exe 补丁/hook + 输入/窗口兼容 + 诊断」五层；
  - 42 个导出中 NFS4 解析 33 个，当前 Rust 正好提供这 33 个；9 个额外导出 NFS4 不用；
  - 模式表/descriptor/about 已按零售还原（mode1=640，4K=18，8K=20，16-bit 槽位保留）；
  - 显示 patch：菜单/模式 4:3、VRAM 限制、Z/Headlights、配置分辨率 tie-breaker；
  - 输入：驱动不画光标，只 hook DirectInput/race mouse/SetCursorPos；菜单光标由游戏
    ShowCursor/SetCursor 管理；
  - 当前 Rust 是 CPU 光栅器，不是零售 GPU 管线；这是比赛黑屏/4K/性能/逐帧兼容的
    核心结构差异；
  - MAD 只移植了 CPU primary surface 和 presenter，缺少 16 MiB stream/refill、
    三个 stream guard、surface 全局读取。
- 后续不再做局部盲改；先按报告 §11 分阶段对齐，再进入目标 2。

## Round 24：按逆向源码切到 ash GPU 后端

- 用户要求：按 `docs/VULKANA_SOURCE_REPORT.md` 彻底重做，Vulkan 必须走 GPU 硬件/特性，
  继续用 `ash` 封装。
- 已将 `nfs4-gfx` 的 ash Renderer 接出 Win32 原生 HWND surface：
  - `nfs4-gfx` 增加 feature `sdl`（默认），驱动依赖时关闭 SDL3；
  - `Renderer::new_win32(hwnd, w, h)` / `ThrashDriver::new_win32`；
- 新增 `crates/nfs4-thrash-driver/src/gpu.rs`：
  - 用 `VK_KHR_win32_surface` 创建真实 swapchain；
  - 视频模式作为逻辑画布，按窗口 client 做居中 aspect-fit（4:3 菜单 pillarbox，16:9 铺满）；
  - 顶点 x/y 缩放到逻辑 viewport；clear/draw/texture/state 走 GPU；
  - 纹理按 P8/R5G6B5/R5G5B5/R4G4B4/A1R5G5B5/R8G8B8/A8R8G8B8/A4L4 转 RGBA 后上传 GPU；
  - THRASH 的 clearwindow/pageflip/setstate/settexture/talloc/tupdate/treset/draw* 已在
    GPU 后端接管；CPU 代码保留为未初始化时的 fallback。
- 零售 32 位游戏实测：`gpu: Vulkan renderer ready ... surface=1920x1080 mode=640x480
  viewport=240,0 1440x1080`；菜单已经由 GPU 渲染（截图 build/recon/gpu_first.png）。
- 下一步：GPU 状态/特性对齐（alpha test/fog/纹理 stage）、窗口/WindowMode、输入/光标、
  MAD；旧 CPU 光栅器最终删除。

## Round 25：GPU 状态/贴图修正

- GPU 后端已能渲染比赛（实测进入 Celtic Ruins，出现赛道/天空/城堡/计时 HUD），
  但暴露两类问题：
  1. 菜单/预览贴图平铺：默认 sampler 用了 REPEAT；游戏状态 13 基本都发 CLAMP。
     已把默认 sampler 改 CLAMP_TO_EDGE，并把 state 7 接到 point sampler；
  2. 比赛 HUD 缩放错误：零售 `sub_1001B4A0` 安装的 race UI viewport / HUD stage
     viewport / HUD 4:3 reflow 四个 hook 尚未移植；native 16:9/4K 下 HUD 会按原生
     4K 坐标显示，导致巨大/遮挡。
- 已对齐 GPU alpha test / fog / texture filter 状态映射：
  - state 36 = alpha test ref（0 关闭），state 64 = alpha function（0..7 映射 1..8）；
  - state 14/15/21/22/23 = fog density/color/mode/near/far；
  - state 7 = min/mag filter point/linear。
- 鼠标光标：驱动不画光标；`GetCursorInfo.flags=0` 时是游戏自己隐藏系统光标。
  GPU 后端会渲染游戏通过 THRASH 画的软光标（在 Graphics 菜单截图已看到箭头）；
  当前不再有驱动的巨大箭头。
- 下一步：移植零售 race UI/HUD viewport/reflow hooks；GPU cull/blend preset/address
  state；MAD；DPI/WindowMode。

## Round 26：菜单贴图/混合，MAD 诊断

- 复现并回退了一个回归：把 THRASH format 7 当成 A4R4G4B4（高 4 位 alpha）会让菜单高亮呼吸底纹、游戏光标全部消失；按 `docs/THRASH_API.md` 恢复为 R4G4B4（alpha=255）后，菜单高亮/光标重新出现。
- 启用 GPU cull（state 2：1=cull CCW，2=cull CW）和 blend preset（state 56/104）、depth write 别名（57/106）；这些是零售 pipeline 状态组合的一部分。
- 片头诊断：
  - 测试副本 `nfs4.ini` 的 `NoMovies=1` 是之前为跳过 MAD 手工设的；现在已恢复过 `NoMovies=0` 测试。
  - 补上了 16 MiB stream/backing 补丁（0x4E8EDA/0x4E8EFA），但引入 CPU GDI/GPU 修改后片头仍然花屏/黑屏，说明我们还没正确复刻零售 `sub_1001F340` 的 CPU frame presenter（YUV422 源 + 目标 surface 全局）。
  - **当前测试副本临时保留 NoMovies=1**，避免花屏；下一步按零售 `sub_555C10/sub_56070C` 的 YUV→RGB565 目标格式，把 MAD 帧上传到 GPU swapchain，再恢复 NoMovies=0。

## Round 27：菜单贴图 alpha 结论（源码对照）

零售 `vulkana.dll` 的 `sub_10031E10` 纹理上传转换给出了两个 THRASH 格式的真实 alpha 语义，之前文档/CPU 路径都漏了：

- **format 3**（`sub_10031E10` case 3/5）：16 位字按 `R5G5B5` 解码，**bit15 进入 alpha**（等价 A1R5G5B5，而不是全不透明）。这解释了黑底块、菜单背景缺失和游戏软件光标不显示。
- **format 7**（case 7）：高 4 位通过 nibble 复制进入 alpha，即 **A4R4G4B4**；菜单 32×32、横向拉伸到 384×32 的白色“呼吸”条就是 alpha 遮罩。按 R4G4B4 不透明渲染会变成硬白条。

两项按 retail 转换路径实现后，菜单：蓝色背景/预览车恢复，选中项为柔和白色呼吸底纹，游戏自带光标可见，无需驱动 `ShowCursor` hack。已删除临时的 `ShowCursor/GetCursorInfo` 代码与逐帧 trace 代码。

## Round 28：菜单软件光标

- 源码确认 `sub_54E920/sub_54EAD0/sub_54E220` 会按全屏/激活路径隐藏 Win32 光标；零售驱动自身不画光标。
- 但零售的激活路径（WA_CLICKACTIVE）在当前全屏+无边框窗口下没有产生，游戏自己的光标不会恢复。为了不让菜单丢失鼠标，GPU 后端在菜单帧末尾按 **物理鼠标的客户端坐标** 绘制一个小号 NFS4 风格箭头（16×16 alpha 纹理，屏幕约 32px），只作用于 4:3 菜单；竞速模式保持游戏自己的光标逻辑。
- 这避免了之前 `ShowCursor`/`SetCursor` IAT/SystemCursor hack 造成的 Windows 箭头、不跟随鼠标、以及物理鼠标一动光标消失的问题；同时没有改游戏输入坐标和状态。

## Round 29：菜单光标修正（两套“鼠标”分开）

- 截图确认：键盘导航时出现的浅蓝箭头是**游戏的菜单选择指示器**（THRASH 软件箭头），不是鼠标指针；物理鼠标对应的是 Win32 光标。
- 之前把驱动绘制的额外小箭头叠加上去是错的，已经删除（撤销 e9457cd 的光标 overlay）。
- 物理鼠标消失的源码原因是 `sub_54E920/sub_54EAD0` 隐藏系统光标，且 `sub_54DCE0/sub_55CAA0` 通过 SetCursorPos 把系统指针拉回被 clamp 的 640×480 坐标。
- 现在驱动在 4:3 菜单只做三个 IAT 兼容 hook：ShowCursor 强制显示、SetCursor 恢复 IDC_ARROW、SetCursorPos 忽略游戏的全屏菜单拉回；竞速模式全部透传。这样键盘选择箭头仍由游戏画，物理鼠标使用独立、可见且可自由移动的 Windows 光标，不会再多出一个箭头。

## Round 30：按零售输入链路修菜单鼠标

- 源码确认菜单里的浅蓝箭头是游戏自己的光标绘制（MOUSE.FSH / `sub_5384D0` / `sub_46CFD0`）；早期驱动叠加箭头是错的。
- 物理鼠标链路：DirectInput `GetDeviceData`（vtable +40，`sub_10005D30`/`sub_10005900`）→ `sub_46D730` 累加 `dword_689510/514` → `sub_511270` 设 `dword_829060` → `sub_46CFD0`/`sub_5384D0` 绘制；`sub_4EC710` 把键盘选择映射为同一光标坐标。
- 零售的关键不是画箭头，而是把 DirectInput 的相对轴数据映射到引擎画布。当前 Rust 已移植：
  - hook `0x689440` DirectInput 设备 vtable+40（`GetDeviceData`）；
  - 菜单模式下保留按键/滚轮事件，把 X/Y 轴事件清零并用真实 OS 鼠标经同一 aspect-fit viewport 计算绝对 native cursor，写入 `dword_689510/514`、`dword_829060`；
  - hook `SetCursorPos`（`0x58F7EC`）：菜单不再让游戏把 OS 指针拉回 640×480；
  - 竞速模式直接透传，后续再按零售 `sub_10006230` 做 race 映射。
- 不再画任何额外箭头，也不再强改 `ShowCursor/SetCursor`；驱动只喂游戏自己的光标输入。游戏必须处于前台（先点一下游戏窗口）DirectInput 才会更新。

- 追加：`physical_canvas_pos` 不再要求游戏已前台，只要游戏轮询 DirectInput 就按真实鼠标映射；叠加软件箭头已彻底移除（驱动只喂游戏自己的光标路径）。若菜单静止不变，先点一下游戏窗口让 DirectInput 获得前台。

- 修正“键盘也不能动/坐标被锁死”：absolute mouse mapping 改为**输入所有权 latch**——按下菜单键即切换 keyboard 模式（透传，由 `sub_4EC710` 定位同一游戏光标）；检测到真实 OS 鼠标位移才切回 mouse 模式并写 native cursor。这样键盘选中项不会被下一帧的鼠标映射覆盖。

## Round 31：菜单鼠标根因 = 进程 DPI 感知

- 现象：菜单里鼠标光标偶尔一闪、基本不显示；键盘可移动选择箭头。
- 实测（驱动内探针，`THRASH_INPUT_DEBUG=1`）：
  - 光标精灵每帧都在画：`dword_8ADBF4=0`、`dword_8ADC00=0`、`dword_8ADA84=1`、贴图句柄 4098 存在；
  - 绘制位置 `dword_821B30/821B34` == native cursor，而 native 长期被钉在 `(640,480)`（画布右下角，屏幕外）→ “偶尔一闪”。
  - `GetDeviceData` 返回的事件是**绝对客户区坐标**（`[ofs 0 = 320][ofs 4 = 240]`），而 `sub_46D730` 按**相对增量**累加并 clamp 到 640×480 → 一次即撞上限。
- 根因：**进程不是 DPI 感知**。Windows 10+ 对 DPI-unaware 进程通过 DWM 缩放输入，DirectInput 鼠标因此报绝对坐标。零售 `vulkana.dll` 在 `THRASH_about`（`sub_1001DDB0` → `sub_1001DC20`）里就设置了 DPI（`SetProcessDpiAwarenessContext(-4)`，失败回退 -3/`SetProcessDPIAware`），早于游戏创建窗口。
- 修复：Rust `about()` 里调用 `win32::ensure_dpi_aware()`（与零售同一时机、同一 API 顺序）。修复后 native cursor 恢复跟随（实测 `(184,291) → (240,2) → (270,95)`），MOUSE.FSH 光标出现在画面内并跟随鼠标。
- 其它对齐：呈现模式回到零售默认 FIFO（`MailboxPresentation=0`）；前端输入保持纯透传（`sub_10005E30` 只在 race 条件装 hook）；并按 `sub_46EF20` case 17 的设备实例补做 `SetCooperativeLevel(DISCL_EXCLUSIVE|DISCL_FOREGROUND=5)` + `Acquire`。
