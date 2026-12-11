# 最终报告（round 100/100）

**结论：未达成“三张参考图 = 最低标准”的验收线。** 本阶段把渲染/资产/音频/驾驶/HUD
的可运行骨架、参考图驱动的验收表和一轮轮可复现实验沉淀下来；剩余硬缺口已定位到具体
机制，而不是“没开始”。

## 1. 可验证的交付（全部可复跑）

```
scripts/verify_platform.sh E:/NFS4     # exit 0
cargo fmt --check                      # OK
cargo clippy --workspace --all-targets -- -D warnings   # 0 warning
cargo test --workspace                 # 15 个测试二进制 / 61 tests
nfs4 --selftest --frames 10            # PASS（writerect/readrect + lockwindow）
nfs4-tools verify E:/NFS4              # OK（1,279 文件）
nfs4 --track UK --frames 2 --screenshot ...
```

- 代码：**10,953 行 Rust，127 次提交**；
- 逆向：nfs4.exe 6,369 / vulkana 1,525 / eacsnd 296 函数反编译（本机 `re/`，不入库）；
- 视觉：方向光/环境光、车辆 FCE 法线光照+Blinn 高光+接触暗化、gamma 0.65 校准、
  8× 各向异性、墙面一致 UV、植被公告板+alpha test、CH 云层、实时后视镜（含镜像翻转）；
- 已量化：路面色调与参考图 Δ≤10；全局平均 RGB 42→65（参考 77）。

## 2. 未达成项（验收表 🟡/❌）

| 项 | 状态 | 卡在哪 |
|---|---|---|
| R1 车道标线 | 🟡 | ZR 贴片低对比、按车道选片规则未知；ZR21/TRK* 假设均被实验否定 |
| R2 护栏细节 | ❌ | 需绘制路径/材质确认 |
| R3 植被 | 🟡 | 公告板已接，密度/边缘/朝向仍偏 |
| R4 建筑 UV | 🟡 | 一致 UV 已改，接缝/远景仍偏 |
| R5 云 | 🟡 | CH* 平铺可见，密度/形态弱 |
| R6 光照 | 🟡 | 高光仅车辆；无阴影/环境反射 |
| T1 隧道 | 🟡 | 定位到 COASTAL 拱廊（弧长 2200），缺红白灯带、纹理差 |
| T2 隧道明暗 | ❌ | 无隧道内动态光照/曝光 |
| T4 车辆反光 | 🟡 | 静态 Blinn，无环境反射 |
| H4 后视镜 | 🟡 | 已实时，小地图仍贴图 |
| H5 对手列表 | ❌ | 需 AI/比赛流程 |

## 3. 下一阶段入口（按顺序）

1. **赛道绘制路径**：`docs/DRAW_CHAIN.md`（`0x4D2F10`、drawtristrip 调用者），
   恢复车道线/护栏的提交方式与 UV；
2. **隧道**：COASTAL 弧长 2200 样本（`docs/images/tunnel_gallery.png`），补灯带/明暗；
3. **小地图/对手列表**：VRoad 路径投影 + AI 车辆列表；
4. P2 物理/AI（悬挂/轮胎滑移率/碰撞盒/规则）→ P4 菜单/生涯 → P5 macОS 26/KosmicKrisp、
   Ubuntu 26.04 实机；
5. P3 音频：真实扬声器端点重测漂移；MicroTalk/音乐流。

## 4. 诚实声明

- 没有把任何 🟡/❌ 项标成“完成”；
- 参考图 `uk_tunnel.jpg` 的确切赛道/地点尚未定位（UK 无 TUB 顶几何，
  COASTAL/FRANCE/SNOWY 才有）；
- 真实设备 A/V 漂移因本机端点欠消费（~1/2.8 实时）无法作为验收证据。
