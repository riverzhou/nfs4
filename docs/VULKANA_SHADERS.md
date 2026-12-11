# vulkana 着色器逆向（SPIR-V → WGSL 对照）

对象：`E:/NFS4/drivers/vulkan/shader.vert.spv`、`shader.frag.spv`。
顶点着色器已成功反汇编为 WGSL（`re/decompiled/vulkan/shader.vert.wgsl`，本机）；
片元着色器 naga spv-in 解析失败（`invalid id %208`），但 OpName/装饰表完整，语义可读。

## 顶点着色器（关键）

输入（**注意：不是 32 字节 Rvx 的直接布局**）：

| location | 类型 | 语义 |
|---|---|---|
| 0 | `vec4<f32>` | `inScreenPositionRhw` = x,y,z,**rhw** |
| 1 | `vec4<f32>` | `inColor`（颜色以 4 个 float 传入，不是 packed u32） |
| 2 | `vec4<f32>` | `inSpec` |
| 3 | `vec2<f32>` | `inUvRhw`（透视校正 UV） |
| 4 | `vec2<f32>` | `inUvAffine`（仿射 UV） |

输出：`gl_Position = vec4(x, y, z + depthBias − compatibilityDepthOffset, 1)`，
最后 **`gl_Position.y = -y`**。

含义：
- vulkana 在 CPU 侧把 THRASH 的屏幕空间 Rvx **转换到裁剪空间**，并额外生成
  一份**仿射 UV**；顶点着色器不做 viewport 除法（我们目前的做法不同）；
- y 取反证实“游戏坐标 y 向下、Vulkan NDC y 向下”的转换点；
- `depthBiasRaw`（0..16，/32768）与 `compatibilityDepthOffset` 是 D3D 深度兼容层。

## 片元着色器（OpName 还原）

PushConstants（14 项）：

```
screenSize, flags, alphaTestFunc, alphaTestReference, depthBiasRaw,
compatibilityDepthOffset, fogMode, fogDensity, fogNear, fogFar, fogColor,
fogDepthNear, fogDepthFar, gamma
```

函数/变量名：`FogVisibility(f1;)`、`FogColor(...)`、`interpolatedRhw`、`fragUvRhw`、
`fragUV`、`fragFlags`、`fragUvAffine`、`texColor`、`texSampler`、`rgbBlack`、
`alphaPass`、`fragAlphaFunc`、`fragAlphaRef`、`finalColor`、`fragColor`、
`fragSpecular`、`outColor`。

由此确定的片元管线：
1. 采样纹理（`texColor/texSampler`）；
2. **alpha test**（func + reference，`alphaPass`）；
3. **仿射/透视 UV 二选一**（`fragUvAffine` vs `fragUvRhw × interpolatedRhw`）；
4. 颜色调制 + `fragSpecular`；
5. **雾**（mode/density/near/far/color + depthNear/depthFar 的 `FogVisibility/FogColor`）；
6. **gamma** 输出修正；
7. `outColor`。

## 与我们 `thrash.wgsl` 的差距

| 特性 | vulkana | 我们 | 影响 |
|---|---|---|---|
| 顶点裁剪变换 | CPU 转换到 clip，shader 只加 depth bias | shader 内 viewport 除法 | 结果等价，但 vulkana 的 depth bias/兼容偏移更完整 |
| 顶点颜色 | 4×f32 | packed u32 解包 | 等价；但属性布局不同（64B vs 32B） |
| 仿射 UV | 支持（`fragUvAffine`） | 无 | D3D 仿射纹理场景会有差异（HUD/天空/大面片） |
| 雾 | 完整（mode/density/near/far/depthNear/depthFar） | 仅简单距离雾 | 远景/夜雾不一致 |
| alpha test | 支持 | 无（靠混合） | 植被/格栅边缘会不同 |
| gamma | 支持（push constant） | 无 | 整体亮度/对比差异 |
| depth bias | 支持（raw + 兼容偏移） | 无（仅 decal 试验失败） | 路面标线 z-fighting 正是缺这个 |

## 行动项（渲染移植）

1. 把 PushConstants 扩成 vulkana 的 14 项（fog/alpha/gamma/depth bias）；
2. 顶点属性改为 CPU 侧 clip 变换 + 额外 affine UV（或保留现布局但在 shader 内算 affine）；
3. 实现 alpha test、雾模式、gamma；
4. 用 `depthBiasRaw`/`compatibilityDepthOffset` 修 **路面标线 z-fighting**（之前失败的 decal 方案可用驱动同款机制重做）；
5. 片元 SPIR-V 解析失败：可安装 `spirv-dis`（Vulkan SDK）后补全精确算术顺序。

## 法律

SPIR-V 与反汇编结果属于第三方驱动内容：只在 `re/` 本机保存，不入库分销。
