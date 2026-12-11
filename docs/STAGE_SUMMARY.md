# 阶段总结（round 93/100，持续更新）

**结论：目标未完成。** 本阶段把"逆向优先"的地基、可运行的渲染/音频/驾驶骨架和
验证体系做出来了；原版 1:1 体验所需的 P1 收尾、P2 物理/AI、P4 流程、P5 实机仍未完成。
本文件如实列出交付、证据与下一阶段入口。

## 1. 逆向（本机 `re/`，gitignore，不入库）

| 二进制 | 函数 | 结果 |
|---|---|---|
| `nfs4.exe` | 6,369 | 6,359 Hex-Rays C + 10 asm 兜底；types.h / globals.csv(7,681) / imports / exports / index.json / 模块图谱 |
| `vulkana.dll` | 1,525 | 1,508 C + 17 asm；THRASH 全导出；SPIR-V 顶点/片元反汇编 |
| `eacsnd.dll` | 296 | 全部 C；19 导出；混音线程/延迟/8 回调契约 |

产物：`re/decompiled/{all,vulkana,eacsnd}`。方法见
[REVERSE_ENGINEERING.md](REVERSE_ENGINEERING.md)；移植规范 [PORTING.md](PORTING.md)。

## 2. 已交付知识（入库文档）

引擎/主循环：`ENGINE_MAP`、`MAIN_LOOP`(0x5113E0)、`FRAME_LOOP`(0x46CE10)、
`DRAW_CHAIN`、`THRASH_DRIVERS`(8 槽)、`THRASH_STATES`(0..86)、`RENDERER_VALUES`、
`VULKANA_RE/SHADERS`（雾三模式/alpha/gamma/depth bias/仿射 UV）、
`EACSND_RE`、`AUDIO_CALLSITE`、`AUDIO_SYNC`、`ENGINE_METADATA`（LTB/CTB 曲线）、
`INI_GLOBALS`（TR.INI 53 项）、`AZHS_CROSSCHECK(_FULL)`、`FCE_STRUCTS`、
`REBUILD_ARCHITECTURE`、`PLATFORM_VERIFICATION`、`HANDOVER`。

## 3. 可运行的 Rust（10,437 行，86 commits）

- 渲染：Vulkan 1.3 裸 ash、THRASH ABI、16 条管线缓存、depth bias/alpha test/gamma、
  **GPU 雾三模式**、mipmap、4:3 letterbox、HUD.QFS + POS + FFN、菜单覆盖层；
- 驾驶：carp.txt 动力总成、自动换挡、自行车转向、横向抓地、VRoad 边界、`--drive`；
- 音频：`nfs4-audio` 混音器 + SDL3 输出 + BNK 适配 + 15 slot 引擎声 + 滑移/撞击 +
  3D 声像 + 采样级事件 + A/V 漂移监控；
- 工具：verify（1,279 文件）、资源导出、`ltb-info/curve-dump/spv-dump`；
- 质量门：`scripts/verify_platform.sh` 一键；fmt/clippy(0 warning)/60 tests/selftest/verify 全绿。

## 4. 未完成（下一阶段）

1. **P1**：ZR 路面精确 UV/标线（现为 VRoad 近似+depth bias）、`SKY.QFS` 云层、真 LOD、
   道具动画、后视镜/小地图/损坏面板内容；
2. **P2**：悬挂/车身姿态、轮胎滑移率、碰撞盒、驱动形式、AI 走线、比赛规则、警车；
3. **P3**：MicroTalk(codec 9)、ASF 音乐流式、EAX 混响/遮挡、真实设备漂移校正；
4. **P4**：`MNU`/`FEART` 菜单树、`TEXT.*` 绑定、生涯/CDB、多人/回放/存档；
5. **P5**：macOS 26 + KosmicKrisp、Ubuntu 26.04 + lavapipe 实机日志与截图。

## 5. 下一阶段启动建议（按顺序）

1. 从 `DRAW_CHAIN.md` 的 `0x4549C0`/drawtrimesh 继续追赛道绘制，配合
   `depthBiasRaw` 修标线；再做 `SKY.QFS` 云层合成与按距离 chunk LOD；
2. 按 `0x42F350`（引擎曲线消费）与 `0x42D2E0/0x427810`（rpm/速度来源）
   把 LTB/CTB 查表接进引擎声，替换 15 段近似；
3. P2 物理：用 `carp.txt` + 反编译的悬挂/轮胎公式补侧偏角、悬挂、边界碰撞；
4. P4：解析 `MNU`/`FEART`，接 `TEXT.<LANG>`；5. P5：三平台实机跑
   `scripts/verify_platform.sh` 并归档日志/截图。

## 5b. 61–93 轮增量（参考图驱动）

- 新增 `REFERENCE_ACCEPTANCE.md`、`ROAD_MARKINGS.md`；
- 光照/车辆法线光照+高光/gamma 校准/各向异性/墙面一致 UV/云层/植被公告板/后视镜实时镜像；
- 61 tests（+3）、clippy 0、verify/截图全绿；
- 仍 🟡：R1/R3/R4/R5/R6/T1/T4/H4；❌：R2/T2/H5；
- 最终数字：10,946 行 Rust、15 个测试二进制 / 61 tests、clippy 0、verify 1,279 文件；
- 下一阶段第一步建议：反编译/定位赛道绘制路径以恢复车道线与护栏细节（`DRAW_CHAIN.md` 候选
  `0x4D2F10`、drawtristrip 调用者），再处理隧道灯带与对手列表。

## 6. 验收命令

```bash
scripts/verify_platform.sh E:/NFS4
# 或分开：
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p nfs4 -- --selftest --frames 10
cargo run -p nfs4-tools -- verify E:/NFS4
cargo run -p nfs4 -- --game E:/NFS4 --track UK --frames 2 --screenshot build/final.png
```
