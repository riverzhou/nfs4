# 驱动函数逐条审计台账

配合 `docs/DRIVER_AUDIT.md` 使用。台账覆盖 `re/decompiled/vulkana` 的全部 1525 个
函数；未审的条目保留在索引中并标 `PENDING`，不允许当作已审计。

机器可读全量索引（EA/大小/分类/调用边/字符串/API/导出可达）：
`tools/research/out/vulkana_audit_index.json`（由 `tools/research/vulkana_audit_index.py`
生成）。本台账只填逐条阅读后的结论。

状态：`MATCH` / `PARTIAL` / `DIFF` / `MISSING` / `RUNTIME`（CRT/C++ 标准库，
非驱动业务逻辑）/ `PENDING`。

## Batch 1：导出层（已审）

| EA | 函数 | 零售行为摘要 | 我方对应 | 状态 |
|---|---|---|---|---|
| 0x10012280 | `NFS4_GetFrameProbeStats` | cdecl(out,size==80) 写 80 字节探针结构 | 无 | MISSING |
| 0x1001DDB0 | `_THRASH_about@0` | DPI/Widescreen+FrontEndStretch/强制 mode1/补丁/hooks/mode dword6=3/描述符 | `lib.rs::about` | DIFF |
| 0x1001E230 | `_THRASH_clearwindow@0` | load-slide 状态机+多子函数联动 | `lib.rs::clearwindow_impl`, `gpu::clearwindow` | PARTIAL/DIFF |
| 0x1001E540 | `_THRASH_clip@16` | 纯 `return 1` | `lib.rs::clip` | DIFF |
| 0x1001E590 | `_THRASH_createwindow@16` | 日志后返回 1 | 已 Fix-032 导出 stub @16 |
| 0x1001E5B0 | `_THRASH_destroywindow@4` | 日志后返回 1 | 已 Fix-032 导出 stub @4 |
| 0x1001E5D0 | `_THRASH_drawline@8` | →0x100381E0(opaque) | `gpu::draw_line` | PARTIAL |
| 0x1001E600 | `_THRASH_drawlinemesh@12` | →0x10039100(indices) | `gpu::draw_linemesh` | PARTIAL |
| 0x1001E620 | `_THRASH_drawlinestrip@8` | →0x10039060 | `gpu::draw_linestrip` | PARTIAL |
| 0x1001EDC0 | `_THRASH_drawlinestrip@12` | 同 0x10039060 | 无 | MISSING |
| 0x1001E640 | `_THRASH_drawpoint@4` | 日志，返回 1 | 日志返回 1 | MATCH |
| 0x1001E660 | `_THRASH_drawpointmesh@12` | 日志，返回 1 | 日志返回 1 | MATCH |
| 0x1001E680 | `_THRASH_drawpointstrip@8` | 日志，返回 1 | 日志返回 1 | MATCH |
| 0x1001E6A0 | `_THRASH_drawquad@16` | →0x1003B640(savedregs+8 作状态源) | `gpu::draw_quad` | PARTIAL |
| 0x1001E6F0 | `_THRASH_drawquadmesh@12` | 返回地址/栈判定；小批量逐 quad、大批量 0x1003E250 | `gpu::draw_quadmesh` | PARTIAL/DIFF |
| 0x1001E8E0 | `_THRASH_drawsprite@8` | 两角展开 quad | 已 Fix-032 导出，gpu::draw_sprite 展开 quad |
| 0x1001EA30 | `_THRASH_drawspritemesh@12` | 索引 sprite 展开 | 已 Fix-032 导出，gpu::draw_spritemesh |
| 0x1001EC10 | `_THRASH_drawtri@12` | →0x1003CAE0 | `gpu::draw_tri` | PARTIAL |
| 0x1001EC30 | `_THRASH_drawtrifan@8` | →0x1003D310 | `gpu::draw_trifan` | PARTIAL |
| 0x1001EDE0 | `_THRASH_drawtrifan@12` / `drawtristrip@12` | stub 返回 1 | 无 | MISSING |
| 0x1001EC50 | `_THRASH_drawtrimesh@12` | count≥16→0x1003E910，否则逐三角 0x1003CAE0 | `gpu::draw_trimesh` | PARTIAL/DIFF |
| 0x1001ED00 | `_THRASH_drawtristrip@8` | count<2 逐段，否则 0x1003FC00 | `gpu::draw_tristrip` | PARTIAL/DIFF |
| 0x1001EE00 | `_THRASH_flushwindow@0` | 调用 0x100362A0，返回 1 | 仅日志 | DIFF |
| 0x1001EE10 | `_THRASH_getstate@4` | `a<0x400` 读 0x11097278[a]，否则 1 | 已 Fix-032 导出调用 gpu::getstate |
| 0x1001EE30 | `_THRASH_getwindowtexture@4` | 日志，返回 1 | 已 Fix-032 导出 stub |
| 0x1001EE50 | `_THRASH_idle@0` | 返回 1 | 已 Fix-032 导出 stub |
| 0x1001EF50 | `_THRASH_init@0` | 日志/DPI 检查/Fog 标志/补丁/0x1001B4A0/MAD/0x100238B0 | `lib.rs::init` | DIFF |
| 0x1001F330 | `_THRASH_is@0` | 返回 100 | `lib.rs::is` | MATCH |
| 0x1001FFA0 | `_THRASH_lockwindow@0` | 返回静态 `&off_1008F0F0` | `lib.rs::lockwindow` | DIFF |
| 0x1001FFB0 | `_THRASH_pageflip@0` | 多阶段帧结束/提交/呈现 | `gpu::pageflip` | PARTIAL/DIFF |
| 0x10020170 | `_THRASH_readrect@20` | →0x10037AB0 GPU 回读 | `lib.rs::readrect` CPU shadow | DIFF |
| 0x1001EDF0 | `_THRASH_readrect@24` / `writerect@24` | stub 返回 1 | 已 Fix-030 导出 @24 stub（return 1） | PASS |
| 0x100201A0 | `_THRASH_restore@0` | 重置 limiter、0x100370C0 abort、追踪计数 | 仅日志 | DIFF |
| 0x10020290 | `_THRASH_selectdisplay@4` / `unlockwindow@4` | 纯 `return 1` | selectdisplay 存值；unlockwindow 可能 present | DIFF |
| 0x10020490 | `_THRASH_setstate@8` | 0x400 缓存+逐 state 语义+flush/绑定副作用 | `gpu::setstate` 透传 | DIFF |
| 0x10020CA0 | `_THRASH_settexture@4` | 变更时写 0x1008BD0C、0x100362A0、0x100337D0 | `gpu::settexture` | PARTIAL/DIFF |
| 0x10020D20 | `_THRASH_setvideomode@12` | 表/回退、宽屏标志、锁描述符、abort、swapchain 复用/重建 | `lib.rs/gpu::setvideomode` | DIFF |
| 0x10021320 | `_THRASH_sync@4` | a1==0 load 处理返回 0；否则 vkQueueWaitIdle+统计返回 0 | 仅日志返回 0 | DIFF |
| 0x10021650 | `_THRASH_talloc@20` | `++dword_1008F87C`（首次 4097），以 handle,width,height,format 调 0x100316D0 创建 image/view/双 descriptor set | `gpu::talloc` 已按 Fix-007 改为 4097 起并立即建纹理；缺缓存/双 descriptor set | PARTIAL |
| 0x10021720 | `_THRASH_tfree@4` | 移出 movie 列表+0x100338D0，返回 1 | 已 Fix-032 导出调用 gpu::tfree；renderer 纹理未销毁 |
| 0x10021780 | `_THRASH_treset@0` | 清统计+0x10033AC0+句柄计数=4096 | `gpu::treset` | PARTIAL |
| 0x10021940 | `_THRASH_tupdate@12` | 日志/movie 调色板统计/0x10031E10 上传，返回 1 | `gpu::tupdate` | PARTIAL |
| 0x10021B80 | `_THRASH_tupdaterect@36` | stub 返回 1 | 已 Fix-032 导出 stub @36 |
| 0x10021B90 | `_THRASH_window@4` | 记录 ID；>0x1000 && IsWindow → 0x10024890 | `gpu::window` 无条件 ensure | DIFF |
| 0x10021C10 | `_THRASH_writerect@20` | 仅日志，返回 1 | `lib.rs::writerect` 写 shadow | DIFF |
| 0x10021C80 | 驱动 DllMain | reason==1：DisableThreadLibraryCalls、日志初始化、Attached 日志 | Rust 默认 DllMain | DIFF |
| 0x10021E40 | 日志初始化 | 读 Logging/Misc LogLevel，==1 打开 thrash_vulkan.log | 无对应（自有日志系统） | DIFF |

## Batch 1 辅助函数（已读，供导出层结论引用）

| EA | 函数 | 结论 |
|---|---|---|
| 0x1001DC20 | DPI 设置 | 仅 nfs4.exe/nfshsgame.exe/nfshs.exe 且无本进程顶层窗口时执行；-4→(error87) -3→SetProcessDPIAware；失败写 0x110B38A4 |
| 0x100042B0 | 读 Display/Widescreen、FrontEndStretch | 默认 Widescreen=1、FrontEndStretch=0；日志 WidescreenScaling/Main menu/RaceWidescreenMode |
| 0x1001D960 | 显示补丁 | Widescreen 开关下改 3 处 4:3/VRAM；另装 5 处 Z/Headlights 与 3 处 config resolution lookup 补丁 |
| 0x1001B430 | Perspective 可用性 hook | 补丁 0x487645/0x487665，失败返回 0 |
| 0x1001B3C0 | Perspective/Lens Flare hook | 补丁 0x4962E1，失败返回 0 |
| 0x1001DFF0 / 0x1001E0A0 / 0x1001E110 | load-slide 返回地址/栈扫描 | 精确地址 0x4E7A13/2F/4B、栈内 4E7A4D/69/85、调用者 0x46CE59 |
| 0x10024890 | HWND 捕获与呈现链重建 | 更新 hwnd、销毁/重建 swapchain/surface、调用 0x10023340/0x100225C0、Alt+Tab 修复、重建 renderer |
| 0x100362A0 | 大批量提交/状态诊断绘制 | 非日志：深度 bias/push constants/descriptor set/vkCmdDraw；flushwindow 与部分 setstate 会调用 |
| 0x100362A0 相关辅助 | 0x100337D0/0x100346D0/0x100347F0/0x10034BC0/0x10034BF0/0x10034B50 | 待 Batch 2/5 逐条细读 |
| 0x10021E00 / 0x10022450 | “Unknown exception” 等 | C++ 运行时异常包装，非业务逻辑（待完整归档） |
| 0x10026850..0x10027320 | `vector/string/map too long`、iostream/locale/ios_base | C++ 标准库运行时（RUNTIME，待逐条归档） |
| 0x100285D0 / 0x100287C0 | std::ifstream 构造/析构 | C++ 标准库运行时（RUNTIME） |
| 0x1003E0D0 | std::ctype/locale facet 缓存 | C++ 标准库运行时（RUNTIME） |
| 0x100408E0..0x10044E52 | std::string/locale/exception/iostream helpers | C++ 标准库运行时（RUNTIME，待逐条归档） |

## Batch 2：状态机（已审）

本批覆盖 `0x10020490` 的全部 case 及其调用的状态设置/管线选择/push
constant/shader 消费链。零售状态名以 `0x100202A0` 为准。

| EA | 函数 | 逐条结论 | 我方对应/差异 |
|---|---|---|---|
| 0x10020490 | `_THRASH_setstate@8` | 0x400 缓存 + 逐 state 分支（见主文档 §2.3 表）；case 1/2/4/6/10/13/14/15/18/21/22/23/24/28/38/39/40/4B/4C/66/68/69/6A/2C2；尾部对 19/25 做 HWND 捕获 | `lib.rs::setstate` → `gpu.rs::setstate` → `thrash.rs::set_state`：缺缓存原索引语义、HWND、多个 state 语义与 flush 触发 |
| 0x100202A0 | state 名表 | 1 TEXTURE_HANDLE,2 CULL_MODE,3 MATERIAL_COLOR,4 Z_ENABLE,5 DITHER_ENABLE,6 LIGHTING_SHADING,7 FILTER_MODE,8 ANISOTROPY,0xA ALPHABLEND_ENABLE,0xC CHROMA_COLOR,0xD TEXTURE_ADDRESS_WRAP,0xE FOG_DENSITY,0xF FOG_COLOR,0x12 TEXTURE_PERSPECTIVE,0x13 FOG_CONFIG,0x14/0x69 FOG_LUT,0x15 FOG_MODE,0x16 FOG_NEAR,0x17 FOG_FAR,0x18/0x66 DEPTH_BIAS,0x19 HWND,0x24 ALPHA_TEST_ENABLE,0x28 Z_FUNC,0x29 TEXTURE_OPERATION,0x2A VERTEX_FORMAT,0x2E GAMMA_CORRECTION,0x38/0x68 ALPHA_BLEND_PRESET,0x39/0x6A Z_WRITE_ENABLE,0x40 ALPHA_FUNC,0x43 ALPHA_REF,0x4B FOG_DEPTH_NEAR,0x4C FOG_DEPTH_FAR,0x2C2 PRIVATE_STATE_706 | 我方 `thrash.rs::state` 常量不完整且部分语义/别名不符（见主文档） |
| 0x100337D0 | 纹理 descriptor set 切换 | 读取当前纹理记录；`dword_1008BD04==1` 选 +40（repeat sampler），否则 +48（clamp）；变化时按参数决定是否 flush 0x100362A0，写 `qword_11095AC0` | 我方无按 state 13 切换 sampler/descriptor set，默认/point sampler 固定 CLAMP |
| 0x100346D0 | 管线选择 | 组合 `byte_11095B7E`（Z）、`byte_1008BB58`（Z write）、`dword_110967A4`（cull，>2 按 0）、`byte_11095B16`（alpha blend）、`dword_110967A0`（blend preset 1→2/2→4/3→3/默认1）、`byte_11095B27`、`byte_110CF76E` 等查表；变化时 flush 并绑定管线 | 我方 `view_state_key` 只用 depth/zwrite/cull/blend_mode；没有 z-func、flags、overlay/pipeline 表等组合 |
| 0x100347F0 | Z enable/render pass 切换 | 与 `byte_11095B7E` 比较；需要时 `vkCmdEndRenderPass`/`vkCmdBeginRenderPass`、设置 viewport/scissor/vertex buffer、写 push constants、更新深度 bias、选管线；用 `byte_11095B7E` 作为 Z 开关 | 我方只改 `depth_test` 并在管线缓存键中体现；没有 render pass 切换/push constant 重建 |
| 0x10034B50 | Z write setter | 值变化且 Z 启用时 flush，写 `byte_1008BB58`，选管线 | 我方 `depth_write`；缺少 flush/管线选择联动 |
| 0x10034BC0 | alpha blend enable setter | 值变化时 flush，写 `byte_11095B16`，选管线 | 我方 `alpha_blend`；缺少 flush 语义 |
| 0x10034BF0 | alpha test enable setter | `byte_11095ACC=(value!=0)`、`dword_110971B8=value`；变化时 flush | 我方 state 36 把 value 当 ref 且无 0x400 缓存外的独立 enable 字段 |
| 0x10034B90 | cull setter（非 setstate 路径） | 变化时 flush、写 `dword_110967A4`、选管线 | 无对应独立函数（随 state 2 处理） |
| 0x10034C30 | push constant 构造 | 输出 flags 6 bits、alphaFunc/Ref、depthBiasRaw、fog mode/density/near/far/color/depth、gamma（读游戏全局 0x7C3D60）；`depthBiasRaw` 来自 `dword_1109715C`(0..16) | 我方 renderer uniform 字段不同：无 flags 设置、depthBias 直接 NDC、gamma 来自 state 46、fog mode 归一化映射 |
| 0x10034F40 | race flush/提交（读 state 相关字段） | 读 `dword_1109718C`（material color B）参与覆盖色、读游戏 gamma `0x7C3D60`、读 flags/管线并提交 | 我方 race flush 走 `nfs4-gfx` 的 end_frame/draw，无这些状态字段消费 |
| 0x100179D0 | perspective/texture correction 设置 | 从游戏全局 `MEMORY[0x7C3D58]` 得到 v1；变化时 flush 并写 `byte_1008BB59`；该位进入 flags bit2 | 我方无对应逻辑，flags bit2 恒 0 |
| 0x1002F820（sampler/init 段） | 渲染器初始化 | 创建 repeat sampler（v70[6..8]=0，日志 `repeat sampler created`）与 clamp sampler（v61[6..8]=2，日志 `clamp sampler created`）；仅两种 sampler，无 point sampler | 我方创建 default/point 两种 sampler，均 CLAMP；state 13 不切换 |
| 0x100316D0（descriptor 段） | 纹理创建/descriptor set | 为纹理分配 2 个 descriptor set：+40 绑 repeat sampler、+48 绑 clamp sampler；纹理记录尺寸/format/mip | 我方 `alloc_texture_empty`/`create_texture` 只有一套 descriptor set，无 repeat/clamp 双套 |
| shader.vert.wgsl / shader.frag.spvasm | shader 契约 | PushConstants offsets：0 screenSize,8 flags,12 alphaFunc,16 alphaRef,20 depthBiasRaw,24 compatibilityDepthOffset,28 fogMode,32 fogDensity,36 fogNear,40 fogFar,44 fogColor,48 fogDepthNear,52 fogDepthFar,56 gamma；flags 位定义见主文档；fogMode 2/4/8 | 我方 shader 使用自定义 uniform 布局与 alpha/discard/fog 近似；缺少 affinity/perspective flag 等 |
| thrash.rs::set_state | 我方状态机 | — | 主要差异：state 3/6/13/0x28/0x43/0x66/706 缺失或语义错；state21 开关/类型混用；state24 位模式错误；flags 从未设置；gamma 来源错误；cache key 被 &0xFFFF |

## Batch 3：绘制入口/顶点管线/shader（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001E5D0 | `_THRASH_drawline@8` | 取 `[esp]` retaddr 压栈，ecx/edx=两端顶点，xmm2=宽度（dword_1007D738）；→0x100381E0 | `gpu::draw_line` 无返回地址，固定宽度 1，丢弃 z/rhw/uv/texture/端点颜色 |
| 0x1001E600 | `_THRASH_drawlinemesh@12` | ecx=count,edx=verts,stack=indices,retaddr；→0x10039100 | 拓扑一致；线路径简化 |
| 0x1001E620 | `_THRASH_drawlinestrip@8` | ecx=count,edx=verts,stack=retaddr；→0x10039060 | 已按 Fix-003 修正 count 语义 |
| 0x1001E640/660/680 | drawpoint/drawpointmesh/drawpointstrip | 日志（level≥2）+返回 1 | 我方返回 1（日志不同） |
| 0x1001E6A0 | `_THRASH_drawquad@16` | a,b=ecx/edx；a3=c,a4=d,a5=0,a6=retaddr,a7=savedregs+8；→0x1003B640 | `gpu::draw_quad` 仅 4 点两三角，无返回地址/overlay/宽屏分支 |
| 0x1001E6F0 | `_THRASH_drawquadmesh@12` | 返回地址/栈判定；小批量逐 quad→0x1003B640，特定条件→0x1003E250 | `gpu::draw_quadmesh` 全部索引展开为两三角/quad |
| 0x1001E8E0 / 0x1001EA30 | drawsprite / drawspritemesh | 两角展开 quad / 索引 sprite | 我方无实现、无导出 |
| 0x1001EC10 | `_THRASH_drawtri@12` | ecx/edx/stack=三顶点指针+retaddr；→0x1003CAE0 | `gpu::draw_tri` 拓扑一致，缺返回地址/展开/宽屏 |
| 0x1001EC30 | `_THRASH_drawtrifan@8` | count 为三角形数；→0x1003D310(count,verts,retaddr) | `gpu::draw_trifan` 同 count 语义，简化路径 |
| 0x1001EC50 | `_THRASH_drawtrimesh@12` | count≥16→0x1003E910，否则逐三角 0x1003CAE0 | `gpu::draw_trimesh` 总是索引展开；拓扑一致 |
| 0x1001ED00 | `_THRASH_drawtristrip@8` | count 为三角形数；count<2 逐三角，count≥2→0x1003FC00；需 count+2 顶点 | `gpu::draw_tristrip` count+2 展开；快路径/返回地址/宽屏缺失 |
| 0x1001EDC0/0x1001EDE0/0x1001EDF0 | 兼容 @12/@24 stubs | 仅返回 1（或别名） | 已 Fix-030 导出 @12/@24 stub |
| 0x10028B40 | widescreen 信息结构计算 | 按逻辑/物理尺寸、宽屏/legacy 标志填充尺寸、0.08 边距、缩放比；缓存失效条件完整 | 无对应；我方仅 layout/fit |
| 0x10028D50 | 屏幕顶点→40B GPU 顶点 | NDC 变换、z 钳制 0..1、rhw 无效回退 1、u*rhw/v*rhw、宽屏/HUD/窗口 client 分支、`[DISPLAY][RACE_HUD_VERTEX]` 日志 | 无对应；我方 shader 直接处理 32B 顶点 |
| 0x10037F40/0x10037F80 | 宽屏特殊返回地址判定/线宽倍率 | 仅当 `byte_11095ACD!=0`、retaddr==5105887/5162711、widescreen ratio>1.001 时返回倍率 | 无对应（无返回地址） |
| 0x10037FD0 | 线段→宽度矩形 | 计算方向垂直偏移、复制两端完整 32B 顶点、调 0x1003B640；保留 z/rhw/uv/color/spec | 我方 `ThrashDriver::draw_line` 固定 z=0/rhw=1/uv=0、单色、无纹理 |
| 0x100381E0 | 单线绘制核心 | 特殊返回地址/颜色判断/宽屏倍率；最终 0x10037FD0 | 无对应 |
| 0x10038370/0x100385C0/0x10038680/0x10038820 | 线/widescreen 包围盒/overlay 判定辅助 | 0x10038370 统计线段包围盒；0x100385C0 判宽高≥尺寸*0.18；0x10038820 处理 special retaddr 5105887 的顶点缩放 | 无对应 |
| 0x10039060 | 线带核心 | `count` 个顶点、`count-1` 段，`(v[i],v[i-1])`；宽屏 retaddr 可缩放宽度 | 已按 Fix-003 改数量；仍简化线路径 |
| 0x10039100 | 线网格核心 | 遍历 count 段索引对，widescreen/overlay/render pass 切换（0x1002A130）后 0x10037FD0 | 拓扑一致；路径简化 |
| 0x1003A500 | 返回地址特判列表 | 判断 retaddr 是否属于需要特殊处理的调用点 | 无对应 |
| 0x1003A560/0x1003ABD0/0x1003B160/0x10039380/0x10039D20 | race HUD/overlay/宽屏几何处理 | 读取纹理记录/坐标、按返回地址与标志生成/缩放 HUD/overlay 顶点；部分使用 0x10034C30 等 | 无对应 |
| 0x1003B640 | 四边形/线段核心（drawquad 及线宽矩形） | 检查运行状态/缓冲区；返回地址特判 5051743/5617681；overlay/HUD 处理；顶点展开为 40B 写入双缓冲；支持 4 顶点/2 顶点等模式 | `gpu::draw_quad`/`draw_line` 极其简化 |
| 0x1003CAE0 | 三角形核心 | 展开 3 个 32B 顶点为 40B（经 0x10028D50 或快路径），写入 0x1003EF40/110D8004 双缓冲，计数 dword_11095A98+=3；快路径 clamp z、u*rhw | 无对应 |
| 0x1003D310 | 三角扇核心 | count=三角形数；count<2 或特殊 retaddr 逐三角/特殊缩放路径；否则 →0x1003EF40 | `gpu::draw_trifan` 仅拓扑展开 |
| 0x1003E250 | 四边形网格批处理 | 统计/去重索引、按 99994 上限分批，宽屏/HUD 顶点展开，写入双缓冲 | `gpu::draw_quadmesh` 简化索引展开 |
| 0x1003E910 | 三角网格批处理 | 类似 0x1003E250 的三角网格批处理（索引/顶点展开、限流） | `gpu::draw_trimesh` 简化索引展开 |
| 0x1003EF40 | 三角带/扇批处理核心（0x1003D310 调用） | 读到入口/宽屏分支/顶点展开逻辑；逐行细节待补 | 无对应 |
| 0x1003FC00 | 三角带批处理核心 | count 三角形、count+2 顶点；分批/展开/宽屏/HUD 分支；逐行细节待补 | `gpu::draw_tristrip` 简化展开 |
| 0x10029E80 / 0x1002A130 | overlay render pass 进入/切换 | 切换 render pass、绑定 overlay viewport/descriptor/pipeline，设置 byte_110CF76E 等 | 无对应 |
| 0x1002CD50 | 顶点存储容量/扩展 | 顶点数超过 99994 时 flush，必要时扩展 vertex storage（日志） | `renderer.rs:1630-1645` 固定 32MiB，超限丢 draw |
| 0x10034F40/0x100362A0（绘制段） | race flush/状态 flush 提交 | 读取 flags/state/push constants 并 `vkCmdDraw`，处理 overlay/深度 bias；我方无等价提交边界 | `gpu.rs` 每次 draw 立即提交，缺状态切分/overlay |
| shader.vert.wgsl | 零售顶点 shader | CPU 已做 NDC；gl_Position.w=1；输出 u*rhw/v*rhw/rhw 与 affine UV；depthBiasRaw/32768；y 翻转 | 我方 shader 用 viewport 做 NDC、w=1/rhw、硬件透视插值、无 affine/cpu clamp |
| shader.frag.spvasm | 零售片元 shader | flags bit0 color-key、bit1 alpha test、bit2 透视 UV/affine UV、bit5 alpha==0 discard、bit3 specular、bit4 opaque；fog 2/4/8；gamma；无额外 a/rgb 阈值 discard | 我方 shader 有额外 discard、flags 未接线、缺 affine/精确fog验证 |

## Batch 4：纹理子系统（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10021650 | `_THRASH_talloc@20` | `++dword_1008F87C`（4096→4097）；以 handle,width,height,format 调 0x100316D0 创建纹理记录/资源 | `gpu::talloc` 已改为 4097 起；缺缓存复用/双 descriptor set |
| 0x100316D0 | 纹理记录/资源创建 | map 查/建 record；宽高≥1；mip 层数来自 0x1002C1C0；cache 0x1002C360 命中复用；VkImage R8G8B8A8_UNORM/usage7/OPTIMAL；view；分配 2 个 descriptor set（+40 repeat/+48 clamp）；日志 Allocated texture | `renderer::create_texture` 创建 RGBA8 image/view/1 套 descriptor set；无 repeat/clamp 双套、无 cache、mip 策略已按 Fix-005 对齐 |
| 0x10031E10 | tupdate 上传/格式转换 | palette 优先；格式 switch（1/2 灰度，3/5 A1R5G5B5，4/11/default R5G6B5，6 BGRA，7 A4R4G4B4，8 A4L4，9 灰度+alpha）；写 staging/环→CopyBufferToImage→mip Blit；前端小纹理批/8×2MiB ring/大纹理临时 staging 三路 | `gpu::decode_texture` 已按 Fix-004 对齐格式；上传调度（F45）未对齐：我方 pending 只在 begin_frame 录制，无 per-slot fence/前端批/大纹理回退 |
| 0x1002C1C0 | mip 层数策略 | 任一维≤64→1；否则线性 blit 支持时按维右移到 1×1 | 已实现 Fix-005 `retail_mip_levels`（未查询格式线性 blit 位） |
| 0x1002C360 | 纹理 cache 查找 | 在 56 字节 cache 中按 width/height/format/mip 等匹配，命中复制 image/view/memory 等 handle | 我方无 texture cache（F46） |
| 0x1002C590 | 上传环初始化/检查 | 8 slots × 2MiB；仅当 size≤2MiB 且环有效 | 我方单 16MiB 线性环；无 slot fence |
| 0x1002C830 | 前端上传批提交 | 结束/提交前端纹理共享 CB，复位 batch 状态；失败报 device lost | 我方无前端小纹理批与对应 flush |
| 0x1002C2C0 | 单纹理销毁 | `vkDestroyImageView`/`vkDestroyImage`/`vkFreeMemory`，清 record 字段 | 已新增 `Renderer::reset_textures` 批量销毁；单纹理 destroy/free 仍未暴露 |
| 0x100338D0 | tfree 销毁路径 | 等待上传 slot fence；删除 map 项；若当前绑定则清绑定；0x1002C2C0 销毁；统计 | `gpu::tfree` 只删 HashMap；未导出 tfree |
| 0x10033AC0 | treset 全量清理 | flush 前端批→0x100370C0 abort→销毁全部纹理（含 cache）→重置 descriptor pool/状态→创建 handle0 1×1 fmt6 默认纹理并绑定→日志 reset OK/TRESET 统计 | 已实现 reset 销毁/等待并清 movie；缺 cache、默认纹理 handle0、descriptor pool 重置、统计日志 |
| 0x10021940/0x10021780 | tupdate/treset 导出 | 日志计数→0x10031E10；treset 计数/handle 重置→0x10033AC0 | 我方入口已对齐主要语义；日志与缓存/默认纹理差异见上 |
| 0x10031E10 转换公式（已验证） | 格式字节顺序 | oracle C 计算：A1R5G5B5(0x7fff→ff,ff,ff,00；0x8000→00,00,00,ff)，A4R4G4B4(0x1234→22,33,44,11)，BGRA(0xFF112233→11,22,33,ff)，A4L4(0x12→22,22,22,11)，case9 0x12→12,12,12,12 | 与 Fix-004 实现一致（单测覆盖） |

## Batch 5：设备/实例/呈现/窗口链（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x100238B0 | Vulkan 实例/设备初始化 | App "ThrashVulkan"/Engine "No Engine"；默认 API 1.4，可读 Vulkan/ApiVersion 并降级重试；扩展按 WindowMode=4 探测 get_surface_capabilities2；选第一个物理设备/GRAPHICS queue；AnisotropicFiltering ini 默认16x并受设备上限；探测 GOOGLE_display_timing/present_id/present_wait/FSE 并在特性可用时启用，日志 PRESENT_TIMING/WINDOW | 我方 renderer 固定 API 1.3.0、无 ini 版本/各向异性配置、无 present_id/wait/GOOGLE/FSE；物理设备选择 graphics+present；ANISOTROPY 硬件支持即用设备最大 |
| 0x10022FF0 | WindowMode 解析 | Display/WindowMode 默认 3，<0→0，>4→4 | 我方未实现 |
| 0x10023340 | Monitor/窗口布局 | 读 Display/Monitor（0自动），WindowedWidth/Height 默认1280x720，WindowedX/Y 默认-1；按 WindowMode 设置样式/位置/大小并日志 | 我方未实现；只用 EnumWindows 最大可见窗口 |
| 0x10024890 | HWND 捕获/切换 | 销毁旧 surface/swapchain，调用 0x10023340，清 topmost/加 APPWINDOW，重建 renderer | 已 Fix-033 window()+replace_win32_window 保留设备/纹理重建 surface/swapchain；frame_active 内跳过 |
| 0x100249E0 | surface/swapchain 创建 | 选 format44/colorSpace0；present mode=FIFO（uncapped=0）或 MAILBOX→IMMEDIATE→FIFO；minImageCount 公式含 present mode+triple+min/max；usage=COLOR_ATTACHMENT+按 caps 的 TRANSFER_SRC/DST；FSE 尝试与 fallback；日志 WINDOW Presentation mode/TRIPLE_BUFFER/READRECT support | 我方 create_swapchain 原仅 COLOR_ATTACHMENT（已 Fix-008）、present/minImage 公式已 Fix-009、无 FSE/format 优先策略部分不同；重新创建时原固定 FIFO（已修） |
| 0x10025C10 | exclusive fallback swapchain 重建 | 枚举 present modes，按 byte_110B3B6F/MAILBOX/IMMEDIATE/FIFO 选择并重建 swapchain，日志 exclusive fallback | 我方无 FSE/对应重建 |
| 0x10025DE0 | present wait/GOOGLE timing 统计 | vkWaitForPresentKHR 统计 completed/timeouts/errors/wait avg/min/max；GOOGLE timing 刷新周期统计；日志 PRESENT_PACING | 我方无 present_id/wait/GOOGLE；仅在 end_frame 做 FPS sleep |
| 0x1003D590 | 帧提交/呈现 | flush 前端纹理批→end CB→取 present semaphore→reset fence→queue submit→queue present（google timing/present_id）→错误分派 OUT_OF_DATE/SUBOPTIMAL/SURFACE_LOST/DEVICE_LOST/FSE lost；调 0x10025DE0；日志 MOVIE SUBMIT/PRESENT | 我方 renderer::end_frame 标准 2 frames in flight，仅处理 Ok(true)/OUT_OF_DATE；无 FSE/device lost/surface lost 完整恢复 |
| 0x10034DF0 | 呈现链重建 | vkDeviceWaitIdle→清状态→销毁旧 swapchain/按需 surface→0x100249E0 重建；DEVICE_LOST 置 suspended；日志 LIFECYCLE rebuilding | 我方 recreate_swapchain 只做局部重建且原不处理 device lost/surface lost |
| 0x100370C0 | abort 当前帧（treset/restore 调用） | 完成/等待/重建当前帧；vkQueueWaitIdle；日志 ABORT_* | 我方 restore 仅日志；treset 无 abort；见 F14 |
| 0x10037AB0 | readrect 入口/2x2 兼容采样 | 2x2 特殊采样读取缓存/建 2x2 staging；其他走 0x100373C0；要求 WSI TRANSFER_SRC | 我方 readrect 仅 CPU shadow（F50） |
| 0x100373C0 | 截图 GPU 回读 | wait fence、copy swapchain image→staging、submit、queueWaitIdle、按视频深度转换 | 我方无 GPU 回读路径 |
| 0x100225C0 | 窗口 DPI/样式日志 | 日志 dpi/window/client/style/exstyle | 我方仅一行 DPI 日志 |
| 0x10022550 | WindowedX/Y 读取 | 读取 Display/WindowedX、WindowedY | 我方未实现 |
| 0x1002F550 | race overlay descriptor set 更新 | 初始化/更新 overlay 双 descriptor set（用于 0x100362A0 提交） | 我方无 overlay 层 |
| renderer::new_inner/create_swapchain/recreate_swapchain/begin_frame/end_frame | 我方 Vulkan 呈现链 | API 1.3、2 frames in flight、FIFO/mailbox preference、swapchain usage 原仅 COLOR_ATTACHMENT、minImage 原不含 present mode、recreate 原固定 FIFO | 已修 Fix-008/009；F49/F51/F52 仍待修 |

## Batch 6：配置/补丁/输入 hook（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001B4A0 | 配置+hook 总安装器 | 读取 LOD/MovieFixes/Monitor/UncappedFPS/各 Performance 键后，后半段无条件覆盖标志：UncappedFPS 控制 smooth clock/simulation timing/相机/中心姿态/coherent/Gate/Timeline；input alignment=0、PresentWait=0、Mailbox=UncappedFPS、MenuFramePacing=1；安装大量 hook 与日志 | `about` 已按 Fix-011 修正 FPSLimit/LOD/smooth/gate/alignment 语义；大量 hook 未移植（F56）；相机键实际被 UncappedFPS 覆盖，我方仍单独按键（F53） |
| 0x10003E60 | Performance 键读取 | 读 `[Performance] key`，缺失返回默认值 | 我方 retail_ini_bool/u32 基本一致 |
| 0x10003ED0 | LOD 配置读取 | Display/legacy 默认1→Display/key→Misc/key，值==1 | 已按 Fix-011 实现 |
| 0x100042B0 | Widescreen 配置 | 读 Display/Widescreen（默认1）写 byte_11098281 | 我方已读并门控补丁（Fix-010） |
| 0x1001D960 | exe 静态补丁 | Widescreen 三补丁（条件）；5 个无条件 7 字节 Z/Headlights 模板补丁；3 处 config resolution E8 重定向到 sub_10001510 | 已实现 Widescreen 门控与 5 个 graphics 补丁；缺 resolution tie-breaker（sub_10001510） |
| 0x10004010 | FPS pacer 初始化 | FPSLimit!=0→限速器；=0 且 MenuFramePacing→64Hz front-end pacer；QPC/waitable timer | 我方无 pacer；仅 renderer end_frame 简单 FPSLimit sleep（F58） |
| 0x10007A00/0x10007A70 | 64Hz pacer gate/wait | 检查 MenuFramePacing、dword_1008CF64==1、pending flags，按 QPC 预测下一帧等待 | 我方未实现 |
| 0x10007D00 | FPSLimit 路径 | 使用 dword_110B3844 计算目标间隔并等待 | 我方未实现 |
| 0x1001B430 | Perspective availability 解锁 | 两支补丁 0x487645/0x487665 改跳转 | 我方未实现（F55） |
| 0x1001B3C0 | Perspective/Lens Flare 独立解锁 | 0x4962E1 6 字节改跳转 | 我方未实现（F55） |
| 0x1001A740/0x1001A6E0/0x1001A150 | smooth main-loop clock | QPC 64Hz 预测 tick，±8 tick 容差/重锚 | 我方 patches.rs 有 stub 实现；未验证参数/容差是否完全一致 |
| 0x1001A860/0x1001A880/0x1001A8A0 | simulation timing/skip-render telemetry | 0x51BD74 等 hook | 我方未实现 |
| 0x10019D60/0x1000F800 | pre-context camera/pause camera | 相机插值/暂停采样 hook | 我方仅 0x51CB5A pass-through scaffold |
| 0x100057C0 | DInput mouse callback wrapper | 调试日志后调用原回调 | 我方 pass-through |
| 0x10005860 | 安装 mouse callback hook | 0x689528→sub_100057C0，保存原函数 | 我方无条件安装 |
| 0x10005D30 | 安装 GetDeviceData hook | 改 IDirectInputDevice8 vtable+40→sub_10005900 | 我方无条件安装 |
| 0x10005900 | GetDeviceData 缩放 | 仅 race/legacy 条件启用；按 physical/logical rect 缩放 DX/DY 事件并保留小数余量；日志 DINPUT_SCALE/MAP | 我方仅在 race_mouse_mapping()（恒 false）时缩放，缺 mode 条件与日志；front-end 实际不缩放 |
| 0x10005E30 | 每帧输入状态安装/采样 | 采样 NATIVE_CURSOR、维护 RaceWidescreen、按条件安装 0x10005D30/0x10005860 | 我方 sample_native_cursor 仅采样；无条件安装 hook；缺 race gating |
| 0x10006230 | legacy race 鼠标坐标映射 | content rect→logical 坐标 | 我方未实现 |
| 0x100065B0 | legacy SetCursorPos 映射 | client→content→logical→screen→原函数 | 我方 stub 仅调用原函数 |
| 0x1001A8C0/0x1001AA00 | 安装 legacy 鼠标/光标 hook | game mouse func / IAT SetCursorPos 替换 | 我方未实现 |
| 0x1001B070/0x1001B150/0x1001B160 | LOD clamp wrappers | FixedCarLOD 安装 visible+auxiliary；FixedTrackLOD 安装 visible object；内部 0x1001AEC0/0x1001AC90 精确 LOD 谓词 | 我方只 redirect 0x50FC97/0x50F43B，缺 0x50D158 与精确谓词 |
| sub_10001510 | 保存的 mode-index 查找 tie-breaker | 0x1001D960 重定向 3 处 call 到该函数 | 我方未移植 |
| win32.rs input hooks | 我方输入实现 | 额外 SetCooperativeLevel/Acquire/Unacquire hook 并主动 SetCooperativeLevel(5)+Acquire；GetDeviceData 不缩放；cursor warp stub | 高风险 workaround，需在完整输入移植后移除（F57） |

## Batch 7：MAD 影片路径（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001EF50 | THRASH_init（MAD 安装） | 设 `MEMORY[0x8287D4]=1`；Widescreen/静态补丁/hook；MAD buffer 0x4E8EDA/0x4E8EFA 各改 16MiB；MovieFixes 时装 0x52E127/13B/263 流守卫；CPU select 0x4E8117；renderer 初始化后 call-site 0x4E8A9D→sub_1001F3F0 | 我方 buffer/CPU select 字节一致；未设 0x8287D4；MovieFixes 未实现；hook 点不同（F59/F60/F62） |
| 0x1001F3F0 | CPU presenter wrapper | 保存 EFLAGS，调用原 0x544FC0，保存返回值，再调 0x1001F340，恢复返回 | 我方 mad trampoline 直接跳过原函数，未保存返回/EFLAGS（F59） |
| 0x1001F340 | CPU frame begin/end + 调用 CPU present | 调 sub_10007A00；读 1008C5D0/D4/C8/CC；日志 CPU_FRAME_BEGIN；调 0x10029270；日志 END | 我方无此统计/门控；present_movie 直接转换（F58/F59） |
| 0x1001F400 | STREAM_GET_SAFE 日志 | 记录 caller/reason/remaining/length，上限8次 | 我方无 |
| 0x1001F690/0x1001F770 | STREAM_WAIT empty 日志 | empty-start/end 计时与 remaining/current | 我方无 |
| 0x1001F840 | 流安全获取/重扫 | chunk 边界最多等 2000ms、递归重扫、broken-chain/scan-limit 诊断 | 我方无（F60） |
| 0x1001FE60 | STREAM_RELEASE_DUP | 重复 release 日志并保留 native abort | 我方无 |
| 0x10027590 | MOVIE_CANDIDATE 性能统计 | 汇总 classes/handles/last size/win/firstFlip/fps/updates/wait/fence/acq/sub/pres/slow 等，上限8 | 我方无 |
| 0x10029270 | CPU frame 上传+THRASH present | 处理 fmt 3/4/5(2bpp)/6(4bpp) 与 pitch；复制到 CPU surface buffer；talloc/update handle -3840；保存/恢复 THRASH 状态，abort/reset，sub_1003B640/sub_1003D590 呈现；设置 frontend movie canvas 标志与日志 | 我方 renderer 直连上传/绘制（F61），格式/stride 假定单一（F64），不设 canvas 标志 |
| game 0x544FC0 | 游戏 CPU primary-surface presenter | mode !=2 → sub_544AF0；mode==2 → sub_54CA10/sub_555C10/sub_54CA30，EAX 接收帧指针 | 我方绕过原函数，不执行其解码/表面写入（F59） |
| game 0x4E8A30 | 游戏帧调度 | dword_81EB44==0 时调用 sub_544FC0，否则走 tiled GPU 路径 | 我方 hook 函数入口会拦截所有调用者（F59） |
| mad.rs::install/present_movie | 我方 MAD 实现 | 同 buffer/CPU select 字节；JMP 改 0x544FC0 入口→trampoline→present_movie（YUV422→RGB565→gpu::present_cpu_surface） | DIFF F59/F61/F64；额外 THRASH_MAD_* 调试开关与死代码（F63） |

## Batch 8：日志/配置/INI（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10001650 | vulkan.ini 路径 | GetModuleFileNameA(hModule) 取 vulkana.dll 目录，拼 vulkan.ini | 已 Fix-013：优先 DLL 目录，兼容 exe/drivers/vulkan，回退 ./vulkan.ini |
| 0x10001730 | INI 读取 | GetPrivateProfileStringA(sec,key,default,buf,0x20,ini)；模块目录失败回退 .\vulkan.ini；大小写不敏感；每次重读 | 我方解析器（Fix-013）缓存一次；无 32 字节缓冲截断；近似覆盖注释/引号/atoi |
| 0x1004A9BF | atoi | 十进制前缀、可选负号、非法返回0 | 我方 ini_atoi 已对齐前缀/符号；非数字返回 None 由调用方默认 |
| 0x10023080 | WindowedWidth/Height | Display 键，钳制 640..7680，缺省 1280/720 | 我方未实现（F51/F68） |
| 0x10022550 | WindowedX/Y | Display 键，缺省按调用方 -1 | 我方未实现（F51/F68） |
| 0x10021E40 | 日志初始化 | Logging/LogLevel→Misc/LogLevel 覆盖；当前二进制仅 ==1 打开 `thrash_vulkan.log`(w) 并写 header；否则级别置0 | 已 Fix-012 对齐：同级读取、仅==1开、CWD 文件截断、header；`NFS4_THRASH_LOG` 为开发覆盖 |
| 0x10021E00 | 日志标记过滤 | 消息需含 off_10079500 列表标记或 ERROR/Failed/failed | 我方用两列表并集近似（Fix-012）；剩余近似 F65 |
| 0x10021F80 | 日志核心 | 前缀/标记过滤/重复压缩/2MiB(level2 16MiB)上限/ERROR 绕过上限/flush 节流 | 我方实现前缀/过滤/重复/2MiB/错误绕过；未实现 flush 节流与精确两阶段过滤 |
| 0x10022360/0x100222F0/0x100223D0/0x10022400 | INFO/VERBOSE/ERROR 包装 | INFO 需标记或错误词；VERBOSE level>=2；ERROR 总是 | 我方单入口按内容判定，无 VERBOSE 区分（F65） |
| 0x1002CF10 | AntiAliasing/MSAA 选择 | 缺失→4x；0→1x,1→2x,2→4x,>=3→8x；按设备 color/depth sample bits 取不超过请求的最高值；日志 QUALITY MSAA | 已 Fix-014：新增 set_msaa_config/映射，pick_sample_count 按请求与 color∩depth 选；日志未移植 |
| 0x100238B0 AnisotropicFiltering | 各向异性选择 | 缺失→16x；0→1x,1→2x,2→4x,3→8x,>=4→16x；min(设备max,请求)；写 byte_11095A64；日志 QUALITY anisotropic | 已 Fix-014：set_anisotropy_config + min(device max, requested) |
| 0x10017AC0 | TripleBuffer 来源 | byte_1008C5DD = MEMORY[0x7C3D54]!=0（游戏全局） | 我方读 Misc/Graphics/TripleBuffer ini，未读游戏全局（F70） |
| 0x10001810/0x100018C0 | 游戏全局快照/写入 | 采样 0x8290A0/0x8290B0/0x853B24/0x853B30/0x853B34/0x853B5C 等 | 我方未实现对应输入/时钟快照（部分在 patches/win32） |

## Batch 9：CRT/C++ runtime 归档与全函数清单

全函数逐条清单见 `docs/DRIVER_FUNCTION_APPENDIX.md`（由
`tools/research/generate_driver_function_appendix.py` 生成，1525 行）。

| 类别 | 数量 | 说明 |
|---|---:|---|
| core_driver | 455 | THRASH/Vulkan 驱动逻辑；455 个已在正文/台账记录，0 个仅索引待深入 |
| driver_support | 138 | 0x10040AF0..0x10044265 及核心段 STL/container/string/iostream/locale 辅助（随调用者审计） |
| cpp_runtime | 48 | 0x10044266..0x10044E52 MSVC C++ runtime（bad_alloc/字符串/异常等） |
| crt | 863 | 0x10001000..0x100011F0 初始化 thunk + 0x10044E70.. 之后 MSVC CRT/系统库 |
| cleanup | 21 | 0x10068500..0x10068A62 静态析构/清理 thunk |
| 合计 | 1525 | 与 IDA 函数索引一致 |

导出覆盖：`exports.md` 49 条（48 个 `_THRASH_*` + `NFS4_GetFrameProbeStats` +
`DllEntryPoint`；3 组地址别名共用实现），全部已在 Batch 1 及附录直接导出列覆盖。

分类证据样例：`0x10001000` → `sub_100453EB(sub_10068500)` 初始化/atexit；
`0x10044276` 构造 `std::bad_alloc` vtable；`0x10044E52` 调 `0x1004EF60` 释放块；
`0x10040AF0` 被 `0x10029270` 调用做纹理 handle 树查找；`0x10042380` 做 CPU
surface 缓冲扩容；`0x10068500` 释放全局容器/字符串。

**诚实状态**：0 个 core_driver 尚未逐函数深审（附录状态列已标注）；下一轮
起按子系统继续消化并修复 F45/F49/F50/F51/F52/F55/F56/F57/F58/F59/F60/F61/
F62/F64/F68/F70 等差异。

## Batch 10：模式/显示状态与分辨率持久化（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10020D20 | THRASH_setvideomode | 清 pacer 状态；调 0x10017AC0；写 dword_1008CF64=mode；查 44 模式表；调 0x1001EE60 持久化；设置 Widescreen/RaceWidescreen/输入范围/模式描述全局；caps 匹配且 triple 未变则 0x100370C0 abort+MODE_REUSE，否则 deviceWaitIdle→清 renderer/swapchain→0x100249E0 重建 | 我方只读模式表、gpu set mode、shadow resize；缺持久化（本轮补）、RaceWidescreen/输入/pacer mode/surface caps 复用/重建（F72） |
| 0x10017AC0 | triple-buffer 配置 | byte_1008C5DD = MEMORY[0x7C3D54]!=0；变化时日志 GRAPHICS TRIPLE_BUFFER | 已 Fix-015 在 about/setvideomode 读游戏全局；mid-run swapchain 重建仍未联动 |
| 0x1001EE60 | 分辨率持久化 | mode 2..44 写 0x7C3D20=mode-1、0x7C3D24=width、0x7C3D28=bpp；变化写 0x741D70=1；verbose 日志 | 已 Fix-015 在 setvideomode 写入；日志级别为 info 近似 |
| 0x10001420 | 配置恢复查找 | 比较 0x7C3D24/28 与 width/bpp，若 0x7C3D20+1 在模式表且匹配则返回该 index | 未实现；与 F73 tie-breaker hook 配套 |
| 0x10001540 | 显示/Perspective 快照 | 读 0x8290A0/0x8290B0/0x853B24/0x7C4BEC 构造使能/格式/深度等 | 我方未实现对应呈现快照 |
| 0x100179D0 | Perspective 配置轮询 | 读 MEMORY[0x7C3D58]→byte_1008BB08/59；变化时 flush 0x100362A0；0x10034C30 编码为 flags bit2 | 我方 flags 固定 2、shader 无透视/仿射 UV 分支（F71） |
| 0x10034C30 | 状态/flags 构造 | bit0 state706、bit1 alpha test、bit2 byte_1008BB59(Perspective)、bit3 state6==2、bit4 overlay、bit5 discard；gamma=game 0x7C3D60 校验 [0.25,4.0] | 我方 flags 常量 2、gamma 来自 state46（F71/见 Batch2） |
| 0x1001D960 hook 0x10001510 | 分辨率 tie-breaker | 0x4C2617/4C2BB5/5049A5 E8→sub_10001510；包装调用 0x51A530→sub_10001420 | 已 Fix-018 实现（F73） |
| 0x1001B430/0x1001B3C0 | Perspective 解锁 hook | 0x487645/487665 NOP、0x4962E1→sub_10018180；解除 Perspective/Lens Flare 能力锁 | 我方未实现（F55） |

## Batch 11：LOD 包装器/模型谓词簇（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001AB00 | scene restore hook 安装 | 0x5111A9/0x5111CF 5 字节 E8→sub_10019EC0（恢复视觉变换）；日志 restore visual transforms after scene | 我方未实现（F76） |
| 0x1001AB70 | Car Detail 全局读取 | MEMORY[0x7C3D2C] <=2 返回该值，否则 -1 | 由 patches.rs lod_adjust_car 等价实现 |
| 0x1001AC00 | View Distance 全局读取 | MEMORY[0x7C3D3C] <=3 返回该值，否则 -1 | 由 patches.rs lod_adjust_track 等价实现 |
| 0x1001AC90 | 模型名表谓词 | model+1100 取表，表+284 取 count（1..=64）；table+3624+count*64 不得回绕；条目 `:Lmain\0`/`:Ltail\0`/`body\0`/`main\0`/`tail\0` 或必须 64 字节内含 NUL；返回 body && (!Lmain||main) && (!Ltail||tail) | 原先 count 63/全零检查错误；已 Fix-017 重写 num 匹配/memchr/上界/回绕 |
| 0x1001AEC0 | track LOD clamp | FixedTrackLOD 且 result==2、参数非空；viewDistance!=0 或 *a2>1 返回2，否则 !modelPredicate(a3)+1 | 已在 patches.rs lod_adjust_track 实现 |
| 0x1001AF80 | track wrapper | 保存 EAX/EDX，调用原 0x1008C5C0，调用 sub_1001AEC0，用其 EAX 返回，恢复 flags | 我方 global_asm track hook 等价；返回映射已核对 |
| 0x1001AFB0 | car LOD clamp | result>3/参数空/未启用/*a2>1/detail<0 返回原值，否则 Car Detail | 已在 patches.rs lod_adjust_car 实现 |
| 0x1001B070 | visible car wrapper | 保存 EAX，调用原 0x10094480，调用 sub_1001AFB0，返回调整值 | 我方 0x50FC97 hook 等价（仍缺 auxiliary） |
| 0x1001B0A0 | auxiliary car clamp | 与 sub_1001AFB0 同规则 | 复用 lod_adjust_car；本轮接入 auxiliary hook |
| 0x1001B150 | auxiliary car wrapper | 读 caller [ebp+0x5E] 与 result 给 sub_1001B0A0，调整 EAX 后跳 `ds:50CE24h[eax*4]` | 我方此前未装 0x50D158；已 Fix-017 用 global_asm 实现 |
| 0x1001B170 | 游戏内存哈希校验 | 对 0x44E5A0 起 0x7DB 字节做 FNV 哈希，期望 -1492327848 | 我方未实现；见 F76 |

## Batch 12：smooth clock / 时基与输入队列门控簇（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10019EE0 | QPC 初始化 | 写 QPC 频率/anchors/dword_11097274，清 hold/gap 状态；安装 smooth clock 前调用 | 我方未调用/未维护这些全局；smooth_tick_rust 简化（F77） |
| 0x1001A150 | 核心平滑 tick | 模式切换/暂停 hold/source-gap(0x1000AD00)/大间隔 v21/预测 ±8/resync/输入门控；写 dword_11097274 | 我方仅 QPC 预测+±8+门控+resync，缺 hold/暂停/gap/模式状态（F77） |
| 0x1001A6E0/0x1001A740 | hook 入口 | 条件调用 sub_1001A150；写回 0x853B30 并跳回 0x51C7F9 | 我方等效 hook 写入 0x853B30 并返回；细节日志/状态缺 |
| 0x1000A1B0 | 模式切换重置 | 清 anchor/hold/gap/预测标志并同步 tick 全局 | 我方未实现 |
| 0x1000AD00 | source-gap 判定 | 基于 qword_110B3988 与 0x1000ADB0 时间戳判断 gap | 我方未实现（依赖未安装的 simulation timing hook） |
| 0x1001A020 | 输入队列门控 | byte_11098285/0x7C4BEC/0x7C4D48/0x8290A0 条件、槽位与队列深度调整 | 我方 input_queue_gate 逻辑逐条核对一致；额外计数/日志 |
| 0x1001A760 | 模拟输入槽修正 | 非当前/未写槽原样返回，否则 (0x8574D4-1)&0x7F | 未实现；当前构建 byte_110B3987=0 不安装（F79） |
| 0x1001A860 | simulation timing hook | ++MEMORY[0x853B5C]；调 0x1000ADB0；跳回 0x51BD7A | 未安装（F78） |
| 0x1001A880 | skip-render gate 探针 | 调 0x10008DB0、写 0x853B7C、跳 0x51C9CE | 未安装（F78） |
| 0x1001A8C0 | race mouse 坐标 hook 安装 | 0x54E... 两处 E8→sub_10019E90，校验签名 | 我方未实现（F57/F78） |
| 0x1001AA00 | cursor warp hook 安装 | IAT 0x58F7EC SetCursorPos→sub_100065B0 | 我方有对应 hook 安装但行为为 stub（F57） |

## Batch 13：MAD 流安全守卫与设备基础资源辅助（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001FD60 | MAD EOF transition 守卫 | 游戏栈帧 [EBP+24] return addr 限定；空流调 0x1001F690/0x1001F510 等待≤2000ms，空仍则跳 0x52E12F，否则 0x1001F770 并跳 0x52E138 | 未实现；需 x86 栈帧 trampoline（F80） |
| 0x1001FDF0 | MAD chunk transition 守卫 | 限定 return addr 调 0x1001F840 安全扫描；其他走原 chunk=cur+12/remaining 逻辑 | 未实现（F80） |
| 0x1001FF10 | MAD release transition 守卫 | 8 个 return addr 白名单；marker==-2 时非白名单调 0x1001FE60 记录重复 release | 未实现（F80） |
| 0x1001F440 | 清流状态 | critical section 内清 [state+8]、[state+40] | 我方无流状态机 |
| 0x1001F510 | 空流等待 | 特定调用点最多 2000ms Sleep(1)，否则 Sleep(1) | 我方无 |
| 0x1001F5E0 | 流状态快照 | 读 state+40、chunk+8/+12 | 我方无 |
| 0x1001F690/0x1001F770/0x1001F400/0x1001FE60 | STREAM_WAIT/GET_SAFE/RELEASE_DUP 日志 | 上限 8/16 次的诊断日志 | 我方无 |
| 0x1001F840 | chunk 安全扫描 | 空块/长度0清状态；chunk>remaining 等≤2000ms 递归；critical section 扣 remaining；0x4000 步扫描链；broken-chain/scan-limit | 我方无（F60/F80） |
| 0x1002D390 | depth image | D32_SFLOAT、usage DEPTH_STENCIL_ATTACHMENT、sample=dword_1008BB5C、失败日志 | 我方优先 D32 并回退 D24/D16，功能等价，策略更宽容 |
| 0x1002D080 | MSAA colour image | format44、sample=dword_1008BB5C、usage 含 COLOR_ATTACHMENT/TRANSFER_SRC | 我方 create_color_target 使用 swapchain format/sample_count，等价 |
| 0x1002CA80 | vertex storage | 初始 4,000,000 字节映射缓冲，不足时扩容并日志 Vertex storage expanded | 我方每帧 32MiB 静态缓冲；资源策略不同（F81） |
| 0x1002E470 | acquire/present semaphores | acquire=1、present=3（按 image count 向量）；日志 presentation semaphores | 我方 2+2 semaphore；F49 |
| 0x100281D0/0x10028290/0x10028350 | texture reset summary | 输出 SMALL/UNOFFSET_SMALL/ZWRITE_PRESET1 summary 并清零统计表 | 纯诊断，我方无统计（F81） |

## Batch 14：分辨率 tie-breaker hook（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10001510 | resolution tie-breaker wrapper | push edx/eax；mov ecx,[0x10078E50]=0x51A530；call ecx；以(result,saved_eax,saved_edx)调 sub_10001420；清理24字节栈返回 | 已 Fix-018 用 global_asm 等价实现 |
| 0x10001420 | 配置恢复查找 | 比较 0x7C3D24/28 与 width/bpp；0x7C3D20<=0x2B 且 mode table[+1] width/bpp 匹配则返回 index+1 | 已 Fix-018 在 resolution_tiebreak 中实现 |
| 0x51A530（游戏） | 游戏模式查找 usercall | EAX=a1、EDX=a2，从游戏 mode 表选择匹配模式返回 EAX | 我方 hook 仍调用原游戏函数，仅追加 tie-breaker |

## Batch 15：Perspective/Lens Flare 解锁 hook（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001B3C0 | Perspective/Lens Flare 解锁安装 | 0x4962E1 6 字节 80 48 08 01 83 3D→E8 rel32 90，目标 sub_10018180；日志 enabled independently | 已 Fix-019 实现 global_asm stub 安装 |
| 0x10018180 | 解锁 stub | 用 [ebp-8] + EDX=0x597549/0x597555 调 0x47EE80 查 Perspective/Perspective-Cascade，清 [obj+8]&~1；执行 cmp [0x8287D4],0 后跳 0x4962EC | 我方 global_asm 等价实现 |
| 0x1001B170 | 哈希校验 | 对 0x44E5A0 起 0x7DB 字节 FNV，用于 headlight hook（0x1001B220），当前与 Perspective 解锁无直接关系 | 我方仍未实现（F76） |

## Batch 16：相机/投影/FOV hook 与 triple-buffer 重建联动（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x100068D0 | Race FOV after camera setup | race widescreen 时按宽高比 delta 缩放 MEMORY[0x5B0950/54] 投影 X/Y；保存/恢复原值 | 我方未实现（F82） |
| 0x10006B80 | 恢复原始 projection | 恢复原投影值并清状态标志 | 未实现（F82） |
| 0x10006C30 | camera slot 类型检测 | race 状态下检查 slot 对象类型==8，置 dword_110B384C | 未实现（F82） |
| 0x10006CD0 | CACHE_POST 日志 | level>=2 日志 proj/base/aux | 未实现（诊断） |
| 0x10006DD0 | CAMERA_PROJECTION 日志 | 记录 caller/mode/slot/primary/override/type | 未实现（诊断） |
| 0x10006F40 | lens projection 归一化 | 将 H 投影归一化为 ±abs(V) | 未实现（F82） |
| 0x100070A0 | PROJECTION_POST 日志 | level>=2 日志 lens/ctx/proj/base/aux | 未实现（诊断） |
| 0x10007260 | Race camera lens | 倍率=clamp(0.35,1.5, h*4/(w*3))；保存原值写 lens+84 | 未实现（F82） |
| 0x100074A0 | lens 恢复 | 恢复 lens+84 原值并清状态 | 未实现（F82） |
| 0x10007530 | Universal race projection FOV | race 宽屏时按 0x7C3D5C 对 90/105 FOV-15，钳制 30..140，调用游戏投影调整 | 未实现（F82） |
| triple buffer 联动 | Renderer/API | retail 0x10017AC0→0x100249E0 mode boundary；我方新增 request_swapchain_recreate/triple_buffer_active | 已 Fix-020 |

## Batch 17：HUD 4:3 reflow 与 race viewport（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10004490 | 浮点签名容差比较 | 比较 a1..a3 与期望值（tolerance 1e-8/0.02）及非 NaN | 我方无 HUD 常量校验（F84） |
| 0x10004570 | 读取游戏 Tach 常量并验证 | 读 0x599953/0x599997/0x59999B，期望 0.0015625/21.333334/4.0 | 我方无（F84） |
| 0x10004720 | 写 Tach 常量 | VirtualProtect 写 0x599953/0x599997/0x59999B | 我方无（F83） |
| 0x100047E0 | Tach needle 4:3 reflow | 校验当前 needle 常量，按 scale 计算并写回 innerW/length/needleW，保存原值；日志 HUD TACH_4X3 | 我方无（F83） |
| 0x10004B30 | Speedometer reflow | 校验 0x4D3458 指令与 0x5998CB 常数，按 scale 缩放表盘宽度；日志 SPEEDOMETER | 我方无（F83） |
| 0x10004DB0 | Event text reflow | 缩放 0x59F8D6 auto-text scale，保存基准 dword_110D7B90；日志 EVENT_TEXT | 我方无（F83） |
| 0x10004F30 | HUD 全局 4:3 reflow | legacy Widescreen 且 16:9 时 scale=h*4/(w*3)，依次 tach/speedometer/event/font 常量/数组重排与恢复；日志 FONT_4X3/4X3_REFLOW | 我方未实现（F83） |
| 0x1002A930 | Race viewport/HUD area | RaceWidescreen 下计算 HUD area，按 split overlay 支持选择子 pass(0x10029E80(2)) 或直接 0x10029DA0；日志 RACE_VIEWPORT/RaceLayer/vertex-fit | 我方未实现 split race layer（F83） |

## Batch 18：Perspective texture correction 双 UV 路径（已审）

| EA | 函数/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x100179D0 | Perspective 配置轮询 | 每次 pageflip 读 MEMORY[0x7C3D58]，更新 byte_1008BB08/59，变化时 0x100362A0 flush | 已 Fix-021 在 gpu::ensure_frame（x86）读取 0x7C3D58 更新 renderer bit2 |
| 0x10034C30 | flags 构造 | bit2 = byte_1008BB59 (Perspective texture correction) | renderer 默认 flags=6（bit1+bit2），新增 set_perspective_correction 切换 bit2 |
| 零售 shader | UV 插值 | flags bit2=1 用透视 UV(fragUvRhw.xy/z)，=0 用 affine UV(fragUv) | 我方 shader 新增 uv_linear(@interpolate(linear))，按 bit2 select |
| 零售 shader 其余位 | color key/alpha test/specular/opaque/discard | 与我方 bit0/bit3 用途不一致，顶点 w/rhw ABI 也不同 | 仍待 Batch 3 后续修复 |

## Batch 19：FPS 限制/前端 64Hz pacer/时基遥测（已审）

| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10004010 | pacer 初始化 | FPSLimit!=0 建 limiter，否则 64Hz front-end pacer；dword_110D8188=sub_10007A70 | 我方无 64Hz menu pacer（F85） |
| 0x10004190 | FPS 热键 | UncappedFPS 时按 GetAsyncKeyState 在 60/64/73/unlimited 循环并重建 pacer | 我方未实现 |
| 0x10007A00 | menu pacing 门控 | byte_1008C5DC、dword_1008CF64==1 且三个 pending 标志=0 | 我方未实现 |
| 0x10007A70 | 64Hz pacer 等待 | 仅 FPSLimit=0+门控为真，按 QPC 预测 64Hz，waitable timer/Sleep 等待 | 我方只有通用 FPSLimit sleep（F85） |
| 0x10007D00 | FPSLimit pacer | FPSLimit!=0 按间隔等待；否则清 waitable timer 状态并日志 MODE1_PACING | 我方 sleep 时机在 end_frame 末尾，无 mode1 判定 |
| 0x10003960 | cadence boundary | telemetry 开关打开时检测 8ms/10ms 边界并重置 cadence/epoch；本构建最终关闭 | 我方无（默认关闭） |
| 0x10003620 | NFS4_PACING 遥测 | 统计 pageflip/camera source 间隔与帧数；final 关闭 | 我方无 |
| 0x10007740/0x100078C0 | phase gate/wait | byte_110A516F 门控，final 清零 | 我方无（默认关闭） |
| 0x1001FFB0 | pageflip 顺序 | 0x10004190→0x10003960→0x10017980→0x100179D0→0x10017B90→0x10007D00→0x1003D590 | 我方 gpu pageflip/end_frame 顺序不同（F49/F58） |
| smooth_tick_rust | 我方平滑时钟 | 新增 big_gap (elapsed>freq/8) 接受 delta<-8 分支 | 已 Fix-022；暂停/source-gap 完整状态仍缺（F77） |

## Batch 20：mode1/front-end 64Hz pacer（已审/部分实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10007A00/0x10007A70 | mode1 pacing 门控/等待 | FPSLimit=0、mode index 1、MenuFramePacing、三个 pending 标志=0 时 64Hz；waitable timer/QPC | 已 Fix-023：gpu 以 FPSLimit/mode_index/LOAD_PHASE 近似 64Hz 限速；pending 精确语义/热键未实现 |
| gpu::effective_frame_limit | 我方限速计算 | 纯函数 FPSLimit>0→FPSLimit；否则 mode1&&!loading→64；否则0 | 新增单测 frontend_mode1_pacing_matches_sub_10007a70 |

## Batch 21：Vulkan 基础资源/清理辅助（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1002ACA0 | memory type 选择 | 按 memoryTypeBits & required propertyFlags 找第一个类型，找不到返回0 | 我方 allocate_memory 匹配逻辑相同但失败返回 Err（F86） |
| 0x1002CA80 | vertex storage 创建 | 初始 4,000,000 字节映射 buffer | 我方每帧 32MiB 静态 buffer（F87） |
| 0x1002CC20/0x1002CC80/0x1002CD50 | vertex storage 选择/扩容 | 维护 buffer 列表；draw 数达 99994 阈值时新建并重绑定 | 我方不扩容，差异仅在极端 draw 数 |
| 0x1002C9B0 | vertex buffer 销毁 | unmap/destroy buffer/free memory | 我方 Buffer::destroy 等价 |
| 0x1002C430 | upload ring 清理 | 8 slots unmap/free cmd buffer/fence/buffer/memory | 我方 Drop 现销毁 upload_buffer；无多 slot |
| 0x1002CE70 | sample count 映射 | 2/4/8/16/32/64→本身，其他→1 | 我方 pick_sample_count 等价 |
| 0x1002D2F0 | MSAA colour 销毁 | destroy view/image/free memory | 已 Fix-024 加入 Renderer Drop |
| 0x1002D620 | depth 销毁 | destroy view/image/free memory | 我方 Drop/recreate 已有 |
| 0x1002D6C0 | render target 销毁 | framebuffer/image view/image/memory 销毁并清标志 | 我方 recreate/reset Drop 分别处理 |
| 0x1002E030/0x1002E210 | render pass 创建 | 两个 render pass：带/不带 depth 的 MSAA resolve 配置 | 我方 create_render_pass 对应 MSAA 路径；无 MSAA 简单路径未使用 |
| 0x1002DAC0/0x1002DD40 | pipeline create info | 构造 pipeline create info | 我方 create_pipelines 语义等价（状态键更少） |
| 0x1002E3C0/0x1002E470 | semaphore 清理/创建 | acquire=1 + present=image count；销毁全部 | 我方 2+2 semaphores，Drop 销毁（F49） |

## Batch 22：shader/render pass/pipeline 辅助（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10028850 | 读取 shader 文件 | 以模块目录为基准读 SPIR-V 到 std::string，失败返回空 | 我方内嵌 shader SPIR-V，功能等价、路径机制不同 |
| 0x10028A80 | vkCreateShaderModule | 以 SPIR-V 数据创建 shader module | 我方 create_shader_module 等价 |
| 0x10028AE0 | blend factor 映射 | 0/1/2/4/5/6/7→同值因子，其他→3 | 我方四种预设直接映射；通用入口未保留 |
| 0x100280A0/0x10027D70 | 顶点平面距离/裁剪辅助 | 30-float 顶点步长遍历，距离计算并调整 z，最小 clamp 0.000030517578 | 我方无此 CPU 顶点预处理 pass |
| 0x1002DAC0 | MSAA render pass 创建 | color44/depth126/sample=dword_1008BB5C，构造 MSAA color/depth/resolve | 我方 create_render_pass 对应 MSAA 路径；未用非 MSAA 简化 pass |

## Batch 23：readrect/screenshot 持久帧拷贝链（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1002AE80 | persistent frame image + staging 创建 | format44 B8G8R8A8、4*w*h mapped staging；日志 SCREENSHOT persistent frame copy ready | 我方无 persistent copy image/staging（F50） |
| 0x1002B490 | swapchain→persistent copy | load-slide 请求时 barrier+copy image，置 byte_11095A9F | 我方 freeze/capture 路径不同，无 persistent copy（F50） |
| 0x1002B880 | 2x2 readrect GPU copy | 2x2 staging、最多4个 copy 矩形、pending/ fence 状态；非法矩形日志 | 我方 readrect 只读 CPU shadow（F50） |
| 0x1002B300 | 2x2 staging 销毁 | unmap/destroy buffer/free memory，清 readrect 标志 | 我方无 2x2 staging |
| 0x1002AD30 | persistent image/staging 销毁 | destroy image/free memory/staging | 我方 renderer Drop 不涉及 |
| 0x1002B3E0 | 物理/逻辑坐标映射 helper | 用于 2x2/截图矩形坐标换算 | 我方无 |
| 0x100373C0 | 全屏截图 GPU 回读 | wait fence→reset/begin cb→copy image to staging→submit→queueWaitIdle→按深度转换 | 我方无 GPU readrect（F50） |
| 0x10037AB0 | readrect 入口 | 2x2 兼容缓存/采样，其他走 0x100373C0；要求 WSI TRANSFER_SRC | 我方 readrect CPU shadow（F50） |

## Batch 24：Widescreen 状态模型校正（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x100042B0 | Widescreen 配置 | Widescreen 默认1，同时写 byte_11098281=byte_11098331；RaceWidescreenMode=2 native logical resolution | 我方仅用于补丁门控，未维护状态（F88） |
| 0x10020D20 Widescreen分支 | 模式/race 状态 | 3*w>4*h 或 mode 2/4/20 且 Widescreen 时 dword_110CF2F4=1；byte_11095B26 在本构建恒0 | 我方未实现 raceFlag/legacy 状态 |
| 0x10004420 | race widescreen 判定 | byte_11098331 && dword_110CF2F4 && 3*logicalW>4*logicalH | 我方 race_mouse_mapping 恒 false（F57/F88） |
| legacy 输入/日志分支 | 0x100057C0/0x10005900/0x10005E30/0x10006230/0x100065B0 | byte_11098331==0 的 legacy 分支在 Widescreen=1 构建不生效；实际走 sub_10004420 native 分支 | 我方输入实现未区分 native/legacy |

## Batch 25：车辆/相机局部插值 hook 簇（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10015BE0 | 插值总闸门 | 校验 byte_110A5147/110990E6/110A5178/qword_110B3878 与游戏状态标志 | 我方无（F89） |
| 0x10015C50 | render pose 计算/缓存 | 按 HMODULE+时钟缓存 3448 字节变换，调用 0x10009820/10010330/100153A0 | 我方无 |
| 0x10016030/0x10016160 | 3x3 矩阵拷贝/包装 | 从缓存矩阵复制到对象+26；保存 EFLAGS 后调用原 dword_1008F918 | 我方无 |
| 0x10016180/0x10016290 | 对象→HMODULE 查找 | 由对象偏移取 HMODULE 并查找模块 | 我方无 |
| 0x100163D0/0x100163F0 | hook stub | 调用上述函数后跳回游戏 0x50CC62/0x50CDC8 | 我方无 |
| 0x10016420/0x10016450/0x100164E0 | 对象槽与 pose ring | 0x87F76C 起 184 字节槽映射；初始化/更新姿态状态 | 我方无 |
| 0x10016670 | 姿态历史环 | 0x258 对象×8 槽×184 字节，记录时间戳/变换 | 我方无 |
| 0x100169B0 | 历史插值 | 用 0x10010150 在历史区间插值位置并写回对象 | 我方无 |
| 0x10016B80/0x10016BA0 | 原函数包装 | 调用 0x10016450/0x100164E0 后转 dword_1008CF68 | 我方无 |
| 0x10016BF0 | 1024 项 pose 缓存更新 | 遍历缓存更新最近时间戳/姿态 | 我方无 |
| 0x10016D90 | 返回地址限定记录 | 检查 0x8AE... 返回地址，记录 52 字节条目到 0x11099140 环 | 我方无 |
| 0x10016F20 | 历史/时间查找辅助 | pose 时间查询/插值辅助 | 我方无 |
| 0x10017280/0x100172A0 | 包装原游戏函数 | 保存 EFLAGS，调用 0x10016D90/0x100171D0 后转 dword_1008F118/10094484 | 我方无 |
| 0x100172C0/0x100173D0 | 缓存拷贝 | 复制 0x13C 字节并跳回 0x509BE0 | 我方无 |
| 0x10017400/0x10017620 | 取渲染 pose | 从对象/缓存计算 pose；条件调用 0x10017400 后返回 | 我方无 |
| 0x100176C0 | FXSAVE/FNINIT 包装 | 保存 FPU，调 0x10017620 后转 dword_110CF304 | 我方无 |
| 0x10017710/0x100177E0/0x10017960 | pose 差值与缓存应用 | 计算三维差值、调用 0x10017700 跳 0x4F02B0；应用缓存并跳 0x50DFB1 | 我方无 |
| 0x10017980 | SEH 辅助 | 构造 SEH 记录 | 我方无 |

## Batch 26：运行时支持函数重分类（已审）
| EA 范围 | 内容 | 依据 | 分类 |
|---|---|---|---|
| 0x10022420..0x10022520 | MSVC bad_array_new_length/std::vector 辅助 | 字符串/callees 指向 0x10046A1B/0x100450AE/0x1004EF60 | driver_support |
| 0x10025A30..0x100267F0 | surface format/present mode vector 辅助 | vector append/reserve/scan；驱动决策在 0x100249E0/0x10025D80 | driver_support |
| 0x10026860..0x100272FF | iostream/locale/std::string 支撑 | 字符串 bad locale name/ios_base::badbit set/string too long 等 | driver_support |

## Batch 27：窗口/监视器/独占全屏/present timing 辅助（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x100226F0/0x100227F0 | QPC 频率缓存 | 懒加载 QueryPerformanceFrequency 到两组全局 | 我方按需 QueryPerformanceFrequency，无缓存差异 |
| 0x10022840/0x10022900 | present timing 状态初始化 | 初始化统计窗口/计数/QPC 基准 | 我方无 present timing（F90） |
| 0x100229E0 | past timing 查询 | 通过 dword_110D7DC0 取 count/数据，统计 40 字节条目；失败日志 PRESENT_TIMING | 我方无（F90） |
| 0x10023110 | 监视器枚举回调 | 读 monitor 名称末尾编号匹配 index，保存 HMONITOR | 我方无监视器选择（F51） |
| 0x10023200/0x10023270/0x100232A0 | 监视器有效性/选择/rect | 校验 hMonitor，MonitorFromWindow 回退，GetMonitorInfo/GetSystemMetrics | 我方无（F51） |
| 0x10023710 | 独占全屏 surface 查询 | vkGetPhysicalDeviceSurfaceCapabilities2KHR + FSE Win32 结构；日志 exclusive surface query | 我方无 FSE 查询（F51/F90） |
| 0x100259F0 | 按 PID 查找游戏窗口 | EnumWindows 回调找本进程可见窗口 | 我方由 host 传入 HWND，无 PID 枚举 |
| 0x10025D80 | 独占全屏释放 | 调 dword_110D7DBC release 并日志，清标志 | 我方无 FSE（F52/F90） |

## Batch 28：race overlay/viewport 与 camera/lens-flare 包装（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10017DD0/0x10017EBA | lens flare input 探针 | level>=2 且计数<0x18 时记录 NATIVE_INPUT 并跳 0x10017F22 | 我方无探针 |
| 0x10017F40 | lens flare packet 探针 | 记录 NATIVE_PACKET 或 no packet，计数<0x30 | 我方无探针 |
| 0x10019D50 | race widescreen camera 标志 | byte_110984B6=sub_10004420() | 我方无（F82/F88） |
| 0x10019DA0 | camera hook 包装 | 保存 EFLAGS；0x10006DD0/07260→原 dword_1008F90C→06F40/070A0/074A0/068D0 | 我方无（F82） |
| 0x10019E00 | FOV hook 包装 | 调 0x10007530 后跳 0x539E60 | 我方无（F82） |
| 0x10019E20 | camera projection 包装 | 调 0x10006C30→原 dword_110CF2F8→0x10006CD0 | 我方无（F82） |
| 0x10019C30 | camera transition 入口 | 调 0x10018DA0(MEMORY[0x828FE8]) | 我方无 |
| 0x10019CC0 | mode1 pending 标志 | mode1 且 MEMORY[0x828FE8]==0 时清11098320并置110B3894 | 我方用 LOAD_PHASE 近似（F85） |
| 0x100298D0/0x100299A0 | aspect-fit/16:9 判定 | 按目标与屏幕宽高比算 aspect-fit rect；判定 3W>4H | 我方 fit_rect 有类似逻辑，但非相同状态 |
| 0x10028530 | 60B push constant 去重提交 | 比较缓存后 vkCmdPushConstants(offset17,60) | 我方 push constants 结构/大小不同 |
| 0x1002A1F0 | HUD quad draw | 绑定 descriptor/push constants 后 vkCmdDraw(6) | 我方走 Rvx 顶点绘制，无 HUD 专属路径 |
| 0x1002A860 | race world viewport 请求 | 结束 render pass、日志 RACE_VIEWPORT request=WORLD、设 world viewport | 我方无（F91） |
| 0x1002D790 | overlay layer image 创建 | format44/usage，失败日志 RACE_OVERLAY | 我方无 overlay layer（F91） |
| 0x10033890 | 切换 render layer | 比较 dword_1008BD0C，必要时 0x100362A0 flush | 我方无（F91） |
| 0x100360F0 | 顶点包围盒 | 最多16点计算 min/max | 我方无该 CPU 预处理 |
| 0x10036EC0 | 顶点槽处理 | 复制/更新并调用 0x100280A0 距离调整 | 我方无 |
| 0x10038E50 | overlay render pass 切换 | 依据 byte_110CF76E/byte_110D7DAE 结束/重启 pass，0x10029E80(1/2) 或 0x10037FD0 | 我方单 render pass（F91） |

## Batch 29：剩余时序/输入/资源辅助（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x100013B0/0x100013E0 | 输入/状态 hook | 保存 0x89A338，按返回地址写 byte_110984C0，转 0x52F420 | 我方无（F92） |
| 0x10001AD0 | replay timing 遥测 | [PERF][NFS4_REPLAY_TIMING]，受 byte_1109913C 门控 | 我方无（F92） |
| 0x10001FB0 | 状态快照/时钟 | 调用 0x10001810/18C0/1AD0，按 type 1/2/3 处理 | 我方无完整对应 |
| 0x100024E0/0x10002500/0x10002520 | 快照包装 | 分别转 0x10001FB0(1/2/3) | 我方无 |
| 0x100025A0 | 三维向量距离 | 计算两个对象 position 的平方距离 | 我方无 |
| 0x10002540 | QPC frequency 缓存 | 缓存到 qword_110B2900 | 我方按需查询 |
| 0x100026B0/0x10002AB0 | camera trace 统计 | 受 byte_110B3916 门控，累计间隔 | 我方无（F92） |
| 0x10002F10 | camera trace 日志 | [PERF][NFS4_CAMERA_TRACE] | 我方无（F92） |
| 0x10003410/0x100034F0/0x100035A0/0x10003CF0/0x10003DB0 | cadence 统计 | QPC 缓存、清零/累计/min/max/间隔 | 我方无（F92） |
| 0x10003FB0 | 重置 pacer | CloseHandle(waitable timer)，清 qword/QPC 状态 | 我方无（F58） |
| 0x10006520/0x10006540 | 输入包装/诊断 | 0x10006230 包装；level>=2 记录 Native WM mouse callback | 我方输入另有 hook（F57） |
| 0x1003B120 | 输入/视口范围状态 | 设置 dword_1008C110/8BB54，范围校验，越界错误码7 | 我方无 |
| 0x10021CC0/0x10021CD0 | C++ runtime 包装 | 返回 unk_110D8240，转 0x1004DF79 | 无 THRASH 行为 |
| 0x10022740/0x10027440 | QPC→ns/us 转换 | 用缓存的 QPC frequency 做差换算 | 我方无该遥测换算 |
| 0x100273D0/0x10027500/0x10027530 | present timing/QPC 状态 | 初始化 qpc 缓存、累计/最大间隔统计 | 我方无（F90） |
| 0x10027330/0x100273A0/0x100278D0/0x10027CE0/0x100281A0/0x10028470 | 资源/清屏辅助 | descriptor/current frame 查询、timing 记录、vkCmdClearAttachments | 我方 begin_frame 已有等价的 vkCmdClearAttachments |
| 0x10040920/0x100409B0/0x10040A70 | descriptor 树/数组 | 释放节点、插入 descriptor set、分配数组 | 我方固定 descriptor pool；语义等价 |

## Batch 30：Central render pose 采样/记录/重置辅助（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10007FF0 | central pose 遥测 | 受 110B3916/1109913C 门控；QPC 窗口统计并输出 NFS4_CENTRAL_POSE | 我方无（F92/F93） |
| 0x10008E80 | 复制 pose 结构 | 从对象 +20..+76 复制 48 字节到目标 +0..+44 | 我方无（F93） |
| 0x10008F30 | 门控复位 | 清计数/标志；byte_110B385C=110990FD&&110990E6&&110A5178 | 我方无 |
| 0x10008F80 | 类型集合 | 1/2/7/24/3..6 返回真 | 我方无 |
| 0x10008FB0 | 对象槽记录 | byte_110B3885&&byte_110B385C 时按 +12 槽保存对象 | 我方无 |
| 0x10009040 | 包装原函数 | 写对象+24 float，调0x10008FB0，再转 dword_1008F914 | 我方无 |
| 0x10009060 | pose 采样登记核心 | 16 项表 stride152；NaN 检查、类型字段读取、0x10009820 取 pose、溢出置1109913E | 我方无（F93） |
| 0x100094D0 | 按对象/类型/模式查 pose 表 | mode1 时加入 MEMORY[0x828FEC]&1 键 | 我方无 |
| 0x100095D0/0x10009680 | 类型/字段查询 | 类型白名单后返回对象+4/+8（部分要求+228!=0） | 我方无 |
| 0x10009770 | 写回 pose 结构 | 目标+20..+76 = 48字节pose | 我方无 |
| 0x100098D0 | 相机基向量校验 | 12 float 非 NaN；三向量长度平方∈[0.25,4.0] | 我方无 |
| 0x10009A20 | 读取额外标量 | 读 +2460/+2464 float 并验非 NaN | 我方无 |
| 0x10009B20 | 复制 pose 到对象 | 写 +8/+16/+52/+68/+84 | 我方无 |
| 0x10009BD0 | 重置插值全局 | 清零 pose 表/历史/映射/状态结构，复位计数器与标志 | 我方无（F93） |

## Batch 31：Pose 历史/时间重基/camera 对象选择辅助（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1000A280 | 历史时间偏移 | 将对象+1592起8个qword与+1824起条目加时间差 | 我方无（F89/F93） |
| 0x1000A320 | cadence rebase | byte_110A517C 时按 QPC/32、/64 计算并重基相机/车辆历史，日志 CADENCE_REBASE | 我方无 |
| 0x1000A880 | canonical timeline 校正 | 与0x1008F86C比较epoch，QPC/4窗口内按QPC/64推进 | 我方无 |
| 0x1000AA60 | 8槽 pose 历史追加 | 验证非NaN，时间戳比较，>=8移动，写对象+1880/+1984 | 我方无 |
| 0x1000ABA0 | 扫描模块槽并记录 pose | 遍历528个2112字节槽，HMODULE取对象后调0x1000AA60 | 我方无 |
| 0x1000ACA0 | 历史环回绕检查 | 根据 +36/+40/+132/+136 索引判断是否绕回 | 我方无 |
| 0x1000B0F0/0x1000B120 | 时间源选择 | SimulationTiming 时返回 qword_110CF778 / 110CF710 | 我方无 |
| 0x1000B150 | 时间平滑校正 | 基于 QPC/频率做指数平滑并在±QPC/4窗口钳制 | 我方无 |
| 0x1000B540/0x1000B690 | timeline epoch/type23 | 0x10001540 快照比较、epoch 重置、调0x1000B150 | 我方无 |
| 0x1000B780 | HMODULE 槽查找 | 528槽中找相同 HMODULE 或首个空槽 | 我方无 |
| 0x1000B7B0 | 对象类型19探测 | 按 mode/对象指针读 +4 低位后查 0x661950 对象类型 | 我方无 |
| 0x1000B880 | mode<=1 判定 | MEMORY[0x7C4BEC] <= 1 | 我方无（仅在本地判定 viewport） |
| 0x1000B910/0x1000C000 | 快照/实例初始化与校验 | 清零/复制 unk_1008F920，匹配时间戳/对象/场景 | 我方无 |
| 0x1000C5D0 | 状态复位 | 清 dword_110B2A18、word_110CF2EC、byte_10094488、byte_110B3884 | 我方无 |
| 0x1000C620 | 模块槽初始化 | 按 mode 初始化2组 4288字节槽 | 我方无 |
| 0x1000C9E0 | 当前对象/类型 | mode1 时加 828FEC&1；类型19时经660E88二次取对象 | 我方无 |
| 0x1000CAF0 | 清实例历史 | 清 +1720/+2056/+1888、+1592..、+1112/1152/1192 | 我方无 |
| 0x1000CB50 | 推入实例 pose 历史 | 维护8槽矩阵/标志/时间戳并移位 | 我方无（F93） |

## Batch 32：Pose 历史插值/查询/写回与相机钩子包装（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1000CF10 | pose 查询/准备 | 大函数，使用 pose 历史/快照查表与校验 | 我方无（F89/F93） |
| 0x1000DA90 | 每帧 pose 更新 | 调用 replay timing 0x100024E0/2500/2520 与 camera trace 0x100026B0 | 我方无 |
| 0x1000EB60 | 相机/车辆 pose 插值 | 读历史/快照，计算当前 pose | 我方无 |
| 0x1000F650 | type23 车辆快照更新 | 调 0x1000C9E0 找 type23 对象，0x1000EB60 更新 | 我方无 |
| 0x1000F810/0x1000F9C0 | 插值 alpha | QPC 窗口/时间戳计算 0..1 alpha | 我方无 |
| 0x1000FAA0/0x1000FB40 | 向量归一化/基向量正交化 | 3D 向量/3x3 基构造 | 我方无 |
| 0x1000FD60 | 按 alpha 插值 pose | 对两份 pose 做线性/矩阵插值 | 我方无 |
| 0x10010500 | 窗口 alpha 计算 | 要求历史至少2项且时间落在区间外 | 我方无 |
| 0x10010740 | tick 间隔 | 默认 QPC/64；VehicleInterpolation 时 QPC/16 或 /32 | 我方仅 QPC 常量64Hz |
| 0x10010790 | type4/6 车辆 pose 插值 | 用 0x10010150/0x1000FD60 计算 pose+时间戳 | 我方无 |
| 0x10010E00/0x10011CB0 | 车辆 pose 采样/查询 | 检查对象/模式/时间/历史后返回有效性 | 我方无 |
| 0x100110F0 | 实例历史有效性 | 历史条数1..8，1条时要求 +292/+288 | 我方无 |
| 0x10011130 | type 1/2/7/24 中央 pose 插值 | 查询实例/模块历史，type24 特殊分支 | 我方无 |
| 0x10011FC0 | 实例按时间选择 | 8 个实例(532 qword)按时间戳遍历，回退 dword_110CEAB0 | 我方无 |
| 0x10012030 | pose 校验/位姿展开 | 12 float 非 NaN，slot<=1，构造 96 字节数据 | 我方无 |
| 0x10012350/0x10012530 | 应用/插值附加向量 | 按历史时间应用 pose、插值3D向量 | 我方无 |
| 0x10012640 | 主车辆 pose 查询 | 时间/对象/模式匹配，历史查表与插值 | 我方无 |
| 0x10012D10 | 实例朝向插值 | 排除 type19，按历史求朝向 | 我方无 |
| 0x10013080/0x10013560 | 实例/历史维护 | 从模块槽重建实例并维护历史 | 我方无 |
| 0x10014210 | 写回当前车辆 | 使用 0x10008E80/0x1000B7B0/0x1000C5D0 计算并写回 | 我方无 |
| 0x10014770 | 刷新待写回 pose | 遍历 528 槽，0x10009B20 写回对象并清标志 | 我方无 |
| 0x10014860 | 按时间生成 pose | 模块/时间/对象匹配后输出 pose+时间戳 | 我方无 |
| 0x10014B40/0x10015020 | 捕获 pose | 将模块/对象 pose 捕获到 xmmword_11099124/qword_11099134 | 我方无 |
| 0x10014E30/0x10014EA0 | 捕获复位/偏移 | 清捕获值；特定调用地址范围加偏移并返回 | 我方无 |
| 0x10015240 | 恢复槽 pose | 从模块槽写回对象并清 +293/+207/+256 标志 | 我方无 |
| 0x10015350 | 原函数包装 | 捕获→调 dword_110B3994→恢复/复位 | 我方无 |
| 0x10015900 | 相机基向量矩阵 | 由位置/基向量计算相机朝向 | 我方无 |

## Batch 33：最后 10 个 core_driver 函数（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x100173F0 | 跳转 thunk | JUMPOUT 0x44E620 | 无（纯跳转） |
| 0x100181D0 | 当前对象类型检查 | 遍历 mode slot 的 0x661950，对象类型9/19返回0，否则1 | 无 |
| 0x10018280 | 原游戏调用包装 | 保存EFLAGS调用 MEMORY[0x441A00] | 无 |
| 0x10018290 | 历史中点插入 | 历史>=2、间隔<=QPC/16时取最后pose与中点、0x1000FB40归一化、插入/移位 | 无（F89/F93） |
| 0x100185A0 | 中点插入门控 | byte_11098287/SimulationTiming/非暂停/0x8290A0状态等，调用0x10018290 | 无 |
| 0x10018740 | 原游戏调用包装 | 保存EFLAGS调用 dword_1008CF6C | 无 |
| 0x10018760 | type4/6 pose 捕获 hook | 0x10010330采样、复制对象0x200/module0xA20到全局、0x10008E80输出 | 无（F89） |
| 0x10018990 | 相机pose/alpha捕获 | 0x100181D0判定、0x1000C9E0/08E80取pose、0x100025A0移动统计、0x10010500取display pose/alpha | 无（F89/F93） |
| 0x1002BD10 | load-slide backdrop copy | armed且单采样/dst支持时把qword_11095B70 copy到swapchain image；次数限流日志 | 我方 freeze_tex 启发式，无 persistent backdrop copy（F50） |
| 0x1002E5E0 | swapchain/资源重建 | 重建image view、persistent copy、MSAA/depth、5类render pass与framebuffer、overlay layer、semaphore | 我方只重建单pass+framebuffers（F50/F91） |

## Batch 34：FogSupport 初始化与 FPS 热键校正（已审）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001EF50 | THRASH_init | 先 sub_100042B0，再写 MEMORY[0x8287D4]=1，然后 widescreen/perspective/MAD 安装 | 已 Fix-025 在 about x86 写 0x8287D4=1；其余 init 顺序仍部分差异（F62） |
| 0x1001B4A0 | FPSCycleHotkey/vKey | 解析热键值但丢弃，vKey 固定 0；0x10004190 永不触发 | 我方无需实现热键（F58 剩余仅 pacer 状态语义） |

## Batch 35：Present semaphore 按 image 数量分配（已审）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1002E470 | acquire=1 + present per swapchain image；日志 presentation semaphores | 我方 Fix-026 后 render_finished per image；acquire 仍 2 槽 |
| 0x1002E5E0 | 重建 swapchain 时重建 semaphores | 我方 recreate_swapchain 现销毁并重建 render_finished |
| Renderer end_frame | 提交等待 image_available[frame]，signal render_finished[image] | 已 Fix-026；present wait semaphore 随 acquired image |

## Batch 36：native race 输入缩放（已审）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10005900 | native: scaleX=scaleY=logicalH/480；frac qword_10095750/95A40；legacy 才用 content rect | 已 Fix-027 实现 native scaling；legacy 分支本构建不可达 |
| 0x10004420 | Widescreen && raceFlag && 3*logicalW>4*logicalH | gpu::race_mouse_mapping 改为 WIDESCREEN && 3*modeW>4*modeH |
| 0x100042B0 | Widescreen=1 同时写 byte_11098281/11098331 | about 设置 gpu WIDESCREEN 静态量 |
| 0x10006230/0x100065B0 | legacy absolute/warp，仅 byte_11098331==0 | 本构建不可达；我方 passthrough 与 native 行为一致 |

## Batch 37：MAD stream guards（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001FD60 | EOF guard | 仅4 caller完整等待；remaining=0→0x1001F690/0x1001F510→0x52E12F 或 0x1001F770→0x52E138 | 已 Fix-028：stream_guard_eof |
| 0x1001FDF0 | chunk guard | 已知caller→0x1001F840 写[ebp-18]→0x52E1F0；未知→chunk+12→0x52E12F/0x52E14F | 已 Fix-028：stream_guard_chunk |
| 0x1001FF10 | release guard | 8-caller白名单；marker==-2 已知caller→0x52E2F0，未知→0x1001FE60→0x52E268；否则0x52E27C | 已 Fix-028：stream_guard_release |
| 0x1001F840 | STREAM_GET_SAFE | 空/长度0/越界等待/递归；critical section扣remaining；0xFF哨兵+0x4000扫描；失败清状态日志 | 已 Fix-028：stream_get_safe |
| 0x1001F440/0x1001F510/0x1001F5E0/0x1001F690/0x1001F770/0x1001FE60 | 辅助等待/清状态/日志 | 已按反汇编核对并在 Rust 中实现等价逻辑 | 已 Fix-028；日志计数/level2过滤略有差异 |

## Batch 38：Persistent frame copy 与 GPU readrect（已审/部分实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1002AE80 | persistent frame image + staging | 我方新增 frame_copy_image（同格式 TRANSFER_SRC|DST）+ 临时 readback staging（Fix-029）；未做 full-frame 持久 staging |
| 0x1002B490 | swapchain→persistent copy | 我方每帧 end_frame 自动 copy swapchain→frame_copy image；未做 load-slide armed 路径（F50 遗留） |
| 0x100373C0 | GPU readrect image→buffer + depth 转换 | 我方 read_frame_bgra 实现 image→buffer + BGRA 32bpp；16/24bpp 与 prior fence 细节未移植 |
| 0x10037AB0 | readrect 入口/2x2兼容 | 我方 gpu::readrect 走 32bpp GPU 路径并保留 CPU shadow fallback；2x2/stride 变体未移植 |
| 0x1002E5E0 | 重建 persistent copy/transfer-source 门控 | 我方 recreate_swapchain 重建 frame_copy 并检查 TRANSFER_SRC；Drop 释放 |

## Batch 39：兼容 ABI 导出补齐与 readrect alpha（已审）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001EDC0/0x1001EDE0/0x1001EDF0 | drawlinestrip@12 / drawtrifan@12 / drawtristrip@12 / readrect@24 / writerect@24 兼容 stub | 已 Fix-030 在 x86 导出同名 function，return 1 |
| read_frame_bgra | retail 0x100373C0 32bpp 直接复制4字节保留 alpha | 已改为仅 R/B 交换、保留 alpha（Fix-030 附带） |

## Batch 40：WindowMode/Monitor/Windowed* 配置（已审/部分实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10022FF0 | WindowMode 解析 | 缺省3，负→0，>4→4 | 已 Fix-031 about 读取并钳制 |
| 0x10023080/0x10022550 | Windowed* 解析 | Width/Height 640..7680；X/Y 默认-1 | 已 Fix-031 同规则读取 |
| 0x10023110/0x10023200/0x10023270/0x100232A0 | Monitor 选择/rect | 名称末尾数字匹配，失败 MonitorFromWindow，GetMonitorInfo/SystemMetrics 回退 | 已 Fix-031 枚举+szDevice 尾部编号+回退 |
| 0x10023340 | WindowMode 应用 | mode0保留；1 AdjustWindowRectEx；2 borderless；3/4 monitor rect；设置style/exstyle/SetWindowPos | 已 Fix-031；mode4 无 FSE 折中 borderless；HWND 变更后重应用未做（F52） |
| 0x10024890 | HWND 捕获/切换 | 销毁旧surface/swapchain、应用窗口配置、重建 | 仍未实现（F52） |

## Batch 41：剩余 THRASH ABI 导出（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001E590/0x1001E5B0/0x1001EE30 | createwindow/destroywindow/getwindowtexture | 日志后返回1 | 已 Fix-032 导出 |
| 0x1001EE10 | getstate | key<0x400 返回状态值，否则1 | 已 Fix-032 导出（gpu::getstate） |
| 0x1001EE50 | idle | 返回1 | 已 Fix-032 导出 |
| 0x10021720 | tfree | movie列表+0x100338D0，返回1 | 已 Fix-032 导出 gpu::tfree；纹理销毁深度仍有限 |
| 0x10021B80 | tupdaterect | stub 返回1 | 已 Fix-032 导出 |
| 0x1001E8E0/0x1001EA30 | drawsprite/drawspritemesh | 两角/索引 sprite 展开 | 已 Fix-032 gpu::draw_sprite/mesh；未完全复刻 0x1003B640 裁剪细节 |

## Batch 42：HWND 变更时 surface/swapchain 重建（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10021B90 | _THRASH_window@4 | id>0x1000 && IsWindow(id)→0x10024890 | 已 Fix-033 window(index) 记录 TARGET_HWND 并触发替换 |
| Renderer::replace_win32_window | 0x10024890/0x100249E0 资源重建 | 新surface校验format→销毁旧swapchain/depth/MSAA/framecopy/semaphores→重建；保留device/纹理 | 已 Fix-033；未做 FSE release，frame_active 内延后 |
| 0x10023340 | WindowMode 应用 | 新HWND上应用配置 | 已 Fix-033 在替换前调用 apply_window_mode |

## Batch 43：纹理上传屏障与未就绪采样保护（已审）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1002C9B0/0x1002C430 | 零售8-slot上传ring/每slot提交 | 我方仍单upload_buffer按帧批量；未实现异步ring（F45遗留） |
| Renderer::record_pending_uploads | 修复首次布局访问、最终SHADER_READ屏障、mipmap TRANSFER read/write依赖 | 已 Fix-034；同帧上传仍下一帧记录 |
| Renderer::draw_range | 未就绪image(pending且非ready)跳过绘制 | 已 Fix-034，避免采样UNDEFINED布局 |
| Renderer::ready_images | 上传完成后标记可采样 | 新增，reset_textures同步清理 |

## Batch 44：THRASH 状态层 fragment flags 接线（已审）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10034C30 flags | bit0=706, bit1=alpha test, bit2=perspective, bit3=SHADE==2, bit4=overlay, bit5=Z+zwrite+alphablend+preset!=3 | 已 Fix-035 通过 set_non_perspective_flags + ThrashDriver::apply_flags 接线 bit0/1/3/5；bit2 仍由 perspective poll 维护；bit4 未实现（F91） |
| Renderer::set_non_perspective_flags | 保留 bit2 更新其余位 | 新增接口 |
| ThrashDriver::set_state | 每次状态更新末尾 apply_flags | 已实现；gamma/deptbias/texture address/Z_FUNC 遗留 |

## Batch 45：纹理寻址 repeat/clamp 与 gamma 来源（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x100337D0/0x100316D0 | state13==1 选 repeat descriptor(+40)，否则 clamp(+48) | 已 Fix-036：repeat_sampler + repeat_descriptors + state 13 分支 |
| state 13 处理 | thrash.rs 原先无处理 | 已新增 value==1 -> repeat，其他 clamp |
| 0x10034C30/0x10034F40 gamma | 取自游戏全局 0x7C3D60，范围外回退1 | 已 Fix-037：gpu ensure_frame 读0x7C3D60；x86 忽略 state46 写入 |
| F25/F24 等 | 仍未关闭 | Z_FUNC/texture filter 额外行为/host depth bias 保留 |

## Batch 46：Z_FUNC（state 0x28）深度比较管线（已审）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| state 40 / 0x100346D0 | value<=7 否则3；0..7 直接对应 compare op，默认3 | thrash state::Z_FUNC + zfunc 字段 + view key；renderer compare op 映射 |
| 0x1002F820 | 按 dword_1008BB4C 查管线表 | 我方预创建 8 种 depth zfunc（总270管线）；未懒创建 |
| 0x100362A0 | fast path 检查 dword_1008BB4C !=3 | 默认 zfunc=3 与零售一致 |

## Batch 47：THRASH_setstate 的 HWND 值路由（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020490 LABEL_144 | state 0x13/0x19 value>0x1000 && IsWindow(value) → 0x10024890 | 已 Fix-039 lib::setstate 检测并调用 gpu::window(value)；其余状态存储不变 |
| _THRASH_window@4 | 显式窗口 ID 路径 | 已有 Fix-033/TARGET_HWND/替换逻辑 |

## Batch 48：THRASH_init 配置/DPI 顺序（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001EF50 | THRASH_init | 日志/DPI/0x100042B0/0x8287D4/0x1001D960/0x1001B4A0 后才 MAD 安装 | 已 Fix-040 init() 先 ensure_dpi_aware+about() 再 mad::install() |
| init/about 幂等 | OnceLock CONFIGURED | 配置只执行一次 | 保持 |

## Batch 49：顶点 z 钳制与去除额外 discard（已审）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 零售顶点展开 | z 做 fmax(0,z) 后 fmin(1,z)，再 shader 加 depthBias | 已 Fix-041 shader clamp(in.pos.z,0,1)+bias |
| 零售 fragment discard | 只有 flag bit0/bit5；无 a<0.005&&rgbsum<0.005 | 已 Fix-041 删除额外 discard 规则 |
| F36 其他 | 40B CPU展开/w=1/rhw处理/fog | 仍遗留 |

## Batch 50：fragment fog 公式按零售 SPIR-V 对齐（已审）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| retail FogVisibility | fogMode0->1；mode2线性条件+clamp；mode4 exp(-max(density*d,0))；mode8 exp(-(density*d)^2) | 已 Fix-042 linear条件、exp max0、depthRange一致 |
| retail main fog | FMix(fogColor, finalColor, visibility) | 我方 mix(rgb,fog,1-visibility) 等价 |
| retail gamma | pow(clamp(rgb,0,1),1/max(gamma,0.25)) gamma!=1 | 我方一致；gamma 来源已 Fix-037 |

## Batch 51：线绘制完整端点属性（已审）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10037FD0 | 复制两端完整 RVX（z/rhw/color/spec/u/v），按方向偏移后交0x1003B640 | 已 Fix-043 ThrashDriver::draw_line_vertices + gpu 三条线路径；当前纹理保留 |
| 0x1007D738 | 默认线宽1.0（DLL数据） | 保持1.0 |
| F37 遗留 | 返回地址宽度特判/widescreen放大/0x1003B640分支 | 未实现，仍逐段展开 |

## Batch 52：THRASH_tfree 真正销毁 Vulkan 纹理（已审）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10021720 / 0x100338D0 | tfree 删除 map 项+清绑定+0x1002C2C0 销毁资源 | 已 Fix-044 gpu::tfree→ThrashDriver::free_texture→Renderer::free_texture，销毁 image/memory/view/descriptors |
| TextureId 槽位 | 索引稳定 | dead tombstone + 各访问点保护；white_texture 不释放 |
| 遗留 | 零售等待上传 slot fence | 我方 device_wait_idle 更粗但安全 |

## Batch 53：MAD presenter call-site hook（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001EF50/0x1001F3F0 | 在0x4E8A9D call-site安装包装，保存EAX→原0x544FC0→sub_1001F340/0x10029270 | 已 Fix-045 mad::install 改 patch call-site E8；0x544FC0 保持原字节；trampoline保留EAX |
| 0x544FC0 | 原presenter函数 | 不再patch入口；其他调用者走原逻辑 |
| F59 遗留 | 我方仍跳过原0x544FC0/CPU surface格式链 | 仍有F59/F61/F64差异 |

## Batch 54：drawline 返回地址宽度特判（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x100381E0 | 默认宽度1.0；retaddr 0x4545D8/0x4549AB、widescreen、两端颜色0x00FF00、logicalH/480>1.001时宽度乘该比例 | 已 Fix-046 naked _THRASH_drawline@8 捕获返回地址 + gpu::draw_line_caller 条件；其余1.0 |
| 0x10028B40 +0x38 | qword_100945C8 = logicalHeight / 480.0 | 使用 mode_h/480 对应 |
| 0x4EC6D7 | tach needle overlay 分支，不改宽度 | 仍未实现 overlay（F84/F91） |

## Batch 55：frame_active 内 HWND 变更延迟（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| gpu::window/ensure_frame | 零售0x10024890在window调用内重建；我方不能打断正在录制的render pass | 已 Fix-047 PENDING_HWND + ensure_frame边界替换；保留纹理/设备 |
| 失败路径 | — | 失败记日志并清除pending避免重复；FSE release仍缺 |

## Batch 56：nfs4-thrash-host ABI 冒烟与导出核对（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| _THRASH_is@0 0x1001F330 | 返回100 | driver is()=100；host断言已Fix-048改为100 |
| host新增导出冒烟 | idle/createwindow/destroywindow/getwindowtexture/getstate(0x400)/tfree/tupdaterect | 已覆盖并运行64-bit host通过 |
| 64-bit host运行 | 无窗口 | descriptor/lock输出正常，exit 0 |

## Batch 57：readrect 15/16/24/32bpp 输出转换（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10037AB0 / 0x100373C0 | 32bpp BGRA；24bpp BGR；16bpp RGB565LE；15bpp RGB555LE | 已 Fix-049 State.bits + store_readrect_pixel + GPU/CPU 两路径转换；新增单测 |
| 2x2 快路径 | 缓存/异步staging | 未实现，仍走完整GPU回读 |
| writerect | bpp转换/GPU呈现 | 未接上 |

## Batch 58：THRASH_writerect log-only（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10021C10 | writerect@20 | 仅 level>=2 日志，不写像素，返回1 | 已 Fix-050 log_line+return1 |
| 0x1001EDF0 | writerect@24 / readrect@24 | stub 返回1 | 已有 Fix-030 stub |

## Batch 59：clip/selectdisplay/sync 导出行为对齐（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001E540 | clip@16 | 纯no-op返回1 | 已 Fix-051 log+return1，不写State.clip |
| 0x10020290 | selectdisplay@4 | 返回1无副作用 | 已 Fix-051 log+return1，不写State.display |
| 0x10021320 | sync@4 | a1!=0 vkQueueWaitIdle并统计，返回0 | 已 Fix-051 Renderer::wait_idle+gpu::sync_wait_idle；统计未实现 |

## Batch 60：NFS4_GetFrameProbeStats 导出（已审/已实现）
| EA/导出 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10012280 NFS4_GetFrameProbeStats | cdecl(out,size)；out非空 && size==80 && THRASH_FRAME_HASH_LOG 环境变量存在；写80字节，dword0=2，dword1=UncappedFPS?0xF:0，其余统计 | 已 Fix-052 导出+host冒烟；无frame-hash hooks统计为0 |

## Batch 61：THRASH_restore 生命周期重置（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x100201A0 restore | 重置limiter+0x100370C0 abort/wait+日志，返回1 | 已 Fix-053 restore日志+gpu::restore_reset(wait idle, last_present=None)；abandoned/orphaned分支未实现 |
| 0x100370C0 | 完成/中止当前帧、queue wait | 我方无 started/acquired 状态，仅wait idle |

## Batch 62：FrontEndStretch 生效条件（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020D20 byte_11095A67 | FrontEndStretch && mode1 && 640x480 && race latch==0 | 已Fix-054 layout要求MODE_INDEX==1 && 640x480；race latch未建模 |
| 0x100042B0 byte_110990E5 | 配置FrontEndStretch | about→FRONTEND_STRETCH |

## Batch 63：race-widescreen latch 建模（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020D20 dword_110CF2F4 | Widescreen && (mode∈{2,4,20} || 3w>4h) → 1 | 已Fix-055 RACE_WIDESCREEN_LATCH + set_mode更新 |
| sub_10004420 | Widescreen && latch && 3w>4h | race_mouse_mapping追加latch条件 |
| byte_11095A67 | FrontEndStretch需latch==0 | layout追加!latch；清除latch分支未完整移植 |

## Batch 64：THRASH_setvideomode 非法模式回退（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10020D20 | setvideomode | 非法/空表项→640x480，bpp 由a2 1..3选8/16/32否则32，继续执行返回1 | 已Fix-056 lib::setvideomode fallback；format 32→6/15→3/其他4 |
| 0x10078E04 | fallback bpp表 | [0,8,16,32] | 已采用 |

## Batch 65：清理非零售 MAD 死代码（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| mad.rs movie_helper/present_dest | 仅NFS4_MAD_OVERLAY调试引用、未安装 | 已Fix-057删除；保留call-site present_movie路径 |
| movie常量 | MOVIE_PRESENT/ORIGINAL_PRESENT/GAME_WIDTH/HEIGHT/FORMAT | 删除未使用项 |

## Batch 66：unlockwindow GPU 路径无额外呈现（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10020290 | unlockwindow@4 / selectdisplay@4 | 返回1无副作用 | 已Fix-058 GPU active时不再present_current；CPU fallback保留shadow呈现 |

## Batch 67：VK_EXT_full_screen_exclusive 支持（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x100238B0 | 请求VK_EXT_full_screen_exclusive并获取acquire/release函数指针 | 已Fix-059 实例/设备扩展探测+ash acquire/release |
| 0x100249E0/0x10023710 | Win32 pNext FSE + caps2支持查询 + acquire/fallback | 已实现pNext/acquire；caps2查询/备用present mode重试未实现 |
| 0x10025D80 | release FSE并日志 | release_fullscreen_exclusive在recreate/replace/Drop调用 |
| WindowMode=4 | gpu ensure设置请求标志 | 已连接 |

## Batch 68：纹理上传 staging 环溢出保护（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1002C430/upload slot | 零售8槽×2MiB各自cmd/fence，分批判 | 我方单staging环；已Fix-060 pending非空时等待idle+扩容保prefix，pending空等待idle后回绕 |
| 遗留 | 异步8-slot模型未移植 | staging容量只增不减 |

## Batch 69：审计状态汇总文档（已审）
| 文件 | 内容 |
|---|---|
| docs/DRIVER_AUDIT_STATUS.md | 审计覆盖/导出层状态/Fix-001..Fix-060 索引/未关闭风险集群/验证矩阵 |
| docs/DRIVER_AUDIT.md | 新增 §2.70 汇总说明 |

## Batch 70：mode1 pacer pending flags 建模（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10007A00 | pacer 判定 | 三个pending标志全0且mode1才限速 | 已Fix-061 current_frame_limit loading=LOAD_PHASE||PENDING_LOAD||PENDING_MODE；precontext=0 |
| 0x1001E230 | clearwindow | load-slide置110990F8/110B3894，否则清MODE | 已接入gpu::clearwindow_pending_flags |
| 0x1001FFB0 | pageflip | 清pending | 已接入clear_pending_flags |
| 0x10020D20 | setvideomode | 清pending | 已接入clear_pending_flags |
| 0x10021320 | sync(0) | load判定置110B3894 | 已接入sync0_pending_mode |

## Batch 71：pre-context pending 条件轮询（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10019CC0 | mode1 && MEMORY[0x828FE8]==0 → 11098320=1，110B3894=0 | 已Fix-062 gpu::precontext_pending轮询0x828FE8；未安装hook |
| 0x1001B4A0 hook安装 | Widescreen默认1时安装pre-context hook | 我方未安装hook，仅轮询等价条件 |

## Batch 72：state 7 FILTER_MODE write-only（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020490 state7 | 只写缓存，无渲染读者 | 已Fix-063 thrash.rs仅缓存texture_filter_linear；不再set_point_filter |
| 0x1002F820 sampler | repeat/clamp 均linear | 默认/重复sampler为linear；host可直接set_point_filter |

## Batch 73：HUD 4:3 reflow 与常量签名校验（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10004F30 | Widescreen>4:3 scale=h*4/(w*3)；需0x853A98/9C匹配逻辑w/h；tach/speed/font/event缩放，非宽屏恢复tach/speed/event | 已Fix-064 hud.rs + pageflip调用(force=false)；未安装0x4CE7AB hook |
| 0x100047E0/10004B30/10004DB0 | 原生签名常量与0x4D3458指令校验 | hud.rs实现签名校验与写回 |
| 0x10004570/10004490 | 0.0015625/21.333334/4.0 容差校验 | 已实现等价finite/approx检查 |

## Batch 74：HUD reflow call-site hook（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001B4A0 | HUD hook安装 | Widescreen时检查0x4CE7AB E8/0x1B60并重定向到0x10019E70 | 已Fix-065 hud::install_hook trampoline call0x4D0310+reflow(force=true) |
| 0x10019E70 | 包装器 | call原函数→pushfd/pusha→push1→sub_10004F30→popa/popf/ret | 我方pushfd/pushad→call hud_reflow_hook→popad/popfd/ret |
| timing | — | HUD布局初始化后强制reflow | 已与about安装+pageflip fallback配合 |

## Batch 75：MAD trampoline 恢复调用原 presenter（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001F3F0 | 先call原0x544FC0，再sub_1001F340/0x10029270 | 已Fix-066 trampoline先call 0x544FC0再present_movie；CPU surface上传链仍替换为直接YUY2 |
| 0x4E8A9D call-site | 仅该caller被hook | 保持Fix-045 |

## Batch 76：FPS pacer 高精度 waitable timer（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10004010 | CreateWaitableTimerExW 高分辨率，失败回退CreateWaitableTimerW | 已Fix-067 sleep_precise创建高分辨率timer |
| 0x10007A70/0x10007D00 | SetWaitableTimer+WaitForSingleObject，失败Sleep循环 | end_frame预算等待改用waitable timer；QPC预测状态机未逐行移植 |

## Batch 77：FSE surface caps2 支持查询（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10023710 | GetPhysicalDeviceSurfaceCapabilities2KHR + FSE Win32 info + supported检查 | 已Fix-068 renderer caps2查询；不支持则fse_supported=false/fallback |
| 遗留 | 备用present mode重建/前景重试 | 未实现 |

## Batch 78：FSE acquire 前景窗口重试（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x100249E0 | acquire=-3且窗口可见非图标非前台→Sleep10ms×40等待前台后重试 | 已Fix-069 acquire_fse_with_retry；初始/recreate/replace统一使用 |
| 遗留 | 备用present mode重建 | 未实现 |

## Batch 79：universal race projection FOV hook（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10019E00 / 0x10007530 | call0x539E60前调整FOV：tan(half)*(w*3)/(h*4)→atan*2，clamp30..150 round；90/105在0x7C3D5C时-15 | 已Fix-070 fov.rs trampoline+gpu::race_mouse_mapping/mode_size |
| 0x51A2EF | call-site hook | about widescreen时安装；校验E8目标0x539E60 |
| F82遗留 | 相机lens/FOV/after-camera hooks | 0x10019DA0/0x10019E20/0x100068D0/10007260/100074A0未移植 |

## Batch 81：THRASH_getstate CPU 状态表回退（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001EE10 | getstate@4 | key<0x400读0x11097278，否则1 | 已Fix-071 GPU路径优先，未激活回退State.states；host冒烟set/get验证 |

## Batch 82：i686 cdylib 实际构建修复与 PE 导出校验（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| patches.rs perspective stub | LLVM拒绝 `jmp 0x4962EC` 绝对立即数；实际cargo build失败 | 已Fix-072改为push 0x4962EC+ret（不改EFLAGS） |
| PE exports | 零售实际48导出：47个_THRASH_*+NFS4_GetFrameProbeStats；DllEntryPoint非导出 | 已移除多余DllEntryPoint导出；i686构建后导出集合逐名一致(ours 48, missing[], extra[]) |

## Batch 83：无 nfs4.exe 时补丁/钩子安全化（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| patches::game_base | 原回退IMAGE_BASE在32-bit host指向宿主映像 | 已Fix-073缺失返回0；新增game_loaded |
| patch/redirect/apply_*/install_* | 直接访问游戏内存 | 入口base==0安全跳过；mad::install同样跳过 |
| 32-bit host运行 | 之前只cargo check | 已实际运行cargo run --target i686-pc-windows-msvc -p nfs4-thrash-host通过（descriptor size=208） |

## Batch 84：universal projection FOV 纯函数与 x86 单测（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10007530 | FOV公式可由常量/反汇编完全确定 | 已Fix-074 adjust_fov抽出+6组单测（含选项/越界） |
| x86测试 | 之前仅cargo check | 已实际运行cargo test --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib：7 passed |

## Batch 85：HUD reflow 纯函数与 x86 单测（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10004F30 scale/字体段 | scale=h*4/(w*3)且0<scale<1；字体+4/+12按center三段重排 | 已Fix-075 reflow_scale/remap_font_segment纯函数+单测 |
| x86测试 | HUD模块x86-only | cargo test --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib：8 passed |

## Batch 86：CPU fallback 纹理句柄初始化/重置（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| THRASH_talloc/treset | 句柄计数初始/重置4096，首个talloc=4097；treset清空纹理表 | 已Fix-076 State.next_texture=4097；CPU treset清textures/current并重置4097；host 32/64位冒烟断言 |

## Batch 87：CPU fallback 纹理解码与零售/GPU 对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10031E10 | palette优先；1/2灰度、3/5 A1R5G5B5、6 4bpp、7 A4R4G4B4、8 A4L4、9 gray-alpha、其余R5G6B5；5/6bit扩展舍入 | 已Fix-077 lib decode_cpu_texture对齐并BGRA输出；CPU tupdate使用；单测7/9 passed |

## Batch 88：CPU fallback tfree 清理绑定纹理（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10021720 / sub_100338D0 | tfree@4 | 移除纹理记录；当前绑定==handle时清空绑定；a1==0直接返回；总返回1 | 已Fix-078 lib CPU fallback移除textures并清current_texture；GPU路径原有 |

## Batch 90：setstate 4/7 清除 mode pending 标志（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10020490 | setstate@8 | (key4/7)&&dword_110B3894&&sub_1001E0A0()==0 → 清dword_110B3894 | 已Fix-079 maybe_clear_pending_mode_on_state：key4/7且非LOAD_PHASE清PENDING_MODE |

## Batch 91：THRASH_setvideomode 模式 44 上界修复（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10020D20 | setvideomode@12 | mode table index 1..=44有效，mode44={5120x1440@16 fmt4} | 已Fix-080 条件mode<=mode_count；此前<漏掉mode44 |

## Batch 92：clearwindow 材质色 gamma 校正与 alpha=1（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020490 state3 | 0x00RRGGBB->RGB float，无alpha | 已Fix-081 clear_color解码RGB，alpha固定1 |
| 0x10034F40 | gamma=max(0.25,clamp(0x7C3D60,0.25..4 else1)); pow(c,1/gamma)；clear alpha=1 | 已Fix-081 gamma_clear_color + gpu.begin_frame set_clear_gamma；单测gfx 10 passed |

## Batch 93：THRASH_about 描述符 size 字段固定 208（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x1001DDB0 | THRASH_about | dword_110D829C=208固定值 | 已Fix-082 Descriptor.size=208；单测/32&64host均输出208 |

## Batch 94：THRASH_setstate 0x38 blend preset 别名（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10020490 | setstate@8 | case 0x38/0x68 共享 dword_110967A0 更新与管线选择 | 已Fix-083 ThrashDriver set_state匹配0x38/0x68；映射与sub_100346D0一致（1→2,2→4,3→3,默认1） |

## Batch 96：描述符全字段核对与回归断言（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1008F120/0x10090180/0x1008F888 | 45模式表/34格式状态/10未知项逐字段读DLL核对 | 已Fix-084单测断言全部公开字段与静态表一致；45项模式SPECS diff=0 |

## Batch 98：UncappedFPS 覆盖顺序与 CameraInterpolation section（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001B4A0 config | UncappedFPS: Performance存在读入否则0；Misc存在再覆盖；CameraInterpolation仅Performance | 已Fix-085 retail_ini_bool_opt + Misc覆盖；CameraInterpolation去掉Misc分支 |

## Batch 100：NFS4_GetFrameProbeStats 成功路径验证（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10012280 | out!=null&&size=80&&THRASH_FRAME_HASH_LOG有效→返回1；dword0=2；flags=UncappedFPS四字节同值(0/0xF)；统计块未安装hooks时0 | 已Fix-086 host成功路径断言（64/32位通过） |

## Batch 101：FSE 备用 present mode 重试与 borderless 重建（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x100249E0 / 0x10025C10 | acquire失败→MAILBOX↔IMMEDIATE交替重建重试；失败/FIFO→按优先顺序borderless重建 | 已Fix-087 create_swapchain_with_fse_retry统一new/recreate/replace；alternate_present_mode单测 |

## Batch 102：8-slot 纹理上传环与同帧可见性（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1002C830 / 0x10033AC0 | 8×2MiB slot独立CB+fence；立即提交；>2MiB临时staging+wait | 已Fix-088 16MiB staging切8段+8CB/fence；upload_image立即slot提交；大纹理temp+wait；共享record_upload_commands |

## Batch 103：2x2 readrect 兼容缓存/延迟采样（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10037AB0 / 0x1002B880 / 0x1003D590 | 2x2首次返回0并排队；下一present从persistent image采样缓存；之后返回上一帧BGRA并按32/16bpp转换 | 已Fix-089 gpu 2x2 cache/pending+pageflip service；renderer region readback；GPU active不回退CPU shadow |

## Batch 104：shader 线性插值/雾坐标/rhw-z 与 depth bias 门控（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10028D50 | z clamp[0,1]；rhw非有限或<=1e-6→1；输出u/v*rhw | 已Fix-090 gpu::scaled对游戏顶点clamp z/rhw |
| shader.vert/frag | clip.w=1→color/spec线性；fog=1/max(abs(interp_rhw),1e-6)；UV双路 | 已Fix-090 shader color/spec/fog_w linear；fog_w=rhw；UV数学等价；保留host负rhw裁剪 |
| 0x10034C30 | depthBiasRaw仅depth test开启时生效；compatOffset=0 | 已Fix-090 ThrashDriver depth_bias门控state4 |

## Batch 105：线宽/线带返回地址分支对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x100381E0 | 黄色线 caller 0x4545D8/0x4549AB 且Widescreen时宽度*=logicalH/480；无比例条件 | 已Fix-091 移除比例条件 |
| 0x10039060 | line strip count-1段；caller 0x4DE8DF/0x4EC6D7且Widescreen宽度缩放 | 已Fix-091 draw_linestrip_caller + naked @8捕获返回地址 |

## Batch 106：单帧在飞/1 acquire semaphore 模型对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1002E470 | acquire semaphore=1，present semaphores per swapchain image | 已Fix-092 MAX_FRAMES_IN_FLIGHT=1 → acquire=1；present仍per-image |
| 0x1002F820/0x1003D590 | 单主CB+单fence，每帧等上一帧fence | 已Fix-092 单帧在飞模型匹配 |

## Batch 107：camera projection call-site hooks（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10019DA0 / 5 call sites | pre lens scale(0x10007260)+call 0x539F80+post normalize(0x10006F40)/restore(0x100074A0)/0x100068D0 | 已Fix-093 camera.rs trampoline安装5站点；pre/post精确逻辑；日志/0x100068D0恒等项保留 |
| byte_110990FC | universal FOV hook成功=1时0x10007260跳过lens scale | 已通过fov::installed()等价 |

## Batch 108：FPSLimit/mode1 目标相位 pacing 与 spin（已审/已实现）
| EA | 函数 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|---|
| 0x10007D00 / 0x10007A70 | baseline+period相位；5周期窗口；waitable timer+SwitchToThread自旋；超窗保存now | 已Fix-094 pace_base target/5period重同步+spin；restore清空 |

## Batch 109：frontend movie canvas 4:3 居中缩放（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10029270 / 0x10028D50 | 源640x480且逻辑>640x480时 byte_11095B34/B17 → scale=H/480, x=(W-H*4/3)/2, 4:3居中 | 已Fix-095 present_cpu_surface movie_canvas_rect；单测+日志 |

## Batch 111：顶点/索引存储按需扩容（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1002C590/0x1002CD50 | 顶点/索引初始4MB，容量不足扩容并日志；单CB/单fence | 已Fix-096 renderer push_*按需扩容+retired缓冲+fence后销毁；不再丢draw |

## Batch 112：移除遗留 pending 上传路径（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| renderer.rs 上传链路 | 8-slot环立即fence提交，无旧pending队列 | 已Fix-097删除PendingUpload/upload_cursor/record_pending_uploads；draw_range仅检查ready_images |

## Batch 113：DInput hook 安装条件下沉/移除额外 Acquire 干预（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10005E30/10005D30 | v0(Widescreen&&!Widescreen&&latch)本构建恒0；仅v0||sub_10004420安装GetDeviceData；v0才装mouse callback；无主动SetCoop/Acquire | 已Fix-098 安装gate到race_mouse_mapping；删除mouse/SetCursorPos钩与主动Unacquire/SetCoop/Acquire；sample gate race |

## Batch 115：320x240 MAD 影片 frontend canvas 判定修正（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10029270/0x10028D50 + 日志320x240 mode2 fmt3 | CPU surface固定640x480（dword_1008C5D0/D4），frontend movie canvas按该尺寸判定，与解码帧尺寸无关 | 已Fix-099 movie_canvas_rect改为仅按 logical>640x480；320x240帧4:3居中，单测 |

## Batch 116：setvideomode 重置 pacer 相位基线（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020D20 | 入口清qword_110A5150/qword_110CF758/byte_110CF760及pending，再设mode | 已Fix-100 gpu::set_videomode调用renderer.reset_pacing清pace_base，已有pending flags清 |

## Batch 117：纹理释放复用缓存（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x100338D0/0x10033AC0 | tfree/treset维护纹理cache（512项/8MiB），同尺寸复用 | 已Fix-101 renderer texture_cache：512项/8MiB上限，free缓存资源，create同尺寸复用+重新上传；reset/Drop释放 |

## Batch 119：pre-context 观察 hook 与 pending 标志生命周期对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10019CC0 / 0x10019D60 | mode==1且MEM[0x828FE8]==0 → 清110B3894/置11098320 | 已Fix-102 precontext.rs hook 0x51114B→0x43A6F0；gpu::pre_context_observe与latched PENDING_PRECONTEXT |
| 0x1001FFB0 | sub_10007D00 pacer 后才清11098320/110990F8；不清110B3894 | 已Fix-102 pageflip 在present后clear_pageflip_pending（仅清PRECONTEXT/LOAD） |

## Batch 120：memory type 失败回退到 index 0（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1002ACA0 | 遍历memoryTypes匹配bits/wanted；无匹配返回0，调用方仍vkAllocateMemory(0) | 已Fix-103 allocate_memory无匹配log warning并返回0，不再提前Err |

## Batch 121：setvideomode/客户端尺寸变化触发 swapchain 重建（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020D20 | 查询surface caps，extent/triple不变则MODE_REUSE，否则idle+重建swapchain | 已Fix-104 gpu::ensure_frame帧边界比较client尺寸与renderer extent，不同则request_resize触发重建；相同尺寸不重建 |

## Batch 122：CameraInterpolation 最终覆盖语义对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001B4A0 final override | byte_110984B4(CameraInterpolation)=UncappedFPS；byte_110A517B(VehicleInterpolation)=0；byte_110990E6=UncappedFPS | 已Fix-105 about改由uncapped门控相机scaffold；移除单键CameraInterpolation分支；配置报告标注覆盖语义 |

## Batch 123：FrontEndStretch 运行时状态与 pre-context 清除（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020D20 | byte_11095A67=config&&mode==1&&640x480&&latch==0 | 已Fix-106 gpu::set_videomode计算FRONTEND_STRETCH_ACTIVE，layout读取active |
| 0x1002A860 | RaceWidescreen||sub_10004420||byte_11095A67 → 清11095A67/11095B24并重设WORLD viewport | 已Fix-106 pre_context_observe清除active标志 |

## Batch 124：pre-context 清除 FrontEndStretch 后同帧刷新 viewport（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1002A860 | 清除11095A67/11095B24后renderer active立即sub_10029BB0+29DA0设WORLD viewport | 已Fix-107 pre_context_observe清stretch时调用gpu::refresh_layout→update_layout同帧刷新 |

## Batch 125：wide 逻辑模式的 surface 适配规则对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10029BB0/0x100299A0 | FrontEndStretch或logical>4:3→full surface；否则4:3居中 | 已Fix-108 gpu::layout_rect实现同规则；layout改用；单测3场景 |

## Batch 126：影片 present 视口沿用 0x10029BB0 的 logical area 规则（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10029270 movie draw viewport | 走普通THRASH render pass，viewport按0x10029BB0 logical area | 已Fix-109 present_cpu_surface由fit_rect改layout_rect(mode_w,mode_h,surface,FRONTEND_STRETCH_ACTIVE) |

## Batch 127：smooth clock source-gap/暂停 hold 状态对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001A150 / 0x1000A1B0 | mode变化重置；pause hold/exit；v21=native源tick未变且QPC超freq/8；pred窗口(delta>=-8||v21)&&delta<=8 | 已Fix-110 SmoothState新增last_mode/last_native/last_native_qpc/hold，实现mode重置、pause hold、source_gap接受窗口 |

## Batch 128：DllMain Attach 日志复刻（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1004566C/0x10021C80 DllMain | reason==1时初始化日志并写"[INFO] THRASH DLL Attached natively." | 已Fix-111 lib.rs .CRT$XCU构造器，仅在加载nfs4.exe时log_line该标记；32-bit host冒烟通过 |

## Batch 129：UncappedFPS 下 skip-render limiter bypass 补丁（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001B4A0 / 0x51C9B4 | uncapped时8字节 3B35343B85007D12→E915000000909090 (jmp 0x51C9CE)，跳过853B7C=1 skip-render limiter；110990FE最终0故trace gate不装 | 已Fix-112 patches::apply_skip_render_bypass()签名校验0x51C9B4并写补丁，about在uncapped时调用 |

## Batch 130：load-slide 背景卡片沿用 logical area 规则（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| Gpu::paint_load_card | 背景卡片应与当前0x10029BB0 logical area viewport一致 | 已Fix-113 改为layout_rect(mode_w,mode_h,surface,FRONTEND_STRETCH_ACTIVE)，与world/movie统一 |

## Batch 131：clearwindow_keep 快照背景沿用 logical area 规则（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| gpu::clearwindow_keep freeze card | 应使用当前0x10029BB0 logical area viewport | 已Fix-114 改为layout_rect(...FRONTEND_STRETCH_ACTIVE)，删除无调用者fit_rect |

## Batch 132：race-widescreen latch 清除与 FrontEndStretch 计算顺序对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020D20 | wide mode/aspect→latch1；mode1且latch!=0→v9=0 goto LABEL_31清latch；Widescreen关闭清latch；FrontEndStretch在latch更新后判定 | 已Fix-115 gpu::set_mode按规则清/置latch后计算FRONTEND_STRETCH_ACTIVE，再update_layout；set_videomode移除提前计算 |

## Batch 133：camera FOV post-helper 的 byte_110984B6 门控对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10019D50 | pre-context byte_110984B6=sub_10004420() | 已Fix-116 gpu::pre_context_observe写CAMERA_FOV_RACE |
| 0x100068D0 | 仅byte_110984B6&&sub_10004420时FOV后处理 | 已Fix-116 camera_post改为camera_fov_race()&&race_mouse_mapping() |

## Batch 134：sync(0) load-slide pending 判定改用调用栈扫描（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10021320 / 0x1001DFF0 | sync(0)扫描调用栈0..=0x30 dword命中4E79B0..4E7AC7或4F73B0+0x369→置110B3894 | 已Fix-117 x86 _THRASH_sync@4 naked捕获caller/esp，gpu::sync0_pending_mode按范围扫描；host保留启发式 |

## Batch 135：clearwindow load-slide 检测补齐 sub_1001DFF0 栈扫描（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001E230/1001E110/1001DFF0 | 直接4E7A53/6F/8B；46CE59栈1..0x28查4E7A4D/69/85；栈0..0x30查4E79B0..4E7AC7或4F73B0+0x369 | 已Fix-118 clearwindow_impl按精确地址/范围实现三项检测，移除旧地址 |

## Batch 136：retail 配置键最终覆盖语义的审计报告对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001B4A0 final overrides | Mailbox/Smooth/CameraInterp/SimTiming=UncappedFPS；PresentWait/PhasePaced/Alignment/Telemetry/LegacyFPS/Hotkey=0；MenuFramePacing=1 | 已Fix-119 about配置报告逐键标注override/forced off/on，补充MovieFixes/Widescreen；仅日志变化 |

## Batch 137：MAD presenter trampoline 返回值/EFLAGS 语义对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001F3F0 | call原0x544FC0 → pushf/pusha → call sub_1001F340 → popa/popf → ret | 已Fix-120 mad trampoline先push eax保存源，call原presenter，pushfd/pushad保存返回，call present_movie，popad/popfd恢复原返回值/EFLAGS后ret |

## Batch 138：MAD format3 2x 水平插值/垂直去隔行转换移植（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x555C10 (a6==3) / 0x560982 / 0x5609DE / 0x56070C | 偶数行2x水平插值；奇数行1..477行相邻行平均+插值；每行318 dword RGB565，640x480 | 已Fix-121 mad.rs实现982/9de等价位运算，present_movie对mode2/fmt3输出640x480；其它格式保持原路径；x86单测13通过 |

## Batch 139：YUV 行转换 inline asm 的 EFLAGS/寄存器约束修正（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| mad.rs::call_yuv_row | 调用sub_56070C会改EFLAGS且f寄存器不能被count/游戏覆盖 | 已Fix-122 显式寄存器eax/edx/ebx/ecx(f call ecx)，移除preserves_flags/nostack，push/pop callee-saved平衡 |

## Batch 140：MAD YUV 表初始化按 retail 深度缓存判定（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x555C10开头 | 仅当byte_5C448C!=dword_9EA9A8时sub_5559A0重建表 | 已Fix-123 ensure_yuv_tables先比较dword_9EA9A8与当前depth，相同则复用；否则调用5559A0且不写回非法depth |

## Batch 141：SURFACE_LOST 呈现恢复路径对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1003D590 present | 区分 OUT_OF_DATE(-1000001004)/SURFACE_LOST(-1000000000)/FSE_LOST/DEVICE_LOST，前者重建恢复 | 已Fix-124 renderer recover_surface() Windows用replace_win32_window重建surface/swapchain，acquire/present遇ERROR_SURFACE_LOST_KHR恢复并继续 |

## Batch 142：FSE lost 重获取路径对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1003D590 present | vkQueuePresentKHR==-1000255000时调用vkAcquireFullScreenExclusiveModeEXT重获取，更新CF70F/日志 | 已Fix-125 renderer end_frame新增ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT分支，Windows复用acquire_fse_with_retry并更新fse_active |

## Batch 143：acquire WSI 重建重试语义对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10034F40 acquire | OUT_OF_DATE/SURFACE_LOST/NOT_READY调用重建并最多重试2次；suboptimal记录flag；DEVICE_LOST返回 | 已Fix-126 begin_frame acquire循环重试<=2，OUT_OF_DATE/NOT_READY recreate、SURFACE_LOST recover_surface，suboptimal warn，DEVICE_LOST保留错误 |

## Batch 144：acquire suboptimal 触发的呈现链重建对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10034F40 / 0x1003D590 | acquire suboptimal置11095B35，present成功时若标志非0调用10034DF0("suboptimal-acquire",0)重建swapchain并清标志 | 已Fix-127 Renderer.acquire_suboptimal记录，end_frame present成功后recreate_swapchain并清标志 |

## Batch 145：DEVICE_LOST 渲染挂起状态对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10028410 / 0x10034F40 / 0x1003D590 | DEVICE_LOST记录一次并置11095A9E=1挂起，后续路径跳过；清ABD/B35/... | 已Fix-128 Renderer.device_lost+mark_device_lost，begin_frame早退，fence/acquire/present DEVICE_LOST置挂起并返回Ok(false)/Ok(()) |

## Batch 146：nfs4-gfx 日志桥接驱动日志（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| nfs4-thrash-driver 日志 | 零售sub_10022400/22360写关键Vulkan日志；我方gfx用log facade但无logger | 已Fix-129 DriverGfxLogger桥接，Error强制log_emit(error=true)，Info/Warn走log_line marker过滤；about/init安装OnceLock |

## Batch 147：YUV 表初始化写回深度缓存与 format3 宽度校验（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x555C10 表初始化 | 合法depth(15/16)调用5559A0后写dword_9EA9A8=depth | 已Fix-130 ensure_yuv_tables在depth合法时写回9EA9A8；非法depth不写 |
| mad.rs format3 | 源宽需偶数（每行width/2 dword） | 已Fix-130 format3条件增加width%2==0 |

## Batch 148：unlockwindow 全路径无副作用对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020290 unlockwindow | 与selectdisplay同址，返回1无任何呈现/swapchain副作用 | 已Fix-131 删除CPU fallback下present_current分支，全路径仅日志+返回1；呈现由pageflip负责 |

## Batch 149：lockwindow 描述符 stride/format 随当前视频深度更新（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020D20 lock descriptor | dword_1008F0F4=width*(bits>>3)；format=bits32?6:(bits15?3:4) | 已Fix-132 State::make_lock按state.bits计算stride/format；Data指针保持稳定，内部shadow仍BGRA8 |

## Batch 150：host 冒烟补 16bpp lockwindow 描述符断言（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| nfs4-thrash-host 冒烟 | 需覆盖mode21=640x480x16描述符 stride=1280 format=4 | 已Fix-133 增加setvideomode(21,0,1)+lockwindow断言后恢复mode1；64/32-bit冒烟通过 |

## Batch 151：MAD a6=1/2 影片行缩放路径补齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x555C10 (a6==1/2) / 0x5607DF / 0x5608A6 | a6!=0 v8=2；偶数行5607DF(EAX行,EDX目标,EBX=width/2)输出2dword/迭代；a6=2奇数行5608A6(EAX rowA,EDX rowB,ECX=count,EBX=dest)行平均；a6=1奇数行不写 | 已Fix-134 mad.rs新增call_yuv_fn/call_yuv_pair_avg和format12分支，mode2/fmt1/2输出2x 640x480；fmt3/0保持原路径 |

## Batch 152：兼容 stub 日志调用对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001E590 / 0x1001E5B0 / 0x1001EE30 | createwindow/destroywindow/getwindowtexture经sub_100222F0写"Called ..."日志后返回1；idle(0x1001EE50)无日志返回1 | 已Fix-135 三导出增加log_line("Called ...")；返回值/无副作用不变；idle保持无日志 |

## Batch 153：format3 插值逐字节 MSB 清零性质测试（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x560982 / 0x5609DE | 7-bit掩码公式输出每个字节bit7为0 | 已Fix-136 新增x86单测断言982/9de输出 (v&0x80808080)==0；x86测试14通过 |

## Batch 154：setstate 状态 4/7 的 load-slide 判定改用调用栈扫描（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020490 / 0x1001E0A0 / 0x1001DFF0 | state4/7且PENDING_MODE非0时，仅sub_1001DFF0栈扫描0..=0x30未命中load-slide地址范围才清110B3894 | 已Fix-137 x86 _THRASH_setstate@8 naked捕获caller/esp，setstate_impl传栈给gpu::maybe_clear_pending_mode_on_state；抽出load_slide_stack复用；host fallback启发式 |

## Batch 155：restore 对进行中帧的完成/丢弃语义对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x100370C0 / 0x100201A0 | 已开始且已acquire帧：sub_1003D590完成/呈现；否则abandoned-acquire重建或reset cmd丢弃 | 已Fix-138 gpu::restore_reset在frame_active时先gpu.present()完成帧并记录日志，再renderer.restore_reset等待idle/清pacing |

## Batch 156：load-slide 栈范围扫描单测（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| gpu::load_slide_stack | 扫描0..=0x30 dword，命中4E79B0..4E7AC7或4F73B0+0x369 | 已Fix-139 新增边界/null/末位单测；driver lib测试10/15通过 |

## Batch 157：clearwindow load-slide 判定抽函数与边界单测（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001E230 / 0x1001E110 / 0x1001DFF0 | 直接4E7A53/6F/8B；46CE59栈1..0x28查4E7A4D/69/85；栈0..0x30查两段范围 | 已Fix-140 抽出clearwindow_load_slide；栈字改u32读取修复64-bit未对齐；新增clearwindow_tests边界单测 |

## Batch 158：场景恢复后的 camera FOV/race 状态清理 hook 补齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10019EC0 / 0x1001AB00 / 0x5111A9,0x5111CF | precontext安装后替换两处CALL为10019EC0；调用原函数后执行10014770/10006B80/10019E40并保留返回/flags | 已Fix-141 precontext.rs安装两个场景恢复trampoline，校验期望字节，调用scene_restore_after清CAMERA_FOV_RACE并在非wide时hud reflow；pose历史层未装无需状态 |

## Batch 159：camera projection normalize 门控修正（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10019DA0 / 0x10006F40 / 0x100068D0 | 0x10006F40仅需a1!=0&&sub_10004420()；0x100068D0才需byte_110984B6&&sub_10004420() | 已Fix-142 camera_post的H归一化改为仅race_mouse_mapping()门控，不再被camera_fov_race错误阻挡 |

## Batch 160：camera lens 阈值与窗口尺寸 fallback 精确对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10007260 | 逻辑尺寸0时GetClientRect；lens>0.000099999997&&<=100000 | 已Fix-143 camera_pre增加client_size fallback并改阈值 |
| 0x10006F40 | lens>=0.000099999997；H/V>0.000099999997&&<=100000 | 已Fix-143 camera_post H/V下限改0.000099999997 |

## Batch 161：camera post 的 lens 恢复不再受 arg==0 影响（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10019DA0 / 0x100074A0 | post helper 0x100074A0不接收arg且始终执行；0x10006F40/0x100070A0才检查a1!=0 | 已Fix-144 camera_post仅game_loaded早退，H归一化加arg!=0条件，lens恢复始终执行 |

## Batch 162：场景恢复 wrapper 中 sub_10019E40 的 no-op 语义修正（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10019EC0 / 0x10019E40 / 0x1002A930 | Widescreen=0时sub_1002A930因RaceWidescreen/ACF均为false直接返回；Widescreen=1时10019E40直接返回，故wrapper中10019E40为no-op | 已Fix-145 scene_restore_after移除hud::reflow(false)调用，仅清CAMERA_FOV_RACE |

## Batch 163：MAD stream guard 补丁操作码改为零售 E9（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001EF50 / 0x52E127,0x52E13B,0x52E263 | 三个STREAM guard补丁首字节均为E9(jmp rel32)，guard通过jmp ds:continuation返回，非CALL | 已Fix-146 patches.rs apply_movie_stream_guards首字节E8→E9，偏移计算不变，栈布局与零售一致 |

## Batch 164：Perspective unlock / auxiliary car LOD 补丁操作码改 E9（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001B3C0 / 0x4962E1 / 0x10018180 | 新字节E9 rel32 90；wrapper末尾jmp dword_10078E78(0x4962EC) | 已Fix-147 apply_perspective_unlock首字节0xE8→0xE9，保留NOP/rel32 |
| 0x1001B4A0 / 0x50D158 / 0x1001B150 | 新字节E9 rel32 90 90；wrapper末尾jmp ds:50CE24[eax*4] | 已Fix-147 apply_lod_fixes aux 7字节补丁首字节0xE8→0xE9，保留NOP NOP |

## Batch 165：smooth clock hook 返回值/全局写入与 EFLAGS/寄存器契约修正（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001A740 / 0x1001A150 | pushf/pusha调用后popa/popf；把预测值写853B30，EAX返回dword_110990E0(原生tick)，使853B48得到原生tick | 已Fix-148 smooth global_asm改pushfd/pushad+[esp+28]保存返回+popad/popfd；publish写853B30但返回native |

## Batch 166：LOD track/car hook trampoline 的寄存器/EFLAGS/返回值契约对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001AF80 / 0x1001AEC0 | 保存EAX/EDX调用原函数；pushf/pusha，仅替换保存的EAX为clamp结果，popa/popf恢复post-call寄存器/EFLAGS，lea esp+8 | 已Fix-149 track trampoline改push eax/edx+pushfd/pushad+[esp+28]写回+popad/popfd+add esp8 |
| 0x1001B070 / 0x1001AFB0 | 保存EAX调用原函数；pushf/pusha，两参数clamp，popa/popf，lea esp+4 | 已Fix-149 car trampoline改两参数调用、post-call EFLAGS/寄存器恢复；lod_adjust_car签名改两参数 |

## Batch 167：CameraInterpolation hook trampoline 契约修正（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1000F800 / 0x51CB5A / sub_1000F650 | 调用原函数后pushf/pusha，call采样，popa/popf，ret | 已Fix-150 trampoline改为call original;pushfd;pushad;call sample;popad;popfd;ret，修复旧实现误写[esp]破坏EDI/丢EAX返回值的错误 |

## Batch 168：pre-context hook trampoline 调用栈形状/flags 对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10019D60 / 0x43A6F0 | pre helpers后push eax再call原函数，post helper后lea esp+4丢弃参数槽（不改EFLAGS） | 已Fix-151 trampoline加入push eax、lea esp+4，重算observe/original相对偏移 |

## Batch 169：input alignment hook 尾跳原消费者语义修正（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001A840 / 0x51C9FF / 0x521520 | 调整EAX后popa/popf，jmp dword_10078E9C=0x521520尾跳原analog consumer | 已Fix-152 _thrash_input_align尾部ret改jmp [INPUT_ALIGN_ORIG]；install时写0x521520；当前构建该hook因byte_110B3987=0不安装 |

## Batch 170：MAD presenter trampoline 栈形状/EFLAGS 对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x1001F3F0 / 0x544FC0 | 原presenter无额外栈参数；pushf/pusha上传后popa/popf直接ret，保留post-call EFLAGS/返回值 | 已Fix-153 mad.rs trampoline改用MAD_SOURCE静态保存source，不再push eax；popfd后无add esp，原presenter入口栈与EFLAGS与零售一致 |

## Batch 171：MAD CreateFileA 诊断 hook 保留 LastError（已审/已实现）
| 组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| mad.rs create_file_a_hook | 诊断hook日志写文件可能覆盖CreateFileA的LastError | 已Fix-154 调原函数后保存GetLastError，日志扫描后SetLastError恢复再返回句柄 |

## Batch 172：DirectInput GetDeviceData hook ABI 复核（已审/无行为修改）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10005900 / win32.rs get_device_data_hook | 零售读取5个栈dword(this,cbObjectData,data,inout,flags)并ret 0x14（5参数stdcall，非thiscall）；gate/scale/空检查与0x10005900一致 | 已复核extern "system" 5参数生成ret0x14；无需行为修改，仅补注释防止误改ABI |

## Batch 173：THRASH_setvideomode 完成进行中帧语义对齐（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020D20 / 0x100370C0 | MODE_REUSE与重建分支均先调用0x100370C0；已started+acquired帧通过sub_1003D590完成呈现 | 已Fix-155 gpu::set_videomode开头在frame_active时gpu.present()完成当前帧并记录日志，再reset_pacing/set_mode |

## Batch 174：setvideomode 配置持久化仅在 advertised 模式生效（已审/已实现）
| EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10020D20 / 0x1001EE60 | 仅当模式表项有效(v6!=NULL)且mode2..44时写0x7C3D20/24/28及0x741D70 | 已Fix-156 setvideomode新增advertised判断，仅advertised且2..44才持久化；无效模式回退不再写配置 |

## Batch 175：日志 allowlist 与 F81/F90 设备诊断日志对齐（已审/已实现）
| EA/组件 | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x10021E00 / 0x10021F80 | off_10079500 起22项为INFO allowlist；off_100794C0起16项为deny列表；[DIAG]/[PERF]属deny | 已Fix-157 RETAIL_LOG_MARKERS改为22项allowlist并新增测试；NFS4_THRASH_LOG开发覆盖保留 |
| 0x100281D0/28290/28350 | 三张40B摘要表无任何写入者，active恒0；[DIAG]不在allowlist，摘要日志不可达 | 复核确认死诊断；不实现伪造生产者，文档标记不可达 |
| 0x100238B0 / 0x100249E0 / 0x1002D390 / 0x1002D080 / 0x1002E470 | 最终配置PRESENT_TIMING/FSE请求为0；FSE扩展仅WindowMode=4启用；日志字符串固定 | 已Fix-158 Renderer查询并记录capability日志、present mode日志、Depth/MSAA失败日志、semaphore日志、FSE日志；FSE实例扩展仅在requested时探测 |

## Batch 176：场景恢复第二站点目标修正与 map-text 队列 hook（已审/已实现）
| 站点/EA | 结论/关键证据 | 我方对应/差异 |
|---|---|---|
| 0x5111A9,0x5111CF / 0x510E30 | 两站点rel32分别-894/-932，计算目标均为0x510E30；旧第二目标0x510E56错误 | 已Fix-159 SCENE_RESTORE_SITES第二target改0x510E30，新增rel32计算测试 |
| 0x52F782 / 0x100013E0 / 0x100013B0 | Widescreen hook保存旧queue count调用原0x52F420，再按marker=[EBP+8]写byte_110984C0[old]= (marker==0x4DDF74) | 已Fix-160 新增maptext.rs trampoline/hook与512 marker表；Widescreen about安装；测试站点目标与marker边界 |
| 0x10019D60 pre顺序 | 19C30→19CC0→2A860→19D50 | 已Fix-160 pre_context_observe重排为19CC0→2A860→19D50（19C30待pose接入） |

## Batch 177：F39/F91 overlay 几何模块与调用者返回地址接线（进行中）
| 函数/组件 | 结论 | 我方实现 |
|---|---|---|
| 0x10028B40 / 0x1003A500 / 0x10039380 / 0x10039D20 / 0x1003B160 / 0x1003A560 / 0x1003ABD0 / 0x10038680 | 已按反编译精确移植，含10个特殊返回地址、纹理槽门禁、box/panel/label缓存、UV裁剪 | 新增 overlay.rs（11 tests）并接入gpu |
| 0x10037F40 / 0x10037F80 / 0x100381E0 / 0x100385C0 / 0x10038370 / 0x10038820 / 0x10039060 | 线宽/黄线/bbox/横竖网格/OFFSET规则已移植 | gpu drawline/linestrip/linemesh接入overlay辅助；返回地址捕获 |
| drawquad/drawquadmesh/drawtri/drawtrifan/drawtristrip/drawtrimesh/drawlinemesh/drawsprite/drawspritemesh exports | 我方x86导出改为naked wrapper，捕获[esp]返回地址（quadmesh另传EBP） | lib.rs完成；x64保持THRASH_*导出 |
| 0x1001E6F0 stack marker check | EBP链、fs:[4]/fs:[8]栈界、0x52F8E7返回地址、[edx-8]<0x200 | maptext::lookup_drawquadmesh_marker实现（x86） |
| 0x10034C30 bit4 | CF76E && !B16 | ThrashDriver::apply_flags已接bit4 |
| 未完成 | 0x5114DE HUD stage hook、0x1002A930/2A860/2A3A0状态机、overlay layer/composite render pass | 下阶段 |

## Batch 178：HUD stage hook 与 HUD request 状态（进行中）
| 站点 | 结论 | 我方实现 |
|---|---|---|
| 0x5114DE -> 0x10019E60 | HUD stage 前无条件调用0x1002A930；默认Widescreen安装 | precontext::install_hud_stage_hook(); trampoline pushfd/pushad→gpu::hud_stage→popad/popfd→call 0x511320→ret；Widescreen about安装+rel32测试 |
| 0x1002A930 | race widescreen/legacy race时置byte_11095B24=1，flush，计算HUD area，split资源满足时切层2 overlay pass | gpu::hud_stage置HUD_REQUEST并ensure_frame；split pass切换待renderer overlay API |
| 0x1002A860 | 条件满足时清byte_11095B24/A67并刷新viewport | pre_context_observe清HUD_REQUEST（原有stretch清理保留） |

## Batch 179：F39/F91 split overlay renderer pass/composite 接线（已实现，默认路径）
| 组件/地址 | 结论 | 我方实现 |
|---|---|---|
| 0x1002E5E0/0x1002E030/0x1002E210/0x1002D790 | 两层 overlay image/render pass/framebuffer/descriptor；composite pass | nfs4-gfx Renderer新增两层资源、clear/load/composite pass、composite shader/pipeline，随swapchain重建 |
| 0x10029E80/0x1002A130/0x1002A3A0 | 进入layer2/layer切换/结束时layer1→layer2 composite | ThrashDriver begin_overlay_hud/switch_overlay_layer/composite_overlay；gpu::hud_stage与几何层选择调用 |
| 0x100346D0 overlay pipeline | CF76E时depthless overlay pipeline表 | Renderer draw_range按overlay pass切换pipeline表 |
| 0x10034C30 bit4 | overlay_active && !alpha_blend | ThrashDriver apply_flags已实现并由begin/composite同步 |
| 残余 | composite精确blend因子未从0x1002F820完整解码 | 暂用SRC_ALPHA/ONE_MINUS_SRC_ALPHA，文档保留近似说明 |

## Batch 180：pose_runtime 接线、blend 表精确对齐与 MAD canvas 标志
| 组件/地址 | 结论 | 我方实现 |
|---|---|---|
| 0x51BD74 / 0x1000ADB0 | 模拟时钟边界/时间线/canonical tick/rebase/子链 | pose_hooks FF05 abs32 trampoline + pose_runtime::on_sim_tick；pose.rs 纯公式 |
| 0x51BD38 / 0x441086 / 0x44166A | central pose 三钩(8F30/8FB0/9060) | pose_hooks 三站点 trampoline + pose_runtime central table + GameSource |
| 0x51CB5A / 0x1000F650/0x1000EB60 | 暂停相机 type23 8槽 pose 环 | camera_sample_thunk -> pose_runtime::on_pause_camera_sample；PoseHistory insert |
| 0x51114B / 0x10019C30/0x10018DA0/0x10014210 | pre/post context pose 采样/写回 | pre_context_observe→on_pre_context；post trampoline→on_post_context；12030 96B 写回/66183C/V1 |
| 0x5111A9/0x5111CF / 0x10014770/0x10006B80 | 场景恢复 pose flush + 投影恢复 | scene_restore_after→on_scene_restore；gpu CAMERA_FOV_RACE 清零 |
| 0x1002F820 正常/depthless 表 | index1 SRC_ALPHA/ONE_MINUS, 2 SRC_ALPHA/ONE(ONE/ONE), 3 DST_COLOR/ZERO(DST_ALPHA/ZERO), 4 ZERO/ONE_MINUS(ZERO/ONE_MINUS) | renderer create_pipelines 3/4 修正 |
| 0x1002F820 layer 表 | 1 SRC_ALPHA/ONE_MINUS(ONE/ONE_MINUS), 2 SRC_ALPHA/ONE(ZERO/ONE), 3同1, 4 ZERO/ONE_MINUS(ONE/ONE_MINUS), 0关闭 | renderer create_overlay_pipelines 对齐 |
| 0x1002F820 composite | blendEnable=1, xmmword_1007D940={1,7,0,1}, dstAlpha=7: ONE/ONE_MINUS color+alpha | renderer composite pipeline 由 SRC_ALPHA 改为 ONE |
| 0x10029270 前端影片 canvas | 临时保存/设置/恢复 B34/B17 | present_cpu_surface 临时置 movie_canvas=(mode>640x480) |
| F59/F61/F64 残余 | YUV/行转换/流guard/presenter已移植；直传renderer架构等价；不复刻THRASH texture -3840/状态栈与独立0x29270调用 | 等价证据记录；残余列为架构替代 |
| pose 残余 | 0x1000DA90 instance ring/transition, 0x1000C620快照, 0x10016BF0/16670车辆历史, 0x10013560, 0x10011FC0/12D10 | 记录为 UncappedFPS=1 残余，UncappedFPS=0不可达 |

## Batch 181：F39/F91 overlay 接线复核修正与 F81/F90 日志补齐
| 项 | 结论 | 我方实现 |
|---|---|---|
| 0x1001E6F0 EBP 栈链 | dedicated savedregs=caller EBP；旧实现多解引用一层导致 0x55B811+0x4DDF74 几乎不命中 | 已Fix-167 maptext::lookup_drawquadmesh_marker 直接校验 ebp=[ebp]值、[+0x14]=52F8E7、v6=*ebp、idx=[v6-8] |
| 0x1002A130 / 0x10034F40 layer 状态 | 1→2 清 label cache/overlay centers；帧初清 overlay 状态 | Gpu::switch_overlay_layer、ensure_frame 重置 OverlayState；current_layer 取实际层 |
| 0x1003B640 逐quad层选择 | 每quad后切层并清缓存 | quadmesh/spritemesh 按序逐quad quad_run_switch/push；hud_stage 1→2 清缓存 |
| 0x1001EC50/0x1001ED00 trimesh/tristrip | 不把 caller 传入 0x3CAE0；0x457ED7 仅 trifan | 移除 trimesh/tristrip 的 3ABD0/457ED7；trifan 保留；三角不再强制切层 |
| 0x100381E0/0x10039100 line layer1 | 需 0x37F40 widescreen&&scale_h>1.001 门禁 | line_layer1_flag 接入 drawline/linestrip/linemesh |
| 0x1003B640 fallback | 39380/39D20/3A560 失败后按 gate/纹理≤16x32/rhw<0.99/bbox≤64 绕中心乘 scale_h | overlay_fallback_3b640 + 3 个单测 |
| 0x10005E30/0x1003B120 map offsets | 读0x8ADBF4/0x729284/0x8ADC04表；默认(7,1)，flag+index8..11→(16,16) | win32::update_map_offsets/map_offsets；OverlayGate.map_offset_x/y |
| HUD request | 0x1002A860 清 B24；旧 Gpu.hud_request 未清 | 删除 Gpu 字段，统一 HUD_REQUEST 原子（pre_context_observe 清零） |
| 0x1001E6F0 marker 早退 | 栈链找到索引后即使早退也清 byte_110984C0[idx] | draw_quadmesh_caller 入口 lookup，所有路径末尾 clear_marker |
| F81/F90 日志(0x100238B0/1002CF10/100249E0/1002CD50/1002E470/10023710/1003D590) | 补齐 allowlist 内日志、semaphore 日志、FSE hmonitor/lost 门控；新增 present timing/pacing 纯统计单测 | Fix-168 renderer.rs；gfx 14 passed |
| 残余 | 实机 Vulkan layout/HUD 时序/map-text 命中率需运行验证；overlay 40B 展开与独立 0x10029270 非 YUV 调用属架构替代 | 审计记录 |

## Batch 182：pose_runtime 深层子链（已实现，残余已登记）
| 地址 | 结论 | 我方实现 |
|---|---|---|
| 0x1000CB50 | 通用环插入含满8移位/等时间覆盖/乱序清空/aux_d/e | insert_ring_pose + 单测 |
| 0x1000DA90 | instance ring/transition/全局复位/非tracking插入/LABEL_104/LABEL_131/module表基本更新/奇数tick tail | da90_core + build_da90_camera + update_module_table，on_sim_tick调用 |
| 0x1000C620 | 2×2×2144快照维护(mode/type19跳过/模板清零) | SnapshotEntry repr(C)2144 + update_snapshots_with，on_sim_tick调用 |
| 0x10011FC0/0x10011CB0/0x10012530 | instance选择与通用主环插值/V1 offset | select_instance_ref/sample_history_pose/sample_11cb0/apply_v1_offset |
| 0x10018DA0/0x10014210 | pre/post context central路径/104B cache/投影恢复/直接写回 | on_pre_context重写、on_post_context_inner |
| 0x10012D10 | lens投影比例门控与scalar1区间插值 | projection_ratio_12d10 + apply_projection_scale + 首次保存H/V |
| 0x1000EB60/0x1000F650 pause | incremental/full reset状态 | on_pause_camera_sample修正 |
| 0x10014770/0x10006B80 | scene restore | source写回保留前缀+清out_flags低字节/context_applied |
| 残余 | 0x1000C000, 0x10016BF0/10016670, 遥测0x10003CF0/26B0/2500, 0x10013560, 0x10012640, 0x10011130/10790/10E00近似, 0x661A88→unk_110A5180快照, 0x1000B910/C5D0/B690近似 | 记录于文件顶部与审计§3.83.2 |

## Batch 183：MAD/CPU surface 复核修正（agent-4 结论 + Fix-170）
| 项 | 结论 | 我方实现 |
|---|---|---|
| byte_11095B34/B17 | 本零售构建恒0（.data零初始化，仅0x10020D20清0；0x10029270 require non-zero才写回）→ 4:3居中分支死 | 删除临时movie_canvas置位与FRONTEND_MOVIE_CANVAS日志；movie_canvas_rect改逻辑(0,0)-(640,480)映射 |
| 0x10029270 描述符 | 静态 0x1008C5C4..D4：0x10095A50/640x480/pitch1280/fmt4；fmt3/5/6与pitch复制不可达 | 直接renderer上传架构等价；不hook独立0x29270（仅0x1001F340调用链，无其它来源） |
| 0x1001F340/0x1001F3F0 | presenter call-site与调用链一致 | 既有Fix-153/146保持 |
| 大影片像素链 | 320x240 fmt1..3、x=y=0、2x；YUV行算法/stride/RGB565→RGBA穷举0 mismatch | 既有实现等价，已核 |
| 0x10029270 影片绘制状态 | 强制clamp/depth off/zwrite off/cull0/blend off/alpha-test off/706 off/specular off后恢复 | renderer::draw_movie 保存/强制/恢复；present_cpu_surface调用 |
| 0x100370C0 在帧完成 | 先完成/呈现在帧 | present_cpu_surface 若gpu.frame_active先gpu.present() |
| 0x10034F40 最小化 | IsIconic跳过帧 | win32::window_iconic + present_cpu_surface门控 |
| 残余 | THRASH texture -3840生命周期/状态栈；update_texture仅L0 mip不重建；direct renderer绕过ensure_frame gamma/perspective；非默认源格式 | 审计记录 |

## Batch 184：Fix-167/170 二次复核修正
| 项 | 结论 | 我方实现 |
|---|---|---|
| create_pipelines depthless key | depth=false 仅注册 zfunc=0；draw_movie/ui 用 zfunc=3 会 miss 回退 depth+blend | renderer draw_range 归一并改 zfunc=0；draw_movie zfunc=0 |
| 0x10038820/0x10038E50 网格层/线宽 | used_box_8190(30%背景)→layer1，否则layer2(1→2清缓存)；线宽=0x37F80(4DE8DF)=scale_h | gpu网格分支按 used_box_8190 选层、line_special_scale 线宽 |
| 0x10029270 quad尺寸 | 静态CPU surface 640x480，不按逻辑模式min | movie_canvas_rect 固定(0,0,640,480)+测试 |
| 0x1003B640 fallback精度 | center/scale double | overlay_fallback_3b640 改f64 |
| 0x10005E30 cursor有效位 | byte_11095A9D 仅合法坐标置位，非法保留旧值 | win32 NATIVE_VALID + last valid返回；overlay_gate.cursor_valid |
| 0x10005E30 HUD B24 | race=0 时清 | pre_context_observe else 清HUD_REQUEST |
| 0x1003D310 0x457ED7失败 | 全量3ABD0失败→逐三角仍带caller重试 | overlay_tri_vertices 返回bool；trifan失败回退逐三角 |

## Batch 185：pose snapshot/early refresh/module快照/rebase（Fix-172）
| 地址 | 结论 | 我方实现 |
|---|---|---|
| 0x1000B910/0x1000C000 | unk_1008F920 2144B 快照构建/恢复，含全部match/delta/freq16条件 | Snapshot920 repr(C)2144 + build/refresh/restore；da90/pause/pre接入 |
| 0x1000B150/B540/B690 | 相干相机双指数平滑/state1540/type23 pause filter | B150State/b150_update/b540_apply/b690；pre-context按385F调用 |
| 0x1000C5D0 | 清word_110CF2EC/10094488/110B3884；仅末instance invalid时清count | clear_context_c05d0精确化 |
| 0x10013560 | early pose refresh(门控/slot/type19/snapshot/写回/cache) | early_refresh_13560接入post_context；成功early分支返回true |
| 0x1000CF10 3448B | module 3448B snapshot清空/code去重/global命中清全局 | module_snapshots[16][u8;3448]+cf10_apply_slot；生产者15C50/16290残余 |
| 0x1000A320 | global/snapshots ts-freq/64; instances delta; modules ts-freq/32+T2 | apply_rebase精确化；64/1024/600表随vehicle表待补 |
| 残余 | 0x10013080; 0x10015C50/16290; 0x10016BF0/16670; 遥测03CF0/26B0/2500; 0x10012640/11130/10790/10E00; native refresh; 0x100648D0用exp | 审计§3.86.2 |

## Batch 186：pose_vehicle 模块与集成（Fix-173）
| 地址 | 结论 | 我方实现 |
|---|---|---|
| 0x10016BF0 | 1024x48缓存+游戏64x52源表/64x32mirror时间戳维护 | pose_vehicle VehicleTables + on_sim_tick；guarded读0x8AE388 |
| 0x10016670 | 游戏600x128源表→600x184历史表(8槽)更新 | pose_vehicle on_sim_tick；guarded读0x87F76C |
| 0x10011130 | types1/2/7/24 module区间/正交/cofactor/C环/alpha取module | interpolate_11130并接入sample_11cb0 |
| 0x10010790 | type4/6 module主环+V2位置叠加/freq32容差 | interpolate_10790并接入sample_11cb0 |
| 0x10010E00 | type3..6 extrapolate(only position) | extrapolate_10e00接入count==1失败/at_start |
| 0x10012640 | 车辆朝向重建(type23 effective_pos/角度/scalar2) | reconstruct_orientation_12640接入post_context(direct path) |
| 集成 | lib mod、init/reset、on_sim_tick、sample_11cb0、post_context | pose_runtime调用pose_vehicle；module按history.field4==module.object查 |
| 残余 | 0x10016D90写入者; A320未平移64/1024/600表; 0x10013080/15C50/16290; 遥测; sin/cos f64 ULP; native refresh配置关闭 | 审计§3.87.2 |

## Batch 187：车辆局部插值钩子链（Fix-174）
| 项 | 结论 | 我方实现 |
|---|---|---|
| 0x50DFAB/50CC5C/50CDC2/50EC5E/521E39/521ADF/4D19EF | UncappedFPS=1 车辆局部插值7站点(原字节校验;6B E9 rel32 90 / 5B E8 rel32) | vehicle_hooks.rs install_hooks + 7 naked wrappers+回调，失败回滚/清flag/reset_all |
| 0x10017960/163D0/163F0/173D0/17280/172A0/16160 | 7 wrapper 保存EFLAGS/寄存器并模拟原指令后跳续接/原被调 | naked wrapper 按零售语义实现 |
| 0x10015BE0/15C50/16180/16290/172C0/177E0/16030 | 门/module快照/帧读写/姿态变换 | pose_runtime+pose_vehicle+vehicle_hooks helpers |
| 0x10016D90/10016F20 | 1024x48缓存写入/游戏0x867520表alpha更新 | insert_cache_entry/cache_scan_16f20闭包guarded |
| 0x1000A320 64/1024/600表 | rebase 平移 mirror/1024/600时间戳 | pose_vehicle::on_rebase由apply_rebase调用 |
| lib.rs | mod声明与uncapped安装调用 | 已接入 |
| 残余 | 0x1001B220 headlight chain(0x10017400/17620/176C0/17700, 站点0x432FE0); 0x10013080; telemetry计数; byte_110990FF折叠; snapshot指针生命周期 | 审计§3.88.2 |

## Batch 188：0x10013080 与 0x1001B220 headlight 链（Fix-175/176）
| 项 | 结论 | 我方实现 |
|---|---|---|
| 0x10013080 | early refresh snapshot重置后从末instance重建history(最后6项,sample_11cb0+V1+12640+CB50) | rebuild_history_from_instance_13080接入0x10013560 |
| 0x1001B220 | headlight钩子安装(门/哈希校验/trampoline/站点0x432FE0 E9 rel32 90 90) | vehicle_hooks install_headlight_hooks + lib.rs接入 |
| 0x100176C0/17620/17400 | fxsave/fninit/wrapper; module 3448B snapshot催化headlight pose; 调0x44E620 | naked headlight_wrapper + guarded 0x44E620/0x4F02B0 |
| 0x10017700/17710 | snapshot+64/68/72 delta通知0x4F02B0 | hook_177e0里调用guarded 0x4F02B0 |
| 残余 | tire-spray 3站点(0x527852/0x528592/0x529699→0x10016B80/BA0/BC0, 0x10016450/164E0/169B0, byte_110990FF=1); telemetry计数; 指针生命周期; 0x1000DA90近似; 遥测/native refresh不可达; sin/cos ULP | 审计§3.89.3 |

## Batch 189：tire-spray 3 站点钩子链（Fix-177）
| 项 | 结论 | 我方实现 |
|---|---|---|
| 0x527852/0x528592/0x529699 | tire-spray 3站点(5B call→0x527350/6B/6B;续接0x528598/0x52969F) | vehicle_hooks install_tire_spray_hooks + 3 naked wrappers，失败回滚清tire门 |
| 0x10016B80/BA0/BC0 | 3 wrapper：0x16450/164E0/169B0 前后处理与原指令模拟 | naked asm 按反编译 |
| 0x10016450/164E0/169B0 | EAX/EBP范围映射、table_600清/插值 | pose_vehicle table_600 helper + vehicle_hooks helpers |
| byte_110990FF | tire安装成功=1，0x10016670门=vehicle&&tire | pose_runtime set/get_tire_spray_enabled；pose_vehicle on_sim_tick门控 |
| lib.rs | vehicle安装后tire→headlight顺序调用 | 已接入 |
| 残余 | TIRE_ATTEMPTED可重试差异; 本地指针生命周期; telemetry计数(Round6); 0x1000DA90近似; sin/cos/exp f64; 遥测/native refresh不可达 | 审计§3.90.2 |

## Batch 190：THRASH_FRAME_HASH_LOG 帧探针统计（Fix-178）
| 项 | 结论 | 我方实现 |
|---|---|---|
| byte_110A516C | 0x1001B4A0 读 THRASH_FRAME_HASH_LOG 设置；0x10009BD0 不清 | about()每次读env→pose_runtime::set_frame_probe_enabled |
| qword_11098468 | 0x1000DA90 active camera/central解析成功+1 | da90_core计数 |
| xmmword_11098470/80 | 0x10018DA0 central入口/cache命中/alpha区间/fallback | pre_context_central计数 |
| xmmword_11098490/A0 + 92B hash | 0x10013560/0x10014210 写回计数与92B变化比较 | early_refresh/on_post_context统一计数，w90/wa0与pose_hash |
| xmmword_110984A0+8 | 0x100177E0 成功 | vehicle_hooks hook_177e0→frame_probe_note_177e0 |
| NFS4_GetFrameProbeStats | 0x10012280 80B布局 | lib.rs导出按FrameProbeSnapshot写dword0=2/flags/count/四块 |
| 残余 | 实机验证边界; 架构等价(40B展开/MAD/纹理-3840); 不可达(遥测/present timing/F81/native refresh); ULP sin/cos/exp; 内部近似(module表/重试/指针生命周期/92B) | 审计§3.91.2 |

## Batch 191：蓝屏后全量复核（Fix-179）
| 项 | 问题/结论 | 修复 |
|---|---|---|
| thrash.wgsl colour-key | 零售 AND(r&&g&&b<=eps) 误写 OR；state706=1 使车体/字体像素被大量 discard（菜单视觉异常直接原因） | 改为 && 并重建 SPIR-V |
| record_upload_commands mip layout | 缺 mip0 DST→SRC 转换；复用纹理 mip oldLayout 误用 UNDEFINED；最终 barrier 声明错误（非法 Vulkan 用法，可诱发设备丢失/驱动异常） | 补 mip0 转换；mip≥1 first_use 决定 UNDEFINED/SHADER_READ；所有层先到 TRANSFER_SRC |
| overlay reset 位置 | 在 update_texture_rect 内置 Closed/reset，帧中会被调用导致 render pass 未闭合提交；begin_frame 未 reset | 移入 begin_frame |
| free_texture/reset_textures | 仅 wait_idle 不结束录制中的 cb；帧中 tfree/treset 后资源仍被引用 UAF | gpu.treset/tfree 先 present 活动帧 |
| freeze ready_images | 冻结纹理未加入 ready_images，load-card 背景被丢弃 | blit 后插入 |
| fog_depth 偏移 | Rust 写 84/88；WGSL 对齐在 88/92 | 改 88/92 |
| swapchain TRANSFER_SRC | freeze/capture 未检查 usage | 加 swapchain_transfer_src 门控 |
| update_texture_rect | 缺 SHADER_READ→TRANSFER_DST 依赖/barrier；u32 加法溢出 | 正确 barrier + device_wait_idle + checked_add |
| draw_range ui key | 硬编码 cull0/blend1 覆盖 view_key | 统一使用 view_key（仅 !depth 时 zfunc=0） |
| gpu 输入边界 | read_vertices/indices 无校验；count 乘法溢出；sprite obj 未校验；tupdate/talloc 无上限；x/y/u/v NaN | VirtualQuery 可读校验+上限+checked 算术；sprite 范围；tupdate/talloc 校验；NaN 清零 |
| on_post_context | 默认 UncappedFPS=0 仍读 context/camera 指针 | 加 ready/central early-return |
| HUD font / DInput | 字体写未保护；DInput count 无上限 | protected 写；clamp 0x100 |
| LOD hooks | popfd 后 add esp 破坏 EFLAGS | 改 lea esp |
| clearwindow/drawlinestrip@12 | 依赖 tail-call / 返回 1 桩 | naked jmp / 转发实现 |
| 残余 | try_borrow_mut 未全量替换；缺 race UI viewport hook 0x5111DE；tupdaterect 桩；蓝屏内核根因无 dump 未证；未实机验证 | 见审计§3.92.2 |
