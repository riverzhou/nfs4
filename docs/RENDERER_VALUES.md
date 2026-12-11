# 渲染取值对照（AZHS × 反编译）

来源：`D:/GitHub/AZHS/Source/AZX/Renderer.Basic.hxx`、`RendererModule.Basic.hxx`、
`Source/R.DirectX.7.0.A/Module.cxx`（MIT）。用于校准我们的 `nfs4-gfx` 状态语义。

## 顶点格式（关键确认）

```cpp
struct RTLVX  { f32x3 XYZ; f32 RHW; u32 Color; u32 Specular; f32x2 UV; };   // 32 B
struct RTLVX2 { f32x3 XYZ; f32 RHW; u32 Color; u32 Specular; f32x2 UV1; f32x2 UV2; }; // 40 B
```

- 我们的 `Rvx`（32 B）与 **RTLVX 完全一致**（AGENTS 铁律 4 得到 AZHS 佐证）；
- `RTLVX2` 是双 UV 变体，对应 state 42（vertex type）；NFS4 零售版单纹理，
  但移植多纹理/光照贴图时需支持 40 B；
- `Color`/`Specular` 均为 `u32`（ARGB），与我们一致。

## 像素/纹理格式

AZHS 的 `RENDERER_PIXEL_FORMAT_*`（0..33）是**驱动抽象**：

| id | 名称 | 备注 |
|---|---|---|
| 2 | P8 | 8 位调色板（对应 FSH 调色板附件） |
| 3/4/7/11 | R5G5B5 / R5G6B5 / R4G4B4 / A1R5G5B5 | 16 位 |
| 5/6 | R8G8B8 / A8R8G8B8 | 24/32 位 |
| 9 | A8P8 | 调色板 + alpha |
| 12/13/14 | DXT1/3/5 | NFS4 原版不使用（FSH 无 DXT） |
| 27..33 | 深度格式 | 驱动内部 |

我们的 FSH 解析器把源格式（0x78/0x7B/0x7D/0x7E/0x7F）统一转 RGBA8 上传，
属于**后端适配**，不改变 ABI；`talloc` 的 `format` 参数在 Vulkan 后端被忽略。

## 状态取值（AV 对照）

| state | AZHS 常量 | 取值语义 |
|---|---|---|
| 10 | `SELECT_ALPHA_BLEND_STATE` | 0=NONE、**2=ACTIVE**、1/3 返回失败；不编码因子 |
| 13 | `SELECT_TEXTURE_ADDRESS_STATE` | 0=CLAMP、1=WRAP、2=MIRROR |
| 11 | `SELECT_TEXTURE_MIP_FILTER_STATE` | 0=NONE、1=POINT、2=LINEAR（需三线性能力） |
| 7 | `SELECT_TEXTURE_FILTER_STATE` | 点/线性过滤 |
| 14 | `SELECT_FOG_DENSITY` | **float 位模式**；`density==0` 或指数位非零时按原值，否则取倒数 |
| 15 | `SELECT_FOG_COLOR` | 颜色值 |
| 20 | `SELECT_FOG_ALPHAS` | 雾 alpha 表 |
| 21 | `SELECT_FOG_STATE` | 开关 |
| 42 | `SELECT_VERTEX_TYPE` | 选择 RTLVX / RTLVX2 等 |
| 46 | `SELECT_GAMMA_CONTROL_STATE` | **float 位模式**，clamp 0..4（已纠正，见 AZHS_CROSSCHECK） |
| 56 | `SELECT_BLEND_STATE` | 混合因子，取值 0..9（见下） |
| 57 | `SELECT_DEPTH_BUFFER_WRITE_STATE` | zwrite |
| 63 | `ACQUIRE_GUARD_BANDS` | 指针对（guard band 数组） |

混合因子（state 56）：

```
0 ONE, 1 ZERO, 2 SOURCE_ALPHA, 3 INVERSE_SOURCE_ALPHA,
4 DESTINATION_ALPHA, 5 INVERSE_DESTINATION_ALPHA, 6 SOURCE_COLOR,
7 DESTINATION_COLOR, 8 INVERSE_SOURCE_COLOR, 9 INVERSE_DESTINATION_COLOR
```

## 对我们实现的修正/待办

1. `set_state` 值类型：按 [AZHS_CROSSCHECK.md](AZHS_CROSSCHECK.md) §3 引入
   `U32/F32/Ptr`；14（雾密度）与 46（gamma）必须是 float 位模式；
2. 雾密度需要实现“0 或指数非零 → 原值，否则倒数”的原版语义（我们目前只按距离雾近似）；
3. state 10 只接受 0/2；我们若直接映射 Vulkan blend，需要把因子（state 56）一起处理；
4. state 13 的 CLAMP/WRAP/MIRROR 要映射到 Vulkan sampler address mode
   （当前 HUD/赛道纹理默认 REPEAT）；
5. state 42 默认 RTLVX（32 B）；多纹理支持再引入 RTLVX2（40 B）。
