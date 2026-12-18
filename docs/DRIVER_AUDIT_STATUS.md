# THRASH 驱动审计当前状态与修复索引

> 生成日期：2026-12-17。范围：`crates/nfs4-thrash-driver`、`crates/nfs4-thrash-host`、`crates/nfs4-gfx` 与零售 `vulkana.dll` 全部 1525 个函数/导出。证据与逐函数对照见 `docs/DRIVER_AUDIT.md`、`docs/DRIVER_AUDIT_LEDGER.md`、`docs/DRIVER_FUNCTION_APPENDIX.md`。

> 复核进行中：已完成 Fix-001..Fix-179；残余差异见 §4。

## 1. 审计覆盖与可复核产物

- 零售函数归档：1525 个，`pending=0`（core_driver 455、driver_support 138、cpp_runtime 48、crt 863、cleanup 21）；生成器 `tools/research/generate_driver_function_appendix.py`。
- 差异台账：`docs/DRIVER_AUDIT_LEDGER.md`。
- 逐函数附录：`docs/DRIVER_FUNCTION_APPENDIX.md`。
- 原始证据：`re/decompiled/vulkana/all/`、`re/decompiled/vulkan/`、`re/ida/bin/drivers/vulkan/vulkana.dll`、双方日志（`build/` 历史日志）。

## 2. 导出层与核心 ABI 状态

- PE 导出表：零售/我方均 **48** 个名字（47 个 `_THRASH_*@N` + `NFS4_GetFrameProbeStats`），逐名一致；`DllEntryPoint` 是入口点不是导出。
- 描述符 `size=208`；45 模式表/34 格式状态/10 未知项与零售 DLL 静态数据逐项一致。
- 42 个唯一 THRASH 导出实现、5 个兼容 alias/stub、`NFS4_GetFrameProbeStats` 成功/失败路径 host 断言覆盖。

## 3. 修复索引（Fix-001..Fix-179）

| Fix | 摘要（首条记录标题） |
|---|---|
| Fix-001 | 描述符模式表/格式位改正（A-001、A-002 |
| Fix-002 | 状态语义修正（A-004 的状态部分 |
| Fix-003 | drawlinestrip 计数语义 |
| Fix-004 | 纹理解码格式（见 F41 |
| Fix-005 | mip 层数策略（见 F42 |
| Fix-006 | 基础路径 |
| Fix-007 | 纹理句柄 4097（见 F44 |
| Fix-008 | /Fix-009 |
| Fix-009 | present mode/minImageCount/recreate 保持 |
| Fix-010 | Widescreen 开关与 graphics bits 静态补丁 |
| Fix-011 | 配置读取语义（FPSLimit/LOD/Smooth 最终覆盖/Alignment |
| Fix-012 | 日志（见 F65 |
| Fix-013 | INI（见 F66 |
| Fix-014 | MSAA/各向异性（见 F67 |
| Fix-015 | ，部分 |
| Fix-016 | Perspective availability callbacks（F55 部分 |
| Fix-017 | LOD 谓词修复 + auxiliary car hook |
| Fix-018 | 分辨率 tie-breaker hook |
| Fix-019 | Perspective/Lens Flare 解锁（F55 完成 |
| Fix-020 | triple-buffer 变更联动 swapchain 重建 |
| Fix-021 | Perspective 双 UV 路径 |
| Fix-022 | smooth clock 大间隔接受分支 |
| Fix-023 | Hz front-end pacing 近似 |
| Fix-024 | Renderer Drop 资源清理 |
| Fix-025 | MEMORY[0x8287D4]=1 |
| Fix-026 | present semaphores per swapchain image |
| Fix-027 | native race DInput 缩放 + Widescreen 状态 |
| Fix-028 | MAD stream guards |
| Fix-029 | persistent frame copy + readrect GPU path |
| Fix-030 | 兼容 ABI 导出 |
| Fix-031 | WindowMode/Monitor/Windowed* 落地 |
| Fix-032 | 剩余导出实现 |
| Fix-033 | HWND 变更保护 |
| Fix-034 | 上传同步修正 |
| Fix-035 | fragment flags 状态接线 |
| Fix-036 | texture address repeat/clamp |
| Fix-037 | gamma 来源 |
| Fix-038 | Z_FUNC 管线 |
| Fix-039 | setstate HWND 路由 |
| Fix-040 | init 顺序 |
| Fix-041 | shader z 钳制与额外 discard 清理 |
| Fix-042 | fog 公式 |
| Fix-043 | 完整顶点线展开 |
| Fix-044 | tfree 资源销毁 |
| Fix-045 | MAD call-site hook |
| Fix-046 | drawline caller/width 特判 |
| Fix-047 | 延迟 HWND 替换 |
| Fix-048 | host 冒烟对齐 |
| Fix-049 | readrect bpp conversion |
| Fix-050 | writerect log-only |
| Fix-051 | export 对齐 |
| Fix-052 | NFS4_GetFrameProbeStats |
| Fix-053 | restore_reset |
| Fix-054 | FrontEndStretch 条件 |
| Fix-055 | race latch |
| Fix-056 | setvideomode 回退 |
| Fix-057 | 清理 |
| Fix-058 | unlockwindow GPU 路径无额外呈现 |
| Fix-059 | FSE 扩展与生命周期 |
| Fix-060 | staging 溢出/回绕安全 |
| Fix-061 | pending flags |
| Fix-062 | precontext pending 轮询 |
| Fix-063 | state 7 write-only |
| Fix-064 | HUD reflow 模块 |
| Fix-065 | HUD hook |
| Fix-066 | trampoline 调用原 presenter |
| Fix-067 | sleep_precise |
| Fix-068 | caps2 查询 |
| Fix-069 | FSE foreground retry |
| Fix-070 | universal projection hook |
| Fix-071 | getstate 回退 |
| Fix-072 | i686 实际构建修复 + 导出集合校验 |
| Fix-073 | 无游戏模块安全化 |
| Fix-074 | 抽取 adjust_fov + 测试 |
| Fix-075 | 抽取 reflow_scale / remap_font_segment |
| Fix-076 | CPU fallback tslot 初始值/treset 清理 |
| Fix-077 | CPU fallback 解码器 |
| Fix-078 | CPU fallback tfree 清理 |
| Fix-079 | setstate 4/7 清除 pending mode |
| Fix-080 | setvideomode 模式 44 上界 |
| Fix-081 | clear color gamma |
| Fix-082 | 描述符 size 字段固定 208 |
| Fix-083 | x38 alpha blend preset 别名 |
| Fix-084 | 描述符字段全覆盖断言 |
| Fix-085 | UncappedFPS 覆盖顺序与 CameraInterpolation section |
| Fix-086 | 成功路径 host 断言 |
| Fix-087 | FSE alternate present mode retry |
| Fix-088 | -slot 纹理上传环 |
| Fix-089 | x2 readrect 缓存与延迟采样 |
| Fix-090 | shader 插值/雾坐标/rhw-z 与 depth bias 门控 |
| Fix-091 | 线宽/线带返回地址分支对齐 |
| Fix-092 | 单帧在飞/acquire=1 semaphore 模型 |
| Fix-093 | camera projection call-site hooks |
| Fix-094 | FPSLimit/mode1 目标相位 pacing 与 spin |
| Fix-095 | frontend movie canvas 4:3 居中缩放 |
| Fix-096 | 顶点/索引存储按需扩容 |
| Fix-097 | 移除遗留 pending 上传路径 |
| Fix-098 | DInput hook 安装条件下沉/移除额外 Acquire 干预 |
| Fix-099 | x240 MAD 影片 frontend canvas 判定修正 |
| Fix-100 | setvideomode 重置 pacer 相位基线 |
| Fix-101 | 纹理释放复用缓存 |
| Fix-102 | pre-context 观察 hook 与 pending 标志生命周期对齐 |
| Fix-103 | memory type 失败回退到 index 0 |
| Fix-104 | setvideomode/客户端尺寸变化触发 swapchain 重建 |
| Fix-105 | CameraInterpolation 最终覆盖语义对齐 |
| Fix-106 | FrontEndStretch 运行时状态与 pre-context 清除 |
| Fix-107 | pre-context 清除 FrontEndStretch 后同帧刷新 viewport |
| Fix-108 | wide 逻辑模式的 surface 适配规则对齐 |
| Fix-109 | 影片 present 视口沿用 0x10029BB0 的 logical area 规则 |
| Fix-110 | smooth clock source-gap/暂停 hold 状态对齐 |
| Fix-111 | DllMain Attach 日志复刻 |
| Fix-112 | UncappedFPS 下 skip-render limiter bypass 补丁 |
| Fix-113 | load-slide 背景卡片沿用 logical area 规则 |
| Fix-114 | clearwindow_keep 快照背景沿用 logical area 规则 |
| Fix-115 | race-widescreen latch 清除与 FrontEndStretch 计算顺序对齐 |
| Fix-116 | camera FOV post-helper 的 byte_110984B6 门控对齐 |
| Fix-117 | sync(0) load-slide pending 判定改用调用栈扫描 |
| Fix-118 | clearwindow load-slide 检测补齐 sub_1001DFF0 栈扫描 |
| Fix-119 | retail 配置键最终覆盖语义的审计报告对齐 |
| Fix-120 | MAD presenter trampoline 返回值/EFLAGS 语义对齐 |
| Fix-121 | MAD format3 2x 水平插值/垂直去隔行转换移植 |
| Fix-122 | YUV 行转换 inline asm 的 EFLAGS/寄存器约束修正 |
| Fix-123 | MAD YUV 表初始化按 retail 深度缓存判定 |
| Fix-124 | SURFACE_LOST 呈现恢复路径对齐 |
| Fix-125 | FSE lost 重获取路径对齐 |
| Fix-126 | acquire WSI 重建重试语义对齐 |
| Fix-127 | acquire suboptimal 触发的呈现链重建对齐 |
| Fix-128 | DEVICE_LOST 渲染挂起状态对齐 |
| Fix-129 | nfs4-gfx 日志桥接驱动日志 |
| Fix-130 | YUV 表初始化写回深度缓存与 format3 宽度校验 |
| Fix-131 | unlockwindow 全路径无副作用对齐 |
| Fix-132 | lockwindow 描述符 stride/format 随当前视频深度更新 |
| Fix-133 | host 冒烟补 16bpp lockwindow 描述符断言 |
| Fix-134 | MAD a6=1/2 影片行缩放路径补齐 |
| Fix-135 | 兼容 stub 日志调用对齐 |
| Fix-136 | format3 插值逐字节 MSB 清零性质测试 |
| Fix-137 | setstate 状态 4/7 的 load-slide 判定改用调用栈扫描 |
| Fix-138 | restore 对进行中帧的完成/丢弃语义对齐 |
| Fix-139 | load-slide 栈范围扫描单测 |
| Fix-140 | clearwindow load-slide 判定抽函数与边界单测 |
| Fix-141 | 场景恢复后的 camera FOV/race 状态清理 hook 补齐 |
| Fix-142 | camera projection normalize 门控修正 |
| Fix-143 | camera lens 阈值与窗口尺寸 fallback 精确对齐 |
| Fix-144 | camera post 的 lens 恢复不再受 arg==0 影响 |
| Fix-145 | 场景恢复 wrapper 中 sub_10019E40 的 no-op 语义修正 |
| Fix-146 | MAD stream guard 补丁操作码改为零售 E9 |
| Fix-147 | Perspective unlock / auxiliary car LOD 补丁操作码改 E9 |
| Fix-148 | smooth clock hook 返回值/全局写入与 EFLAGS/寄存器契约修正 |
| Fix-149 | LOD track/car hook trampoline 的寄存器/EFLAGS/返回值契约对齐 |
| Fix-150 | CameraInterpolation hook trampoline 契约修正 |
| Fix-151 | pre-context hook trampoline 调用栈形状/flags 对齐 |
| Fix-152 | input alignment hook 尾跳原消费者语义修正 |
| Fix-153 | MAD presenter trampoline 栈形状/EFLAGS 对齐 |
| Fix-154 | MAD CreateFileA 诊断 hook 保留 LastError |
| Fix-155 | THRASH_setvideomode 完成进行中帧语义对齐 |
| Fix-156 | setvideomode 配置持久化仅在 advertised 模式生效 |
| Fix-157 | 日志 allowlist |
| Fix-158 | Renderer F81/F90 日志与 FSE gating |
| Fix-159 | 场景恢复目标 |
| Fix-160 | map-text 队列 hook / pre-context 顺序 |
| Fix-161 | F39/F91 overlay 纯几何模块与调用者返回地址/几何分支接线 |
| Fix-162 | HUD stage hook (0x5114DE) 与 byte_11095B24 状态 |
| Fix-163 | overlay layer/composite render pass 与 HUD 状态机接线 |
| Fix-164 | pose_runtime 运行时胶水与 simulation timing/tracking/pause-camera hooks |
| Fix-165 | 常规/layer/composite pipeline blend 因子按 0x1002F820 常量修正 |
| Fix-166 | MAD frontend movie canvas B34/B17 窗口与 F59/F61/F64 等价结论 |
| Fix-167 | F39/F91 overlay 接线复核修正（marker 栈链、层缓存/顺序、fallback、map offsets） |
| Fix-168 | F81/F90 日志字符串与 present timing/pacing 纯统计结构补齐 |
| Fix-169 | pose_runtime 深层子链（0x1000CB50/DA90/C620/11FC0/12D10） |
| Fix-170 | MAD 绘制状态隔离、在帧完成、逻辑几何与最小化门控；B34/B17 恒0 修正文档 |
| Fix-171 | depthless pipeline key、0x38820 网格层/线宽、movie 640x480、fallback f64、cursor validity、HUD clear、trifan 回退 |
| Fix-172 | pose Snapshot920/0x1000B910/C000、B150/B540/B690/C5D0、0x10013560、module 3448B 快照、0x1000A320 rebase |
| Fix-173 | pose_vehicle：0x10016BF0/0x10016670 车辆表、0x10011130/10790/10E00/12640 插值与朝向重建并集成 |
| Fix-174 | 车辆局部插值 7 站点钩子链（vehicle_hooks）与 0x10015C50/10016D90/10016F20、0x1000A320 表平移 |
| Fix-175 | 0x10013080 early refresh module 重建接入 |
| Fix-176 | 0x1001B220 headlight render pose 链与 0x10017700/0x4F02B0 通知 |
| Fix-177 | tire-spray 3 站点钩子链（0x527852/0x528592/0x529699）与 byte_110990FF 独立门 |
| Fix-178 | THRASH_FRAME_HASH_LOG 帧探针统计计数器与 NFS4_GetFrameProbeStats 写回 |
| Fix-179 | 蓝屏后全量复核：colour-key AND、mip 布局、overlay reset 位置、纹理 UAF、输入边界、EFLAGS 等 |

## 4. 残余差异最终登记（截至 Fix-179）

全部 1525 个零售函数已完成逐函数归档（pending=0），Fix-001..Fix-179 已覆盖
F39/F91 overlay、F56/F89/F93 pose/simulation、F77/F78 时钟、F59/F61/F64 MAD、
F81/F90/F92 诊断日志与 THRASH_FRAME_HASH_LOG 帧探针。剩余项分类如下（证据见
`docs/DRIVER_AUDIT.md` §3.91.2）：

- **蓝屏后复核（Fix-179，见审计 §3.92）**：默认配置主菜单蓝屏（Kernel-Power 41，无 dump/停止码）后全量只读复核并修复了：colour-key 着色器 AND/OR 逻辑（菜单车体蓝白条纹/文字缺失的直接原因）、mip 上传 layout 回归、overlay reset 位置错误（潜在未闭合 render pass 提交）、纹理 free/reset 的帧内 UAF、freeze ready_images、fog_depth uniform 偏移、swapchain TRANSFER_SRC 门控、索引越界/指针可读性/数量上限、on_post_context 默认路径多余读取、LOD 钩子 EFLAGS、clearwindow/drawlinestrip@12 包装器。**修复后尚未再次运行游戏**；新增 i686 release DLL 仅部署到 `build/game_test`（未启动），备份 `backup/vulkana_20261216.dll` 保留。
- **仍待处理**：`try_borrow_mut` 全量替换（重入风险）；race UI viewport hook `0x5111DE→0x10019E50`（F91 缺口）；`THRASH_tupdaterect@36` 仍是返回 1 的桩；蓝屏内核级根因因无 minidump/BugCheck 无法证明（mip 非法 layout 是最可疑触发点）。
- **实机验证边界（非代码缺口；本任务按约束未运行 nfs4.exe）**：Vulkan
  overlay/composite 实际呈现、HUD stage 时序、map-text marker 命中率、
  map offsets 实际表值、frame-probe 计数实机值、影片状态隔离观感、vehicle/
  headlight/tire-spray 钩子实际帧寄存器语义。
- **架构等价（有静态/逐字节证据）**：
  - 0x1003B640 CPU 40B 展开由 GPU 着色器展开等价实现（F35/F36）；
  - MAD 直接 renderer 上传与零售 THRASH texture -3840/状态栈像素与 canvas
    几何等价（§3.84）；0x10029270 fmt 3/5/6 与 pitch 分支在零售静态描述符
    下不可达；`update_texture` 仅更新 LOD0；
  - composite blend 已按 0x1002F820/1007D940 修正为 ONE/ONE_MINUS_SRC_ALPHA，
    常规/layer blend 表按 0x1007D900..980 精确对齐。
- **最终配置不可达/no-op**：F81 三张 40B 摘要表（无生产者、[DIAG] 不在
  allowlist）；F90 present timing/pacing（requested/presentWaitRequested=0）；
  遥测 0x10003CF0/0x100026B0/0x10002500/0x10001FB0（flag 0）；native
  refresh 0x10018760/0x10018990（byte_110A5144=0）；0x1001A880 skip-render
  gate 统计（byte_110990FE=0；0x51C9B4 bypass 已实现）。
- **数学等价（ULP 级）**：0x100648D0 exp、0x10064710/0x10065700 sin/cos 使用
  Rust f64（与零售 CRT 数学函数同函数）。
- **内部小近似/风险**：0x1000DA90 的 0x661A88 module 表克隆实现较简；tire-spray
  安装失败清 TIRE_ATTEMPTED 允许重试（retail 一次性）；0x10017400/0x100177E0
  向游戏 0x44E620/0x4F02B0 传入本地指针（未运行验证是否被长期保存）；
  0x1000B910/C5D0/B690 若干分支保守近似；frame-probe pose_hash 仅保存比较用的
  92 字节（最后 4 字节不参与比较）。

## 5. 最新验证矩阵

- `cargo test -p nfs4-thrash-driver --lib`：113 passed
- `cargo test --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib`：122 passed
- `cargo test -p nfs4-gfx --lib`：14 passed
- `cargo build --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib`：通过（PE 导出集合 48 与零售逐名一致）
- `cargo run -q -p nfs4-thrash-host`：64-bit host 冒烟通过（含 mode21 16bpp lockwindow 断言）
- `cargo run -q --target i686-pc-windows-msvc -p nfs4-thrash-host`：32-bit host 冒烟通过（含 mode21 16bpp lockwindow 断言）
- 未运行 nfs4.exe / 零售游戏进程；所有修改基于反编译证据与寄存器/内存布局核对，未做试错式参数尝试。

## 6. 源码/抓帧复核轮（无游戏测试）

- 零售抓帧 `build/rdc/ready1.rdc`（3840x2160、576 draw）+ `build/recon/retail_4k.png`：
  零售 race HUD 是**贴边、宽 ×0.75**（小地图 NDC x∈[-1,-0.79]；Engine 面板
  x∈[0.71,1]；POSITION x∈[-1,-0.74]）。所有 HUD draw 的 viewport/scissor 都是
  全屏，push constants 的 viewport 仍为 3840x2160，顶点为展开后的 NDC，**没有**
  `ndc_x *= 0.75` 的中心压缩痕迹 → `0x10028D50` RACE_HUD_VERTEX 分支在这一帧
  并未作用到这些 HUD 顶点；HUD 尺寸来自游戏侧 HUD layout/reflow。
- `hud::reflow` 根因：`0x10004F30` 的门槛是 `a1 != 0 || 缓存宽高不同`。
  `0x4CE7AB` 钩子传 `a1=1`（force）用于在 `sub_4CE720→sub_4D0310` 重新加载
  HUD 布局（重置 FONT_X/Y 与 16x5 字形表）后重新缩放；我方 `font_reflow` /
  `event_reflow` 只按 font_w/h 缓存判断，force 时被跳过 → 字距/字体度量保持
  native 宽版 → HUD 仍拉伸。已修：force 时不走缓存；并补上零售同一函数缩放的
  5 个字体单位常量 `0x7CB068..0x7CB078`（FONT_UNITS）。
- 上一版 `state706_live`（flush 清 byte_11095B27）虽与零售 0x100362A0 的字面
  行为相近，但实际造成菜单三个下拉按钮鼠标悬停黑线（colour-key 被提前清掉）。
  已整体回退：`overlay_state706()`/flags bit0 恢复读 `states[0x2C2]` 持久值，
  删除 set_state/set_texture/flushwindow 的清零逻辑。
- 仍未查清：树木/石头贴图轻微跳变；撞后黄色对手车透明。
- 抓帧的 sampler 参数与我们的对比：mag/min LINEAR、mipmap LINEAR、aniso 16、
  mipLodBias 0、minLod 0，唯一差异是 maxLod 零售=16（我们原为 12）。已改
  `renderer.rs` default/repeat sampler `max_lod(16.0)` 对齐。零售纹理 mip 级数
  抽样核对（83 张里非 RT 纹理）全部符合 `retail_mip_levels`（任一边<=64→1 级）。

## 7. 宽屏/起步灯/View Distance 结论（2026-12-18，详见 WIDESCREEN_HUD_NOTES.md）

- HUD 宽屏 = 游戏侧 `0x10004F30` reflow（force 旁路 + FONT_UNITS 幂等 orig*scale）。
- state706 是一批次活标志（`0x100362A0` flush 后清 0），持久化会导致车丢组件。
- LOD 跳变 = 游戏内 **View Distance** 档位；FULL(0) 才满足 `sub_1001AC00()==0`
  并让 `sub_438250` 拉平距离阈值。测试存档是 FAR(1)，改成 FULL 后消失。
- 起步灯 = HUD stage layer2：`0x10029DA0` 视口=居中 4:3 区 (480,0,2880,2160)，
  shader screenSize 取该区尺寸 2880×2160 → 纯 +480 平移。`x += mode_w/8` hack 已删。
- 清理：删除调试阶段的自研逐帧 dump(framedump.rs)、RenderDoc rdc 触发模块、HUD/LOD
  诊断计数与 caller 直方图；抓帧/临时脚本清理，仅保留 `build/rdc/ready1.*`。
