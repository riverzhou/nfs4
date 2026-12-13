# 原版设置项（config.dat / 画质档）与本项目默认

参考图（`docs/images/reference/*`）按用户说明是**所有效果开到最大**时截的；本项目
默认值也按“最大画质”对齐。

## 1. config.dat 里的画质/显示项（偏移已核对）

| 选项 | 偏移 | 说明 |
|---|---|---|
| Lens flare | 0x12C | 太阳光晕开关 |
| Car detail | 0x130 | 车辆细节（0..2） |
| Car light | 0x134 | 车灯 |
| Z-buffer | 0x138 | 深度缓冲位深 |
| **View dist（视距档）** | 0x13C | 由 `sub_4C2440` 映射到 `0x7C3D40` |
| **Horizon（远景档）** | 0x140 | 映射到 `0x7C3D44` |
| **View angle（视角）** | 0x144 | 映射到 `0x7C3D48` |
| Triple buffer | 0x148 | 三缓冲 |
| Proj. tex | 0x14C | 投影纹理 |
| Car chrome | 0x150 | 车身镀铬反射 |
| Widescreen | 0x154 | 宽屏 |
| Fog | 0x158 | 雾 |
| HUD player list | 0x160 | 名次列表 |

## 2. 画质档到内部参数的映射（`sub_4C2440`）

`v0 = min(dword_5C3AAC, 4)`，若 `(dword_8287C0 & 1)`（低画质标志）则 `v0 >>= 1`；
然后按档位查表（exe `.data`，已 dump）：

| 表 | 地址 | 值（档 0→4） |
|---|---|---|
| v6 → `0x7C3D3C` | 0x5B9BE0 | 3, 3, 2, 1, 1 |
| v5 → `0x7C3D40`（视距） | 0x5B9BF4 | **2, 1, 1, 0, 0** |
| v7 → `0x7C3D2C` | 0x5B9C14 | 2, 2, 1, 0, 0 |
| v8 → `0x7C3D44`（远景） | 0x5B9C28 | **2, 1, 1, 0, 0** |

即**档 0 为最高画质**（视距/远景参数最大），档 4 最低；`dword_7C3D48`（视角）
在低画质标志下会被清零。

## 3. 本项目默认（最大画质）

| 参数 | 之前 | 现在（最大画质） |
|---|---|---|
| 距离剔除 `cull_distance` | 2500 m | **6000 m** |
| LOD 切换 `lod_far` | 1200 m | **4000 m** |
| LOD 近界 `lod_near` | 600 m | **2000 m** |
| 雾 | 开（`fog_start/end` 可按机位覆盖） | 开 |
| 天空云层 | 开 | 开 |
| 后视镜实时渲染 | 开（`render.live_mirror`） | 开 |
| HUD 全部面板 | 开 | 开 |

尚未实现/暂关（最大画质下应开启）：

- **镜头光晕（Lens flare）**：`draw_lens_flare` 目前停用（占位贴图会画出扁平黄块），
  需先做成径向渐变贴图再恢复；
- 车身镀铬/投影纹理（Car chrome / Proj. tex）：依赖原版 D3D 反射路径，未实现；
- 正/反向跑法：赛道支持正向与反向（参考图是**反向取景**），
  验收机位 `configs/s1_road.yaml` 已按反向取景校准。

## 最高画质模式（R98，默认开启）

用户要求“用最高标准绘制，不考虑开销”，因此默认值进一步拉满：

| 参数 | 值 | 说明 |
|---|---|---|
| `render.max_detail` | **true** | 所有 FRD 几何层（chunk 0/2/4/6/7/9）**全部绘制**，不做 LOD 分带剔除 |
| 距离剔除 `cull_distance` | **20000 m** | 基本不剔除 |
| 纹理各向异性 | **设备最大值** | 之前上限 16×，改为 `limits.max_sampler_anisotropy` |
| 层叠顺序 | chunk0 基础 + chunk2 中景 + chunk4 近景 + 6/7/9 细节 | 实测三层叠加绘制（非二选一） |

调试：`NFS4_MIP_BIAS`（纹理 LOD 偏移）、`NFS4_UV_SCALE`（世界 UV 尺度）、`NFS4_TRACK_CHUNKS`。

尚未实现的“最高标准”项：

- **MSAA**（4×/8×）：目前 `rasterization_samples = 1`，边缘锯齿比原版明显；
  需要多采样颜色/深度附件 + resolve，属于下一项重点；
- 每像素光照：当前光照在 CPU 逐顶点计算（THRASH ABI 无 normal 字段）。

## MSAA（R99，已实现）

- 场景 pass 改为 **4× MSAA**：新增多采样颜色/深度附件，子通道 resolve 到交换链图像；
- 管线 `rasterization_samples = TYPE_4`；交换链重建时同步重建 MSAA 目标；
- 截图路径不变（回读的是 resolve 后的交换链图像）；
- 效果：路缘、栏杆、桥拱等边缘明显平滑（裁剪对比 `build/msaa_crop.png`）。
- 指标不变（参考图与我们的 960×540 对比本身已隐去锯齿差异）：
  S1 39.6、S2 39.5、uk_hud 48.8。

后续最高画质项：每像素光照（需要扩展顶点数据或用法线纹理）、
以及把 MSAA 提升到 8×（视设备支持）。

### MSAA 等级（R100）

- 运行时按设备能力选择：优先 4×（`framebuffer_color_sample_counts`），其次 2×、1×；
- **8× 实测会让 NVIDIA 驱动 device lost**（当前深度格式/D32），因此上限固定为 4×；
- 启动日志会打印 `MSAA samples: 4`。
