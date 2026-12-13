# 交接（195/200 轮）

权威状态：README 状态矩阵、`FINAL_REPORT.md`、`REFERENCE_ACCEPTANCE.md`、`PLAN.md`。
本文件只写“现在能跑什么、证据在哪、下一步做什么”。

## 1. 现在能跑

```bash
cargo build --workspace --locked
cargo test --workspace                 # 73 tests
./target/debug/nfs4.exe --selftest --frames 10
./target/debug/nfs4.exe --track UK --frames 30 --screenshot out.png
./target/debug/nfs4.exe --drive --track UK           # 驾驶（3-2-1-GO 后计时）
./target/debug/nfs4.exe --menu                        # 标题/设置菜单
./target/debug/nfs4.exe --track UK --drive --config nfs4.yaml
./target/debug/nfs4-tools.exe verify E:/NFS4
./target/debug/nfs4-tools.exe bnk-stats E:/NFS4/DATA/AUDIO
```

- 默认 4:3 letterbox、gamma 0.55（对齐参考图 R2）、chunk2/4 LOD、距离裁剪；
- Esc = 暂停菜单（PAUSE.MNU）；Audio/Graphics/Cameras/HUD 子页可改设置并写回
  `SAVEDATA` 格式（`save_dir` 默认 `cache/savedata`）；
- `race.police: true` 开启警车/警笛/雷达；默认关闭；
- 音频：BNK（PCM/ADPCM/MicroTalk）全解码，隧道混响，真实设备 A/V 漂移 12–17 ms。

## 2. 关键证据

| 项 | 位置 |
|---|---|
| 验收数据/指标 | `docs/FINAL_REPORT.md`、`docs/PLAN.md` |
| 三图对照 | `docs/images/uk_car.png`、`menu_options.png`、`uk_tunnel_*` |
| 格式结论 | `docs/ASSET_FORMATS_STATUS.md`、`docs/SAVEDATA.md`、`docs/AUDIO.md` |
| 反编译索引 | `re/ida/out/`（gitignore，不入库） |
| 验证脚本 | `scripts/verify_platform.sh` |

## 3. 仍缺（按优先级）

1. 后视镜离屏 RT（需第二 render pass/视口重构）；
2. 音乐流式播放、EAX 环境参数；
3. MicroTalk 语音事件映射（警用电台/计时语音）；
4. 回放 `replay.rp4` / 幽灵 `ghost.gst` 读写（入口 0x485640/0x4C6660，格式未解）；
5. 生涯 CDB 记录字段；
6. 建筑 LOD/远景细节；
7. P5 实机：macOS 26 + KosmicKrisp、Ubuntu 26.04（交叉 check 仅 vfs/assets 通过）。

## 4. 下一阶段入口

- 视觉：`crates/nfs4-engine/src/lib.rs::render`（场景绘制段）可抽成 `draw_world(vp, lw, lh)`
  以便加入镜像 pass；渲染器需暴露“mid-frame viewport 切换”；
- 回放：先做 `SAVEDATA` 读取器（`nfs4-assets`），再对 `0x485640` 反编译补字段；
- P5：在目标机安装 Rust/SDL3/Vulkan SDK 后跑 `scripts/verify_platform.sh`。

## 静态渲染专项交接（2026-12-13）

- 固定机位与指标：`configs/s1_road.yaml`、`configs/s2_tunnel.yaml`；
  验收表 `docs/REFERENCE_ACCEPTANCE.md`，逐项差距 `docs/VISUAL_GAPS.md`；
- 调试开关：`NFS4_TEX_ID`、`NFS4_SRC_ID`、`NFS4_SKIP_TEX`、`NFS4_ONLY_TEX`、
  `NFS4_NO_MARKINGS`、`NFS4_PROBE=x,y`、`NFS4_SKIP_CAR_BATCH`、`NFS4_SKY_*`；
- 主要可调参数：天空色带/云纹理 alpha、`batch_tint` 材质染色、隧道补光系数
  （拱顶 0.55 / 侧墙 4.6 / 路面 3.6，位于 `scene.rs`）；
- 数据限制项（岩石隧道/木栏/成排树/石墙/车牌）已在验收表中标注，不要用伪造资源规避。
