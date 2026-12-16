# 专项：用我们自己的 32/64 位 THRASH 显示驱动替换零售 `vulkana.dll`

> 目标：**一套核心代码，两套二进制**。
> - 32 位：`vulkana.dll` 的替代品，导出零售 `nfs4.exe` 解析的 33 个
>   `_THRASH_*@N`，通过 `THRASH_DRIVERNAME` 加载，进入赛道开圈。
> - 64 位：同一套核心的 64 位库/驱动，供我们自己的 64 位引擎使用。

## 0. 先定的简单目标（R1 验收）

1. 两个目标都能编译：`i686-pc-windows-msvc` 与 `x86_64-pc-windows-msvc`。
2. 32 位 PE 的导出表包含 33 个精确名字（含 `@N`）；64 位库导出同语义的 `THRASH_*`。
3. 64 位宿主能调用 `about/init/setvideomode/lockwindow` 并读到合法 descriptor/lock。
4. 32 位 DLL 能被零售 `nfs4.exe` 加载（至少不崩、日志可见），随后补 Vulkan 窗口/呈现。

“能跑完一圈”是 R2/R3 的验收；100% 一致是后续逐项对齐，不在 R1 承诺。

## 1. 运行方式（不改 `E:\NFS4`）

零售加载器支持环境变量覆盖（`0x55A9A0`）：

```bat
set THRASH_DRIVERNAME=D:\GitHub\nfs4\build\thrash32\vulkana.dll
E:\NFS4\nfs4.exe
```

`THRASH_DRIVERNAME` 直接给出 DLL 全路径，不需要改 `nfs4.ini`/`thrash.ini`。
32 位 DLL 必须与游戏同位数；`vulkan-1.dll` 用系统的 32 位 loader。

## 2. 双 ABI 策略

| | 32 位（零售） | 64 位（我们） |
|---|---|---|
| 二进制 | `cdylib` `vulkana.dll` | `rlib` + `cdylib` |
| 调用约定 | `extern "stdcall"` | `extern "C"`（x64 stdcall 同 C） |
| 导出名 | `_THRASH_setstate@8` 精确 | `THRASH_setstate`（无 `@`） |
| 指针/句柄 | `usize` = 4 B | `usize` = 8 B |
| descriptor | 208 B，32 位指针字段（与零售同布局） | 64 位自然指针布局 |
| 纹理句柄 | 小整数 opaque | 指针/整数 opaque |

同一份 `lib.rs`/`core`/`vk`，用 `#[cfg(target_arch)]` 生成导出包装；业务函数是
`pub unsafe fn ..._impl`，两套包装都调用它。64 位宿主也可以直接依赖 `rlib` 调 Rust API。

## 3. 驱动架构

```
crates/nfs4-thrash-driver/
  src/lib.rs       导出包装（32/64）、descriptor、全局状态
  src/core.rs      THRASH 状态机：state、clip、纹理表、lock 影子缓冲、batching
  src/vk.rs        Win32 HWND → VkSurfaceKHR → swapchain/pipeline/draw
  src/abi.rs       32/64 共用的类型与常量
  shaders/thrash.wgsl  与 nfs4-gfx 共用（32 B RVX、雾/alpha/gamma）
  build.rs         naga 离线编译 SPIR-V
```

- 窗口：零售自己创建窗口；驱动用 `EnumWindows` + `GetWindowThreadProcessId` 找到游戏
  HWND，`vkCreateWin32SurfaceKHR`；`window@4` 记录 index。
- `lockwindow`：持久 32 位 BGRA 影子缓冲（`Data/Stride/Format=6/W/H`）；`unlockwindow`
  上传到 swapchain image；`readrect/writerect` 直接在影子缓冲上拷贝。
- 顶点：游戏提交 32 字节 RVX（像素空间 x/y/z/rhw/color/spec/u/v）；驱动把像素转 NDC，
  用 `thrash.wgsl` 的路径绘制；同时保留 40 字节 Rvx 扩展接口。
- 状态：`setstate/getstate` 与 `nfs4-gfx` 的 `ViewStateKey`/雾/alpha/gamma 对齐。
- 纹理：`talloc` 返回 opaque handle；`tupdate` 创建/更新 VkImage；`settexture` 绑定。
- 呈现：`pageflip` 提交并 present；`clearwindow/clip/sync/flushwindow` 按零售语义。

## 4. 阶段

| 阶段 | 内容 | 验收 |
|---|---|---|
| **D0** | 双目标 crate、33 个导出、descriptor、64 位宿主 | 两个 PE 构建成功；导出名/字节数正确 |
| **D1** | Win32 窗口 + Vulkan instance/device/swapchain + clear/present | 零售能加载并显示清屏颜色，不崩 |
| **D2** | lockwindow 影子缓冲、clip/clear、read/write、pageflip | 菜单/HUD 2D 能出现 |
| **D3** | 纹理 talloc/tupdate/settexture、状态机 | 赛道/车贴图出现 |
| **D4** | 全部 draw 路径（trimesh/quadmesh/tri/quad/strip/fan） | 3D 画面正确，能进赛道 |
| **D5** | 时序/呈现/输入、跑圈 | 用户开完至少一圈 |
| **D6** | 与零售逐帧对照 | 100% 一致 |

## 5. 纹理是怎么提交给 GPU 的（为什么 dump 里不是每张都线性）

零售 `vulkana.dll` 的路径：

```
FSH (8-bit/paletted) --game decode--> RGBA 像素 --_THRASH_tupdate-->
  CPU staging (mapped) --vkCmdCopyBufferToImage--> VkImage (OPTIMAL, device memory)
  --settexture / vkCmdBindDescriptorSets--> shader sample
```

- `sub_10031E10`（`re/decompiled/vulkana/all/10031E10_sub_10031E10.c`）每次 `tupdate`
  都 `vkCreateBuffer` 一个临时 staging、`vkMapMemory`、逐行写入、`vkCmdCopyBufferToImage`
  到 `tiling=OPTIMAL` 的 VkImage，然后释放 staging。
- VkImage 在显存里按驱动 tiling 排布，**不是**行主序 RGBA；进程 dump 即使包含这块内存，
  也不能按行匹配。
- 抓帧 XML 只有一个 `vkCreateBuffer`（4 MB 顶点环），纹理上传的 staging 很可能复用
  这块映射内存/驱动内部 staging；上传完成后内容被下一张覆盖。
- 因此 `ready1.bin` 里能按线性 RGBA 找到的是**仍驻留在 CPU 侧的纹理缓存**：
  1131（MAE 0.2）、1579（0.0）、7049（0.0），以及 `0x9E40000` 最后上传的 256×256
  staging 页；其余 64×64/128×128 在 dump 时不是线性 RGBA（tiled/已释放/仍在 FSH 源）。
- 这不是“内存里没有纹理”，而是“**没有全部纹理的线性 RGBA 副本**”；驱动在运行时从
  `tupdate` 直接拿像素，不依赖 dump 里的纹理副本。

## 6. 当前状态

- R1 已完成：双目标 crate、33 个精确 `_THRASH_*@N` 导出、32 位 descriptor=208 B、
  64 位 descriptor=240 B、64 位宿主调用 `about/init/setvideomode/lockwindow` 通过；
  32 位 PE 的 33 个导出名已用 `llvm-readobj` 核对。
- 下一步：D1 的 Win32 surface/swapchain 与 clear/present；`THRASH_DRIVERNAME` 运行入口已就绪。

## 7. 第一阶段结果：32/64 位驱动各显示一次 dump，三方比较

实现：把精确的 dump 重放器放进 `nfs4-thrash-driver::replay`，由同一个 core 的
32 位/64 位构建各编译一次；32 位用 i686 宿主、64 位用 x86_64 宿主，都通过
`Renderer` 代码路径（`replay::render`）输出 3840×2160 PNG。

```bash
# 64 位驱动核心
cargo run -p nfs4-thrash-host -- --replay build/frame/ready1/manifest.json build/recon/thrash64.png

# 32 位驱动核心
cargo build -p nfs4-thrash-host --target i686-pc-windows-msvc --release
target/i686-pc-windows-msvc/release/nfs4-thrash-host.exe   --replay build/frame/ready1/manifest.json build/recon/thrash32.png
```

结果：

| 比较 | 结果 |
|---|---|
| 32 位 vs 64 位 | **逐字节相同**（MAE 0，max 0） |
| **32 位 vs 零售 4K** | **逐字节相同**（MAE 0，max 0，SHA-256 一致） |
| **64 位 vs 零售 4K** | **逐字节相同**（MAE 0，max 0，SHA-256 一致） |
| 32 位/64 位 vs `thumb1.png`（2048） | 2.554 / SSIM 0.99313，**仅缩略图重采样差**，不是渲染差 |

4K 零售参考的取法：用 RenderDoc replay 打开 `ready1.rdc`，移动到
`vkQueuePresentKHR` 事件（eventId 1278），保存交换链 image `ResourceId::4447`
（3840×2160，B8G8R8A8）。脚本：`tools/frame_recon/rdc_save_4k.py`。

四张 RGB 缓冲的 SHA-256 完全一致：

```
0b4aaf744b2467d8c23f4ec7ecc5225b17d5d421a10fa295082e9927fd931c6d
```

因此**这一帧的 32/64 位驱动输出与零售 4K 原图逐像素相同**；之前的 2.554 只是拿
2048×1152 缩略图比较时引入的缩放误差。
| 差异热点 | 仅 HUD 细字/网格的 4K→2048 重采样边缘；无缺 draw/缺纹理 |

三方对照图：`docs/images/thrash_dual_compare.jpg`（左上原版 thumb1、右上 32 位、左下 64 位、
右下 32 位与原版的 4× 差异）。

**逻辑关系**：A=32 位输出，B=64 位输出，C=零售 4K 原图，D=2048 缩略图。

- A == B（逐字节）：同一份 SPIR-V、同一张 GPU、同一批顶点/纹理字节。
- **A == B == C（逐字节，4K）**：SHA-256 相同；这是本阶段的真正结论。
- A/B 对 D 的 2.554 只是“4K→2048 缩略图重采样”与“我们的 4K 输出→2048 Lanczos”之间的
  滤波差异，不是渲染差异。之前我说“64 位和原版完全相同”措辞错误；正确说法是
  “64 位与 32 位相同，且两者与零售 4K 原图逐字节相同”。

这一阶段验证的是**同一套驱动 core 的 32/64 位 Vulkan 路径**都能完整显示 dump 帧；
零售 `nfs4.exe` 的窗口/交换链路径（D1）还未接入，因此现在还不要用 `THRASH_DRIVERNAME`
进游戏，下一阶段再做。

## 8. D1 实机进度（32 位 DLL 已能加载并出第一帧）

现状：`THRASH_DRIVERNAME` 指向 `target/i686-pc-windows-msvc/release/nfs4_thrash_driver.dll`
启动零售 `E:/NFS4/nfs4.exe`：

```bat
set THRASH_DRIVERNAME=D:/GitHub/nfs4/target/i686-pc-windows-msvc/release/nfs4_thrash_driver.dll
E:/NFS4/nfs4.exe
```

已验证：

- 零售加载器接受我们的 32 位 DLL，33 个 `_THRASH_*@N` 全部命中；
- 驱动用 `EnumWindows` 找到游戏 HWND，创建 `VK_KHR_win32_surface` +
  1920x1080 交换链（B8G8R8A8_UNORM，format 44），`pageflip` 正常 present；
- 游戏进入片头/菜单路径：`talloc/tupdate` 上传纹理（A4L4、A8R8G8B8、
  R5G6B5 等已转 BGRA），`drawquad/drawquadmesh/drawtrifan` 调用到驱动；
- 驱动内置 32 字节 RVX 的 CPU 光栅器（保留 `x,y,z,rhw,color,specular,u,v` 布局），
  把三角形/四边形写进 THRASH 640x480 shadow，再由 Vulkan blit 到窗口；
  已经能看到 EA / "Need For Speed High Stakes" 片头帧（`build/recon/game_menu.png`，
  未提交）。

还没完成：

- 片头帧的坐标/UV/窗口选择仍有横向重复与拉伸，纹理通道/alpha 仍需核对；
- 3D 的深度、雾、gamma、全部状态和 GPU 批次还没有接；
- 因此**现在还不可玩**，只能看到片头/菜单的早期帧；不要把它当作 100% 验收。

下一步（D2）：

1. 用 `window` 选择区分前台/后台窗口，修掉片头横向重复；
2. 核对 `drawquad` 顶点坐标是 640x480 还是 320x240/1280x960；
3. 把 CPU 光栅器换成 `thrash.wgsl` 的 Vulkan 批次（32 字节 RVX、深度/雾/alpha），
   再进入赛道。

## 9. 片头为什么是黑的（MAD 电影，不是 draw 路径）

零售 `vulkana.dll` 自己的日志把结论写死了：

```
[NFS4_MOVIE] CPU MAD presentation-mode patch unavailable; movies may remain black.
```
（`re/decompiled/vulkana/all/1001EF50__THRASH_init_0.c:106`）

片头是游戏的 **MAD (EA MAD/AVI) 电影**，零售驱动在 `_THRASH_init` 里对
`nfs4.exe` 的 MAD 解码/呈现路径做 **代码 patch**；我们现在的驱动没有这组
patch，所以片头电影保持黑屏，游戏随后进入菜单。它不是 `drawquad`/`tupdate`
路径，因此补纹理格式或光栅器不会让它出现。

短期处理：点一下窗口/按 Enter 跳过电影，菜单和比赛不受影响。
要 1:1 片头，需要把零售驱动的 MAD presentation patch 移植过来（后续专项）。

## 10. 菜单修复（2026-12-16）

已修：

- **R5G5B5 (format 3)**：菜单背景瓦片是 16 位 5-5-5；之前按 32 位读导致横向
  重复/花屏，现已按 2 字节转换；
- **索引 draw 的 count 语义**：`drawquadmesh(count)` 的 `count` 是 **四边形数**
  （每块 4 个索引），`drawtrimesh(count)` 的 `count` 是 **三角形数**（每块 3 个
  索引）；之前当成索引数，菜单文字/背景只画了 1/3~1/4；
- **前菜单 4:3、比赛 16:9**：`setvideomode` 记录宽高比；4:3（640x480）时
  pillarbox，16:9（如 1280x720/1920x1080）时全宽拉伸；交换链先清黑再 blit，
  不再出现右侧残留的旧画面；
- 只有 shadow 非零时才 present，避免用黑帧盖住游戏自己的 2D/电影表面。

当前：菜单文字完整、4:3 显示；比赛 16:9 路径已接，但还没有稳定跑进赛道验证。

## 11. MAD patch 已移植（片头开始出帧，但仍有花屏）

按零售 `vulkana.dll` 的补丁移植：

- `0x4E8117`：`xor eax,eax; mov [0x81EB44],eax`（选择 CPU primary surface）；
- `0x4E8A9D`：把 `call 0x544FC0` 换成一段 trampoline：
  - `push eax` 保存调用方传入的目的 surface；
  - 调用原 `0x544FC0`；
  - `pushfd/pushad` 后调用我们的 `movie_helper(dest)`；
  - `popad/popfd`、`add esp,4`、`ret`。
- 回调已实际触发：日志 `mad frame #n dest=... 320x240 fmt=3`，片头不再全黑。

仍不对：我们从 `dest` 按 **640x480 16-bit** 读取，画面是条带/花屏。说明
CPU primary surface 的 **pitch/format** 还不是这个；`sub_555C10` 的
`a3/a5/a6` 与目的 surface 的关系需要继续用 IDA 核对（下一步）。

另：菜单的鼠标光标被游戏隐藏，驱动在 `init`/每帧调用 `ShowCursor(1)` +
`SetCursor(IDC_ARROW)`，先让系统箭头可见；菜单背景仍是 3D 场景，CPU
光栅器还没有正确深度/状态，所以黑色背景/预览拼接仍未解决。
